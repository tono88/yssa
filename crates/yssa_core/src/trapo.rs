//! El puzle de la terraza alta: «el trapo».
//!
//! Desde la cámara natural de las grietas del norte el narrador ve el
//! Valle en el tiempo de ellos: una superficie enorme baja despacio,
//! pegada a una extremidad, y va a apoyarse sobre unas rutas. Hay cinco
//! postes de alarma, uno por ruta. Se trata de avisar solo a las rutas
//! donde va a apoyarse, y a tiempo.
//!
//! Regla de todas las cámaras: mirar cuesta, pensar no. Aquí dentro el
//! tiempo solo pasa mientras el narrador anda o toca algo.
//!
//! Las medidas son las de la mesa: x de -11 a 11 y z de -6,5 a 6,5.

use serde::{Deserialize, Serialize};

/// Una ruta del Valle con su poste de alarma.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ruta {
    pub nombre: &'static str,
    /// Dónde está su poste sobre la mesa (x, z).
    pub poste: (f32, f32),
}

pub const RUTAS: [Ruta; 5] = [
    Ruta {
        nombre: "ruta de la bomba",
        poste: (-6.5, -2.2),
    },
    Ruta {
        nombre: "ruta del lindero",
        poste: (-3.0, 2.6),
    },
    Ruta {
        nombre: "ruta de la línea roja",
        poste: (1.5, -1.5),
    },
    Ruta {
        nombre: "ruta de las terrazas bajas",
        poste: (5.0, 2.5),
    },
    Ruta {
        nombre: "ruta del borde",
        poste: (9.0, -4.2),
    },
];

/// Dónde se apoya la superficie y cuánto ocupa (medio ancho, medio fondo).
pub const APOYO: (f32, f32) = (3.5, 0.5);
pub const MEDIA_TELA: (f32, f32) = (4.2, 3.2);
/// De dónde viene, sobre la mesa.
const ORIGEN: (f32, f32) = (-1.0, -1.0);
/// Días del Valle que tarda en bajar del todo.
pub const DIAS_DE_BAJADA: f32 = 4.0;
/// Lo que cuesta encender o apagar una alarma, en días.
pub const COSTE_DE_TOCAR: f32 = 0.04;
/// Una alarma encendida después de este punto de la bajada llega tarde.
const TARDE: f32 = 0.88;
/// Gente de una ruta a la que nadie avisó, y de una a la que se avisó tarde.
const SIN_AVISO: u32 = 40;
const AVISO_TARDIO: u32 = 12;

/// Lo que pasó cuando la superficie se apoyó.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Resultado {
    /// Los que quedaron debajo hasta que se levantó.
    pub atrapados: u32,
    /// Rutas de debajo avisadas a tiempo.
    pub avisadas: u32,
    /// Alarmas que sonaron donde no cayó nada.
    pub falsas: u32,
}

impl Resultado {
    /// Lo que el narrador anota al volver.
    pub fn texto(&self) -> String {
        match (self.atrapados, self.falsas) {
            (0, 0) => "Avisé las rutas a tiempo. No quedó nadie debajo.".into(),
            (0, _) => "No quedó nadie debajo. Pero sonaron alarmas donde no cayó nada, y la próxima vez dudarán.".into(),
            (n, _) => format!("Quedaron {n} bajo la tela hasta que se levantó. Los sacamos uno por uno."),
        }
    }
}

/// Dónde está la superficie en un momento de la bajada.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Postura {
    pub x: f32,
    pub z: f32,
    /// Altura sobre la mesa.
    pub altura: f32,
    /// De 0 (arriba) a 1 (apoyada); sigue creciendo cuando se levanta.
    pub avance: f32,
}

/// El estado del puzle. Se conserva entre visitas a la cámara.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Trapo {
    /// Días del Valle que han pasado desde la primera mirada.
    pub dias: f32,
    /// En qué punto de la bajada se encendió cada alarma, si está encendida.
    pub alarmas: [Option<f32>; 5],
    pub resultado: Option<Resultado>,
}

fn mezcla(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// ¿Queda este punto de la mesa debajo de la superficie cuando se apoya?
pub fn bajo_la_tela((x, z): (f32, f32)) -> bool {
    (x - APOYO.0).abs() < MEDIA_TELA.0 && (z - APOYO.1).abs() < MEDIA_TELA.1
}

impl Trapo {
    pub fn avance(&self) -> f32 {
        self.dias / DIAS_DE_BAJADA
    }

    pub fn postura(&self) -> Postura {
        let avance = self.avance();
        let t = avance.clamp(0.0, 1.0);
        let suave = t * t * (3.0 - 2.0 * t);
        // Después de apoyarse un rato, se levanta sola.
        let sube = ((avance - 1.12) / 0.3).clamp(0.0, 1.0);
        Postura {
            x: mezcla(ORIGEN.0, APOYO.0, suave),
            z: mezcla(ORIGEN.1, APOYO.1, suave),
            altura: 9.0 * (1.0 - t) + 0.25 + sube * sube * 11.0,
            avance,
        }
    }

    /// Enciende o apaga la alarma de una ruta. Tocar cuesta un momento.
    /// Devuelve si quedó encendida; después de apoyarse ya no se puede.
    pub fn alternar(&mut self, ruta: usize) -> Option<bool> {
        if self.resultado.is_some() || ruta >= RUTAS.len() {
            return None;
        }
        self.alarmas[ruta] = match self.alarmas[ruta] {
            Some(_) => None,
            None => Some(self.avance().max(0.001)),
        };
        Some(self.alarmas[ruta].is_some())
    }

    /// Pasan `dias` del Valle. Si en ese rato la superficie se apoya,
    /// devuelve lo que pasó (una sola vez).
    pub fn pasar(&mut self, dias: f32) -> Option<Resultado> {
        self.dias += dias.max(0.0);
        if self.resultado.is_some() || self.avance() < 1.0 {
            return None;
        }
        let mut r = Resultado::default();
        for (ruta, alarma) in RUTAS.iter().zip(self.alarmas) {
            match (bajo_la_tela(ruta.poste), alarma) {
                (true, None) => r.atrapados += SIN_AVISO,
                (true, Some(cuando)) if cuando > TARDE => r.atrapados += AVISO_TARDIO,
                (true, Some(_)) => r.avisadas += 1,
                (false, Some(_)) => r.falsas += 1,
                (false, None) => {}
            }
        }
        self.resultado = Some(r);
        self.resultado
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn debajo() -> Vec<usize> {
        (0..RUTAS.len())
            .filter(|i| bajo_la_tela(RUTAS[*i].poste))
            .collect()
    }

    #[test]
    fn la_tela_baja_despacio_se_apoya_y_se_levanta() {
        let mut t = Trapo::default();
        let arriba = t.postura();
        assert!(arriba.altura > 9.0);
        t.pasar(DIAS_DE_BAJADA / 2.0);
        let media = t.postura();
        assert!(media.altura < arriba.altura && media.altura > 1.0);
        t.pasar(DIAS_DE_BAJADA / 2.0);
        let apoyada = t.postura();
        assert!(apoyada.altura < 0.3);
        assert!((apoyada.x - APOYO.0).abs() < 0.01 && (apoyada.z - APOYO.1).abs() < 0.01);
        t.pasar(DIAS_DE_BAJADA);
        assert!(t.postura().altura > 9.0, "se levanta sola");
    }

    #[test]
    fn sin_avisar_a_nadie_quedan_debajo_dos_rutas() {
        assert_eq!(debajo().len(), 2);
        let mut t = Trapo::default();
        assert_eq!(t.pasar(1.0), None);
        let r = t.pasar(DIAS_DE_BAJADA).unwrap();
        assert_eq!(r.atrapados, 2 * SIN_AVISO);
        assert_eq!((r.avisadas, r.falsas), (0, 0));
        assert!(r.texto().contains("80"));
        // Solo se cuenta una vez, y ya no se puede tocar nada.
        assert_eq!(t.pasar(1.0), None);
        assert_eq!(t.alternar(0), None);
    }

    #[test]
    fn avisar_a_tiempo_solo_a_las_de_debajo_no_deja_a_nadie() {
        let mut t = Trapo::default();
        t.pasar(1.0);
        for i in debajo() {
            assert_eq!(t.alternar(i), Some(true));
        }
        let r = t.pasar(DIAS_DE_BAJADA).unwrap();
        assert_eq!(
            r,
            Resultado {
                atrapados: 0,
                avisadas: 2,
                falsas: 0
            }
        );
        assert!(r.texto().contains("a tiempo"));
    }

    #[test]
    fn avisar_tarde_o_a_quien_no_toca_tiene_precio() {
        let mut t = Trapo::default();
        // Una alarma falsa, que luego se apaga, y otra que se queda.
        let fuera: Vec<usize> = (0..RUTAS.len()).filter(|i| !debajo().contains(i)).collect();
        assert_eq!(t.alternar(fuera[0]), Some(true));
        assert_eq!(t.alternar(fuera[0]), Some(false));
        assert_eq!(t.alternar(fuera[1]), Some(true));
        // Casi al final se avisa a una de las de debajo: llega tarde.
        t.pasar(DIAS_DE_BAJADA * 0.95);
        t.alternar(debajo()[0]);
        let r = t.pasar(DIAS_DE_BAJADA).unwrap();
        assert_eq!(r.atrapados, AVISO_TARDIO + SIN_AVISO);
        assert_eq!(r.falsas, 1);
    }
}
