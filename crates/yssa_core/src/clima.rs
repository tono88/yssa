//! El clima del Valle, como lo cuentan los libros: aquí no llueve. El agua
//! llega por condensación («el goteo de la condensación en las canaletas»,
//! «la temporada de condensación alta»), la luz cae en franjas con polvo, y
//! el aire corre a ratos.
//!
//! No se guarda: sale del instante, así que una partida retomada encuentra
//! el mismo clima que dejó.

use crate::guion::Instante;

/// Qué tiempo hace.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tiempo {
    /// Nada que contar.
    Templado,
    /// Aire seco: el polvo se ve en la franja de luz y la tierra pide agua.
    Seco,
    /// Corre aire: las matas se doblan y vuelan semillas.
    Aire,
    /// Bruma baja de primera hora.
    Bruma,
    /// Gotea la condensación: riega sola y llena el depósito.
    Gotea,
    /// Condensación alta: gotea por todas partes y la gente se recoge.
    Alta,
}

/// El clima de un momento.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Clima {
    pub tiempo: Tiempo,
    /// De 0 (seco) a 1 (todo gotea).
    pub humedad: f32,
    /// De 0 (quieto) a 1 (racha fuerte): cuánto se mueven las matas.
    pub aire: f32,
}

/// Un número entre 0 y 1 que depende solo de `n` y de la semilla.
fn azar(n: i64, semilla: u64) -> f32 {
    let mut x = (n as u64) ^ semilla.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    x ^= x >> 33;
    x = x.wrapping_mul(0xFF51_AFD7_ED55_8CCD);
    x ^= x >> 33;
    x = x.wrapping_mul(0xC4CE_B9FE_1A85_EC53);
    x ^= x >> 33;
    (x >> 40) as f32 / (1u64 << 24) as f32
}

/// Ruido suave: vale lo del azar en los enteros y pasa de uno a otro sin
/// escalones.
fn ruido(t: f64, semilla: u64) -> f32 {
    let base = t.floor();
    let f = (t - base) as f32;
    let f = f * f * (3.0 - 2.0 * f);
    let (a, b) = (azar(base as i64, semilla), azar(base as i64 + 1, semilla));
    a + (b - a) * f
}

/// Minutos desde el principio del círculo.
pub fn minutos_de(instante: Instante) -> u64 {
    (instante.semana as u64 * 7 + instante.dia.indice() as u64) * 1440
        + instante.hora.0 as u64 * 60
        + instante.hora.1 as u64
}

/// El día, contado desde el principio del círculo.
pub fn dia_de(instante: Instante) -> u32 {
    instante.semana * 7 + instante.dia.indice()
}

fn humedad(minutos: u64) -> f32 {
    let dias = minutos as f64 / 1440.0;
    let hora = (minutos % 1440) as f32 / 60.0;
    // Las temporadas van por días; dentro del día, la madrugada es húmeda
    // y la tarde seca.
    let larga = ruido(dias / 1.6, 11);
    let corta = ruido(dias / 0.37, 23);
    let del_dia = 0.07 * ((hora - 4.0) / 24.0 * std::f32::consts::TAU).cos();
    (0.5 + (larga - 0.5) * 1.25 + (corta - 0.5) * 0.55 + del_dia).clamp(0.0, 1.0)
}

/// La fuerza del aire: cambia en horas y nunca está del todo quieto.
pub fn aire(minutos: f64) -> f32 {
    let horas = minutos / 60.0;
    let racha = ruido(horas / 5.0, 37) * 0.75 + ruido(horas / 1.1, 41) * 0.25;
    (0.12 + ((racha - 0.35) * 1.9).clamp(0.0, 1.0) * 0.88).clamp(0.0, 1.0)
}

/// El clima de un instante. El tiempo que hace se decide por horas enteras,
/// para que no parpadee; el aire, al minuto.
pub fn clima(instante: Instante) -> Clima {
    let minutos = minutos_de(instante);
    let en_punto = minutos - minutos % 60;
    let (h, a) = (humedad(en_punto), aire(en_punto as f64));
    let hora = instante.hora.0;
    let tiempo = if h > 0.90 {
        Tiempo::Alta
    } else if h > 0.68 {
        Tiempo::Gotea
    } else if (5..9).contains(&hora) && h > 0.44 {
        Tiempo::Bruma
    } else if a > 0.62 {
        Tiempo::Aire
    } else if h < 0.27 {
        Tiempo::Seco
    } else {
        Tiempo::Templado
    };
    Clima {
        tiempo,
        humedad: humedad(minutos),
        aire: aire(minutos as f64),
    }
}

/// Si ese día goteó a alguna hora: la tierra queda regada.
pub fn goteo_el_dia(dia: u32) -> bool {
    (0..24).any(|h| humedad(dia as u64 * 1440 + h * 60) > 0.68)
}

/// Lo que se espera de mañana, para quien ya sabe leer el aire: una frase
/// corta para el cuaderno.
pub fn manana(instante: Instante) -> &'static str {
    let dia = dia_de(instante) as u64 + 1;
    let de_dia = (6..21).map(|h| {
        let segundos = (dia * 1440 + h * 60) as f64 * 60.0;
        clima(Instante::desde_segundos(segundos)).tiempo
    });
    let cuantas = |t: Tiempo| de_dia.clone().filter(|x| *x == t).count();
    if cuantas(Tiempo::Alta) > 0 {
        "Mañana viene condensación alta."
    } else if cuantas(Tiempo::Gotea) >= 3 {
        "Mañana gotea."
    } else if cuantas(Tiempo::Aire) >= 4 {
        "Mañana corre aire."
    } else if cuantas(Tiempo::Seco) >= 8 {
        "Mañana, aire seco."
    } else {
        "Mañana, nada que contar."
    }
}

/// Los sitios del mapa que no tienen techo: con la condensación alta nadie
/// se queda en ellos por costumbre.
const AL_RASO: [&str; 9] = [
    "barrio_luz",
    "lindero",
    "mirador",
    "terreno",
    "terreno_base_arbol",
    "plaza_mayor",
    "mercado_sur",
    "camino_del_lindero",
    "instituto_estacionamiento",
];

/// Si en esa zona se está a la intemperie.
pub fn al_raso(zona: &str) -> bool {
    AL_RASO.contains(&zona)
}

/// Si ahora mismo la gente se recoge en vez de estar en esa zona.
pub fn se_recogen(instante: Instante, zona: &str) -> bool {
    al_raso(zona) && clima(instante).tiempo == Tiempo::Alta
}

impl Tiempo {
    /// Si moja.
    pub fn gotea(self) -> bool {
        matches!(self, Tiempo::Gotea | Tiempo::Alta)
    }

    /// Como se escribe en los datos (`con: Some("gotea")`).
    pub fn id(self) -> &'static str {
        match self {
            Tiempo::Templado => "templado",
            Tiempo::Seco => "seco",
            Tiempo::Aire => "aire",
            Tiempo::Bruma => "bruma",
            Tiempo::Gotea => "gotea",
            Tiempo::Alta => "alta",
        }
    }

    /// Si un dato que pide `con` se cumple con este tiempo. «gotea» vale
    /// también con la condensación alta.
    pub fn cumple(self, con: &str) -> bool {
        self.id() == con || (con == "gotea" && self == Tiempo::Alta)
    }

    /// Dos palabras para el rótulo del sitio; nada si no hay qué contar.
    pub fn nombre(self) -> &'static str {
        match self {
            Tiempo::Templado => "",
            Tiempo::Seco => "aire seco",
            Tiempo::Aire => "corre aire",
            Tiempo::Bruma => "bruma",
            Tiempo::Gotea => "gotea",
            Tiempo::Alta => "condensación alta",
        }
    }

    /// La nota al margen cuando empieza.
    pub fn al_empezar(self) -> Option<&'static str> {
        Some(match self {
            Tiempo::Templado => return None,
            Tiempo::Seco => "El aire está seco. Se ve el polvo en la franja de luz.",
            Tiempo::Aire => "Corre aire. Las matas se doblan todas hacia el mismo lado.",
            Tiempo::Bruma => "Bruma baja. Las casas del fondo apenas se adivinan.",
            Tiempo::Gotea => "Empieza a gotear la condensación en las canaletas.",
            Tiempo::Alta => "Condensación alta. Gotea por todas partes y la calle se vacía.",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn con_la_condensacion_alta_nadie_se_queda_al_raso() {
        let mut visto = false;
        for minuto in (0..8 * 7 * 1440u64).step_by(60) {
            let i = Instante::desde_segundos(minuto as f64 * 60.0);
            let alta = clima(i).tiempo == Tiempo::Alta;
            assert_eq!(se_recogen(i, "lindero"), alta);
            assert!(!se_recogen(i, "casa_edda"));
            visto |= alta;
        }
        assert!(visto);
    }

    #[test]
    fn en_ocho_semanas_hay_de_todo_y_nada_manda() {
        let mut veces: HashMap<Tiempo, u32> = HashMap::new();
        let mut cambios = 0;
        let mut antes = None;
        let horas = 8 * 7 * 24;
        for h in 0..horas {
            let c = clima(Instante::desde_segundos(h as f64 * 3600.0));
            *veces.entry(c.tiempo).or_default() += 1;
            if antes.is_some_and(|a| a != c.tiempo) {
                cambios += 1;
            }
            antes = Some(c.tiempo);
            assert!((0.0..=1.0).contains(&c.humedad) && (0.0..=1.0).contains(&c.aire));
        }
        for t in [
            Tiempo::Templado,
            Tiempo::Seco,
            Tiempo::Aire,
            Tiempo::Bruma,
            Tiempo::Gotea,
            Tiempo::Alta,
        ] {
            let parte = *veces.get(&t).unwrap_or(&0) as f32 / horas as f32;
            assert!(parte > 0.02, "{t:?} casi no sale: {parte}");
            assert!(parte < 0.5, "{t:?} manda demasiado: {parte}");
        }
        // Cambia varias veces al día, no cada hora.
        let por_dia = cambios as f32 / (8.0 * 7.0);
        assert!((1.0..8.0).contains(&por_dia), "{por_dia} cambios al día");
    }

    #[test]
    fn el_mismo_instante_da_el_mismo_clima() {
        let i = Instante::desde_segundos(3.0 * 86_400.0 + 7.5 * 3600.0);
        assert_eq!(clima(i), clima(i));
        assert_eq!(minutos_de(i), 3 * 1440 + 450);
        assert_eq!(dia_de(i), 3);
    }

    #[test]
    fn lo_de_manana_se_dice_de_varias_maneras() {
        let dichos: std::collections::HashSet<&str> = (0..56)
            .map(|d| manana(Instante::desde_segundos(d as f64 * 86_400.0)))
            .collect();
        assert!(dichos.len() >= 4, "{dichos:?}");
        // Si dice que gotea, mañana riega.
        for d in 0..56u32 {
            let dicho = manana(Instante::desde_segundos(d as f64 * 86_400.0 + 3600.0));
            if dicho.contains("gotea") || dicho.contains("alta") {
                assert!(goteo_el_dia(d + 1), "día {d}: {dicho}");
            }
        }
    }

    #[test]
    fn hay_dias_que_riegan_y_dias_que_no() {
        let regados = (0..56).filter(|d| goteo_el_dia(*d)).count();
        assert!((10..46).contains(&regados), "{regados} de 56");
    }

    #[test]
    fn las_notas_no_llevan_cifras() {
        for t in [
            Tiempo::Seco,
            Tiempo::Aire,
            Tiempo::Bruma,
            Tiempo::Gotea,
            Tiempo::Alta,
        ] {
            let nota = t.al_empezar().unwrap();
            assert!(!nota.chars().any(|c| c.is_ascii_digit()));
            assert!(!t.nombre().is_empty());
        }
        assert!(Tiempo::Alta.cumple("gotea") && !Tiempo::Seco.cumple("gotea"));
    }
}
