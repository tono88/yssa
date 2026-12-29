//! Lo que está encendido: los pilotos, las lumbres, las agujas y las
//! ventanas del Valle, y a qué ritmo vive cada cosa.
//!
//! Qué hay y dónde está en `assets/mapas/encendido.ron`. Aquí se decide
//! cuánto alumbra cada luz en cada instante. Nada llega a fogonazo: toda luz
//! sube y baja poco a poco, y nunca más de dos veces por segundo.

use serde::Deserialize;

/// Cómo alumbra una luz.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub enum Ritmo {
    /// Encendida, con el temblor justo para que no parezca pintada.
    Fijo,
    /// Sube y baja en estos segundos.
    Late(f32),
    /// Un destello corto y suave cada tantos segundos.
    Destello(f32),
    /// Una lumbre: nunca dos veces igual.
    Lumbre,
    /// Encendida, pero de vez en cuando le falta el pulso.
    Titubea,
    /// La luz `puesto` de una fila de `de` que se van encendiendo una tras
    /// otra; la fila entera tarda `cada` segundos.
    Corre { puesto: u8, de: u8, cada: f32 },
}

fn suave(u: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// Un número entre 0 y 1, siempre el mismo para la misma semilla.
pub fn azar(n: f32) -> f32 {
    ((n * 12.9898 + 4.137).sin() * 43_758.547).rem_euclid(1.0)
}

/// Un azar que cambia sin saltos: pasa por un valor nuevo cada segundo.
fn vaiven(t: f32, semilla: f32) -> f32 {
    let paso = t.floor();
    // Lejos del cero, `paso + semilla` pierde decimales: se da la vuelta.
    let en = |p: f32| azar(p.rem_euclid(1024.0) + semilla * 57.0);
    let (a, b) = (en(paso), en(paso + 1.0));
    a + (b - a) * suave(t - paso)
}

impl Ritmo {
    /// Cuánto alumbra, de 0 a 1, a los `t` segundos. `semilla` (de 0 a 1)
    /// hace que dos luces iguales no vayan a la vez.
    pub fn cuanto(self, t: f32, semilla: f32) -> f32 {
        let vuelta = |cada: f32| (t / cada + semilla).rem_euclid(1.0);
        match self {
            Ritmo::Fijo => 0.90 + 0.10 * vaiven(t * 0.9, semilla),
            Ritmo::Late(cada) => {
                let u = 0.5 - 0.5 * (vuelta(cada) * std::f32::consts::TAU).cos();
                0.25 + 0.75 * suave(u)
            }
            Ritmo::Destello(cada) => {
                // Medio segundo en total, y el resto apenas un rescoldo.
                let s = vuelta(cada) * cada;
                0.12 + 0.88 * suave(s / 0.18) * (1.0 - suave((s - 0.24) / 0.4))
            }
            Ritmo::Lumbre => {
                0.62 + 0.26 * vaiven(t * 1.7, semilla) + 0.12 * vaiven(t * 3.1, semilla + 0.4)
            }
            Ritmo::Titubea => {
                let falta = vaiven(t * 0.45, semilla);
                let hondo = suave((falta - 0.72) / 0.12);
                0.95 - 0.70 * hondo * vaiven(t * 3.0, semilla + 0.2)
            }
            Ritmo::Corre { puesto, de, cada } => {
                let de = f32::from(de.max(1));
                let va = (t / cada).rem_euclid(1.0) * de;
                let detras = (va - f32::from(puesto)).rem_euclid(de);
                // La que toca se enciende deprisa y se va apagando detrás.
                let llega = suave(detras / 0.7);
                let se_va = 1.0 - suave((detras - 0.7) / 3.2);
                0.16 + 0.84 * llega * se_va
            }
        }
    }

    /// Lo que alumbra con el movimiento reducido: encendida y quieta.
    pub fn quieto(self) -> f32 {
        match self {
            Ritmo::Corre { .. } | Ritmo::Destello(_) => 0.5,
            _ => 0.85,
        }
    }
}

/// Cuándo se enciende una luz.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
pub enum Cuando {
    #[default]
    Siempre,
    /// Al caer la luz.
    DeNoche,
}

/// Algo que vive en una hoja del mapa. Los sitios van en px de la hoja; los
/// ángulos, en grados desde lo alto y hacia la derecha.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub enum Cosa {
    /// Una luz: su color, lo que mide ella y lo que mide su resplandor.
    Luz {
        en: (f32, f32),
        color: (f32, f32, f32),
        mide: (f32, f32),
        halo: f32,
        ritmo: Ritmo,
        #[serde(default)]
        cuando: Cuando,
    },
    /// La aguja de una esfera, que busca su sitio y tiembla.
    Aguja {
        en: (f32, f32),
        largo: f32,
        angulo: f32,
        tiembla: f32,
    },
    /// Un reloj de pared, en hora.
    Reloj { en: (f32, f32), radio: f32 },
    /// Un volante visto de lado: tres muescas que dan vueltas.
    Volante {
        en: (f32, f32),
        radio: (f32, f32),
        vuelta: f32,
    },
    /// El vaho de una olla.
    Vaho { en: (f32, f32) },
    /// Un cable por el que pasan señales.
    Cable {
        puntos: Vec<(f32, f32)>,
        color: (f32, f32, f32),
        cada: f32,
    },
}

/// Lo encendido de una hoja, y en qué círculos lo está.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Grupo {
    /// La hoja del mapa, por su carpeta.
    pub hoja: String,
    pub nombre: String,
    pub desde: u8,
    pub hasta: u8,
    pub cosas: Vec<Cosa>,
}

pub fn leer(texto: &str) -> Result<Vec<Grupo>, ron::error::SpannedError> {
    ron::from_str(texto)
}

/// El punto de una línea quebrada a la parte `u` (de 0 a 1) de su largo.
pub fn en_la_linea(puntos: &[(f32, f32)], u: f32) -> (f32, f32) {
    let largo = |t: &[(f32, f32)]| (t[1].0 - t[0].0).hypot(t[1].1 - t[0].1);
    let total: f32 = puntos.windows(2).map(largo).sum();
    let mut falta = total * u.clamp(0.0, 1.0);
    for t in puntos.windows(2) {
        let l = largo(t);
        if falta <= l && l > 0.0 {
            let k = falta / l;
            return (
                t[0].0 + (t[1].0 - t[0].0) * k,
                t[0].1 + (t[1].1 - t[0].1) * k,
            );
        }
        falta -= l;
    }
    puntos.last().copied().unwrap_or_default()
}

/// Hacia dónde apunta una aguja: su sitio, un temblor continuo y, de vez en
/// cuando, un tirón del que vuelve.
pub fn aguja(angulo: f32, tiembla: f32, t: f32, semilla: f32) -> f32 {
    let deriva = vaiven(t * 0.35, semilla) - 0.5;
    let temblor = vaiven(t * 2.6, semilla + 0.3) - 0.5;
    let tiron = suave((vaiven(t * 0.5, semilla + 0.7) - 0.8) / 0.15);
    angulo + tiembla * (deriva + 0.35 * temblor + 0.8 * tiron)
}

/// Cuánto alumbra una ventana a una hora del día (de 0 a 24). Cada una se
/// enciende y se apaga cuando le toca, y donde siempre hay alguien queda
/// una luz toda la noche.
pub fn ventana(hora: f32, semilla: f32, vela: bool) -> f32 {
    // De las 18:20 a las 20:20 se van encendiendo.
    let enciende = 18.33 + 2.0 * azar(semilla * 91.0);
    let apaga = if vela {
        30.2
    } else {
        21.6 + 3.2 * azar(semilla * 37.0 + 5.0)
    };
    // Pasada la medianoche se sigue contando el mismo anochecer.
    let hora = if hora < 12.0 { hora + 24.0 } else { hora };
    suave((hora - enciende) / 0.12) * (1.0 - suave((hora - apaga) / 0.12))
}

#[cfg(test)]
mod tests {
    use super::*;

    const RITMOS: [Ritmo; 6] = [
        Ritmo::Fijo,
        Ritmo::Late(3.0),
        Ritmo::Destello(4.0),
        Ritmo::Lumbre,
        Ritmo::Titubea,
        Ritmo::Corre {
            puesto: 2,
            de: 14,
            cada: 7.0,
        },
    ];

    fn datos() -> Vec<Grupo> {
        leer(include_str!("../../../assets/mapas/encendido.ron")).expect("encendido.ron")
    }

    #[test]
    fn ninguna_luz_da_fogonazos() {
        for r in RITMOS {
            let mut antes = r.cuanto(0.0, 0.3);
            for i in 1..6000 {
                let ahora = r.cuanto(i as f32 / 60.0, 0.3);
                assert!((0.0..=1.0001).contains(&ahora), "{r:?}: {ahora}");
                assert!((ahora - antes).abs() < 0.2, "{r:?} salta en {i}");
                antes = ahora;
            }
        }
    }

    #[test]
    fn todas_se_mueven_y_dos_iguales_no_van_a_la_vez() {
        for r in RITMOS {
            let v: Vec<f32> = (0..900).map(|i| r.cuanto(i as f32 / 30.0, 0.3)).collect();
            let (a, b) = v
                .iter()
                .fold((1.0f32, 0.0f32), |(a, b), x| (a.min(*x), b.max(*x)));
            assert!(b - a > 0.04, "{r:?} parece pintada");
        }
        let r = Ritmo::Lumbre;
        assert!((0..40).any(|i| (r.cuanto(i as f32, 0.1) - r.cuanto(i as f32, 0.6)).abs() > 0.1));
    }

    #[test]
    fn la_fila_se_enciende_en_orden() {
        let pico = |puesto| {
            let r = Ritmo::Corre {
                puesto,
                de: 14,
                cada: 14.0,
            };
            (0..1400)
                .max_by(|a, b| {
                    let v = |i: &i32| r.cuanto(*i as f32 / 100.0, 0.0);
                    v(a).total_cmp(&v(b))
                })
                .unwrap()
        };
        assert!(pico(0) < pico(1) && pico(1) < pico(5) && pico(5) < pico(12));
    }

    #[test]
    fn las_ventanas_se_encienden_una_a_una_y_se_apagan_al_dormir() {
        let encendidas = |hora: f32| {
            (0..60)
                .filter(|i| ventana(hora, *i as f32 / 60.0, false) > 0.5)
                .count()
        };
        assert_eq!(encendidas(13.0), 0);
        let (pronto, luego, plena) = (encendidas(18.8), encendidas(19.4), encendidas(20.8));
        assert!(0 < pronto && pronto < luego && luego < plena && plena == 60);
        assert_eq!(encendidas(3.0), 0);
        // Donde siempre hay alguien, la luz aguanta hasta el alba.
        assert!(ventana(3.0, 0.4, true) > 0.9);
        assert_eq!(ventana(7.0, 0.4, true), 0.0);
    }

    #[test]
    fn la_senal_recorre_el_cable_de_punta_a_punta() {
        let cable = [(0.0, 0.0), (10.0, 0.0), (10.0, 30.0)];
        assert_eq!(en_la_linea(&cable, 0.0), (0.0, 0.0));
        assert_eq!(en_la_linea(&cable, 0.25), (10.0, 0.0));
        assert_eq!(en_la_linea(&cable, 1.0), (10.0, 30.0));
    }

    #[test]
    fn la_aguja_no_se_va_de_su_sitio() {
        for i in 0..4000 {
            let a = aguja(30.0, 10.0, i as f32 * 0.05, 0.2);
            assert!((a - 30.0).abs() < 16.0, "{a}");
        }
    }

    #[test]
    fn cada_grupo_esta_en_una_hoja_que_existe_y_cae_dentro() {
        let hojas = [
            ("valle_c0", (4096.0, 2560.0)),
            ("poniente", (2048.0, 1280.0)),
            ("meseta", (2048.0, 1280.0)),
            ("interiores", (3840.0, 1920.0)),
        ];
        for g in datos() {
            let (_, (w, h)) = *hojas
                .iter()
                .find(|(n, _)| *n == g.hoja)
                .unwrap_or_else(|| panic!("no hay hoja «{}»", g.hoja));
            assert!(g.desde <= g.hasta && g.hasta <= 6 && !g.cosas.is_empty());
            for c in &g.cosas {
                let puntos = match c {
                    Cosa::Luz { en, .. }
                    | Cosa::Aguja { en, .. }
                    | Cosa::Reloj { en, .. }
                    | Cosa::Volante { en, .. }
                    | Cosa::Vaho { en } => vec![*en],
                    Cosa::Cable { puntos, .. } => puntos.clone(),
                };
                for (x, y) in puntos {
                    assert!(
                        x > 0.0 && y > 0.0 && x < w && y < h,
                        "{}: ({x}, {y})",
                        g.nombre
                    );
                }
            }
        }
    }
}
