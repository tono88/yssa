//! La cara de quien habla, al costado del cuadro de texto.
//!
//! Cada retrato es una hoja de 4 × 2 cuadros de 256 × 320: arriba respira
//! (en bucle) y abajo hace su gesto (una vez, al tomar la palabra). Del
//! busto se enseña la cabeza y los hombros.

use bevy::platform::collections::HashMap;
use bevy::prelude::*;

use crate::valle::{Dialogo, Juego};

/// Los que tienen retrato pintado.
pub(crate) const CON_ROSTRO: [&str; 34] = [
    "narrador", "clara", "ari", "joel", "edda", "orla", "mara", "ilse", "emil", "bruno", "niko",
    "ivo", "arno", "elin", "leira", "kai", "aron", "erik", "vera", "noa", "tilda", "nils", "signe",
    "ciro", "otto", "alma", "lasse", "rufo", "dagna", "runa", "hugo", "marit", "anselmo", "frida",
];

const CUADRO: UVec2 = UVec2::new(256, 320);
/// Lo que se enseña de cada cuadro: la cabeza y los hombros.
const RECORTE: URect = URect {
    min: UVec2::new(40, 12),
    max: UVec2::new(216, 212),
};
const ANCHO_EN_PANTALLA: f32 = 110.0;
/// Cuadros por segundo al respirar y al hacer el gesto.
const RESPIRA: f32 = 3.0;
const GESTO: f32 = 4.0;

/// El hueco del globo donde va la cara. Vacío no ocupa sitio.
#[derive(Component, Default)]
pub(crate) struct Rostro {
    de: String,
    /// Segundos desde que tomó la palabra.
    lleva: f32,
}

pub(crate) fn hueco() -> impl Bundle {
    let alto = ANCHO_EN_PANTALLA * RECORTE.height() as f32 / RECORTE.width() as f32;
    (
        Node {
            width: Val::Px(ANCHO_EN_PANTALLA),
            height: Val::Px(alto),
            flex_shrink: 0.0,
            display: Display::None,
            ..default()
        },
        ImageNode::default(),
        Rostro::default(),
    )
}

/// Las hojas ya pedidas y cómo se cortan.
#[derive(Resource)]
struct Rostros {
    hojas: HashMap<&'static str, Handle<Image>>,
    cortes: Handle<TextureAtlasLayout>,
}

impl FromWorld for Rostros {
    fn from_world(mundo: &mut World) -> Self {
        let mut cortes = TextureAtlasLayout::new_empty(CUADRO * UVec2::new(4, 2));
        for fila in 0..2 {
            for columna in 0..4 {
                let origen = CUADRO * UVec2::new(columna, fila);
                cortes.add_texture(URect {
                    min: origen + RECORTE.min,
                    max: origen + RECORTE.max,
                });
            }
        }
        Rostros {
            hojas: HashMap::default(),
            cortes: mundo
                .resource_mut::<Assets<TextureAtlasLayout>>()
                .add(cortes),
        }
    }
}

/// El cuadro de la hoja a los `lleva` segundos de tomar la palabra: primero
/// el gesto, entero, y luego respira. Con todo quieto, la primera pose.
pub(crate) fn cuadro(lleva: f32, quieto: bool) -> usize {
    if quieto {
        return 0;
    }
    let gesto = (lleva * GESTO) as usize;
    if gesto < 4 {
        4 + gesto
    } else {
        ((lleva - 4.0 / GESTO) * RESPIRA) as usize % 4
    }
}

fn poner_cara(
    time: Res<Time>,
    assets: Res<AssetServer>,
    dialogo: Res<Dialogo>,
    juego: Res<Juego>,
    reposos: Res<crate::reposo::Reposos>,
    mut rostros: ResMut<Rostros>,
    mut hueco: Query<(&mut Rostro, &mut ImageNode, &mut Node)>,
) {
    // Las caras de quien anda cerca se piden antes de que hable.
    for quien in &juego.partida.mundo.cerca {
        if let Some(q) = CON_ROSTRO.iter().find(|q| **q == quien.as_str()) {
            pedir(&mut rostros, &assets, q);
        }
    }
    let Ok((mut rostro, mut imagen, mut nodo)) = hueco.single_mut() else {
        return;
    };
    let de = dialogo
        .voz()
        .and_then(|(quien, _)| CON_ROSTRO.iter().find(|q| **q == quien))
        .copied();
    let Some(de) = de else {
        if nodo.display != Display::None {
            nodo.display = Display::None;
            rostro.de.clear();
        }
        return;
    };
    let hoja = pedir(&mut rostros, &assets, de);
    if rostro.de != de {
        rostro.de = de.to_owned();
        rostro.lleva = 0.0;
        *imagen = ImageNode::from_atlas_image(
            hoja.clone(),
            TextureAtlas {
                layout: rostros.cortes.clone(),
                index: cuadro(0.0, reposos.parado()),
            },
        );
    }
    // Hasta que la hoja no llega, el hueco no ocupa sitio.
    let quiere = if assets.load_state(hoja.id()).is_loaded() {
        Display::Flex
    } else {
        Display::None
    };
    if nodo.display != quiere {
        nodo.display = quiere;
    }
    rostro.lleva += time.delta_secs();
    let toca = cuadro(rostro.lleva, reposos.parado());
    if let Some(atlas) = &mut imagen.texture_atlas
        && atlas.index != toca
    {
        atlas.index = toca;
    }
}

fn pedir(rostros: &mut Rostros, assets: &AssetServer, quien: &'static str) -> Handle<Image> {
    rostros
        .hojas
        .entry(quien)
        .or_insert_with(|| assets.load(format!("arte/retratos/retrato_{quien}_web.png")))
        .clone()
}

pub struct RostrosPlugin;

impl Plugin for RostrosPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Rostros>()
            // Después de escribir el cuadro: la cara es la de esa línea.
            .add_systems(Update, poner_cara.after(crate::valle::InterfazEscrita));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn primero_el_gesto_y_luego_respira() {
        assert_eq!(cuadro(0.0, false), 4);
        assert_eq!(cuadro(0.9, false), 7);
        // Acabado el gesto, la fila de arriba en bucle.
        assert_eq!(cuadro(1.0, false), 0);
        assert!((0..4).contains(&cuadro(7.3, false)));
        // Con «reducir movimiento», siempre la misma pose.
        assert_eq!(cuadro(0.5, true), 0);
        assert_eq!(cuadro(9.0, true), 0);
    }

    #[test]
    fn todos_los_que_tienen_cara_tienen_su_hoja() {
        let carpeta =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/arte/retratos");
        for q in CON_ROSTRO {
            assert!(
                carpeta.join(format!("retrato_{q}_web.png")).exists(),
                "falta el retrato de {q}"
            );
        }
    }
}
