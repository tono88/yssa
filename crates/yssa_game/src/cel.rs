//! Cel shading pastel para el círculo de los árboles (#68, prototipo).
//!
//! Tras el replanteo, el 3D ya no imita la acuarela: es sombreado plano con
//! escalones, colores pastel y contorno. Aquí va como una extensión del
//! material estándar (`assets/shaders/cel_pastel.wesl`), para no reescribir
//! la sala: cada malla cambia su material por el mismo con la extensión, y
//! lo que el resto del juego le haga al material original (tintes, fundidos)
//! se copia al nuevo.
//!
//! De momento es opcional: `YSSA_CEL=1` en el escritorio, `?cel=1` en la
//! web, o F2 en modo de pruebas para comparar con el sombreado anterior.

use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;

use crate::valle::Depurar;

pub struct CelPlugin;

pub type MaterialPastel = ExtendedMaterial<StandardMaterial, Pastel>;

const SOMBREADOR: &str = "shaders/cel_pastel.wesl";

/// Los ajustes del sombreado. Van en dos vectores de cuatro para que la web
/// (WebGL2) no pida relleno.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct Pastel {
    /// x: escalones de luz; y: lavado hacia el blanco; z: fuerza de la
    /// sombra; w: grosor del contorno.
    #[uniform(100)]
    pub ajustes: Vec4,
    #[uniform(100)]
    pub contorno: Vec4,
    /// Hacia dónde está la luz principal de la sala (xyz) y brillo (w).
    #[uniform(100)]
    pub luz: Vec4,
}

impl Default for Pastel {
    fn default() -> Self {
        Pastel {
            ajustes: Vec4::new(ESCALONES, LAVADO, SOMBRA, GROSOR),
            // Sin línea de contorno: Ana pidió el 3D en mancha suelta, sin
            // contornos ni aristas marcadas. La opacidad (w) va a cero.
            contorno: Vec4::new(0.30, 0.20, 0.15, 0.0),
            luz: Vec4::new(0.3, 1.0, 0.4, BRILLO),
        }
    }
}

/// Dos tonos y medio: luz, penumbra y sombra.
const ESCALONES: f32 = 2.0;
const LAVADO: f32 = 0.2;
/// Veces el color base con que se pinta la cara iluminada.
const BRILLO: f32 = 2.2;
const SOMBRA: f32 = 0.8;
const GROSOR: f32 = 0.32;

impl MaterialExtension for Pastel {
    fn fragment_shader() -> ShaderRef {
        SOMBREADOR.into()
    }

    fn deferred_fragment_shader() -> ShaderRef {
        SOMBREADOR.into()
    }
}

/// ¿Está puesto el cel shading?
#[derive(Resource)]
pub struct Cel(pub bool);

/// Una malla que lleva el material pastel: guarda el original para volver a
/// él y para copiar lo que le cambien.
#[derive(Component)]
struct Original(Handle<StandardMaterial>);

fn pedido() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        crate::valle::parametro("cel").as_deref() == Some("1")
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        !crate::demo::es() && std::env::var("YSSA_CEL").is_ok_and(|v| v == "1")
    }
}

impl Plugin for CelPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<MaterialPastel>::default())
            .insert_resource(Cel(pedido()))
            .add_systems(Update, (alternar, vestir, seguir_al_original).chain());
    }
}

fn alternar(
    pulsadas: Res<crate::teclas::Pulsadas>,
    depurar: Res<Depurar>,
    t: Res<crate::camara::Transicion>,
    mut cel: ResMut<Cel>,
) {
    if depurar.0 && pulsadas.una(KeyCode::F2) {
        cel.0 = !cel.0;
    }
    // Para capturas: `YSSA_CEL_DESDE=2` lo pone al llegar a ese círculo.
    #[cfg(not(target_arch = "wasm32"))]
    if !cel.0
        && !crate::demo::es()
        && let Some(desde) = std::env::var("YSSA_CEL_DESDE")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
        && t.actual >= desde
    {
        cel.0 = true;
    }
    #[cfg(target_arch = "wasm32")]
    let _ = &t;
}

/// Pone o quita el material pastel a las mallas de la sala.
fn vestir(
    mut commands: Commands,
    cel: Res<Cel>,
    estandar: Res<Assets<StandardMaterial>>,
    mut pasteles: ResMut<Assets<MaterialPastel>>,
    // La llanura de vetas es del mapa, no de la sala: se queda como está.
    sin_vestir: Query<
        (Entity, &MeshMaterial3d<StandardMaterial>),
        (Without<Original>, Without<crate::valle::Llanura>),
    >,
    vestidas: Query<(Entity, &Original)>,
    foco: Query<&GlobalTransform, With<DirectionalLight>>,
) {
    if cel.0 {
        // La luz principal de la sala decide de qué lado cae la sombra.
        let luz = foco
            .iter()
            .next()
            .map_or(Pastel::default().luz, |f| f.back().as_vec3().extend(BRILLO));
        for (entidad, material) in &sin_vestir {
            let Some(base) = estandar.get(&material.0) else {
                continue;
            };
            let pastel = pasteles.add(ExtendedMaterial {
                base: base.clone(),
                extension: Pastel { luz, ..default() },
            });
            commands
                .entity(entidad)
                .remove::<MeshMaterial3d<StandardMaterial>>()
                .insert((MeshMaterial3d(pastel), Original(material.0.clone())));
        }
    } else if cel.is_changed() {
        for (entidad, original) in &vestidas {
            commands
                .entity(entidad)
                .remove::<(MeshMaterial3d<MaterialPastel>, Original)>()
                .insert(MeshMaterial3d(original.0.clone()));
        }
    }
}

/// Lo que el juego le cambie al material original (tinte, fundido, textura)
/// llega también al pastel.
fn seguir_al_original(
    mut cambios: MessageReader<AssetEvent<StandardMaterial>>,
    estandar: Res<Assets<StandardMaterial>>,
    mut pasteles: ResMut<Assets<MaterialPastel>>,
    vestidas: Query<(&Original, &MeshMaterial3d<MaterialPastel>)>,
) {
    let cambiados: Vec<AssetId<StandardMaterial>> = cambios
        .read()
        .filter_map(|e| match e {
            AssetEvent::Modified { id } => Some(*id),
            _ => None,
        })
        .collect();
    if cambiados.is_empty() {
        return;
    }
    for (original, pastel) in &vestidas {
        if !cambiados.contains(&original.0.id()) {
            continue;
        }
        let (Some(base), Some(p)) = (estandar.get(&original.0), pasteles.get(&pastel.0)) else {
            continue;
        };
        // Solo si cambió algo que se ve: rehacer un material cuesta.
        if igual_a_la_vista(base, &p.base) {
            continue;
        }
        if let Some(mut p) = pasteles.get_mut(&pastel.0) {
            p.base = base.clone();
        }
    }
}

/// ¿Se ven igual? Compara lo que el juego cambia en marcha.
fn igual_a_la_vista(a: &StandardMaterial, b: &StandardMaterial) -> bool {
    a.base_color == b.base_color
        && a.alpha_mode == b.alpha_mode
        && a.base_color_texture == b.base_color_texture
        && a.uv_transform == b.uv_transform
        && a.unlit == b.unlit
        && a.emissive == b.emissive
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solo_se_rehace_el_material_si_cambia_lo_que_se_ve() {
        let a = StandardMaterial::default();
        let mut b = a.clone();
        assert!(igual_a_la_vista(&a, &b));
        b.base_color = Color::srgb(0.2, 0.4, 0.6);
        assert!(!igual_a_la_vista(&a, &b));
    }

    #[test]
    fn el_pastel_tiene_pocos_escalones_y_no_lava_del_todo() {
        let p = Pastel::default();
        // Sombreado plano: dos o tres tonos, no un degradado.
        assert!((1.0..=3.0).contains(&p.ajustes.x));
        // Pastel, pero con color: nunca blanco.
        assert!(p.ajustes.y > 0.0 && p.ajustes.y < 0.5);
        // Mancha suelta: ninguna línea de contorno.
        assert_eq!(p.contorno.w, 0.0);
    }
}
