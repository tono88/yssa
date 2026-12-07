//! Rótulo del círculo y relojes, al estilo del cuaderno de campo.

use bevy::prelude::*;
use yssa_core::Circulo;

use crate::camara::Transicion;
use crate::reloj::Reloj;

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, crear_hud)
            .add_systems(Update, actualizar_hud);
    }
}

const TINTA: Color = Color::srgb(0.22, 0.16, 0.12);
/// Papel translúcido detrás del texto, para que se lea sobre la madera y las copas.
const FONDO: Color = Color::srgba(0.95, 0.90, 0.80, 0.78);

#[derive(Component)]
struct Rotulo;

#[derive(Component)]
struct Relojes;

fn crear_hud(mut commands: Commands, assets: Res<AssetServer>) {
    let cursiva: Handle<Font> = assets.load("fuentes/LiberationSerif-Italic.ttf");
    let normal: Handle<Font> = assets.load("fuentes/LiberationSerif-Regular.ttf");

    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(28.0),
            bottom: Val::Px(52.0),
            padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
            border_radius: BorderRadius::all(Val::Px(6.0)),
            ..default()
        },
        BackgroundColor(FONDO),
        Text::new(""),
        TextFont {
            font: cursiva.clone().into(),
            font_size: FontSize::Px(30.0),
            ..default()
        },
        TextColor(TINTA),
        Rotulo,
        crate::valle::SoloAcoplado,
    ));
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(24.0),
            top: Val::Px(20.0),
            padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
            border_radius: BorderRadius::all(Val::Px(6.0)),
            ..default()
        },
        BackgroundColor(FONDO),
        Text::new(""),
        TextFont {
            font: normal.clone().into(),
            font_size: FontSize::Px(17.0),
            ..default()
        },
        TextColor(TINTA),
        Relojes,
        crate::valle::SoloAcoplado,
    ));
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(24.0),
            bottom: Val::Px(18.0),
            padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
            border_radius: BorderRadius::all(Val::Px(6.0)),
            ..default()
        },
        BackgroundColor(FONDO),
        Text::new(
            "0 · 1 · 2  cambiar de círculo     3  vista previa del rostro     ← →  ajuste fino     espacio  pausa     Q  volver al Valle",
        ),
        TextFont {
            font: cursiva.into(),
            font_size: FontSize::Px(16.0),
            ..default()
        },
        TextColor(TINTA),
        crate::valle::SoloAcoplado,
    ));
}

fn factor_legible(f: f64) -> String {
    if f >= 9.995e5 {
        format!("×{:.1} millones", f / 1.0e6).replace('.', ",")
    } else if f >= 1.0e3 {
        format!("×{:.0} mil", f / 1.0e3)
    } else {
        format!("×{f:.1}").replace('.', ",")
    }
}

fn actualizar_hud(
    t: Res<Transicion>,
    reloj: Res<Reloj>,
    mut rotulo: Query<&mut Text, (With<Rotulo>, Without<Relojes>)>,
    mut relojes: Query<&mut Text, (With<Relojes>, Without<Rotulo>)>,
) {
    let c = t.circulo();
    let p = t.parametros();
    if let Ok(mut texto) = rotulo.single_mut() {
        let previa = if c > Circulo::Aplauso {
            " (vista previa)"
        } else {
            ""
        };
        texto.0 = format!(
            "Círculo {} · {}{}\n{}",
            c.indice(),
            c.nombre(),
            previa,
            c.pregunta()
        );
    }
    if let Ok(mut texto) = relojes.single_mut() {
        let r = &reloj.tiempo;
        let pausa = if reloj.en_pausa { "   (en pausa)" } else { "" };
        // Antes del aplauso el Valle no sabe qué son: no se nombra el auditorio.
        let ellos = if t.actual < 1.5 {
            "Entre los árboles"
        } else {
            "En el auditorio"
        };
        texto.0 = format!(
            "Acoplamiento {}   ·   cámara {:.0}°{}\n\
             En el Valle: {}\n\
             {}: {}\n\
             Nudos del cordel de Ari: {}",
            factor_legible(p.factor_acoplamiento),
            p.elevacion_grados(),
            pausa,
            r.texto_valle(),
            ellos,
            r.texto_humano(),
            r.nudos_del_cordel(),
        );
    }
}
