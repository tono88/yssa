//! Cinemáticas: una al pasar de cada círculo al siguiente, algunas al vivir
//! algo que no se olvida y una al llegar al final del libro.
//!
//! Todas se cuentan igual que la llegada al Valle (`portada.rs`): el vapor se
//! cierra sobre el juego, se ve una toma hecha con planos pintados a distinta
//! hondura (`assets/arte/cinematicas/`, los hace
//! `tools/arte/cinematicas/cinematicas.py`), y el vapor se abre otra vez sobre
//! el mapa. Lo que se lee son frases del libro, tal como están en él.
//!
//! Para añadir una basta con otra entrada en `TOMAS`. El cambio de círculo
//! ocurre debajo del vapor (`circulos::seguir_la_trama`).
//!
//! Se saltan con Enter, Esc o la barra. Con el movimiento reducido la cámara
//! no se mueve. Quien prueba las quita con `?portada=0` o `?cine=0`, y ve una
//! al entrar con `?cine=<nombre>`.
//!
//! Para que vayan ligeras: seis planos grandes a la vez como mucho, y solo se
//! cargan los de la que toca. Mientras se ve, no se pinta el juego de debajo.

use std::f32::consts::{PI, TAU};
use std::time::Duration;

use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;

use crate::interfaz::{Letra, Movimiento, Pausa, Piezas};
use crate::portada::{self, CAPA, CamaraDeFrente, Portada, asoma, suave};
use crate::teclas::Pulsadas;
use crate::valle::{Dialogo, Juego, Paneles, Vista, parametro};

pub struct CinematicasPlugin;

impl Plugin for CinematicasPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PreUpdate,
            rodar
                .after(crate::teclas::leer)
                .before(crate::interfaz::atender_pausa),
        )
        .add_systems(
            Update,
            (
                pedir_las_de_los_logros,
                montar,
                mover_las_piezas,
                escribir_la_cita,
            )
                .chain(),
        );
    }
}

// --- qué se cuenta y cuándo --------------------------------------------------

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Cuando {
    /// Al pasar a este círculo, antes de leer su hoja.
    AlPasarA(u8),
    /// Cuando acaban de decirse las líneas de esta escena del guion.
    TrasLaEscena(&'static str),
    /// Al llegar al final del libro, antes de la última página.
    AlFinal,
}

struct Toma {
    nombre: &'static str,
    cuando: Cuando,
    /// Segundos entre que el vapor tapa el juego y vuelve a taparlo.
    dura: f32,
    /// Cuánto entra la cámara y cuánto se corre de lado, de punta a punta.
    entra: f32,
    corre: f32,
    /// La letra va en claro, para las tomas de noche.
    de_noche: bool,
    /// Cuántas pistas de la música suenan.
    pistas: usize,
    /// Desde cuándo, hasta cuándo y qué se lee. Citas literales.
    citas: &'static [(f32, f32, &'static str)],
    piezas: &'static [Pieza],
}

/// Una lámina, o varias copias de la misma, en su sitio de la toma.
struct Pieza {
    /// Dentro de `assets/arte/`, sin la extensión.
    archivo: &'static str,
    hondura: f32,
    /// El centro y el ancho, en px de una lámina de 1920 × 1200.
    sitio: (f32, f32),
    ancho: f32,
    copias: usize,
    /// Si la imagen trae varios dibujos: columnas, filas y la fila que toca.
    /// La columna va rotando con las copias.
    trozo: Option<(u32, u32, u32)>,
    /// Cómo está en cada momento.
    vive: fn(Momento) -> Aire,
}

#[derive(Clone, Copy)]
struct Momento {
    /// Segundos de toma.
    t: f32,
    /// Qué copia es.
    i: f32,
}

/// Lo que cambia en una pieza de un momento a otro.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Aire {
    corre: (f32, f32),
    escala: f32,
    giro: f32,
    alfa: f32,
    tinte: (f32, f32, f32),
}

const EN_CALMA: Aire = Aire {
    corre: (0.0, 0.0),
    escala: 1.0,
    giro: 0.0,
    alfa: 1.0,
    tinte: (1.0, 1.0, 1.0),
};

/// Un plano entero y quieto; lo demás se cambia encima.
const fn plano(archivo: &'static str, hondura: f32) -> Pieza {
    Pieza {
        archivo,
        hondura,
        sitio: (960.0, 600.0),
        ancho: 1920.0,
        copias: 1,
        trozo: None,
        vive: |_| EN_CALMA,
    }
}

const fn tinte(r: f32, g: f32, b: f32) -> Aire {
    Aire {
        tinte: (r, g, b),
        ..EN_CALMA
    }
}

const fn alfa(alfa: f32) -> Aire {
    Aire { alfa, ..EN_CALMA }
}

/// Un número entre 0 y 1, siempre el mismo para la misma copia.
fn azar(i: f32, n: u32) -> f32 {
    // Bien revuelto: con un paso fijo, las copias saldrían en fila.
    let mut h = (i as u32 + 1).wrapping_mul(0x9e37_79b9) ^ n.wrapping_mul(0x85eb_ca6b);
    h = (h ^ (h >> 15)).wrapping_mul(0x2c1b_3c6d);
    h = (h ^ (h >> 12)).wrapping_mul(0x297a_2d39);
    ((h ^ (h >> 15)) >> 8) as f32 / 16_777_216.0
}

/// Motas de luz que suben despacio por toda la toma.
const fn motas(hondura: f32, copias: usize) -> Pieza {
    Pieza {
        ancho: 34.0,
        copias,
        vive: |m| {
            let alto = (azar(m.i, 2) + m.t * (0.010 + 0.014 * azar(m.i, 3))).fract();
            Aire {
                corre: (
                    (azar(m.i, 1) - 0.5) * 1900.0 + 24.0 * (m.t * 0.5 + m.i).sin(),
                    500.0 - 1000.0 * alto,
                ),
                escala: 0.6 + 0.9 * azar(m.i, 4),
                alfa: 0.8 * (alto * PI).sin(),
                ..EN_CALMA
            }
        },
        ..plano("arte/portada/mota", hondura)
    }
}

/// De día a noche en la toma de los días: cuatro vueltas, sin parpadeos.
fn noche_de(t: f32) -> f32 {
    0.5 - 0.5 * (TAU * t / DIA).cos()
}
const DIA: f32 = 3.6;

fn con_la_hora(t: f32) -> Aire {
    let n = noche_de(t);
    tinte(1.0 - 0.60 * n, 1.0 - 0.58 * n, 1.0 - 0.34 * n)
}

/// Cuándo se levanta cada una de las siete copias de una hilera: primero los
/// de los extremos, después los del centro.
fn le_toca(i: f32) -> f32 {
    (3.0 - (i - 3.0).abs()) * 0.75 + 0.5 * azar(i, 9)
}

/// Dónde está cada copia en su hilera.
const fn en_la_hilera(i: f32, paso: f32) -> f32 {
    (i - 3.0) * paso
}

/// De árbol a persona. `de_pie` va de 0 a 1.
fn como_arbol(x: f32, de_pie: f32) -> Aire {
    Aire {
        corre: (x, 0.0),
        alfa: 1.0 - suave((de_pie - 0.25) / 0.6),
        ..EN_CALMA
    }
}

fn como_persona(x: f32, de_pie: f32, mece: f32) -> Aire {
    Aire {
        // Se dobla y vuelve a enderezarse.
        corre: (x, 34.0 * (de_pie * PI).sin()),
        escala: 1.0 - 0.10 * (de_pie * PI).sin(),
        giro: 0.02 * mece * de_pie,
        alfa: suave(de_pie / 0.6),
        ..EN_CALMA
    }
}

const GIGANTES: &str = "arte/cinematicas/gigantes";

const fn hilera(fila: u32, hondura: f32, y: f32, ancho: f32, vive: fn(Momento) -> Aire) -> Pieza {
    Pieza {
        sitio: (960.0, y),
        ancho,
        copias: 7,
        trozo: Some((3, 2, fila)),
        vive,
        ..plano(GIGANTES, hondura)
    }
}

/// Las ondas que salen de la cámara de ensayos, al ritmo de ellos.
const fn ondas(hondura: f32, ancho: f32) -> Pieza {
    Pieza {
        sitio: (960.0, 590.0),
        ancho,
        copias: 4,
        vive: |m| {
            let f = (m.t * 0.24 + m.i / 4.0).fract();
            Aire {
                escala: 0.15 + 1.5 * f,
                alfa: 0.62 * (f * PI).sin(),
                ..EN_CALMA
            }
        },
        ..plano("arte/cinematicas/anillo", hondura)
    }
}

const TOMAS: [Toma; 12] = [
    // Ari siembra al pie del grande y escucha.
    Toma {
        nombre: "escucha",
        cuando: Cuando::TrasLaEscena("terreno_escucho"),
        dura: 14.0,
        entra: 0.75,
        corre: 0.5,
        de_noche: false,
        pistas: 2,
        citas: &[
            (1.8, 5.6, "Acerqué también las manos. No oí nada."),
            (
                6.4,
                12.6,
                "Sentí, tal vez, una vibración tan lenta que podía ser la del suelo,\nla de los motores de la galería cercana o la de mi propia sangre.",
            ),
        ],
        piezas: &[
            plano("arte/portada/cielo", 60.0),
            plano("arte/portada/lejos", 14.0),
            motas(6.0, 14),
            plano("arte/cinematicas/escucha", 3.0),
            // La vibración: tan lenta que casi no se ve.
            Pieza {
                sitio: (1180.0, 760.0),
                ancho: 620.0,
                copias: 3,
                vive: |m| {
                    let f = (m.t * 0.13 + m.i / 3.0).fract();
                    Aire {
                        escala: 0.2 + 1.6 * f,
                        alfa: 0.34 * (f * PI).sin(),
                        ..EN_CALMA
                    }
                },
                ..plano("arte/cinematicas/anillo", 2.99)
            },
            Pieza {
                sitio: (560.0, 925.0),
                ancho: 150.0,
                vive: |m| Aire {
                    giro: 0.02 * (m.t * 1.1).sin(),
                    ..EN_CALMA
                },
                ..plano("arte/cinematicas/arbolito", 2.98)
            },
            Pieza {
                vive: |m| Aire {
                    corre: (9.0 * (m.t * 0.7).sin(), 5.0 * (m.t * 0.9).cos()),
                    ..EN_CALMA
                },
                ..plano("arte/portada/hojas", 1.6)
            },
        ],
    },
    // Círculo 1, Los relojes: a través del reloj viejo, el bosque bajo techo.
    Toma {
        nombre: "relojes",
        cuando: Cuando::AlPasarA(1),
        dura: 18.0,
        entra: 2.5,
        corre: 0.25,
        de_noche: false,
        pistas: 3,
        citas: &[
            (1.4, 4.6, "Le di cuerda en el vehículo. Funcionaba."),
            (9.2, 12.4, "Los árboles, muy lentamente, estaban cambiando."),
            (
                13.0,
                16.6,
                "…como una onda que recorre\nun campo de cultivo.",
            ),
        ],
        piezas: &[
            plano("arte/cinematicas/sala", 12.0),
            Pieza {
                vive: |m| Aire {
                    corre: (12.0 * (m.t * 0.42).sin(), 0.0),
                    giro: 0.006 * (m.t * 0.42).sin(),
                    ..EN_CALMA
                },
                ancho: 2040.0,
                ..plano("arte/cinematicas/hilera_lejos", 8.0)
            },
            Pieza {
                vive: |m| Aire {
                    corre: (16.0 * (m.t * 0.42 - 1.1).sin(), 0.0),
                    giro: 0.007 * (m.t * 0.42 - 1.1).sin(),
                    ..EN_CALMA
                },
                ancho: 2080.0,
                ..plano("arte/cinematicas/hilera_cerca", 5.6)
            },
            plano("arte/cinematicas/mirador", 4.4),
            motas(4.0, 16),
            Pieza {
                sitio: (960.0, 600.0),
                ancho: 1200.0,
                ..plano("arte/cinematicas/reloj", 1.8)
            },
            // La larga y la corta. Giran alrededor del centro de la esfera.
            Pieza {
                sitio: (960.0, 660.0),
                ancho: 96.0,
                vive: |m| Aire {
                    giro: -0.9
                        - 0.10 * (m.t * 2.0).floor()
                        - 0.10 * suave((m.t * 2.0).fract() * 4.0),
                    escala: 0.62,
                    ..EN_CALMA
                },
                ..plano("arte/cinematicas/manecilla", 1.79)
            },
            Pieza {
                sitio: (960.0, 660.0),
                ancho: 96.0,
                vive: |m| Aire {
                    giro: 1.0 - 0.012 * m.t,
                    escala: 0.42,
                    ..EN_CALMA
                },
                ..plano("arte/cinematicas/manecilla", 1.78)
            },
        ],
    },
    // Círculo 2, El aplauso: del sótano al bosque, con su propio ritmo.
    Toma {
        nombre: "ritmo",
        cuando: Cuando::AlPasarA(2),
        dura: 17.0,
        entra: 3.0,
        corre: 0.2,
        de_noche: true,
        pistas: 4,
        citas: &[
            (1.8, 5.4, "A partir de esa noche, todo se aceleró."),
            (
                9.6,
                15.2,
                "Un segundo en la escala de aquellas formaciones\nequivaldría a más de once días de la nuestra.",
            ),
        ],
        piezas: &[
            Pieza {
                vive: |_| tinte(0.46, 0.44, 0.68),
                ..plano("arte/cinematicas/sala", 14.0)
            },
            Pieza {
                vive: |_| tinte(0.46, 0.42, 0.66),
                ..plano("arte/cinematicas/hilera_lejos", 9.0)
            },
            ondas(8.0, 1500.0),
            Pieza {
                vive: |_| tinte(0.38, 0.34, 0.56),
                ..plano("arte/cinematicas/hilera_cerca", 6.2)
            },
            plano("arte/cinematicas/sotano", 2.5),
            ondas(2.49, 900.0),
        ],
    },
    // La Fiesta de la Luz.
    Toma {
        nombre: "lamparas",
        cuando: Cuando::TrasLaEscena("fiesta_lamparas"),
        dura: 17.0,
        entra: 0.55,
        corre: 0.2,
        de_noche: true,
        pistas: 5,
        citas: &[
            (
                1.8,
                8.0,
                "Las dejaron subir hacia la bóveda, cientos de luces pequeñas\nque se elevaban despacio, temblando en las corrientes de aire.",
            ),
            (
                10.2,
                14.8,
                "Las lámparas siguieron subiendo\nhasta que no se vio ninguna.",
            ),
        ],
        piezas: &[
            plano("arte/cinematicas/noche", 10.0),
            Pieza {
                ancho: 60.0,
                copias: 56,
                ..lamparas(8.0)
            },
            Pieza {
                ancho: 110.0,
                copias: 32,
                ..lamparas(5.0)
            },
            Pieza {
                ancho: 190.0,
                copias: 9,
                ..lamparas(3.0)
            },
            plano("arte/cinematicas/familia_de_noche", 2.4),
        ],
    },
    // Círculo 3, Tres destellos: lo que abajo dura un aplauso.
    Toma {
        nombre: "dias",
        cuando: Cuando::AlPasarA(3),
        dura: 18.0,
        entra: 0.5,
        corre: 0.35,
        de_noche: true,
        pistas: 4,
        citas: &[
            (
                1.8,
                5.8,
                "El aplauso, desde dentro de la cápsula,\nduraba lo que dura un aplauso.",
            ),
            (
                6.6,
                12.4,
                "Afuera, en el mirador de Emil, en la casa de Orla,\nen el terreno donde Ari medía su árbol, duraría semanas.",
            ),
            (13.4, 16.6, "No pensé en eso entonces."),
        ],
        piezas: &[
            Pieza {
                vive: |m| con_la_hora(m.t),
                ..plano("arte/portada/cielo", 60.0)
            },
            Pieza {
                vive: |m| con_la_hora(m.t),
                ..plano("arte/portada/medio", 7.5)
            },
            Pieza {
                vive: |m| con_la_hora(m.t),
                ..plano("arte/portada/valle", 5.2)
            },
            Pieza {
                vive: |m| alfa(suave((noche_de(m.t) - 0.35) / 0.5)),
                ..plano("arte/portada/ventanas", 5.19)
            },
            Pieza {
                vive: |m| con_la_hora(m.t),
                ..plano("arte/cinematicas/loma_de_ari", 2.1)
            },
            // El brote crece mientras tanto, y Ari ya no lo alcanza.
            Pieza {
                sitio: (560.0, 990.0),
                ancho: 210.0,
                vive: |m| {
                    let s = 0.75 + 0.95 * suave(m.t / 16.0);
                    Aire {
                        corre: (0.0, -120.0 * s),
                        escala: s,
                        giro: 0.03 * (m.t * 2.3).sin(),
                        ..con_la_hora(m.t)
                    }
                },
                ..plano("arte/cinematicas/arbolito", 2.09)
            },
        ],
    },
    // Los grandes árboles se ponen de pie.
    Toma {
        nombre: "se_levantan",
        cuando: Cuando::TrasLaEscena("doce_segundos"),
        dura: 16.0,
        entra: 0.45,
        corre: 0.4,
        de_noche: false,
        pistas: 5,
        citas: &[
            (
                1.8,
                6.4,
                "Cambiaban de forma con una rapidez\nque al principio me resultó desagradable, casi obscena.",
            ),
            (
                6.8,
                11.4,
                "Vi extremidades que antes confundíamos con ramas\ndesplegarse, alcanzar objetos, recogerlos.",
            ),
            (12.2, 14.6, "Después me quedé muy quieto."),
        ],
        piezas: &[
            plano("arte/cinematicas/sala_pastel", 12.0),
            hilera(0, 8.0, 690.0, 420.0, |m| {
                como_arbol(en_la_hilera(m.i, 290.0), (m.t - 2.4 - le_toca(m.i)) / 1.6)
            }),
            hilera(1, 7.9, 690.0, 420.0, |m| {
                let k = ((m.t - 2.4 - le_toca(m.i)) / 1.6).clamp(0.0, 1.0);
                como_persona(en_la_hilera(m.i, 290.0), k, (m.t * 1.1 + m.i).sin())
            }),
            hilera(0, 4.6, 800.0, 760.0, |m| {
                como_arbol(
                    en_la_hilera(m.i, 420.0) + 150.0,
                    (m.t - 4.4 - le_toca(m.i)) / 1.6,
                )
            }),
            hilera(1, 4.5, 800.0, 760.0, |m| {
                let k = ((m.t - 4.4 - le_toca(m.i)) / 1.6).clamp(0.0, 1.0);
                como_persona(
                    en_la_hilera(m.i, 420.0) + 150.0,
                    k,
                    (m.t * 0.9 + 2.0 * m.i).sin(),
                )
            }),
            Pieza {
                sitio: (420.0, 1070.0),
                ancho: 250.0,
                ..plano("arte/cinematicas/capsula", 2.6)
            },
        ],
    },
    // Círculo 4, La mesa: lo vieron.
    Toma {
        nombre: "me_vio",
        cuando: Cuando::AlPasarA(4),
        dura: 15.0,
        entra: 0.8,
        corre: 0.15,
        de_noche: false,
        pistas: 4,
        citas: &[
            (
                1.8,
                6.0,
                "Esperar, a esa escala, era lo más difícil\nque había hecho en mi vida.",
            ),
            (
                7.6,
                12.4,
                "Cada segundo que esperaba\neran once días para mi familia.",
            ),
        ],
        piezas: &[
            plano("arte/cinematicas/mirada", 6.0),
            // La película que baja y vuelve a levantarse.
            Pieza {
                vive: |m| alfa(asoma(m.t, 3.0, 3.75, 0.2).max(asoma(m.t, 9.4, 10.3, 0.24))),
                ..plano("arte/cinematicas/parpados", 5.99)
            },
            Pieza {
                sitio: (960.0, 985.0),
                ancho: 330.0,
                ..plano("arte/cinematicas/capsula", 2.6)
            },
            // Tres destellos. Una pausa. Tres destellos.
            Pieza {
                sitio: (960.0, 1040.0),
                ancho: 900.0,
                vive: |m| {
                    let u = m.t % 5.0;
                    let luz = [1.2, 2.0, 2.8]
                        .iter()
                        .map(|d| asoma(u, *d, *d + 0.6, 0.28))
                        .fold(0.0, f32::max);
                    alfa(0.95 * luz)
                },
                ..plano("arte/cinematicas/resplandor", 2.5)
            },
        ],
    },
    // La foto del último domingo.
    Toma {
        nombre: "familia",
        cuando: Cuando::TrasLaEscena("familia"),
        dura: 12.5,
        entra: 0.9,
        corre: 0.35,
        de_noche: false,
        pistas: 2,
        citas: &[
            (
                1.8,
                5.8,
                "…una fotografía que Clara había tomado\nen la comida del último domingo.",
            ),
            (7.4, 10.8, "Yo tampoco habría sabido."),
        ],
        piezas: &[
            Pieza {
                vive: |_| tinte(0.90, 0.87, 0.94),
                ..plano("arte/cinematicas/sala_pastel", 12.0)
            },
            Pieza {
                sitio: (960.0, 690.0),
                ancho: 960.0,
                vive: |m| Aire {
                    giro: -0.02 + 0.006 * (m.t * 0.5).sin(),
                    corre: (0.0, 6.0 * (m.t * 0.7).sin()),
                    ..EN_CALMA
                },
                ..plano("arte/cinematicas/foto", 4.0)
            },
            motas(3.0, 12),
        ],
    },
    // Círculo 5, Los árboles de los otros: lo que hay tras la ventana.
    Toma {
        nombre: "verdes",
        cuando: Cuando::AlPasarA(5),
        dura: 16.5,
        entra: 3.0,
        corre: 0.3,
        de_noche: false,
        pistas: 5,
        citas: &[
            (
                1.8,
                5.8,
                "Fue Nora quien rompió el silencio.\nNo con palabras. Con una cámara.",
            ),
            (8.2, 11.4, "Nunca había visto ese color en esa cantidad."),
            (12.0, 15.2, "Aquí el verde lo ocupaba todo."),
        ],
        piezas: &[
            plano("arte/cinematicas/verdes", 9.0),
            motas(5.0, 22),
            plano("arte/cinematicas/ventana", 2.6),
            Pieza {
                sitio: (820.0, 890.0),
                ancho: 170.0,
                ..plano("arte/cinematicas/capsula", 2.59)
            },
        ],
    },
    // Círculo 6, El regreso: la gente se vuelve lenta otra vez.
    Toma {
        nombre: "quietos",
        cuando: Cuando::AlPasarA(6),
        dura: 18.0,
        entra: 0.6,
        corre: 0.3,
        de_noche: false,
        pistas: 3,
        citas: &[
            (
                1.8,
                6.4,
                "Las figuras humanas recuperaron\nlentamente su inmovilidad.",
            ),
            (
                10.6,
                16.4,
                "…con un sol pequeño y quieto en uno de sus extremos,\nque no se apagaría en mucho tiempo.",
            ),
        ],
        piezas: &[
            Pieza {
                vive: |m| alfa(if m.t > 10.5 { 0.0 } else { 1.0 }),
                ..plano("arte/cinematicas/sala_pastel", 12.0)
            },
            Pieza {
                vive: |m| alfa(vuelve_el_bosque(m.t)),
                ..plano("arte/cinematicas/sala", 11.9)
            },
            hilera(1, 4.6, 800.0, 760.0, |m| {
                let k = 1.0 - ((m.t - 2.2 - le_toca(m.i)) / 2.2).clamp(0.0, 1.0);
                como_persona(
                    en_la_hilera(m.i, 420.0) + 150.0,
                    k,
                    (m.t * 0.9 + 2.0 * m.i).sin(),
                )
            }),
            hilera(0, 4.5, 800.0, 760.0, |m| {
                let k = 1.0 - ((m.t - 2.2 - le_toca(m.i)) / 2.2).clamp(0.0, 1.0);
                let mut a = como_arbol(en_la_hilera(m.i, 420.0) + 150.0, k);
                a.alfa *= 1.0 - vuelve_el_bosque(m.t);
                a
            }),
            Pieza {
                vive: |m| alfa(vuelve_el_bosque(m.t)),
                ..plano("arte/cinematicas/hilera_cerca", 4.4)
            },
            Pieza {
                sitio: (1130.0, 640.0),
                ancho: 900.0,
                vive: |m| alfa(suave((m.t - 9.6) / 1.6)),
                ..plano("arte/cinematicas/resplandor", 4.0)
            },
        ],
    },
    // La vela de Ari, al pie del árbol nuevo.
    Toma {
        nombre: "vela",
        cuando: Cuando::TrasLaEscena("la_vela_de_ari"),
        dura: 13.0,
        entra: 0.7,
        corre: 0.25,
        de_noche: true,
        pistas: 2,
        citas: &[(
            2.0,
            8.0,
            "La encendimos al anochecer, al pie del árbol nuevo,\nentre las piedras.",
        )],
        piezas: &[
            Pieza {
                vive: |m| {
                    let v = la_vela(m.t);
                    tinte(0.30 + 0.16 * v, 0.28 + 0.10 * v, 0.50 + 0.04 * v)
                },
                ..plano("arte/cinematicas/patio", 6.0)
            },
            Pieza {
                sitio: (1130.0, 800.0),
                ancho: 260.0,
                vive: |m| {
                    let v = la_vela(m.t);
                    Aire {
                        giro: 0.012 * (m.t * 0.9).sin(),
                        ..tinte(0.42 + 0.40 * v, 0.40 + 0.34 * v, 0.56 + 0.08 * v)
                    }
                },
                ..plano("arte/cinematicas/arbolito", 4.6)
            },
            Pieza {
                sitio: (1230.0, 905.0),
                ancho: 44.0,
                vive: |m| {
                    let v = la_vela(m.t);
                    tinte(0.55 + 0.45 * v, 0.50 + 0.45 * v, 0.62 + 0.28 * v)
                },
                ..plano("arte/cinematicas/vela", 4.5)
            },
            Pieza {
                sitio: (1230.0, 862.0),
                ancho: 1100.0,
                vive: |m| Aire {
                    alfa: 0.8 * la_vela(m.t),
                    escala: 0.94 + 0.04 * (m.t * 5.1).sin() + 0.02 * (m.t * 8.3).sin(),
                    ..EN_CALMA
                },
                ..plano("arte/cinematicas/resplandor", 4.49)
            },
            Pieza {
                sitio: (1560.0, 300.0),
                ancho: 330.0,
                vive: |m| Aire {
                    giro: 0.05 * (m.t * 0.8).sin(),
                    ..EN_CALMA
                },
                ..plano("arte/cinematicas/lampara", 4.4)
            },
            Pieza {
                vive: |m| {
                    let v = la_vela(m.t);
                    tinte(0.46 + 0.22 * v, 0.40 + 0.18 * v, 0.56 + 0.06 * v)
                },
                ..plano("arte/cinematicas/patio_gente", 2.8)
            },
        ],
    },
    // El final del libro: una tarde que ya pasó.
    Toma {
        nombre: "tarde",
        cuando: Cuando::AlFinal,
        dura: 20.0,
        entra: 0.6,
        corre: 0.3,
        de_noche: false,
        pistas: 5,
        citas: &[
            (
                2.0,
                9.0,
                "…nos quedamos mirando cómo la sombra del muro avanzaba por el suelo,\nmuy despacio, como se había corrido siempre la luz de las aberturas altas.",
            ),
            (
                11.0,
                17.4,
                "Que alguien la viera entera, de una vez,\ncomo se ve una tarde que ya pasó.",
            ),
        ],
        piezas: &[
            Pieza {
                vive: |m| {
                    let a = suave(m.t / 19.0);
                    tinte(1.0, 1.0 - 0.10 * a, 1.0 - 0.20 * a)
                },
                ..plano("arte/cinematicas/patio", 6.0)
            },
            Pieza {
                sitio: (1130.0, 690.0),
                ancho: 400.0,
                vive: |m| Aire {
                    giro: 0.012 * (m.t * 0.8).sin(),
                    ..EN_CALMA
                },
                ..plano("arte/cinematicas/arbolito", 4.6)
            },
            Pieza {
                sitio: (960.0, 1090.0),
                ancho: 2300.0,
                vive: |m| Aire {
                    corre: (-1300.0 + 1500.0 * (m.t / 20.0), 0.0),
                    alfa: 1.0,
                    ..EN_CALMA
                },
                ..plano("arte/cinematicas/sombra", 4.5)
            },
            plano("arte/cinematicas/patio_gente", 2.8),
            motas(2.6, 16),
        ],
    },
];

/// Lo encendida que está la vela: dura poco una vela así.
fn la_vela(t: f32) -> f32 {
    suave((t - 1.0) / 1.4).min(1.0 - suave((t - 9.4) / 2.0))
}

/// Al volver, la sala se ve otra vez como la ve el Valle.
fn vuelve_el_bosque(t: f32) -> f32 {
    suave((t - 7.6) / 2.4)
}

/// Una lámpara tras otra, desde la plaza hasta perderse en la oscuridad.
const fn lamparas(hondura: f32) -> Pieza {
    Pieza {
        sitio: (960.0, 900.0),
        vive: |m| {
            let sale = 9.0 * azar(m.i, 1) - 2.5;
            let t = (m.t - sale).max(0.0);
            let sube = t * (78.0 + 60.0 * azar(m.i, 2));
            Aire {
                corre: (
                    (azar(m.i, 3) - 0.5) * 1900.0
                        + 26.0 * (t * (0.5 + 0.4 * azar(m.i, 4)) + m.i).sin(),
                    -sube,
                ),
                // Lejos, cada vez más pequeñas.
                escala: 1.0 - 0.5 * (sube / 1000.0).min(1.0),
                giro: 0.07 * (t * 1.3 + m.i).sin(),
                alfa: suave(t / 0.8) * (1.0 - suave((sube - 560.0) / 380.0)),
                ..EN_CALMA
            }
        },
        ..plano("arte/cinematicas/lampara", hondura)
    }
}

// --- por dónde va ------------------------------------------------------------

/// Lo que tarda el vapor en taparlo todo y en volver a abrirse.
const VAPOR: f32 = 1.3;
/// El menor rato con el juego tapado: debajo cambia el círculo.
const TAPADO: f32 = 0.35;
/// Si las láminas no llegan, no se espera más.
const ESPERA: f32 = 12.0;
/// Quien viene aporreando Enter no se la salta sin querer.
const SIN_QUERER: f32 = 0.9;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Tramo {
    /// El vapor se cierra sobre el juego.
    Cierra,
    Toma,
    /// El vapor se abre sobre el juego.
    Abre,
}

/// Una cinemática en marcha.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Rodaje {
    toma: usize,
    tramo: Tramo,
    /// Segundos en este tramo.
    t: f32,
    cargada: bool,
    saltada: bool,
}

impl Rodaje {
    fn nuevo(toma: usize) -> Rodaje {
        Rodaje {
            toma,
            tramo: Tramo::Cierra,
            t: 0.0,
            cargada: false,
            saltada: false,
        }
    }

    fn dura(&self) -> f32 {
        TOMAS[self.toma].dura
    }

    /// Cuánto tapa el vapor, de 0 a 1.
    pub(crate) fn vapor(&self) -> f32 {
        match self.tramo {
            Tramo::Cierra => suave(self.t / VAPOR),
            // Se saltó antes de abrirse: sigue cerrado.
            Tramo::Toma if self.saltada && self.t < VAPOR => 1.0,
            Tramo::Toma => {
                (1.0 - suave(self.t / VAPOR)).max(suave((self.t - self.dura() + VAPOR) / VAPOR))
            }
            Tramo::Abre => 1.0 - suave(self.t / VAPOR),
        }
    }

    /// Detrás del vapor está el juego, y no la toma.
    pub(crate) fn se_ve_el_juego(&self) -> bool {
        self.tramo != Tramo::Toma
    }

    /// No hace falta pintar el juego. Un poco antes de abrirse el vapor sí,
    /// para que el tirón de la primera vez no se vea.
    pub(crate) fn tapa_el_juego(&self) -> bool {
        self.tramo == Tramo::Toma && self.t > 0.2 && self.dura() - self.t > 0.5
    }

    pub(crate) fn pistas(&self) -> Option<usize> {
        (self.tramo == Tramo::Toma).then(|| TOMAS[self.toma].pistas)
    }

    /// Pasa el tiempo. Devuelve `None` cuando se ha acabado.
    fn avanza(mut self, dt: f32, salta: bool) -> Option<Rodaje> {
        self.t += dt;
        match self.tramo {
            Tramo::Cierra => {
                self.saltada |= salta && self.t > SIN_QUERER;
                if self.t >= VAPOR && (self.cargada || self.saltada || self.t > ESPERA) {
                    // Sin láminas no hay toma: solo pasa el vapor.
                    self.saltada |= !self.cargada;
                    self.tramo = Tramo::Toma;
                    self.t = 0.0;
                }
            }
            Tramo::Toma => {
                if salta && !self.saltada && self.t < self.dura() - VAPOR {
                    self.saltada = true;
                    // Se cierra desde lo que ya tape.
                    if self.t > TAPADO {
                        let abierto = 1.0 - (self.t / VAPOR).min(1.0);
                        self.t = self.dura() - VAPOR * (1.0 - abierto);
                    }
                }
                let entera = self.t >= self.dura();
                if entera || (self.saltada && (TAPADO..VAPOR).contains(&self.t)) {
                    self.tramo = Tramo::Abre;
                    self.t = 0.0;
                }
            }
            Tramo::Abre if self.t >= VAPOR => return None,
            Tramo::Abre => {}
        }
        Some(self)
    }
}

/// Si en esta partida hay cinemáticas.
pub(crate) fn hay() -> bool {
    let cine = parametro("cine");
    let pedida = cine.as_deref().is_some_and(|c| c != "0");
    !cfg!(test)
        && cine.as_deref() != Some("0")
        && (pedida || parametro("portada").as_deref() != Some("0"))
        && std::env::var_os("YSSA_CAPTURAS").is_none()
}

impl Portada {
    /// Empieza la cinemática de este momento, si la tiene.
    fn empezar_cine(&mut self, cuando: Cuando) -> bool {
        if !self.con_cine || self.activa() || self.recogiendo {
            return false;
        }
        self.cine = TOMAS
            .iter()
            .position(|t| t.cuando == cuando)
            .map(Rodaje::nuevo);
        self.cine.is_some()
    }

    /// Para cambiar el juego debajo del vapor: dice que no hasta que el de la
    /// cinemática de este momento lo tapa. Sin cinemática, dice que sí.
    pub(crate) fn ya_tapa(&mut self, cuando: Cuando) -> bool {
        match self.cine {
            Some(c) => TOMAS[c.toma].cuando == cuando && c.tramo == Tramo::Toma,
            None if self.con_cine && self.recogiendo => false,
            None => !self.empezar_cine(cuando),
        }
    }
}

fn rodar(
    time: Res<Time<Real>>,
    mut portada: ResMut<Portada>,
    mut tiempo: ResMut<Time<Virtual>>,
    mut pulsadas: ResMut<Pulsadas>,
    mut teclado: ResMut<ButtonInput<KeyCode>>,
    raton: Res<ButtonInput<MouseButton>>,
    assets: Res<AssetServer>,
    laminas: Option<Res<Laminas>>,
) {
    if portada.recogiendo {
        portada.recogiendo = false;
    }
    let Some(mut cine) = portada.cine else {
        return;
    };
    let salta = pulsadas.alguna(&[
        KeyCode::Enter,
        KeyCode::Space,
        KeyCode::Escape,
        KeyCode::KeyE,
    ]) || raton.just_pressed(MouseButton::Left);
    // Ninguna tecla llega al juego que espera debajo.
    pulsadas.vaciar();
    teclado.reset_all();
    if !cine.cargada && laminas.is_some_and(|l| l.0.iter().all(|i| assets.is_loaded(i.id()))) {
        cine.cargada = true;
    }
    let dt = time.delta().min(Duration::from_secs_f32(0.1)).as_secs_f32();
    portada.vida += dt;
    portada.cine = cine.avanza(dt, salta);
    portada.recogiendo = portada.cine.is_none();
    // El juego está quieto mientras no se ve.
    let quieto = portada.cine.is_some_and(|c| c.tramo != Tramo::Abre);
    if quieto && !tiempo.is_paused() {
        tiempo.pause();
    } else if !quieto && tiempo.is_paused() {
        tiempo.unpause();
    }
}

/// Las escenas del guion que tienen cinemática, una por bit.
fn vividas(juego: &Juego) -> u32 {
    let hechos = &juego.partida.mundo.hechos;
    TOMAS
        .iter()
        .enumerate()
        .filter(|(_, t)| matches!(t.cuando, Cuando::TrasLaEscena(e) if hechos.contains(e)))
        .fold(0, |v, (i, _)| v | 1 << i)
}

fn pedir_las_de_los_logros(
    juego: Res<Juego>,
    vista: Res<Vista>,
    dialogo: Res<Dialogo>,
    paneles: Res<Paneles>,
    pausa: Res<Pausa>,
    guardado: Res<crate::guardado::Guardado>,
    mut portada: ResMut<Portada>,
    mut retomada: Local<bool>,
    mut sabidas: Local<Option<u32>>,
    mut pedida: Local<bool>,
) {
    if !portada.con_cine {
        return;
    }
    // La que pide quien prueba, en cuanto el juego está puesto.
    if !*pedida && portada.lista {
        *pedida = true;
        if let Some(toma) = parametro("cine").and_then(|c| TOMAS.iter().position(|t| t.nombre == c))
        {
            portada.cine = Some(Rodaje::nuevo(toma));
        }
    }
    let ahora = vividas(&juego);
    // Lo que ya traía una partida guardada no se cuenta otra vez.
    let recien = std::mem::replace(&mut *retomada, guardado.retomada) != guardado.retomada;
    if recien || pausa.en_portada() || !portada.lista || portada.antes_de_jugar() {
        *sabidas = Some(ahora);
        return;
    }
    // Quien vuelve atrás lo puede vivir de nuevo.
    let antes = sabidas.unwrap_or(ahora) & ahora;
    *sabidas = Some(antes);
    let nuevas = ahora & !antes;
    // Las últimas líneas se leen antes.
    if nuevas == 0
        || portada.activa()
        || pausa.abierta
        || *vista != Vista::Valle
        || !dialogo.vacio()
        || paneles.a_pantalla_limpia()
    {
        return;
    }
    let i = nuevas.trailing_zeros();
    *sabidas = Some(antes | 1 << i);
    portada.empezar_cine(TOMAS[i as usize].cuando);
}

// --- las láminas -------------------------------------------------------------

/// Las de la toma en marcha: se sueltan al acabar.
#[derive(Resource)]
struct Laminas(Vec<Handle<Image>>);

#[derive(Component)]
struct EnLaToma {
    pieza: usize,
    copia: f32,
}

#[derive(Component)]
struct CitaDeCine;
#[derive(Component)]
struct SaltarElCine;
/// La cámara apagada que se queda con la interfaz del juego.
#[derive(Component)]
struct SinInterfaz;

fn montar(
    mut commands: Commands,
    portada: Res<Portada>,
    assets: Res<AssetServer>,
    piezas: Res<Piezas>,
    laminas: Option<Res<Laminas>>,
    camara: Query<Entity, With<CamaraDeFrente>>,
    en_la_toma: Query<Entity, Or<(With<EnLaToma>, With<SinInterfaz>, With<LetraDeCine>)>>,
) {
    let Some(cine) = portada.cine else {
        if laminas.is_some() {
            commands.remove_resource::<Laminas>();
        }
        return;
    };
    let toma = &TOMAS[cine.toma];
    if laminas.is_none() && cine.tramo == Tramo::Cierra {
        // Primero el vapor; las láminas llegan mientras se cierra.
        portada::echar_el_vapor(&mut commands, &assets);
        let mut v = vec![assets.load("arte/portada/bruma.png")];
        v.extend(
            toma.piezas
                .iter()
                .map(|p| assets.load::<Image>(format!("{}.png", p.archivo))),
        );
        commands.insert_resource(Laminas(v));
        return;
    }
    if cine.tramo != Tramo::Toma {
        for e in &en_la_toma {
            commands.entity(e).despawn();
        }
        return;
    }
    let (true, Some(laminas), Ok(camara)) = (en_la_toma.is_empty(), laminas, camara.single())
    else {
        return;
    };
    commands.spawn((
        Camera2d,
        Camera {
            order: -90,
            is_active: false,
            ..default()
        },
        RenderLayers::layer(CAPA),
        IsDefaultUiCamera,
        SinInterfaz,
    ));
    for (n, p) in toma.piezas.iter().enumerate() {
        for copia in 0..p.copias {
            commands.spawn((
                Sprite {
                    image: laminas.0[n + 1].clone(),
                    color: Color::NONE,
                    ..default()
                },
                Transform::from_xyz(0.0, 0.0, n as f32 + 0.01 * copia as f32),
                RenderLayers::layer(CAPA),
                EnLaToma {
                    pieza: n,
                    copia: copia as f32,
                },
            ));
        }
    }
    let (letra, borde) = if toma.de_noche {
        (Color::srgb(0.99, 0.95, 0.86), Color::srgb(0.17, 0.14, 0.26))
    } else {
        (piezas.mano(), Color::srgb(0.99, 0.965, 0.92))
    };
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                padding: UiRect::top(Val::Percent(5.0)),
                ..default()
            },
            UiTargetCamera(camara),
            GlobalZIndex(44),
            LetraDeCine,
        ))
        .with_children(|l| {
            l.spawn((
                Text::new(""),
                piezas.letra(&assets, Letra::Mano, 38.0),
                TextLayout::justify(Justify::Center),
                TextColor(letra.with_alpha(0.0)),
                // Un halo del color del papel, para leerse sobre la pintura.
                BoxShadow::new(
                    borde.with_alpha(0.0),
                    Val::ZERO,
                    Val::ZERO,
                    Val::Px(14.0),
                    Val::Px(26.0),
                ),
                CitaDeCine,
            ));
        });
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(26.0),
            bottom: Val::Px(18.0),
            ..default()
        },
        Text::new("Enter  saltar"),
        piezas.letra(&assets, Letra::Cursiva, 16.0),
        TextColor(letra.with_alpha(0.0)),
        UiTargetCamera(camara),
        GlobalZIndex(45),
        SaltarElCine,
        LetraDeCine,
    ));
}

/// Lo escrito encima de la toma.
#[derive(Component)]
struct LetraDeCine;

const LAMINA: Vec2 = Vec2::new(1920.0, 1200.0);
/// Un plano se deshace cuando la cámara lo va a tocar.
const SE_DESHACE_A: f32 = 1.1;
/// Lo que sobra por los bordes, para poder correrse.
const DE_MAS: f32 = 1.05;

/// La cámara de una toma: por dónde va y hacia qué lado se ha corrido.
#[derive(Clone, Copy)]
struct Camara {
    avance: f32,
    lado: f32,
    ventana: Vec2,
}

impl Camara {
    fn en(toma: &Toma, t: f32, ventana: Vec2, reducido: bool) -> Camara {
        let k = if reducido {
            0.0
        } else {
            (t / toma.dura).clamp(0.0, 1.0)
        };
        // Echa a andar y se para despacio, sin quedarse nunca quieta del todo.
        let k = 0.25 * k + 0.75 * suave(k);
        Camara {
            avance: toma.entra * k,
            lado: toma.corre * (k - 0.5),
            ventana,
        }
    }

    /// Px de pantalla por px de lámina, vista desde fuera.
    fn cubrir(&self) -> f32 {
        (self.ventana.x / LAMINA.x).max(self.ventana.y / LAMINA.y) * DE_MAS
    }

    /// Dónde cae un punto de la lámina, a qué escala y lo opaco que está.
    fn encuadrar(&self, hondura: f32, punto: Vec2) -> Option<(Vec2, f32, f32)> {
        let falta = hondura - self.avance;
        if falta <= 0.05 {
            return None;
        }
        let s = self.cubrir() * hondura / falta;
        let corre = self.lado * 200.0 * self.cubrir() / falta;
        let donde = Vec2::new(
            (punto.x - LAMINA.x / 2.0) * s - corre,
            (LAMINA.y / 2.0 - punto.y) * s,
        );
        Some((donde, s, (falta / SE_DESHACE_A).min(1.0)))
    }
}

fn mover_las_piezas(
    portada: Res<Portada>,
    movimiento: Res<Movimiento>,
    ventana: Query<&Window>,
    imagenes: Res<Assets<Image>>,
    mut piezas: Query<(&EnLaToma, &mut Transform, &mut Sprite, &mut Visibility)>,
) {
    let Some(cine) = portada.cine.filter(|c| c.tramo == Tramo::Toma) else {
        return;
    };
    let toma = &TOMAS[cine.toma];
    let ventana = portada::ventana_de(&ventana);
    let camara = Camara::en(toma, cine.t, ventana, movimiento.reducido);
    for (e, mut tr, mut sprite, mut ve) in &mut piezas {
        let p = &toma.piezas[e.pieza];
        let aire = (p.vive)(Momento {
            t: cine.t,
            i: e.copia,
        });
        let Some(imagen) = imagenes.get(&sprite.image) else {
            continue;
        };
        let mut medida = imagen.size_f32();
        if let Some((columnas, filas, fila)) = p.trozo {
            medida /= Vec2::new(columnas as f32, filas as f32);
            if sprite.rect.is_none() {
                let esquina = Vec2::new((e.copia as u32 % columnas) as f32, fila as f32) * medida;
                sprite.rect = Some(Rect::from_corners(esquina, esquina + medida));
            }
        }
        let punto = Vec2::new(p.sitio.0 + aire.corre.0, p.sitio.1 + aire.corre.1);
        let cuadro = camara.encuadrar(p.hondura, punto);
        let a = cuadro.map_or(0.0, |c| c.2) * aire.alfa;
        let ancho = p.ancho * aire.escala;
        let fuera = cuadro.is_none_or(|(donde, s, _)| {
            let medio = 0.75 * ancho * s * Vec2::new(1.0, medida.y / medida.x);
            donde.x.abs() - medio.x > ventana.x / 2.0 || donde.y.abs() - medio.y > ventana.y / 2.0
        });
        // Lo que no se ve no se pinta.
        let (true, false, Some((donde, s, _))) = (a > 0.004, fuera, cuadro) else {
            ve.set_if_neq(Visibility::Hidden);
            continue;
        };
        ve.set_if_neq(Visibility::Inherited);
        tr.translation.x = donde.x;
        tr.translation.y = donde.y;
        tr.rotation = Quat::from_rotation_z(aire.giro);
        tr.scale = Vec3::new(ancho * s / medida.x, ancho * s / medida.x, 1.0);
        let (r, g, b) = aire.tinte;
        sprite.color = Color::srgba(r, g, b, a);
    }
}

fn escribir_la_cita(
    portada: Res<Portada>,
    mut cita: Query<(&mut Text, &mut TextColor, &mut BoxShadow), With<CitaDeCine>>,
    mut saltar: Query<&mut TextColor, (With<SaltarElCine>, Without<CitaDeCine>)>,
) {
    let Some(cine) = portada.cine else { return };
    let (toma, t) = (&TOMAS[cine.toma], cine.t);
    let tapado = 1.0 - suave(cine.vapor() * 1.6);
    if let Ok((mut texto, mut color, mut halo)) = cita.single_mut() {
        let ahora = toma.citas.iter().find(|c| (c.0..c.1).contains(&t));
        if let Some(c) = ahora
            && texto.0 != c.2
        {
            texto.0 = c.2.into();
        }
        let a = ahora.map_or(0.0, |c| asoma(t, c.0, c.1, 0.8)) * tapado;
        if color.0.alpha() != a {
            color.0.set_alpha(a);
            for h in &mut halo.0 {
                h.color.set_alpha(a * 0.72);
            }
        }
    }
    if let Ok(mut color) = saltar.single_mut() {
        color.0.set_alpha(0.8 * tapado);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn los_sistemas_no_se_pisan() {
        let mut mundo = World::new();
        IntoSystem::into_system(rodar).initialize(&mut mundo);
        IntoSystem::into_system(pedir_las_de_los_logros).initialize(&mut mundo);
        IntoSystem::into_system(montar).initialize(&mut mundo);
        IntoSystem::into_system(mover_las_piezas).initialize(&mut mundo);
        IntoSystem::into_system(escribir_la_cita).initialize(&mut mundo);
    }

    #[test]
    fn cada_circulo_y_cada_escena_existen_y_salen_una_vez() {
        for (i, t) in TOMAS.iter().enumerate() {
            assert!(
                TOMAS[..i]
                    .iter()
                    .all(|o| o.cuando != t.cuando && o.nombre != t.nombre),
                "{}",
                t.nombre
            );
            if let Cuando::TrasLaEscena(e) = t.cuando {
                assert!(
                    (0..=crate::circulos::ULTIMO).any(|c| crate::circulos::guion_de(
                        c,
                        &Default::default()
                    )
                    .escenas
                    .iter()
                    .any(|s| s.id == e)),
                    "{e}"
                );
            }
        }
        for c in 1..=crate::circulos::ULTIMO {
            assert!(TOMAS.iter().any(|t| t.cuando == Cuando::AlPasarA(c)), "{c}");
        }
    }

    #[test]
    fn las_citas_dan_tiempo_a_leerse_y_no_se_pisan() {
        for t in &TOMAS {
            for (desde, hasta, texto) in t.citas {
                assert!(*desde >= VAPOR && *hasta <= t.dura - VAPOR, "{texto}");
                // Unas dieciocho letras por segundo, aparte de los fundidos.
                let letras = texto.chars().count() as f32;
                assert!(hasta - desde >= 1.0 + letras / 26.0, "{texto}");
            }
            for par in t.citas.windows(2) {
                assert!(par[0].1 < par[1].0, "{}", par[1].2);
            }
        }
    }

    #[test]
    fn todas_las_laminas_estan_y_no_son_demasiadas() {
        let carpeta = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/");
        for t in &TOMAS {
            for p in t.piezas {
                let ruta = format!("{carpeta}{}.png", p.archivo);
                assert!(std::path::Path::new(&ruta).exists(), "{}", p.archivo);
            }
            // La Switch las paga una a una.
            let grandes = t.piezas.iter().filter(|p| p.ancho > 1800.0).count();
            assert!(grandes <= 6, "{}", t.nombre);
            assert!(t.piezas.iter().map(|p| p.copias).sum::<usize>() <= 100);
        }
    }

    #[test]
    fn el_fondo_cubre_la_ventana_toda_la_toma() {
        for ventana in [
            Vec2::new(1280.0, 720.0),
            Vec2::new(2560.0, 1080.0),
            Vec2::new(1024.0, 768.0),
        ] {
            for toma in &TOMAS {
                let fondo = &toma.piezas[0];
                for i in 0..=40 {
                    let t = toma.dura * i as f32 / 40.0;
                    let c = Camara::en(toma, t, ventana, false);
                    let (donde, s, a) = c.encuadrar(fondo.hondura, LAMINA / 2.0).unwrap();
                    assert!(a >= 1.0);
                    let sobra = LAMINA * s / 2.0 - donde.abs() - ventana / 2.0;
                    assert!(sobra.min_element() >= 0.0, "{} {ventana} {t}", toma.nombre);
                }
            }
        }
    }

    fn rueda(mut r: Rodaje, segundos: f32, salta: bool) -> Option<Rodaje> {
        for i in 0..(segundos * 50.0) as usize {
            r = r.avanza(0.02, salta && i == 0)?;
        }
        Some(r)
    }

    #[test]
    fn se_ve_entera_y_se_acaba_sola() {
        let mut r = Rodaje::nuevo(0);
        // Sin las láminas, espera con el vapor cerrado.
        r = rueda(r, 3.0, false).unwrap();
        assert_eq!(r.tramo, Tramo::Cierra);
        assert!(r.vapor() > 0.99);
        r.cargada = true;
        r = rueda(r, 0.04, false).unwrap();
        assert_eq!(r.tramo, Tramo::Toma);
        assert!(r.vapor() > 0.95, "el cambio no se ve");
        r = rueda(r, r.dura() / 2.0, false).unwrap();
        assert!(r.vapor() < 0.01 && r.tapa_el_juego());
        assert_eq!(rueda(r, r.dura(), false), None);
    }

    #[test]
    fn saltarla_pasa_siempre_por_debajo_del_vapor() {
        // Se salte cuando se salte, el juego llega a estar tapado un rato y el
        // vapor no da saltos.
        for cuando in [0.95, 1.2, 1.35, 1.8, 2.4, 5.0, 14.0] {
            let mut r = Rodaje::nuevo(0);
            r.cargada = true;
            let (mut t, mut tapado, mut antes) = (0.0, 0.0, 0.0);
            loop {
                t += 0.02;
                let salta = (t - 0.02..t).contains(&cuando);
                let Some(s) = r.avanza(0.02, salta) else {
                    break;
                };
                r = s;
                assert!((r.vapor() - antes).abs() < 0.15, "{cuando} {t}");
                antes = r.vapor();
                if r.tramo == Tramo::Toma && r.vapor() > 0.8 {
                    tapado += 0.02;
                }
                assert!(t < 30.0);
            }
            assert!(tapado > 0.2, "{cuando}");
            assert!(cuando > 12.0 || t < cuando + 4.5, "{cuando} {t}");
        }
    }

    #[test]
    fn el_circulo_cambia_debajo_del_vapor() {
        let mut p = Portada::default();
        // Sin cinemáticas, enseguida.
        assert!(p.ya_tapa(Cuando::AlPasarA(1)));
        p.con_cine = true;
        assert!(!p.ya_tapa(Cuando::AlPasarA(1)));
        assert!(p.activa() && !p.sin_interfaz());
        p.cine.as_mut().unwrap().tramo = Tramo::Toma;
        assert!(p.ya_tapa(Cuando::AlPasarA(1)));
        assert!(p.sin_interfaz());
        assert!(!p.ya_tapa(Cuando::AlFinal), "la de otro momento, no");
        // Lo que no tiene cinemática no espera a nada.
        p.cine = None;
        assert!(p.ya_tapa(Cuando::TrasLaEscena("ninguna")));
        // Recién acabada una, la siguiente espera a que se recoja todo.
        p.recogiendo = true;
        assert!(!p.ya_tapa(Cuando::AlPasarA(2)) && p.cine.is_none());
        p.recogiendo = false;
        assert!(!p.ya_tapa(Cuando::AlPasarA(2)) && p.cine.is_some());
    }
}
