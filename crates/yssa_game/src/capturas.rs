//! Modo de capturas automáticas, para revisar el prototipo sin jugarlo.
//!
//! `YSSA_CAPTURAS=carpeta cargo run -p yssa_game` recorre los círculos, guarda
//! un PNG de cada uno en esa carpeta y cierra el juego.

use std::path::PathBuf;

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};

use crate::camara::Transicion;

pub struct CapturasPlugin;

impl Plugin for CapturasPlugin {
    fn build(&self, app: &mut App) {
        let Some(carpeta) = std::env::var_os("YSSA_CAPTURAS") else {
            return;
        };
        app.insert_resource(Plan {
            carpeta: PathBuf::from(carpeta),
            siguiente: 0,
            espera: ESPERA_INICIAL,
        })
        .add_systems(Update, capturar);
    }
}

/// Posiciones de la escala de círculos que se capturan.
const PARADAS: [f32; 4] = [0.0, 1.0, 2.0, 3.0];
/// Segundos de margen para que carguen las fuentes y se asiente la cámara.
const ESPERA_INICIAL: f32 = 1.5;
const ESPERA_ENTRE_PARADAS: f32 = 6.0;

#[derive(Resource)]
struct Plan {
    carpeta: PathBuf,
    siguiente: usize,
    espera: f32,
}

fn capturar(
    mut commands: Commands,
    time: Res<Time>,
    mut plan: ResMut<Plan>,
    mut t: ResMut<Transicion>,
    mut salir: MessageWriter<AppExit>,
) {
    plan.espera -= time.delta_secs();
    if plan.espera > 0.0 {
        return;
    }
    if plan.siguiente > 0 && plan.siguiente <= PARADAS.len() {
        let anterior = plan.siguiente - 1;
        let ruta = plan.carpeta.join(format!("circulo{anterior}.png"));
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(ruta));
    }
    match PARADAS.get(plan.siguiente) {
        Some(&parada) => {
            t.objetivo = parada;
            // La primera parada ya está en su sitio; las demás necesitan el viaje.
            plan.espera = if plan.siguiente == 0 {
                0.5
            } else {
                ESPERA_ENTRE_PARADAS
            };
            plan.siguiente += 1;
        }
        None if plan.siguiente == PARADAS.len() => {
            // Un respiro para que la última captura llegue al disco.
            plan.espera = 1.5;
            plan.siguiente += 1;
        }
        None => {
            salir.write(AppExit::Success);
        }
    }
}
