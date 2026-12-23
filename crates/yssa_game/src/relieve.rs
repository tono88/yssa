//! El bulto del Valle: suelo con luz y sombras, y todo lo que está de pie.
//!
//! A ras de mapa el Valle tiene volumen: las casas se levantan, se pasa por
//! detrás y por delante de ellas y las copas quedan más cerca del ojo que el
//! suelo. Al subir la mirada todo eso se desvanece y queda la hoja pintada,
//! que es lo que se ve desde arriba.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::sprite::Anchor;
use yssa_core::relieve::{Volumenes, alza_en};

use crate::camara::Altura;
use crate::valle::{
    CamaraValle, Copas, DelMapa, DibujoNarrador, MapaDelValle, Narrador, SeDesvanece, a_mundo, a_px,
};

const VOLUMENES_RON: &str = include_str!("../../../assets/mapas/valle_c0/volumenes.ron");

/// Capas de la hoja que hay que tener antes de enseñar el Valle.
pub const IMAGENES: [&str; 2] = ["suelo", "volumenes"];

/// Encima de la hoja pintada y debajo de todo lo demás.
const Z_SUELO: f32 = 0.05;
/// La luz pasa por encima de la gente y de los tejados.
pub const Z_LUZ: f32 = 2.6;
pub const Z_FRANJA: f32 = 2.7;
const Z_HUMO: f32 = 2.5;
/// Las sombras, respecto a quien las da.
const Z_SOMBRA: f32 = -0.6;

/// Lo que queda de una casa cuando el narrador está detrás.
const CASA_ACLARADA: f32 = 0.32;
/// Cuánto más cerca del ojo están las copas: se corren al andar.
const COPAS_MAS_CERCA: f32 = 0.05;

/// Quién tapa a quién: lo que pisa más al sur va delante.
pub fn z_de_pie(y: f32) -> f32 {
    2.0 + y * 1e-4
}

#[derive(Resource)]
pub struct Relieve(pub Volumenes);

impl Default for Relieve {
    fn default() -> Self {
        Relieve(Volumenes::leer(VOLUMENES_RON).expect("volumenes.ron debe cargar"))
    }
}

/// Una mancha redonda de borde suave: sombras y humo.
#[derive(Resource)]
pub struct Mancha(pub Handle<Image>);

impl FromWorld for Mancha {
    fn from_world(mundo: &mut World) -> Self {
        const LADO: u32 = 32;
        let mut datos = Vec::with_capacity((LADO * LADO * 4) as usize);
        for i in 0..LADO * LADO {
            let c = (LADO as f32 - 1.0) / 2.0;
            let d = ((i % LADO) as f32 - c).hypot((i / LADO) as f32 - c) / c;
            let k = (1.0 - d).clamp(0.0, 1.0);
            let alfa = k * k * (3.0 - 2.0 * k);
            datos.extend([255, 255, 255, (alfa * 255.0) as u8]);
        }
        let imagen = Image::new(
            Extent3d {
                width: LADO,
                height: LADO,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            datos,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        );
        Mancha(mundo.resource_mut::<Assets<Image>>().add(imagen))
    }
}

impl Mancha {
    /// La sombra de alguien de pie, para colgarla de quien la da.
    pub fn sombra(&self) -> impl Bundle {
        (
            Sprite {
                image: self.0.clone(),
                color: Color::srgba(0.23, 0.17, 0.33, FUERZA_SOMBRA),
                custom_size: Some(Vec2::new(34.0, 13.0)),
                ..default()
            },
            // La luz viene del noroeste.
            Transform::from_xyz(4.0, SOMBRA_Y, Z_SOMBRA),
            Sombra,
        )
    }
}

pub const FUERZA_SOMBRA: f32 = 0.55;

pub const SOMBRA_Y: f32 = -1.0;

#[derive(Component)]
pub struct Sombra;

/// La hoja plana que hay debajo del suelo con bulto. A ras de mapa no se ve,
/// así que no se pinta: es la capa más grande del juego.
#[derive(Component)]
pub struct HojaPintada;

fn guardar_la_hoja(
    altura: Res<Altura>,
    assets: Res<AssetServer>,
    suelo: Query<&Sprite, With<Suelo>>,
    mut hoja: Query<&mut Visibility, With<HojaPintada>>,
) {
    let cubierta = altura.s <= 0.0
        && suelo
            .iter()
            .any(|s| assets.load_state(s.image.id()).is_loaded());
    for mut v in &mut hoja {
        v.set_if_neq(if cubierta {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
}

#[derive(Component)]
struct Suelo;

/// Algo que está de pie en el mapa (el índice de su puesto).
#[derive(Component)]
struct DePie(usize);

/// Una bocanada de una chimenea.
#[derive(Component)]
struct Humo {
    boca: Vec2,
    fase: f32,
}
const BOCANADAS: usize = 3;

fn levantar(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mapa: Res<MapaDelValle>,
    relieve: Res<Relieve>,
    mancha: Res<Mancha>,
) {
    let mapa = &mapa.0;
    let tamano = Vec2::new(mapa.datos.tamano.0 as f32, mapa.datos.tamano.1 as f32);
    commands.spawn((
        Sprite {
            image: assets.load("mapas/valle_c0/suelo.png"),
            custom_size: Some(tamano),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, Z_SUELO),
        Suelo,
        SeDesvanece(1.0),
        DelMapa,
    ));
    let atlas: Handle<Image> = assets.load("mapas/valle_c0/volumenes.png");
    for (i, p) in relieve.0.puestos.iter().enumerate() {
        let pieza = &relieve.0.piezas[p.pieza];
        let (x, y, ancho, alto) = pieza.rect;
        let (x, y, ancho, alto) = (x as f32, y as f32, ancho as f32, alto as f32);
        let sitio = a_mundo(mapa, p.sitio);
        commands.spawn((
            Sprite {
                image: atlas.clone(),
                rect: Some(Rect::new(x, y, x + ancho, y + alto)),
                ..default()
            },
            Anchor(Vec2::new(
                pieza.ancla.0 / ancho - 0.5,
                0.5 - pieza.ancla.1 / alto,
            )),
            Transform::from_translation(sitio.extend(z_de_pie(p.orden)))
                .with_scale(Vec3::splat(pieza.escala)),
            SeDesvanece(1.0),
            DePie(i),
            DelMapa,
        ));
        let Some((dx, dy)) = p.humo else { continue };
        for k in 0..BOCANADAS {
            commands.spawn((
                Sprite {
                    image: mancha.0.clone(),
                    color: Color::srgba(0.70, 0.67, 0.78, 0.0),
                    custom_size: Some(Vec2::splat(18.0)),
                    ..default()
                },
                Transform::from_translation((sitio + Vec2::new(dx, -dy)).extend(Z_HUMO)),
                SeDesvanece(0.0),
                Humo {
                    boca: sitio + Vec2::new(dx, -dy),
                    fase: k as f32 / BOCANADAS as f32 + (i as f32 * 0.618).fract(),
                },
                DelMapa,
            ));
        }
    }
}

/// Dónde va, cuánto mide y cuánto se ve una bocanada en su viaje (0 a 1).
fn bocanada(viaje: f32) -> (Vec2, f32, f32) {
    let sitio = Vec2::new(viaje * 16.0 + (viaje * 7.0).sin() * 3.0, viaje * 44.0);
    let ver = 0.6 * (viaje * 8.0).min(1.0) * (1.0 - viaje);
    (sitio, 0.5 + 1.2 * viaje, ver)
}

fn echar_humo(
    time: Res<Time>,
    reposos: Res<crate::reposo::Reposos>,
    mut humos: Query<(&Humo, &mut Transform, &mut SeDesvanece, &ViewVisibility)>,
) {
    // Con «reducir movimiento» el humo se queda donde está.
    let ahora = if reposos.parado() {
        0.0
    } else {
        time.elapsed_secs() * 0.13
    };
    for (h, mut tr, mut ver, a_la_vista) in &mut humos {
        if !a_la_vista.get() {
            continue;
        }
        let (sitio, tamano, alfa) = bocanada((ahora + h.fase).fract());
        tr.translation = (h.boca + sitio).extend(Z_HUMO);
        tr.scale = Vec3::splat(tamano);
        ver.0 = alfa;
    }
}

/// La casa que esconde al narrador se aclara hasta que sale de detrás.
fn aclarar_lo_que_tapa(
    time: Res<Time>,
    mapa: Res<MapaDelValle>,
    relieve: Res<Relieve>,
    narrador: Query<&Transform, With<Narrador>>,
    mut de_pie: Query<(&DePie, &mut SeDesvanece)>,
) {
    let Ok(n) = narrador.single() else { return };
    let aqui = a_px(&mapa.0, n.translation.truncate());
    let k = (6.0 * time.delta_secs()).min(1.0);
    for (d, mut ver) in &mut de_pie {
        let puesto = &relieve.0.puestos[d.0];
        if !puesto.tapa {
            continue;
        }
        let meta = if relieve.0.esconde(puesto, aqui) {
            CASA_ACLARADA
        } else {
            1.0
        };
        if (ver.0 - meta).abs() > 1e-3 {
            ver.0 += (meta - ver.0) * k;
        }
    }
}

/// El narrador tapa y es tapado según dónde pisa, y sube con la piedra.
fn asentar_al_narrador(
    mapa: Res<MapaDelValle>,
    mut narrador: Query<(Entity, &mut Transform), With<Narrador>>,
    mut dibujos: Query<
        (&ChildOf, &mut Transform, Has<DibujoNarrador>, Has<Sombra>),
        Without<Narrador>,
    >,
) {
    let Ok((quien, mut n)) = narrador.single_mut() else {
        return;
    };
    let aqui = a_px(&mapa.0, n.translation.truncate());
    n.translation.z = z_de_pie(aqui.1);
    let alza = alza_en(aqui);
    for (de, mut tr, de_la_hoja, sombra) in &mut dibujos {
        if de.parent() != quien {
            continue;
        }
        let y = alza
            + if de_la_hoja {
                crate::valle::PIES_DE_LA_HOJA
            } else if sombra {
                SOMBRA_Y
            } else {
                0.0
            };
        if tr.translation.y != y {
            tr.translation.y = y;
        }
    }
}

/// Las copas están más cerca del ojo que el suelo: al andar se corren más.
fn acercar_las_copas(
    altura: Res<Altura>,
    movimiento: Res<crate::interfaz::Movimiento>,
    camara: Query<&Transform, (With<CamaraValle>, Without<Copas>)>,
    mut copas: Query<&mut Transform, With<Copas>>,
) {
    let (Ok(c), Ok(mut tr)) = (camara.single(), copas.single_mut()) else {
        return;
    };
    let cerca = if movimiento.reducido {
        0.0
    } else {
        COPAS_MAS_CERCA * (1.0 - altura.s * 4.0).clamp(0.0, 1.0)
    };
    // Crecen desde el centro de lo que se mira.
    let sitio = -cerca * c.translation.truncate();
    tr.translation.x = sitio.x;
    tr.translation.y = sitio.y;
    tr.scale = Vec3::new(1.0 + cerca, 1.0 + cerca, 1.0);
}

pub struct RelievePlugin;

impl Plugin for RelievePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Relieve>()
            .init_resource::<Mancha>()
            .add_systems(Startup, levantar)
            .add_systems(
                Update,
                (
                    guardar_la_hoja,
                    echar_humo,
                    aclarar_lo_que_tapa,
                    asentar_al_narrador,
                    acercar_las_copas,
                )
                    .after(crate::valle::seguir_al_narrador)
                    .before(crate::valle::desvanecer_al_subir),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lo_del_sur_va_delante_y_todo_cabe_bajo_la_luz() {
        assert!(z_de_pie(900.0) > z_de_pie(880.0));
        assert!(z_de_pie(2620.0) < Z_HUMO);
        assert!(z_de_pie(2620.0) + Z_SOMBRA < z_de_pie(0.0));
        assert!(z_de_pie(0.0) + Z_SOMBRA > Z_SUELO);
    }

    #[test]
    fn el_humo_nace_y_muere_sin_golpes() {
        assert_eq!(bocanada(0.0).2, 0.0);
        assert!(bocanada(1.0).2 < 1e-6);
        assert!(bocanada(0.3).2 > 0.2);
    }
}
