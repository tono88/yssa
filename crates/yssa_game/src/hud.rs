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

#[derive(Component)]
struct Ayuda;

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
        Text::new(""),
        TextFont {
            font: cursiva.into(),
            font_size: FontSize::Px(16.0),
            ..default()
        },
        TextColor(TINTA),
        Ayuda,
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
    depurar: Res<crate::valle::Depurar>,
    mut rotulo: Query<&mut Text, (With<Rotulo>, Without<Relojes>, Without<Ayuda>)>,
    mut relojes: Query<&mut Text, (With<Relojes>, Without<Rotulo>, Without<Ayuda>)>,
    mut ayuda: Query<&mut Text, (With<Ayuda>, Without<Rotulo>, Without<Relojes>)>,
) {
    if let Ok(mut texto) = ayuda.single_mut() {
        texto.0 = if depurar.0 {
            "Pruebas (F1)    0 · 1 · 2  círculo     3  vista previa del rostro     ← →  ajuste fino     espacio  pausa     Q  volver al Valle"
        } else {
            "espacio  pausa     Q  volver al Valle"
        }
        .into();
    }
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
        // Los números de la cámara son de taller: solo en modo de pruebas.
        let taller = if depurar.0 {
            format!(
                "Acoplamiento {}   ·   cámara {:.0}°\n",
                factor_legible(p.factor_acoplamiento),
                p.elevacion_grados()
            )
        } else {
            String::new()
        };
        texto.0 = format!(
            "{taller}En el Valle: {}{pausa}\n\
             {}: {}\n\
             Nudos del cordel de Ari: {}",
            r.texto_valle(),
            ellos,
            r.texto_humano(),
            r.nudos_del_cordel(),
        );
    }
}
