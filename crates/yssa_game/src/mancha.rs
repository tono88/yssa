//! El 3D pintado de la cápsula: los escalones de luz de `cel.rs`, con papel,
//! aguadas y trazo de lápiz (`assets/shaders/mancha.wesl`). Material aparte
//! para no cambiarles el aspecto a las demás cámaras.

use bevy::image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor};
use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;

pub struct ManchaPlugin;

impl Plugin for ManchaPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<MaterialDeMancha>::default());
    }
}

pub type MaterialDeMancha = ExtendedMaterial<StandardMaterial, Mancha>;

/// Los ajustes van en vectores de cuatro para que la web (WebGL2) no pida
/// relleno.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct Mancha {
    /// x: escalones de luz; y: lavado hacia el blanco; z: fuerza de la
    /// sombra; w: fuerza de la aguada y el grano.
    #[uniform(100)]
    pub ajustes: Vec4,
    /// Hacia dónde está la luz (xyz) y brillo (w).
    #[uniform(100)]
    pub luz: Vec4,
    /// Cuánto se recoge el color: x, en el borde de las caras de una caja;
    /// y, donde la forma se pone de canto. z: fuerza del trazo.
    #[uniform(100)]
    pub borde: Vec4,
    /// Aguada, grano y trazo, en los tres canales.
    #[texture(101)]
    #[sampler(102)]
    pub papel: Handle<Image>,
}

impl MaterialExtension for Mancha {
    fn fragment_shader() -> ShaderRef {
        "shaders/mancha.wesl".into()
    }
}

/// El papel: repite por los cuatro lados y sus canales son medidas, no color.
pub fn papel(assets: &AssetServer) -> Handle<Image> {
    assets
        .load_builder()
        .with_settings(|a: &mut ImageLoaderSettings| {
            a.is_srgb = false;
            a.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
                address_mode_u: ImageAddressMode::Repeat,
                address_mode_v: ImageAddressMode::Repeat,
                ..ImageSamplerDescriptor::linear()
            });
        })
        .load("arte/3d/camaras/capsula/papel.png")
}
