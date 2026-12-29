//! Varios planos de hondura sobre el mapa, que se mueven a distinto paso.
//!
//! El suelo pintado es un plano; encima van otros que no corren igual
//! cuando el narrador anda, como en los dibujos animados de varios cristales:
//!
//! - las sombras que cruzan, pegadas al suelo: manchas frías que pasan
//!   despacio de oriente a poniente (la luz que se corre);
//! - el polvo en la luz, a media altura: motas doradas que al andar se
//!   corren algo más que el suelo;
//! - el primer plano: matas desenfocadas muy cerca del ojo, que pasan
//!   deprisa y se apartan del narrador para no taparlo.
//!
//! Y lo que se mueve en el propio suelo: el polvo que levanta quien anda
//! por un camino y las ondas del agua del pozo y del remolino. Nada de esto
//! toca las reglas. Con «reducir movimiento» quedan las sombras quietas y
//! nada más. Los dibujos salen de `tools/arte/planos.py`. Las grietas y las
//! galerías, de perfil, ya llevan sus propias capas (`grieta.rs`).

use bevy::prelude::*;

use crate::interfaz::Movimiento;
use crate::tercera::Tercera;
use crate::valle::{CamaraValle, DelMapa, Figura, MapaDelValle, Narrador, Vista, a_mundo, a_px};

const CLARO: &str = "arte/valle/planos/claro.png";
const ONDA: &str = "arte/valle/planos/onda.png";
const PRIMER_PLANO: &str = "arte/valle/planos/primer_plano.png";

/// Cuánto más que el suelo se corre cada plano al andar.
const PASO_DEL_POLVO: f32 = 0.32;
const PASO_DEL_PRIMER_PLANO: f32 = 0.85;
// Lo de delante corre más que lo de en medio, y todo más que el suelo.
const _: () = assert!(PASO_DEL_PRIMER_PLANO > PASO_DEL_POLVO && PASO_DEL_POLVO > 0.0);
/// Lo que se ve del mundo cuando no se sabe (px), y cuánto más que eso mide
/// la baldosa en la que se repite cada plano.
const VISTA_SI_NO_SE_SABE: Vec2 = Vec2::new(640.0, 400.0);
const BALDOSA_DE_SOMBRAS: f32 = 2.4;
const BALDOSA_DE_MOTAS: f32 = 1.3;
const BALDOSA_DE_MATAS: f32 = 1.5;
/// Cuántos hay de cada cosa.
const SOMBRAS: usize = 7;
const MOTAS: usize = 30;
const MATAS: usize = 4;
/// A qué parte del alto de la vista se aparta (se aclara) una mata del
/// primer plano que queda cerca del narrador.
const APARTA_A: f32 = 0.42;
/// El polvo de los pasos: cuántas nubes hay y lo que dura cada una.
const NUBES: usize = 14;
const DURA_LA_NUBE: f32 = 0.7;
/// Lo que hay que andar para levantar otra.
const UN_PASO: f32 = 26.0;
/// A qué distancia de la raya de un camino se pisa todavía su tierra.
const ANCHO_DEL_CAMINO: f32 = 24.0;
/// El agua que hay pintada en el mapa del Valle: dónde (px del mapa) y lo
/// ancha que es. El pozo de la plaza mayor y el ojo del remolino.
const AGUAS: [((f32, f32), f32); 2] = [((740.0, 1140.0), 17.0), ((3330.0, 380.0), 34.0)];
/// Cuántas ondas lleva cada agua a la vez y lo que tarda una en abrirse.
const ONDAS: usize = 3;
const DURA_LA_ONDA: f32 = 3.6;

const Z_SOMBRAS: f32 = 1.2;
const Z_ONDAS: f32 = 1.4;
const Z_NUBES: f32 = 1.6;
const Z_MOTAS: f32 = 6.0;
const Z_PRIMER_PLANO: f32 = 8.0;

/// Un número entre 0 y 1 que sale siempre igual para el mismo par.
fn azar(i: usize, n: u32) -> f32 {
    let x = (i as u32).wrapping_mul(2_654_435_761) ^ n.wrapping_mul(40_503).wrapping_add(977);
    ((x.wrapping_mul(2_246_822_519) >> 8) & 0xffff) as f32 / 65_535.0
}

/// Dónde cae algo que se repite por baldosas, visto desde `centro`: siempre
/// a menos de media baldosa.
fn en_la_baldosa(base: Vec2, centro: Vec2, baldosa: Vec2) -> Vec2 {
    let d = base - centro;
    centro
        + Vec2::new(
            (d.x + baldosa.x / 2.0).rem_euclid(baldosa.x) - baldosa.x / 2.0,
            (d.y + baldosa.y / 2.0).rem_euclid(baldosa.y) - baldosa.y / 2.0,
        )
}

/// Cuánto se ve una mata del primer plano según lo lejos que le queda el
/// narrador (`distancia`, medida en altos de la vista): encima de él, nada.
fn se_aparta(distancia: f32) -> f32 {
    ((distancia - APARTA_A * 0.45) / (APARTA_A * 0.55)).clamp(0.0, 1.0)
}

/// Si en ese punto del mapa hay camino de tierra que levante polvo.
fn en_un_camino(mapa: &yssa_core::mapa::Mapa, (x, y): (f32, f32)) -> bool {
    let p = Vec2::new(x, y);
    mapa.datos.rutas.iter().any(|ruta| {
        ruta.puntos.windows(2).any(|tramo| {
            let a = Vec2::from(tramo[0]);
            let b = Vec2::from(tramo[1]);
            let largo = (b - a).length_squared().max(1.0);
            let t = ((p - a).dot(b - a) / largo).clamp(0.0, 1.0);
            p.distance(a + (b - a) * t) <= ANCHO_DEL_CAMINO
        })
    })
}

#[derive(Component)]
enum Plano {
    Sombra(usize),
    Mota(usize),
    Mata(usize),
}

/// Una nube de polvo de un paso: cuánto lleva en el aire (o nada, si espera).
#[derive(Component)]
struct Nube(Option<f32>);

/// Una onda del agua: en qué momento de su vuelta sale y lo ancha que llega.
#[derive(Component)]
struct Onda {
    desfase: f32,
    ancho: f32,
}

fn preparar(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mapa: Res<MapaDelValle>,
    mut rejillas: ResMut<Assets<TextureAtlasLayout>>,
) {
    let claro: Handle<Image> = assets.load(CLARO);
    for i in 0..SOMBRAS {
        let lado = 230.0 + 230.0 * azar(i, 1);
        commands.spawn((
            Sprite {
                image: claro.clone(),
                color: Color::srgba(0.27, 0.24, 0.4, 0.0),
                custom_size: Some(Vec2::new(lado * 1.6, lado)),
                ..default()
            },
            Transform::from_xyz(0.0, 0.0, Z_SOMBRAS)
                .with_rotation(Quat::from_rotation_z(azar(i, 2) * 3.0)),
            Visibility::Hidden,
            Plano::Sombra(i),
            DelMapa,
        ));
    }
    for i in 0..MOTAS {
        let lado = 3.0 + 6.0 * azar(i, 3).powi(2);
        commands.spawn((
            Sprite {
                image: claro.clone(),
                color: Color::srgba(0.93, 0.7, 0.3, 0.0),
                custom_size: Some(Vec2::splat(lado)),
                ..default()
            },
            Transform::from_xyz(0.0, 0.0, Z_MOTAS),
            Visibility::Hidden,
            Plano::Mota(i),
            DelMapa,
        ));
    }
    let rejilla = rejillas.add(TextureAtlasLayout::from_grid(
        UVec2::splat(256),
        4,
        1,
        None,
        None,
    ));
    for i in 0..MATAS {
        commands.spawn((
            Sprite {
                image: assets.load(PRIMER_PLANO),
                texture_atlas: Some(TextureAtlas {
                    layout: rejilla.clone(),
                    index: i % 4,
                }),
                color: Color::srgba(1.0, 1.0, 1.0, 0.0),
                flip_x: azar(i, 4) > 0.5,
                ..default()
            },
            Transform::from_xyz(0.0, 0.0, Z_PRIMER_PLANO)
                .with_scale(Vec3::splat(0.5 + 0.25 * azar(i, 5))),
            Visibility::Hidden,
            Plano::Mata(i),
            // De noche también se oscurecen, como lo que hay detrás.
            crate::relieve::SeTine,
            DelMapa,
        ));
    }
    for _ in 0..NUBES {
        commands.spawn((
            Sprite {
                image: claro.clone(),
                color: Color::srgba(0.72, 0.6, 0.44, 0.0),
                custom_size: Some(Vec2::splat(10.0)),
                ..default()
            },
            Transform::from_xyz(0.0, 0.0, Z_NUBES),
            Visibility::Hidden,
            Nube(None),
            DelMapa,
        ));
    }
    let onda: Handle<Image> = assets.load(ONDA);
    for (donde, ancho) in AGUAS {
        let sitio = a_mundo(&mapa.0, donde);
        for k in 0..ONDAS {
            commands.spawn((
                Sprite {
                    image: onda.clone(),
                    color: Color::srgba(0.95, 0.98, 1.0, 0.0),
                    custom_size: Some(Vec2::new(2.0, 1.6)),
                    ..default()
                },
                Transform::from_translation(sitio.extend(Z_ONDAS)),
                Onda {
                    desfase: k as f32 / ONDAS as f32,
                    ancho,
                },
                DelMapa,
            ));
        }
    }
}

/// Coloca cada plano según por dónde va la cámara.
fn mover_los_planos(
    time: Res<Time>,
    movimiento: Res<Movimiento>,
    vista: Res<Vista>,
    perfil: Res<crate::grieta::Perfil>,
    tercera: Res<Tercera>,
    (luz, hojas): (Res<crate::relieve::LuzDelDia>, Res<crate::hojas::Hojas>),
    camara: Query<(&Transform, &Projection), (With<CamaraValle>, Without<Plano>)>,
    narrador: Query<&Transform, (With<Narrador>, Without<Plano>)>,
    mut planos: Query<(&Plano, &mut Transform, &mut Sprite, &mut Visibility)>,
) {
    let (Ok((c, lente)), Ok(n)) = (camara.single(), narrador.single()) else {
        return;
    };
    // Bajo techo no cruzan sombras ni se mete una mata por delante.
    let se_ve = *vista == Vista::Valle && !perfil.ocupado() && !hojas.bajo_techo();
    let quieto = movimiento.reducido;
    let t = if quieto { 0.0 } else { time.elapsed_secs() };
    let narrador = n.translation.truncate();
    // En tercera persona la cámara no está sobre lo que mira: los planos se
    // reparten alrededor del narrador, y la hondura la pone la perspectiva.
    let en_3d = tercera.activa();
    let (centro, ve) = match lente {
        Projection::Orthographic(o) if !en_3d => (c.translation.truncate(), o.area.size()),
        _ => (narrador, VISTA_SI_NO_SE_SABE),
    };
    let ve = if ve.x > 1.0 && ve.y > 1.0 {
        ve
    } else {
        VISTA_SI_NO_SE_SABE
    };
    let de_dia = 1.0 - luz.noche;
    for (plano, mut tr, mut dibujo, mut visible) in &mut planos {
        let (sitio, alfa) = match *plano {
            Plano::Sombra(i) => {
                // Cruzan despacio hacia poniente, cada una a su paso.
                let baldosa = ve * BALDOSA_DE_SOMBRAS;
                let base = Vec2::new(azar(i, 6), azar(i, 7)) * baldosa
                    + Vec2::new(
                        -(7.0 + 6.0 * azar(i, 8)) * t,
                        2.0 * (t * 0.05 + i as f32).sin(),
                    );
                (
                    en_la_baldosa(base, centro, baldosa).extend(Z_SOMBRAS),
                    (0.1 + 0.07 * azar(i, 9)) * de_dia,
                )
            }
            Plano::Mota(i) if !quieto => {
                let baldosa = ve * BALDOSA_DE_MOTAS;
                let base = Vec2::new(azar(i, 10), azar(i, 11)) * baldosa
                    + Vec2::new(
                        4.0 * t + 9.0 * (t * 0.31 + i as f32).sin(),
                        3.0 * t + 6.0 * (t * 0.23 + 2.0 * i as f32).cos(),
                    )
                    - centro * if en_3d { 0.0 } else { PASO_DEL_POLVO };
                let parpadeo = 0.6 + 0.4 * (t * (0.5 + azar(i, 12)) + i as f32).sin();
                let alto = if en_3d {
                    18.0 + 70.0 * azar(i, 13)
                } else {
                    Z_MOTAS
                };
                (
                    en_la_baldosa(base, centro, baldosa).extend(alto),
                    (0.45 + 0.4 * azar(i, 14)) * parpadeo * (0.3 + 0.7 * de_dia),
                )
            }
            Plano::Mata(i) if !quieto && !en_3d => {
                let baldosa = ve * BALDOSA_DE_MATAS;
                let base =
                    Vec2::new(azar(i, 15), azar(i, 16)) * baldosa - centro * PASO_DEL_PRIMER_PLANO;
                let sitio = en_la_baldosa(base, centro, baldosa);
                tr.rotation = Quat::from_rotation_z(0.04 * (t * 0.7 + i as f32).sin());
                (
                    sitio.extend(Z_PRIMER_PLANO),
                    0.7 * se_aparta(sitio.distance(narrador) / ve.y),
                )
            }
            _ => (tr.translation, 0.0),
        };
        let quiere = if se_ve && alfa > 0.004 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        visible.set_if_neq(quiere);
        if quiere == Visibility::Hidden {
            continue;
        }
        tr.translation = sitio;
        if (dibujo.color.alpha() - alfa).abs() > 0.004 {
            dibujo.color.set_alpha(alfa);
        }
    }
}

/// Las ondas del agua: cada una se abre desde el centro y se apaga.
fn mover_el_agua(
    time: Res<Time>,
    movimiento: Res<Movimiento>,
    mut ondas: Query<(&Onda, &mut Transform, &mut Sprite)>,
) {
    let t = if movimiento.reducido {
        0.35
    } else {
        time.elapsed_secs() / DURA_LA_ONDA
    };
    for (onda, mut tr, mut dibujo) in &mut ondas {
        let v = (t + onda.desfase).fract();
        tr.scale = Vec3::splat(onda.ancho * (0.25 + 0.75 * v)).with_z(1.0);
        dibujo
            .color
            .set_alpha(0.55 * (1.0 - v) * (v * 6.0).min(1.0));
    }
}

/// El polvo que levanta el narrador al andar por un camino.
fn levantar_polvo(
    time: Res<Time>,
    movimiento: Res<Movimiento>,
    mapa: Res<MapaDelValle>,
    narrador: Query<(&Transform, &Figura), (With<Narrador>, Without<Nube>)>,
    mut nubes: Query<(&mut Nube, &mut Transform, &mut Sprite, &mut Visibility)>,
    mut andado: Local<Option<Vec2>>,
) {
    let Ok((n, figura)) = narrador.single() else {
        return;
    };
    let pies = n.translation.truncate();
    let en_camino = en_un_camino(&mapa.0, a_px(&mapa.0, pies));
    // Una nube nueva cada paso, si anda por tierra de camino.
    let ultima = andado.get_or_insert(pies);
    let un_paso_mas = ultima.distance(pies) >= UN_PASO;
    if un_paso_mas {
        *ultima = pies;
    }
    let mut libre = un_paso_mas && en_camino && figura.paso().is_some() && !movimiento.reducido;
    let dt = time.delta_secs();
    for (mut nube, mut tr, mut dibujo, mut visible) in &mut nubes {
        match &mut nube.0 {
            Some(edad) => {
                *edad += dt;
                let v = *edad / DURA_LA_NUBE;
                if v >= 1.0 {
                    nube.0 = None;
                    visible.set_if_neq(Visibility::Hidden);
                    continue;
                }
                tr.scale = Vec3::splat(1.0 + 2.2 * v);
                tr.translation.y += 7.0 * dt;
                dibujo.color.set_alpha(0.6 * (1.0 - v).powi(2));
            }
            None if libre => {
                libre = false;
                nube.0 = Some(0.0);
                tr.translation = (pies + Vec2::new(0.0, 1.0)).extend(Z_NUBES);
                tr.scale = Vec3::ONE;
                dibujo.color.set_alpha(0.6);
                visible.set_if_neq(Visibility::Inherited);
            }
            None => {}
        }
    }
}

pub struct PlanosPlugin;

impl Plugin for PlanosPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, preparar).add_systems(
            PostUpdate,
            (mover_los_planos, mover_el_agua, levantar_polvo)
                .before(bevy::transform::TransformSystems::Propagate),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lo_que_se_repite_cae_siempre_cerca_de_quien_mira() {
        let baldosa = Vec2::new(900.0, 620.0);
        for (base, centro) in [
            (Vec2::new(10.0, 10.0), Vec2::new(5000.0, -3000.0)),
            (Vec2::new(-7000.0, 420.0), Vec2::ZERO),
            (Vec2::new(31_000.0, 12.0), Vec2::new(30_400.0, 300.0)),
        ] {
            let p = en_la_baldosa(base, centro, baldosa);
            assert!((p.x - centro.x).abs() <= 450.0 && (p.y - centro.y).abs() <= 310.0);
            // Y es el mismo punto, corrido un número entero de baldosas.
            let vueltas = (p - base) / baldosa;
            assert!((vueltas.x - vueltas.x.round()).abs() < 1e-3);
            assert!((vueltas.y - vueltas.y.round()).abs() < 1e-3);
        }
    }

    #[test]
    fn el_primer_plano_no_tapa_al_narrador() {
        assert_eq!(se_aparta(0.0), 0.0);
        assert_eq!(se_aparta(APARTA_A * 0.4), 0.0);
        assert_eq!(se_aparta(APARTA_A), 1.0);
        assert!(se_aparta(APARTA_A * 0.7) > 0.0 && se_aparta(APARTA_A * 0.7) < 1.0);
    }

    #[test]
    fn el_agua_del_mapa_cae_dentro_de_el() {
        let mapa = crate::valle::cargar_mapa();
        let (w, h) = mapa.datos.tamano;
        for ((x, y), ancho) in AGUAS {
            assert!(x > 0.0 && y > 0.0 && x < w as f32 && y < h as f32);
            assert!(ancho > 4.0);
        }
    }

    #[test]
    fn solo_los_caminos_levantan_polvo() {
        let mapa = crate::valle::cargar_mapa();
        assert!(mapa.datos.rutas.len() >= 5);
        // En mitad del viejo camino hay polvo; lejos de todos, no.
        assert!(en_un_camino(&mapa, (300.0, 2150.0)));
        assert!(en_un_camino(&mapa, (310.0, 2140.0)));
        assert!(!en_un_camino(&mapa, (3000.0, 2300.0)));
    }

    #[test]
    fn los_dibujos_de_los_planos_estan() {
        for (ruta, ancho, alto) in [
            (CLARO, 128, 128),
            (ONDA, 128, 128),
            (PRIMER_PLANO, 1024, 256),
        ] {
            let hoja = format!("{}/../../assets/{ruta}", env!("CARGO_MANIFEST_DIR"));
            let bytes = std::fs::read(&hoja).unwrap_or_else(|_| panic!("falta {hoja}"));
            let w = u32::from_be_bytes(bytes[16..20].try_into().unwrap());
            let h = u32::from_be_bytes(bytes[20..24].try_into().unwrap());
            assert_eq!((w, h), (ancho, alto), "{ruta}");
        }
    }
}
