//! El Valle doscientos veinte años después: quién sigue y quién no.
//!
//! En el último círculo se anda por el mismo Valle, pero toda la gente de
//! antes vivió y murió mientras el narrador estaba dentro. Nadie de
//! entonces sigue su rutina, ni pide nada, ni abre la puerta de su casa: se
//! la oye en sus cartas y en lo que dejó. Las que están son Leira y Elin,
//! donde el guion las tiene.
//!
//! Aquí solo se contesta a eso. Quien pone a la gente en el mapa, abre las
//! casas u ofrece los tratos de cada día lo pregunta antes.

use yssa_core::guion::Dia;
use yssa_core::mapa::Mapa;
use yssa_core::partida::Partida;
use yssa_core::pista::Pista;

use crate::circulos::ULTIMO;
use crate::hojas::{MESETA, REGRESO, VALLE};

/// La gente con dibujo que vive en el último círculo.
const DE_AHORA: [&str; 2] = ["elin", "leira"];

/// La zona donde duerme el narrador antes de irse y al volver.
const SU_CASA: &str = "casa_narrador";
const SU_PATIO: &str = "patio_del_viajero";

/// Si la partida está ya en el Valle de después.
pub(crate) fn es(partida: &Partida) -> bool {
    partida.guion.circulo >= ULTIMO
}

/// Hasta dónde llega el archivo alrededor de la bajada al sótano.
const ARCHIVO: f32 = 60.0;

/// La zona en la que cae un punto del mapa. Al volver, el archivo ocupa toda
/// esa punta del pasillo: la boca del sótano son dos pasos, y ahí se leen las
/// cartas; quien se movía un poco se quedaba sin ellas y sin saber por qué.
pub(crate) fn zona_en<'a>(partida: &Partida, mapa: &'a Mapa, px: (f32, f32)) -> Option<&'a str> {
    let zona = mapa.zona_en(px.0, px.1).map(|z| z.id.as_str());
    if !es(partida) || zona != Some("instituto_pasillo") {
        return zona;
    }
    let bajada = mapa.datos.zonas.iter().find(|z| z.id == "sotano");
    bajada
        .filter(|z| {
            z.forma
                .centro()
                .is_some_and(|c| (c.0 - px.0).hypot(c.1 - px.1) <= ARCHIVO)
        })
        .map_or(zona, |z| Some(z.id.as_str()))
}

/// Si alguien puede verse en el mapa en el momento de la partida.
pub(crate) fn vive(partida: &Partida, quien: &str) -> bool {
    !es(partida) || DE_AHORA.contains(&quien)
}

/// Dónde duerme el narrador: en su casa y, al volver, en su patio.
pub(crate) fn su_casa(partida: &Partida) -> &'static str {
    if es(partida) { SU_PATIO } else { SU_CASA }
}

/// Dónde está, en una hoja y en sus px, quien vive en el último círculo y
/// tiene un sitio aunque no esté hablando: Leira, que es quien estaba de
/// turno, junto al recinto, en el observatorio y en el archivo mientras se
/// anda por allí; Elin, los sábados, en el patio, desde que hay cordel.
pub(crate) fn donde_estan(partida: &Partida) -> Vec<(&'static str, usize, (f32, f32))> {
    let mundo = &partida.mundo;
    if !es(partida) {
        return Vec::new();
    }
    let mut estan = Vec::new();
    if mundo.hechos.contains("el_lugar_en_que_regrese") {
        match mundo.zona.as_deref() {
            Some("meseta") => estan.push(("leira", MESETA, (1364.0, 716.0))),
            Some("mirador") => estan.push(("leira", VALLE, (1492.0, 1490.0))),
            _ => {}
        }
    }
    let ahora = partida.instante_visible();
    if mundo.hechos.contains("un_nudo_nuevo")
        && ahora.dia == Dia::Sabado
        && (8..18).contains(&ahora.hora.0)
    {
        // Junto al cordel tendido, del lado del muro.
        estan.push(("elin", REGRESO, (1128.0, 572.0)));
    }
    estan
}

/// Por dónde seguir cuando el cuaderno ya está completo: hacia el final que
/// le toca a esta partida, según lo que se mandó desde dentro.
pub(crate) fn cabo(partida: &Partida) -> Option<Pista<'_>> {
    let de_siempre = crate::agenda::cabo(partida);
    if !es(partida) {
        return de_siempre;
    }
    // Quien podía releer una ficha a lápiz ya no está: esa pista no lleva a nadie.
    if de_siempre.is_some() && !matches!(de_siempre, Some(Pista::Releer(..))) {
        return de_siempre;
    }
    let hasta = if partida.mundo.hechos.contains("transfirio_todo") {
        "final_el_silencio_de_las_cosas"
    } else {
        "final_sin_pulsos"
    };
    partida.paso_hacia(hasta).map(Pista::Lugar)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn en(circulo: u8) -> Partida {
        crate::valle::juego_de_circulo(circulo).partida
    }

    #[test]
    fn de_la_gente_de_antes_no_queda_nadie() {
        let (antes, despues) = (en(2), en(6));
        for quien in crate::valle::ELENCO_CON_REPOSO
            .into_iter()
            .chain(crate::valle::ELENCO_SOLO_DE_PERFIL)
        {
            assert!(vive(&antes, quien));
            assert_eq!(
                vive(&despues, quien),
                matches!(quien, "elin" | "leira"),
                "{quien}"
            );
        }
        assert_eq!(su_casa(&antes), "casa_narrador");
        assert_eq!(su_casa(&despues), "patio_del_viajero");
        assert!(donde_estan(&antes).is_empty());
    }

    #[test]
    fn elin_viene_los_sabados_desde_que_hay_cordel() {
        let mut p = en(6);
        p.avanzar(5.0 * 86_400.0 + 3.0 * 3600.0);
        assert_eq!(p.instante().dia, Dia::Sabado);
        assert!(donde_estan(&p).is_empty());
        p.mundo.hechos.insert("un_nudo_nuevo".into());
        assert_eq!(donde_estan(&p)[0].0, "elin");
        p.avanzar(86_400.0);
        assert!(donde_estan(&p).is_empty());
    }

    #[test]
    fn el_archivo_es_toda_la_punta_del_pasillo_solo_al_volver() {
        let hojas = crate::hojas::Hojas::nuevas(crate::valle::cargar_mapa());
        let mapa = &hojas.mapas()[VALLE];
        let junto = (733.0, 1976.0);
        assert_eq!(zona_en(&en(2), mapa, junto), Some("instituto_pasillo"));
        assert_eq!(zona_en(&en(6), mapa, junto), Some("sotano"));
        assert_eq!(
            zona_en(&en(6), mapa, (500.0, 1976.0)),
            mapa.zona_en(500.0, 1976.0).map(|z| z.id.as_str())
        );
    }

    #[test]
    fn los_sitios_de_la_gente_de_ahora_se_pisan() {
        let hojas = crate::hojas::Hojas::nuevas(crate::valle::cargar_mapa());
        let mut p = en(6);
        p.mundo.hechos.insert("un_nudo_nuevo".into());
        p.mundo.hechos.insert("el_lugar_en_que_regrese".into());
        p.avanzar(5.0 * 86_400.0 + 3.0 * 3600.0);
        for zona in ["meseta", "mirador"] {
            p.mover_a(Some(zona));
            let estan = donde_estan(&p);
            assert_eq!(estan.len(), 2, "{zona}");
            for (quien, hoja, local) in estan {
                let (x, y) = hojas.px(hoja, local);
                assert!(hojas.mapas()[hoja].caminable(x, y), "{quien} en {zona}");
            }
        }
    }
}
