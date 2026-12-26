//! El clima a la vista: lo que gotea, el polvo en la luz, las semillas que
//! pasan con el aire y la bruma baja.
//!
//! Qué tiempo hace lo dice `yssa_core::clima`, que lo saca del instante.
//! Aquí se pinta sobre el mapa, se apunta al margen cuando cambia y se le
//! da al resto del juego (las matas se mecen con `aire()`).

use bevy::prelude::*;
use yssa_core::clima::{Clima, Tiempo, aire, clima, minutos_de};

use crate::grieta::Perfil;
use crate::interfaz::Movimiento;
use crate::relieve::LuzDelDia;
use crate::valle::{Bitacora, CamaraValle, DelMapa, Juego, SeDesvanece, Vista};
use crate::vegetacion::{HOJA, celda};

/// Por encima de la gente y de la luz del suelo, y debajo del velo de la hora.
const Z_GOTAS: f32 = 2.66;
const Z_BRUMA: f32 = 2.64;
const Z_TONO: f32 = 2.72;
/// Las ondas, en el suelo: sobre las sombras de las casas y bajo quien pisa.
const Z_ONDAS: f32 = 0.4;

const GOTAS: usize = 90;
const ONDAS: usize = 26;
const MOTAS: usize = 46;
const VILANOS: usize = 9;
const BRUMAS: usize = 12;
/// Lo que se le añade a lo que ve la cámara para que nada asome de golpe.
const MARGEN: f32 = 90.0;

/// El tiempo que hace ahora en el Valle.
#[derive(Resource)]
pub struct ClimaDelValle {
    ahora: Clima,
    /// El aire, suavizado para que las matas no den tirones.
    aire: f32,
    /// El tiempo del cuadro anterior: cuando cambia, se apunta.
    antes: Option<Tiempo>,
    /// Cuánto hay de cada cosa en pantalla, de 0 a 1; va detrás del tiempo
    /// para que nada aparezca ni se corte de golpe.
    hay: Cuanto,
}

/// Cuánto hay de cada cosa.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Cuanto {
    pub gotas: f32,
    pub motas: f32,
    pub vilanos: f32,
    pub bruma: f32,
    /// El tono que le da al mapa (color y cuánto tapa).
    pub tono: [f32; 4],
}

impl Default for ClimaDelValle {
    fn default() -> Self {
        ClimaDelValle {
            ahora: Clima {
                tiempo: Tiempo::Templado,
                humedad: 0.4,
                aire: 0.2,
            },
            aire: 0.2,
            antes: None,
            hay: Cuanto::default(),
        }
    }
}

impl ClimaDelValle {
    /// Cuánto corre el aire ahora, de 0 a 1.
    pub(crate) fn aire(&self) -> f32 {
        self.aire
    }

    pub(crate) fn tiempo(&self) -> Tiempo {
        self.ahora.tiempo
    }
}

/// Lo que pide cada tiempo. De noche no se ve polvo en la luz.
pub(crate) fn lo_que_pide(tiempo: Tiempo, de_dia: f32) -> Cuanto {
    let (gotas, motas, vilanos, bruma, tono) = match tiempo {
        Tiempo::Templado => (0.0, 0.25, 0.0, 0.0, [1.0, 1.0, 1.0, 0.0]),
        Tiempo::Seco => (0.0, 1.0, 0.0, 0.0, [1.0, 0.88, 0.66, 0.07]),
        Tiempo::Aire => (0.0, 0.55, 1.0, 0.0, [1.0, 1.0, 1.0, 0.0]),
        Tiempo::Bruma => (0.0, 0.0, 0.0, 1.0, [0.93, 0.93, 0.90, 0.22]),
        Tiempo::Gotea => (0.45, 0.0, 0.0, 0.15, [0.60, 0.68, 0.80, 0.10]),
        Tiempo::Alta => (1.0, 0.0, 0.0, 0.35, [0.56, 0.64, 0.78, 0.18]),
    };
    Cuanto {
        gotas,
        motas: motas * de_dia,
        vilanos,
        bruma,
        tono,
    }
}

/// Acerca lo que hay a lo que se pide, sin saltos.
fn acercar(hay: &mut Cuanto, pide: Cuanto, k: f32) {
    let hacia = |a: &mut f32, b: f32| {
        *a += (b - *a) * k;
        if (*a - b).abs() < 0.004 {
            *a = b;
        }
    };
    hacia(&mut hay.gotas, pide.gotas);
    hacia(&mut hay.motas, pide.motas);
    hacia(&mut hay.vilanos, pide.vilanos);
    hacia(&mut hay.bruma, pide.bruma);
    // Sin tono no hay color que cambiar: se toma el nuevo y solo sube.
    if hay.tono[3] <= 0.0 {
        hay.tono[..3].copy_from_slice(&pide.tono[..3]);
    }
    for i in 0..4 {
        hacia(&mut hay.tono[i], pide.tono[i]);
    }
}

fn leer_el_cielo(
    time: Res<Time>,
    juego: Res<Juego>,
    luz: Res<LuzDelDia>,
    (vista, perfil, hojas): (Res<Vista>, Res<Perfil>, Res<crate::hojas::Hojas>),
    mut bitacora: ResMut<Bitacora>,
    mut cielo: ResMut<ClimaDelValle>,
) {
    let instante = juego.partida.instante();
    let ahora = clima(instante);
    // Entre hora y hora el aire sigue moviéndose con los minutos.
    let racha = aire(minutos_de(instante) as f64);
    let k = (time.delta_secs() * 0.8).min(1.0);
    let cielo = &mut *cielo;
    cielo.aire += (racha.max(ahora.aire * 0.6) - cielo.aire) * k;
    cielo.ahora = ahora;
    if cielo.antes != Some(ahora.tiempo) {
        // Lo primero que se ve no es noticia; lo que cambia, sí.
        if cielo.antes.is_some()
            && *vista == Vista::Valle
            && !perfil.en_camara
            && hojas.a_la_intemperie(&juego.partida)
            && let Some(nota) = ahora.tiempo.al_empezar()
        {
            bitacora.anotar(nota.into());
        }
        cielo.antes = Some(ahora.tiempo);
    }
    let pide = lo_que_pide(ahora.tiempo, luz.sol.fuerza);
    acercar(&mut cielo.hay, pide, (time.delta_secs() * 0.6).min(1.0));
}

/// Lo que flota o cae sobre el mapa. El número es su puesto entre las suyas.
#[derive(Component, Clone, Copy)]
enum Flota {
    Gota(usize),
    Onda(usize),
    Mota(usize),
    Vilano(usize),
    Bruma(usize),
}

/// El tono que el tiempo le da a todo el mapa.
#[derive(Component)]
struct Tono;

fn crear(mut commands: Commands, asset_server: Res<AssetServer>) {
    let hoja: Handle<Image> = asset_server.load(HOJA);
    let mut poner = |que: Flota, dibujo: &str, z: f32| {
        commands.spawn((
            Sprite {
                image: hoja.clone(),
                rect: Some(celda(dibujo)),
                color: Color::WHITE.with_alpha(0.0),
                ..default()
            },
            Transform::from_xyz(0.0, 0.0, z),
            que,
            SeDesvanece(0.0),
            DelMapa,
        ));
    };
    for i in 0..GOTAS {
        poner(Flota::Gota(i), "gota", Z_GOTAS);
    }
    for i in 0..ONDAS {
        poner(Flota::Onda(i), "onda", Z_ONDAS);
    }
    for i in 0..MOTAS {
        poner(Flota::Mota(i), "mota", Z_GOTAS);
    }
    for i in 0..VILANOS {
        poner(Flota::Vilano(i), "vilano", Z_GOTAS);
    }
    for i in 0..BRUMAS {
        poner(Flota::Bruma(i), "bruma", Z_BRUMA);
    }
    commands.spawn((
        Sprite {
            color: Color::NONE,
            custom_size: Some(Vec2::new(4096.0, 2560.0) * 1.5),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, Z_TONO),
        SeDesvanece(0.0),
        Tono,
        DelMapa,
    ));
}

/// Un número entre 0 y 1, fijo para cada puesto y cada sal.
fn azar(i: usize, sal: u32) -> f32 {
    let mut h = (i as u32)
        .wrapping_mul(2_654_435_761)
        .wrapping_add(sal.wrapping_mul(2_246_822_519));
    h = (h ^ (h >> 15)).wrapping_mul(2_246_822_519);
    ((h ^ (h >> 13)) & 0x00ff_ffff) as f32 / 16_777_216.0
}

/// Lleva un punto a la caja que rodea a la cámara, dando la vuelta por el
/// otro lado: así lo que cae se queda en el mundo aunque se ande.
fn dentro(p: Vec2, centro: Vec2, caja: Vec2) -> Vec2 {
    centro + (p - centro + caja / 2.0).rem_euclid(caja) - caja / 2.0
}

/// Cuánto se ve la que hace `i` de `de` cuando hay `cuanto` (de 0 a 1): las
/// primeras llegan antes y las últimas, solo cuando hay de sobra.
fn le_toca(i: usize, de: usize, cuanto: f32) -> f32 {
    (cuanto * de as f32 - i as f32).clamp(0.0, 1.0)
}

fn mover_lo_que_flota(
    time: Res<Time>,
    cielo: Res<ClimaDelValle>,
    movimiento: Res<Movimiento>,
    juego: Res<Juego>,
    (perfil, hojas): (Res<Perfil>, Res<crate::hojas::Hojas>),
    camara: Query<(&Transform, &Projection), With<CamaraValle>>,
    mut flota: Query<(&Flota, &mut Transform, &mut SeDesvanece), Without<CamaraValle>>,
    mut tono: Query<(&mut Sprite, &mut SeDesvanece), (With<Tono>, Without<Flota>)>,
) {
    let Ok((camara, proyeccion)) = camara.single() else {
        return;
    };
    let hay = cielo.hay;
    // Abajo, en una grieta, el cielo del mapa no se ve.
    // Ni bajo techo, dentro de una casa, ni en la cápsula cerrada.
    let en_el_mapa = if perfil.activo || !hojas.a_la_intemperie(&juego.partida) {
        0.0
    } else {
        1.0
    };
    for (mut sprite, mut ver) in &mut tono {
        let color = Color::srgba(hay.tono[0], hay.tono[1], hay.tono[2], sprite.color.alpha());
        if sprite.color != color {
            sprite.color = color;
        }
        let alfa = hay.tono[3] * en_el_mapa;
        if ver.0 != alfa {
            ver.0 = alfa;
        }
    }
    let centro = camara.translation.truncate();
    let caja = match proyeccion {
        Projection::Orthographic(o) => o.area.size() * camara.scale.truncate(),
        _ => Vec2::new(640.0, 400.0),
    } + Vec2::splat(MARGEN * 2.0);
    // Con el movimiento reducido no cae ni flota nada: quedan el tono y la bruma.
    let quieto = movimiento.reducido;
    let t = if quieto { 0.0 } else { time.elapsed_secs() };
    let aire = cielo.aire();
    for (que, mut tr, mut ver) in &mut flota {
        let (sitio, escala, alfa) = match *que {
            Flota::Gota(i) => {
                let cae = 430.0 + 160.0 * azar(i, 1);
                let base = Vec2::new(azar(i, 2), azar(i, 3)) * caja;
                let p = base + Vec2::new(aire * 70.0, -cae) * t;
                let alfa = if quieto { 0.0 } else { 0.62 };
                (
                    p,
                    0.42 + 0.2 * azar(i, 4),
                    alfa * le_toca(i, GOTAS, hay.gotas),
                )
            }
            Flota::Onda(i) => {
                // Cada onda cae en un sitio, se abre y se va; la siguiente, en otro.
                let dura = 1.1 + 0.6 * azar(i, 5);
                let vez = (t / dura + azar(i, 6)).floor();
                let fase = (t / dura + azar(i, 6)).fract();
                let n = i + (vez as usize).wrapping_mul(131);
                let p = Vec2::new(azar(n, 7), azar(n, 8)) * caja;
                let alfa = if quieto { 0.0 } else { 0.75 * (1.0 - fase) };
                (p, 0.12 + 0.36 * fase, alfa * le_toca(i, ONDAS, hay.gotas))
            }
            Flota::Mota(i) => {
                let base = Vec2::new(azar(i, 9), azar(i, 10)) * caja;
                let deriva = Vec2::new(6.0 + aire * 120.0, 5.0 + 4.0 * azar(i, 11));
                let baile = Vec2::new(
                    (t * 0.7 + azar(i, 12) * 6.3).sin(),
                    (t * 0.5 + azar(i, 13) * 6.3).cos(),
                ) * 9.0;
                let brilla = 0.55 + 0.45 * (t * (0.6 + azar(i, 14)) + azar(i, 15) * 6.3).sin();
                (
                    base + deriva * t + baile,
                    0.22 + 0.22 * azar(i, 16),
                    0.5 * brilla * le_toca(i, MOTAS, hay.motas),
                )
            }
            Flota::Vilano(i) => {
                let base = Vec2::new(azar(i, 17), azar(i, 18)) * caja;
                let vuela = Vec2::new(60.0 + 110.0 * aire + 30.0 * azar(i, 19), 0.0);
                let sube = Vec2::Y * (t * (0.9 + azar(i, 20)) + azar(i, 21) * 6.3).sin() * 16.0;
                let alfa = if quieto { 0.0 } else { 0.9 };
                (
                    base + vuela * t + sube,
                    0.5,
                    alfa * le_toca(i, VILANOS, hay.vilanos),
                )
            }
            Flota::Bruma(i) => {
                let base = Vec2::new(azar(i, 22), azar(i, 23)) * caja;
                let deriva = Vec2::new(5.0 + 10.0 * azar(i, 24) + aire * 30.0, 0.0);
                (
                    base + deriva * t,
                    3.4 + 2.0 * azar(i, 25),
                    0.6 * le_toca(i, BRUMAS, hay.bruma),
                )
            }
        };
        let alfa = alfa * en_el_mapa;
        if ver.0 != alfa {
            ver.0 = alfa;
        }
        if alfa <= 0.0 {
            continue;
        }
        let sitio = dentro(sitio, centro, caja);
        tr.translation.x = sitio.x;
        tr.translation.y = sitio.y;
        tr.scale = Vec3::splat(escala);
    }
}

pub struct ClimaPlugin;

impl Plugin for ClimaPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ClimaDelValle>()
            .add_systems(Startup, crear)
            .add_systems(
                Update,
                (leer_el_cielo, mover_lo_que_flota)
                    .chain()
                    .before(crate::valle::desvanecer_al_subir),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cada_tiempo_se_ve_distinto() {
        let seco = lo_que_pide(Tiempo::Seco, 1.0);
        let alta = lo_que_pide(Tiempo::Alta, 1.0);
        let gotea = lo_que_pide(Tiempo::Gotea, 1.0);
        assert!(seco.motas > 0.9 && seco.gotas == 0.0);
        assert!(alta.gotas > gotea.gotas && gotea.gotas > 0.0);
        assert!(lo_que_pide(Tiempo::Aire, 1.0).vilanos > 0.9);
        assert!(lo_que_pide(Tiempo::Bruma, 1.0).bruma > 0.9);
        // De noche no hay polvo que brille.
        assert_eq!(lo_que_pide(Tiempo::Seco, 0.0).motas, 0.0);
        // Y un día cualquiera no tiñe nada.
        assert_eq!(lo_que_pide(Tiempo::Templado, 1.0).tono[3], 0.0);
    }

    #[test]
    fn el_cambio_de_tiempo_llega_poco_a_poco() {
        let mut hay = Cuanto::default();
        let pide = lo_que_pide(Tiempo::Alta, 1.0);
        acercar(&mut hay, pide, 0.1);
        assert!(hay.gotas > 0.0 && hay.gotas < 0.2);
        // El color del tono se toma entero: lo que sube es cuánto tapa.
        assert_eq!(hay.tono[..3], pide.tono[..3]);
        for _ in 0..200 {
            acercar(&mut hay, pide, 0.1);
        }
        assert_eq!(hay, pide);
    }

    #[test]
    fn lo_que_cae_da_la_vuelta_alrededor_de_la_camara() {
        let (centro, caja) = (Vec2::new(1000.0, -500.0), Vec2::new(600.0, 400.0));
        for p in [
            Vec2::new(0.0, 0.0),
            Vec2::new(5000.0, -9000.0),
            Vec2::new(-321.0, 77.0),
        ] {
            let q = dentro(p, centro, caja);
            assert!((q.x - centro.x).abs() <= 300.0 && (q.y - centro.y).abs() <= 200.0);
        }
        // Las primeras gotas llegan antes que las últimas.
        assert_eq!(le_toca(0, 90, 0.5), 1.0);
        assert_eq!(le_toca(80, 90, 0.5), 0.0);
        assert_eq!(le_toca(80, 90, 1.0), 1.0);
    }
}
