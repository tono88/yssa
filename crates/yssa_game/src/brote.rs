//! El brote del patio, a la vista: el último círculo jugado como un paseo
//! en tercera persona con algo que cuidar.
//!
//! Las reglas están en `yssa_core::brote`. Aquí se ponen en el patio el
//! brote, la tierra que se seca y se moja, la piedra que se aparta, el
//! cordel con sus nudos y las rayas del muro, y se hace cada cosa con la
//! tecla de hacer, donde está: no hay ventana ni lista. Lo que hay que saber
//! se ve en el suelo y en las hojas, y la barra de abajo lo dice con
//! palabras a quien no lo distinga.

use std::sync::LazyLock;

use bevy::prelude::*;
use bevy::sprite::Anchor;
use yssa_core::brote::{Brote, Cuidado, Estado, Tierra};
use yssa_core::partida::Partida;

use crate::hojas::{Hojas, REGRESO};
use crate::relieve::z_de_pie;
use crate::valle::{
    Bitacora, DelMapa, Dialogo, Juego, MapaDelValle, Narrador, Paneles, Vista, a_mundo, a_px,
    contar,
};

const BROTE_RON: &str = include_str!("../../../assets/progresion/brote.ron");

static BROTE: LazyLock<Brote> =
    LazyLock::new(|| Brote::leer(BROTE_RON).expect("brote.ron debe cargar"));

pub(crate) fn brote() -> &'static Brote {
    &BROTE
}

/// La hoja de dibujos (`tools/arte/brote.py`): celdas de 192×240 con el pie
/// en (96, 226).
const CELDA: Vec2 = Vec2::new(192.0, 240.0);
const PIE: Vec2 = Vec2::new(96.0, 226.0);
const TAMANOS: u32 = 6;
const FILA_DE_LAS_COSAS: u32 = 2;
/// Un px de los dibujos, en px del mapa.
const ESCALA: f32 = 0.25;

/// Dónde está cada cosa, en px de la hoja del regreso. El corro es el de
/// `tools/hoja_a_juego.py`.
const CORRO: (f32, f32) = (860.0, 560.0);
/// Las piedras del corro, como estaban en la lámina, y lo grande que es
/// cada una. La que se aparta es la de delante a la izquierda.
const PIEDRAS: [((f32, f32), f32); 9] = [
    ((927.0, 574.0), 1.0),
    ((905.0, 599.0), 1.12),
    ((851.0, 606.0), 0.96),
    ((798.0, 591.0), 1.1),
    ((788.0, 562.0), 0.92),
    ((795.0, 532.0), 1.05),
    ((844.0, 515.0), 0.95),
    ((898.0, 519.0), 1.08),
    ((926.0, 542.0), 0.9),
];
const LA_QUE_SE_APARTA: usize = 3;
const PIEDRA_APARTADA: (f32, f32) = (738.0, 600.0);
const VELA: (f32, f32) = (832.0, 580.0);
/// El cordel tendido junto al brote, y lo que mide en el suelo.
const CORDEL: (f32, f32) = (1052.0, 590.0);
const CORDEL_PX: Vec2 = Vec2::new(210.0, 16.0);
/// Los nudos caben en el cordel, de punta a punta, hasta estos.
const NUDOS: usize = 24;
/// La primera raya del muro y lo que se aparta la siguiente: a la derecha
/// del banco, donde el muro se ve entero.
const RAYA: (f32, f32) = (1122.0, 371.0);
const ENTRE_RAYAS: f32 = 29.0;
const RAYAS: usize = 6;
/// Lo alto que cae la primera en el muro y lo que sube por cada dedo.
const RAYA_ALTO: f32 = 3.0;
const RAYA_POR_DEDO: f32 = 2.4;

/// A qué altura van las manchas del suelo: sobre el papel, bajo la gente.
const Z_DEL_SUELO: f32 = 1.2;
/// Cada cuánto se pone el brote al día, en segundos de quien juega.
const CADA_CUANTO_S: f32 = 0.5;
/// Lo que tardan en cambiar la tierra y lo caído de las hojas a la vista.
const PRISA_DE_LA_TIERRA: f32 = 1.6;

/// Lo que se ve del brote.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
enum Cosa {
    Mata,
    Tierra,
    Charco,
    Reguero,
    Piedra(usize),
    Vela,
    Cordel,
    Nudo(usize),
    Raya(usize),
}

/// Si un punto (en px del juego) cae en el corro de piedras: no se pisa,
/// pero no es un muro.
pub(crate) fn en_el_corro((x, y): (f32, f32)) -> bool {
    let c = crate::hojas::a_px_del_juego(REGRESO, CORRO);
    let (rx, ry) = brote().corro;
    ((x - c.0) / (rx as f32 + 12.0)).hypot((y - c.1) / (ry as f32 + 12.0)) <= 1.0
}

/// Si un punto (en px del juego) está junto al brote, la piedra o el
/// cordel: ahí no crece nada que los tape.
pub(crate) fn se_deja_libre((x, y): (f32, f32)) -> bool {
    let o = crate::hojas::a_px_del_juego(REGRESO, (0.0, 0.0));
    let (x, y) = (x - o.0, y - o.1);
    let del_corro = ((x - CORRO.0) / 125.0).hypot((y - CORRO.1 - 20.0) / 105.0) < 1.0;
    let del_cordel =
        (x - CORDEL.0).abs() < CORDEL_PX.x / 2.0 + 20.0 && (-20.0..70.0).contains(&(y - CORDEL.1));
    del_corro || del_cordel
}

/// Un punto del juego, en px de la hoja en la que se está.
fn en_la_hoja(mapa: &yssa_core::mapa::Mapa, (x, y): (f32, f32)) -> (f32, f32) {
    let o = mapa.origen();
    (x - o.0, y - o.1)
}

fn cuidado_a_mano(
    partida: &Partida,
    mapa: &yssa_core::mapa::Mapa,
    aqui: (f32, f32),
) -> Option<Cuidado> {
    if !crate::regreso::es(partida) {
        return None;
    }
    brote().a_mano(partida, en_la_hoja(mapa, aqui))
}

/// El gesto de lo que se puede cuidar aquí, y dónde está el brote.
pub(crate) fn gesto_del_cuidado(
    partida: &Partida,
    mapa: &yssa_core::mapa::Mapa,
    aqui: (f32, f32),
) -> Option<(&'static str, (f32, f32))> {
    let gesto = match cuidado_a_mano(partida, mapa, aqui)? {
        Cuidado::Regar => "regar",
        Cuidado::Piedra => "recoger",
        Cuidado::Medir => "trabajar",
        Cuidado::Esperar => return None,
    };
    Some((gesto, crate::hojas::a_px_del_juego(REGRESO, CORRO)))
}

/// Lo que dice la barra de ayuda: qué se ve de la tierra y qué hace la F.
pub(crate) fn en_la_barra(
    partida: &Partida,
    mapa: &yssa_core::mapa::Mapa,
    aqui: (f32, f32),
) -> Option<String> {
    let b = brote();
    let cuidado = cuidado_a_mano(partida, mapa, aqui)?;
    let accion = format!("F  {}", b.nombre(cuidado, &partida.mundo));
    Some(match cuidado {
        Cuidado::Regar | Cuidado::Piedra => format!("{accion}. {}", b.se_ve(&partida.mundo)),
        Cuidado::Medir | Cuidado::Esperar => accion,
    })
}

/// Con la tecla de hacer, junto a cada cosa del brote, lo que toca.
fn cuidar(
    pulsadas: Res<crate::teclas::Pulsadas>,
    (vista, mapa, perfil): (Res<Vista>, Res<MapaDelValle>, Res<crate::grieta::Perfil>),
    mut juego: ResMut<Juego>,
    mut bitacora: ResMut<Bitacora>,
    mut dialogo: ResMut<Dialogo>,
    mut paneles: ResMut<Paneles>,
    mut espera: ResMut<crate::esperar::Espera>,
    mut gestos: ResMut<crate::gestos::Gestos>,
    narrador: Query<&Transform, With<Narrador>>,
) {
    if !pulsadas.una(crate::valle::TECLA_DE_HACER)
        || *vista != Vista::Valle
        || paneles.cuaderno
        || paneles.a_pantalla_limpia()
        || perfil.ocupado()
        || !dialogo.vacio()
        || juego.partida.terminada()
        // La F que se pulsa esperando corta la espera, y nada más.
        || espera.velando()
    {
        return;
    }
    let Ok(n) = narrador.single() else {
        return;
    };
    let aqui = a_px(&mapa.0, n.translation.truncate());
    let Some(cuidado) = cuidado_a_mano(&juego.partida, &mapa.0, aqui) else {
        return;
    };
    let b = brote();
    if cuidado == Cuidado::Esperar {
        if let Some(fin) = b.el_proximo_sabado(&juego.partida) {
            espera.velar(
                fin,
                juego.partida.eventos_abiertos().count(),
                "Es sábado. Toca medir.",
            );
        }
        return;
    }
    let hecho = b.cuidar(cuidado, &mut juego.partida);
    if hecho.hecho {
        match cuidado {
            Cuidado::Regar => gestos.tomar(crate::gestos::Objeto::Regadera),
            Cuidado::Medir => gestos.tomar(crate::gestos::Objeto::Cordel),
            Cuidado::Piedra | Cuidado::Esperar => {}
        }
    }
    if !hecho.texto.is_empty() {
        dialogo.cola.push((String::new(), hecho.texto));
    }
    for nota in hecho.notas {
        bitacora.anotar(nota);
    }
    contar(
        &juego.partida,
        &mapa.0,
        hecho.sucesos,
        &mut bitacora,
        &mut dialogo,
        Some(&mut paneles),
    );
}

/// La tierra se seca y el brote crece mientras el Valle corre, mire quien
/// mire. Si cuidarlo ya es costumbre, esperando al sábado se cuida solo.
fn que_pase_el_tiempo(
    time: Res<Time>,
    espera: Res<crate::esperar::Espera>,
    mapa: Res<MapaDelValle>,
    mut juego: ResMut<Juego>,
    mut bitacora: ResMut<Bitacora>,
    mut dialogo: ResMut<Dialogo>,
    mut paneles: ResMut<Paneles>,
    mut resta: Local<f32>,
) {
    *resta -= time.delta_secs();
    if *resta > 0.0 {
        return;
    }
    *resta = CADA_CUANTO_S;
    let b = brote();
    if !crate::regreso::es(&juego.partida) || !b.sembrado(&juego.partida.mundo) {
        return;
    }
    let partida = &mut juego.partida;
    let en_el_patio = b.en_el_patio(partida);
    let (notas, sucesos) = if en_el_patio && espera.velando() {
        let hecho = b.cuidar_de_costumbre(partida);
        (hecho.notas, hecho.sucesos)
    } else {
        (b.poner_al_dia(partida), Vec::new())
    };
    if en_el_patio {
        b.mirar(partida);
    }
    for nota in notas {
        bitacora.anotar(nota);
    }
    if !sucesos.is_empty() {
        contar(
            &juego.partida,
            &mapa.0,
            sucesos,
            &mut bitacora,
            &mut dialogo,
            Some(&mut paneles),
        );
    }
}

// --- lo que se ve ------------------------------------------------------------

fn recorte(columna: u32, fila: u32) -> Rect {
    let esquina = Vec2::new(columna as f32, fila as f32) * CELDA;
    Rect::from_corners(esquina, esquina + CELDA)
}

/// El tamaño del dibujo que toca por las hojas que tiene.
fn tamano_de(hojas: u8) -> u32 {
    (u32::from(hojas) / 2).clamp(1, TAMANOS) - 1
}

/// Qué recorte de la hoja enseña cada cosa ahora, y si se ve.
fn dibujo_de(cosa: Cosa, estado: Option<&Estado>, vela_encendida: bool) -> Option<Rect> {
    let de_las_cosas = |columna| Some(recorte(columna, FILA_DE_LAS_COSAS));
    match cosa {
        Cosa::Mata => {
            let e = estado?;
            Some(recorte(
                tamano_de(e.hojas),
                u32::from(e.tierra != Tierra::Bien),
            ))
        }
        Cosa::Piedra(_) => de_las_cosas(0),
        Cosa::Vela => vela_encendida.then(|| recorte(2, FILA_DE_LAS_COSAS)),
        Cosa::Raya(i) => {
            let raya = estado?.rayas.get(i)?;
            de_las_cosas(if raya.sin_ti { 4 } else { 3 })
        }
        _ => None,
    }
}

/// Cuánto se ve cada mancha del suelo, de 0 a 1.
fn se_ve_en_el_suelo(cosa: Cosa, estado: &Estado, b: &Brote) -> f32 {
    let agua = estado.agua as f32;
    match cosa {
        // Seca del todo no hay mancha; encharcada, la más oscura.
        Cosa::Tierra => {
            ((agua - b.seca as f32 * 0.6) / (b.encharcada as f32 - b.seca as f32 * 0.6))
                .clamp(0.0, 1.0)
                * 0.85
        }
        Cosa::Charco if estado.tierra == Tierra::Encharcada => 0.75,
        Cosa::Charco => 0.0,
        Cosa::Reguero if estado.piedra_apartada => {
            ((agua - b.encharcada as f32 * 0.75) / (b.encharcada as f32 * 0.25)).clamp(0.0, 0.85)
        }
        _ => 0.0,
    }
}

/// Pone en el patio todo lo del brote, sin que se vea todavía.
fn poner_en_el_patio(mut commands: Commands, assets: Res<AssetServer>, hojas: Res<Hojas>) {
    let mapa = &hojas.mapas()[REGRESO];
    let en = |local: (f32, f32)| {
        let px = hojas.px(REGRESO, local);
        (a_mundo(mapa, px), px.1)
    };
    let cosas: Handle<Image> = assets.load("arte/valle/brote/brote.png");
    let pie = Anchor(Vec2::new(PIE.x / CELDA.x - 0.5, 0.5 - PIE.y / CELDA.y));
    let mut de_pie = |cosa: Cosa, local: (f32, f32), escala: f32| {
        let (donde, y) = en(local);
        commands.spawn((
            Sprite {
                image: cosas.clone(),
                rect: Some(recorte(0, FILA_DE_LAS_COSAS)),
                ..default()
            },
            pie,
            Transform::from_translation(donde.extend(z_de_pie(y))).with_scale(Vec3::splat(escala)),
            Visibility::Hidden,
            cosa,
            crate::tercera::DePie,
            crate::relieve::SeTine,
            DelMapa,
        ));
    };
    de_pie(Cosa::Mata, CORRO, ESCALA * 1.4);
    for (i, (sitio, tamano)) in PIEDRAS.into_iter().enumerate() {
        de_pie(Cosa::Piedra(i), sitio, ESCALA * 1.2 * tamano);
    }
    de_pie(Cosa::Vela, VELA, ESCALA * 0.7);
    for i in 0..RAYAS {
        let x = RAYA.0 + ENTRE_RAYAS * i as f32;
        de_pie(Cosa::Raya(i), (x, RAYA.1), ESCALA * 0.85);
    }
    let mut en_el_suelo = |cosa: Cosa, local: (f32, f32), archivo: &str, tamano: Vec2, z: f32| {
        commands.spawn((
            Sprite {
                image: assets.load(format!("arte/valle/brote/{archivo}.png")),
                custom_size: Some(tamano),
                color: Color::WHITE.with_alpha(0.0),
                ..default()
            },
            Transform::from_translation(en(local).0.extend(z)),
            Visibility::Hidden,
            cosa,
            crate::relieve::SeTine,
            DelMapa,
        ));
    };
    let z = Z_DEL_SUELO;
    en_el_suelo(Cosa::Tierra, CORRO, "tierra", Vec2::new(176.0, 121.0), z);
    let charco = Vec2::new(126.0, 84.0);
    en_el_suelo(Cosa::Charco, CORRO, "charco", charco, z + 0.01);
    let hueco = PIEDRAS[LA_QUE_SE_APARTA].0;
    let bajo_la_piedra = (hueco.0, hueco.1 + 30.0);
    let reguero = Vec2::new(30.0, 90.0);
    en_el_suelo(Cosa::Reguero, bajo_la_piedra, "reguero", reguero, z + 0.02);
    en_el_suelo(Cosa::Cordel, CORDEL, "cordel", CORDEL_PX, z + 0.03);
    for i in 0..NUDOS {
        let sitio = (nudo_en(i), CORDEL.1);
        en_el_suelo(Cosa::Nudo(i), sitio, "nudo", Vec2::splat(9.0), z + 0.04);
    }
}

/// Dónde cae cada nudo a lo largo del cordel, en px de la hoja.
fn nudo_en(i: usize) -> f32 {
    let punta = CORDEL.0 - CORDEL_PX.x / 2.0 + 8.0;
    punta + (CORDEL_PX.x - 16.0) * i as f32 / (NUDOS - 1) as f32
}

/// Lo que ya se enseña de la tierra: cambia poco a poco.
#[derive(Default)]
struct ALaVista {
    tierra: f32,
    charco: f32,
    reguero: f32,
}

fn pintar(
    time: Res<Time>,
    juego: Res<Juego>,
    mapa: Res<MapaDelValle>,
    hojas: Res<Hojas>,
    cielo: Res<crate::clima::ClimaDelValle>,
    movimiento: Res<crate::interfaz::Movimiento>,
    mut a_la_vista: Local<ALaVista>,
    mut cosas: Query<(&Cosa, &mut Sprite, &mut Transform, &mut Visibility)>,
) {
    let b = brote();
    let mundo = &juego.partida.mundo;
    if hojas.actual() != REGRESO {
        for (_, _, _, mut ver) in &mut cosas {
            ver.set_if_neq(Visibility::Hidden);
        }
        return;
    }
    // Las piedras del patio están desde antes; lo demás, desde que se siembra.
    let estado = b.estado(mundo);
    let estado = estado.as_ref();
    let encendida = mundo.hechos.contains("encendio_la_vela");
    let nudos = b.nudos(mundo);
    let k = 1.0 - (-PRISA_DE_LA_TIERRA * time.delta_secs().min(0.1)).exp();
    let ir = |de: &mut f32, cosa: Cosa| {
        let meta = estado.map_or(0.0, |e| se_ve_en_el_suelo(cosa, e, b));
        *de += (meta - *de) * k;
        *de
    };
    let vista = &mut *a_la_vista;
    let tierra = ir(&mut vista.tierra, Cosa::Tierra);
    let charco = ir(&mut vista.charco, Cosa::Charco);
    let reguero = ir(&mut vista.reguero, Cosa::Reguero);
    for (cosa, mut sprite, mut t, mut ver) in &mut cosas {
        let (alfa, recorte) = match *cosa {
            Cosa::Tierra => (tierra, None),
            Cosa::Charco => (charco, None),
            Cosa::Reguero => (reguero, None),
            Cosa::Cordel => (f32::from(nudos > 0), None),
            Cosa::Nudo(i) => (f32::from(i < nudos), None),
            otra => {
                let recorte = dibujo_de(otra, estado, encendida);
                (f32::from(recorte.is_some()), recorte)
            }
        };
        ver.set_if_neq(if alfa > 0.01 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if (sprite.color.alpha() - alfa).abs() > 0.004 {
            sprite.color.set_alpha(alfa);
        }
        if recorte.is_some() && sprite.rect != recorte {
            sprite.rect = recorte;
        }
        match cosa {
            Cosa::Piedra(LA_QUE_SE_APARTA) => {
                let local = if estado.is_some_and(|e| e.piedra_apartada) {
                    PIEDRA_APARTADA
                } else {
                    PIEDRAS[LA_QUE_SE_APARTA].0
                };
                let px = hojas.px(REGRESO, local);
                let quiere = a_mundo(&mapa.0, px).extend(z_de_pie(px.1));
                if t.translation != quiere {
                    t.translation = quiere;
                }
            }
            // Cada raya, a la altura de lo que medía: juntas suben como en el
            // marco de una puerta.
            Cosa::Raya(i) => {
                let alto = estado
                    .and_then(|e| e.rayas.get(*i))
                    .map_or(0.0, |r| r.alto as f32 / 1000.0);
                let px = hojas.px(REGRESO, (RAYA.0 + ENTRE_RAYAS * *i as f32, RAYA.1));
                t.translation.z = z_de_pie(px.1) + RAYA_ALTO + alto * RAYA_POR_DEDO;
            }
            // El aire lo mece como a cualquier mata, algo menos.
            Cosa::Mata if !movimiento.reducido => {
                let px = hojas.px(REGRESO, CORRO);
                let vaiven =
                    crate::vegetacion::inclinacion(cielo.aire(), px, time.elapsed_secs(), 0.0);
                t.rotation = Quat::from_rotation_z(-vaiven * 0.5);
            }
            _ => {}
        }
    }
}

/// Lo que se enseña a las pruebas del navegador: `window.yssa_brote`.
fn texto_para_pruebas(partida: &Partida, a_mano: Option<Cuidado>, camara: &str) -> String {
    let b = brote();
    let brote = b.estado(&partida.mundo).map_or("null".to_owned(), |e| {
        format!(
            r#"{{"agua":{},"tierra":"{:?}","piedra_apartada":{},"alto":{},"hojas":{},"rayas":{},"nudos":{},"costumbre":{}}}"#,
            e.agua,
            e.tierra,
            e.piedra_apartada,
            e.alto,
            e.hojas,
            e.rayas.len(),
            b.nudos(&partida.mundo),
            b.de_costumbre(&partida.mundo),
        )
    });
    let a_mano = a_mano.map_or("null".to_owned(), |c| format!(r#""{c:?}""#));
    format!(r#"{{"brote":{brote},"a_mano":{a_mano},"camara":{camara}}}"#)
}

fn publicar(
    juego: Res<Juego>,
    mapa: Res<MapaDelValle>,
    tercera: Res<crate::tercera::Tercera>,
    narrador: Query<&Transform, With<Narrador>>,
    mut ultimo: Local<String>,
) {
    let Ok(n) = narrador.single() else {
        return;
    };
    let aqui = a_px(&mapa.0, n.translation.truncate());
    let a_mano = cuidado_a_mano(&juego.partida, &mapa.0, aqui);
    let texto = texto_para_pruebas(&juego.partida, a_mano, &tercera.estado());
    if texto == *ultimo {
        return;
    }
    #[cfg(target_arch = "wasm32")]
    if let Some(w) = web_sys::window() {
        let _ = js_sys::Reflect::set(&w, &"yssa_brote".into(), &texto.as_str().into());
    }
    *ultimo = texto;
}

pub struct BrotePlugin;

impl Plugin for BrotePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostStartup,
            poner_en_el_patio.run_if(resource_exists::<Hojas>),
        )
        .add_systems(
            Update,
            (
                cuidar
                    .after(crate::valle::hacer_lo_de_cada_dia)
                    .before(crate::valle::InterfazEscrita),
                que_pase_el_tiempo,
                pintar,
                publicar,
            )
                .run_if(resource_exists::<Hojas>),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn en_el_patio() -> (Hojas, Partida) {
        let hojas = Hojas::nuevas(crate::valle::cargar_mapa());
        let mut p = crate::valle::juego_de_circulo(6).partida;
        p.mundo.hechos.insert(brote().sembrado.clone());
        p.mundo.hechos.insert(brote().cordel.clone());
        p.mover_a(Some("patio_del_viajero"));
        brote().poner_al_dia(&mut p);
        (hojas, p)
    }

    #[test]
    fn a_cada_cosa_del_brote_se_llega_andando() {
        let (hojas, _) = en_el_patio();
        let mapa = &hojas.mapas()[REGRESO];
        // Desde donde se entra al regreso viniendo de la meseta.
        let desde = hojas.px(REGRESO, (96.0, 258.0));
        for c in [
            Cuidado::Regar,
            Cuidado::Piedra,
            Cuidado::Medir,
            Cuidado::Esperar,
        ] {
            let en = hojas.px(REGRESO, brote().sitio_de(c));
            assert!(mapa.caminable(en.0, en.1), "{c:?}: no se pisa");
            assert!(mapa.conectados(desde, en), "{c:?}: no se llega");
            assert_eq!(
                mapa.zona_en(en.0, en.1).map(|z| z.id.as_str()),
                Some(brote().zona.as_str()),
                "{c:?}"
            );
        }
    }

    #[test]
    fn lo_que_se_ofrece_depende_de_donde_se_esta() {
        let (hojas, p) = en_el_patio();
        let mapa = &hojas.mapas()[REGRESO];
        let en = |c| hojas.px(REGRESO, brote().sitio_de(c));
        let barra = en_la_barra(&p, mapa, en(Cuidado::Regar)).unwrap();
        assert!(barra.starts_with("F  Regar el brote. La tierra"), "{barra}");
        let barra = en_la_barra(&p, mapa, en(Cuidado::Esperar)).unwrap();
        assert_eq!(barra, "F  Sentarte a esperar al sábado");
        // Lejos, nada; y antes de volver, tampoco.
        let lejos = hojas.px(REGRESO, (1240.0, 640.0));
        assert_eq!(cuidado_a_mano(&p, mapa, lejos), None);
        let antes = crate::valle::juego_de_circulo(2).partida;
        assert_eq!(cuidado_a_mano(&antes, mapa, en(Cuidado::Regar)), None);
    }

    #[test]
    fn la_tierra_se_ve_seca_mojada_y_encharcada() {
        let (_, p) = en_el_patio();
        let b = brote();
        let mut e = b.estado(&p.mundo).unwrap();
        let con = |e: &mut Estado, agua: i32, tierra: Tierra| {
            (e.agua, e.tierra) = (agua, tierra);
            (
                se_ve_en_el_suelo(Cosa::Tierra, e, b),
                se_ve_en_el_suelo(Cosa::Charco, e, b),
                se_ve_en_el_suelo(Cosa::Reguero, e, b),
            )
        };
        let seca = con(&mut e, 100, Tierra::Seca);
        let bien = con(&mut e, 480, Tierra::Bien);
        let charco = con(&mut e, 900, Tierra::Encharcada);
        assert!(seca.0 < 0.05 && seca.0 < bien.0 && bien.0 < charco.0);
        assert!(bien.1 == 0.0 && charco.1 > 0.5);
        // Solo corre por el hueco si falta la piedra.
        assert_eq!(charco.2, 0.0);
        e.piedra_apartada = true;
        assert!(con(&mut e, 900, Tierra::Encharcada).2 > 0.5);
    }

    #[test]
    fn los_dibujos_caben_en_su_hoja() {
        let (ancho, alto) = {
            let png = include_bytes!("../../../assets/arte/valle/brote/brote.png");
            let n = |i: usize| u32::from_be_bytes(png[i..i + 4].try_into().unwrap());
            (n(16) as f32, n(20) as f32)
        };
        let ultimo = recorte(TAMANOS - 1, FILA_DE_LAS_COSAS).max;
        assert_eq!((ultimo.x, ultimo.y), (ancho, alto));
        assert_eq!((tamano_de(2), tamano_de(12)), (0, TAMANOS - 1));
        // Y los nudos, en el cordel; las rayas, en el muro del patio.
        assert!(nudo_en(NUDOS - 1) <= CORDEL.0 + CORDEL_PX.x / 2.0);
        assert!(RAYA.0 + ENTRE_RAYAS * (RAYAS as f32) < 1300.0);
        let g = crate::circulos::guion_de(6, &Default::default());
        assert!(RAYAS >= g.semanas as usize);
        // Y el corro del juego es el que no se pisa.
        let hojas = Hojas::nuevas(crate::valle::cargar_mapa());
        let mapa = &hojas.mapas()[REGRESO];
        assert_eq!(brote().sitio, (CORRO.0 as i32, CORRO.1 as i32));
        for (sitio, _) in PIEDRAS {
            let px = hojas.px(REGRESO, sitio);
            assert!(en_el_corro(px) && !mapa.caminable(px.0, px.1), "{sitio:?}");
        }
    }

    #[test]
    fn el_estado_para_pruebas_dice_lo_que_hay() {
        let (_, p) = en_el_patio();
        let t = texto_para_pruebas(&p, Some(Cuidado::Regar), "null");
        assert!(t.starts_with(r#"{"brote":{"agua":"#), "{t}");
        assert!(t.contains(r#""nudos":18"#) && t.contains(r#""a_mano":"Regar""#));
        let antes = crate::valle::juego_de_circulo(6).partida;
        let t = texto_para_pruebas(&antes, None, "null");
        assert_eq!(t, r#"{"brote":null,"a_mano":null,"camara":null}"#);
    }
}
