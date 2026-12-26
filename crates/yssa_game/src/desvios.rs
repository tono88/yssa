//! Lo que no tiene vuelta, dentro de la cápsula.
//!
//! El guion trae ramas: acciones que apartan la historia de lo que cuenta
//! el libro, y algunas llevan a un final. En la cápsula todo está a mano a
//! la vez, así que con la tecla de mirar saldrían sin querer, o taparían lo
//! demás. Tienen tecla propia: la primera vez se cuenta lo que es y se
//! pregunta; solo la segunda lo hace, y Enter lo deja estar.

use bevy::prelude::*;
use yssa_core::guion::{Cond, Descubrimiento};
use yssa_core::partida::Partida;

use crate::valle::{Bitacora, Dialogo, Juego, MapaDelValle, Paneles, Vista};

pub(crate) const TECLA: KeyCode = KeyCode::KeyX;

/// Si esa acción abre ella sola una rama del guion.
pub(crate) fn es_desvio(partida: &Partida, accion: &str) -> bool {
    crate::circulos::dentro_de_la_capsula(partida)
        && partida
            .guion
            .ramas
            .iter()
            .any(|r| matches!(&r.disparador, Cond::Hizo(hecho) if hecho == accion))
}

/// El desvío que se puede tomar ahora mismo, si hay alguno.
pub(crate) fn a_mano(partida: &Partida) -> Option<&Descubrimiento> {
    let id = partida
        .al_alcance()
        .into_iter()
        // La propuesta se dice con la matriz, que ya pregunta por su cuenta.
        // Y lo del círculo 5 se decide en la cubierta, con la misma tecla.
        .find(|id| {
            es_desvio(partida, id)
                && !crate::matriz::es_de_la_matriz(id)
                && !crate::contemplar::es_de_la_cubierta(partida, id)
        })?;
    partida.guion.descubrimientos.iter().find(|d| d.id == id)
}

/// Lo que dice la tecla de mirar afuera: que allí pasa algo que se puede
/// atender, o que ya no queda nada y se puede volver.
pub(crate) fn lo_de_afuera(partida: &Partida, mirando: bool) -> Option<&'static str> {
    if !crate::circulos::dentro_de_la_capsula(partida) {
        return None;
    }
    match (mirando, partida.al_alcance_en("sala").is_empty()) {
        (true, true) => Some("Volver a la cápsula"),
        (false, false) => Some("Mirar afuera: algo se mueve al otro lado del cristal"),
        _ => None,
    }
}

/// La pregunta de lo que hay a mano, para saber si ya se ha hecho.
pub(crate) fn pregunta_a_mano(partida: &Partida) -> Option<String> {
    a_mano(partida).map(|d| pregunta(&d.que))
}

/// Lo que se lee antes de tomarlo.
fn pregunta(que: &str) -> String {
    format!("{que}\n\nEsto no tiene vuelta.   X  hacerlo     Enter  dejarlo")
}

#[allow(clippy::too_many_arguments)]
fn tomar_el_desvio(
    pulsadas: Res<crate::teclas::Pulsadas>,
    vista: Res<Vista>,
    mapa: Res<MapaDelValle>,
    perfil: Res<crate::grieta::Perfil>,
    mut juego: ResMut<Juego>,
    mut bitacora: ResMut<Bitacora>,
    mut dialogo: ResMut<Dialogo>,
    mut paneles: ResMut<Paneles>,
) {
    if *vista != Vista::Valle
        || crate::valle::leyendo_balance(&vista, &paneles)
        || paneles.cuaderno
        // En primera persona, cada cosa se decide mirándola.
        || perfil.en_capsula
        || perfil.ocupado()
        || !pulsadas.una(TECLA)
    {
        return;
    }
    let Some((id, que)) = a_mano(&juego.partida).map(|d| (d.id.clone(), d.que.clone())) else {
        return;
    };
    let pregunta = pregunta(&que);
    if dialogo.vacio() {
        dialogo.cola.push((String::new(), pregunta));
        return;
    }
    // Con otra cosa a medio leer no se toma ninguna decisión.
    if dialogo.cola.first().is_none_or(|(_, t)| *t != pregunta) {
        return;
    }
    dialogo.cola.remove(0);
    let sucesos = juego.partida.explorar(&id);
    crate::valle::contar(
        &juego.partida,
        &mapa.0,
        sucesos,
        &mut bitacora,
        &mut dialogo,
        Some(&mut paneles),
    );
}

pub struct DesviosPlugin;

impl Plugin for DesviosPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, tomar_el_desvio);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn volver_antes_de_tiempo_no_sale_con_la_tecla_de_mirar() {
        let mut juego = crate::valle::juego_de_circulo(4);
        let p = &mut juego.partida;
        p.mover_a(Some("capsula"));
        assert!(a_mano(p).is_none());
        assert!(es_desvio(p, "volvio_a_los_veinte_minutos"));
        assert!(!es_desvio(p, "miro_hacia_la_ventana"));
        for hecho in ["la_cuenta_tres_veces", "la_mano_en_el_control"] {
            p.mundo.hechos.insert(hecho.into());
        }
        let ofrecido = a_mano(p).expect("el control de retorno está a mano");
        assert_eq!(ofrecido.id, "volvio_a_los_veinte_minutos");
        assert!(p.al_alcance().contains(&"miro_hacia_la_ventana"));
    }

    #[test]
    fn se_avisa_de_lo_que_solo_pasa_afuera() {
        let mut juego = crate::valle::juego_de_circulo(4);
        let p = &mut juego.partida;
        p.mover_a(Some("capsula"));
        assert!(lo_de_afuera(p, false).is_none());
        p.mundo.hechos.insert("cuarenta_segundos".into());
        assert!(lo_de_afuera(p, false).is_some_and(|q| q.starts_with("Mirar afuera")));
        p.mover_a(Some("sala"));
        assert!(lo_de_afuera(p, true).is_none(), "aún hay a quién saludar");
        p.explorar("irene_saluda");
        assert_eq!(lo_de_afuera(p, true), Some("Volver a la cápsula"));
    }

    #[test]
    fn la_propuesta_la_lleva_la_matriz_y_en_el_valle_no_hay_desvios() {
        let mut juego = crate::valle::juego_de_circulo(4);
        let p = &mut juego.partida;
        p.mover_a(Some("capsula"));
        p.mundo.hechos.insert("lo_que_ada_quiere".into());
        assert!(p.al_alcance().contains(&"propuesta_estudiar_primero"));
        assert!(a_mano(p).is_none());
        let dos = crate::valle::juego_de_circulo(2);
        assert!(!es_desvio(&dos.partida, "escribio_una_fecha_en_la_agenda"));
    }
}
