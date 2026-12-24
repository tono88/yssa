//! Nintendo Switch (homebrew): sonido por `audout`, a través de
//! tools/switch/puente. Ocupa el puesto del `null` de cpal.
//!
//! Un solo aparato y un solo formato: 48 kHz, estéreo, 16 bits.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use crate::traits::{DeviceTrait, HostTrait, StreamTrait};
use crate::{
    BackendSpecificError, BuildStreamError, Data, DefaultStreamConfigError, DeviceDescription,
    DeviceDescriptionBuilder, DeviceId, DeviceIdError, DeviceNameError, DevicesError,
    InputCallbackInfo, OutputCallbackInfo, OutputStreamTimestamp, PauseStreamError,
    PlayStreamError, SampleFormat, StreamConfig, StreamError, StreamInstant, SupportedBufferSize,
    SupportedStreamConfig, SupportedStreamConfigRange, SupportedStreamConfigsError,
};

const CANALES: u16 = 2;
const MUESTRAS_POR_SEGUNDO: u32 = 48_000;
/// Lo que pide y entrega el puente cada vez.
const TROZO: usize = 1024;
/// Trozos que hay puestos en cola por delante de lo que suena.
const EN_COLA: u64 = 4;

unsafe extern "C" {
    fn yssa_sonido_abrir() -> i32;
    fn yssa_sonido_dar(muestras: *const i16);
}

pub struct Host;
pub type Devices = std::option::IntoIter<Device>;
pub type SupportedInputConfigs = std::option::IntoIter<SupportedStreamConfigRange>;
pub type SupportedOutputConfigs = std::option::IntoIter<SupportedStreamConfigRange>;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Device;

#[derive(Debug)]
pub struct Stream {
    suena: Arc<AtomicBool>,
    cerrado: Arc<AtomicBool>,
}

crate::assert_stream_send!(Stream);
crate::assert_stream_sync!(Stream);

impl Host {
    pub fn new() -> Result<Self, crate::HostUnavailable> {
        Ok(Host)
    }
}

impl HostTrait for Host {
    type Devices = Devices;
    type Device = Device;

    fn is_available() -> bool {
        true
    }

    fn devices(&self) -> Result<Self::Devices, DevicesError> {
        Ok(Some(Device).into_iter())
    }

    fn default_input_device(&self) -> Option<Device> {
        None
    }

    fn default_output_device(&self) -> Option<Device> {
        Some(Device)
    }
}

impl DeviceTrait for Device {
    type SupportedInputConfigs = SupportedInputConfigs;
    type SupportedOutputConfigs = SupportedOutputConfigs;
    type Stream = Stream;

    fn name(&self) -> Result<String, DeviceNameError> {
        Ok("audout".into())
    }

    fn description(&self) -> Result<DeviceDescription, DeviceNameError> {
        Ok(DeviceDescriptionBuilder::new("audout".to_string()).build())
    }

    fn id(&self) -> Result<DeviceId, DeviceIdError> {
        Ok(DeviceId(crate::platform::HostId::Null, "audout".into()))
    }

    fn supported_input_configs(
        &self,
    ) -> Result<SupportedInputConfigs, SupportedStreamConfigsError> {
        Ok(None.into_iter())
    }

    fn supported_output_configs(
        &self,
    ) -> Result<SupportedOutputConfigs, SupportedStreamConfigsError> {
        Ok(Some(SupportedStreamConfigRange::new(
            CANALES,
            MUESTRAS_POR_SEGUNDO,
            MUESTRAS_POR_SEGUNDO,
            SupportedBufferSize::Unknown,
            SampleFormat::I16,
        ))
        .into_iter())
    }

    fn default_input_config(&self) -> Result<SupportedStreamConfig, DefaultStreamConfigError> {
        Err(DefaultStreamConfigError::StreamTypeNotSupported)
    }

    fn default_output_config(&self) -> Result<SupportedStreamConfig, DefaultStreamConfigError> {
        Ok(SupportedStreamConfig::new(
            CANALES,
            MUESTRAS_POR_SEGUNDO,
            SupportedBufferSize::Unknown,
            SampleFormat::I16,
        ))
    }

    fn build_input_stream_raw<D, E>(
        &self,
        _config: &StreamConfig,
        _sample_format: SampleFormat,
        _data_callback: D,
        _error_callback: E,
        _timeout: Option<Duration>,
    ) -> Result<Self::Stream, BuildStreamError>
    where
        D: FnMut(&Data, &InputCallbackInfo) + Send + 'static,
        E: FnMut(StreamError) + Send + 'static,
    {
        Err(BuildStreamError::StreamConfigNotSupported)
    }

    fn build_output_stream_raw<D, E>(
        &self,
        config: &StreamConfig,
        sample_format: SampleFormat,
        mut data_callback: D,
        mut error_callback: E,
        _timeout: Option<Duration>,
    ) -> Result<Self::Stream, BuildStreamError>
    where
        D: FnMut(&mut Data, &OutputCallbackInfo) + Send + 'static,
        E: FnMut(StreamError) + Send + 'static,
    {
        if sample_format != SampleFormat::I16
            || config.channels != CANALES
            || config.sample_rate != MUESTRAS_POR_SEGUNDO
        {
            return Err(BuildStreamError::StreamConfigNotSupported);
        }
        let suena = Arc::new(AtomicBool::new(false));
        let cerrado = Arc::new(AtomicBool::new(false));
        let (s, c) = (suena.clone(), cerrado.clone());
        let hilo = move || {
            // SAFETY: solo este hilo habla con el sonido de la consola.
            if unsafe { yssa_sonido_abrir() } != 0 {
                error_callback(StreamError::DeviceNotAvailable);
                return;
            }
            let desde = Instant::now();
            let cola = Duration::from_micros(
                EN_COLA * TROZO as u64 * 1_000_000 / u64::from(MUESTRAS_POR_SEGUNDO),
            );
            let instante = |d: Duration| StreamInstant::new(d.as_secs() as i64, d.subsec_nanos());
            let mut muestras = [0i16; TROZO * CANALES as usize];
            while !c.load(Ordering::Relaxed) {
                muestras.fill(0);
                if s.load(Ordering::Relaxed) {
                    // SAFETY: el puntero y el largo son los de `muestras`.
                    let mut datos = unsafe {
                        Data::from_parts(
                            muestras.as_mut_ptr().cast(),
                            muestras.len(),
                            SampleFormat::I16,
                        )
                    };
                    let ahora = desde.elapsed();
                    data_callback(
                        &mut datos,
                        &OutputCallbackInfo::new(OutputStreamTimestamp {
                            callback: instante(ahora),
                            playback: instante(ahora + cola),
                        }),
                    );
                }
                // SAFETY: el puente lee justo ese número de muestras, y
                // espera a que haya sitio.
                unsafe { yssa_sonido_dar(muestras.as_ptr()) };
            }
        };
        std::thread::Builder::new()
            .name("sonido".into())
            .stack_size(512 << 10)
            .spawn(hilo)
            .map_err(|e| BackendSpecificError {
                description: e.to_string(),
            })?;
        Ok(Stream { suena, cerrado })
    }
}

impl StreamTrait for Stream {
    fn play(&self) -> Result<(), PlayStreamError> {
        self.suena.store(true, Ordering::Relaxed);
        Ok(())
    }

    fn pause(&self) -> Result<(), PauseStreamError> {
        self.suena.store(false, Ordering::Relaxed);
        Ok(())
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        self.cerrado.store(true, Ordering::Relaxed);
    }
}
