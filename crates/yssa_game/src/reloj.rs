//! El reloj doble dentro del motor: corre siempre, también mientras miras.

use bevy::prelude::*;
use yssa_core::RelojDoble;

use crate::camara::Transicion;

pub struct RelojPlugin;

impl Plugin for RelojPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Reloj>()
            .add_systems(Update, (pausa, avanzar_reloj));
    }
}

#[derive(Resource, Default)]
pub struct Reloj {
    pub tiempo: RelojDoble,
    pub en_pausa: bool,
}

fn pausa(
    pulsadas: Res<crate::teclas::Pulsadas>,
    vista: Res<crate::valle::Vista>,
    mut reloj: ResMut<Reloj>,
) {
    // Solo al mirar por el visor, donde se anuncia. En el mapa paraba el
    // Valle sin que nada lo dijera, y seguía parado al volver de mirar.
    if *vista != crate::valle::Vista::Acoplado {
        if reloj.en_pausa {
            reloj.en_pausa = false;
        }
    } else if pulsadas.una(KeyCode::Space) {
        reloj.en_pausa = !reloj.en_pausa;
    }
}

fn avanzar_reloj(
    time: Res<Time>,
    t: Res<Transicion>,
    juego: Res<crate::valle::Juego>,
    mut reloj: ResMut<Reloj>,
) {
    if reloj.en_pausa {
        return;
    }
    let factor = t.parametros().factor_acoplamiento;
    reloj.tiempo.avanzar(time.delta_secs_f64(), factor);
    // El tiempo del Valle lo lleva la partida, que también corre en el mapa.
    reloj.tiempo.valle = juego.partida.segundos;
}
