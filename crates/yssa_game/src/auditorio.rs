//! El auditorio: suelo de tablones, plataforma, mesa de demostraciones,
//! filas de asientos, ventanas y el Valle diminuto sobre la mesa.
//!
//! Todo con primitivas y colores planos de la paleta de los bocetos. El arte
//! pintado y el shader de acuarela llegan en los hitos 7 y siguientes.

use bevy::light::{CascadeShadowConfigBuilder, NotShadowCaster};
use bevy::math::Affine2;
use bevy::prelude::*;

use crate::persona::{
    Disfraces, Disfraz, MEDIO_MESA, MEDIO_ROCA, MEDIO_SUELO, Pintura, Pose, SpawnPersona, juntar,
    mosaico, tinte,
};
use crate::reloj::Reloj;

pub struct AuditorioPlugin;

impl Plugin for AuditorioPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(GlobalAmbientLight {
            color: Color::srgb(1.0, 0.93, 0.82),
            brightness: 900.0,
            affects_lightmapped_meshes: true,
        })
        .add_systems(Startup, (crear_auditorio, crear_publico, crear_valle))
        .add_systems(Update, correr_la_luz);
    }
}

// Paleta tomada de los bocetos en acuarela.
const MADERA_SUELO: Color = Color::srgb(0.80, 0.66, 0.45);
const MADERA_JUNTA: Color = Color::srgb(0.55, 0.40, 0.25);
const MADERA_MESA: Color = Color::srgb(0.62, 0.45, 0.30);
const PLATAFORMA: Color = Color::srgb(0.58, 0.47, 0.36);
const ASIENTO: Color = Color::srgb(0.66, 0.56, 0.44);
const ROCA: Color = Color::srgb(0.58, 0.56, 0.52);
const ROCA_OSCURA: Color = Color::srgb(0.44, 0.42, 0.40);
const PARED: Color = Color::srgb(0.86, 0.80, 0.70);

/// Medidas del salón, en metros.
const ANCHO_SALON: f32 = 22.0;
const FONDO_SALON: f32 = 18.0;
const FILAS: usize = 5;
const ASIENTOS_POR_FILA: usize = 10;
const SEPARACION_ASIENTOS: f32 = 0.95;
pub const SEPARACION_FILAS: f32 = 1.25;
pub const PRIMERA_FILA_Z: f32 = -1.4;
/// La mesa de demostraciones: la meseta del Valle.
pub const MESA_CENTRO: Vec3 = Vec3::new(0.0, 0.78, -3.4);
pub const MESA_TAMANO: Vec3 = Vec3::new(4.0, 0.06, 1.3);

#[derive(Component)]
struct Sol;

fn material(mats: &mut Assets<StandardMaterial>, color: Color) -> Handle<StandardMaterial> {
    mats.add(StandardMaterial {
        base_color: color,
        perceptual_roughness: 0.95,
        reflectance: 0.15,
        ..default()
    })
}

fn caja(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mat: Handle<StandardMaterial>,
    centro: Vec3,
    tamano: Vec3,
) {
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::from_size(tamano))),
        MeshMaterial3d(mat),
        Transform::from_translation(centro),
    ));
}

/// Una caja en su sitio, para juntarla con otras del mismo material.
fn tabla(centro: Vec3, tamano: Vec3) -> Mesh {
    Mesh::from(Cuboid::from_size(tamano)).translated_by(centro)
}

fn crear_auditorio(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    assets: Res<AssetServer>,
) {
    // Suelo de tablones: las juntas son las «grietas del norte» del Valle.
    // La textura trae cuatro tablones: un mosaico cada cuatro juntas (1,28 m).
    let suelo = mats.add(StandardMaterial {
        base_color: tinte(MADERA_SUELO, MEDIO_SUELO),
        base_color_texture: Some(mosaico(&assets, "arte/texturas/madera_suelo_512.png")),
        uv_transform: Affine2::from_scale(Vec2::new(ANCHO_SALON / 1.28, FONDO_SALON / 1.28)),
        perceptual_roughness: 0.95,
        reflectance: 0.15,
        ..default()
    });
    let junta = material(&mut mats, MADERA_JUNTA);
    caja(
        &mut commands,
        &mut meshes,
        suelo,
        Vec3::new(0.0, -0.05, 0.0),
        Vec3::new(ANCHO_SALON, 0.1, FONDO_SALON),
    );
    let mut juntas = Vec::new();
    let mut z = -FONDO_SALON / 2.0;
    while z < FONDO_SALON / 2.0 {
        juntas.push(tabla(
            Vec3::new(0.0, 0.001, z),
            Vec3::new(ANCHO_SALON, 0.002, 0.025),
        ));
        z += 0.32;
    }
    commands.spawn((
        Mesh3d(meshes.add(juntar(Vec3::ZERO, juntas))),
        MeshMaterial3d(junta),
        NotShadowCaster,
    ));

    // Plataforma de la oradora, detrás de la mesa.
    caja(
        &mut commands,
        &mut meshes,
        material(&mut mats, PLATAFORMA),
        Vec3::new(0.0, 0.1, -6.6),
        Vec3::new(11.0, 0.2, 3.0),
    );
    // Pared del fondo del salón, a espaldas del público.
    caja(
        &mut commands,
        &mut meshes,
        material(&mut mats, PARED),
        Vec3::new(0.0, 2.5, FONDO_SALON / 2.0 + 0.1),
        Vec3::new(ANCHO_SALON, 5.0, 0.2),
    );

    // La mesa de demostraciones: tablero y patas.
    let madera = material(&mut mats, MADERA_MESA);
    let tablero = mats.add(StandardMaterial {
        base_color: tinte(MADERA_MESA, MEDIO_MESA),
        base_color_texture: Some(mosaico(&assets, "arte/texturas/madera_mesa_1024.png")),
        uv_transform: Affine2::from_scale(Vec2::new(MESA_TAMANO.x / 1.2, MESA_TAMANO.z / 1.2)),
        perceptual_roughness: 0.95,
        reflectance: 0.15,
        ..default()
    });
    caja(
        &mut commands,
        &mut meshes,
        tablero,
        MESA_CENTRO,
        MESA_TAMANO,
    );
    for (sx, sz) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let p = MESA_CENTRO + Vec3::new(sx * 1.85, -0.4, sz * 0.55);
        caja(
            &mut commands,
            &mut meshes,
            madera.clone(),
            p,
            Vec3::new(0.08, 0.75, 0.08),
        );
    }

    // Ventanas altas a poniente: los pilares parten el sol en franjas.
    let pared = material(&mut mats, PARED);
    let x = ANCHO_SALON / 2.0 + 0.2;
    caja(
        &mut commands,
        &mut meshes,
        pared.clone(),
        Vec3::new(x, 0.6, 0.0),
        Vec3::new(0.25, 1.2, FONDO_SALON),
    );
    caja(
        &mut commands,
        &mut meshes,
        pared.clone(),
        Vec3::new(x, 4.6, 0.0),
        Vec3::new(0.25, 0.8, FONDO_SALON),
    );
    let mut z = -FONDO_SALON / 2.0;
    while z <= FONDO_SALON / 2.0 {
        caja(
            &mut commands,
            &mut meshes,
            pared.clone(),
            Vec3::new(x, 2.6, z),
            Vec3::new(0.25, 3.2, 0.9),
        );
        z += 2.1;
    }

    // El sol de la mañana entra de lado y bajo.
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(1.0, 0.92, 0.78),
            illuminance: 9_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::default(),
        CascadeShadowConfigBuilder {
            maximum_distance: 3_000.0,
            first_cascade_far_bound: 400.0,
            ..default()
        }
        .build(),
        Sol,
    ));
}

/// «La luz que se corre»: el sol se mueve con el tiempo humano, así que en el
/// Valle parece quieto y en el aplauso ya se nota.
fn correr_la_luz(reloj: Res<Reloj>, mut sol: Query<&mut Transform, With<Sol>>) {
    let Ok(mut t) = sol.single_mut() else {
        return;
    };
    let h = reloj.tiempo.humano as f32;
    let azimut = -0.35 + 0.35 * (h * 0.02).sin();
    let elevacion: f32 = 0.55;
    let desde = Vec3::new(
        elevacion.cos() * azimut.cos(),
        elevacion.sin(),
        elevacion.cos() * azimut.sin(),
    );
    *t = Transform::from_translation(desde).looking_at(Vec3::ZERO, Vec3::Y);
}

fn crear_publico(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut disfraces: ResMut<Disfraces>,
    assets: Res<AssetServer>,
) {
    let roca = Pintura {
        imagen: mosaico(&assets, "arte/texturas/roca_512.png"),
        medio: MEDIO_ROCA,
    };
    // Desde el Valle, los asientos son roca: «soportes de bordes rectos en serie».
    let asiento = material(&mut mats, ROCA);
    let respaldo = material(&mut mats, ROCA_OSCURA);
    disfraces.0.push(Disfraz {
        material: asiento.clone(),
        real: ASIENTO,
        aparente: ROCA,
        pintura: Some(roca.clone()),
    });
    disfraces.0.push(Disfraz {
        material: respaldo.clone(),
        real: MADERA_JUNTA,
        aparente: ROCA_OSCURA,
        pintura: Some(roca),
    });
    // Asientos vacíos: «la silla de más».
    let vacios = [(0, 9), (2, 0), (3, 5), (4, 8)];
    let mut n = 0u32;
    let (mut asientos, mut respaldos) = (Vec::new(), Vec::new());
    for fila in 0..FILAS {
        for i in 0..ASIENTOS_POR_FILA {
            let x = (i as f32 - (ASIENTOS_POR_FILA as f32 - 1.0) / 2.0) * SEPARACION_ASIENTOS;
            let z = PRIMERA_FILA_Z + fila as f32 * SEPARACION_FILAS;
            // Asientos plegables: los «soportes de bordes rectos en serie».
            asientos.push(tabla(Vec3::new(x, 0.43, z), Vec3::new(0.5, 0.06, 0.48)));
            respaldos.push(tabla(
                Vec3::new(x, 0.7, z + 0.26),
                Vec3::new(0.5, 0.55, 0.05),
            ));
            if vacios.contains(&(fila, i)) {
                continue;
            }
            commands.queue(SpawnPersona {
                posicion: Vec3::new(x, 0.46, z),
                mirando: Vec3::NEG_Z,
                pose: Pose::Sentada,
                semilla: n,
            });
            n += 1;
        }
    }
    for (piezas, material) in [(asientos, asiento), (respaldos, respaldo)] {
        commands.spawn((
            Mesh3d(meshes.add(juntar(Vec3::ZERO, piezas))),
            MeshMaterial3d(material),
        ));
    }
    // Ada, de pie junto a la mesa y vuelta hacia ella: el «árbol de la plataforma».
    commands.queue(SpawnPersona {
        posicion: Vec3::new(-2.9, 0.0, -3.5),
        mirando: Vec3::new(1.0, 0.0, 0.35),
        pose: Pose::Oradora,
        semilla: 999,
    });
    // El empleado apoyado en la puerta: el «árbol del lindero».
    commands.queue(SpawnPersona {
        posicion: Vec3::new(-8.5, 0.0, 5.5),
        mirando: Vec3::new(0.6, 0.0, -1.0),
        pose: Pose::DePie,
        semilla: 1234,
    });
}

/// El Valle: asentamientos, cultivos y caminos de milímetros sobre la mesa y al
/// pie de ella. A esta escala se ven como textura, que es lo que son para Irene.
fn crear_valle(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    let colores = [
        Color::srgb(0.72, 0.42, 0.28),
        Color::srgb(0.80, 0.60, 0.35),
        Color::srgb(0.48, 0.55, 0.32),
        Color::srgb(0.62, 0.36, 0.30),
    ];
    let mats: Vec<_> = colores.iter().map(|c| material(&mut mats, *c)).collect();
    let casita = Mesh::from(Cuboid::new(0.025, 0.02, 0.025));
    let cultivo = Mesh::from(Cuboid::new(0.08, 0.003, 0.05));
    // Son setecientas: van en una malla por color.
    let mut de_cada_color = vec![Vec::new(); mats.len()];
    let mut azar = Azar(7);
    let tapa = MESA_CENTRO.y + MESA_TAMANO.y / 2.0;
    for k in 0..700 {
        // La mayoría sobre la meseta; el resto, al pie de la mesa y en las juntas.
        let (centro, radio, y) = if k < 500 {
            (MESA_CENTRO, Vec2::new(1.9, 0.6), tapa)
        } else {
            (Vec3::new(0.0, 0.0, -3.4), Vec2::new(3.0, 1.6), 0.0)
        };
        let p = Vec3::new(
            centro.x + azar.signo() * radio.x,
            y,
            centro.z + azar.signo() * radio.y,
        );
        let es_cultivo = azar.unidad() < 0.35;
        let mesh = if es_cultivo {
            cultivo.clone()
        } else {
            casita.clone()
        };
        let color = if es_cultivo {
            2
        } else {
            (azar.unidad() * 4.0) as usize % 4
        };
        de_cada_color[color].push(
            mesh.transformed_by(
                Transform::from_translation(p + Vec3::Y * 0.01)
                    .with_rotation(Quat::from_rotation_y(azar.unidad() * 0.6)),
            ),
        );
    }
    for (piezas, mat) in de_cada_color.into_iter().zip(mats) {
        commands.spawn((
            Mesh3d(meshes.add(juntar(Vec3::ZERO, piezas))),
            MeshMaterial3d(mat),
            NotShadowCaster,
        ));
    }
}

/// Generador pseudoaleatorio mínimo y determinista, para no añadir dependencias.
pub struct Azar(pub u32);

impl Azar {
    pub fn unidad(&mut self) -> f32 {
        // xorshift32
        let mut x = self.0.max(1);
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        (x as f32) / (u32::MAX as f32)
    }

    pub fn signo(&mut self) -> f32 {
        self.unidad() * 2.0 - 1.0
    }
}
