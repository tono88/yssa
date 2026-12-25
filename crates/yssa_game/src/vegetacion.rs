//! Lo que crece en el Valle: matas, flores y juncos por todo el mapa, que
//! se mecen con el aire y se apartan al paso, y los dibujos del oficio
//! (las matas de fibra, los bancales de la franja, la pila que junta el
//! goteo).
//!
//! La siembra no se guarda ni se pinta a mano: sale del mapa, siempre
//! igual. Se planta donde se pisa, lejos de los caminos y de las puertas.
//! El dibujo lo hace `tools/arte/vegetacion.py`.

use bevy::prelude::*;
use bevy::sprite::Anchor;
use yssa_core::mapa::Mapa;
use yssa_core::oficio::{Etapa, Oficio};

use crate::clima::ClimaDelValle;
use crate::interfaz::Movimiento;
use crate::oficio::OficioDelValle;
use crate::relieve::{SeTine, z_de_pie};
use crate::valle::{DelMapa, Juego, MapaDelValle, Narrador, SeDesvanece, a_mundo, a_px};

/// La hoja de dibujos, en `assets/`.
pub(crate) const HOJA: &str = "arte/valle/vegetacion/vegetacion.png";
const CELDA: Vec2 = Vec2::new(96.0, 128.0);
const COLUMNAS: usize = 6;
/// Donde pisa cada dibujo dentro de su celda.
const PIE: Vec2 = Vec2::new(48.0, 122.0);
/// El orden de las celdas: el de `NOMBRES` en `tools/arte/vegetacion.py`.
const NOMBRES: [&str; 28] = [
    "hierba_a",
    "hierba_b",
    "hierba_c",
    "juncos",
    "helecho",
    "flor_lila",
    "flor_amarilla",
    "flor_roja",
    "arbusto",
    "mata_de_fibra",
    "mata_cortada",
    "frutal",
    "vilano",
    "sedimento",
    "bancal",
    "sembrado",
    "brote",
    "mata",
    "maduro_fibra",
    "maduro_frutal",
    "gota",
    "mota",
    "onda",
    "bruma",
    "deposito_vacio",
    "deposito_lleno",
    "caja_de_piedra",
    "cajon_de_recortes",
];

/// El tamaño al que se planta: la hoja va al doble para verse nítida de cerca.
const ESCALA: f32 = 0.5;
/// Cada cuánto se prueba a plantar, en px del mapa.
const PASO: f32 = 34.0;
/// Lo que se deja libre a cada lado de un camino y delante de una puerta.
const ORILLA_DEL_CAMINO: f32 = 26.0;
const DELANTE_DE_LA_PUERTA: f32 = 54.0;
/// Y alrededor de lo que se trabaja, para que se vea.
const JUNTO_AL_OFICIO: f32 = 36.0;
/// A qué distancia una mata nota que pasa alguien.
const AL_PASO: f32 = 20.0;
/// Donde está la pila de la franja, en px del mapa.
const PILA: (f32, f32) = (2470.0, 1262.0);

/// El recorte de un dibujo en la hoja.
pub(crate) fn celda(nombre: &str) -> Rect {
    let i = NOMBRES
        .iter()
        .position(|n| *n == nombre)
        .unwrap_or_else(|| panic!("no hay dibujo de vegetación «{nombre}»"));
    let esquina = Vec2::new((i % COLUMNAS) as f32, (i / COLUMNAS) as f32) * CELDA;
    Rect::from_corners(esquina, esquina + CELDA)
}

/// El ancla que deja el pie del dibujo en el sitio.
pub(crate) fn pie() -> Anchor {
    Anchor(Vec2::new(PIE.x / CELDA.x - 0.5, 0.5 - PIE.y / CELDA.y))
}

/// Un número entre 0 y 1 que sale del sitio: el mismo cada vez.
fn azar(x: i32, y: i32, sal: u32) -> f32 {
    let mut h = (x as u32)
        .wrapping_mul(374_761_393)
        .wrapping_add((y as u32).wrapping_mul(668_265_263))
        .wrapping_add(sal.wrapping_mul(2_246_822_519));
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    ((h ^ (h >> 16)) & 0x00ff_ffff) as f32 / 16_777_216.0
}

/// Manchas grandes y suaves: donde vale más, crece más.
fn espesura(x: f32, y: f32) -> f32 {
    const GRANO: f32 = 230.0;
    let (gx, gy) = (x / GRANO, y / GRANO);
    let (ix, iy) = (gx.floor() as i32, gy.floor() as i32);
    let (fx, fy) = (gx - gx.floor(), gy - gy.floor());
    let suave = |t: f32| t * t * (3.0 - 2.0 * t);
    let (fx, fy) = (suave(fx), suave(fy));
    let v = |dx, dy| azar(ix + dx, iy + dy, 11);
    let arriba = v(0, 0) + (v(1, 0) - v(0, 0)) * fx;
    let abajo = v(0, 1) + (v(1, 1) - v(0, 1)) * fx;
    arriba + (abajo - arriba) * fy
}

/// Lo que crece en cada zona: cuánto (de 0 a 1) y qué, por orden de
/// preferencia. Las zonas que no salen aquí son campo abierto.
fn lo_que_crece(zona: Option<&str>) -> (f32, &'static [&'static str]) {
    const CAMPO: &[&str] = &[
        "hierba_a",
        "hierba_b",
        "hierba_c",
        "hierba_a",
        "hierba_c",
        "helecho",
        "flor_lila",
        "flor_amarilla",
        "arbusto",
    ];
    const LINDERO: &[&str] = &[
        "hierba_b",
        "hierba_a",
        "helecho",
        "hierba_b",
        "flor_lila",
        "flor_roja",
        "arbusto",
        "helecho",
    ];
    const LUZ: &[&str] = &[
        "flor_amarilla",
        "flor_roja",
        "hierba_a",
        "flor_lila",
        "hierba_c",
        "flor_amarilla",
    ];
    const AGUA: &[&str] = &["juncos", "helecho", "hierba_b", "juncos"];
    const CASA: &[&str] = &["hierba_c", "flor_amarilla", "hierba_a", "flor_roja"];
    match zona {
        Some("lindero" | "terreno" | "terreno_base_arbol" | "camino_del_lindero") => {
            (0.85, LINDERO)
        }
        Some("barrio_luz") => (0.55, LUZ),
        Some("estacion_bombeo" | "grieta_bomba" | "grietas_norte" | "galerias_viejas") => {
            (0.40, AGUA)
        }
        // La piedra, las plazas y lo que tiene techo: ahí no crece nada.
        Some(
            "mirador"
            | "plaza_mayor"
            | "mercado_sur"
            | "escuela"
            | "instituto_estacionamiento"
            | "instituto_pasillo"
            | "laboratorio_biologia"
            | "direccion"
            | "escuela_tecnica"
            | "laboratorio"
            | "sotano"
            | "archivo_tercer_sotano"
            | "carpinteria_sala"
            | "casa_orla_entrada"
            | "casa_edda_corredor"
            | "salon"
            | "capsula"
            | "cobertizo"
            | "gimnasio"
            | "taller_arno"
            | "hospital",
        ) => (0.0, CAMPO),
        // Arriba, en la meseta, casi nada; en el patio, lo que alguien cuida.
        Some("meseta") => (0.10, CAMPO),
        Some("patio_del_viajero") => (0.22, CASA),
        Some(z)
            if z.starts_with("casa_")
                || matches!(
                    z,
                    "archivo" | "carpinteria" | "taller" | "comedor_viejo_camino" | "clinica_sur"
                ) =>
        {
            (0.28, CASA)
        }
        _ => (0.50, CAMPO),
    }
}

/// La distancia de un punto a un tramo.
fn al_tramo(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let largo = dx * dx + dy * dy;
    let t = if largo > 0.0 {
        (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / largo).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (p.0 - a.0 - dx * t).hypot(p.1 - a.1 - dy * t)
}

/// Algo plantado en el mapa.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Planta {
    pub sitio: (f32, f32),
    pub dibujo: &'static str,
    pub escala: f32,
    pub del_reves: bool,
    /// Cada mata se mece a su aire.
    pub fase: f32,
}

/// Todo lo que crece en el mapa. Siempre sale lo mismo.
pub(crate) fn sembrar(mapa: &Mapa, oficio: &Oficio) -> Vec<Planta> {
    let (ancho, alto) = mapa.datos.tamano;
    // Los caminos que se andan; los secretos no se delatan dejándolos limpios.
    let caminos: Vec<&[(f32, f32)]> = mapa
        .datos
        .rutas
        .iter()
        .filter(|r| !r.nombre.contains("secreto"))
        .map(|r| r.puntos.as_slice())
        .collect();
    let del_oficio: Vec<(f32, f32)> = oficio
        .sitios
        .iter()
        .map(|s| s.sitio)
        .chain(oficio.bancales.iter().map(|b| b.sitio))
        .chain([PILA])
        .collect();
    // La cápsula es un aparato posado: ni dentro ni debajo de su pared.
    let capsula = (mapa.datos.zonas.iter())
        .find(|z| z.id == "capsula")
        .and_then(|z| z.forma.centro());
    let mut plantas = Vec::new();
    for j in 0..(alto as f32 / PASO) as i32 {
        for i in 0..(ancho as f32 / PASO) as i32 {
            let x = (i as f32 + 0.15 + 0.7 * azar(i, j, 1)) * PASO + mapa.origen().0;
            let y = (j as f32 + 0.15 + 0.7 * azar(i, j, 2)) * PASO + mapa.origen().1;
            // Donde se pisa, y con sitio alrededor: ni en un muro ni al filo.
            if !mapa.caminable(x, y)
                || !mapa.caminable(x - 9.0, y)
                || !mapa.caminable(x + 9.0, y)
                || !mapa.caminable(x, y - 9.0)
            {
                continue;
            }
            let (cuanto, que) = lo_que_crece(mapa.zona_en(x, y).map(|z| z.id.as_str()));
            if azar(i, j, 3) >= cuanto * (0.25 + 0.95 * espesura(x, y)) {
                continue;
            }
            let al_camino = caminos
                .iter()
                .flat_map(|c| c.windows(2))
                .map(|t| al_tramo((x, y), t[0], t[1]))
                .fold(f32::MAX, f32::min);
            if al_camino < ORILLA_DEL_CAMINO
                || capsula.is_some_and(|c| {
                    (c.0 - x).hypot(c.1 - y) < crate::hojas::LADO_DE_LA_CAPSULA / 2.0 + 4.0
                })
                || crate::brote::se_deja_libre((x, y))
                || mapa
                    .datos
                    .puertas
                    .iter()
                    .any(|p| (p.x - x).hypot(p.y - y) < DELANTE_DE_LA_PUERTA)
                || del_oficio
                    .iter()
                    .any(|s| (s.0 - x).hypot(s.1 - y) < JUNTO_AL_OFICIO)
            {
                continue;
            }
            let mut dibujo = que[(azar(i, j, 4) * que.len() as f32) as usize % que.len()];
            // A la orilla del camino, lo bajo: lo alto taparía a quien pasa.
            if al_camino < ORILLA_DEL_CAMINO * 2.2 && matches!(dibujo, "arbusto" | "juncos") {
                dibujo = "hierba_c";
            }
            plantas.push(Planta {
                sitio: (x, y),
                dibujo,
                escala: ESCALA * (0.8 + 0.45 * azar(i, j, 5)),
                del_reves: azar(i, j, 6) < 0.5,
                fase: azar(i, j, 7) * std::f32::consts::TAU,
            });
        }
    }
    plantas
}

/// Cuánto se dobla una mata, en radianes: un vaivén propio, pequeño, y las
/// rachas, que cruzan el Valle de poniente a oriente y las tumban a todas
/// hacia el mismo lado. `aire` va de 0 a 1.
pub(crate) fn inclinacion(aire: f32, (x, y): (f32, f32), t: f32, fase: f32) -> f32 {
    let racha = 0.5 + 0.5 * (x * 0.011 + (y * 0.006).sin() * 1.3 - t * (0.9 + aire * 1.6)).sin();
    let vaiven = (t * (1.3 + aire * 2.2) + fase).sin();
    0.018 * vaiven + aire * (0.07 + 0.20 * racha + 0.05 * vaiven)
}

/// Lo que se aparta una mata cuando alguien pisa a su lado.
pub(crate) fn al_paso(mata: (f32, f32), quien: (f32, f32)) -> f32 {
    let (dx, dy) = (mata.0 - quien.0, mata.1 - quien.1);
    let lejos = dx.hypot(dy * 1.6);
    if lejos >= AL_PASO {
        return 0.0;
    }
    let hacia = if dx >= 0.0 { -1.0 } else { 1.0 };
    hacia * 0.34 * (1.0 - lejos / AL_PASO)
}

/// Una mata del mapa.
#[derive(Component)]
struct Mata {
    sitio: (f32, f32),
    fase: f32,
    /// Lo tiesa que es: una flor se dobla más que un arbusto.
    cede: f32,
    /// Lo que está apartada ahora mismo por alguien que pasa.
    apartada: f32,
}

/// Un dibujo del oficio, que cambia con lo que se hace.
#[derive(Component)]
enum DelOficio {
    Sitio(usize),
    Bancal(usize),
    Pila,
}

fn cede(dibujo: &str) -> f32 {
    match dibujo {
        "caja_de_piedra" | "cajon_de_recortes" | "sedimento" => 0.0,
        "arbusto" | "frutal" | "maduro_frutal" => 0.25,
        "helecho" | "mata_de_fibra" | "maduro_fibra" => 0.6,
        "juncos" => 0.8,
        _ => 1.0,
    }
}

/// Planta una hoja entera: lo que crece en cada una de sus zonas.
pub(crate) fn plantar(commands: &mut Commands, hoja: &Handle<Image>, mapa: &Mapa, oficio: &Oficio) {
    for p in sembrar(mapa, oficio) {
        commands.spawn((
            Sprite {
                image: hoja.clone(),
                rect: Some(celda(p.dibujo)),
                flip_x: p.del_reves,
                ..default()
            },
            pie(),
            Transform::from_translation(a_mundo(mapa, p.sitio).extend(z_de_pie(p.sitio.1)))
                .with_scale(Vec3::splat(p.escala)),
            Mata {
                sitio: p.sitio,
                fase: p.fase,
                cede: cede(p.dibujo),
                apartada: 0.0,
            },
            crate::tercera::DePie,
            SeDesvanece(1.0),
            SeTine,
            DelMapa,
        ));
    }
}

/// La hoja de dibujos de lo que crece.
pub(crate) fn hoja_de_dibujos(asset_server: &AssetServer) -> Handle<Image> {
    asset_server.load(HOJA)
}

fn crear(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mapa: Res<MapaDelValle>,
    oficio: Res<OficioDelValle>,
) {
    let hoja: Handle<Image> = asset_server.load(HOJA);
    let mapa = &mapa.0;
    let dibujo = |nombre: &str, del_reves: bool| Sprite {
        image: hoja.clone(),
        rect: Some(celda(nombre)),
        flip_x: del_reves,
        ..default()
    };
    plantar(&mut commands, &hoja, mapa, &oficio.0);
    let mut de_oficio = |cosa: DelOficio, sitio: (f32, f32), nombre: &str, cede_esto: f32| {
        commands.spawn((
            dibujo(nombre, false),
            pie(),
            Transform::from_translation(a_mundo(mapa, sitio).extend(z_de_pie(sitio.1 - 4.0)))
                .with_scale(Vec3::splat(ESCALA * 1.15)),
            Mata {
                sitio,
                fase: sitio.0 * 0.013,
                cede: cede_esto,
                apartada: 0.0,
            },
            cosa,
            SeDesvanece(1.0),
            SeTine,
            DelMapa,
        ));
    };
    for (i, s) in oficio.0.sitios.iter().enumerate() {
        if let Some(nombre) = &s.dibujo {
            de_oficio(DelOficio::Sitio(i), s.sitio, nombre, cede(nombre));
        }
    }
    for (i, b) in oficio.0.bancales.iter().enumerate() {
        de_oficio(DelOficio::Bancal(i), b.sitio, "bancal", 0.0);
    }
    de_oficio(DelOficio::Pila, PILA, "deposito_vacio", 0.0);
}

/// El dibujo de un bancal según cómo va lo sembrado.
fn dibujo_del_bancal(etapa: Etapa, cultivo: &str) -> &'static str {
    match etapa {
        Etapa::Vacio => "bancal",
        Etapa::Sembrado => "sembrado",
        Etapa::Brote => "brote",
        Etapa::Mata => "mata",
        Etapa::Maduro if cultivo == "frutal" => "maduro_frutal",
        Etapa::Maduro => "maduro_fibra",
    }
}

/// Lo que se ve de un sitio de recoger: su dibujo si hay, lo que queda si
/// ya se recogió (la mata cortada, el frutal sin fruto a mano) o nada.
fn dibujo_del_sitio(dibujo: &str, hay: bool) -> Option<&str> {
    match (dibujo, hay) {
        (d, true) => Some(d),
        ("mata_de_fibra", false) => Some("mata_cortada"),
        // El árbol, la caja y el cajón siguen ahí aunque hoy no den nada.
        ("frutal" | "caja_de_piedra" | "cajon_de_recortes", false) => Some(dibujo),
        _ => None,
    }
}

fn poner_al_dia(
    juego: Res<Juego>,
    oficio: Res<OficioDelValle>,
    mut dibujos: Query<(&DelOficio, &mut Sprite, &mut SeDesvanece, &mut Mata)>,
) {
    let (oficio, mundo) = (&oficio.0, &juego.partida.mundo);
    for (cosa, mut sprite, mut ver, mut mata) in &mut dibujos {
        let (nombre, se_ve) = match cosa {
            DelOficio::Sitio(i) => {
                let s = &oficio.sitios[*i];
                let de = s.dibujo.as_deref().unwrap_or("hierba_a");
                match dibujo_del_sitio(de, oficio.hay(s, mundo)) {
                    Some(d) => (d, 1.0),
                    None => (de, 0.0),
                }
            }
            DelOficio::Bancal(i) => {
                let nombre =
                    dibujo_del_bancal(oficio.etapa(*i, mundo), &oficio.bancales[*i].cultivo);
                (nombre, 1.0)
            }
            DelOficio::Pila if oficio.deposito(mundo) > 0 => ("deposito_lleno", 1.0),
            DelOficio::Pila => ("deposito_vacio", 1.0),
        };
        let recorte = Some(celda(nombre));
        if sprite.rect != recorte {
            sprite.rect = recorte;
            // Lo que crece en un bancal se mece; la tierra, no.
            if matches!(cosa, DelOficio::Bancal(_)) {
                mata.cede = match nombre {
                    "bancal" | "sembrado" => 0.0,
                    otro => cede(otro) * 0.5,
                };
            }
        }
        // Lo que se va (la semilla que pasó, el sedimento recogido) no se
        // corta: se apaga.
        let hacia = ver.0 + (se_ve - ver.0) * 0.08;
        let hacia = if (hacia - se_ve).abs() < 0.01 {
            se_ve
        } else {
            hacia
        };
        if ver.0 != hacia {
            ver.0 = hacia;
        }
    }
}

/// Si el narrador va entre matas, a las que llega con la mano.
#[derive(Resource, Default)]
pub(crate) struct EntreMatas(pub(crate) bool);

/// Lo cerca que ha de tener una mata para rozarla, en px del mapa.
const A_LA_MANO: f32 = 30.0;

fn mecer(
    time: Res<Time>,
    clima: Res<ClimaDelValle>,
    movimiento: Res<Movimiento>,
    mapa: Res<MapaDelValle>,
    narrador: Query<&Transform, (With<Narrador>, Without<Mata>)>,
    gente: Query<&crate::vecindario::Personaje>,
    mut matas: Query<(&mut Transform, &mut Mata, &ViewVisibility)>,
    mut entre_matas: ResMut<EntreMatas>,
) {
    // Con el movimiento reducido las matas se quedan como las deja el aire.
    let t = if movimiento.reducido {
        0.0
    } else {
        time.elapsed_secs()
    };
    let aire = clima.aire();
    let mut pasan: Vec<(f32, f32)> = gente.iter().filter_map(|p| p.donde_pisa()).collect();
    if let Ok(n) = narrador.single() {
        pasan.push(a_px(&mapa.0, n.translation.truncate()));
    }
    let narrador = narrador.iter().next().and(pasan.last().copied());
    let mut roza = false;
    let k = (time.delta_secs() * 9.0).min(1.0);
    for (mut tr, mut mata, a_la_vista) in &mut matas {
        // Las que no se ven no se mecen: son casi todas.
        if mata.cede == 0.0 || !a_la_vista.get() {
            continue;
        }
        roza |=
            narrador.is_some_and(|q| (mata.sitio.0 - q.0).hypot(mata.sitio.1 - q.1) <= A_LA_MANO);
        let empuje = pasan
            .iter()
            .map(|q| al_paso(mata.sitio, *q))
            .fold(0.0, |a: f32, b| if b.abs() > a.abs() { b } else { a });
        let apartada = mata.apartada + (empuje - mata.apartada) * k;
        if apartada != mata.apartada {
            mata.apartada = apartada;
        }
        let angulo = (inclinacion(aire, mata.sitio, t, mata.fase) + apartada) * mata.cede;
        // El aire viene de poniente: las matas se tumban hacia oriente.
        let giro = Quat::from_rotation_z(-angulo);
        if tr.rotation != giro {
            tr.rotation = giro;
        }
    }
    if entre_matas.0 != roza {
        entre_matas.0 = roza;
    }
}

pub struct VegetacionPlugin;

impl Plugin for VegetacionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<EntreMatas>()
            .add_systems(Startup, crear)
            .add_systems(
                Update,
                (poner_al_dia, mecer)
                    .chain()
                    .before(crate::valle::desvanecer_al_subir),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plantas() -> (Mapa, Oficio, Vec<Planta>) {
        let mapa = crate::valle::cargar_mapa();
        let oficio = OficioDelValle::default().0;
        let plantas = sembrar(&mapa, &oficio);
        (mapa, oficio, plantas)
    }

    #[test]
    fn todos_los_dibujos_estan_en_la_hoja() {
        let (.., plantas) = plantas();
        for p in &plantas {
            celda(p.dibujo);
        }
        for etapa in [
            Etapa::Vacio,
            Etapa::Sembrado,
            Etapa::Brote,
            Etapa::Mata,
            Etapa::Maduro,
        ] {
            celda(dibujo_del_bancal(etapa, "fibra"));
            celda(dibujo_del_bancal(etapa, "frutal"));
        }
        for s in &OficioDelValle::default().0.sitios {
            let d = s.dibujo.as_deref().expect("cada sitio lleva su dibujo");
            celda(d);
            if let Some(queda) = dibujo_del_sitio(d, false) {
                celda(queda);
            }
        }
        // La hoja tiene las celdas que dice el generador.
        let (ancho, alto) = image_dimensions();
        assert_eq!(ancho, CELDA.x as u32 * COLUMNAS as u32);
        assert_eq!(
            alto,
            CELDA.y as u32 * NOMBRES.len().div_ceil(COLUMNAS) as u32
        );
    }

    /// El tamaño de la hoja, leído de la cabecera del PNG.
    fn image_dimensions() -> (u32, u32) {
        let bytes = std::fs::read(format!(
            "{}/../../assets/{HOJA}",
            env!("CARGO_MANIFEST_DIR")
        ))
        .expect("la hoja de vegetación");
        let n = |i: usize| u32::from_be_bytes(bytes[i..i + 4].try_into().unwrap());
        (n(16), n(20))
    }

    #[test]
    fn hay_mucha_vegetacion_y_siempre_la_misma() {
        let (mapa, oficio, plantas) = plantas();
        assert!(
            (700..2600).contains(&plantas.len()),
            "{} matas",
            plantas.len()
        );
        assert_eq!(plantas, sembrar(&mapa, &oficio));
        // De todo un poco: hierba, flor, helecho, junco y arbusto.
        for dibujo in ["hierba_b", "flor_roja", "helecho", "juncos", "arbusto"] {
            assert!(plantas.iter().any(|p| p.dibujo == dibujo), "falta {dibujo}");
        }
        // Y donde más, en el lindero y el terreno.
        let en = |zona: &str| {
            plantas
                .iter()
                .filter(|p| {
                    mapa.zona_en(p.sitio.0, p.sitio.1)
                        .is_some_and(|z| z.id == zona)
                })
                .count()
        };
        assert!(en("lindero") + en("terreno") > 120);
        assert_eq!(en("plaza_mayor"), 0);
    }

    #[test]
    fn nada_crece_en_el_camino_ni_delante_de_una_puerta_ni_sobre_un_bancal() {
        let (mapa, oficio, plantas) = plantas();
        for p in &plantas {
            assert!(mapa.caminable(p.sitio.0, p.sitio.1));
            for r in mapa
                .datos
                .rutas
                .iter()
                .filter(|r| !r.nombre.contains("secreto"))
            {
                for t in r.puntos.windows(2) {
                    assert!(al_tramo(p.sitio, t[0], t[1]) >= ORILLA_DEL_CAMINO);
                }
            }
            for puerta in &mapa.datos.puertas {
                assert!((puerta.x - p.sitio.0).hypot(puerta.y - p.sitio.1) >= DELANTE_DE_LA_PUERTA);
            }
            for b in &oficio.bancales {
                assert!((b.sitio.0 - p.sitio.0).hypot(b.sitio.1 - p.sitio.1) >= JUNTO_AL_OFICIO);
            }
        }
    }

    #[test]
    fn con_aire_las_matas_se_tumban_mas_y_todas_hacia_el_mismo_lado() {
        let sitio = (1400.0, 1500.0);
        let en_calma: f32 = (0..200)
            .map(|i| inclinacion(0.0, sitio, i as f32 * 0.1, 0.0).abs())
            .fold(0.0, f32::max);
        assert!(en_calma < 0.03);
        for i in 0..200 {
            let a = inclinacion(1.0, sitio, i as f32 * 0.1, 1.0);
            assert!(a > 0.0 && a < 0.42, "{a}");
        }
        // La racha no llega a todas a la vez.
        let a = inclinacion(1.0, (1000.0, 1500.0), 3.0, 0.0);
        let b = inclinacion(1.0, (1280.0, 1500.0), 3.0, 0.0);
        assert!((a - b).abs() > 0.02);
    }

    #[test]
    fn las_matas_se_apartan_de_quien_pasa() {
        // Quien pasa por la izquierda las echa a la derecha, y al revés.
        assert!(al_paso((100.0, 100.0), (92.0, 100.0)) < 0.0);
        assert!(al_paso((100.0, 100.0), (108.0, 100.0)) > 0.0);
        assert_eq!(al_paso((100.0, 100.0), (140.0, 100.0)), 0.0);
    }

    #[test]
    fn lo_recogido_deja_su_resto() {
        assert_eq!(
            dibujo_del_sitio("mata_de_fibra", true),
            Some("mata_de_fibra")
        );
        assert_eq!(
            dibujo_del_sitio("mata_de_fibra", false),
            Some("mata_cortada")
        );
        assert_eq!(dibujo_del_sitio("sedimento", false), None);
        assert_eq!(dibujo_del_bancal(Etapa::Maduro, "frutal"), "maduro_frutal");
    }
}
