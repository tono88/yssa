//! «¿Y si fuéramos árboles?»: punto de entrada del juego.

use bevy::prelude::*;

/// Color del papel: el fondo de la acuarela.
pub const PAPEL: Color = Color::srgb(0.93, 0.88, 0.78);

fn main() {
    App::new()
        .insert_resource(ClearColor(PAPEL))
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "¿Y si fuéramos árboles?".into(),
                ..default()
            }),
            ..default()
        }))
        .run();
}
