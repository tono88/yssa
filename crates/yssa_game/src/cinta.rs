//! La Cinta: la pared amarilla que rodea la meseta en el último círculo.
//!
//! Es la cinta que Ada ató alrededor de la mesa, vista desde encima de la
//! mesa: altísima, sin costuras, y se pierde hacia arriba. Nadie la ha
//! cruzado, y tampoco hace falta impedirlo: va por el borde, por donde la
//! meseta ya se acaba. Por el lado del sur no se levanta, porque quedaría
//! entre la cámara y el narrador.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::sprite_render::AlphaMode2d;
use yssa_core::mapa::Mapa;

use crate::hojas::{Hojas, MESETA};
use crate::valle::{DelMapa, Juego, Vista, a_mundo};

/// El centro desde el que se busca el borde, en px de la hoja.
const CENTRO: (f32, f32) = (1010.0, 640.0);
/// Desde el sur del poniente hasta el sur del oriente, por el norte, en
/// radianes (la y de la hoja baja al sur).
const DESDE: f32 = std::f32::consts::PI - 0.30;
const HASTA: f32 = std::f32::consts::TAU + 0.35;
const TRAMOS: usize = 120;
/// Lo que sube antes de perderse, y en cuántas franjas.
const ALTO: f32 = 640.0;
const FRANJAS: usize = 8;
/// La luz amarilla que deja en el suelo, hacia dentro.
const REFLEJO: f32 = 150.0;
const AMARILLO: Vec3 = Vec3::new(0.97, 0.80, 0.24);

#[derive(Component)]
struct Cinta;

/// El borde de la meseta, de un lado al otro por el norte, en px de la hoja.
fn borde(mapa: &Mapa) -> Vec<(f32, f32)> {
    let (ox, oy) = mapa.origen();
    let lejos: Vec<f32> = (0..=TRAMOS)
        .map(|i| {
            let a = DESDE + (HASTA - DESDE) * i as f32 / TRAMOS as f32;
            (0..400)
                .map(|k| k as f32 * 4.0)
                .filter(|r| {
                    mapa.caminable(ox + CENTRO.0 + a.cos() * r, oy + CENTRO.1 + a.sin() * r)
                })
                .fold(0.0, f32::max)
        })
        .collect();
    // Tensa: el borde del papel tiene picos; una cinta, no.
    (0..=TRAMOS)
        .map(|i| {
            let (de, a) = (i.saturating_sub(4), (i + 4).min(TRAMOS));
            let r = lejos[de..=a].iter().sum::<f32>() / (a - de + 1) as f32 + 14.0;
            let a = DESDE + (HASTA - DESDE) * i as f32 / TRAMOS as f32;
            (CENTRO.0 + a.cos() * r, CENTRO.1 + a.sin() * r)
        })
        .collect()
}

fn malla(mapa: &Mapa) -> Mesh {
    let (ox, oy) = mapa.origen();
    let borde = borde(mapa);
    let mut sitios: Vec<[f32; 3]> = Vec::new();
    let mut color: Vec<[f32; 4]> = Vec::new();
    let mut orden: Vec<u32> = Vec::new();
    for (i, &(x, y)) in borde.iter().enumerate() {
        // Las puntas se deshacen en el papel, sin un canto.
        let punta = i.min(TRAMOS - i) as f32 / 14.0;
        let punta = punta.min(1.0);
        // Pliegues anchos, como los de una cinta de plástico tensa.
        let t = i as f32;
        let pliegue = 0.93 + 0.05 * (t * 0.55).sin() + 0.03 * (t * 1.31 + 1.0).sin();
        // La primera fila es la luz en el suelo; las demás suben.
        let hacia = Vec2::new(CENTRO.0 - x, CENTRO.1 - y).normalize_or_zero() * REFLEJO;
        let dentro = a_mundo(mapa, (ox + x + hacia.x, oy + y + hacia.y));
        let pie = a_mundo(mapa, (ox + x, oy + y));
        let tono = |k: f32, alfa: f32| {
            let c = AMARILLO * k;
            [c.x, c.y, c.z, alfa * punta]
        };
        sitios.push(dentro.extend(0.6).to_array());
        color.push(tono(1.0, 0.0));
        sitios.push(pie.extend(0.6).to_array());
        color.push(tono(1.0, 0.34));
        for f in 0..=FRANJAS {
            let s = f as f32 / FRANJAS as f32;
            sitios.push(pie.extend(ALTO * s).to_array());
            // Al pie, más sombra; arriba se pierde en el papel.
            let k = pliegue * (0.86 + 0.14 * (s * 6.0).min(1.0));
            color.push(tono(k, 0.94 * (1.0 - s * s)));
        }
    }
    let fila = FRANJAS as u32 + 3;
    for i in 0..TRAMOS as u32 {
        for f in (0..fila - 1).filter(|f| *f != 1) {
            let (a, b) = (i * fila + f, (i + 1) * fila + f);
            orden.extend([a, b, b + 1, a, b + 1, a + 1]);
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, sitios)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0f32, 0.0]; color.len()])
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, color)
    .with_inserted_indices(Indices::U32(orden))
}

/// La levanta la primera vez que se vuelve a la meseta, y la enseña allí.
fn levantar(
    mut commands: Commands,
    juego: Res<Juego>,
    hojas: Res<Hojas>,
    vista: Res<Vista>,
    mut mallas: ResMut<Assets<Mesh>>,
    mut colores: ResMut<Assets<ColorMaterial>>,
    mut cinta: Query<&mut Visibility, With<Cinta>>,
) {
    let se_ve =
        crate::regreso::es(&juego.partida) && hojas.actual() == MESETA && *vista == Vista::Valle;
    if let Ok(mut ver) = cinta.single_mut() {
        ver.set_if_neq(if se_ve {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    } else if se_ve {
        commands.spawn((
            Mesh2d(mallas.add(malla(&hojas.mapas()[MESETA]))),
            MeshMaterial2d(colores.add(ColorMaterial {
                alpha_mode: AlphaMode2d::Blend,
                ..default()
            })),
            Transform::from_xyz(0.0, 0.0, 0.9),
            Cinta,
            crate::tercera::MallaQueSeTine,
            DelMapa,
        ));
    }
}

pub struct CintaPlugin;

impl Plugin for CintaPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, levantar.run_if(resource_exists::<Hojas>));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_cinta_va_por_el_borde_y_no_encierra_nada_que_se_pise() {
        let hojas = Hojas::nuevas(crate::valle::cargar_mapa());
        let mapa = &hojas.mapas()[MESETA];
        let borde = borde(mapa);
        assert_eq!(borde.len(), TRAMOS + 1);
        // Pasa por fuera del montacargas y de la cápsula.
        let radio = |(x, y): (f32, f32)| (x - CENTRO.0).hypot(y - CENTRO.1);
        assert!(borde.iter().all(|p| radio(*p) > 300.0));
        assert!(borde[0].0 < 200.0 && borde[TRAMOS].0 > 1800.0);
        // Por el norte del todo, y nunca por delante del narrador al sur.
        assert!(borde.iter().map(|p| p.1).fold(f32::MAX, f32::min) < 120.0);
        assert!(borde.iter().all(|p| p.1 < 1000.0));
        // Sin saltos: es una pieza.
        for par in borde.windows(2) {
            let salto = (par[0].0 - par[1].0).hypot(par[0].1 - par[1].1);
            assert!(salto < 90.0, "{salto}");
        }
    }
}
