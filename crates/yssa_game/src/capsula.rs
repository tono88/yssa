//! El círculo de los tres destellos, en primera persona dentro de la cápsula.
//!
//! Las reglas están en `yssa_core::observacion`. Aquí el mapa se deja de
//! pintar y en su sitio se ve lo que ve quien está sentado dentro: los
//! instrumentos, la portilla y lo de fuera. La cabeza gira con WASD (o
//! arrastrando), el asiento no se mueve. Lo que queda en el centro se
//! nombra, con lo que cuesta mirarlo, y E lo mira.
//!
//! Un par de veces se mira desde donde mira la cría (zona `sala`): es el
//! mismo gesto en otro sitio, con el papel en blanco de por medio.
//!
//! El casco, los mandos y los troncos son las piezas de arte de la cápsula
//! (`assets/arte/3d/camaras/capsula/`). Lo demás (baliza, matriz, repisa,
//! aparato de aumento) son formas provisionales de programación.

use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::sync::LazyLock;

use bevy::audio::Volume;
use bevy::camera::visibility::RenderLayers;
use bevy::gltf::{GltfAssetLabel, GltfMaterialName};
use bevy::light::NotShadowCaster;
use bevy::math::Affine2;
use bevy::pbr::ExtendedMaterial;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use yssa_core::encendido::Ritmo;
use yssa_core::observacion::{
    self as obs, Capsula, Colocado, Lupa, Mirada, QUIETUD_S, RESPUESTA_S, Serie, Toque, Vez,
};
use yssa_core::partida::{Partida, Suceso};

use crate::grieta::Perfil;
use crate::interfaz::{Letra, Movimiento, Pausa, Piezas};
use crate::mancha::{Mancha, MaterialDeMancha, papel};
use crate::valle::{Bitacora, CamaraValle, Dialogo, Juego, MapaDelValle, Paneles, Vista};

const CAPSULA_RON: &str = include_str!("../../../assets/progresion/capsula.ron");

static CAPSULA: LazyLock<Capsula> =
    LazyLock::new(|| Capsula::leer(CAPSULA_RON).expect("capsula.ron debe cargar"));

fn capsula() -> &'static Capsula {
    &CAPSULA
}

/// La hoja de los mensajes: detrás de las del cuaderno, y solo desde la consola.
pub(crate) const HOJA: usize = crate::vida::HOJAS.len() + 3;

/// Lo que dice la barra de ayuda. Se enseña un rato cada vez que cambia: por
/// eso, mientras se lee lo primero, aún no dice cómo se mira.
pub(crate) fn ayuda(c: &Cabina, leyendo: bool) -> &'static str {
    if c.sitio == Sitio::LaImagen {
        "WASD, flechas o arrastrar  mover la mirada     Esc  pausa     ?  recoger"
    } else if leyendo && !c.ha_mirado {
        "Enter  seguir     Esc  pausa     ?  recoger"
    } else {
        "WASD, flechas o arrastrar  mover la mirada     E  mirar de cerca     Tab  cuaderno     Esc  pausa     ?  recoger"
    }
}

const CAPA: usize = 9;
/// El mapa del Valle deja de pintarse mandando su cámara a una capa vacía.
const CAPA_VACIA: usize = 31;
/// Donde está puesto, lejos de la cápsula, lo que mira la cría.
const ALLI: Vec3 = Vec3::new(5000.0, 0.0, 0.0);
const OJO_DE_ELLA: Vec3 = Vec3::new(5000.0, 1.2, 0.0);
const IMAGEN_DE_ELLA: Vec3 = Vec3::new(5000.0, 2.5, -7.5);
const IMAGEN_DE_ELLA_TAM: Vec2 = Vec2::new(8.8, 5.5);
/// Lo que ocupa cada luz de la imagen vista por ella, en grados.
const RADIO_DE_UNA_LUZ: f32 = 4.2;

const IMAGEN: Vec3 = Vec3::new(-16.0, 135.0, -488.0);
const IMAGEN_TAM: Vec2 = Vec2::new(164.0, 103.0);
/// Donde sale la baliza en la imagen de la pared, de 0 a 1.
const ESTRELLA: Vec2 = Vec2::new(0.86, 0.2);
const ABERTURA: Vec3 = Vec3::new(108.0, 44.0, -492.0);
const SER_OSCURO: Vec3 = Vec3::new(-54.0, -30.0, -150.0);
const DEL_LINDERO: Vec3 = Vec3::new(166.0, -30.0, -470.0);

/// El objeto plano con que contesta, y lo que tarda en sacarlo.
const PLANO: Vec3 = Vec3::new(4.0, 32.0, -104.0);
const SACA_S: f32 = 2.2;

/// Lo que se abre la vista, en grados, y lo que se cierra al mirar lejos.
const ABRE: f32 = 56.0;
const ABRE_LEJOS: f32 = 47.0;
/// Radianes por segundo que gira la cabeza, y cuánto se frena sobre algo.
const GIRA: f32 = 0.95;
const FRENO: f32 = 0.45;
/// Lo que tarda el papel en blanco en taparlo todo, y otro tanto en irse.
const VELO_S: f32 = 0.55;
/// Lo menos que se mira desde la cría, aunque se lea deprisa.
const ALLI_S: f32 = 2.4;
/// Lo que se queda a la vista lo último que se pensó.
const PIENSA_S: f32 = 6.0;

/// Quien habla al otro lado, como sale en los diálogos.
const DE_ALLI: [&str; 2] = ["Irene", "Ada"];

/// Desde dónde se mira.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Sitio {
    #[default]
    Dentro,
    /// Desde la cría, la primera vez: la meseta, desde abajo.
    LaMeseta,
    /// Desde la cría, delante de la imagen de la pared.
    LaImagen,
}

impl Sitio {
    fn zona(self) -> &'static str {
        match self {
            Sitio::Dentro => "capsula",
            _ => "sala",
        }
    }
}

/// Qué se tiene delante de los ojos.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Delante {
    Cosa(usize),
    Cria,
    /// La cría ya parada delante de la imagen.
    ConElla,
    Luz(usize),
}

#[derive(Resource, Default)]
pub(crate) struct Cabina {
    activa: bool,
    creada: bool,
    sitio: Sitio,
    mirada: Mirada,
    /// Ya ha movido la cabeza alguna vez.
    ha_mirado: bool,
    /// Hacia dónde gira sola la cabeza, y con qué prisa: se pulsó algo con
    /// el ratón o pasa algo que no hay que perderse. Una tecla lo corta.
    va_a: Option<(Mirada, f32)>,
    delante: Option<Delante>,
    /// Lo que cuesta lo que hay delante, y para qué acción se calculó.
    coste: (String, i32),
    /// El paso de un sitio a otro: cuánto lleva y a dónde.
    cambio: Option<(f32, Sitio)>,
    /// Segundos dentro, para lo que se mueve solo.
    t: f32,
    abre: f32,
    /// Lo último que se pensó y cuánto hace.
    piensa: Option<(String, f32)>,
    /// Lo que se lleva mirando desde allí: un parpadeo no se entendería.
    alli: f32,
    /// La última luz que ella señaló, mientras se habla de ella.
    senalada: Option<(f32, f32)>,
    /// Lo que se lleva siguiendo a la cría.
    siguiendo: f32,
    lupa: Lupa,
    serie: Serie,
    /// Segundos sin tocar nada, para lo que pide esperar.
    quieto: f32,
    /// La respuesta, mientras se está viendo.
    respuesta: Option<f32>,
    /// Segundos desde que se tapó la baliza.
    tapada: f32,
    /// La palanca ya se tocó una vez.
    seguro: bool,
    /// Están por levantarse: la ola va con la línea que la cuenta.
    se_levantan: bool,
    /// Lo que lleva la ola de los que se levantan, y la salida de las hileras.
    ola: Option<f32>,
    salida: Option<f32>,
    habia_dialogo: bool,
    /// Se está con los mensajes: al acabar de leer uno, vuelve la hoja.
    leyendo: bool,
    /// Lo que se pensó al no encajar un mensaje.
    aviso: String,
    arrastre: Option<(Vec2, f32)>,
}

impl Cabina {
    fn pensar(&mut self, texto: impl Into<String>) {
        self.piensa = Some((texto.into(), 0.0));
    }

    fn ir_a(&mut self, sitio: Sitio) {
        if self.cambio.is_none() && self.sitio != sitio {
            self.cambio = Some((0.0, sitio));
        }
    }

    /// Lo que brilla ahora la respuesta, de 0 a 1.
    fn destello(&self) -> f32 {
        self.respuesta
            .filter(|t| *t >= 0.0)
            .map_or(0.0, obs::respuesta)
    }

    /// Vuelve la cabeza sola, despacio, hacia algo que no hay que perderse.
    fn volverse(&mut self, hacia: Vec3, sin_giro: bool) {
        let meta = Mirada::hacia(self.ojo().into(), hacia.into()).a_raya();
        if sin_giro {
            self.mirada = meta;
        } else {
            self.va_a = Some((meta, 2.0));
        }
    }

    fn ojo(&self) -> Vec3 {
        match self.sitio {
            Sitio::Dentro => Vec3::from(capsula().ojo),
            _ => OJO_DE_ELLA,
        }
    }
}

fn hizo(p: &Partida, id: &str) -> bool {
    p.mundo.hechos.contains(id)
}

fn a_mano(p: &Partida, id: &str) -> bool {
    p.al_alcance().contains(&id)
}

/// Lo que falta por tapar la baliza: el aparato ya la busca.
fn la_buscan(p: &Partida) -> bool {
    a_mano(p, "la_lupa")
}

/// La serie que se está mandando por la matriz, si toca alguna.
fn serie_en_curso(p: &Partida) -> Option<&'static str> {
    ["mostro_uno_dos_tres", "mostro_los_primos"]
        .into_iter()
        .find(|id| a_mano(p, id))
}

fn toca_esperar(p: &Partida) -> bool {
    capsula().toca_esperar(p)
}

/// Si la cría corre entre las hileras y todavía no se la ha encontrado.
fn corre_la_cria(p: &Partida) -> bool {
    a_mano(p, &capsula().cria.accion)
}

/// Si la cría espera delante de la imagen a que alguien la mire con ella.
fn ella_ante_la_imagen(p: &Partida) -> bool {
    capsula().vez(p).is_some()
}

/// Dónde está la cría, si se la ve.
fn donde_la_cria(p: &Partida, t: f32) -> Option<Vec3> {
    if corre_la_cria(p) {
        return Some(obs::por_donde_corre(t).into());
    }
    if ella_ante_la_imagen(p) {
        return Some(ANTE_LA_IMAGEN);
    }
    hizo(p, "la_cria_senala").then_some(JUNTO_AL_GRANDE)
}

/// La cría delante de la imagen, y al lado del árbol de la plataforma.
const ANTE_LA_IMAGEN: Vec3 = Vec3::new(-22.0, 12.0, -380.0);
const JUNTO_AL_GRANDE: Vec3 = Vec3::new(-24.0, 6.0, -150.0);

/// Un punto de la imagen que mira ella, con las luces de 0 a 1.
fn en_su_imagen(uv: (f32, f32), z: f32) -> Vec3 {
    IMAGEN_DE_ELLA
        + Vec3::new(
            (uv.0 - 0.5) * IMAGEN_DE_ELLA_TAM.x,
            (uv.1 - 0.5) * IMAGEN_DE_ELLA_TAM.y,
            z,
        )
}

fn donde_la_luz(v: &Vez, i: usize, t: f32) -> Vec3 {
    let l = &v.luces[i];
    let (dx, dy) = l.brilla.deriva(t, i);
    en_su_imagen((l.en.0 + dx, l.en.1 + dy), 0.05)
}

/// Todo a lo que se puede apuntar ahora, con su sitio y su radio en grados.
fn a_la_vista(p: &Partida, c: &Cabina) -> Vec<(Delante, Vec3, f32)> {
    match c.sitio {
        Sitio::LaMeseta => Vec::new(),
        Sitio::LaImagen => capsula()
            .vez(p)
            .map(|v| {
                (0..v.luces.len())
                    .map(|i| (Delante::Luz(i), donde_la_luz(v, i, c.t), RADIO_DE_UNA_LUZ))
                    .collect()
            })
            .unwrap_or_default(),
        Sitio::Dentro => {
            let mut v: Vec<_> = capsula()
                .cosas
                .iter()
                .enumerate()
                .filter(|(_, cosa)| cosa.id != "pantalla" || hay_imagen(p))
                .map(|(i, cosa)| (Delante::Cosa(i), Vec3::from(cosa.en), cosa.radio))
                .collect();
            if let Some(d) = donde_la_cria(p, c.t) {
                if corre_la_cria(p) {
                    v.push((Delante::Cria, d + Vec3::Y * 16.0, 5.0));
                } else if ella_ante_la_imagen(p) {
                    v.push((Delante::ConElla, d + Vec3::Y * 16.0, 4.5));
                }
            }
            v
        }
    }
}

/// La imagen sale en la pared cuando ya se han recompuesto los mensajes.
fn hay_imagen(p: &Partida) -> bool {
    hizo(p, "mensajes_desordenados")
}

/// Lo que hace la E sobre lo que hay delante: la acción del guion y cómo
/// se dice.
fn que_hacer(p: &Partida, c: &Cabina) -> Option<(&'static str, &'static str)> {
    match c.delante? {
        Delante::Cosa(i) => {
            let cosa = &capsula().cosas[i];
            capsula()
                .accion(p, cosa)
                .map(|a| (a.id.as_str(), a.hacer.as_str()))
        }
        Delante::Cria => None,
        Delante::ConElla => Some(("", &capsula().cria.con_ella)),
        Delante::Luz(_) => capsula()
            .vez(p)
            .filter(|v| !v.quieta)
            .map(|v| (v.accion.as_str(), v.hacer.as_str())),
    }
}

// --- las hojas de los mensajes -------------------------------------------------

pub(crate) fn cuantos(p: &Partida) -> usize {
    capsula().sueltos(p).len()
}

/// A la izquierda, el cordel con lo ya atado y sus huecos; a la derecha,
/// lo suelto y lo que se lee del que se señala.
pub(crate) fn paginas(p: &Partida, paneles: &Paneles, cabina: &Cabina) -> (String, String) {
    let c = capsula();
    let hilo = c.hilo(p);
    let mut izquierda = String::from("Lo que trajo la baliza\n\n");
    if hilo.is_empty() {
        izquierda += "El cordel está vacío.\nLlegaron rotos y revueltos.\n\nPara atarlos en orden: el nudo que cuentan, quién habla, y qué tuvo que pasar antes.";
    }
    for m in &hilo {
        izquierda += &match m {
            Some(m) => format!("o  {}\n", m.senas),
            None => "      aquí falta algo\n".to_owned(),
        };
    }
    let sueltos = c.sueltos(p);
    let mut derecha = String::from("Sin atar\n");
    let Some(elegido) = sueltos.get(paneles.cursor().min(sueltos.len().saturating_sub(1))) else {
        derecha += "\nNo queda ninguno suelto.\nLa baliza sigue escuchando.";
        return (izquierda, derecha);
    };
    for m in &sueltos {
        let marca = if m.id == elegido.id { "»" } else { "·" };
        derecha += &format!("{marca} {}\n", m.senas);
    }
    derecha += &format!("\n{}\n\n", elegido.roto);
    derecha += &if cabina.aviso.is_empty() {
        let cuesta = if a_mano(p, &elegido.id) {
            c.coste(p, &elegido.id)
        } else {
            0
        };
        // Lo que cuesta leerlo se dice sin decir si encaja.
        if cuesta > 0 || !a_mano(p, &elegido.id) {
            "¿Va éste ahora? Pensarlo no cuesta. Leerlo entero, semanas de abajo.".to_owned()
        } else {
            "¿Va éste ahora?".to_owned()
        }
    } else {
        cabina.aviso.clone()
    };
    (izquierda, derecha)
}

// --- lo que pasa ---------------------------------------------------------------

fn sonar(commands: &mut Commands, assets: &AssetServer, volumen: f32, archivo: &str, db: f32) {
    if volumen > 0.0 {
        commands.spawn((
            AudioPlayer::<AudioSource>(assets.load(format!("sonido/{archivo}.ogg"))),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(10f32.powf(db / 20.0) * volumen)),
        ));
    }
}

/// Entra en la cápsula cuando el círculo es este y sale cuando deja de serlo.
fn entrar_y_salir(
    vista: Res<Vista>,
    mapa: Res<MapaDelValle>,
    mut juego: ResMut<Juego>,
    mut paneles: ResMut<Paneles>,
    mut bitacora: ResMut<Bitacora>,
    mut dialogo: ResMut<Dialogo>,
    mut perfil: ResMut<Perfil>,
    mut cabina: ResMut<Cabina>,
) {
    let toca = *vista == Vista::Valle && capsula().toca(&juego.partida);
    if cabina.activa != toca {
        let creada = cabina.creada;
        *cabina = Cabina {
            activa: toca,
            creada,
            abre: ABRE,
            mirada: Mirada {
                giro: 0.0,
                alza: 0.05,
            },
            ..default()
        };
        perfil.en_capsula = toca;
        if toca && let Some(ya) = crate::valle::parametro("mirado") {
            dar_por_mirado(&mut juego.partida, &ya);
        }
    }
    if !toca || paneles.a_pantalla_limpia() {
        return;
    }
    // Quien está dentro está en la zona de lo que mira, no en la del mapa.
    let zona = cabina.sitio.zona();
    if juego.partida.mundo.zona.as_deref() != Some(zona) {
        let sucesos = juego.partida.mover_a(Some(zona));
        cabina.se_levantan |= sucesos
            .iter()
            .any(|s| matches!(s, Suceso::Escena { escena } if escena == "doce_segundos"));
        crate::valle::contar(
            &juego.partida,
            &mapa.0,
            sucesos,
            &mut bitacora,
            &mut dialogo,
            Some(&mut paneles),
        );
    }
}

/// Para probar: `?mirado=a,b,c` da por hechas esas acciones, en orden.
fn dar_por_mirado(p: &mut Partida, ids: &str) {
    p.mover_a(Some("capsula"));
    p.mundo.quieto_segundos = QUIETUD_S;
    for id in ids.split(',') {
        let zona = p
            .guion
            .descubrimientos
            .iter()
            .find(|d| d.id == id)
            .map(|d| d.zona.clone());
        if let Some(zona) = zona {
            p.mover_a(Some(&zona));
            p.explorar(id);
        }
    }
}

/// Todo lo que hace falta para cumplir una acción del guion y contarla.
struct Hacer<'a> {
    mapa: &'a MapaDelValle,
    juego: &'a mut Juego,
    bitacora: &'a mut Bitacora,
    dialogo: &'a mut Dialogo,
    paneles: &'a mut Paneles,
}

impl Hacer<'_> {
    fn hacer(&mut self, id: &str) {
        let sucesos = self.juego.partida.explorar(id);
        self.contar(id, sucesos);
    }

    fn contar(&mut self, id: &str, sucesos: Vec<Suceso>) {
        if sucesos.is_empty() {
            return;
        }
        let que = self
            .juego
            .partida
            .guion
            .descubrimientos
            .iter()
            .find(|d| d.id == id)
            .map(|d| d.que.clone())
            .unwrap_or_default();
        self.dialogo.decir("", &que);
        crate::valle::contar(
            &self.juego.partida,
            &self.mapa.0,
            sucesos,
            self.bitacora,
            self.dialogo,
            Some(self.paneles),
        );
    }
}

/// Con los mensajes delante, F (o E) ata el que se señala.
fn atar_mensajes(
    mut commands: Commands,
    assets: Res<AssetServer>,
    volumen: Res<crate::sonido::Volumen>,
    pulsadas: Res<crate::teclas::Pulsadas>,
    mapa: Res<MapaDelValle>,
    mut juego: ResMut<Juego>,
    mut bitacora: ResMut<Bitacora>,
    mut dialogo: ResMut<Dialogo>,
    mut paneles: ResMut<Paneles>,
    mut cabina: ResMut<Cabina>,
    mut abierta: Local<bool>,
) {
    let esta = cabina.activa && paneles.cuaderno && paneles.hoja() == HOJA;
    let recien = esta && !std::mem::replace(&mut *abierta, esta);
    if !esta {
        return;
    }
    if recien {
        cabina.aviso.clear();
        return;
    }
    if pulsadas.alguna(&[
        KeyCode::KeyW,
        KeyCode::KeyS,
        KeyCode::ArrowUp,
        KeyCode::ArrowDown,
    ]) {
        cabina.aviso.clear();
    }
    if !pulsadas.alguna(&[crate::valle::TECLA_DE_HACER, KeyCode::KeyE]) {
        return;
    }
    let sueltos = capsula().sueltos(&juego.partida);
    let Some(id) = sueltos
        .get(paneles.cursor().min(sueltos.len().saturating_sub(1)))
        .map(|m| m.id.as_str())
    else {
        return;
    };
    match capsula().colocar(&mut juego.partida, id) {
        Colocado::Encaja(sucesos) => {
            sonar(&mut commands, &assets, volumen.cuanto(), "nudo", -6.0);
            cabina.aviso.clear();
            cabina.leyendo = true;
            paneles.cuaderno = false;
            paneles.poner_cursor(0);
            // El mensaje entero se lee en el cuadro de siempre.
            let entero = juego
                .partida
                .guion
                .descubrimientos
                .iter()
                .find(|d| d.id == id)
                .and_then(|d| d.da_ficha.clone())
                .and_then(|f| juego.partida.guion.fichas.iter().find(|x| x.id == f))
                .map(|f| f.texto.clone());
            let mut h = Hacer {
                mapa: &mapa,
                juego: &mut juego,
                bitacora: &mut bitacora,
                dialogo: &mut dialogo,
                paneles: &mut paneles,
            };
            let antes = h.dialogo.cola.len();
            h.contar(id, sucesos);
            if let Some(texto) = entero {
                h.dialogo.cola.insert(antes + 1, (String::new(), texto));
            }
        }
        Colocado::Falta(piensa) => {
            sonar(&mut commands, &assets, volumen.cuanto(), "no_encaja", -9.0);
            cabina.aviso = piensa;
        }
    }
}

/// Las teclas que mueven la mirada, como un vector (derecha y arriba).
fn empuje(teclado: &ButtonInput<KeyCode>) -> Vec2 {
    let eje = |mas: [KeyCode; 2], menos: [KeyCode; 2]| {
        f32::from(teclado.any_pressed(mas)) - f32::from(teclado.any_pressed(menos))
    };
    Vec2::new(
        eje(
            [KeyCode::KeyD, KeyCode::ArrowRight],
            [KeyCode::KeyA, KeyCode::ArrowLeft],
        ),
        eje(
            [KeyCode::KeyW, KeyCode::ArrowUp],
            [KeyCode::KeyS, KeyCode::ArrowDown],
        ),
    )
    .normalize_or_zero()
}

/// La mirada que cae en un punto de la ventana (de -1 a 1, y hacia arriba).
fn mirada_en(c: &Cabina, punto: Vec2, proporcion: f32) -> Mirada {
    let alto = (c.abre.to_radians() / 2.0).tan();
    let d = giro_de(c.mirada)
        * Vec3::new(punto.x * alto * proporcion, punto.y * alto, -1.0).normalize();
    Mirada::hacia((0.0, 0.0, 0.0), d.into())
}

fn giro_de(m: Mirada) -> Quat {
    Quat::from_rotation_y(-m.giro) * Quat::from_rotation_x(m.alza)
}

/// La cabeza: gira con las teclas o arrastrando, y se posa sola sobre lo
/// que tiene cerca del centro. Devuelve si se pulsó lo que ya se miraba.
fn mover_la_cabeza(
    c: &mut Cabina,
    empuje: Vec2,
    raton: &ButtonInput<MouseButton>,
    ventana: &Window,
    vistas: &[(Delante, Mirada, f32)],
    dt: f32,
) -> bool {
    let mut pulsado = false;
    let sobre = |m: Mirada| {
        let rs: Vec<_> = vistas.iter().map(|(_, a, r)| (*a, *r)).collect();
        obs::apuntada(m, &rs)
    };
    let proporcion = ventana.width() / ventana.height().max(1.0);
    match (ventana.cursor_position(), raton.pressed(MouseButton::Left)) {
        (Some(p), true) => {
            let (antes, camino) = c.arrastre.unwrap_or((p, 0.0));
            let d = p - antes;
            c.arrastre = Some((p, camino + d.length()));
            let por_px = c.abre.to_radians() / ventana.height().max(1.0);
            c.mirada.giro -= d.x * por_px;
            c.mirada.alza += d.y * por_px;
            if d.length() > 1.0 {
                c.va_a = None;
            }
        }
        (Some(p), false) => {
            // Soltar sin haber arrastrado es señalar.
            if let Some((_, camino)) = c.arrastre.take()
                && camino < 6.0
            {
                let n = Vec2::new(
                    p.x / ventana.width() * 2.0 - 1.0,
                    1.0 - p.y / ventana.height() * 2.0,
                );
                let hacia = mirada_en(c, n, proporcion);
                let cual = sobre(hacia);
                if cual.is_some() && cual == sobre(c.mirada) {
                    pulsado = true;
                } else {
                    c.va_a = Some((cual.map_or(hacia, |i| vistas[i].1), 7.0));
                }
            }
        }
        _ => c.arrastre = None,
    }
    if empuje != Vec2::ZERO {
        c.va_a = None;
        let freno = if c.delante.is_some() { FRENO } else { 1.0 };
        c.mirada.giro += empuje.x * GIRA * freno * dt;
        c.mirada.alza += empuje.y * GIRA * 0.8 * freno * dt;
    } else if let Some((meta, prisa)) = c.va_a {
        let k = (dt * prisa).min(1.0);
        c.mirada.giro += (meta.giro - c.mirada.giro) * k;
        c.mirada.alza += (meta.alza - c.mirada.alza) * k;
        if c.mirada.aparta(meta) < 0.01 {
            c.va_a = None;
        }
    } else if c.arrastre.is_none()
        && c.respuesta.is_none()
        && let Some(i) = sobre(c.mirada)
        && vistas[i].0 != Delante::Cria
    {
        let k = (dt * 3.0).min(1.0);
        c.mirada.giro += (vistas[i].1.giro - c.mirada.giro) * k;
        c.mirada.alza += (vistas[i].1.alza - c.mirada.alza) * k;
    }
    c.mirada = c.mirada.a_raya();
    c.delante = sobre(c.mirada).map(|i| vistas[i].0);
    pulsado
}

fn mirar(
    mut commands: Commands,
    assets: Res<AssetServer>,
    (volumen, time, pausa, movimiento): (
        Res<crate::sonido::Volumen>,
        Res<Time>,
        Res<Pausa>,
        Res<Movimiento>,
    ),
    teclado: Res<ButtonInput<KeyCode>>,
    raton: Res<ButtonInput<MouseButton>>,
    pulsadas: Res<crate::teclas::Pulsadas>,
    ventana: Query<&Window, With<PrimaryWindow>>,
    mapa: Res<MapaDelValle>,
    mut juego: ResMut<Juego>,
    mut bitacora: ResMut<Bitacora>,
    mut dialogo: ResMut<Dialogo>,
    mut paneles: ResMut<Paneles>,
    mut cabina: ResMut<Cabina>,
) {
    if !cabina.activa || pausa.abierta {
        return;
    }
    let c = &mut *cabina;
    let dt = time.delta_secs().min(0.1);
    c.t += dt;
    c.tapada += dt;
    if let Some((_, hace)) = &mut c.piensa {
        *hace += dt;
        if *hace > PIENSA_S {
            c.piensa = None;
        }
    }
    let hay_dialogo = !dialogo.vacio();
    let habia_dialogo = std::mem::replace(&mut c.habia_dialogo, hay_dialogo);
    if paneles.a_pantalla_limpia() || paneles.cuaderno {
        c.quieto = 0.0;
        return;
    }
    // El papel en blanco entre un sitio y otro.
    if let Some((t, a)) = c.cambio {
        let nuevo = t + dt;
        if t < VELO_S && nuevo >= VELO_S {
            c.sitio = a;
            c.delante = None;
            c.va_a = None;
            c.quieto = 0.0;
            c.piensa = None;
            c.mirada = match a {
                Sitio::Dentro => Mirada {
                    giro: -0.1,
                    alza: 0.05,
                },
                Sitio::LaMeseta => Mirada {
                    giro: 0.0,
                    alza: 0.02,
                },
                Sitio::LaImagen => Mirada {
                    giro: 0.0,
                    alza: 0.17,
                },
            };
        }
        c.cambio = (nuevo < VELO_S * 2.0).then_some((nuevo, a));
        return;
    }
    let la_cuentan = dialogo
        .cola
        .first()
        .is_none_or(|(_, texto)| texto.contains(" ola "));
    if c.se_levantan && la_cuentan {
        c.se_levantan = false;
        c.ola = Some(0.0);
    }
    // Mientras habla alguien de allí, se ve desde la cría.
    c.alli = if c.sitio == Sitio::Dentro {
        0.0
    } else {
        c.alli + dt
    };
    // Lo que se cuenta sin voz va con quien habla después.
    let habla_alguien_de_alli = dialogo
        .cola
        .iter()
        .find(|(quien, _)| !quien.is_empty())
        .map_or(hay_dialogo && c.sitio == Sitio::LaMeseta, |(quien, _)| {
            DE_ALLI.contains(&quien.as_str())
        });
    match c.sitio {
        Sitio::Dentro if habla_alguien_de_alli => c.ir_a(Sitio::LaMeseta),
        Sitio::LaMeseta if !habla_alguien_de_alli && c.alli > ALLI_S => c.ir_a(Sitio::Dentro),
        _ => {}
    }
    // La cabeza se mueve también mientras se lee: mirar alrededor es gratis.
    let ojo = c.ojo();
    let vistas: Vec<_> = a_la_vista(&juego.partida, c)
        .into_iter()
        .map(|(d, punto, r)| (d, Mirada::hacia(ojo.into(), punto.into()), r))
        .collect();
    let empuje = empuje(&teclado);
    let antes = c.delante;
    let desde = c.mirada;
    let pulsado = ventana
        .single()
        .is_ok_and(|v| mover_la_cabeza(c, empuje, &raton, v, &vistas, dt));
    c.ha_mirado |= desde != c.mirada;
    if antes != c.delante {
        c.seguro = false;
        if c.delante.is_some() {
            c.piensa = None;
        }
    }
    c.lupa.pasa(if la_buscan(&juego.partida) || c.lupa.lista() {
        dt
    } else {
        0.0
    });
    if hay_dialogo || habia_dialogo {
        c.quieto = 0.0;
        return;
    }
    c.senalada = None;

    let mut h = Hacer {
        mapa: &mapa,
        juego: &mut juego,
        bitacora: &mut bitacora,
        dialogo: &mut dialogo,
        paneles: &mut paneles,
    };
    let suena = volumen.cuanto();

    // Lo que ocurre solo, al acabar de leer.
    let p = &h.juego.partida;
    match c.sitio {
        Sitio::LaImagen if !ella_ante_la_imagen(p) => {
            c.ir_a(Sitio::Dentro);
            return;
        }
        Sitio::Dentro if c.leyendo && !capsula().sueltos(p).is_empty() => {
            // Si se cierra a mano, ya no vuelve sola.
            c.leyendo = false;
            h.paneles.abrir_por(HOJA);
            return;
        }
        _ => c.leyendo = false,
    }

    // La respuesta: se ve entera antes de contarla.
    if let Some(t) = c.respuesta {
        let antes = t;
        let t = t + dt;
        c.respuesta = Some(t);
        if antes < 0.0 && t >= 0.0 {
            sonar(&mut commands, &assets, suena, "vuelve_la_luz", -6.0);
        }
        if t >= RESPUESTA_S {
            c.respuesta = None;
            h.juego.partida.mundo.quieto_segundos = QUIETUD_S;
            h.hacer("tres_destellos");
        }
        return;
    }

    // Seguir a la cría no se pulsa: basta con no perderla.
    if corre_la_cria(p) {
        c.siguiendo = obs::seguir(c.siguiendo, c.delante == Some(Delante::Cria), dt);
        if c.siguiendo >= capsula().cria.segundos {
            c.siguiendo = 0.0;
            sonar(&mut commands, &assets, suena, "ficha", -8.0);
            h.hacer(&capsula().cria.accion);
            return;
        }
    }

    let actua =
        pulsado || pulsadas.alguna(&[KeyCode::KeyE, KeyCode::KeyF, KeyCode::Space, KeyCode::Enter]);
    if actua {
        c.quieto = 0.0;
        c.piensa = None;
    }

    if c.sitio == Sitio::LaImagen {
        if pulsadas.una(KeyCode::KeyQ) {
            c.ir_a(Sitio::Dentro);
            return;
        }
        let Some(v) = capsula().vez(&h.juego.partida) else {
            return;
        };
        let luz = match c.delante {
            Some(Delante::Luz(i)) => Some(i),
            _ => None,
        };
        let respira = luz.is_some_and(|i| v.luces[i].brilla == obs::Brilla::Respira);
        if v.quieta {
            // La tercera vez no se pulsa nada: el dedo en la estrella y quedarse.
            if respira && empuje == Vec2::ZERO && !actua {
                c.quieto += dt;
            } else {
                c.quieto = 0.0;
            }
            if c.quieto >= QUIETUD_S {
                c.quieto = 0.0;
                c.senalada = luz.map(|i| v.luces[i].en);
                h.juego.partida.mundo.quieto_segundos = QUIETUD_S;
                h.hacer(&v.accion);
            } else if actua && let Some(i) = luz {
                c.pensar(if respira {
                    "Ya la toqué, y no vino nadie."
                } else {
                    capsula().no_es(v.luces[i].brilla)
                });
            }
            return;
        }
        if actua && let Some(i) = luz {
            if respira {
                sonar(&mut commands, &assets, suena, "boton", -8.0);
                c.senalada = Some(v.luces[i].en);
                h.hacer(&v.accion);
            } else {
                sonar(&mut commands, &assets, suena, "no_encaja", -14.0);
                c.pensar(capsula().no_es(v.luces[i].brilla));
            }
        }
        return;
    }

    // La serie de la matriz: los puntos se cierran solos al callar.
    if let Some(id) = serie_en_curso(&h.juego.partida) {
        match c.serie.pasa(dt, obs::serie_de(id)) {
            Some(Toque::Completa) => {
                c.serie = Serie::default();
                sonar(&mut commands, &assets, suena, "nudo", -8.0);
                h.hacer(id);
                return;
            }
            Some(Toque::NoEra(van)) => {
                sonar(&mut commands, &assets, suena, "no_encaja", -12.0);
                c.pensar(no_era(id, c.serie.puestos.len(), van));
            }
            Some(Toque::Grupo) => sonar(&mut commands, &assets, suena, "nota_1", -10.0),
            None => {}
        }
    }

    // Después de los primos, lo único que falta es no tocar nada.
    if toca_esperar(&h.juego.partida) {
        c.quieto += dt;
        if c.quieto >= QUIETUD_S {
            c.quieto = 0.0;
            c.respuesta = Some(-SACA_S);
            c.volverse(PLANO + Vec3::Y * 6.0, movimiento.reducido);
            sonar(&mut commands, &assets, suena, "ficha", -10.0);
            return;
        }
    }

    if !actua {
        return;
    }
    let Some((id, _)) = que_hacer(&h.juego.partida, c) else {
        match c.delante {
            Some(Delante::Cosa(i)) => c.pensar(callada(&h.juego.partida, i)),
            Some(Delante::Cria) => c.pensar("No se está quieta. Basta con no perderla de vista."),
            _ => {}
        }
        return;
    };
    match id {
        // Con ella: sin coste, es solo ponerse en su sitio.
        "" => c.ir_a(Sitio::LaImagen),
        "mensajes_desordenados" => {
            h.hacer(id);
            c.leyendo = true;
        }
        // El retorno no se aprieta sin querer.
        "volvio_en_el_proximo_paquete" if !c.seguro => {
            c.seguro = true;
            sonar(&mut commands, &assets, suena, "boton", -10.0);
            c.pensar("Si lo aprieto, vuelvo ahora, sin que nadie de aquí me haya visto. Otra vez E, y lo aprieto.");
        }
        "la_lupa" => {
            c.tapada = 0.0;
            sonar(&mut commands, &assets, suena, "boton", -8.0);
            let bien = c.lupa.tapar();
            if c.lupa.lista() {
                // Lo que se ve ahora está en la pared.
                c.volverse(IMAGEN - Vec3::Y * 30.0, movimiento.reducido);
                h.hacer(id);
            } else {
                c.pensar(if bien {
                    "Me vio parpadear estando encima. Ahora pasa más cerca."
                } else {
                    "Miraba a otro lado: se fue detrás de donde estaba. Taparla cuando pase por encima."
                });
            }
        }
        "mostro_uno_dos_tres" | "mostro_los_primos" => {
            // Con pocos cuadros por segundo caben dos toques en uno.
            let toques = pulsadas
                .todas()
                .iter()
                .filter(|t| {
                    [KeyCode::KeyE, KeyCode::KeyF, KeyCode::Space, KeyCode::Enter].contains(t)
                })
                .count()
                .max(1);
            for _ in 0..toques {
                c.serie.tocar();
            }
            sonar(&mut commands, &assets, suena, "boton", -6.0);
        }
        _ => {
            h.hacer(id);
        }
    }
}

/// Lo que se piensa cuando un grupo de puntos no era ese.
fn no_era(serie: &str, puestos: usize, van: u32) -> &'static str {
    match (serie, puestos, van) {
        ("mostro_uno_dos_tres", 0, _) => "La serie empieza por uno. Un punto, y callar un momento.",
        ("mostro_uno_dos_tres", 1, _) => "Después de uno van dos seguidos, y callar.",
        ("mostro_uno_dos_tres", ..) => "Ahora tres seguidos, y callar.",
        (_, 0, _) => "Ésta empieza por dos.",
        (_, 1, _) => "Después de dos, tres.",
        (_, 2, _) => "Cuatro se deja partir en dos y dos. El que sigue es cinco.",
        (_, _, 6 | 8 | 9) => "Ése se deja repartir en montones iguales. El que sigue no se deja.",
        _ => "Tiene que ser el siguiente a cinco que no se deja repartir en montones iguales.",
    }
}

/// Lo que se piensa al mirar una cosa a la que no hay nada que hacerle.
fn callada(p: &Partida, i: usize) -> &'static str {
    let cosa = &capsula().cosas[i];
    match cosa.id.as_str() {
        "consola" if capsula().hay_mensajes(p) && !capsula().sueltos(p).is_empty() => "",
        "pantalla" if hizo(p, "la_lupa") => {
            "Soy yo, del tamaño de una ventana. Como me veo siempre."
        }
        "matriz" if hizo(p, "tres_destellos") => {
            "Antes de mandar nada más quiero entender esto. En el cuaderno: quién me vio, quién lo enseñó, qué contestaron."
        }
        _ => &cosa.callada,
    }
}

/// La consola con mensajes sin atar abre la hoja. Va aparte de `mirar`
/// porque no es una acción del guion.
fn abrir_los_mensajes(
    pulsadas: Res<crate::teclas::Pulsadas>,
    juego: Res<Juego>,
    dialogo: Res<Dialogo>,
    mut paneles: ResMut<Paneles>,
    mut cabina: ResMut<Cabina>,
) {
    if !cabina.activa
        || cabina.habia_dialogo
        || cabina.cambio.is_some()
        || cabina.respuesta.is_some()
        || paneles.cuaderno
        || paneles.a_pantalla_limpia()
        || !dialogo.vacio()
        || !pulsadas.alguna(&[KeyCode::KeyE, KeyCode::KeyF, KeyCode::Space])
        || !consola_con_mensajes(&juego.partida, &cabina)
    {
        return;
    }
    cabina.piensa = None;
    paneles.abrir_por(HOJA);
}

fn consola_con_mensajes(p: &Partida, c: &Cabina) -> bool {
    matches!(c.delante, Some(Delante::Cosa(i)) if capsula().cosas[i].id == "consola")
        && que_hacer(p, c).is_none()
        && capsula().hay_mensajes(p)
        && !capsula().sueltos(p).is_empty()
}

// --- lo que se ve ----------------------------------------------------------------

#[derive(Component)]
struct CamaraDeLaCapsula;
/// La raíz de todo lo de dentro y de fuera; se esconde fuera del círculo.
#[derive(Component)]
struct Escena;
#[derive(Component)]
struct Vestida;
/// Un tronco (o una banda, que va con su tronco): dónde pisa y su sitio.
#[derive(Component)]
struct DelTronco {
    pie: Vec3,
    sitio: Vec3,
}
/// Lo que el juego mueve o enciende.
#[derive(Component, Clone, Copy, PartialEq)]
enum Parte {
    Cria,
    Lindero,
    LuzDeLaAbertura,
    Imagen,
    Estrella,
    Yo,
    Aparato,
    LuzDeRespuesta,
    Plano,
    LamparaDeLaBaliza,
    HaloDeLaBaliza,
    Punto(u8, u8),
    /// Alguien de abajo en la imagen: dónde y con qué prisa.
    Alguien(u8, bool),
    LuzDeElla(u8),
    ImagenDeElla,
    Meseta,
    EstrellaDeLaMeseta,
    /// Un piloto de la consola, y su resplandor.
    Piloto(usize),
    HaloDePiloto(usize),
    /// Un renglón de la pantalla, que se escribe solo.
    Renglon(usize),
    Cursor,
    Segundero,
    /// El árbol de la plataforma: no se mueve, pero respira.
    SerOscuro,
}

/// Los pilotos de la consola, de izquierda a derecha.
const PILOTOS: [([f32; 3], Ritmo); 6] = [
    ([0.56, 0.86, 0.42], Ritmo::Fijo),
    ([0.56, 0.86, 0.42], Ritmo::Late(5.3)),
    ([1.0, 0.78, 0.32], Ritmo::Late(3.1)),
    ([1.0, 0.78, 0.32], Ritmo::Titubea),
    ([0.62, 0.84, 1.0], Ritmo::Late(7.9)),
    ([0.96, 0.40, 0.28], Ritmo::Destello(4.7)),
];
/// Lo que alumbra un piloto apagado.
const PILOTO_APAGADO: f32 = 0.42;

/// Los renglones de la pantalla: lo que mide cada uno.
const RENGLONES: [f32; 4] = [0.36, 0.28, 0.40, 0.18];
/// Lo que tarda en escribirse uno, y la vuelta entera de la pantalla.
const ESCRIBE_S: f32 = 1.8;
const PANTALLA_S: f32 = 15.0;

/// Cuánto lleva escrito el renglón `i`, de 0 a 1. La pantalla se llena, se
/// queda un rato para leerse y se vacía de arriba abajo.
fn escrito(i: usize, t: f32) -> f32 {
    let t = t.rem_euclid(PANTALLA_S);
    let llega = (t / ESCRIBE_S - i as f32).clamp(0.0, 1.0);
    let se_va = ((t - PANTALLA_S + 1.2) / 0.3 - i as f32).clamp(0.0, 1.0);
    llega * (1.0 - se_va)
}

/// Lo que se ensancha un tronco al respirar: poco más que nada.
fn respira(t: f32, x: f32) -> f32 {
    1.0 + 0.011 * (t * TAU / 6.5 + x * 0.37).sin()
}

#[derive(Resource)]
struct Pinturas {
    apagada: Handle<StandardMaterial>,
    tenue: Handle<StandardMaterial>,
    encendida: Handle<StandardMaterial>,
}

/// Una banda va con el tronco que rodea.
fn es_de_un_tronco(nombre: &str) -> bool {
    nombre.starts_with("tronco_") || nombre.starts_with("banda_")
}

/// El tronco que taparía la abertura no se pone.
fn estorba(sitio: Vec3) -> bool {
    (sitio.x - 131.0).abs() < 4.0 && (sitio.z + 401.0).abs() < 4.0
}

const PIEZAS_DE_ARTE: [&str; 6] = [
    "casco", "portilla", "asiento", "mandos", "meseta", "fuera_c3",
];

/// Un árbol de ellos, con sus dos ramas y sus bandas: el grado en que se
/// les ve en este círculo.
struct Arbol {
    alto: f32,
    grueso: f32,
    bandas: &'static [(f32, [f32; 3])],
}

fn crear(
    mut commands: Commands,
    mut cabina: ResMut<Cabina>,
    assets: Res<AssetServer>,
    piezas: Res<Piezas>,
    mut mallas: ResMut<Assets<Mesh>>,
    mut planos: ResMut<Assets<StandardMaterial>>,
    mut manchas: ResMut<Assets<MaterialDeMancha>>,
) {
    if !cabina.activa || cabina.creada {
        return;
    }
    cabina.creada = true;
    let capa = RenderLayers::layer(CAPA);
    commands.spawn((
        Camera3d::default(),
        Camera {
            // Debajo de todo: el globo y el cuaderno se pintan encima.
            order: -2,
            is_active: false,
            clear_color: ClearColorConfig::Custom(Color::srgb(0.96, 0.93, 0.87)),
            ..default()
        },
        Projection::from(PerspectiveProjection {
            fov: ABRE.to_radians(),
            near: 0.05,
            far: 1500.0,
            ..default()
        }),
        bevy::core_pipeline::tonemapping::Tonemapping::None,
        capa.clone(),
        CamaraDeLaCapsula,
    ));

    let mut liso = |color: Color, imagen: Option<Handle<Image>>, mezcla: bool| {
        planos.add(StandardMaterial {
            base_color: color,
            base_color_texture: imagen,
            unlit: true,
            alpha_mode: if mezcla {
                AlphaMode::Blend
            } else {
                AlphaMode::Opaque
            },
            cull_mode: None,
            ..default()
        })
    };
    let arte = |n: &str| assets.load(format!("arte/3d/camaras/capsula/{n}.png"));
    let brillo: Handle<Image> = arte("brillo");
    let llanura: Handle<Image> = arte("llanura");
    let pared: Handle<Image> = arte("pared");
    let apagada = liso(Color::srgb(0.42, 0.36, 0.31), None, false);
    let tenue = liso(Color::srgb(0.64, 0.55, 0.42), None, false);
    let encendida = liso(Color::srgb(1.0, 0.94, 0.70), None, false);
    let pergamino = liso(Color::srgb(0.95, 0.90, 0.78), None, false);
    let tinta = liso(Color::srgb(0.45, 0.33, 0.25), None, false);
    let de_pared = liso(Color::WHITE, Some(pared), false);
    // Proyectada en una sala a media luz: gris, para que lo que brilla brille.
    let de_llanura = liso(Color::srgb(0.66, 0.64, 0.67), Some(llanura), true);
    let luz_abertura = liso(Color::srgb(1.0, 0.96, 0.82), None, false);
    let halo =
        |liso: &mut dyn FnMut(Color, Option<Handle<Image>>, bool) -> Handle<StandardMaterial>,
         color: Color| liso(color, Some(brillo.clone()), true);
    let calido = Color::srgb(1.0, 0.90, 0.60);
    let halo_baliza = halo(&mut liso, calido);
    let halo_estrella = halo(&mut liso, calido);
    let halo_respuesta = halo(&mut liso, Color::srgb(1.0, 0.98, 0.90));
    let halos_de_ella: Vec<_> = (0..6).map(|_| halo(&mut liso, calido)).collect();
    // Cada piloto con lo suyo: los demás no se apagan con él.
    let pilotos: Vec<_> = PILOTOS
        .iter()
        .map(|([r, g, b], _)| {
            let color = Color::srgb(*r, *g, *b);
            (liso(color, None, false), halo(&mut liso, color))
        })
        .collect();
    // Un cuadro que crece desde su lado izquierdo, como lo que se escribe.
    let renglon = mallas.add(Mesh::from(Rectangle::new(1.0, 1.0)).translated_by(Vec3::X * 0.5));
    let polvo = liso(Color::srgba(0.30, 0.24, 0.20, 0.8), None, true);
    let vidrio = liso(Color::srgba(1.0, 0.98, 0.88, 0.5), None, true);
    let circulo_de_luz = liso(Color::srgb(0.90, 0.83, 0.68), None, false);
    // El narrador de frente: el mismo dibujo de siempre, primera celda de
    // la segunda fila de su hoja de andar.
    let yo = {
        let m = liso(
            Color::WHITE,
            Some(assets.load("arte/valle/narrador_perfil/narrador_andar_200x300.png")),
            true,
        );
        if let Some(mut m) = planos.get_mut(&m) {
            m.uv_transform = Affine2::from_scale_angle_translation(
                Vec2::new(1.0 / 9.0, 1.0 / 5.0),
                0.0,
                Vec2::new(0.0, 1.0 / 5.0),
            );
        }
        m
    };
    // Lo transparente se pinta de lejos a cerca por su centro: la imagen, tan
    // ancha, taparía las luces al mirarlas de frente. Va siempre primero.
    if let Some(mut m) = planos.get_mut(&de_llanura) {
        m.depth_bias = -200.0;
    }
    let papel = papel(&assets);
    let chapa = manchas.add(de_chapa(&papel));
    let madera = manchas.add(de_caja(Color::linear_rgb(0.34, 0.21, 0.11), &papel));
    let tela = manchas.add(de_caja(Color::linear_rgb(0.42, 0.40, 0.30), &papel));
    // Más oscura que el casco, para que no se pierda contra él.
    let caja_de_hierro = manchas.add(de_caja(Color::linear_rgb(0.13, 0.15, 0.17), &papel));
    let mut mancha =
        |r: f32, g: f32, b: f32| manchas.add(en_mancha(Color::linear_rgb(r, g, b), &papel));
    let laton = mancha(0.60, 0.38, 0.12);
    let hierro = mancha(0.20, 0.235, 0.22);
    let rojo = mancha(0.48, 0.07, 0.05);
    let canto = mancha(0.46, 0.30, 0.17);
    let corteza = mancha(0.42, 0.31, 0.23);
    let corteza_clara = mancha(0.52, 0.40, 0.30);

    let caja = |m: &mut Assets<Mesh>, x: f32, y: f32, z: f32| m.add(Cuboid::new(x, y, z));
    let bola = mallas.add(Sphere::new(1.0).mesh().ico(3).unwrap());
    let cuadro = mallas.add(Rectangle::new(1.0, 1.0));
    let ojo = Vec3::from(capsula().ojo);
    let cosa = sitio_de;

    let mut bandas: Vec<Handle<MaterialDeMancha>> = Vec::new();
    let arbol = |padre: &mut ChildSpawnerCommands,
                 mallas: &mut Assets<Mesh>,
                 bandas: &mut Vec<Handle<MaterialDeMancha>>,
                 mancha: &mut dyn FnMut(f32, f32, f32) -> Handle<MaterialDeMancha>,
                 a: Arbol,
                 color: &Handle<MaterialDeMancha>| {
        let Arbol {
            alto,
            grueso,
            bandas: cuales,
        } = a;
        let tronco = mallas.add(ConicalFrustum {
            radius_top: grueso * 0.72,
            radius_bottom: grueso,
            height: alto,
        });
        padre.spawn((
            Mesh3d(tronco),
            MeshMaterial3d(color.clone()),
            Transform::from_xyz(0.0, alto / 2.0, 0.0),
            capa.clone(),
        ));
        for (lado, largo, abre) in [(-1.0f32, 0.42, 0.55f32), (1.0, 0.55, 0.28)] {
            let rama = mallas.add(ConicalFrustum {
                radius_top: grueso * 0.28,
                radius_bottom: grueso * 0.46,
                height: alto * largo,
            });
            let giro = Quat::from_rotation_z(-lado * abre);
            padre.spawn((
                Mesh3d(rama),
                MeshMaterial3d(color.clone()),
                Transform::from_translation(
                    Vec3::new(0.0, alto * 0.96, 0.0) + giro * Vec3::Y * alto * largo / 2.0,
                )
                .with_rotation(giro),
                capa.clone(),
            ));
        }
        for (altura, [r, g, b]) in cuales {
            let material = mancha(*r, *g, *b);
            bandas.push(material.clone());
            let radio = grueso * (1.0 - 0.28 * altura) * 1.06;
            padre.spawn((
                Mesh3d(mallas.add(Cylinder::new(radio, alto * 0.055))),
                MeshMaterial3d(material),
                Transform::from_xyz(0.0, alto * altura, 0.0),
                capa.clone(),
            ));
        }
    };

    commands
        .spawn((Transform::default(), Visibility::Hidden, Escena))
        .with_children(|escena| {
            for pieza in PIEZAS_DE_ARTE {
                escena.spawn(WorldAssetRoot(
                    assets.load(
                        GltfAssetLabel::Scene(0)
                            .from_asset(format!("arte/3d/camaras/capsula/capsula_{pieza}.glb")),
                    ),
                ));
            }
            // El marco en que va encajado el aro, que tapa lo que asomaría
            // entre él y el casco.
            escena.spawn((
                Mesh3d(mallas.add(Annulus::new(1.33, 2.1).mesh().resolution(64))),
                MeshMaterial3d(chapa),
                Transform::from_xyz(0.0, 1.9, -2.06),
                NotShadowCaster,
                capa.clone(),
            ));
            let mut pon =
                |malla: Handle<Mesh>, material: &Handle<MaterialDeMancha>, t: Transform| {
                    escena.spawn((
                        Mesh3d(malla),
                        MeshMaterial3d(material.clone()),
                        t,
                        NotShadowCaster,
                        capa.clone(),
                    ));
                };

            // La consola: su pantalla, inclinada hacia el asiento.
            let en = cosa("consola");
            let hacia = de_cara(en, ojo);
            pon(caja(&mut mallas, 0.62, 0.36, 0.05), &madera, hacia);
            // El reloj del padre, al lado del contador.
            let en = cosa("contador") + Vec3::new(-0.2, -0.05, 0.08);
            let hacia_reloj = de_cara(en, ojo);
            pon(
                mallas.add(Cylinder::new(0.075, 0.03)),
                &laton,
                hacia_reloj * Transform::from_rotation(Quat::from_rotation_x(FRAC_PI_2)),
            );
            // La baliza: una caja con su lámpara, en el marco de la portilla.
            let baliza = cosa("baliza");
            pon(
                caja(&mut mallas, 0.26, 0.2, 0.18),
                &caja_de_hierro,
                de_cara(baliza - Vec3::Y * 0.12, ojo),
            );
            pon(
                mallas.add(Cylinder::new(0.075, 0.05)),
                &laton,
                Transform::from_translation(baliza),
            );
            // La matriz, al otro lado. Las dos van sujetas a la consola.
            let matriz = de_cara(cosa("matriz"), ojo);
            pon(caja(&mut mallas, 0.6, 0.6, 0.05), &madera, matriz);
            let sujeta = |de: Vec3, a: Vec3| {
                let va = a - de;
                (
                    Cylinder::new(0.022, va.length()),
                    Transform::from_translation((de + a) / 2.0)
                        .with_rotation(Quat::from_rotation_arc(Vec3::Y, va.normalize())),
                )
            };
            for (de, a) in [
                (Vec3::new(-0.74, 0.8, -1.2), baliza - Vec3::Y * 0.2),
                (
                    Vec3::new(0.74, 0.8, -1.2),
                    matriz.transform_point(Vec3::new(-0.05, -0.2, -0.05)),
                ),
            ] {
                let (barra, t) = sujeta(de, a);
                pon(mallas.add(barra), &hierro, t);
            }
            // La repisa de las raciones.
            let en = cosa("raciones");
            let gira = Transform::from_translation(en).with_rotation(Quat::from_rotation_y(0.9));
            pon(
                caja(&mut mallas, 0.8, 0.04, 0.3),
                &madera,
                gira * Transform::from_xyz(0.0, -0.1, 0.0),
            );
            for (i, x) in [-0.24f32, 0.0, 0.24].into_iter().enumerate() {
                pon(
                    caja(&mut mallas, 0.18, 0.16, 0.16),
                    if i == 1 { &laton } else { &tela },
                    gira * Transform::from_xyz(x, 0.0, 0.0)
                        .with_rotation(Quat::from_rotation_y(0.15 * x.signum())),
                );
            }
            // Debajo del asiento: el cuaderno de batallas y el guerrero.
            let en = cosa("bajo_el_asiento");
            let gira = Transform::from_translation(en).with_rotation(Quat::from_rotation_y(0.4));
            pon(caja(&mut mallas, 0.34, 0.05, 0.25), &caja_de_hierro, gira);
            let echado = gira
                * Transform::from_xyz(0.02, 0.06, 0.0)
                    .with_rotation(Quat::from_rotation_z(FRAC_PI_2 - 0.15));
            pon(mallas.add(Capsule3d::new(0.026, 0.08)), &rojo, echado);
            pon(
                bola.clone(),
                &rojo,
                echado * Transform::from_xyz(0.0, 0.09, 0.0).with_scale(Vec3::splat(0.03)),
            );
            pon(
                mallas.add(Capsule3d::new(0.011, 0.07)),
                &rojo,
                echado
                    * Transform::from_xyz(-0.045, 0.03, 0.0)
                        .with_rotation(Quat::from_rotation_z(0.9)),
            );

            // Lo que no lleva sombra: pantallas, luces, la pared.
            let mut pinta =
                |material: &Handle<StandardMaterial>, malla: &Handle<Mesh>, t: Transform| {
                    escena
                        .spawn((
                            Mesh3d(malla.clone()),
                            MeshMaterial3d(material.clone()),
                            t,
                            NotShadowCaster,
                            capa.clone(),
                        ))
                        .id()
                };
            let sobre = |base: Transform, x: f32, y: f32, z: f32, sx: f32, sy: f32| {
                base * Transform::from_xyz(x, y, z).with_scale(Vec3::new(sx, sy, 1.0))
            };
            pinta(
                &pergamino,
                &cuadro,
                sobre(hacia, 0.0, 0.0, 0.03, 0.54, 0.28),
            );
            let esfera = mallas.add(Circle::new(0.062));
            pinta(
                &pergamino,
                &esfera,
                sobre(hacia_reloj, 0.0, 0.0, 0.018, 1.0, 1.0),
            );
            pinta(
                &tinta,
                &cuadro,
                sobre(hacia_reloj, 0.0, 0.018, 0.021, 0.007, 0.04),
            );
            pinta(
                &tinta,
                &cuadro,
                sobre(hacia_reloj, 0.012, 0.0, 0.021, 0.028, 0.007),
            );

            // La pared del fondo y lo que hay en ella.
            pinta(
                &de_pared,
                &cuadro,
                Transform::from_xyz(0.0, 250.0, -500.0).with_scale(Vec3::new(1500.0, 760.0, 1.0)),
            );
            let marco = Transform::from_translation(ABERTURA);
            pinta(
                &circulo_de_luz,
                &cuadro,
                sobre(marco, 0.0, 0.0, -1.0, 78.0, 168.0),
            );

            // El canto de la meseta, visto desde donde mira la cría.
            escena.spawn((
                Mesh3d(cuadro.clone()),
                MeshMaterial3d(canto),
                Transform::from_translation(ALLI + Vec3::new(0.0, -2.05, -6.0))
                    .with_scale(Vec3::new(26.0, 6.0, 1.0)),
                NotShadowCaster,
                capa.clone(),
                Parte::Meseta,
            ));
            let mut parte = |material: &Handle<StandardMaterial>,
                             malla: &Handle<Mesh>,
                             t: Transform,
                             p: Parte| {
                escena
                    .spawn((
                        Mesh3d(malla.clone()),
                        MeshMaterial3d(material.clone()),
                        t,
                        NotShadowCaster,
                        capa.clone(),
                        p,
                    ))
                    .id()
            };
            parte(
                &luz_abertura,
                &cuadro,
                sobre(marco, 0.0, 0.0, 0.0, 64.0, 154.0),
                Parte::LuzDeLaAbertura,
            );
            let imagen = Transform::from_translation(IMAGEN);
            parte(
                &de_llanura,
                &cuadro,
                sobre(imagen, 0.0, 0.0, 0.0, IMAGEN_TAM.x, IMAGEN_TAM.y),
                Parte::Imagen,
            );
            parte(&halo_estrella, &cuadro, imagen, Parte::Estrella);
            // Yo, en la imagen: la cubierta redonda y, detrás, quien está.
            let aro = mallas.add(Annulus::new(44.0, 48.5));
            parte(
                &circulo_de_luz,
                &aro,
                sobre(imagen, 0.0, 0.0, 1.5, 1.0, 1.0),
                Parte::Yo,
            );
            let disco = mallas.add(Circle::new(44.0));
            parte(
                &vidrio,
                &disco,
                sobre(imagen, 0.0, 0.0, 1.2, 1.0, 1.0),
                Parte::Yo,
            );
            parte(
                &yo,
                &cuadro,
                sobre(imagen, 0.0, -3.0, 1.8, 56.0, 84.0),
                Parte::Yo,
            );
            for i in 0..18 {
                parte(&polvo, &cuadro, imagen, Parte::Alguien(i, false));
            }
            parte(
                &halo_respuesta,
                &cuadro,
                {
                    // En un extremo, y por delante de él para que no lo corte.
                    let punta = PLANO + Vec3::Y * 9.0;
                    Transform::from_translation(punta + (ojo - punta).normalize() * 14.0)
                },
                Parte::LuzDeRespuesta,
            );

            // La consola, en marcha: lo que escribe, sus pilotos y, al lado,
            // el segundero del reloj.
            for (i, largo) in RENGLONES.into_iter().enumerate() {
                let y = 0.08 - i as f32 * 0.05;
                parte(
                    &tinta,
                    &renglon,
                    sobre(hacia, -0.22, y, 0.034, largo, 0.012),
                    Parte::Renglon(i),
                );
            }
            parte(
                &tinta,
                &cuadro,
                sobre(hacia, -0.22, 0.08, 0.034, 0.012, 0.022),
                Parte::Cursor,
            );
            for (i, (apagado, resplandor)) in pilotos.iter().enumerate() {
                let x = -0.25 + i as f32 * 0.046;
                parte(
                    apagado,
                    &bola,
                    hacia
                        * Transform::from_xyz(x, 0.16, 0.026)
                            .with_scale(Vec3::new(0.011, 0.011, 0.006)),
                    Parte::Piloto(i),
                );
                parte(
                    resplandor,
                    &cuadro,
                    sobre(hacia, x, 0.16, 0.036, 0.10, 0.10),
                    Parte::HaloDePiloto(i),
                );
            }
            parte(
                &tinta,
                &renglon,
                sobre(hacia_reloj, 0.0, 0.0, 0.023, 0.052, 0.003),
                Parte::Segundero,
            );

            // Las lámparas.
            let luz = baliza + Vec3::Y * 0.045;
            parte(
                &encendida,
                &bola,
                Transform::from_translation(luz).with_scale(Vec3::splat(0.055)),
                Parte::LamparaDeLaBaliza,
            );
            parte(
                &halo_baliza,
                &cuadro,
                de_cara(luz + (ojo - luz).normalize() * 0.08, ojo),
                Parte::HaloDeLaBaliza,
            );
            for fila in 0..7u8 {
                for columna in 0..7u8 {
                    let t = matriz
                        * Transform::from_xyz(
                            (columna as f32 - 3.0) * 0.074,
                            (3.0 - fila as f32) * 0.074,
                            0.03,
                        )
                        .with_scale(Vec3::splat(0.022));
                    parte(&apagada, &bola, t, Parte::Punto(fila, columna));
                }
            }

            // El otro sitio: la imagen, de cerca, como la ve ella.
            let alli = Transform::from_translation(IMAGEN_DE_ELLA);
            parte(
                &de_pared,
                &cuadro,
                Transform::from_translation(ALLI + Vec3::new(0.0, 4.0, -9.0))
                    .with_scale(Vec3::new(42.0, 20.0, 1.0)),
                Parte::ImagenDeElla,
            );
            parte(
                &de_llanura,
                &cuadro,
                sobre(
                    alli,
                    0.0,
                    0.0,
                    0.0,
                    IMAGEN_DE_ELLA_TAM.x,
                    IMAGEN_DE_ELLA_TAM.y,
                ),
                Parte::ImagenDeElla,
            );
            for i in 0..18 {
                parte(&polvo, &cuadro, alli, Parte::Alguien(i, true));
            }
            for (i, h) in halos_de_ella.iter().enumerate() {
                parte(h, &cuadro, alli, Parte::LuzDeElla(i as u8));
            }
            // Y la primera vez: la meseta, desde abajo: el canto, el filo que
            // le da la luz y, encima, una semilla que brilla.
            let filo = ALLI + Vec3::new(0.0, 0.98, -5.95);
            parte(
                &circulo_de_luz,
                &cuadro,
                Transform::from_translation(filo - Vec3::Y * 0.10)
                    .with_scale(Vec3::new(26.0, 0.14, 1.0)),
                Parte::Meseta,
            );
            parte(
                &apagada,
                &bola,
                Transform::from_translation(filo + Vec3::new(0.35, 0.05, -0.05))
                    .with_scale(Vec3::new(0.075, 0.085, 0.07)),
                Parte::Meseta,
            );
            parte(
                &halo_estrella,
                &cuadro,
                Transform::from_translation(filo + Vec3::new(0.35, 0.08, 0.05)),
                Parte::EstrellaDeLaMeseta,
            );

            // El aparato de aumento: un tubo de latón con su cristal.
            escena
                .spawn((Transform::default(), Visibility::Hidden, Parte::Aparato))
                .with_children(|a| {
                    let tubo = Quat::from_rotation_x(FRAC_PI_2);
                    a.spawn((
                        Mesh3d(mallas.add(Cylinder::new(15.0, 60.0))),
                        MeshMaterial3d(laton.clone()),
                        Transform::from_xyz(0.0, 0.0, -31.0).with_rotation(tubo),
                        capa.clone(),
                    ));
                    a.spawn((
                        Mesh3d(mallas.add(Torus::new(13.5, 18.0))),
                        MeshMaterial3d(hierro.clone()),
                        Transform::from_rotation(tubo),
                        capa.clone(),
                    ));
                    a.spawn((
                        Mesh3d(mallas.add(Circle::new(14.0))),
                        MeshMaterial3d(vidrio.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.0, 1.0),
                        capa.clone(),
                    ));
                });

            // Lo que saca para contestar: algo plano, con su extremidad.
            escena
                .spawn((
                    Transform::from_translation(PLANO),
                    Visibility::Hidden,
                    Parte::Plano,
                ))
                .with_children(|a| {
                    a.spawn((
                        Mesh3d(mallas.add(Cuboid::new(12.0, 24.0, 1.6))),
                        MeshMaterial3d(hierro.clone()),
                        Transform::default(),
                        capa.clone(),
                    ));
                    let hombro = SER_OSCURO + Vec3::new(4.0, 92.0, -4.0) - PLANO;
                    let mano = Vec3::new(-5.0, -8.0, -3.0);
                    let va = mano - hombro;
                    a.spawn((
                        Mesh3d(mallas.add(ConicalFrustum {
                            radius_top: 3.0,
                            radius_bottom: 5.6,
                            height: va.length(),
                        })),
                        MeshMaterial3d(corteza.clone()),
                        Transform::from_translation((hombro + mano) / 2.0)
                            .with_rotation(Quat::from_rotation_arc(Vec3::Y, va.normalize())),
                        capa.clone(),
                    ));
                });

            // El de la plataforma, la cría y el del lindero.
            escena
                .spawn((
                    Transform::from_translation(SER_OSCURO),
                    Visibility::Inherited,
                    Parte::SerOscuro,
                ))
                .with_children(|a| {
                    arbol(
                        a,
                        &mut mallas,
                        &mut bandas,
                        &mut mancha,
                        Arbol {
                            alto: 150.0,
                            grueso: 12.5,
                            bandas: &[
                                (0.40, [0.16, 0.19, 0.30]),
                                (0.50, [0.13, 0.15, 0.24]),
                                (0.60, [0.62, 0.42, 0.30]),
                            ],
                        },
                        &corteza,
                    );
                    // La extremidad que apoya en la meseta: el extremo queda
                    // detrás del borde, que suelto se leería como otra cosa.
                    let hombro = Vec3::new(4.0, 126.0, 6.0);
                    let codo = Vec3::new(26.0, 74.0, 36.0);
                    let apoyo = Vec3::new(45.0, 22.0, 96.0);
                    for (de, a_donde, gordo, fino) in
                        [(hombro, codo, 6.6, 5.4), (codo, apoyo, 5.4, 3.4)]
                    {
                        let va = a_donde - de;
                        a.spawn((
                            Mesh3d(mallas.add(ConicalFrustum {
                                radius_top: fino,
                                radius_bottom: gordo,
                                height: va.length(),
                            })),
                            MeshMaterial3d(corteza.clone()),
                            Transform::from_translation((de + a_donde) / 2.0)
                                .with_rotation(Quat::from_rotation_arc(Vec3::Y, va.normalize())),
                            capa.clone(),
                        ));
                    }
                    a.spawn((
                        Mesh3d(bola.clone()),
                        MeshMaterial3d(corteza.clone()),
                        Transform::from_translation(codo).with_scale(Vec3::splat(5.5)),
                        capa.clone(),
                    ));
                });
            escena
                .spawn((Transform::default(), Visibility::Hidden, Parte::Cria))
                .with_children(|a| {
                    arbol(
                        a,
                        &mut mallas,
                        &mut bandas,
                        &mut mancha,
                        Arbol {
                            alto: 40.0,
                            grueso: 4.6,
                            bandas: &[
                                (0.34, [0.40, 0.55, 0.70]),
                                (0.56, [0.58, 0.44, 0.68]),
                                (0.80, [0.80, 0.58, 0.44]),
                            ],
                        },
                        &corteza_clara,
                    );
                });
            escena
                .spawn((
                    Transform::from_translation(DEL_LINDERO),
                    Visibility::Inherited,
                    Parte::Lindero,
                ))
                .with_children(|a| {
                    arbol(
                        a,
                        &mut mallas,
                        &mut bandas,
                        &mut mancha,
                        Arbol {
                            alto: 190.0,
                            grueso: 12.0,
                            bandas: &[(0.36, [0.44, 0.60, 0.42]), (0.58, [0.76, 0.56, 0.32])],
                        },
                        &corteza_clara,
                    );
                });
        });
    commands.insert_resource(Pinturas {
        apagada,
        tenue,
        encendida,
    });
    crear_letreros(&mut commands, &assets, &piezas);
}

/// La chapa del casco, por dentro: el gris verdoso de la cubierta del
/// círculo 5 (`arte/valle/contemplar/cubierta.png`).
const CHAPA: Color = Color::linear_rgb(0.225, 0.275, 0.250);

/// Un color de las cámaras, pintado, con la luz de la cápsula.
fn en_mancha(color: Color, papel: &Handle<Image>) -> MaterialDeMancha {
    ExtendedMaterial {
        base: StandardMaterial {
            base_color: color,
            perceptual_roughness: 1.0,
            cull_mode: None,
            double_sided: true,
            ..default()
        },
        extension: Mancha {
            ajustes: Vec4::new(2.0, 0.2, 0.8, 0.9),
            luz: LUZ,
            borde: Vec4::new(0.0, 0.35, 0.16, 0.0),
            papel: papel.clone(),
        },
    }
}

/// Las cajas llevan el color recogido en el borde de cada cara.
fn de_caja(color: Color, papel: &Handle<Image>) -> MaterialDeMancha {
    let mut m = en_mancha(color, papel);
    m.extension.borde.x = 0.5;
    m
}

/// Dentro hay menos luz que fuera: la chapa se lava menos.
fn de_chapa(papel: &Handle<Image>) -> MaterialDeMancha {
    let mut m = en_mancha(CHAPA, papel);
    m.extension.ajustes = Vec4::new(2.0, 0.07, 0.45, 0.8);
    m.extension.borde.z = 0.26;
    m
}

/// La luz viene de arriba y un poco de la derecha, como en las cámaras.
const LUZ: Vec4 = Vec4::new(0.45, 0.8, 0.35, 1.0);

/// Viste las piezas de arte según llegan y apunta qué tronco es cada cosa.
fn vestir(
    mut commands: Commands,
    escena: Query<Entity, With<Escena>>,
    padres: Query<&ChildOf>,
    nodos: Query<(&Name, &Transform)>,
    nuevas: Query<
        (
            Entity,
            Option<&GltfMaterialName>,
            &MeshMaterial3d<StandardMaterial>,
            &ChildOf,
        ),
        // Lo que pone el juego nunca da sombra: eso lo distingue del arte.
        (Without<Vestida>, Without<NotShadowCaster>),
    >,
    troncos: Query<(&Name, &Transform)>,
    mut planos: ResMut<Assets<StandardMaterial>>,
    mut manchas: ResMut<Assets<MaterialDeMancha>>,
    assets: Res<AssetServer>,
) {
    let Ok(escena) = escena.single() else {
        return;
    };
    if nuevas.is_empty() {
        return;
    }
    let papel = papel(&assets);
    let mut pies: Option<Vec<Vec3>> = None;
    for (malla, material, viejo, padre) in &nuevas {
        if !padres.iter_ancestors(malla).any(|e| e == escena) {
            continue;
        }
        let Some((color, emite)) = planos
            .get(&viejo.0)
            .map(|m| (m.base_color, m.emissive != LinearRgba::BLACK))
        else {
            continue;
        };
        if let Ok((nombre, t)) = nodos.get(padre.parent())
            && es_de_un_tronco(nombre)
        {
            if estorba(t.translation) {
                commands.entity(padre.parent()).insert(Visibility::Hidden);
            }
            let pies = pies.get_or_insert_with(|| {
                troncos
                    .iter()
                    .filter(|(n, _)| n.starts_with("tronco_"))
                    .map(|(_, t)| t.translation)
                    .collect()
            });
            let suyo = pies
                .iter()
                .min_by(|a, b| {
                    let d = |p: &Vec3| p.xz().distance(t.translation.xz());
                    d(a).total_cmp(&d(b))
                })
                .copied()
                .unwrap_or(t.translation);
            commands.entity(padre.parent()).insert(DelTronco {
                pie: Vec3::new(suyo.x, -30.0, suyo.z),
                sitio: t.translation,
            });
        }
        let mut e = commands.entity(malla);
        e.remove::<MeshMaterial3d<StandardMaterial>>().insert((
            RenderLayers::layer(CAPA),
            Vestida,
            NotShadowCaster,
        ));
        if emite {
            e.insert(MeshMaterial3d(planos.add(StandardMaterial {
                base_color: color,
                unlit: true,
                ..default()
            })));
        } else {
            // El casco trae la chapa sin tono propio: se le da el suyo.
            e.insert(MeshMaterial3d(manchas.add(if material.is_none() {
                de_chapa(&papel)
            } else {
                en_mancha(color, &papel)
            })));
        }
    }
}

/// Lo que se dobla un tronco al levantarse, en la ola: los de los extremos
/// antes que los del centro.
fn se_levanta(ola: f32, x: f32) -> f32 {
    let empieza = 0.6 + (1.0 - (x.abs() / 400.0).min(1.0)) * 4.2;
    let u = ((ola - empieza) / 2.2).clamp(0.0, 1.0);
    (u * PI).sin() * 0.42
}

/// Lo que dura la ola entera.
const OLA_S: f32 = 7.5;
/// Lo que tardan en irse por la abertura, uno detrás de otro.
const SALIDA_S: f32 = 16.0;

/// Cuánto se ha ido un tronco, de 0 a 1. Los de cerca se quedan: son de
/// quien todavía no ha salido.
fn se_ha_ido(salida: f32, pie: Vec3) -> f32 {
    if pie.z > -150.0 {
        return 0.0;
    }
    // Primero los que están más cerca de la abertura.
    let lejos = (pie.xz().distance(ABERTURA.xz()) / 560.0).min(1.0);
    ((salida - lejos * (SALIDA_S - 5.0)) / 5.0).clamp(0.0, 1.0)
}

/// Dónde está una cosa de la cápsula.
fn sitio_de(id: &str) -> Vec3 {
    (capsula().cosas.iter())
        .find(|c| c.id == id)
        .map(|c| c.en.into())
        .unwrap_or_default()
}

/// De cara a quien mira: el +z local apunta al ojo.
fn de_cara(en: Vec3, ojo: Vec3) -> Transform {
    Transform::from_translation(en).looking_at(en * 2.0 - ojo, Vec3::Y)
}

/// Si a una luz de la matriz le toca la onda que la recorre en diagonal
/// cuando nadie la usa: cada nueve segundos, y dura dos.
fn pasa_la_onda(fila: usize, columna: u8, t: f32) -> bool {
    let va = t.rem_euclid(9.0) / 2.0 * 14.0;
    let esta = fila as f32 + f32::from(columna);
    (va - 1.5..va).contains(&esta)
}

fn suave(u: f32) -> f32 {
    u * u * (3.0 - 2.0 * u)
}

/// Dónde se ve a alguien de abajo en la imagen: va a tirones, como polvo
/// con prisa. De 0 a 1.
fn a_tirones(i: u8, t: f32) -> Vec2 {
    let paso = (t * 3.2 + i as f32 * 0.37).floor();
    let azar = |n: f32| (n.sin() * 43_758.547).fract().abs();
    let (cx, cy) = if i.is_multiple_of(2) {
        (0.29, 0.67)
    } else {
        (0.70, 0.33)
    };
    let casa = Vec2::new(azar(i as f32 * 7.1), azar(i as f32 * 3.3)) - 0.5;
    let tiron = Vec2::new(azar(paso + i as f32), azar(paso * 1.7 + i as f32)) - 0.5;
    Vec2::new(cx, cy) + casa * Vec2::new(0.3, 0.26) + tiron * 0.05
}

fn dibujar(
    time: Res<Time<Real>>,
    juego: Res<Juego>,
    (movimiento, portada): (Res<Movimiento>, Res<crate::portada::Portada>),
    pinturas: Option<Res<Pinturas>>,
    mut cabina: ResMut<Cabina>,
    mut raiz: Query<&mut Visibility, (With<Escena>, Without<Parte>, Without<DelTronco>)>,
    mut camara: Query<
        (&mut Camera, &mut Transform, &mut Projection),
        (With<CamaraDeLaCapsula>, Without<Parte>, Without<DelTronco>),
    >,
    mut troncos: Query<(&DelTronco, &mut Transform, &mut Visibility), Without<Parte>>,
    mut partes: Query<
        (
            &Parte,
            &mut Transform,
            &mut Visibility,
            Option<&mut MeshMaterial3d<StandardMaterial>>,
        ),
        Without<DelTronco>,
    >,
    mut planos: ResMut<Assets<StandardMaterial>>,
) {
    let c = &mut *cabina;
    if let Ok(mut v) = raiz.single_mut() {
        v.set_if_neq(if c.activa {
            Visibility::Visible
        } else {
            Visibility::Hidden
        });
    }
    let Ok((mut cam, mut donde, mut lente)) = camara.single_mut() else {
        return;
    };
    // Con una cinemática delante no hace falta pintar la sala.
    let pinta = c.activa && !portada.tapa_el_mapa();
    if cam.is_active != pinta {
        cam.is_active = pinta;
    }
    let (Some(pinturas), true) = (pinturas, c.activa) else {
        return;
    };
    let dt = time.delta_secs().min(0.1);
    let p = &juego.partida;
    let ojo = c.ojo();
    *donde = Transform::from_translation(ojo).with_rotation(giro_de(c.mirada));
    // Al mirar lejos la vista se cierra un poco, sin mover el asiento.
    let lejos = c.sitio == Sitio::Dentro
        && match c.delante {
            Some(Delante::Cosa(i)) => capsula().cosas[i].fuera,
            Some(_) => true,
            None => false,
        };
    let quiere = if lejos && !movimiento.reducido {
        ABRE_LEJOS
    } else {
        ABRE
    };
    c.abre += (quiere - c.abre) * (dt * 2.2).min(1.0);
    if let Projection::Perspective(l) = &mut *lente {
        l.fov = c.abre.to_radians();
    }

    // Los troncos: la ola al levantarse y, después, la salida.
    let quietos = movimiento.reducido;
    if let Some(ola) = &mut c.ola {
        *ola += dt;
        if *ola > OLA_S {
            c.ola = None;
        }
    }
    // Quien retoma la partida encuentra las hileras ya vacías.
    if c.salida.is_none() && hizo(p, "arbol_del_lindero") {
        c.salida = Some(if c.t < 0.5 { SALIDA_S } else { 0.0 });
    }
    if let Some(s) = &mut c.salida
        && *s < SALIDA_S
    {
        *s = if quietos { SALIDA_S } else { *s + dt };
    }
    let ola = c.ola.filter(|_| !quietos).unwrap_or(-1.0);
    let salida = c.salida.unwrap_or(-10.0);
    for (de, mut t, mut v) in &mut troncos {
        let ido = suave(se_ha_ido(salida, de.pie));
        let pie = de.pie.lerp(Vec3::new(ABERTURA.x, -30.0, ABERTURA.z), ido);
        let dobla = Quat::from_rotation_x(se_levanta(ola, de.pie.x));
        // Quietos no están muertos: cada uno respira a su aire.
        let aliento = if quietos {
            1.0
        } else {
            respira(c.t, de.pie.x + de.pie.z)
        };
        // Se van haciendo pequeños en la puerta, como quien se aleja.
        let escala = 1.0 - ido * 0.72;
        let quiere = Transform::from_translation(pie + dobla * (de.sitio - de.pie) * escala)
            .with_rotation(dobla)
            .with_scale(Vec3::new(escala * aliento, escala, escala * aliento));
        if *t != quiere {
            *t = quiere;
        }
        v.set_if_neq(if ido >= 1.0 || estorba(de.sitio) {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }

    let ver = |v: &mut Mut<Visibility>, si: bool| {
        v.set_if_neq(if si {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    };
    let aqui = c.sitio == Sitio::Dentro;
    let vez = capsula().vez(p).filter(|_| c.sitio == Sitio::LaImagen);
    let respiro = obs::Brilla::Respira.cuanto(c.t, 0);
    let cara_a = |en: Vec3, lado: f32| {
        Transform::from_translation(en)
            .looking_at(en * 2.0 - ojo, Vec3::Y)
            .with_scale(Vec3::splat(lado))
    };
    let serie = serie_en_curso(p);
    for (parte, mut t, mut v, material) in &mut partes {
        let alfa = |planos: &mut Assets<StandardMaterial>, a: f32| {
            if let Some(m) = &material
                && let Some(mut m) = planos.get_mut(&m.0)
            {
                m.base_color.set_alpha(a);
            }
        };
        match *parte {
            Parte::Cria => {
                let donde = donde_la_cria(p, c.t);
                ver(&mut v, aqui && donde.is_some());
                if let Some(d) = donde {
                    let trota = if corre_la_cria(p) && !quietos {
                        (c.t * 7.0).sin()
                    } else {
                        0.0
                    };
                    // Va hacia donde esté su sitio de ahora, sin saltos.
                    let pies = d - Vec3::Y * 42.0 * 0.45 + Vec3::Y * trota.abs() * 2.5;
                    t.translation = if corre_la_cria(p) || t.translation == Vec3::ZERO {
                        pies
                    } else {
                        t.translation.lerp(pies, (dt * 0.9).min(1.0))
                    };
                    t.rotation = Quat::from_rotation_z(trota * 0.07);
                }
            }
            Parte::Lindero => {
                // Llevaba más de un siglo inclinado hacia la puerta.
                let recto = if hizo(p, "arbol_del_lindero") {
                    (dt * 0.8).min(1.0)
                } else {
                    0.0
                };
                let inclinado = Quat::from_rotation_z(0.21);
                if recto == 0.0 {
                    t.rotation = inclinado;
                } else {
                    t.rotation = t.rotation.slerp(Quat::IDENTITY, recto);
                }
            }
            Parte::LuzDeLaAbertura => {
                let abierta = if hizo(p, "arbol_del_lindero") {
                    64.0
                } else {
                    12.0
                };
                t.scale.x += (abierta - t.scale.x) * (dt * 0.8).min(1.0);
            }
            Parte::Imagen => ver(&mut v, aqui && hay_imagen(p)),
            Parte::Estrella => {
                ver(&mut v, aqui && hay_imagen(p) && !hizo(p, "la_lupa"));
                let en = IMAGEN + ((ESTRELLA - 0.5) * IMAGEN_TAM).extend(1.0);
                *t = Transform::from_translation(en).with_scale(Vec3::splat(5.0 + 9.0 * respiro));
                alfa(&mut planos, 1.0);
            }
            Parte::Yo => ver(&mut v, aqui && hizo(p, "la_lupa")),
            Parte::Alguien(i, de_ella) => {
                let si = if de_ella {
                    c.sitio == Sitio::LaImagen
                } else {
                    aqui && hay_imagen(p) && !hizo(p, "la_lupa")
                };
                ver(&mut v, si);
                if si {
                    let u = a_tirones(i, if quietos { 0.0 } else { c.t });
                    *t = if de_ella {
                        Transform::from_translation(en_su_imagen((u.x, u.y), 0.02))
                            .with_scale(Vec3::splat(0.028))
                    } else {
                        Transform::from_translation(IMAGEN + ((u - 0.5) * IMAGEN_TAM).extend(0.6))
                            .with_scale(Vec3::splat(0.9))
                    };
                }
            }
            Parte::Aparato => {
                let si = aqui && (la_buscan(p) || hizo(p, "la_lupa"));
                ver(&mut v, si);
                if si {
                    let en = if hizo(p, "la_lupa") {
                        // Colocado con cuidado a un costado.
                        Vec3::new(37.0, 25.0, -112.0)
                    } else {
                        let x = c.lupa.donde();
                        Vec3::new(x * 34.0, 17.0 + 7.0 * x.abs(), -112.0)
                    };
                    let en = if t.translation == Vec3::ZERO {
                        en
                    } else {
                        t.translation.lerp(en, (dt * 6.0).min(1.0))
                    };
                    *t = Transform::from_translation(en).looking_at(en * 2.0 - ojo, Vec3::Y);
                }
            }
            Parte::Plano => {
                // Sale de entre las cubiertas y ahí se queda hasta que se
                // acaba de leer lo que pasó.
                let fuera = match c.respuesta {
                    Some(r) => suave(((r + SACA_S) / SACA_S).clamp(0.0, 1.0)),
                    None if c.habia_dialogo && hizo(p, "tres_destellos") => 1.0,
                    None => 0.0,
                };
                ver(&mut v, aqui && fuera > 0.0);
                let guardado = SER_OSCURO + Vec3::new(-6.0, 50.0, -14.0);
                t.translation = guardado.lerp(PLANO, fuera);
            }
            Parte::LuzDeRespuesta => {
                let r = c.destello();
                ver(&mut v, aqui && r > 0.02);
                *t = cara_a(t.translation, 34.0 + 100.0 * r);
                alfa(&mut planos, r);
            }
            Parte::LamparaDeLaBaliza | Parte::HaloDeLaBaliza => {
                // Un destello cada cierto tiempo; tapada, nada.
                let late = ((c.t / 1.9 * TAU).sin() * 0.5 + 0.5).powi(3);
                let luz = if c.tapada < 0.35 { 0.0 } else { late };
                if *parte == Parte::HaloDeLaBaliza {
                    t.scale = Vec3::splat(0.16 + 0.30 * luz);
                    alfa(&mut planos, luz);
                } else if let Some(mut m) = material {
                    let quiere = if luz > 0.4 {
                        &pinturas.encendida
                    } else {
                        &pinturas.tenue
                    };
                    if m.0 != *quiere {
                        m.0 = quiere.clone();
                    }
                }
            }
            Parte::Punto(fila, columna) => {
                let (f, col) = (fila as usize, columna as u32);
                let puestos = &c.serie.puestos;
                let quiere = if let Some(id) = serie {
                    let meta = obs::serie_de(id);
                    let van = match f.cmp(&puestos.len()) {
                        std::cmp::Ordering::Less => puestos[f],
                        std::cmp::Ordering::Equal => c.serie.ahora,
                        std::cmp::Ordering::Greater => 0,
                    };
                    // Se insinúa lo que falta, menos el último de los primos.
                    let insinua = meta.get(f).copied().filter(|n| *n < 7).unwrap_or(0);
                    if col < van {
                        &pinturas.encendida
                    } else if col < insinua {
                        &pinturas.tenue
                    } else {
                        &pinturas.apagada
                    }
                } else if toca_esperar(p) && c.respuesta.is_none() {
                    // Los segundos de ellos que van contados.
                    if f == 3 && col % 2 == 0 && col / 2 < obs::segundos_esperados(c.quieto) {
                        &pinturas.tenue
                    } else {
                        &pinturas.apagada
                    }
                } else if !quietos && pasa_la_onda(f, columna, c.t) {
                    // Nadie la usa: una onda tenue la recorre de vez en cuando.
                    &pinturas.tenue
                } else {
                    &pinturas.apagada
                };
                if let Some(mut m) = material
                    && m.0 != *quiere
                {
                    m.0 = quiere.clone();
                }
            }
            Parte::ImagenDeElla => ver(
                &mut v,
                match c.sitio {
                    Sitio::Dentro => false,
                    Sitio::LaImagen => true,
                    // La primera vez aún no había imagen: solo la pared.
                    Sitio::LaMeseta => t.scale.x > 20.0,
                },
            ),
            Parte::LuzDeElla(i) if c.senalada.is_some() => {
                // Mientras le contestan, solo se ve la que señaló.
                ver(&mut v, i == 0 && c.sitio == Sitio::LaImagen);
                if let (0, Some(en)) = (i, c.senalada) {
                    *t = Transform::from_translation(en_su_imagen(en, 0.05))
                        .with_scale(Vec3::splat(0.45 + 0.45 * respiro));
                    alfa(&mut planos, 0.35 + 0.65 * respiro);
                }
            }
            Parte::LuzDeElla(i) => {
                let luz = vez.and_then(|v| v.luces.get(i as usize).map(|l| (v, l)));
                ver(&mut v, luz.is_some());
                if let Some((v, l)) = luz {
                    let i = i as usize;
                    let b = l.brilla.cuanto(c.t, i);
                    let lado = match l.brilla {
                        obs::Brilla::Polvo => 0.38,
                        _ => 0.45 + 0.45 * b,
                    };
                    *t = Transform::from_translation(donde_la_luz(v, i, c.t))
                        .with_scale(Vec3::splat(lado));
                    alfa(&mut planos, b);
                }
            }
            Parte::Meseta => ver(&mut v, c.sitio == Sitio::LaMeseta),
            Parte::Piloto(i) | Parte::HaloDePiloto(i) => {
                let ([r, g, b], ritmo) = PILOTOS[i];
                let luz = if quietos {
                    ritmo.quieto()
                } else {
                    ritmo.cuanto(c.t, i as f32 * 0.17)
                };
                if matches!(parte, Parte::HaloDePiloto(_)) {
                    alfa(&mut planos, 0.7 * luz);
                } else if let Some(m) = &material
                    && let Some(mut m) = planos.get_mut(&m.0)
                {
                    let k = PILOTO_APAGADO + (1.0 - PILOTO_APAGADO) * luz;
                    m.base_color = Color::srgb(r * k, g * k, b * k);
                }
            }
            Parte::Renglon(i) => {
                let va = if quietos { 1.0 } else { escrito(i, c.t) };
                ver(&mut v, va > 0.01);
                t.scale.x = RENGLONES[i] * va.max(0.01);
            }
            Parte::Cursor => {
                // Al final de lo último escrito, y parpadea despacio.
                let cual = (0..RENGLONES.len())
                    .rev()
                    .find(|i| escrito(*i, c.t) > 0.01)
                    .unwrap_or(0);
                ver(&mut v, !quietos && (c.t * 0.8).fract() < 0.6);
                let x = -0.21 + RENGLONES[cual] * escrito(cual, c.t);
                let base = de_cara(sitio_de("consola"), capsula().ojo.into());
                t.translation =
                    base.transform_point(Vec3::new(x, 0.08 - cual as f32 * 0.05, 0.034));
            }
            Parte::Segundero => {
                let base = de_cara(
                    sitio_de("contador") + Vec3::new(-0.2, -0.05, 0.08),
                    capsula().ojo.into(),
                );
                let s = if quietos { 0.0 } else { c.t.floor() };
                t.rotation =
                    base.rotation * Quat::from_rotation_z(FRAC_PI_2 - (s / 60.0).fract() * TAU);
            }
            Parte::SerOscuro => {
                let aliento = if quietos { 1.0 } else { respira(c.t, 0.0) };
                t.scale = Vec3::new(aliento, 1.0, aliento);
            }
            Parte::EstrellaDeLaMeseta => {
                // Si se aprieta la palanca, se apaga.
                ver(
                    &mut v,
                    c.sitio == Sitio::LaMeseta && !hizo(p, "volvio_en_el_proximo_paquete"),
                );
                t.scale = Vec3::splat(0.22 + 0.42 * respiro);
            }
        }
    }
}

/// Mientras se está dentro, la cámara del mapa solo pinta la interfaz.
fn apagar_el_mapa(
    mut commands: Commands,
    cabina: Res<Cabina>,
    camara: Query<(Entity, Has<RenderLayers>), With<CamaraValle>>,
) {
    for (e, apagada) in &camara {
        if cabina.activa && !apagada {
            commands.entity(e).insert(RenderLayers::layer(CAPA_VACIA));
        } else if !cabina.activa && apagada {
            commands.entity(e).remove::<RenderLayers>();
        }
    }
}

// --- los letreros ------------------------------------------------------------------

#[derive(Component, Clone, Copy, PartialEq)]
enum Letrero {
    /// El papel de abajo, y sus tres renglones.
    Papel,
    Nombre,
    Tecla,
    Hacer,
    Cuesta,
    /// El papel de arriba: lo que ha pasado abajo.
    Arriba,
    Abajo,
    /// La mira, y lo que se llena alrededor de ella.
    Mira,
    Barra,
    Lleno,
    Velo,
    Resplandor,
    /// Un punto al borde: hacia ahí hay algo que mirar.
    Seña(usize),
}

const OCRE: Color = Color::srgb(0.82, 0.58, 0.24);
const SEÑAS: usize = 10;
/// Lo que se mira por gusto: sus señas son más pequeñas y pálidas.
const RINCONES: [&str; 5] = [
    "raciones",
    "bajo_el_asiento",
    "suelo",
    "contador",
    "ser_oscuro",
];

fn crear_letreros(commands: &mut Commands, assets: &AssetServer, piezas: &Piezas) {
    let entero = Node {
        position_type: PositionType::Absolute,
        width: Val::Percent(100.0),
        height: Val::Percent(100.0),
        ..default()
    };
    // El resplandor de la respuesta va debajo de los letreros; el papel en
    // blanco, por encima de todo menos de la pausa.
    commands.spawn((
        entero.clone(),
        BackgroundColor(Color::NONE),
        GlobalZIndex(-2),
        Letrero::Resplandor,
    ));
    commands.spawn((
        entero,
        BackgroundColor(crate::PAPEL.with_alpha(0.0)),
        GlobalZIndex(8),
        Letrero::Velo,
    ));
    let centrado = |lado: f32| Node {
        position_type: PositionType::Absolute,
        left: Val::Percent(50.0),
        top: Val::Percent(50.0),
        width: Val::Px(lado),
        height: Val::Px(lado),
        margin: UiRect {
            left: Val::Px(-lado / 2.0),
            top: Val::Px(-lado / 2.0),
            ..default()
        },
        border: UiRect::all(Val::Px(2.5)),
        border_radius: BorderRadius::MAX,
        display: Display::None,
        ..default()
    };
    commands.spawn((
        centrado(26.0),
        BorderColor::all(piezas.tinta()),
        GlobalZIndex(-1),
        Letrero::Mira,
    ));
    for i in 0..SEÑAS {
        commands.spawn((
            Node {
                border: UiRect::ZERO,
                ..centrado(14.0)
            },
            BackgroundColor(OCRE),
            GlobalZIndex(-1),
            Letrero::Seña(i),
        ));
    }
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(50.0),
                top: Val::Percent(50.0),
                width: Val::Px(120.0),
                height: Val::Px(8.0),
                margin: UiRect {
                    left: Val::Px(-60.0),
                    top: Val::Px(42.0),
                    ..default()
                },
                border_radius: BorderRadius::MAX,
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.30, 0.20, 0.15, 0.25)),
            GlobalZIndex(-1),
            Letrero::Barra,
        ))
        .with_child((
            Node {
                width: Val::Percent(0.0),
                height: Val::Percent(100.0),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(OCRE),
            Letrero::Lleno,
        ));

    let texto = |commands: &mut Commands, letra: Letra, px: f32, color: Color, l: Letrero| {
        commands
            .spawn((
                Text::new(""),
                piezas.letra(assets, letra, px),
                TextColor(color),
                TextLayout::justify(if l == Letrero::Abajo {
                    Justify::Left
                } else {
                    Justify::Center
                }),
                l,
            ))
            .id()
    };
    let abajo = texto(commands, Letra::Mano, 25.0, piezas.mano(), Letrero::Abajo);
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(20.0),
                top: Val::Px(16.0),
                max_width: Val::Px(430.0),
                padding: UiRect::axes(Val::Px(22.0), Val::Px(16.0)),
                display: Display::None,
                ..default()
            },
            Letrero::Arriba,
        ))
        .with_child(piezas.fondo(assets, "rotulo_zona"))
        .add_child(abajo);

    let nombre = texto(
        commands,
        Letra::Normal,
        21.0,
        piezas.tinta(),
        Letrero::Nombre,
    );
    let tecla = texto(
        commands,
        Letra::Normal,
        16.0,
        piezas.tinta(),
        Letrero::Tecla,
    );
    let hacer = texto(
        commands,
        Letra::Cursiva,
        19.0,
        piezas.tinta(),
        Letrero::Hacer,
    );
    let cuesta = texto(commands, Letra::Mano, 24.0, piezas.mano(), Letrero::Cuesta);
    let pastilla = commands
        .spawn(Node {
            padding: UiRect::axes(Val::Px(10.0), Val::Px(3.0)),
            flex_shrink: 0.0,
            ..default()
        })
        .with_child(piezas.fondo(assets, "pastilla_tecla"))
        .add_child(tecla)
        .id();
    let renglon = commands
        .spawn(Node {
            column_gap: Val::Px(9.0),
            align_items: AlignItems::Center,
            ..default()
        })
        .add_children(&[pastilla, hacer])
        .id();
    // En el mismo sitio en que se lee todo lo demás.
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(22.0),
                right: Val::Percent(22.0),
                bottom: Val::Px(84.0),
                padding: UiRect::axes(Val::Px(30.0), Val::Px(16.0)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(5.0),
                display: Display::None,
                ..default()
            },
            Letrero::Papel,
        ))
        .with_child(piezas.fondo(assets, "globo_dialogo"))
        .add_children(&[nombre, renglon, cuesta]);
}

/// Los renglones del papel de abajo: nombre, tecla, lo que hace y lo que
/// cuesta (o lo que se piensa).
#[derive(Default, Debug, PartialEq)]
struct Dice {
    nombre: String,
    tecla: &'static str,
    hacer: String,
    cuesta: String,
}

fn que_se_lee(p: &Partida, c: &Cabina) -> Dice {
    let piensa = c.piensa.as_ref().map(|(t, _)| t.clone());
    let mut d = Dice::default();
    if c.sitio == Sitio::LaImagen {
        let Some(v) = capsula().vez(p) else {
            return d;
        };
        d.nombre = "Una de estas luces respira".into();
        match c.delante {
            Some(_) if !v.quieta => {
                d.tecla = "E";
                d.hacer = v.hacer.clone();
                d.cuesta = lo_que_cuesta(c.coste.1);
            }
            Some(_) => {
                d.hacer = v.hacer.clone();
                d.cuesta = match obs::segundos_esperados(c.quieto) {
                    0 => lo_que_cuesta(c.coste.1),
                    1 => "Está ahí.".into(),
                    2 => "Sigue ahí.".into(),
                    _ => "Alguien se acerca.".into(),
                };
            }
            _ => {
                d.tecla = "Q";
                d.hacer = "Volver a la cápsula".into();
                if v.quieta {
                    d.cuesta = "Poner la mirada en ella, y esta vez no decir nada.".into();
                }
            }
        }
        if let Some(t) = piensa {
            d.cuesta = t;
        }
        return d;
    }
    let Some(delante) = c.delante else {
        if toca_esperar(p) {
            d.nombre = "No contesta".into();
            d.cuesta = al_esperar(c.quieto).into();
        }
        return d;
    };
    match delante {
        Delante::Cosa(i) => {
            d.nombre = capsula().cosas[i].nombre.clone();
        }
        Delante::Cria => {
            d.nombre = capsula().cria.nombre.clone();
            d.hacer = capsula().cria.hacer.clone();
        }
        Delante::ConElla => d.nombre = capsula().cria.ante_la_imagen.clone(),
        Delante::Luz(_) => {}
    }
    if let Some((id, hacer)) = que_hacer(p, c) {
        d.tecla = "E";
        d.hacer = hacer.into();
        d.cuesta = match id {
            "" => "Ponerse en su sitio no cuesta.".into(),
            "volvio_en_el_proximo_paquete" => "No tiene vuelta.".into(),
            "la_lupa" => format!(
                "{} Mejor cuando el tubo pase por encima.",
                lo_que_cuesta(c.coste.1)
            ),
            _ if toca_esperar(p) => {
                format!(
                    "{} O esperar. {}",
                    lo_que_cuesta(c.coste.1),
                    al_esperar(c.quieto)
                )
            }
            _ => lo_que_cuesta(c.coste.1),
        };
    } else if consola_con_mensajes(p, c) {
        d.tecla = "E";
        d.hacer = "Atar los mensajes en orden".into();
        d.cuesta = "Ordenarlos no cuesta; leerlos, sí.".into();
    }
    if let Some(t) = piensa {
        d.cuesta = t;
    } else if d.hacer.is_empty()
        && let Delante::Cosa(i) = delante
    {
        d.cuesta = callada(p, i).into();
    }
    d
}

/// Mientras se espera la respuesta: cada segundo de ellos, dicho.
fn al_esperar(quieto: f32) -> &'static str {
    match obs::segundos_esperados(quieto) {
        0 => "Primero, saber si están respondiendo.",
        1 => "Un segundo de ellos. Once días en casa.",
        2 => "Dos.",
        3 => "Tres.",
        _ => "Cuatro.",
    }
}

fn lo_que_cuesta(dias: i32) -> String {
    match dias {
        ..=0 => String::new(),
        1 => "Cuesta un día de abajo.".into(),
        n => format!("Cuesta {} de abajo.", obs::cuanto(n)),
    }
}

/// Lo que se lee arriba: lo que se busca, lo siguiente, y el tiempo que ha
/// pasado en casa mientras.
fn lo_de_arriba(p: &Partida) -> String {
    let c = capsula();
    let mut s = c.meta.clone();
    if let Some(paso) = ahora(p) {
        s += &format!("\n» {paso}");
    }
    if !hizo(p, "miro_la_abertura") && !hizo(p, "reviso_la_consola") {
        s += "\nDonde hay un punto, hay algo que mirar.";
    }
    s + &format!(
        "\nEn casa: {}. En mi reloj, nada.",
        obs::cuanto(c.dias_abajo(p))
    )
}

/// Lo que toca ahora dentro de la cápsula, dicho; `None` en otro círculo.
pub(crate) fn ahora(p: &Partida) -> Option<&'static str> {
    if !capsula().toca(p) {
        return None;
    }
    let llave = &p.guion.llave;
    let tiene_los_cabos = llave
        .fichas_valle
        .iter()
        .chain(&llave.fichas_sala)
        .all(|f| p.mundo.fichas.contains(f));
    if tiene_los_cabos && p.cabos_que_faltan() > 0 {
        return Some(
            "Contestaron. Atarlo en el cuaderno, con Tab: quién me vio, quién lo enseñó, qué dijeron.",
        );
    }
    capsula().paso(p)
}

/// Dónde cae un punto en la pantalla, de -1 a 1, y si está delante.
fn en_pantalla(c: &Cabina, punto: Vec3, proporcion: f32) -> (Vec2, bool) {
    let d = giro_de(c.mirada).inverse() * (punto - c.ojo());
    let alto = (c.abre.to_radians() / 2.0).tan();
    let z = (-d.z).max(1e-3);
    (
        Vec2::new(d.x / z / alto / proporcion, d.y / z / alto),
        d.z < 0.0,
    )
}

/// Las señas: dónde hay algo por mirar que mueve la historia. Lo que está
/// fuera de la vista se señala en el borde. Con cada una, si es un rincón.
fn señas(p: &Partida, c: &Cabina, proporcion: f32) -> Vec<(Vec2, bool)> {
    if c.sitio != Sitio::Dentro {
        return Vec::new();
    }
    const TOPE: Vec2 = Vec2::new(0.95, 0.88);
    a_la_vista(p, c)
        .into_iter()
        .filter(|(d, ..)| Some(*d) != c.delante)
        .filter(|(d, ..)| match d {
            // La palanca está ahí, pero nadie la señala.
            Delante::Cosa(i) => {
                let cosa = &capsula().cosas[*i];
                cosa.id != "retorno"
                    && !(toca_esperar(p) && cosa.id == "matriz")
                    && (capsula().accion(p, cosa).is_some()
                        || cosa.id == "consola"
                            && capsula().hay_mensajes(p)
                            && !capsula().sueltos(p).is_empty())
            }
            // A la cría hay que encontrarla: solo se señala al rato.
            Delante::Cria => c.t % 14.0 > 11.0,
            _ => true,
        })
        .map(|(d, punto, _)| {
            let rincon =
                matches!(d, Delante::Cosa(i) if RINCONES.contains(&capsula().cosas[i].id.as_str()));
            let (n, delante) = en_pantalla(c, punto, proporcion);
            if delante && n.x.abs() < TOPE.x && n.y.abs() < TOPE.y {
                return (n, rincon);
            }
            let n = if delante { n } else { -n };
            (
                n / (n.x.abs() / TOPE.x).max(n.y.abs() / TOPE.y).max(1e-3),
                rincon,
            )
        })
        .take(SEÑAS)
        .collect()
}

fn escribir(
    juego: Res<Juego>,
    paneles: Res<Paneles>,
    dialogo: Res<Dialogo>,
    movimiento: Res<Movimiento>,
    ventana: Query<&Window, With<PrimaryWindow>>,
    mut cabina: ResMut<Cabina>,
    mut nodos: Query<(
        &Letrero,
        &mut Node,
        Option<&mut Text>,
        Option<&mut BackgroundColor>,
        Option<&mut BorderColor>,
        Option<&ChildOf>,
    )>,
) {
    if !cabina.creada {
        return;
    }
    let p = &juego.partida;
    // Lo que cuesta se ensaya una vez por acción, no por cuadro.
    let de = match cabina.delante {
        Some(Delante::Luz(_)) | None if cabina.sitio == Sitio::LaImagen => {
            capsula().vez(p).map(|v| v.accion.as_str())
        }
        _ => que_hacer(p, &cabina).map(|(id, _)| id),
    }
    .unwrap_or_default();
    if cabina.coste.0 != de {
        let dias = if de.is_empty() {
            0
        } else {
            capsula().coste(p, de)
        };
        cabina.coste = (de.to_owned(), dias);
    }
    let c = &*cabina;
    let libre = c.activa && !paneles.cuaderno && !paneles.a_pantalla_limpia();
    let leyendo = !dialogo.vacio();
    let dice = if libre && !leyendo && c.respuesta.is_none() && c.cambio.is_none() {
        que_se_lee(p, c)
    } else {
        Dice::default()
    };
    let proporcion = ventana
        .single()
        .map_or(1.6, |v| v.width() / v.height().max(1.0));
    let señas = if libre && !leyendo && c.respuesta.is_none() {
        señas(p, c, proporcion)
    } else {
        Vec::new()
    };
    // Lo que se llena quedándose: seguir a la cría o el dedo quieto.
    let lleno = if c.sitio == Sitio::LaImagen {
        c.quieto / QUIETUD_S
    } else if corre_la_cria(p) {
        c.siguiendo / capsula().cria.segundos
    } else {
        0.0
    };
    let mostrar = |n: &mut Mut<Node>, si: bool| {
        let quiere = if si { Display::Flex } else { Display::None };
        if n.display != quiere {
            n.display = quiere;
        }
    };
    let poner = |t: Option<Mut<Text>>, quiere: &str| {
        if let Some(mut t) = t
            && t.0 != quiere
        {
            t.0 = quiere.to_owned();
        }
    };
    let ocre = Color::srgb(0.80, 0.52, 0.16);
    for (letrero, mut n, texto, fondo, borde, _) in &mut nodos {
        match *letrero {
            Letrero::Papel => mostrar(
                &mut n,
                !dice.nombre.is_empty() || !dice.hacer.is_empty() || !dice.cuesta.is_empty(),
            ),
            Letrero::Nombre => {
                mostrar(&mut n, !dice.nombre.is_empty());
                poner(texto, &dice.nombre);
            }
            Letrero::Tecla => {
                mostrar(&mut n, !dice.tecla.is_empty());
                poner(texto, dice.tecla);
            }
            Letrero::Hacer => {
                mostrar(&mut n, !dice.hacer.is_empty());
                poner(texto, &dice.hacer);
            }
            Letrero::Cuesta => {
                mostrar(&mut n, !dice.cuesta.is_empty());
                poner(texto, &dice.cuesta);
            }
            Letrero::Arriba => mostrar(&mut n, libre && c.sitio == Sitio::Dentro),
            Letrero::Abajo => poner(texto, &lo_de_arriba(p)),
            Letrero::Mira => {
                mostrar(
                    &mut n,
                    libre && c.sitio != Sitio::LaMeseta && c.respuesta.is_none(),
                );
                let lado = if c.delante.is_some() { 40.0 } else { 26.0 };
                if n.width != Val::Px(lado) {
                    n.width = Val::Px(lado);
                    n.height = Val::Px(lado);
                    n.margin.left = Val::Px(-lado / 2.0);
                    n.margin.top = Val::Px(-lado / 2.0);
                }
                if let Some(mut b) = borde {
                    let quiere = if c.delante.is_some() {
                        ocre
                    } else {
                        Color::srgba(0.30, 0.20, 0.15, 0.55)
                    };
                    b.set_if_neq(BorderColor::all(quiere));
                }
            }
            Letrero::Barra => mostrar(&mut n, libre && lleno > 0.01),
            Letrero::Lleno => {
                let ancho = Val::Percent(lleno.clamp(0.0, 1.0) * 100.0);
                if n.width != ancho {
                    n.width = ancho;
                }
            }
            Letrero::Velo => {
                let a = c.cambio.map_or(0.0, |(t, _)| {
                    let t = t / VELO_S;
                    suave(if t < 1.0 { t } else { 2.0 - t }.clamp(0.0, 1.0))
                });
                if let Some(mut f) = fondo {
                    f.set_if_neq(BackgroundColor(crate::PAPEL.with_alpha(a)));
                }
            }
            Letrero::Resplandor => {
                let r = c.destello();
                // Suave siempre: nunca un fogonazo a pantalla entera.
                let tope = if movimiento.reducido { 0.08 } else { 0.22 };
                if let Some(mut f) = fondo {
                    f.set_if_neq(BackgroundColor(Color::srgba(1.0, 0.98, 0.88, r * tope)));
                }
            }
            Letrero::Seña(i) => {
                mostrar(&mut n, señas.get(i).is_some());
                if let Some((s, rincon)) = señas.get(i) {
                    let (lado, alfa) = if *rincon { (8.0, 0.55) } else { (15.0, 1.0) };
                    n.width = Val::Px(lado);
                    n.height = Val::Px(lado);
                    n.margin.left = Val::Px(-lado / 2.0);
                    n.margin.top = Val::Px(-lado / 2.0);
                    if let Some(mut f) = fondo {
                        f.set_if_neq(BackgroundColor(OCRE.with_alpha(alfa)));
                    }
                    n.left = Val::Percent((s.x + 1.0) * 50.0);
                    n.top = Val::Percent((1.0 - s.y) * 50.0);
                }
            }
        }
    }
}

/// La pastilla de la tecla no se queda vacía cuando no hay tecla.
fn esconder_la_pastilla(
    teclas: Query<(&Letrero, &Node, &ChildOf), Changed<Node>>,
    mut pastillas: Query<&mut Node, Without<Letrero>>,
) {
    for (l, n, padre) in &teclas {
        if *l == Letrero::Tecla
            && let Ok(mut pastilla) = pastillas.get_mut(padre.parent())
            && pastilla.display != n.display
        {
            pastilla.display = n.display;
        }
    }
}

/// Para probar desde fuera: en la web, `window.yssa_capsula`.
fn publicar(
    juego: Res<Juego>,
    ventana: Query<&Window, With<PrimaryWindow>>,
    cabina: Res<Cabina>,
    (dialogo, paneles): (Res<Dialogo>, Res<Paneles>),
    mut ultimo: Local<String>,
) {
    if !cabina.activa {
        return;
    }
    let estado = estado(
        &juego.partida,
        &cabina,
        ventana
            .single()
            .map_or(1.6, |v| v.width() / v.height().max(1.0)),
        !dialogo.vacio(),
        paneles.cuaderno,
    );
    if estado == *ultimo {
        return;
    }
    #[cfg(target_arch = "wasm32")]
    if let Some(w) = web_sys::window() {
        let _ = js_sys::Reflect::set(&w, &"yssa_capsula".into(), &estado.as_str().into());
    }
    *ultimo = estado;
}

fn estado(p: &Partida, c: &Cabina, proporcion: f32, lee: bool, cuaderno: bool) -> String {
    let nombre = |d: Delante| match d {
        Delante::Cosa(i) => capsula().cosas[i].id.clone(),
        Delante::Cria => "cria".into(),
        Delante::ConElla => "con_ella".into(),
        Delante::Luz(i) => format!("luz_{i}"),
    };
    let ojo = c.ojo();
    let vistas: Vec<String> = a_la_vista(p, c)
        .into_iter()
        .map(|(d, punto, _)| {
            let m = Mirada::hacia(ojo.into(), punto.into());
            let (n, _) = en_pantalla(c, punto, proporcion);
            format!(
                r#""{}":[{:.3},{:.3},{:.3},{:.3}]"#,
                nombre(d),
                m.giro,
                m.alza,
                n.x.clamp(-9.0, 9.0),
                n.y.clamp(-9.0, 9.0)
            )
        })
        .collect();
    format!(
        r#"{{"sitio":"{:?}","giro":{:.3},"alza":{:.3},"delante":"{}","hace":"{}","coste":{},"dias":{},"lupa":{:.2},"aciertos":{},"puestos":{:?},"quieto":{:.1},"siguiendo":{:.1},"cambia":{},"respuesta":{},"lee":{lee},"cuaderno":{cuaderno},"cosas":{{{}}}}}"#,
        c.sitio,
        c.mirada.giro,
        c.mirada.alza,
        c.delante.map(nombre).unwrap_or_default(),
        que_hacer(p, c).map(|(id, _)| id).unwrap_or_default(),
        c.coste.1,
        capsula().dias_abajo(p),
        c.lupa.donde(),
        c.lupa.aciertos,
        c.serie.puestos,
        c.quieto,
        c.siguiendo,
        c.cambio.is_some(),
        c.respuesta.is_some(),
        vistas.join(",")
    )
}

pub struct CapsulaPlugin;

impl Plugin for CapsulaPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Cabina>()
            .add_systems(
                Update,
                (
                    entrar_y_salir,
                    crear,
                    abrir_los_mensajes,
                    mirar,
                    atar_mensajes,
                )
                    .chain()
                    .before(crate::valle::InterfazEscrita),
            )
            .add_systems(
                Update,
                (dibujar, escribir, esconder_la_pastilla, publicar)
                    .chain()
                    .after(mirar),
            )
            .add_systems(Update, vestir)
            .add_systems(PostUpdate, apagar_el_mapa);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn partida() -> Partida {
        let mut juego = crate::valle::juego_de_circulo(3);
        juego.partida.mover_a(Some("capsula"));
        juego.partida
    }

    #[test]
    fn la_hoja_de_los_mensajes_no_es_ninguna_otra() {
        assert_ne!(HOJA, crate::banco::HOJA);
        assert_ne!(HOJA, crate::agenda::HOJA);
        assert!(HOJA > crate::vida::HOJAS.len());
    }

    #[test]
    fn el_retorno_no_tiene_seña_ni_se_confunde_con_otra_cosa() {
        let mut p = partida();
        for id in [
            "reviso_la_consola",
            "mensajes_desordenados",
            "paquete_nudo_veinte",
            "paquete_clara_nudos",
            "paquete_noa_camina",
        ] {
            p.explorar(id);
        }
        assert!(a_mano(&p, "volvio_en_el_proximo_paquete"));
        let mut c = Cabina {
            activa: true,
            abre: ABRE,
            ..default()
        };
        let i = capsula()
            .cosas
            .iter()
            .position(|c| c.id == "retorno")
            .unwrap();
        c.delante = Some(Delante::Cosa(i));
        assert_eq!(que_hacer(&p, &c).unwrap().0, "volvio_en_el_proximo_paquete");
        // Las que sí se señalan: la consola, la imagen, la cría, los rincones.
        c.delante = None;
        let en = en_pantalla(&c, capsula().cosas[i].en.into(), 1.6).0;
        assert!(
            señas(&p, &c, 1.6)
                .iter()
                .all(|(s, _)| s.distance(en) > 0.02)
        );
        assert!(!señas(&p, &c, 1.6).is_empty());
    }

    #[test]
    fn la_pantalla_se_escribe_renglon_a_renglon_y_se_vacia() {
        assert_eq!(escrito(0, 0.0), 0.0);
        assert!(escrito(0, 1.0) > 0.4 && escrito(1, 1.0) == 0.0);
        assert!((0..RENGLONES.len()).all(|i| escrito(i, 10.0) == 1.0));
        assert!((0..RENGLONES.len()).all(|i| escrito(i, PANTALLA_S - 0.001) < 0.01));
    }

    #[test]
    fn la_onda_recorre_la_matriz_y_la_deja_descansar() {
        let encendidas = |t: f32| {
            (0..49)
                .filter(|i| pasa_la_onda(i / 7, (i % 7) as u8, t))
                .count()
        };
        assert!(encendidas(1.0) > 3 && encendidas(1.0) < 16);
        assert!((25..89).all(|d| encendidas(d as f32 / 10.0) == 0));
    }

    #[test]
    fn la_ola_empieza_por_los_extremos_y_se_pasa() {
        assert!(se_levanta(1.5, 390.0) > 0.2);
        assert_eq!(se_levanta(1.5, 0.0), 0.0);
        assert!(se_levanta(5.5, 0.0) > 0.2);
        for x in [-390.0, -100.0, 0.0, 212.0] {
            assert!(se_levanta(OLA_S, x).abs() < 1e-3);
            assert_eq!(se_levanta(-1.0, x), 0.0);
        }
    }

    #[test]
    fn las_hileras_se_vacian_y_los_de_cerca_se_quedan() {
        let lejos = Vec3::new(-369.0, -30.0, -467.0);
        assert_eq!(se_ha_ido(-10.0, lejos), 0.0);
        assert_eq!(se_ha_ido(SALIDA_S, lejos), 1.0);
        assert_eq!(se_ha_ido(SALIDA_S, Vec3::new(120.0, -30.0, -85.0)), 0.0);
    }

    #[test]
    fn lo_que_se_mira_cae_en_el_centro_de_la_pantalla() {
        let mut c = Cabina {
            abre: ABRE,
            ..default()
        };
        for cosa in &capsula().cosas {
            c.mirada = Mirada::hacia(capsula().ojo, cosa.en);
            let (n, delante) = en_pantalla(&c, cosa.en.into(), 1.6);
            assert!(delante && n.length() < 1e-3, "{}: {n}", cosa.id);
            // Y señalar un punto de la ventana lleva a donde está.
            let m = mirada_en(&c, Vec2::new(0.4, -0.3), 1.6);
            let punto = c.ojo() + Vec3::from(m.rumbo());
            let (n, _) = en_pantalla(&c, punto, 1.6);
            assert!(n.distance(Vec2::new(0.4, -0.3)) < 1e-3);
        }
    }

    #[test]
    fn lo_que_se_lee_dice_lo_que_cuesta_y_nunca_en_cifras() {
        let mut p = partida();
        let mut c = Cabina {
            activa: true,
            ..default()
        };
        for i in 0..capsula().cosas.len() {
            c.delante = Some(Delante::Cosa(i));
            let (id, _) = que_hacer(&p, &c).unwrap_or_default();
            c.coste = (
                id.into(),
                if id.is_empty() {
                    0
                } else {
                    capsula().coste(&p, id)
                },
            );
            let d = que_se_lee(&p, &c);
            assert!(!d.nombre.is_empty());
            let todo = format!("{}{}{}", d.nombre, d.hacer, d.cuesta);
            assert!(!todo.chars().any(|c| c.is_ascii_digit()), "{todo}");
        }
        p.explorar("miro_la_abertura");
        assert!(lo_de_arriba(&p).contains("En casa: "));
    }

    #[test]
    fn la_hoja_ensena_lo_suelto_y_lo_que_no_encaja_sin_decir_cual_va() {
        let mut p = partida();
        p.explorar("reviso_la_consola");
        p.explorar("mensajes_desordenados");
        let paneles = Paneles::en_la_hoja(HOJA);
        let mut c = Cabina::default();
        let (izquierda, derecha) = paginas(&p, &paneles, &c);
        assert!(izquierda.contains("El cordel está vacío"));
        assert!(derecha.starts_with("Sin atar\n» "));
        assert!(derecha.contains("¿Va éste ahora?"));
        c.aviso = "Falta algo.".into();
        assert!(paginas(&p, &paneles, &c).1.ends_with("Falta algo."));
        assert_eq!(cuantos(&p), 3);
    }
}
