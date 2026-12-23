//! El mismo mapa, visto en tercera persona.
//!
//! En el último círculo el Valle ya no se mira desde arriba: la cámara baja
//! detrás del narrador y lo sigue. El escenario es la misma hoja pintada:
//! lo que en el plano no se pisa (muros, bancos, tapias) se levanta del
//! papel con su misma pintura, y la gente y las matas se ponen de pie. Las
//! reglas no cambian: se anda, se mira y se habla igual, desde otro sitio.
//!
//! Todo sigue siendo el mapa 2D del juego: la cámara del Valle cambia de
//! ortográfica a perspectiva y se inclina, y lo levantado son mallas que
//! tapan de verdad lo que tienen detrás.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::sprite_render::AlphaMode2d;
use yssa_core::mapa::Mapa;

use crate::hojas::Hojas;
use crate::valle::{CamaraValle, DelMapa, Juego, MapaDelValle, Narrador, Vista, a_mundo};

/// Lo que mide una celda de la rejilla del mapa, en px.
const CELDA: f32 = 8.0;
/// Cuánto se levanta lo que no se pisa: lo que toca suelo, y cada celda
/// más hacia dentro, hasta el tope.
const ALTO_AL_BORDE: f32 = 15.0;
const ALTO_POR_CELDA: f32 = 11.0;
const CELDAS_DE_TOPE: u8 = 4;
/// La cámara: cuánto se tumba desde la vertical, a qué distancia sigue al
/// narrador, cuánto abre y a qué punto mira (algo por delante y a media altura).
const TUMBADA: f32 = 0.92;
const DISTANCIA: f32 = 470.0;
const ABRE: f32 = 0.56;
const MIRA: Vec3 = Vec3::new(0.0, 46.0, 24.0);
/// Cuánto se endereza lo que está de pie: casi a plomo.
const DE_PIE: f32 = 1.38;
/// La luz no da igual en lo alto que en las caras.
const CARA_AL_SUR: f32 = 0.7;
const CARA_AL_LADO: f32 = 0.82;

/// Lo que se pone de pie cuando la cámara baja: gente, matas, objetos.
#[derive(Component)]
pub(crate) struct DePie;

/// Lo que cuelga de alguien de pie y debe seguir tumbado en el suelo.
#[derive(Component)]
pub(crate) struct Tumbado;

/// Lo levantado de una hoja.
#[derive(Component)]
struct Levantado(usize);

/// Cómo se mira: cuánto se tumba la cámara desde la vertical, cuánto se
/// endereza lo que está de pie y si lo que no se pisa se levanta en bloque.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Lente {
    tumbada: f32,
    de_pie: f32,
    con_relieve: bool,
}

/// La del regreso: la cámara detrás del narrador y el mundo levantado.
const DE_CERCA: Lente = Lente {
    tumbada: TUMBADA,
    de_pie: DE_PIE,
    con_relieve: true,
};

impl Lente {
    /// Una lente a medio tumbar, con el papel del mapa plano y lo demás de
    /// pie sobre él, como un teatrillo.
    fn de_teatrillo(tumbada: f32) -> Lente {
        Lente {
            tumbada,
            de_pie: (tumbada * 1.5).min(DE_PIE),
            con_relieve: false,
        }
    }
}

#[derive(Resource, Default)]
pub(crate) struct Tercera {
    activa: bool,
    /// La lente en uso, si se mira en perspectiva.
    lente: Option<Lente>,
    /// Pedida a mano para probar, en cualquier hoja: `?tercera=1` es la del
    /// regreso; `?tercera=0.5` (un ángulo) es la de teatrillo a ese ángulo.
    forzada: Option<Lente>,
    /// Las hojas que ya tienen lo suyo levantado.
    hechas: Vec<usize>,
}

impl Tercera {
    /// Si ahora mismo se mira en tercera persona.
    pub(crate) fn activa(&self) -> bool {
        self.activa
    }
}

/// Cuánto se tumba la cámara en los círculos de en medio: en cada uno se
/// mira el mismo mundo desde un poco más abajo.
const TUMBADA_DEL_CIRCULO_1: f32 = 0.35;
const TUMBADA_DEL_CIRCULO_2: f32 = 0.6;

/// Cómo toca mirar. En el primer círculo, desde arriba; en el segundo y el
/// tercero la cámara se va tumbando sobre el mismo papel, con la gente y las
/// casas de pie; en la cápsula se vuelve a mirar desde arriba; y en el
/// regreso (y en la meseta cuando el narrador ya ha vuelto), en tercera
/// persona, detrás de él y con el mundo levantado.
fn toca(circulo: u8, hoja: usize) -> Option<Lente> {
    if hoja == crate::hojas::REGRESO
        || (circulo >= crate::circulos::ULTIMO && hoja == crate::hojas::MESETA)
    {
        return Some(DE_CERCA);
    }
    match circulo {
        1 => Some(Lente::de_teatrillo(TUMBADA_DEL_CIRCULO_1)),
        2 => Some(Lente::de_teatrillo(TUMBADA_DEL_CIRCULO_2)),
        _ => None,
    }
}

/// La lente que pide `?tercera=`: nada, la del regreso o un ángulo.
fn pedida(valor: Option<&str>) -> Option<Lente> {
    match valor? {
        "0" | "" => None,
        "1" => Some(DE_CERCA),
        angulo => angulo
            .parse::<f32>()
            .ok()
            .filter(|a| (0.05..=1.2).contains(a))
            .map(Lente::de_teatrillo),
    }
}

/// Cuántas celdas hay desde cada una hasta suelo que se pisa: 0 lo que se
/// pisa, y de ahí hacia dentro hasta el tope.
fn hondura(mapa: &Mapa) -> (usize, usize, Vec<u8>) {
    let (ox, oy) = mapa.origen();
    let (w, h) = mapa.datos.tamano;
    let (nx, ny) = ((w as f32 / CELDA) as usize, (h as f32 / CELDA) as usize);
    let en = |i: usize, j: usize| j * nx + i;
    let mut hondo = vec![0u8; nx * ny];
    for j in 0..ny {
        for i in 0..nx {
            let (x, y) = (ox + (i as f32 + 0.5) * CELDA, oy + (j as f32 + 0.5) * CELDA);
            if !mapa.caminable(x, y) {
                hondo[en(i, j)] = u8::MAX;
            }
        }
    }
    for vuelta in 1..=CELDAS_DE_TOPE {
        let antes = hondo.clone();
        for j in 0..ny {
            for i in 0..nx {
                if antes[en(i, j)] != u8::MAX {
                    continue;
                }
                let toca_menos = (j.saturating_sub(1)..=(j + 1).min(ny - 1)).any(|b| {
                    (i.saturating_sub(1)..=(i + 1).min(nx - 1))
                        .any(|a| antes[en(a, b)] == vuelta - 1)
                });
                if toca_menos {
                    hondo[en(i, j)] = vuelta;
                }
            }
        }
    }
    for d in &mut hondo {
        *d = (*d).min(CELDAS_DE_TOPE);
    }
    (nx, ny, hondo)
}

/// De dónde viene la luz (del noroeste y de arriba), para dar forma a lo
/// levantado.
const LUZ: Vec3 = Vec3::new(-0.42, 0.38, 0.82);

/// La malla de lo levantado. Donde lo que no se pisa toca suelo sube una
/// pared corta; de ahí hacia dentro, el papel se comba hacia arriba como un
/// tejado bajo. La pintura es la de la hoja, con la luz de cada cara.
///
/// El contorno no sigue la rejilla celda a celda: se traza entre los centros
/// de las celdas, de modo que un borde en diagonal o en curva sale en
/// chaflán y no en escalera. Los tramos rectos caen donde caían.
fn malla(mapa: &Mapa) -> Mesh {
    let (nx, ny, hondo) = hondura(mapa);
    let (ox, oy) = mapa.origen();
    let (w, h) = (mapa.datos.tamano.0 as f32, mapa.datos.tamano.1 as f32);
    // La hondura de una celda; fuera de la hoja vale la del borde, para que
    // la hoja no acabe en una pared.
    let de = |i: isize, j: isize| -> u8 {
        let (i, j) = (i.clamp(0, nx as isize - 1), j.clamp(0, ny as isize - 1));
        hondo[j as usize * nx + i as usize]
    };
    // El centro de una celda, en px de la hoja, con lo que sube: lo que
    // piden de media ella y las que la rodean, para que un poste de tres
    // celdas no acabe en pico y un muro ancho se combe poco a poco.
    let centro = |i: isize, j: isize| -> (f32, f32, f32) {
        let dentro: f32 = (-1..=1)
            .flat_map(|b| (-1..=1).map(move |a| (a, b)))
            .map(|(a, b)| f32::from(de(i + a, j + b).saturating_sub(1)))
            .sum();
        let sube = ALTO_AL_BORDE + ALTO_POR_CELDA * dentro / 9.0;
        ((i as f32 + 0.5) * CELDA, (j as f32 + 0.5) * CELDA, sube)
    };
    let mut sitios: Vec<[f32; 3]> = Vec::new();
    let mut pintura: Vec<[f32; 2]> = Vec::new();
    let mut luz: Vec<[f32; 4]> = Vec::new();
    let mut orden: Vec<u32> = Vec::new();
    // Una cara: sus esquinas en px de la hoja, con su altura, dadas en
    // orden contrario al reloj vistas desde arriba.
    let mut cara = |esquinas: &[(f32, f32, f32)], claro: Option<f32>| {
        let base = sitios.len() as u32;
        let en_el_mundo: Vec<Vec3> = esquinas
            .iter()
            .map(|&(x, y, z)| a_mundo(mapa, (ox + x, oy + y)).extend(z))
            .collect();
        // Sin luz dada, la que le toca por cómo está inclinada.
        let claro = claro.unwrap_or_else(|| {
            let n = en_el_mundo.len();
            let normal: Vec3 = (0..n)
                .map(|k| en_el_mundo[k].cross(en_el_mundo[(k + 1) % n]))
                .sum();
            0.66 + 0.4 * normal.normalize_or_zero().dot(LUZ.normalize()).max(0.0)
        });
        for (m, &(x, y, _)) in en_el_mundo.iter().zip(esquinas) {
            sitios.push(m.to_array());
            pintura.push([x / w, y / h]);
            luz.push([claro, claro, claro, 1.0]);
        }
        for k in 1..esquinas.len() as u32 - 1 {
            orden.extend([base, base + k, base + k + 1]);
        }
    };
    // Entre cada cuatro centros vecinos, la parte levantada: sus centros
    // levantados y, donde un lado pasa de levantado a suelo, su mitad.
    for j in -1..ny as isize {
        for i in -1..nx as isize {
            // Noroeste, suroeste, sureste, noreste: contra el reloj.
            let vecinos = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)];
            let sube = vecinos.map(|(a, b)| de(a, b) > 0);
            if !sube.contains(&true) {
                continue;
            }
            let puntos = vecinos.map(|(a, b)| centro(a, b));
            // Cada esquina de la cara, y si es la mitad de un lado.
            let mut arriba: Vec<((f32, f32, f32), bool)> = Vec::with_capacity(8);
            for k in 0..4 {
                let sig = (k + 1) % 4;
                if sube[k] {
                    arriba.push((puntos[k], false));
                }
                if sube[k] != sube[sig] {
                    let mitad = (
                        (puntos[k].0 + puntos[sig].0) / 2.0,
                        (puntos[k].1 + puntos[sig].1) / 2.0,
                        ALTO_AL_BORDE,
                    );
                    arriba.push((mitad, true));
                }
            }
            let esquinas: Vec<(f32, f32, f32)> = arriba.iter().map(|(p, _)| *p).collect();
            cara(&esquinas, None);
            // Las paredes: de mitad a mitad, que es por donde pasa el borde.
            for n in 0..arriba.len() {
                let ((desde, una), (hasta, otra)) = (arriba[n], arriba[(n + 1) % arriba.len()]);
                if !(una && otra) {
                    continue;
                }
                // Hacia dónde mira, en px de la hoja (la y baja al sur). La
                // que mira al norte no se ve nunca; la del sur va más en sombra.
                let fuera = Vec2::new(desde.1 - hasta.1, hasta.0 - desde.0).normalize_or_zero();
                if fuera.y < -0.9 {
                    continue;
                }
                let claro = CARA_AL_LADO + (CARA_AL_SUR - CARA_AL_LADO) * fuera.y.max(0.0);
                cara(
                    &[
                        (desde.0, desde.1, ALTO_AL_BORDE),
                        (desde.0, desde.1, 0.0),
                        (hasta.0, hasta.1, 0.0),
                        (hasta.0, hasta.1, ALTO_AL_BORDE),
                    ],
                    Some(claro),
                );
            }
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, sitios)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, pintura)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, luz)
    .with_inserted_indices(Indices::U32(orden))
}

/// Decide si toca y levanta lo de la hoja en la que se está, una vez.
fn decidir(
    mut commands: Commands,
    assets: Res<AssetServer>,
    juego: Res<Juego>,
    hojas: Res<Hojas>,
    mapa: Res<MapaDelValle>,
    vista: Res<Vista>,
    perfil: Res<crate::grieta::Perfil>,
    mut tercera: ResMut<Tercera>,
    mut mallas: ResMut<Assets<Mesh>>,
    mut colores: ResMut<Assets<ColorMaterial>>,
    mut levantado: Query<(&Levantado, &mut Visibility)>,
) {
    let hoja = hojas.actual();
    let lente = tercera
        .forzada
        .or_else(|| toca(juego.partida.guion.circulo, hoja))
        .filter(|_| *vista == Vista::Valle && !perfil.ocupado() && !hojas.bajo_techo());
    let activa = lente.is_some();
    if tercera.activa != activa {
        tercera.activa = activa;
    }
    if tercera.lente != lente {
        tercera.lente = lente;
    }
    let con_relieve = lente.is_some_and(|l| l.con_relieve);
    if con_relieve && !tercera.hechas.contains(&hoja) {
        tercera.hechas.push(hoja);
        commands.spawn((
            Mesh2d(mallas.add(malla(&mapa.0))),
            MeshMaterial2d(colores.add(ColorMaterial {
                texture: Some(assets.load(crate::hojas::pintura_de(hoja))),
                alpha_mode: AlphaMode2d::Opaque,
                ..default()
            })),
            Transform::from_xyz(0.0, 0.0, 0.5),
            Levantado(hoja),
            DelMapa,
        ));
    }
    for (de, mut visible) in &mut levantado {
        let quiere = if con_relieve && de.0 == hoja {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        visible.set_if_neq(quiere);
    }
}

/// Baja la cámara detrás del narrador, o la devuelve a lo alto.
fn colocar_la_camara(
    tercera: Res<Tercera>,
    narrador: Query<&Transform, (With<Narrador>, Without<CamaraValle>)>,
    mut camara: Query<(&mut Transform, &mut Projection), With<CamaraValle>>,
) {
    let (Ok(n), Ok((mut c, mut proyeccion))) = (narrador.single(), camara.single_mut()) else {
        return;
    };
    let en_perspectiva = matches!(*proyeccion, Projection::Perspective(_));
    let Some(lente) = tercera.lente else {
        if en_perspectiva {
            *proyeccion = Projection::Orthographic(OrthographicProjection::default_2d());
            c.rotation = Quat::IDENTITY;
            c.translation.z = 0.0;
        }
        return;
    };
    if !en_perspectiva {
        *proyeccion = Projection::Perspective(PerspectiveProjection {
            fov: ABRE,
            near: 4.0,
            far: 9000.0,
            ..default()
        });
    }
    let mira = n.translation.truncate().extend(0.0) + MIRA;
    let ojo = mira + Vec3::new(0.0, -lente.tumbada.sin(), lente.tumbada.cos()) * DISTANCIA;
    *c = Transform::from_translation(ojo).looking_at(mira, Vec3::Z);
}

/// El giro en el plano del papel que lleva algo, esté tumbado o de pie.
fn giro_en_el_papel(giro: Quat) -> f32 {
    let x = giro * Vec3::X;
    let lado = if x.z.abs() > 1e-5 {
        x.z.signum()
    } else {
        x.y.signum()
    };
    (lado * x.y.hypot(x.z)).atan2(x.x)
}

/// Pone de pie (o vuelve a tumbar) lo que debe verse levantado.
fn poner_de_pie(
    tercera: Res<Tercera>,
    mut de_pie: Query<&mut Transform, (With<DePie>, Without<Tumbado>)>,
    mut tumbados: Query<&mut Transform, With<Tumbado>>,
) {
    let cuanto = tercera.lente.map_or(0.0, |l| l.de_pie);
    for mut t in &mut de_pie {
        let quiere =
            Quat::from_rotation_x(cuanto) * Quat::from_rotation_z(giro_en_el_papel(t.rotation));
        if !t.rotation.abs_diff_eq(quiere, 1e-4) {
            t.rotation = quiere;
        }
    }
    let quiere = Quat::from_rotation_x(-cuanto);
    for mut t in &mut tumbados {
        if !t.rotation.abs_diff_eq(quiere, 1e-4) {
            t.rotation = quiere;
        }
    }
}

pub struct TerceraPlugin;

impl Plugin for TerceraPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Tercera {
            forzada: pedida(crate::valle::parametro("tercera").as_deref()),
            ..default()
        })
        .add_systems(
            Update,
            (decidir, colocar_la_camara)
                .chain()
                .after(crate::valle::seguir_al_narrador),
        )
        .add_systems(
            PostUpdate,
            poner_de_pie.before(bevy::transform::TransformSystems::Propagate),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solo_el_regreso_se_mira_en_tercera_persona() {
        assert_eq!(toca(6, crate::hojas::REGRESO), Some(DE_CERCA));
        assert_eq!(toca(6, crate::hojas::MESETA), Some(DE_CERCA));
        assert_eq!(toca(3, crate::hojas::MESETA), None);
        assert_eq!(toca(6, crate::hojas::VALLE), None);
        assert_eq!(toca(0, crate::hojas::VALLE), None);
    }

    #[test]
    fn cada_circulo_mira_desde_un_poco_mas_abajo() {
        let uno = toca(1, crate::hojas::VALLE).unwrap();
        let dos = toca(2, crate::hojas::VALLE).unwrap();
        assert!(!uno.con_relieve && !dos.con_relieve);
        assert!(0.0 < uno.tumbada && uno.tumbada < dos.tumbada && dos.tumbada < DE_CERCA.tumbada);
        // En la cápsula se mira desde arriba.
        for c in 3..=5 {
            assert_eq!(toca(c, crate::hojas::MESETA), None);
        }
    }

    #[test]
    fn la_lente_pedida_a_mano_es_la_del_regreso_o_un_angulo() {
        assert_eq!(pedida(None), None);
        assert_eq!(pedida(Some("0")), None);
        assert_eq!(pedida(Some("1")), Some(DE_CERCA));
        let l = pedida(Some("0.5")).unwrap();
        assert!(!l.con_relieve && l.tumbada == 0.5 && l.de_pie > 0.5);
        assert_eq!(pedida(Some("9")), None);
        assert_eq!(pedida(Some("algo")), None);
    }

    #[test]
    fn lo_que_no_se_pisa_se_levanta_y_lo_que_se_pisa_no() {
        for mapa in &Hojas::nuevas(crate::valle::cargar_mapa()).mapas()[1..] {
            let (nx, ny, hondo) = hondura(mapa);
            assert_eq!(nx * ny, hondo.len());
            let (ox, oy) = mapa.origen();
            let mut levantadas = 0;
            for j in 0..ny {
                for i in 0..nx {
                    let pisa = mapa
                        .caminable(ox + (i as f32 + 0.5) * CELDA, oy + (j as f32 + 0.5) * CELDA);
                    let d = hondo[j * nx + i];
                    assert_eq!(pisa, d == 0, "celda {i},{j}");
                    assert!(d <= CELDAS_DE_TOPE);
                    levantadas += usize::from(d > 0);
                }
            }
            assert!(levantadas > 100);
            // Cada celda levantada tiene al menos su cara de arriba, y
            // nada sube más que el tope.
            let malla = malla(mapa);
            assert!(malla.count_vertices() >= levantadas * 4);
            let tope = ALTO_AL_BORDE + ALTO_POR_CELDA * (CELDAS_DE_TOPE - 1) as f32;
            let Some(bevy::mesh::VertexAttributeValues::Float32x3(sitios)) =
                malla.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("la malla no tiene sitios");
            };
            assert!(sitios.iter().all(|p| (0.0..=tope + 0.01).contains(&p[2])));
        }
    }

    #[test]
    fn el_giro_en_el_papel_se_conserva_al_ponerse_de_pie() {
        for giro in [-0.4f32, 0.0, 0.25, 1.1] {
            let tumbado = Quat::from_rotation_z(giro);
            assert!((giro_en_el_papel(tumbado) - giro).abs() < 1e-4);
            let de_pie = Quat::from_rotation_x(DE_PIE) * tumbado;
            assert!((giro_en_el_papel(de_pie) - giro).abs() < 1e-4, "{giro}");
        }
    }
}
