//! «¿Y si fuéramos árboles?»: prototipo de la cámara por círculos (0 a 2).
//!
//! Teclas:
//! - `0`, `1`, `2`: ir a ese círculo (la cámara se levanta poco a poco).
//! - `3`: vista previa del círculo 3, para ver los rostros.
//! - `←` / `→`: ajuste fino entre círculos.
//! - `Espacio`: pausar el reloj.

mod auditorio;
mod camara;
mod capturas;
mod hud;
mod persona;
mod reloj;

use bevy::prelude::*;

/// Color del papel: el fondo de la acuarela.
pub const PAPEL: Color = Color::srgb(0.93, 0.88, 0.78);

fn main() {
    App::new()
        .insert_resource(ClearColor(PAPEL))
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "¿Y si fuéramos árboles? · prototipo de cámara".into(),
                resolution: (1280, 800).into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins((
            camara::CamaraPlugin,
            reloj::RelojPlugin,
            auditorio::AuditorioPlugin,
            persona::PersonaPlugin,
            hud::HudPlugin,
            capturas::CapturasPlugin,
        ))
        .run();
}
