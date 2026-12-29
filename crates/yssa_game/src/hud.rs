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

/// Lo que cuesta mirar, en grande: nudos del cordel y sábados que pasan.
#[derive(Component)]
struct Coste;

fn crear_hud(mut commands: Commands, assets: Res<AssetServer>) {
    let cursiva: Handle<Font> = assets.load("fuentes/Fraunces-Text-Italic.ttf");
    let normal: Handle<Font> = assets.load("fuentes/Fraunces-Text.ttf");

    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            // Arriba, para no pisar el panel de lo que cuesta mirar.
            right: Val::Px(28.0),
            top: Val::Px(16.0),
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
            left: Val::Percent(24.0),
            right: Val::Percent(24.0),
            bottom: Val::Px(64.0),
            padding: UiRect::axes(Val::Px(18.0), Val::Px(10.0)),
            border_radius: BorderRadius::all(Val::Px(8.0)),
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(FONDO),
        Text::new(""),
        TextFont {
            font: cursiva.clone().into(),
            font_size: FontSize::Px(26.0),
            ..default()
        },
        TextLayout::justify(Justify::Center),
        TextColor(TINTA),
        Coste,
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

/// El texto grande de lo que cuesta mirar.
fn texto_coste(nudos: u64, sabados: u64, baliza: Option<&str>, visor: Option<&str>) -> String {
    // «El viajero no cambia»: el coste nunca es un contador sobre el
    // narrador. Se ve en los otros: el cordel de Ari, nudo a nudo, y las
    // voces que trae la baliza. Sin cifras.
    let mut s = String::new();
    if let Some(visor) = visor {
        s += visor;
        s += "\n";
    }
    if nudos > 0 {
        // El cordel, dibujado; a partir de cierto punto ya no cabe.
        let visibles = nudos.min(40) as usize;
        s += &vec!["•"; visibles].join("–");
        if nudos > 40 {
            s += "– …";
        }
        s += "\n";
    }
    s += match sabados {
        0 => "Abajo todavía es la misma semana",
        1 => "Abajo ya fue sábado",
        _ => "Abajo siguen pasando los sábados",
    };
    if let Some(mensaje) = baliza {
        s += &format!("\nLa baliza trae un mensaje. {mensaje}");
    }
    s
}

fn actualizar_hud(
    time: Res<Time>,
    juego: Res<crate::valle::Juego>,
    mut mirada: ResMut<crate::valle::Mirada>,
    mut coste: Query<
        &mut Text,
        (
            With<Coste>,
            Without<Rotulo>,
            Without<Relojes>,
            Without<Ayuda>,
        ),
    >,
    t: Res<Transicion>,
    reloj: Res<Reloj>,
    (depurar, vista): (Res<crate::valle::Depurar>, Res<crate::valle::Vista>),
    mut rotulo: Query<
        &mut Text,
        (
            With<Rotulo>,
            Without<Relojes>,
            Without<Ayuda>,
            Without<Coste>,
        ),
    >,
    mut relojes: Query<
        &mut Text,
        (
            With<Relojes>,
            Without<Rotulo>,
            Without<Ayuda>,
            Without<Coste>,
        ),
    >,
    mut ayuda: Query<
        &mut Text,
        (
            With<Ayuda>,
            Without<Rotulo>,
            Without<Relojes>,
            Without<Coste>,
        ),
    >,
) {
    if let Some((_, resta)) = &mut mirada.baliza {
        *resta -= time.delta_secs();
        if *resta <= 0.0 {
            mirada.baliza = None;
        }
    }
    // En el Valle nada de esto se ve, y escribirlo obliga a medirlo.
    if *vista == crate::valle::Vista::Valle {
        return;
    }
    if let Ok(mut texto) = coste.single_mut() {
        texto.0 = texto_coste(
            juego
                .partida
                .mundo
                .claves
                .get("nudos_ari")
                .copied()
                .unwrap_or(0)
                .max(0) as u64,
            crate::valle::sabados_pasados(mirada.desde, juego.partida.segundos),
            mirada.baliza.as_ref().map(|(m, _)| m.as_str()),
            mirada.visor.as_ref().map(|(m, _)| m.as_str()),
        );
    }
    if let Ok(mut texto) = ayuda.single_mut() {
        texto.0 = if depurar.0 {
            "Pruebas (F1)    0 · 1 · 2  círculo     3  vista previa del rostro     ← →  ajuste fino     espacio  pausa     Q  volver al Valle"
        } else {
            "Mirar cuesta; pensar, no     espacio  pausa     Q  volver al Valle"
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
             {}: {}",
            r.texto_valle(),
            ellos,
            r.texto_humano(),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_coste_de_mirar_se_lee_en_grande() {
        assert_eq!(
            texto_coste(0, 0, None, None),
            "Abajo todavía es la misma semana"
        );
        let t = texto_coste(3, 2, Some("Clara: «Te guardé el plato.»"), None);
        assert!(
            t.starts_with("•–•–•\nAbajo siguen pasando los sábados"),
            "{t}"
        );
        // El coste se enseña en los otros, sin cifras sobre el narrador.
        assert!(!t.chars().any(|c| c.is_ascii_digit()), "{t}");
        assert!(t.ends_with("La baliza trae un mensaje. Clara: «Te guardé el plato.»"));
        // Lo que enseña el visor va primero.
        assert!(
            texto_coste(0, 0, None, Some("Una copa tiembla.")).starts_with("Una copa tiembla.\n")
        );
        // Un cordel muy largo no desborda la pantalla.
        assert!(
            texto_coste(500, 500, None, None)
                .lines()
                .next()
                .unwrap()
                .chars()
                .count()
                < 200
        );
    }
}
