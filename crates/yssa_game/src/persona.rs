//! Las personas que el Valle llama «árboles».
//!
//! Es un solo modelo para todos los círculos. Vista desde arriba y quieta, una
//! persona sentada es una copa redonda (pelo) con bandas de color (bufanda y
//! hombros). Cada pieza tiene un umbral de revelación: a medida que el círculo
//! sube aparecen los apoyos (piernas), la mano se abre en cinco dedos y los ojos
//! parpadean. Con el círculo 3 llega la cara completa, con rasgos de dibujo
//! animado para que se pueda leer la emoción.

use bevy::ecs::system::Command;
use bevy::image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor};
use bevy::light::NotShadowCaster;
use bevy::prelude::*;

use crate::auditorio::Azar;
use crate::camara::Transicion;
use crate::reloj::Reloj;

pub struct PersonaPlugin;

impl Plugin for PersonaPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Piezas>().add_systems(
            Update,
            (
                // Son cientos de piezas: a ras de mapa nadie las ve.
                (animar, revelar, parpadear).chain().run_if(se_ve_la_sala),
                disfrazar,
            )
                .chain()
                .after(crate::camara::colocar_camara),
        );
    }
}

/// Umbrales de revelación (ver `Parametros::revelacion`).
mod umbral {
    /// Copa y bandas: siempre.
    pub const SIEMPRE: f32 = -1.0;
    /// Los dos apoyos (círculo 1).
    pub const APOYOS: f32 = 0.18;
    /// La «protuberancia»: los brazos no se distinguen hasta el círculo 2.
    pub const BRAZOS: f32 = 0.42;
    /// Cinco dedos y ojos que parpadean (círculo 2).
    pub const DEDOS: f32 = 0.48;
    pub const OJOS: f32 = 0.5;
    /// Cara completa: cejas, nariz, boca, mejillas (círculo 3).
    pub const CARA: f32 = 0.7;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pose {
    Sentada,
    DePie,
    Oradora,
}

/// Comando para crear una persona completa.
pub struct SpawnPersona {
    pub posicion: Vec3,
    pub mirando: Vec3,
    pub pose: Pose,
    pub semilla: u32,
}

#[derive(Component)]
pub struct Persona;

#[derive(Component)]
struct Animacion {
    fase: f32,
    ritmo: f32,
    desfase: f32,
    pose: Pose,
}

#[derive(Component)]
struct Cuerpo;

#[derive(Component)]
struct Brazo {
    /// -1 izquierda, 1 derecha.
    lado: f32,
}

#[derive(Component)]
struct Ojo;

#[derive(Component)]
struct Boca;

/// Pieza que se revela al pasar su umbral.
#[derive(Component)]
struct Revela {
    umbral: f32,
    escala: Vec3,
}

/// La copa: el follaje que se ve desde el Valle y se deshace al acercarse.
#[derive(Component)]
struct Copa {
    escala: Vec3,
}

/// Materiales con dos caras: lo que es (ropa, piel, asiento) y lo que parece
/// desde el Valle (follaje, corteza, roca). Se mezclan según la abstracción.
#[derive(Resource, Default)]
pub struct Disfraces(pub Vec<Disfraz>);

pub struct Disfraz {
    pub material: Handle<StandardMaterial>,
    pub real: Color,
    pub aparente: Color,
    /// La acuarela de arte que lleva mientras parece otra cosa.
    pub pintura: Option<Pintura>,
}

/// Una textura de arte (assets/arte/texturas) y su color medio, en lineal.
/// Con el medio se compensa el tinte: la pieza pintada conserva, de lejos,
/// el mismo color que tendría lisa, y al quitar la pintura no hay salto.
#[derive(Clone)]
pub struct Pintura {
    pub imagen: Handle<Image>,
    pub medio: Vec3,
}

pub const MEDIO_FOLLAJE: Vec3 = Vec3::new(0.346, 0.490, 0.211);
pub const MEDIO_CORTEZA: Vec3 = Vec3::new(0.448, 0.312, 0.207);
pub const MEDIO_ROCA: Vec3 = Vec3::new(0.507, 0.464, 0.397);
pub const MEDIO_SUELO: Vec3 = Vec3::new(0.568, 0.372, 0.214);
pub const MEDIO_MESA: Vec3 = Vec3::new(0.719, 0.530, 0.326);

/// Por debajo de esta mezcla ya se ve a la persona: la pintura se quita.
const PINTADO_DESDE: f32 = 0.5;

/// Carga una textura de arte que repite en mosaico.
pub fn mosaico(assets: &AssetServer, ruta: &'static str) -> Handle<Image> {
    assets
        .load_builder()
        .with_settings(|a: &mut ImageLoaderSettings| {
            a.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
                address_mode_u: ImageAddressMode::Repeat,
                address_mode_v: ImageAddressMode::Repeat,
                ..ImageSamplerDescriptor::linear()
            });
        })
        .load(ruta)
}

/// El tinte que, multiplicado por la textura, da de media el color pedido.
pub fn tinte(color: Color, medio: Vec3) -> Color {
    let c = color.to_linear();
    Color::linear_rgba(
        (c.red / medio.x).min(2.0),
        (c.green / medio.y).min(2.0),
        (c.blue / medio.z).min(2.0),
        c.alpha,
    )
}

const FOLLAJE: [(f32, f32, f32); 4] = [
    (0.30, 0.42, 0.24),
    (0.38, 0.47, 0.27),
    (0.26, 0.36, 0.25),
    (0.44, 0.48, 0.28),
];
const CORTEZA: (f32, f32, f32) = (0.36, 0.27, 0.19);

// Desde dónde crece, al revelarse, lo que va en una sola malla.
const MEDIO_DE_LAS_PIERNAS: Vec3 = Vec3::new(0.0, 0.1, -0.15);
const MEDIO_DE_LOS_OJOS: Vec3 = Vec3::new(0.0, 0.86, -0.145);
const MEDIO_DE_LAS_CEJAS: Vec3 = Vec3::new(0.0, 0.935, -0.155);
const MEDIO_DE_LAS_MEJILLAS: Vec3 = Vec3::new(0.0, 0.79, -0.13);
const MEDIO_DE_LOS_DEDOS: Vec3 = Vec3::new(0.0, -0.5, 0.0);

/// Varias mallas en una, medida desde `centro`: cada malla suelta es una
/// orden más para la tarjeta, y en la sala hay medio centenar de personas.
pub(crate) fn juntar(centro: Vec3, mallas: impl IntoIterator<Item = Mesh>) -> Mesh {
    let mut todas = mallas.into_iter();
    let mut una = todas.next().expect("al menos una malla");
    for otra in todas {
        una.merge(&otra).expect("las mallas llevan lo mismo");
    }
    una.translated_by(-centro)
}

/// Una cápsula con las caras justas: de serie, un dedo lleva los mismos
/// triángulos que un cuerpo entero.
fn capsula(radio: f32, largo: f32, caras: u32) -> Mesh {
    Capsule3d::new(radio, largo)
        .mesh()
        .longitudes(caras)
        .latitudes((caras / 2).max(4) & !1)
        .build()
}

/// Una esfera a cada lado de la cara.
fn dos_iguales(centro: Vec3, a_la_derecha: Vec3, tamano: Vec3) -> Mesh {
    let esfera = Mesh::from(Sphere::new(1.0).mesh().uv(12, 8));
    juntar(
        centro,
        [-1.0f32, 1.0].map(|lado| {
            esfera.clone().transformed_by(
                Transform::from_translation(a_la_derecha * Vec3::new(lado, 1.0, 1.0))
                    .with_scale(tamano),
            )
        }),
    )
}

/// De pie, la cadera sube a la altura de las piernas.
fn cadera(sentada: bool) -> f32 {
    if sentada { 0.0 } else { 0.62 }
}

/// Las piernas y los zapatos. Sentada, el muslo va hacia delante (-Z).
fn piernas_y_zapatos(sentada: bool) -> (Mesh, Mesh) {
    let extremidad = capsula(0.065, 0.28, 14);
    let zapato = Mesh::from(Cuboid::new(0.11, 0.08, 0.2));
    let cadera = cadera(sentada);
    let (mut piernas, mut zapatos) = (Vec::new(), Vec::new());
    for x in [-0.1f32, 0.1] {
        let (muslo, espinilla, pie) = if sentada {
            (
                Transform::from_xyz(x, 0.04, -0.17)
                    .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
                Transform::from_xyz(x, -0.2, -0.36),
                Transform::from_xyz(x, -0.42, -0.42),
            )
        } else {
            (
                Transform::from_xyz(x, cadera - 0.12, 0.0),
                Transform::from_xyz(x, cadera - 0.42, 0.0),
                Transform::from_xyz(x, 0.04, -0.05),
            )
        };
        piernas.push(extremidad.clone().transformed_by(muslo));
        piernas.push(extremidad.clone().transformed_by(espinilla));
        zapatos.push(zapato.clone().transformed_by(pie));
    }
    (
        juntar(MEDIO_DE_LAS_PIERNAS, piernas),
        juntar(MEDIO_DE_LAS_PIERNAS, zapatos),
    )
}

#[derive(Resource)]
struct Piezas {
    esfera: Handle<Mesh>,
    torso: Handle<Mesh>,
    extremidad: Handle<Mesh>,
    bufanda: Handle<Mesh>,
    /// Las dos piernas y los dos zapatos, de pie y sentada.
    piernas: [(Handle<Mesh>, Handle<Mesh>); 2],
    ojos: Handle<Mesh>,
    pupilas: Handle<Mesh>,
    cejas: Handle<Mesh>,
    mejillas: Handle<Mesh>,
    /// Los cinco dedos de cada mano: izquierda y derecha.
    dedos: [Handle<Mesh>; 2],
    piel: Vec<Handle<StandardMaterial>>,
    pelo: Vec<Handle<StandardMaterial>>,
    ropa: Vec<Handle<StandardMaterial>>,
    bandas: Vec<Handle<StandardMaterial>>,
    pantalon: Vec<Handle<StandardMaterial>>,
    blanco: Handle<StandardMaterial>,
    tinta: Handle<StandardMaterial>,
    rubor: Handle<StandardMaterial>,
    boca: Handle<StandardMaterial>,
    follaje: Vec<Handle<StandardMaterial>>,
}

impl FromWorld for Piezas {
    fn from_world(world: &mut World) -> Self {
        let mut meshes = world.resource_mut::<Assets<Mesh>>();
        let esfera = meshes.add(Sphere::new(1.0).mesh().uv(24, 16));
        let torso = meshes.add(capsula(0.2, 0.3, 24));
        let extremidad = meshes.add(capsula(0.065, 0.28, 14));
        let bufanda = meshes.add(
            Torus::new(0.1, 0.19)
                .mesh()
                .minor_resolution(10)
                .major_resolution(24),
        );
        let piernas = [false, true].map(|sentada| {
            let (piernas, zapatos) = piernas_y_zapatos(sentada);
            (meshes.add(piernas), meshes.add(zapatos))
        });
        let ojos = meshes.add(dos_iguales(
            MEDIO_DE_LOS_OJOS,
            Vec3::new(0.065, 0.86, -0.145),
            Vec3::new(0.048, 0.058, 0.03),
        ));
        let pupilas = meshes.add(dos_iguales(
            MEDIO_DE_LOS_OJOS,
            Vec3::new(0.065, 0.8542, -0.1675),
            Vec3::new(0.0264, 0.0319, 0.0165),
        ));
        let mejillas = meshes.add(dos_iguales(
            MEDIO_DE_LAS_MEJILLAS,
            Vec3::new(0.105, 0.79, -0.13),
            Vec3::new(0.035, 0.022, 0.02),
        ));
        let dedo = capsula(0.016, 0.05, 6);
        let cejas = meshes.add(juntar(
            MEDIO_DE_LAS_CEJAS,
            [-1.0f32, 1.0].map(|lado| {
                dedo.clone().transformed_by(
                    Transform::from_xyz(lado * 0.065, 0.935, -0.155)
                        .with_rotation(Quat::from_rotation_z(
                            std::f32::consts::FRAC_PI_2 + lado * 0.25,
                        ))
                        .with_scale(Vec3::new(0.8, 0.8, 0.6)),
                )
            }),
        ));
        let dedos = [-1.0f32, 1.0].map(|lado| {
            meshes.add(juntar(
                MEDIO_DE_LOS_DEDOS,
                (0..5).map(|d| {
                    let a = (d as f32 - 2.0) * 0.32;
                    let pulgar = if d == 0 { 0.4 } else { 0.0 };
                    dedo.clone().transformed_by(
                        Transform::from_xyz(-lado * a * 0.06, -0.5, 0.0)
                            .with_rotation(Quat::from_rotation_z(-lado * (a + pulgar))),
                    )
                }),
            ))
        });

        let assets = world.resource::<AssetServer>();
        let follaje = Pintura {
            imagen: mosaico(assets, "arte/texturas/follaje_512.png"),
            medio: MEDIO_FOLLAJE,
        };
        let corteza = Pintura {
            imagen: mosaico(assets, "arte/texturas/corteza_512.png"),
            medio: MEDIO_CORTEZA,
        };
        let mut mats = world.resource_mut::<Assets<StandardMaterial>>();
        let mats = &mut *mats;
        let mut disfraces = Vec::new();
        let rgb = |(r, g, b): (f32, f32, f32)| Color::srgb(r, g, b);
        let nuevo = |mats: &mut Assets<StandardMaterial>, color: Color| {
            mats.add(StandardMaterial {
                base_color: color,
                perceptual_roughness: 0.9,
                reflectance: 0.2,
                ..default()
            })
        };
        // `m` crea un material; `d` crea uno que además tiene disfraz.
        let m = |mats: &mut Assets<StandardMaterial>, c: (f32, f32, f32)| nuevo(mats, rgb(c));
        let mut d = |mats: &mut Assets<StandardMaterial>,
                     real: (f32, f32, f32),
                     aparente: (f32, f32, f32),
                     pintura: Option<&Pintura>| {
            let material = nuevo(mats, rgb(aparente));
            disfraces.push(Disfraz {
                material: material.clone(),
                real: rgb(real),
                aparente: rgb(aparente),
                pintura: pintura.cloned(),
            });
            material
        };
        let piezas = Piezas {
            esfera,
            torso,
            extremidad,
            bufanda,
            piernas,
            ojos,
            pupilas,
            cejas,
            mejillas,
            dedos,
            // Piel y pelo se confunden con el follaje de la copa.
            piel: vec![
                d(mats, (0.93, 0.76, 0.62), FOLLAJE[0], Some(&follaje)),
                d(mats, (0.80, 0.58, 0.42), FOLLAJE[1], Some(&follaje)),
                d(mats, (0.62, 0.42, 0.30), FOLLAJE[2], Some(&follaje)),
                d(mats, (0.45, 0.30, 0.21), FOLLAJE[0], Some(&follaje)),
            ],
            pelo: vec![
                d(mats, (0.18, 0.12, 0.09), FOLLAJE[2], Some(&follaje)),
                d(mats, (0.35, 0.22, 0.13), FOLLAJE[0], Some(&follaje)),
                d(mats, (0.55, 0.38, 0.22), FOLLAJE[3], Some(&follaje)),
                d(mats, (0.12, 0.10, 0.10), FOLLAJE[2], Some(&follaje)),
                d(mats, (0.70, 0.66, 0.60), FOLLAJE[1], Some(&follaje)),
            ],
            // La ropa es el tronco: corteza con matices.
            ropa: vec![
                d(mats, (0.42, 0.52, 0.34), (0.40, 0.31, 0.21), Some(&corteza)),
                d(mats, (0.60, 0.36, 0.24), (0.34, 0.25, 0.18), Some(&corteza)),
                d(mats, (0.45, 0.38, 0.30), CORTEZA, Some(&corteza)),
                d(mats, (0.36, 0.42, 0.40), (0.31, 0.26, 0.20), Some(&corteza)),
                d(mats, (0.66, 0.52, 0.30), (0.42, 0.32, 0.20), Some(&corteza)),
            ],
            // Las bandas de color sí se ven desde el Valle: el libro las nombra.
            bandas: vec![
                d(mats, (0.78, 0.60, 0.22), (0.70, 0.56, 0.26), None),
                d(mats, (0.30, 0.48, 0.60), (0.34, 0.46, 0.52), None),
                d(mats, (0.72, 0.30, 0.25), (0.64, 0.33, 0.26), None),
                d(mats, (0.84, 0.76, 0.58), (0.74, 0.68, 0.52), None),
            ],
            pantalon: vec![
                d(mats, (0.25, 0.27, 0.33), CORTEZA, Some(&corteza)),
                d(mats, (0.38, 0.30, 0.24), (0.33, 0.25, 0.18), Some(&corteza)),
                d(mats, (0.30, 0.30, 0.28), (0.30, 0.24, 0.18), Some(&corteza)),
            ],
            blanco: m(mats, (0.98, 0.96, 0.92)),
            tinta: d(mats, (0.10, 0.08, 0.07), (0.24, 0.18, 0.13), None),
            rubor: m(mats, (0.93, 0.55, 0.50)),
            boca: m(mats, (0.45, 0.16, 0.14)),
            // Las copas van siempre pintadas: solo existen mientras parecen árboles.
            follaje: FOLLAJE
                .iter()
                .map(|c| {
                    mats.add(StandardMaterial {
                        base_color: tinte(rgb(*c), follaje.medio),
                        base_color_texture: Some(follaje.imagen.clone()),
                        perceptual_roughness: 0.9,
                        reflectance: 0.2,
                        ..default()
                    })
                })
                .collect(),
        };
        world
            .get_resource_or_insert_with(Disfraces::default)
            .0
            .extend(disfraces);
        piezas
    }
}

fn elegir<T: Clone>(v: &[T], azar: &mut Azar) -> T {
    v[(azar.unidad() * v.len() as f32) as usize % v.len()].clone()
}

fn parte(
    mesh: &Handle<Mesh>,
    mat: &Handle<StandardMaterial>,
    t: Transform,
    umbral: f32,
) -> impl Bundle {
    (
        Mesh3d(mesh.clone()),
        MeshMaterial3d(mat.clone()),
        t,
        Revela {
            umbral,
            escala: t.scale,
        },
    )
}

impl Command for SpawnPersona {
    type Out = ();

    fn apply(self, world: &mut World) {
        let mut azar = Azar(self.semilla.wrapping_mul(2_654_435_761).max(1));
        let p = world.resource::<Piezas>();
        let piel = elegir(&p.piel, &mut azar);
        let pelo = elegir(&p.pelo, &mut azar);
        let ropa = elegir(&p.ropa, &mut azar);
        let banda = elegir(&p.bandas, &mut azar);
        let pantalon = elegir(&p.pantalon, &mut azar);
        let sentada = self.pose == Pose::Sentada;
        let (esfera, torso, extremidad, bufanda) = (
            p.esfera.clone(),
            p.torso.clone(),
            p.extremidad.clone(),
            p.bufanda.clone(),
        );
        let (piernas, zapatos) = p.piernas[usize::from(sentada)].clone();
        let (ojos, pupilas, cejas, mejillas, dedos) = (
            p.ojos.clone(),
            p.pupilas.clone(),
            p.cejas.clone(),
            p.mejillas.clone(),
            p.dedos.clone(),
        );
        let (blanco, tinta, rubor, boca) = (
            p.blanco.clone(),
            p.tinta.clone(),
            p.rubor.clone(),
            p.boca.clone(),
        );

        let follaje = elegir(&p.follaje, &mut azar);
        let copa = Vec3::new(0.40, 0.27, 0.38) * (0.9 + azar.unidad() * 0.25);

        let cadera = cadera(sentada);
        let escala = 0.9 + azar.unidad() * 0.2;
        let raiz = Transform::from_translation(self.posicion)
            .looking_to(self.mirando, Vec3::Y)
            .with_scale(Vec3::splat(escala));

        world
            .spawn((
                raiz,
                Visibility::default(),
                Persona,
                Animacion {
                    fase: azar.unidad() * 100.0,
                    ritmo: 0.8 + azar.unidad() * 0.4,
                    desfase: azar.unidad(),
                    pose: self.pose,
                },
            ))
            .with_children(|raiz| {
                // Piernas: los «dos apoyos».
                raiz.spawn(parte(
                    &piernas,
                    &pantalon,
                    Transform::from_translation(MEDIO_DE_LAS_PIERNAS),
                    umbral::APOYOS,
                ));
                raiz.spawn(parte(
                    &zapatos,
                    &tinta,
                    Transform::from_translation(MEDIO_DE_LAS_PIERNAS),
                    umbral::APOYOS,
                ));

                raiz.spawn((
                    Transform::from_xyz(0.0, cadera, 0.0),
                    Visibility::default(),
                    Cuerpo,
                ))
                .with_children(|cuerpo| {
                    // Tronco y bandas: lo que desde arriba se ve como la copa.
                    cuerpo.spawn(parte(
                        &torso,
                        &ropa,
                        Transform::from_xyz(0.0, 0.33, 0.0).with_scale(Vec3::new(1.1, 1.0, 0.85)),
                        umbral::SIEMPRE,
                    ));
                    cuerpo.spawn(parte(
                        &bufanda,
                        &banda,
                        Transform::from_xyz(0.0, 0.6, 0.0).with_scale(Vec3::new(1.0, 1.6, 0.9)),
                        umbral::SIEMPRE,
                    ));
                    // La copa: follaje que cubre cabeza y hombros vista desde arriba.
                    cuerpo.spawn((
                        Mesh3d(esfera.clone()),
                        MeshMaterial3d(follaje.clone()),
                        Transform::from_xyz(0.0, 0.74, -0.02).with_scale(copa),
                        Copa { escala: copa },
                    ));
                    // Cabeza grande, de dibujo animado.
                    cuerpo.spawn(parte(
                        &esfera,
                        &piel,
                        Transform::from_xyz(0.0, 0.84, 0.0).with_scale(Vec3::splat(0.18)),
                        umbral::SIEMPRE,
                    ));
                    // Pelo: un casquete que deja la cara al frente.
                    cuerpo.spawn(parte(
                        &esfera,
                        &pelo,
                        Transform::from_xyz(0.0, 0.89, 0.04)
                            .with_scale(Vec3::new(0.19, 0.16, 0.18)),
                        umbral::SIEMPRE,
                    ));

                    // Ojos grandes con pupila: aparecen en el círculo 2 y parpadean.
                    cuerpo
                        .spawn((
                            parte(
                                &ojos,
                                &blanco,
                                Transform::from_translation(MEDIO_DE_LOS_OJOS),
                                umbral::OJOS,
                            ),
                            Ojo,
                            NotShadowCaster,
                        ))
                        .with_child((
                            Mesh3d(pupilas.clone()),
                            MeshMaterial3d(tinta.clone()),
                            NotShadowCaster,
                        ));
                    // Cejas, mejillas: la cara del círculo 3.
                    cuerpo.spawn((
                        parte(
                            &cejas,
                            &tinta,
                            Transform::from_translation(MEDIO_DE_LAS_CEJAS),
                            umbral::CARA,
                        ),
                        NotShadowCaster,
                    ));
                    cuerpo.spawn((
                        parte(
                            &mejillas,
                            &rubor,
                            Transform::from_translation(MEDIO_DE_LAS_MEJILLAS),
                            umbral::CARA,
                        ),
                        NotShadowCaster,
                    ));
                    cuerpo.spawn((
                        parte(
                            &esfera,
                            &piel,
                            Transform::from_xyz(0.0, 0.82, -0.18).with_scale(Vec3::splat(0.03)),
                            umbral::CARA,
                        ),
                        NotShadowCaster,
                    ));
                    cuerpo.spawn((
                        parte(
                            &esfera,
                            &boca,
                            Transform::from_xyz(0.0, 0.76, -0.162)
                                .with_scale(Vec3::new(0.05, 0.018, 0.02)),
                            umbral::CARA,
                        ),
                        Boca,
                        NotShadowCaster,
                    ));

                    // Brazos: la «protuberancia». El pivote está en el hombro.
                    for lado in [-1.0f32, 1.0] {
                        cuerpo
                            .spawn((
                                Transform::from_xyz(lado * 0.25, 0.52, 0.0),
                                Visibility::default(),
                                Brazo { lado },
                                Revela {
                                    umbral: umbral::BRAZOS,
                                    escala: Vec3::ONE,
                                },
                            ))
                            .with_children(|brazo| {
                                brazo.spawn(parte(
                                    &extremidad,
                                    &ropa,
                                    Transform::from_xyz(0.0, -0.2, 0.0),
                                    umbral::SIEMPRE,
                                ));
                                // Mano: primero un muñón; luego se abre en cinco dedos.
                                brazo.spawn(parte(
                                    &esfera,
                                    &piel,
                                    Transform::from_xyz(0.0, -0.42, 0.0)
                                        .with_scale(Vec3::splat(0.06)),
                                    umbral::SIEMPRE,
                                ));
                                brazo.spawn((
                                    parte(
                                        &dedos[usize::from(lado > 0.0)],
                                        &piel,
                                        Transform::from_translation(MEDIO_DE_LOS_DEDOS),
                                        umbral::DEDOS,
                                    ),
                                    NotShadowCaster,
                                ));
                            });
                    }
                });
            });
    }
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn se_ve_la_sala(altura: Res<crate::camara::Altura>) -> bool {
    altura.s > 0.0
}

/// La velocidad del tiempo humano decide cuánto se mueven.
fn animar(
    time: Res<Time>,
    t: Res<Transicion>,
    reloj: Res<Reloj>,
    mut personas: Query<(&mut Animacion, &Children)>,
    mut cuerpos: Query<(&mut Transform, &Children), (With<Cuerpo>, Without<Brazo>)>,
    mut brazos: Query<(&mut Transform, &Brazo), Without<Cuerpo>>,
) {
    let vel = if reloj.en_pausa {
        0.0
    } else {
        t.parametros().velocidad_animacion()
    };
    let dt = time.delta_secs();
    // El aplauso solo cuando ya van casi a velocidad real.
    let aplauso_posible = smoothstep(0.55, 0.95, vel);

    for (mut anim, hijos) in &mut personas {
        anim.fase += dt * vel * anim.ritmo;
        let f = anim.fase;
        for hijo in hijos.iter() {
            let Ok((mut tc, hijos_cuerpo)) = cuerpos.get_mut(hijo) else {
                continue;
            };
            // Respiración e inclinación: las bandas suben y bajan.
            let respira = (f * 1.6).sin() * 0.012;
            let inclina = (f * 0.35 + anim.desfase * 6.0).sin() * 0.07;
            tc.translation.y = if anim.pose == Pose::Sentada {
                0.0
            } else {
                0.62
            } + respira;
            tc.rotation = Quat::from_rotation_x(-inclina) * Quat::from_rotation_z(inclina * 0.5);

            // Ráfagas de aplauso, desfasadas entre personas.
            let ola = ((f * 0.12 + anim.desfase * 3.0).sin() * 3.0 - 1.0).clamp(0.0, 1.0);
            let aplaude = if anim.pose == Pose::Sentada {
                aplauso_posible * ola
            } else {
                0.0
            };
            for nieto in hijos_cuerpo.iter() {
                let Ok((mut tb, brazo)) = brazos.get_mut(nieto) else {
                    continue;
                };
                let lado = brazo.lado;
                let (reposo_x, reposo_z) = match anim.pose {
                    // Sentada: manos sobre las piernas.
                    Pose::Sentada => (0.75, lado * 0.12),
                    Pose::DePie => (0.1, lado * 0.08),
                    // La oradora gesticula con la mano derecha.
                    Pose::Oradora if lado > 0.0 => {
                        (1.6 + (f * 0.9).sin() * 0.4, 0.3 + (f * 0.6).cos() * 0.2)
                    }
                    Pose::Oradora => (0.15, -0.08),
                };
                // Aplauso: brazos al frente y manos que se juntan y separan.
                let golpe = (f * 14.0).sin().abs();
                let aplauso_x = 1.25;
                let aplauso_z = -lado * (0.45 - 0.22 * golpe);
                tb.rotation = Quat::from_rotation_x(reposo_x + (aplauso_x - reposo_x) * aplaude)
                    * Quat::from_rotation_z(reposo_z + (aplauso_z - reposo_z) * aplaude);
            }
        }
    }
}

fn revelar(t: Res<Transicion>, mut piezas: Query<(&mut Transform, &mut Visibility, &Revela)>) {
    let r = t.parametros().revelacion;
    for (mut tr, mut ve, rev) in &mut piezas {
        let k = smoothstep(rev.umbral - 0.06, rev.umbral + 0.06, r);
        tr.scale = rev.escala * k;
        ve.set_if_neq(se_pinta(k));
    }
}

/// Lo que mide cero no se manda a pintar.
fn se_pinta(k: f32) -> Visibility {
    if k > 0.0 {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}

/// Mezcla cada material entre lo que parece y lo que es, y deshace las copas.
fn disfrazar(
    t: Res<Transicion>,
    disfraces: Res<Disfraces>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut copas: Query<(&mut Transform, &mut Visibility, &Copa)>,
    mut ultima: Local<Option<f32>>,
) {
    let a = t.parametros().abstraccion;
    if *ultima == Some(a) {
        return;
    }
    *ultima = Some(a);
    // El color cambia sobre todo al final, cuando ya no cabe duda.
    let k = smoothstep(0.15, 0.75, a);
    for d in &disfraces.0 {
        if let Some(mut m) = mats.get_mut(&d.material) {
            let color = d.real.mix(&d.aparente, k);
            match &d.pintura {
                Some(p) if k >= PINTADO_DESDE => {
                    m.base_color = tinte(color, p.medio);
                    if m.base_color_texture.is_none() {
                        m.base_color_texture = Some(p.imagen.clone());
                    }
                }
                _ => {
                    m.base_color = color;
                    m.base_color_texture = None;
                }
            }
        }
    }
    let copa = smoothstep(0.45, 1.0, a);
    for (mut tr, mut ve, c) in &mut copas {
        tr.scale = c.escala * copa;
        ve.set_if_neq(se_pinta(copa));
    }
}

/// Parpadeo: el gesto más pequeño que dice «está vivo».
fn parpadear(
    personas: Query<(&Animacion, &Children)>,
    cuerpos: Query<&Children, With<Cuerpo>>,
    mut ojos: Query<&mut Transform, (With<Ojo>, Without<Boca>)>,
    mut bocas: Query<&mut Transform, (With<Boca>, Without<Ojo>)>,
) {
    for (anim, hijos) in &personas {
        let ciclo = (anim.fase * 0.22 + anim.desfase).fract();
        let cerrado = if ciclo < 0.035 { 0.12 } else { 1.0 };
        // Sonrisa que se ensancha despacio.
        let sonrisa = 1.0 + (anim.fase * 0.2 + anim.desfase * 5.0).sin().max(0.0) * 0.35;
        for hijo in hijos.iter() {
            let Ok(partes) = cuerpos.get(hijo) else {
                continue;
            };
            for parte in partes.iter() {
                if let Ok(mut t) = ojos.get_mut(parte) {
                    t.scale.y *= cerrado;
                }
                if let Ok(mut t) = bocas.get_mut(parte) {
                    t.scale.x *= sonrisa;
                }
            }
        }
    }
}
