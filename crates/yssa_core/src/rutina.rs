//! Las rutinas del elenco: dónde está cada cual cuando el guion no lo pide.
//!
//! Los datos son del guion (`assets/progresion/rutinas.ron`). La rutina solo
//! coloca gente: nunca da fichas ni marca hechos.

use crate::guion::{Cond, Dia, Hora, Llave, Mundo};
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Rutinas {
    pub circulo: u32,
    pub temporadas: Vec<String>,
    pub personajes: Vec<Rutina>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Rutina {
    pub quien: String,
    /// Donde está si nada lo llama a otra parte, y donde duerme.
    pub casa: String,
    pub reposo: String,
    pub tramos: Vec<Tramo>,
    /// Lo que va antes que su semana: mientras se cumpla, está ahí. Va
    /// aparte porque el cuaderno apunta los `tramos` por su lugar en la lista.
    #[serde(default)]
    pub espera: Vec<Tramo>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Tramo {
    pub dias: Vec<Dia>,
    pub desde: Hora,
    pub hasta: Hora,
    pub zona: String,
    pub hace: String,
    #[serde(default = "siempre")]
    pub si: Cond,
    /// Vacía, vale todo el año.
    #[serde(default)]
    pub temporadas: Vec<String>,
}

fn siempre() -> Cond {
    Cond::Siempre
}

/// Dónde está alguien.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Paradero<'a> {
    /// A la vista, en esa zona.
    Zona(&'a str),
    /// En un sitio que el mapa no enseña: dentro de su casa o lejos.
    /// Se entra y se sale por la puerta de esa zona.
    Dentro(&'a str),
}

/// La zona de los sitios que el mapa todavía no pinta.
const FUERA: &str = "fuera";
/// Entre estas horas, quien está en su casa está dentro.
const SE_RECOGEN: u8 = 21;
const SE_LEVANTAN: u8 = 6;
/// Desde dónde se cuentan los tramos de espera, para no confundirlos con
/// los de la semana.
pub const ESPERANDO: usize = 1000;

impl Rutinas {
    pub fn leer(texto: &str) -> Result<Rutinas, ron::error::SpannedError> {
        ron::from_str(texto)
    }

    /// Lo que le toca hacer ahora a `quien`, si su rutina dice algo: el
    /// tramo y su lugar en la lista. Los tramos de temporada no cuentan
    /// mientras el juego no tenga temporadas.
    pub fn tramo(&self, quien: &str, mundo: &Mundo, llave: &Llave) -> Option<(usize, &Tramo)> {
        let r = self.personajes.iter().find(|r| r.quien == quien)?;
        let ahora = mundo.instante?;
        if ahora.hora.0 < SE_LEVANTAN {
            return None;
        }
        let toca = |t: &Tramo| {
            t.temporadas.is_empty()
                && t.dias.contains(&ahora.dia)
                && ahora.hora >= t.desde
                && ahora.hora < t.hasta
                && t.si.se_cumple(mundo, llave)
        };
        let espera = r.espera.iter().enumerate();
        espera
            .map(|(i, t)| (ESPERANDO + i, t))
            .chain(r.tramos.iter().enumerate())
            .find(|(_, t)| toca(t))
    }

    /// Dónde está `quien` ahora. `None` si no tiene rutina.
    pub fn paradero(&self, quien: &str, mundo: &Mundo, llave: &Llave) -> Option<Paradero<'_>> {
        let r = self.personajes.iter().find(|r| r.quien == quien)?;
        let hora = mundo.instante?.hora;
        if hora.0 < SE_LEVANTAN {
            return Some(Paradero::Dentro(&r.casa));
        }
        // Quien no tiene nada que hacer está en su casa, y de noche, dentro.
        // Lo que la rutina dice expresamente se ve, sea la hora que sea.
        Some(match self.tramo(quien, mundo, llave) {
            Some((_, t)) if t.zona == FUERA => Paradero::Dentro(&r.casa),
            // Quien espera a alguien lo espera, haga el tiempo que haga.
            Some((i, t)) if i >= ESPERANDO => Paradero::Zona(&t.zona),
            // Con la condensación alta nadie se queda a la intemperie.
            Some((_, t))
                if mundo
                    .instante
                    .is_some_and(|i| crate::clima::se_recogen(i, &t.zona)) =>
            {
                Paradero::Dentro(&r.casa)
            }
            Some((_, t)) => Paradero::Zona(&t.zona),
            None if hora.0 >= SE_RECOGEN => Paradero::Dentro(&r.casa),
            None => Paradero::Zona(&r.casa),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::guion::{self, Instante};
    use crate::mapa;

    fn rutinas() -> Rutinas {
        Rutinas::leer(include_str!("../../../assets/progresion/rutinas.ron")).unwrap()
    }

    fn a_las(dia: Dia, hora: Hora) -> Mundo {
        Mundo {
            instante: Some(Instante {
                semana: 1,
                dia,
                hora,
            }),
            ..Default::default()
        }
    }

    #[test]
    fn las_zonas_de_las_rutinas_estan_en_el_mapa() {
        let mapa = mapa::leer_zonas(include_str!("../../../assets/mapas/valle_c0/zonas.ron"))
            .expect("zonas.ron");
        for r in &rutinas().personajes {
            for zona in r.tramos.iter().map(|t| &t.zona).chain([&r.casa]) {
                assert!(
                    zona == FUERA
                        || mapa.zonas.iter().any(|z| &z.id == zona)
                        // Las casas de los barrios son solo una puerta.
                        || mapa.puertas.iter().any(|p| &p.zona == zona),
                    "{}: {zona}",
                    r.quien
                );
            }
        }
    }

    #[test]
    fn el_dia_de_cada_cual_sigue_su_rutina() {
        let r = rutinas();
        let g = guion::leer(include_str!("../../../assets/guion/circulo_0.ron")).unwrap();
        let ver = |q, d, h| r.paradero(q, &a_las(d, h), &g.llave);
        // El sábado Ari mide en el terreno; el domingo comen en casa de Edda.
        assert_eq!(
            ver("ari", Dia::Sabado, (9, 0)),
            Some(Paradero::Zona("terreno"))
        );
        for q in ["ari", "clara", "edda", "joel"] {
            assert_eq!(
                ver(q, Dia::Domingo, (12, 0)),
                Some(Paradero::Zona("casa_edda"))
            );
        }
        // De madrugada, todos en su casa.
        for p in &r.personajes {
            assert_eq!(
                ver(&p.quien, Dia::Martes, (3, 0)),
                Some(Paradero::Dentro(p.casa.as_str()))
            );
        }
        // Clara pasa consulta en la clínica, que el mapa ya pinta.
        assert_eq!(
            ver("clara", Dia::Lunes, (9, 0)),
            Some(Paradero::Zona("clinica_sur"))
        );
        // Lo que el mapa no pinta no se ve: Emil, en la dirección.
        assert_eq!(
            ver("emil", Dia::Lunes, (10, 0)),
            Some(Paradero::Dentro("casa_emil"))
        );
        assert_eq!(ver("nadie", Dia::Lunes, (9, 0)), None);
    }
}
