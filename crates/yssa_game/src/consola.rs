//! La Nintendo Switch (homebrew): ventana, bucle, mando y cierre.
//!
//! Bevy no conoce la consola. Aquí está lo que en un escritorio hace winit;
//! lo que hay que pedirle al sistema pasa por `tools/switch/puente/puente.c`.
//!
//! En un escritorio, `YSSA_COMO_CONSOLA=1` pone lo mismo que se ve allí: la
//! misma ventana, los mismos límites de la tarjeta, los botones en los
//! rótulos y un mando que se lee del archivo `YSSA_MANDO`.

use std::time::Instant;

use bevy::app::PluginGroupBuilder;
use bevy::asset::{AssetEventSystems, RenderAssetUsages};
use bevy::ecs::schedule::{Schedules, SingleThreadedExecutor};
use bevy::light::{CascadeShadowConfig, ShadowFilteringMethod};
use bevy::log::{DEFAULT_FILTER, LogPlugin};
use bevy::prelude::*;
use bevy::render::settings::{Backends, WgpuLimits, WgpuSettings, WgpuSettingsPriority};
use bevy::render::{RenderApp, RenderPlugin};
use bevy::window::WindowResolution;

/// La pantalla en la mano. En el dock la consola la amplía.
const ANCHO: u32 = 1280;
const ALTO: u32 = 720;

/// ¿Se está probando en un escritorio como si fuera la consola?
pub(crate) fn se_prueba() -> bool {
    #[cfg(any(target_arch = "wasm32", target_os = "horizon"))]
    {
        false
    }
    #[cfg(not(any(target_arch = "wasm32", target_os = "horizon")))]
    {
        std::env::var_os("YSSA_COMO_CONSOLA").is_some_and(|v| v == "1")
    }
}

fn como_consola() -> bool {
    cfg!(target_os = "horizon") || se_prueba()
}

pub(crate) fn ventana() -> WindowResolution {
    if como_consola() {
        WindowResolution::new(ANCHO, ALTO).with_scale_factor_override(1.0)
    } else {
        (1280, 800).into()
    }
}

/// El motor pide a la tarjeta lo mismo que en la web, que es donde más se ha
/// jugado; solo las láminas pueden ser más grandes.
pub(crate) fn ajustar(plugins: PluginGroupBuilder) -> PluginGroupBuilder {
    if !como_consola() {
        return plugins;
    }
    // En cada cuadro en 3D el motor avisa de una suposición suya sobre las
    // texturas en capas: escribirlo en la tarjeta SD frenaría el juego.
    let plugins = plugins.set(LogPlugin {
        filter: format!("{DEFAULT_FILTER}wgpu_hal::gles=off,wgpu_hal::gles::egl=warn"),
        ..default()
    });
    plugins.set(RenderPlugin {
        render_creation: WgpuSettings {
            backends: Some(Backends::GL),
            priority: WgpuSettingsPriority::WebGL2,
            limits: WgpuLimits {
                max_texture_dimension_1d: 8192,
                max_texture_dimension_2d: 8192,
                ..WgpuLimits::downlevel_webgl2_defaults()
            },
            ..default()
        }
        .into(),
        ..default()
    })
}

pub(crate) struct ConsolaPlugin;

impl Plugin for ConsolaPlugin {
    fn build(&self, app: &mut App) {
        #[cfg(target_os = "horizon")]
        horizon::preparar(app);
        #[cfg(not(any(target_arch = "wasm32", target_os = "horizon")))]
        if se_prueba() {
            app.add_systems(First, prueba::leer_el_mando);
        }
        if como_consola() {
            app.add_systems(PostUpdate, soltar_la_copia.after(AssetEventSystems))
                .init_resource::<Marcha>()
                .add_systems(First, |mut m: ResMut<Marcha>| {
                    m.empieza = Some(Instant::now());
                })
                // Antes de `PostUpdate`: allí se calculan los mapas de sombras.
                .add_systems(Update, cenir_la_sombra)
                .add_systems(Last, (sin_alisar, apuntar_la_marcha));
        }
    }

    fn finish(&self, app: &mut App) {
        if !como_consola() {
            return;
        }
        en_fila(app.main_mut());
        if let Some(pintor) = app.get_sub_app_mut(RenderApp) {
            en_fila(pintor);
        }
    }
}

/// Los sistemas, uno detrás de otro. Son cientos y casi todos muy cortos: en
/// los tres núcleos de la consola cuesta más repartirlos que hacerlos. El
/// juego y lo que lo pinta siguen yendo a la vez, cada uno en su hilo.
fn en_fila(app: &mut SubApp) {
    let mut planes = app.world_mut().resource_mut::<Schedules>();
    for (_, plan) in planes.iter_mut() {
        plan.set_executor(SingleThreadedExecutor::new());
    }
}

/// Alisar los bordes cuesta cuatro veces cada capa que se pinta, y en una
/// pantalla tan pequeña apenas se nota.
fn sin_alisar(
    mut commands: Commands,
    mut camaras: Query<(Entity, &mut Msaa, Has<Camera3d>), Added<Msaa>>,
) {
    for (camara, mut m, en_3d) in &mut camaras {
        m.set_if_neq(Msaa::Off);
        if en_3d {
            // Una sola lectura del mapa de sombras por punto, en vez de nueve.
            commands
                .entity(camara)
                .insert(ShadowFilteringMethod::Hardware2x2);
        }
    }
}

/// Lo que mide la sala de lado a lado del centro, en metros.
const MEDIA_SALA: f32 = 15.0;

/// El sol de la sala hace sombra solo cuando se mira por la cámara, y en vez
/// de cuatro mapas de sombras hasta el infinito usa uno ceñido a la sala.
fn cenir_la_sombra(
    altura: Res<crate::camara::Altura>,
    camara: Query<&Transform, With<crate::camara::CamaraNarrador>>,
    mut soles: Query<(&mut DirectionalLight, &mut CascadeShadowConfig)>,
) {
    let Ok(camara) = camara.single() else { return };
    let se_ve = altura.s > 0.0;
    let lejos = camara.translation.length();
    let (desde, hasta) = ((lejos - MEDIA_SALA).max(0.1), lejos + MEDIA_SALA);
    for (mut sol, mut sombra) in &mut soles {
        if sol.shadow_maps_enabled != se_ve {
            sol.shadow_maps_enabled = se_ve;
        }
        if sombra.bounds.len() != 1 || (sombra.bounds[0] - hasta).abs() > 0.5 {
            *sombra = CascadeShadowConfig {
                bounds: vec![hasta],
                overlap_proportion: 0.0,
                minimum_distance: desde,
            };
        }
    }
}

/// Cada cuánto se apunta en el registro cómo va el juego.
const MARCHA_CADA: f32 = 10.0;

/// Cómo va el juego, para el registro: desde fuera de la consola no se ve
/// otra cosa.
#[derive(Resource, Default)]
struct Marcha {
    empieza: Option<Instant>,
    desde: Option<Instant>,
    anterior: Option<Instant>,
    cuadros: u32,
    logica: f32,
    peor: f32,
}

fn apuntar_la_marcha(mut m: ResMut<Marcha>, camaras: Query<&Camera>) {
    let ahora = Instant::now();
    let desde = *m.desde.get_or_insert(ahora);
    if let Some(e) = m.empieza {
        m.logica += (ahora - e).as_secs_f32();
    }
    if let Some(a) = m.anterior.replace(ahora) {
        m.peor = m.peor.max((ahora - a).as_secs_f32());
    }
    m.cuadros += 1;
    let paso = (ahora - desde).as_secs_f32();
    if paso < MARCHA_CADA {
        return;
    }
    #[cfg(target_os = "horizon")]
    let (pedida, toda) = horizon::memoria();
    #[cfg(not(target_os = "horizon"))]
    let (pedida, toda) = (0, 0);
    let ordenes: Vec<_> = camaras
        .iter()
        .filter(|c| c.is_active)
        .map(|c| c.order)
        .collect();
    info!(
        "{:.1} cuadros por segundo; el peor, {:.0} ms; la lógica, {:.1} ms; \
         cámaras {ordenes:?}; memoria {pedida} de {toda} MB",
        m.cuadros as f32 / paso,
        m.peor * 1000.0,
        m.logica * 1000.0 / m.cuadros as f32,
    );
    *m = Marcha {
        desde: Some(ahora),
        anterior: Some(ahora),
        ..default()
    };
}

/// Los dibujos que el juego lee punto a punto, para saber si tapan al
/// narrador.
const SE_LEEN: [&str; 3] = ["copas", "capa_2c_lianas", "capa_3_frente"];

/// Un dibujo que ya está en la tarjeta no hace falta también en la memoria
/// del juego. En la consola las dos son la misma, y no caben dos veces.
fn soltar_la_copia(
    mut avisos: MessageReader<AssetEvent<Image>>,
    assets: Res<AssetServer>,
    mut imagenes: ResMut<Assets<Image>>,
) {
    for aviso in avisos.read() {
        let AssetEvent::Added { id } = aviso else {
            continue;
        };
        // Los que hace el propio juego no tienen archivo, y los retoca.
        let Some(ruta) = assets.get_path(*id) else {
            continue;
        };
        let nombre = ruta.path().file_stem().and_then(|n| n.to_str());
        if nombre.is_some_and(|n| SE_LEEN.contains(&n)) {
            continue;
        }
        if let Some(imagen) = imagenes.get_mut_untracked(*id) {
            imagen.asset_usage = RenderAssetUsages::RENDER_WORLD;
        }
    }
}

/// Un mando de mentira, para probar los botones sin consola.
#[cfg(not(any(target_arch = "wasm32", target_os = "horizon")))]
mod prueba {
    use super::*;
    use crate::mando::EstadoDelMando;

    /// El archivo lleva cinco números: los botones (como suma de bits) y las
    /// dos palancas, `x y x y`.
    pub(super) fn leer_el_mando(mut mando: ResMut<EstadoDelMando>) {
        let Some(texto) =
            std::env::var_os("YSSA_MANDO").and_then(|r| std::fs::read_to_string(r).ok())
        else {
            return;
        };
        let mut n = texto.split_whitespace();
        let botones = n.next().and_then(|b| b.parse().ok()).unwrap_or(0);
        let mut eje = || n.next().and_then(|e| e.parse().ok()).unwrap_or(0.0);
        mando.set_if_neq(EstadoDelMando {
            botones,
            izquierda: Vec2::new(eje(), eje()),
            derecha: Vec2::new(eje(), eje()),
        });
    }
}

#[cfg(target_os = "horizon")]
pub(crate) use horizon::arrancar;

#[cfg(target_os = "horizon")]
mod horizon {
    use std::ffi::{c_int, c_void};
    use std::ptr::NonNull;

    use bevy::app::PluginsState;
    use bevy::prelude::*;
    use bevy::window::{
        PrimaryWindow, RawHandleWrapper, RawHandleWrapperHolder, WindowFocused, WindowWrapper,
    };
    use raw_window_handle::{
        DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, OhosDisplayHandle,
        OhosNdkWindowHandle, RawDisplayHandle, RawWindowHandle, WindowHandle,
    };

    use crate::mando::EstadoDelMando;

    #[repr(C)]
    #[derive(Default)]
    struct Mando {
        botones: u64,
        izquierda: [f32; 2],
        derecha: [f32; 2],
    }

    // El puente (tools/switch/puente/puente.c).
    unsafe extern "C" {
        safe fn yssa_empezar() -> c_int;
        safe fn yssa_ventana() -> *mut c_void;
        safe fn yssa_sigue() -> c_int;
        safe fn yssa_con_foco() -> c_int;
        safe fn yssa_guardar_registro();
        safe fn yssa_salir();
        fn yssa_mando(m: *mut Mando);
        fn yssa_memoria(pedida: *mut u64, toda: *mut u64);
    }

    /// Cada cuántos cuadros se asegura el registro en la tarjeta.
    const REGISTRO_CADA: u32 = 300;

    /// Lo que el juego tiene pedido y todo lo que le dan, en MB.
    pub(super) fn memoria() -> (u64, u64) {
        let (mut pedida, mut toda) = (0, 0);
        // SAFETY: son dos números que el puente solo escribe.
        unsafe { yssa_memoria(&mut pedida, &mut toda) };
        (pedida >> 20, toda >> 20)
    }

    /// Arranca el juego y no vuelve hasta que se cierra.
    pub(crate) fn arrancar(jugar: fn()) {
        if yssa_empezar() != 0 {
            return;
        }
        // SAFETY: aún no hay más hilos que este.
        unsafe {
            std::env::set_var("BEVY_ASSET_ROOT", "romfs:");
            std::env::set_var("YSSA_CARPETA", "sdmc:/switch/yssa");
            std::env::set_var("NO_COLOR", "1");
        }
        // Si algo falla, que quede escrito y la consola vuelva a su menú, en
        // vez de quedarse en la pantalla de error.
        let de_fabrica = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |fallo| {
            de_fabrica(fallo);
            yssa_guardar_registro();
            yssa_salir();
        }));
        // El hilo principal trae poca pila para montar el motor entero.
        match std::thread::Builder::new()
            .name("juego".into())
            .stack_size(16 << 20)
            .spawn(jugar)
        {
            Ok(hilo) => {
                let _ = hilo.join();
            }
            Err(e) => eprintln!("no se pudo abrir el hilo del juego: {e}"),
        }
        yssa_salir();
    }

    /// La única ventana que hay, para que el motor dibuje en ella.
    struct Pantalla(NonNull<c_void>);

    // SAFETY: es un puntero fijo de libnx, que vive lo que el programa y
    // guarda él mismo el turno entre hilos.
    unsafe impl Send for Pantalla {}
    // SAFETY: como arriba.
    unsafe impl Sync for Pantalla {}

    // wgpu no tiene un nombre para esta consola: se usa el de otro sistema
    // que también da un puntero a la ventana y nada más.
    impl HasWindowHandle for Pantalla {
        fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
            let ventana = RawWindowHandle::OhosNdk(OhosNdkWindowHandle::new(self.0));
            // SAFETY: el puntero vale mientras viva el programa.
            Ok(unsafe { WindowHandle::borrow_raw(ventana) })
        }
    }

    impl HasDisplayHandle for Pantalla {
        fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
            let pantalla = RawDisplayHandle::Ohos(OhosDisplayHandle::new());
            // SAFETY: no lleva ningún puntero.
            Ok(unsafe { DisplayHandle::borrow_raw(pantalla) })
        }
    }

    pub(super) fn preparar(app: &mut App) {
        let ventana = NonNull::new(yssa_ventana()).expect("la consola no da ventana");
        let asa = RawHandleWrapper::new(&WindowWrapper::new(Pantalla(ventana)))
            .expect("la ventana no sirve");
        let mut primera = app
            .world_mut()
            .query_filtered::<(Entity, Option<&RawHandleWrapperHolder>), With<PrimaryWindow>>();
        let (entidad, hueco) = primera
            .single(app.world())
            .expect("no hay ventana principal");
        if let Some(hueco) = hueco {
            *hueco.0.lock().expect("la ventana está ocupada") = Some(asa.clone());
        }
        app.world_mut().entity_mut(entidad).insert(asa);
        app.set_runner(llevar);
    }

    /// El bucle del juego.
    fn llevar(mut app: App) -> AppExit {
        while app.plugins_state() == PluginsState::Adding {
            bevy::tasks::tick_global_task_pools_on_main_thread();
        }
        app.finish();
        app.cleanup();
        yssa_guardar_registro();
        let ventana = app
            .world_mut()
            .query_filtered::<Entity, With<PrimaryWindow>>()
            .single(app.world())
            .expect("no hay ventana principal");
        let mut con_foco = true;
        let mut cuadros = 0u32;
        while yssa_sigue() != 0 {
            let foco = yssa_con_foco() != 0;
            if foco != con_foco {
                con_foco = foco;
                if let Some(mut v) = app.world_mut().get_mut::<Window>(ventana) {
                    v.focused = foco;
                }
                app.world_mut().write_message(WindowFocused {
                    window: ventana,
                    focused: foco,
                });
            }
            let mut m = Mando::default();
            if foco {
                // SAFETY: `m` mide lo que el puente espera.
                unsafe { yssa_mando(&mut m) };
            }
            app.world_mut().insert_resource(EstadoDelMando {
                botones: m.botones,
                izquierda: m.izquierda.into(),
                derecha: m.derecha.into(),
            });
            app.update();
            if let Some(fin) = app.should_exit() {
                return fin;
            }
            cuadros = cuadros.wrapping_add(1);
            if cuadros == 1 {
                info!("primer cuadro dibujado");
            }
            if cuadros < 5 || cuadros.is_multiple_of(REGISTRO_CADA) {
                yssa_guardar_registro();
            }
        }
        AppExit::Success
    }
}
