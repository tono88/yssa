//! Las puertas de la progresión que cierran un sitio del mapa. Qué las abre
//! y qué se lee cuando están cerradas lo dice `assets/progresion/valle.ron`;
//! aquí solo está a qué sitios se llega por cada una y en qué círculos
//! manda (después, la historia ya empieza al otro lado).

use std::ops::RangeInclusive;
use std::sync::LazyLock;

use yssa_core::guion::Cond;
use yssa_core::partida::Partida;
use yssa_core::progresion::{self, Progresion};

static PROGRESION: LazyLock<Progresion> = LazyLock::new(|| {
    progresion::leer(crate::valle::PROGRESION_RON).expect("assets/progresion/valle.ron debe cargar")
});

struct Cierra {
    puerta: &'static str,
    circulos: RangeInclusive<u8>,
    zonas: &'static [&'static str],
    /// Si está en el Valle abierto y se puede andar hasta ella: entonces
    /// es la zona la que no cuenta. Las de otra hoja ya cierran su paso.
    a_pie: bool,
}

const CIERRAN: [Cierra; 3] = [
    Cierra {
        puerta: "pasarela_del_mirador",
        circulos: 0..=0,
        zonas: &["mirador"],
        a_pie: true,
    },
    Cierra {
        puerta: "puente_de_la_carpinteria",
        circulos: 0..=2,
        zonas: &["borde_poniente", "taller_arno", "hospital"],
        a_pie: false,
    },
    Cierra {
        puerta: "montacargas",
        circulos: 0..=2,
        zonas: &["meseta", "capsula"],
        a_pie: false,
    },
];

fn cierra(partida: &Partida, zona: &str, solo_a_pie: bool) -> Option<&'static progresion::Puerta> {
    let c = CIERRAN.iter().find(|c| {
        c.zonas.contains(&zona)
            && c.circulos.contains(&partida.guion.circulo)
            && (c.a_pie || !solo_a_pie)
    })?;
    let (_, p) = PROGRESION.puerta(c.puerta)?;
    (!p.abre.se_cumple(&partida.mundo, &partida.guion.llave)).then_some(p)
}

/// Lo que se lee si a una zona todavía no se puede llegar.
#[cfg(test)]
pub(crate) fn cerrada(partida: &Partida, zona: &str) -> Option<&'static str> {
    cierra(partida, zona, false).map(|p| p.cerrada_dice.as_str())
}

/// Lo que falta para que se abra el paso a una zona, si está cerrada.
pub(crate) fn lo_que_abre(partida: &Partida, zona: &str) -> Option<&'static Cond> {
    cierra(partida, zona, false).map(|p| &p.abre)
}

/// Lo que se lee al llegar andando a un sitio que aún está cerrado.
pub(crate) fn no_se_entra(partida: &Partida, zona: &str) -> Option<&'static str> {
    cierra(partida, zona, true).map(|p| p.cerrada_dice.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;
    use yssa_core::guion::Mundo;

    #[test]
    fn las_puertas_existen_y_cierran_hasta_que_se_abren() {
        for c in &CIERRAN {
            assert!(PROGRESION.puerta(c.puerta).is_some(), "{}", c.puerta);
        }
        let mut p = Partida::nueva(
            crate::circulos::guion_de(0, &Mundo::default()),
            Mundo::default(),
            7,
        );
        assert_eq!(
            no_se_entra(&p, "mirador"),
            Some("Emil tiene la llave de la pasarela.")
        );
        assert!(cerrada(&p, "hospital").is_some());
        assert_eq!(no_se_entra(&p, "hospital"), None);
        assert_eq!(cerrada(&p, "terreno"), None);
        p.mundo.hechos.insert("ev_emil_se_acerca".into());
        assert_eq!(no_se_entra(&p, "mirador"), None);
    }

    #[test]
    fn sin_los_tablones_el_circulo_1_deja_aprender_con_aron() {
        // Quien subió sin haberse quedado quieto en la carpintería puede
        // hacerlo ahora: es la misma escena, y sin ella no se cruza.
        let mundo = Mundo::default();
        let mut p = Partida::nueva(crate::circulos::guion_de(1, &mundo), mundo, 7);
        assert!(cerrada(&p, "borde_poniente").is_some());
        p.mover_a(Some("carpinteria_sala"));
        p.mundo.quieto_segundos = 20.0;
        p.avanzar(60.0);
        assert!(p.mundo.habilidades.contains("madera_y_espera"));
        assert_eq!(cerrada(&p, "borde_poniente"), None);
    }
}
