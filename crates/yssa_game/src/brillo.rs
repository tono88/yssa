//! El brillo de la pantalla.
//!
//! Una lámina transparente encima de todo multiplica lo que ya está pintado:
//! con más de uno aclara sin lavar los oscuros, que es lo que haría un velo
//! blanco. Con el brillo de siempre la lámina no se pinta y no cuesta nada.

use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, BlendComponent, BlendFactor, BlendOperation, BlendState, RenderPipelineDescriptor,
};
use bevy::shader::ShaderRef;
use bevy::ui_render::prelude::{MaterialNode, UiMaterial, UiMaterialPlugin};
use bevy::ui_render::ui_material::UiMaterialKey;

pub struct BrilloPlugin;

impl Plugin for BrilloPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(UiMaterialPlugin::<Lamina>::default())
            .insert_resource(Brillo::guardado(crate::guardado::opciones().brillo))
            .add_systems(Startup, crear)
            .add_systems(Update, ajustar);
    }
}

/// De 0 a 10; 5 es el de siempre.
#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Brillo(u8);

const DE_SIEMPRE: u8 = 5;
/// Una capa en la que no hay nada: con la de la portada se pintarían otra vez
/// los planos, encima del menú.
const CAPA_VACIA: usize = 13;

impl Brillo {
    fn guardado(paso: Option<u8>) -> Brillo {
        Brillo(paso.unwrap_or(DE_SIEMPRE).min(10))
    }

    pub fn paso(self) -> u8 {
        self.0
    }

    pub fn poner(&mut self, paso: u8) {
        self.0 = paso.min(10);
    }

    /// Por cuánto se multiplica la luz. En el más bajo se sigue viendo: nadie
    /// se queda sin poder volver a subirlo.
    fn cuanto(self) -> f32 {
        let p = f32::from(self.0) - f32::from(DE_SIEMPRE);
        if p < 0.0 {
            1.0 + p * 0.13
        } else {
            1.0 + p * 0.16
        }
    }
}

/// La mitad del brillo en cada canal: la mezcla la suma dos veces.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
struct Lamina {
    #[uniform(0)]
    mitad: Vec4,
}

impl UiMaterial for Lamina {
    fn fragment_shader() -> ShaderRef {
        "shaders/brillo.wesl".into()
    }

    fn specialize(d: &mut RenderPipelineDescriptor, _: UiMaterialKey<Self>) {
        // sale = lámina · debajo + debajo · lámina: hasta el doble de luz.
        let multiplicar = BlendComponent {
            src_factor: BlendFactor::Dst,
            dst_factor: BlendFactor::Src,
            operation: BlendOperation::Add,
        };
        let deja_el_alfa = BlendComponent {
            src_factor: BlendFactor::Zero,
            dst_factor: BlendFactor::One,
            operation: BlendOperation::Add,
        };
        if let Some(f) = d.fragment.as_mut() {
            for t in f.targets.iter_mut().flatten() {
                t.blend = Some(BlendState {
                    color: multiplicar,
                    alpha: deja_el_alfa,
                });
            }
        }
    }
}

#[derive(Component)]
struct CamaraDelBrillo;

fn crear(mut commands: Commands, mut laminas: ResMut<Assets<Lamina>>) {
    let camara = commands
        .spawn((
            Camera2d,
            Camera {
                order: 100,
                is_active: false,
                clear_color: ClearColorConfig::None,
                ..default()
            },
            RenderLayers::layer(CAPA_VACIA),
            CamaraDelBrillo,
        ))
        .id();
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        MaterialNode(laminas.add(Lamina {
            mitad: Vec4::splat(0.5),
        })),
        UiTargetCamera(camara),
        bevy::ui::FocusPolicy::Pass,
    ));
}

fn ajustar(
    brillo: Res<Brillo>,
    mut camara: Query<&mut Camera, With<CamaraDelBrillo>>,
    mut laminas: ResMut<Assets<Lamina>>,
) {
    if !brillo.is_changed() {
        return;
    }
    if let Ok(mut c) = camara.single_mut() {
        c.is_active = brillo.0 != DE_SIEMPRE;
    }
    for (_, l) in laminas.iter_mut() {
        l.mitad = Vec4::splat(brillo.cuanto() / 2.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn los_sistemas_no_se_pisan() {
        let mut mundo = World::new();
        IntoSystem::into_system(crear).initialize(&mut mundo);
        IntoSystem::into_system(ajustar).initialize(&mut mundo);
    }

    #[test]
    fn el_brillo_sube_paso_a_paso_y_nunca_apaga_la_pantalla() {
        assert_eq!(Brillo::guardado(None).cuanto(), 1.0);
        let pasos: Vec<f32> = (0..=10).map(|p| Brillo(p).cuanto()).collect();
        assert!(pasos.windows(2).all(|p| p[0] < p[1]));
        assert!(pasos[0] >= 0.3 && pasos[10] <= 2.0, "{pasos:?}");
        assert_eq!(Brillo::guardado(Some(200)).paso(), 10);
    }
}
