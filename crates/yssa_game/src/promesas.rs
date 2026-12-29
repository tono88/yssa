//! «Lo que prometí», visto y jugado: la lista del narrador, la tarjeta de
//! cada persona y el rato que se pasa con ella.
//!
//! Qué toca y cuándo lo decide `yssa_core::promesas`; las reglas de cada
//! rato están en `yssa_core::ratos`, los textos en
//! `assets/progresion/promesas.ron` y las láminas en `assets/arte/promesas`
//! (las pinta `tools/arte/promesas.py`).
//!
//! Se empieza con `F` junto a la persona. Mientras dura, el mundo se para
//! como en la pausa y todo se pinta encima con su propia cámara, en una hoja
//! de 1280 × 720 que se ajusta a la ventana. Cada cuadro dice entero lo que
//! se ve (`escena`), y unos cuantos sprites y letras fijos lo enseñan.
//!
//! Al resto de la gente se la presenta con una nota al margen la primera
//! vez que habla. Para probar: `?promesas=0` quita la lista, `?promesas=1`
//! la saca empiece donde se empiece, `?rato=<id>` va directo a una promesa
//! y `?rato=mesa` a la comida; `?promesas=lista` se salta la mañana. Estado en `window.yssa_promesas`.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use bevy::camera::visibility::RenderLayers;
use bevy::input::ButtonState;
use bevy::input::keyboard::KeyboardInput;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::sprite::Anchor;
use bevy::text::TextBounds;
use bevy::window::WindowFocused;
use yssa_core::partida::Partida;
use yssa_core::promesas::{self, Ofrece, Promesa, Promesas, Toca};
use yssa_core::ratos::{self, Eco, Jugada, Rato, Tecla};
use yssa_core::vida::nombre;

use crate::interfaz::{Letra, Movimiento, Pausa, Piezas};
use crate::sonido::{Efecto, QueSuene};
use crate::teclas::Pulsadas;
use crate::valle::{
    Bitacora, Dialogo, Juego, MapaDelValle, Paneles, TECLA_DE_HACER, Vista, parametro,
};

const DATOS: &str = include_str!("../../../assets/progresion/promesas.ron");
const OBJETOS: &str = include_str!("../../../assets/arte/promesas/objetos.ron");

pub(crate) fn lista() -> &'static Promesas {
    static LEIDA: LazyLock<Promesas> = LazyLock::new(|| {
        Promesas::leer(DATOS).unwrap_or_else(|e| panic!("assets/progresion/promesas.ron: {e}"))
    });
    &LEIDA
}

/// Dónde está cada objeto en su hoja: x, y, ancho y alto.
fn objetos() -> &'static BTreeMap<String, (f32, f32, f32, f32)> {
    static LEIDOS: LazyLock<BTreeMap<String, (f32, f32, f32, f32)>> = LazyLock::new(|| {
        ron::from_str(OBJETOS).unwrap_or_else(|e| panic!("assets/arte/promesas/objetos.ron: {e}"))
    });
    &LEIDOS
}

/// La capa y el orden de la cámara: por encima de la del roce, que nunca
/// sale a la vez.
const CAPA: usize = 13;
const ORDEN: isize = 21;
/// La hoja en la que se coloca todo.
const HOJA: Vec2 = Vec2::new(1280.0, 720.0);
/// Lo que hay que esperar para que una pulsación pase página: la tecla con
/// la que se llegó no debe pasarla.
const RESPIRO_S: f32 = 0.35;
/// Lo que se queda a la vista un rato recién acabado.
const ACABADO_S: f32 = 1.1;
/// A quien lleva tanto con un rato se le ofrece que lo acabe el otro.
const SE_OFRECE_S: f32 = 60.0;
const PASO_MAXIMO: f32 = 1.0 / 30.0;
/// Lo que se ve la nota de quien acaba de tomar la palabra.
const NOTA_S: f32 = 9.0;

#[derive(Debug, Clone, Default)]
enum Fase {
    #[default]
    Nada,
    /// Abrir los ojos en la cama, frase a frase.
    Despertar(usize),
    /// Quién soy yo.
    Yo,
    /// La lista. Con una promesa, la que se acaba de tachar.
    Lista(Option<usize>),
    /// Quién es, qué dice y qué quiere.
    Tarjeta(usize),
    /// Lo que se habla antes de ponerse a ello, línea a línea.
    Antes(usize, usize),
    /// Cómo se hace.
    Como(usize),
    Jugando(usize),
    /// Lo que se dice al acabar, línea a línea.
    Cierre(usize, usize),
    Mesa,
}

#[derive(Resource, Default)]
pub(crate) struct Visita {
    fase: Fase,
    /// Lo que lleva esta página.
    t: f32,
    jugada: Option<Jugada>,
    /// Lo que se lleva jugando, y lo que hace que se acabó.
    jugado: f32,
    acabada: Option<f32>,
    /// Lo último que salió mal, dicho en palabras, y lo que le queda.
    aviso: Option<(&'static str, f32)>,
    brilla: f32,
    tiembla: f32,
    teclas: Vec<KeyCode>,
    /// La lista se abre por primera vez: se puede guardar en el bolsillo.
    primera: bool,
    /// A quién se señala en la lista, por su sitio en `promesas`.
    cual: usize,
    semilla: u32,
}

impl Visita {
    /// Con el mundo parado.
    pub(crate) fn en_curso(&self) -> bool {
        !matches!(self.fase, Fase::Nada)
    }

    fn a(&mut self, fase: Fase) {
        self.fase = fase;
        self.t = 0.0;
        self.teclas.clear();
    }

    /// La lista, con el dedo en quien toca.
    fn sacar(&mut self, tachada: Option<usize>, p: &Partida) {
        let toca = lista().siguiente(&p.mundo).map(|q| q.id.as_str());
        self.cual = lista()
            .promesas
            .iter()
            .position(|q| Some(q.id.as_str()) == toca)
            .unwrap_or(0);
        self.a(Fase::Lista(tachada));
    }

    fn poner_a_jugar(&mut self, i: usize) {
        self.semilla = self.semilla.wrapping_add(1);
        self.jugada = Some(Jugada::nueva(lista().promesas[i].rato, self.semilla));
        self.jugado = 0.0;
        self.acabada = None;
        self.aviso = None;
    }

    fn hacia(&self) -> (f32, f32) {
        let pulsa = |a, b| f32::from(self.teclas.contains(&a) || self.teclas.contains(&b));
        (
            pulsa(KeyCode::KeyD, KeyCode::ArrowRight) - pulsa(KeyCode::KeyA, KeyCode::ArrowLeft),
            pulsa(KeyCode::KeyW, KeyCode::ArrowUp) - pulsa(KeyCode::KeyS, KeyCode::ArrowDown),
        )
    }
}

fn tecla_de(k: KeyCode) -> Option<Tecla> {
    Some(match k {
        KeyCode::KeyA | KeyCode::ArrowLeft => Tecla::Izquierda,
        KeyCode::KeyD | KeyCode::ArrowRight => Tecla::Derecha,
        KeyCode::KeyW | KeyCode::ArrowUp => Tecla::Arriba,
        KeyCode::KeyS | KeyCode::ArrowDown => Tecla::Abajo,
        KeyCode::KeyF | KeyCode::KeyE | KeyCode::Enter | KeyCode::Space => Tecla::Hacer,
        _ => return None,
    })
}

// --- cuándo ---------------------------------------------------------------------

/// Si en este círculo hay lista: solo en el Valle de antes de medir nada.
fn hay_lista(p: &Partida) -> bool {
    p.guion.circulo == 0
}

/// Lo que se ofrece con la tecla de hacer, si es de la lista.
pub(crate) fn a_mano(p: &Partida) -> Option<Ofrece<'static>> {
    hay_lista(p).then(|| lista().a_mano(&p.mundo)).flatten()
}

/// Lo que dice el aviso de la tecla.
pub(crate) fn accion(o: &Ofrece) -> String {
    match o {
        Ofrece::Promesa(p) => p
            .accion
            .clone()
            .unwrap_or_else(|| format!("Hablar con {}", nombre(&p.quien))),
        Ofrece::Mesa(m) => m.accion.clone(),
    }
}

/// Lo que la lista manda hacer ahora, para quien lleva el objetivo.
pub(crate) fn toca(p: &Partida) -> Option<Toca<'static>> {
    hay_lista(p).then(|| lista().toca(&p.mundo)).flatten()
}

/// Lo que queda por cumplir, para la hoja de encargos.
pub(crate) fn pendientes(p: &Partida) -> Vec<String> {
    if !hay_lista(p) || !p.mundo.hechos.contains(promesas::EMPEZADA) {
        return Vec::new();
    }
    lista()
        .renglones(&p.mundo)
        .into_iter()
        .filter(|(_, hecha)| !hecha)
        .map(|(texto, _)| format!("{texto}."))
        .collect()
}

/// Qué es del narrador, para su hoja del cuaderno: a quien ya se presentó.
pub(crate) fn quien_es(p: &Partida, quien: &str) -> Option<&'static str> {
    promesas::conocido(&p.mundo, quien)
        .then(|| lista().gente.get(quien))
        .flatten()
        .map(|t| t.es.as_str())
}

/// Una partida que acaba de empezar: el primer día, a primera hora.
fn es_nueva(p: &Partida) -> bool {
    let i = p.instante();
    hay_lista(p) && i.semana == 0 && i.dia.indice() == 0 && i.hora.0 < 9
}

/// Si aún no ha visitado a nadie y la historia grande espera.
pub(crate) fn antes_de_la_historia(p: &Partida) -> bool {
    hay_lista(p) && lista().antes_de_la_historia(&p.mundo)
}

/// Lo que lleva puesto una partida que empieza: amanece en la cama. Hay que
/// decidirlo antes del primer cuadro, o la historia grande se adelanta.
pub(crate) fn amanecer(p: &mut Partida) {
    if !hay_lista(p) {
        return;
    }
    let quiere = match parametro("promesas").as_deref() {
        Some("0") => return,
        Some("lista") => return lista().empezar(&mut p.mundo),
        Some(_) => true,
        None => es_nueva(p) && !crate::guardado::de_prueba(),
    };
    if quiere {
        lista().amanecer(&mut p.mundo);
    }
}

/// Saca la lista al empezar y la aparta cuando la historia pone fechas.
/// También abre lo que pida quien prueba.
fn sacar_la_lista(
    vista: Res<Vista>,
    pausa: Res<Pausa>,
    portada: Res<crate::portada::Portada>,
    perfil: Res<crate::grieta::Perfil>,
    paneles: Res<Paneles>,
    dialogo: Res<Dialogo>,
    interiores: Res<crate::interiores::Interiores>,
    mut hojas: ResMut<crate::hojas::Hojas>,
    mut juego: ResMut<Juego>,
    mut visita: ResMut<Visita>,
    mut pedido: Local<Option<Option<String>>>,
) {
    let circulo = juego.partida.guion.circulo;
    if lista().se_pasa(&juego.partida.mundo, circulo) {
        lista().guardar(&mut juego.partida.mundo);
    }
    let p = &juego.partida;
    if visita.en_curso()
        || pausa.abierta
        || portada.activa()
        || !crate::inercia::a_lo_suyo(p, &vista, &paneles, &dialogo, &perfil)
    {
        return;
    }
    // Una sola vez, y ya dentro: antes no se sabe qué partida es.
    let pedido = pedido.get_or_insert_with(|| parametro("rato"));
    if let Some(cual) = pedido.take() {
        lista().empezar(&mut juego.partida.mundo);
        if cual == "mesa" {
            visita.a(Fase::Mesa);
        } else if let Some(i) = lista().promesas.iter().position(|p| p.id == cual) {
            visita.a(Fase::Tarjeta(i));
        }
        return;
    }
    if hay_lista(p) && lista().en_la_cama(&p.mundo) {
        interiores.a_su_cama(&mut hojas);
        visita.a(Fase::Despertar(0));
    } else if parametro("promesas").as_deref() == Some("lista")
        && !p.mundo.hechos.contains(promesas::DESPIERTO)
    {
        juego
            .partida
            .mundo
            .hechos
            .insert(promesas::DESPIERTO.into());
        visita.primera = true;
        visita.sacar(None, &juego.partida);
    }
}

/// `F` junto a quien se le prometió algo.
fn empezar_visita(
    pulsadas: Res<Pulsadas>,
    vista: Res<Vista>,
    paneles: Res<Paneles>,
    dialogo: Res<Dialogo>,
    perfil: Res<crate::grieta::Perfil>,
    juego: Res<Juego>,
    mut visita: ResMut<Visita>,
    mut suena: ResMut<QueSuene>,
) {
    if !pulsadas.una(TECLA_DE_HACER)
        || visita.en_curso()
        || !crate::inercia::se_puede_hacer_algo(&juego.partida, &vista, &paneles, &dialogo, &perfil)
    {
        return;
    }
    let fase = match a_mano(&juego.partida) {
        Some(Ofrece::Promesa(p)) => {
            let Some(i) = lista().promesas.iter().position(|q| q.id == p.id) else {
                return;
            };
            Fase::Tarjeta(i)
        }
        Some(Ofrece::Mesa(_)) => Fase::Mesa,
        None => return,
    };
    suena.0.push(Efecto::Pagina);
    visita.a(fase);
}

// --- cómo va --------------------------------------------------------------------

/// Lo que se dice de un fallo, si hay que decirlo.
fn por_que_no(j: &Jugada) -> Option<&'static str> {
    Some(match j {
        Jugada::Panal(p) if p.noa == ratos::Noa::Tranquila => "Eso todavía no.",
        Jugada::Panal(_) => "Así no se deja. Hazle una cara.",
        Jugada::Ollas(_) => "Se ha subido. Orla baja un poco el fuego.",
        Jugada::Mecer(m) if m.tiempo().0 == 3 => "Ese era el silencio.",
        Jugada::Mecer(_) => "Más despacio. Con el compás.",
        Jugada::Tazas(t) => match t.a_mano().map(|i| t.cosas[i]) {
            Some(c) if !c.taza => "Eso no es una taza.",
            _ => "Esa ya la conté.",
        },
        Jugada::Bomba(_) => "«Esa está bien.»",
        Jugada::Pared(_) => "«Por ahí no. Mira otra vez.»",
        Jugada::Silla(_) => "Todavía baila.",
        Jugada::Vigilante(_) | Jugada::Papeles(_) => return None,
    })
}

fn sonido_de(eco: Eco, rato: Rato) -> Efecto {
    match eco {
        Eco::Paso if rato == Rato::Papeles => Efecto::Pagina,
        Eco::Paso => Efecto::Boton,
        Eco::Bien if rato == Rato::Mecer => Efecto::Latido,
        Eco::Bien if rato == Rato::Bomba => Efecto::Bomba,
        Eco::Bien => Efecto::Nudo,
        Eco::Mal => Efecto::NoEncaja,
        Eco::Pulso if rato == Rato::Mecer => Efecto::SeApoya,
        Eco::Pulso => Efecto::PasoEnRoca,
        Eco::Cambia if rato == Rato::Panal => Efecto::Latido,
        Eco::Cambia => Efecto::Nota,
    }
}

pub(crate) fn llevar(
    real: Res<Time<Real>>,
    pausa: Res<Pausa>,
    mapa: Res<MapaDelValle>,
    mut tiempo: ResMut<Time<Virtual>>,
    mut visita: ResMut<Visita>,
    mut eventos: MessageReader<KeyboardInput>,
    mut focos: MessageReader<WindowFocused>,
    mut pulsadas: ResMut<Pulsadas>,
    mut teclado: ResMut<ButtonInput<KeyCode>>,
    mut juego: ResMut<Juego>,
    mut bitacora: ResMut<Bitacora>,
    mut dialogo: ResMut<Dialogo>,
    mut paneles: ResMut<Paneles>,
    mut suena: ResMut<QueSuene>,
) {
    let v = &mut *visita;
    if !v.en_curso() {
        eventos.clear();
        focos.clear();
        return;
    }
    let se_fue = focos.read().any(|f| !f.focused);
    if pausa.abierta || se_fue {
        eventos.clear();
        v.teclas.clear();
        return;
    }
    let mut pulsa: Vec<KeyCode> = Vec::new();
    for t in eventos.read() {
        v.teclas.retain(|k| *k != t.key_code);
        if t.state == ButtonState::Pressed {
            v.teclas.push(t.key_code);
            if !t.repeat {
                pulsa.push(t.key_code);
            }
        }
    }
    tiempo.pause();
    pulsadas.vaciar();
    teclado.reset_all();
    let dt = real.delta_secs().min(0.1);
    v.t += dt;
    v.brilla = (v.brilla - dt * 2.2).max(0.0);
    v.tiembla = (v.tiembla - dt * 2.8).max(0.0);
    if let Some((_, queda)) = &mut v.aviso {
        *queda -= dt;
        if *queda <= 0.0 {
            v.aviso = None;
        }
    }
    let listo = v.t > RESPIRO_S;
    let sigue = listo && pulsa.iter().any(|k| tecla_de(*k) == Some(Tecla::Hacer));
    let deja = listo && pulsa.contains(&KeyCode::KeyX);
    match v.fase.clone() {
        Fase::Nada => {}
        Fase::Despertar(n) if sigue => {
            if n + 1 < lista().despierta.len() {
                v.a(Fase::Despertar(n + 1));
            } else {
                suena.0.push(Efecto::Pagina);
                v.a(Fase::Yo);
            }
        }
        Fase::Yo if sigue => {
            juego
                .partida
                .mundo
                .hechos
                .insert(promesas::DESPIERTO.into());
            v.a(Fase::Nada);
            tiempo.unpause();
        }
        Fase::Lista(_) if deja && v.primera => {
            lista().guardar(&mut juego.partida.mundo);
            bitacora.anotar(
                "Me guardo la lista en el bolsillo. Quien quería hablar conmigo sigue en el cuaderno, en «Encargos»."
                    .into(),
            );
            v.primera = false;
            v.a(Fase::Nada);
            tiempo.unpause();
        }
        Fase::Lista(_) if sigue => {
            lista().elegir(v.cual, &mut juego.partida.mundo);
            v.primera = false;
            v.a(Fase::Nada);
            tiempo.unpause();
        }
        Fase::Lista(_) if listo => {
            let hay = lista().se_pueden(&juego.partida.mundo);
            for k in pulsa.iter().filter_map(|k| tecla_de(*k)) {
                let aqui = hay.iter().position(|i| *i == v.cual).unwrap_or(0);
                let otro = match k {
                    Tecla::Arriba => aqui.checked_sub(1),
                    Tecla::Abajo => Some(aqui + 1),
                    _ => None,
                };
                if let Some(i) = otro.and_then(|o| hay.get(o)) {
                    v.cual = *i;
                    suena.0.push(Efecto::Boton);
                }
            }
        }
        Fase::Tarjeta(i) if sigue && !lista().promesas[i].antes.is_empty() => {
            suena.0.push(Efecto::Pagina);
            v.a(Fase::Antes(i, 0));
        }
        Fase::Antes(i, n) if sigue && n + 1 < lista().promesas[i].antes.len() => {
            v.a(Fase::Antes(i, n + 1));
        }
        Fase::Tarjeta(i) | Fase::Antes(i, _) if sigue => {
            suena.0.push(Efecto::Pagina);
            v.poner_a_jugar(i);
            v.a(Fase::Como(i));
        }
        Fase::Tarjeta(_) | Fase::Antes(..) | Fase::Como(_) if deja => {
            v.a(Fase::Nada);
            tiempo.unpause();
        }
        Fase::Como(i) if sigue => {
            v.a(Fase::Jugando(i));
        }
        Fase::Jugando(i) => jugar(v, i, dt, &pulsa, deja, &mut tiempo, &mut suena),
        Fase::Cierre(i, linea) if sigue => {
            let p = &lista().promesas[i];
            if linea + 1 < p.cierra.len() {
                v.a(Fase::Cierre(i, linea + 1));
                return;
            }
            let partida = &mut juego.partida;
            if let Some(Jugada::Vigilante(j)) = &v.jugada {
                for (n, parte) in j.partes.iter().enumerate() {
                    partida
                        .mundo
                        .claves
                        .insert(format!("vig_{n}"), *parte as i32);
                }
            }
            lista().cumplir(&p.id, &mut partida.mundo);
            let sucesos = partida.avanzar(f64::from(p.minutos) * 60.0);
            crate::valle::contar(
                partida,
                &mapa.0,
                sucesos,
                &mut bitacora,
                &mut dialogo,
                Some(&mut paneles),
            );
            bitacora.anotar(format!("De mí: {}", p.de_mi));
            suena.0.push(Efecto::Nota);
            v.jugada = None;
            // Con lo de la mañana se recibe la lista.
            v.primera = p.al_empezar;
            v.sacar(Some(i), &juego.partida);
        }
        Fase::Mesa if sigue => {
            let partida = &mut juego.partida;
            lista().comer(&mut partida.mundo);
            let sucesos = partida.avanzar(f64::from(lista().mesa.minutos) * 60.0);
            crate::valle::contar(
                partida,
                &mapa.0,
                sucesos,
                &mut bitacora,
                &mut dialogo,
                Some(&mut paneles),
            );
            v.a(Fase::Nada);
            tiempo.unpause();
        }
        _ => {}
    }
}

fn jugar(
    v: &mut Visita,
    i: usize,
    dt: f32,
    pulsa: &[KeyCode],
    deja: bool,
    tiempo: &mut Time<Virtual>,
    suena: &mut QueSuene,
) {
    let rato = lista().promesas[i].rato;
    if deja {
        v.jugada = None;
        v.a(Fase::Nada);
        tiempo.unpause();
        return;
    }
    if let Some(t) = &mut v.acabada {
        *t += dt;
        if *t > ACABADO_S {
            v.a(Fase::Cierre(i, 0));
        }
        return;
    }
    v.jugado += dt;
    let hacia = v.hacia();
    let Some(j) = &mut v.jugada else {
        v.a(Fase::Nada);
        tiempo.unpause();
        return;
    };
    if v.jugado > SE_OFRECE_S && pulsa.contains(&KeyCode::KeyQ) {
        v.acabada = Some(0.0);
        suena.0.push(Efecto::VuelveLaLuz);
        return;
    }
    let mut ecos: Vec<Eco> = pulsa
        .iter()
        .filter_map(|k| tecla_de(*k))
        // La que cerró la explicación no es todavía del rato.
        .filter(|t| v.t > RESPIRO_S || *t != Tecla::Hacer)
        .filter_map(|t| {
            let eco = j.tecla(t);
            if eco == Some(Eco::Mal) {
                v.aviso = por_que_no(j).map(|a| (a, 1.8));
            }
            eco
        })
        .collect();
    let mut queda = dt;
    while queda > 0.0 {
        let paso = queda.min(PASO_MAXIMO);
        queda -= paso;
        if let Some(eco) = j.avanzar(paso, hacia) {
            if eco == Eco::Mal {
                v.aviso = por_que_no(j).map(|a| (a, 1.8));
            }
            ecos.push(eco);
        }
    }
    for eco in ecos {
        match eco {
            Eco::Bien => v.brilla = 1.0,
            Eco::Mal => v.tiembla = 1.0,
            _ => {}
        }
        suena.0.push(sonido_de(eco, rato));
    }
    if j.acabada() {
        v.acabada = Some(0.0);
        suena.0.push(Efecto::VuelveLaLuz);
    }
}

// --- lo que se ve ---------------------------------------------------------------

/// Qué se pinta.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Que {
    Lamina(&'static str),
    Objeto(&'static str),
    /// La cara de alguien y el cuadro de su retrato.
    Rostro(&'static str, usize),
    /// Alguien de espaldas, de pie o andando: el cuadro de su hoja.
    Figura(&'static str, usize),
    Color,
}

/// Un dibujo puesto en la hoja: el origen en el centro y la vertical sube.
#[derive(Debug, Clone, Copy)]
struct Estampa {
    que: Que,
    p: Vec2,
    giro: f32,
    /// Escala sobre su tamaño; para `Color`, el tamaño.
    s: Vec2,
    color: Color,
}

/// Unas letras puestas en la hoja.
#[derive(Clone)]
struct Rotulo {
    texto: String,
    p: Vec2,
    letra: Letra,
    px: f32,
    ancho: f32,
    color: Color,
    /// Alineado por la izquierda y desde arriba; si no, centrado en `p`.
    izquierda: bool,
}

#[derive(Default)]
struct Escena {
    estampas: Vec<Estampa>,
    rotulos: Vec<Rotulo>,
}

const TINTA: Color = Color::srgb(0.24, 0.15, 0.09);
const PALIDA: Color = Color::srgb(0.98, 0.94, 0.86);
const TEJA: Color = Color::srgb(0.68, 0.26, 0.20);

fn v2(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

impl Escena {
    fn poner(&mut self, que: Que, x: f32, y: f32, s: f32) -> &mut Estampa {
        self.estampas.push(Estampa {
            que,
            p: v2(x, y),
            giro: 0.0,
            s: Vec2::splat(s),
            color: Color::WHITE,
        });
        self.estampas.last_mut().expect("se acaba de poner")
    }

    fn objeto(&mut self, cual: &'static str, x: f32, y: f32, s: f32) -> &mut Estampa {
        self.poner(Que::Objeto(cual), x, y, s)
    }

    fn escribir(&mut self, texto: &str, x: f32, y: f32, letra: Letra, px: f32) -> &mut Rotulo {
        self.rotulos.push(Rotulo {
            texto: texto.to_owned(),
            p: v2(x, y),
            letra,
            px,
            ancho: 1100.0,
            color: TINTA,
            izquierda: false,
        });
        self.rotulos.last_mut().expect("se acaba de poner")
    }

    fn parrafo(
        &mut self,
        texto: &str,
        x: f32,
        y: f32,
        letra: Letra,
        px: f32,
        ancho: f32,
    ) -> &mut Rotulo {
        let r = self.escribir(texto, x, y, letra, px);
        r.izquierda = true;
        r.ancho = ancho;
        r
    }

    /// Un velo por encima de lo ya puesto.
    fn velar(&mut self, cuanto: f32) {
        let e = self.poner(Que::Color, 0.0, 0.0, 1.0);
        e.s = v2(4000.0, 3000.0);
        e.color = Color::srgba(0.17, 0.12, 0.13, cuanto);
    }

    /// Lo que se lee debajo de todo, con las teclas.
    fn pie(&mut self, texto: &str) {
        // La banda sigue hasta abajo, sea la ventana lo alta que sea.
        let e = self.poner(Que::Color, 0.0, -315.0 - 300.0, 1.0);
        e.s = v2(4000.0, 600.0);
        e.color = Color::srgba(0.17, 0.12, 0.13, 0.62);
        self.escribir(texto, 0.0, -338.0, Letra::Normal, 21.0).color = PALIDA;
    }
}

const NUMEROS: [&str; 12] = [
    "ninguna", "una", "dos", "tres", "cuatro", "cinco", "seis", "siete", "ocho", "nueve", "diez",
    "once",
];

fn lamina_de(rato: Rato) -> &'static str {
    match rato {
        Rato::Panal => "cambiador",
        Rato::Ollas => "cocina",
        Rato::Mecer => "rincon",
        Rato::Vigilante => "suelo",
        Rato::Tazas => "tazas",
        Rato::Bomba => "bomba",
        Rato::Papeles => "papeles",
        Rato::Pared => "pared",
        Rato::Silla => "silla",
    }
}

/// Quién tiene cara, con el nombre que vive para siempre.
fn cara(quien: &str) -> &'static str {
    crate::rostros::CON_ROSTRO
        .iter()
        .find(|q| **q == quien)
        .copied()
        .unwrap_or("narrador")
}

/// Lo que se enseña ahora mismo. `quieto` es «reducir movimiento».
fn escena(v: &Visita, p: &Partida, quieto: bool) -> Escena {
    let mut e = Escena::default();
    let t = if quieto { 0.0 } else { v.t };
    let entra = if quieto { 1.0 } else { (v.t / 0.3).min(1.0) };
    let l = lista();
    match &v.fase {
        Fase::Nada => {}
        Fase::Despertar(n) => al_despertar(&mut e, *n, v.t, quieto),
        Fase::Yo => {
            e.velar(0.82);
            let yo = &l.yo;
            let quien = yo.nombre.as_deref().unwrap_or("Yo");
            tarjeta(&mut e, "narrador", quien, &yo.es, &yo.apunte, t, quieto);
            e.pie("Enter  ir a desayunar");
        }
        Fase::Lista(tachada) => {
            e.velar(0.82);
            hoja_de_la_lista(&mut e, v, p, *tachada, entra, quieto);
        }
        Fase::Tarjeta(i) => {
            let q = &l.promesas[*i];
            if q.antes.is_empty() {
                e.poner(Que::Lamina(lamina_de(q.rato)), 0.0, 0.0, 1.0);
            } else {
                el_desayuno(&mut e, t, quieto, false);
            }
            e.velar(0.42);
            let ficha = &l.gente[&q.quien];
            let nombre = ficha.nombre.clone().unwrap_or_else(|| nombre(&q.quien));
            tarjeta(
                &mut e,
                cara(&q.quien),
                &nombre,
                &ficha.es,
                q.apunte.as_ref().unwrap_or(&ficha.apunte),
                t,
                quieto,
            );
            e.parrafo(
                &format!("«{}»", q.saluda),
                -90.0,
                -62.0,
                Letra::Normal,
                23.0,
                500.0,
            );
            e.pie(if q.antes.is_empty() {
                "Enter  echar una mano          X  dejarlo para otro rato"
            } else {
                "Enter  sentarse a la mesa          X  dejarlo para otro rato"
            });
        }
        Fase::Antes(i, n) => {
            let rie = l.promesas[*i].antes[..=*n].iter().any(|f| f.quien == "noa");
            el_desayuno(&mut e, t, quieto, rie);
            lo_dicho(&mut e, &l.promesas[*i].antes[*n], v.t, quieto);
        }
        Fase::Como(i) => {
            let q = &l.promesas[*i];
            if let Some(j) = &v.jugada {
                del_rato(&mut e, j, v, p, q, 0.0);
            }
            e.velar(0.3);
            e.objeto("tarjeta", 0.0, 10.0, 1.0).s = v2(0.86, 0.56);
            let como = e.escribir(&q.como, 0.0, 36.0, Letra::Mano, 28.0);
            como.ancho = 720.0;
            let teclas = e.escribir(&q.teclas, 0.0, -86.0, Letra::Normal, 21.0);
            teclas.color = TEJA;
            e.pie("Enter  empezar          X  dejarlo para otro rato");
        }
        Fase::Jugando(i) => {
            let q = &l.promesas[*i];
            if let Some(j) = &v.jugada {
                del_rato(&mut e, j, v, p, q, if quieto { 0.0 } else { v.jugado });
            }
            if let Some((aviso, _)) = v.aviso {
                e.objeto("tarjeta", 0.0, 312.0, 1.0).s = v2(0.62, 0.135);
                e.escribir(aviso, 0.0, 314.0, Letra::Mano, 25.0);
            }
            if v.jugado > SE_OFRECE_S {
                e.pie(&format!(
                    "{}          Q  que lo acabe {}",
                    q.teclas,
                    nombre(&q.quien)
                ));
            } else {
                e.pie(&q.teclas);
            }
        }
        Fase::Cierre(i, linea) => {
            let q = &l.promesas[*i];
            if let Some(j) = &v.jugada {
                del_rato(&mut e, j, v, p, q, 0.0);
            }
            e.velar(0.38);
            lo_dicho(&mut e, &q.cierra[*linea], v.t, quieto);
        }
        Fase::Mesa => la_mesa(&mut e, v, p, quieto),
    }
    // Lo que se mueve al equivocarse se mueve entero, y poco.
    if v.tiembla > 0.0 && !quieto {
        let d = (v.t * 70.0).sin() * v.tiembla * 5.0;
        for x in &mut e.estampas {
            x.p.x += d;
        }
    }
    e
}

/// Alguien dice algo: su cara, su nombre y la frase.
fn lo_dicho(e: &mut Escena, f: &promesas::Frase, t: f32, quieto: bool) {
    let quien = if f.quien.is_empty() {
        "narrador"
    } else {
        &f.quien
    };
    e.objeto("tarjeta", 0.0, -150.0, 1.0).s = v2(1.06, 0.5);
    let cuadro = crate::rostros::cuadro(t, quieto);
    if quien == "noa" {
        e.objeto("cara_1", -390.0, -148.0, 0.86);
    } else {
        e.poner(Que::Rostro(cara(quien), cuadro), -390.0, -142.0, 1.0);
    }
    let firma = match f.quien.as_str() {
        "" => String::new(),
        "narrador" => "Yo".to_owned(),
        q => nombre(q),
    };
    let alto = if firma.is_empty() { -84.0 } else { -110.0 };
    e.parrafo(&firma, -280.0, -66.0, Letra::Mano, 30.0, 700.0)
        .color = TEJA;
    e.parrafo(&f.texto, -280.0, alto, Letra::Normal, 24.0, 730.0);
    e.pie("Enter  seguir");
}

/// Desde la cama: los párpados se abren un poco más con cada frase.
fn al_despertar(e: &mut Escena, n: usize, t: f32, quieto: bool) {
    let frases = &lista().despierta;
    e.poner(Que::Lamina("alcoba"), 0.0, 0.0, 1.0);
    let parte = |n: usize| (n as f32 / frases.len() as f32).powf(1.4);
    let llega = if quieto { 1.0 } else { (t / 0.9).min(1.0) };
    // Abrir los ojos cuesta: se vuelven a cerrar un momento.
    let pesa = if quieto {
        0.0
    } else {
        (t * 1.3).sin().max(0.0) * 0.05
    };
    let abre = (parte(n) + (parte(n + 1) - parte(n)) * llega - pesa).clamp(0.0, 1.0);
    for (de_mas, alfa) in [(0.0, 0.93), (34.0, 0.5), (74.0, 0.3)] {
        let borde = if abre > 0.98 {
            1000.0
        } else {
            400.0 * abre - de_mas
        };
        for lado in [-1.0, 1.0] {
            let parpado = e.poner(Que::Color, 0.0, lado * (borde + 500.0), 1.0);
            parpado.s = v2(4000.0, 1000.0);
            parpado.color = Color::srgba(0.13, 0.08, 0.11, alfa);
        }
    }
    let f = &frases[n];
    e.objeto("tarjeta", 0.0, -218.0, 1.0).s = v2(0.94, 0.25);
    if f.quien.is_empty() {
        e.escribir(&f.texto, 0.0, -216.0, Letra::Mano, 29.0);
    } else {
        // Todavía no se la ve: es su voz, desde la cocina.
        e.escribir(&nombre(&f.quien), 0.0, -188.0, Letra::Mano, 25.0)
            .color = TEJA;
        e.escribir(&f.texto, 0.0, -230.0, Letra::Normal, 25.0);
    }
    e.pie(if n + 1 < frases.len() {
        "Enter  abrir los ojos"
    } else {
        "Enter  levantarme"
    });
}

/// Clara y Noa, al otro lado de la mesa.
fn el_desayuno(e: &mut Escena, t: f32, quieto: bool, rie: bool) {
    e.poner(Que::Lamina("desayuno"), 0.0, 0.0, 1.0);
    let c = crate::rostros::cuadro(t, quieto);
    e.poner(Que::Rostro("clara", c), -60.0, 92.0, 1.5);
    // Noa, en su brazo: la misma que luego se ve en la manta.
    let da_saltos = if rie {
        (t * 9.0).sin().abs() * 7.0
    } else {
        0.0
    };
    e.objeto("bebe_cuerpo", 128.0, -14.0 + da_saltos, 0.62);
    let cara = e.objeto(
        if rie { "cara_1" } else { "cara_0" },
        128.0,
        84.0 + da_saltos,
        0.66,
    );
    cara.giro = 0.08 * (t * 1.1).sin();
    e.poner(Que::Lamina("desayuno_mesa"), 0.0, 0.0, 1.0);
}

/// Noa en la manta, vista desde arriba, y lo que toca hacer.
fn a_noa(e: &mut Escena, j: &ratos::Panal, t: f32) {
    use ratos::Noa;
    const PASOS: [&str; 8] = [
        "S  bájale el pijama",
        "W  levántale las piernas",
        "A  límpiala por un lado",
        "D  y por el otro",
        "S  ponle debajo el limpio",
        "A  cierra un lado",
        "D  cierra el otro",
        "W  súbele el pijama",
    ];
    // Se retuerce entera, sobre la barriga.
    let (giro, lado) = match j.noa {
        Noa::Tranquila => ((t * 1.7).sin() * 0.015, 0.0),
        Noa::SeVa => (0.30 + (t * 7.0).sin() * 0.05, -46.0),
        Noa::SeLoPiensa(_) => (0.16, -24.0),
    };
    let eje = v2(10.0, 30.0);
    let parte = |e: &mut Escena, que: &'static str, x: f32, y: f32| {
        let p = eje + v2(lado, 0.0) + Vec2::from_angle(giro).rotate(v2(x, y));
        e.objeto(que, p.x, p.y, 1.12).giro = giro;
    };
    let patalea = (t * 5.0).sin() * 4.0;
    let limpio_puesto = (5..8).contains(&j.paso);
    match j.paso {
        0 | 8 => parte(e, "pantalon", 0.0, -168.0 + patalea * 0.4),
        2..=4 => {
            if j.paso == 4 {
                parte(e, "panal_2", 0.0, -108.0);
            }
            parte(e, "piernas_1", 0.0, -160.0 + patalea * 0.5);
            parte(
                e,
                if j.paso == 2 { "panal_0" } else { "panuelo" },
                match j.paso {
                    3 => -10.0,
                    4 => 10.0,
                    _ => 0.0,
                },
                -118.0,
            );
        }
        _ => parte(e, "piernas_0", 0.0, -178.0 + patalea),
    }
    if j.paso == 1 {
        parte(e, "panal_0", 0.0, -122.0);
    }
    if limpio_puesto {
        parte(e, "panal_1", 0.0, -122.0);
        if j.paso > 5 {
            parte(e, "cierre", -112.0, -96.0);
        }
        if j.paso > 6 {
            parte(e, "cierre", 112.0, -96.0);
        }
    }
    parte(e, "bebe_cuerpo", 0.0, 24.0);
    let cara = match j.noa {
        _ if j.risa < 1.0 || j.paso == 8 => "cara_1",
        Noa::SeVa => "cara_2",
        _ => "cara_0",
    };
    parte(e, cara, 0.0, 182.0);
    let (que, color) = match j.noa {
        Noa::Tranquila => (PASOS.get(j.paso).copied().unwrap_or("Ya está."), TINTA),
        Noa::SeVa => ("F  hazle una cara", TEJA),
        Noa::SeLoPiensa(_) => ("Se lo piensa…", TINTA),
    };
    e.objeto("tarjeta", -462.0, 120.0, 1.0).s = v2(0.345, 0.30);
    let r = e.escribir(que, -462.0, 124.0, Letra::Mano, 29.0);
    r.ancho = 280.0;
    r.color = color;
    if let Noa::SeLoPiensa(lleva) = j.noa {
        // La cara que se le pone: la de uno, torcida.
        let yo = e.poner(Que::Rostro("narrador", 0), 470.0, 70.0, 1.35);
        yo.giro = 0.32 * (lleva * 5.0).cos();
        yo.s.x *= 1.0 + 0.12 * (lleva * 9.0).sin();
    }
}

/// La cara grande a un lado; al otro, quién es y lo que hay apuntado.
fn tarjeta(
    e: &mut Escena,
    quien: &'static str,
    nombre: &str,
    es: &str,
    apunte: &str,
    t: f32,
    quieto: bool,
) {
    e.objeto("tarjeta", 0.0, 20.0, 1.0).s = v2(1.16, 1.06);
    e.objeto("cerco", -330.0, 26.0, 1.0).s = v2(1.5, 3.1);
    let e_cerco = e.estampas.last_mut().expect("el cerco");
    e_cerco.color = Color::srgb(0.90, 0.72, 0.48);
    let cuadro = crate::rostros::cuadro(t, quieto);
    e.poner(Que::Rostro(quien, cuadro), -330.0, 26.0, 1.65);
    e.parrafo(nombre, -90.0, 214.0, Letra::Mano, 50.0, 560.0)
        .color = TEJA;
    e.parrafo(es, -90.0, 150.0, Letra::Cursiva, 24.0, 560.0);
    e.parrafo(apunte, -90.0, 108.0, Letra::Mano, 27.0, 540.0);
}

fn hoja_de_la_lista(
    e: &mut Escena,
    v: &Visita,
    p: &Partida,
    tachada: Option<usize>,
    entra: f32,
    quieto: bool,
) {
    let l = lista();
    e.objeto("tarjeta", 0.0, 22.0, 1.0).s = v2(0.98, 1.26);
    e.escribir(&l.titulo, 0.0, 294.0, Letra::Mano, 44.0).color = TEJA;
    let sitios = l.de_la_lista().map(|(i, q)| (Some(i), q.quien.as_str()));
    let quienes = sitios.chain([(None, "narrador")]);
    let elige = !l.se_pueden(&p.mundo).is_empty();
    for (i, ((texto, hecha), (sitio, quien))) in
        l.renglones(&p.mundo).into_iter().zip(quienes).enumerate()
    {
        let y = 226.0 - 52.0 * i as f32;
        if elige && sitio == Some(v.cual) {
            let dedo = e.poner(Que::Color, -20.0, y, 1.0);
            dedo.s = v2(830.0, 48.0);
            dedo.color = Color::srgba(0.95, 0.74, 0.36, 0.36);
        }
        // A quien ya se conoce se le pone cara; a los demás, un hueco.
        if hecha || promesas::conocido(&p.mundo, quien) {
            e.poner(Que::Rostro(cara(quien), 0), -392.0, y, 0.25);
        } else {
            let hueco = e.objeto("aro", -392.0, y, 0.22);
            hueco.color = Color::srgba(0.72, 0.58, 0.44, 0.8);
        }
        let r = e.parrafo(texto, -352.0, y + 17.0, Letra::Mano, 27.0, 760.0);
        if hecha {
            r.color = Color::srgb(0.52, 0.43, 0.37);
            // El tachón se hace a la vista la primera vez.
            let cuanto = if tachada.is_some() && tachada == sitio && !quieto {
                ((v.t - 0.35) / 0.5).clamp(0.0, 1.0)
            } else {
                1.0
            };
            let largo = (texto.chars().count() as f32 * 11.4).min(720.0);
            let x = -356.0 + largo * cuanto / 2.0;
            e.objeto("tachon", x, y, 1.0).s = v2(largo * cuanto / 402.0, 0.9);
        }
    }
    let _ = entra;
    if let Some(i) = tachada {
        let de_mi = format!("De mí apunto: {}", l.promesas[i].de_mi);
        let r = e.escribir(&de_mi, 0.0, -238.0, Letra::Cursiva, 22.0);
        r.ancho = 840.0;
    }
    e.pie(match (elige, v.primera) {
        (false, _) => "Enter  seguir",
        (true, true) => {
            "W S  a quién          Enter  empezar por aquí          X  guardármela y andar a mi aire"
        }
        (true, false) => "W S  a quién          Enter  seguir por aquí          X  guardármela",
    });
}

/// La comida del domingo: cada cual en su sitio y uno libre en medio.
fn la_mesa(e: &mut Escena, v: &Visita, p: &Partida, quieto: bool) {
    let m = &lista().mesa;
    e.poner(Que::Lamina("mesa"), 0.0, 0.0, 1.0);
    // El dibujo de Ari, colgado en la pared.
    e.objeto("papel", 470.0, 236.0, 1.0).s = v2(0.78, 0.62);
    let partes: [usize; 4] = std::array::from_fn(|n| {
        p.mundo
            .claves
            .get(&format!("vig_{n}"))
            .copied()
            .unwrap_or(0) as usize
    });
    monstruo(e, v2(470.0, 232.0), 0.27, partes, 6);
    e.objeto("silla", 0.0, 0.0, 0.86);
    let sitios = [-520.0, -390.0, -260.0, -130.0, 130.0, 260.0, 390.0, 520.0];
    for (i, (quien, x)) in m.estan.iter().zip(sitios).enumerate() {
        let s = match quien.as_str() {
            "noa" => 0.62,
            "ari" => 0.8,
            _ => 1.0,
        };
        let cuadro = crate::rostros::cuadro(v.t + 1.0 + i as f32 * 0.7, quieto);
        e.poner(Que::Rostro(cara(quien), cuadro), x, -108.0 + 100.0 * s, s);
    }
    e.poner(Que::Lamina("mantel"), 0.0, 0.0, 1.0);
    e.objeto("tarjeta", 0.0, -243.0, 1.0).s = v2(1.34, 0.29);
    e.escribir(&m.titulo, 0.0, -198.0, Letra::Mano, 32.0).color = TEJA;
    let texto = e.escribir(&m.texto, 0.0, -258.0, Letra::Normal, 19.0);
    texto.ancho = 1100.0;
    e.pie("Enter  levantarme de la mesa");
}

/// El vigilante de Ari, con los ojos que ya tenga.
fn monstruo(e: &mut Escena, p: Vec2, s: f32, partes: [usize; 4], ojos: usize) {
    const CUERPOS: [&str; 3] = ["cuerpo_0", "cuerpo_1", "cuerpo_2"];
    const BOCAS: [&str; 3] = ["boca_0", "boca_1", "boca_2"];
    const BRAZOS: [&str; 3] = ["brazos_0", "brazos_1", "brazos_2"];
    const COLORES: [Color; 4] = [
        Color::srgb(0.95, 0.74, 0.30),
        Color::srgb(0.45, 0.65, 0.84),
        Color::srgb(0.53, 0.72, 0.42),
        Color::srgb(0.86, 0.45, 0.38),
    ];
    const OJOS: [(f32, f32); 6] = [
        (-66.0, 36.0),
        (66.0, 40.0),
        (0.0, 92.0),
        (-33.0, -17.0),
        (35.0, -15.0),
        (0.0, 36.0),
    ];
    let color = COLORES[partes[3].min(3)];
    e.objeto(BRAZOS[partes[2].min(2)], p.x, p.y - 4.0 * s, s)
        .color = color;
    e.objeto(CUERPOS[partes[0].min(2)], p.x, p.y, s).color = color;
    e.objeto(BOCAS[partes[1].min(2)], p.x, p.y - 62.0 * s, s * 0.9);
    for (x, y) in OJOS.iter().take(ojos) {
        e.objeto("ojo", p.x + x * s, p.y + y * s, s * 0.86);
    }
}

/// Lo que va de un rato: un hilo que se llena.
fn hilo(e: &mut Escena, va: f32) {
    let largo = 420.0;
    let fondo = e.poner(Que::Color, 0.0, -304.0, 1.0);
    fondo.s = v2(largo, 9.0);
    fondo.color = Color::srgba(0.17, 0.12, 0.13, 0.55);
    if va > 0.0 {
        let lleno = e.poner(Que::Color, -largo / 2.0 + largo * va / 2.0, -304.0, 1.0);
        lleno.s = v2(largo * va, 9.0);
        lleno.color = Color::srgb(0.95, 0.76, 0.40);
    }
}

/// La lámina de un rato, con sus cosas donde estén.
fn del_rato(e: &mut Escena, j: &Jugada, v: &Visita, p: &Partida, q: &Promesa, t: f32) {
    let _ = p;
    e.poner(Que::Lamina(lamina_de(q.rato)), 0.0, 0.0, 1.0);
    let cuadro = crate::rostros::cuadro(t + 1.0, t == 0.0);
    // Quien acompaña mira desde un rincón. Emil y Joel tienen su sitio.
    match j {
        Jugada::Tazas(_) => {
            e.poner(Que::Rostro(cara(&q.quien), cuadro), 540.0, 262.0, 0.95);
        }
        Jugada::Pared(_) => {}
        _ => {
            e.poner(Que::Rostro(cara(&q.quien), cuadro), -556.0, -222.0, 0.95);
        }
    }
    match j {
        Jugada::Panal(j) => a_noa(e, j, t),
        Jugada::Ollas(o) => {
            const OLLAS: [&str; 3] = ["olla_0", "olla_1", "olla_2"];
            for (i, olla) in OLLAS.iter().enumerate() {
                let c = o.calor[i];
                let x = -300.0 + 300.0 * i as f32;
                let baila = (t * 34.0 + i as f32).sin() * (c - 0.7).max(0.0) * 14.0;
                // El vapor sube más y más espeso.
                for k in 0..4 {
                    let f = (t * (0.35 + 0.5 * c) + k as f32 / 4.0 + i as f32 * 0.13).fract();
                    let nube = e.objeto("vapor", x, 60.0 + f * 190.0 * (0.5 + c), 0.0);
                    nube.p.x += (f * 5.0 + k as f32 + i as f32).sin() * 26.0;
                    nube.s = Vec2::splat(0.4 + 0.8 * f * c);
                    nube.color = Color::srgba(1.0, 1.0, 1.0, (1.0 - f) * c.min(1.0));
                }
                let cuerpo = e.objeto(olla, x + baila, -76.0, 0.96);
                let calienta = 1.0 - 0.28 * (c - 0.6).max(0.0) / 0.4;
                cuerpo.color = Color::srgb(1.0, calienta, calienta);
                if c > 0.68 {
                    let s = (c - 0.68) / 0.32;
                    let espuma = e.objeto("espuma", x + baila, -26.0, 0.0);
                    espuma.s = v2(0.7 + 0.2 * s, 0.25 + 0.65 * s);
                    // Primero asoma; luego cae por fuera.
                    espuma.p.y -= 34.0 * s;
                }
                if i == o.cual {
                    let vuelta = if o.media { t * 7.0 } else { t * 1.5 };
                    let ancho = if o.media { 46.0 } else { 14.0 };
                    let cuchara = e.objeto("cuchara", x + vuelta.sin() * ancho, 78.0, 1.0);
                    cuchara.giro = std::f32::consts::PI + vuelta.sin() * 0.16;
                    e.objeto("cerco", x, -34.0, 1.12).color = Color::srgb(1.0, 0.86, 0.50);
                    let dice = if o.media { "otra vuelta" } else { "" };
                    e.escribir(dice, x, 226.0, Letra::Mano, 30.0);
                }
            }
            hilo(e, o.hechas.min(1.0));
        }
        Jugada::Mecer(m) => {
            let (cual, lleva) = m.tiempo();
            let mece = (t * std::f32::consts::TAU / (ratos::TIEMPO_S * 4.0)).sin();
            let noa = e.objeto("noa", mece * 12.0, -120.0 + mece.abs() * 5.0, 1.22);
            noa.giro = mece * 0.045;
            let respira = 1.0 + 0.012 * (t * 1.7).sin();
            noa.s.y *= respira;
            for i in 0..4u32 {
                let x = -210.0 + 140.0 * i as f32;
                let toca = i == cual;
                let late = if toca {
                    1.0 + 0.3 * (1.0 - lleva)
                } else {
                    0.82
                };
                let aro = e.objeto("aro", x, 190.0, late * if i == 3 { 0.42 } else { 0.58 });
                aro.color = match (i, toca, m.eco) {
                    (_, true, Some((true, _))) => Color::srgb(1.0, 0.82, 0.42),
                    (_, true, Some((false, _))) => Color::srgb(0.90, 0.48, 0.40),
                    (3, _, _) => Color::srgba(0.80, 0.78, 0.95, if toca { 0.9 } else { 0.35 }),
                    (_, true, _) => Color::WHITE,
                    _ => Color::srgba(1.0, 0.94, 0.84, 0.5),
                };
                let dice = ["uno", "dos", "tres", "escúchala"][i as usize];
                let r = e.escribir(dice, x, 118.0, Letra::Mano, 26.0);
                r.color = if toca {
                    PALIDA
                } else {
                    PALIDA.with_alpha(0.55)
                };
            }
            hilo(e, m.calma.clamp(0.0, 1.0));
        }
        Jugada::Vigilante(j) => {
            let salta = if j.lo_acaba_ari() {
                (t * 9.0).sin().abs() * 6.0
            } else {
                0.0
            };
            monstruo(e, v2(206.0, 10.0 + salta), 1.25, j.partes, j.ojos());
            e.objeto("tarjeta", -420.0, 90.0, 1.0).s = v2(0.38, 0.62);
            if j.lo_acaba_ari() {
                let r = e.escribir(
                    "Ahora él.\nSaca la lengua para dibujar.",
                    -420.0,
                    90.0,
                    Letra::Mano,
                    27.0,
                );
                r.ancho = 300.0;
            } else {
                const PARTES: [&str; 4] = ["el cuerpo", "la boca", "los brazos", "el color"];
                for (i, parte) in PARTES.iter().enumerate() {
                    let y = 186.0 - 62.0 * i as f32;
                    let texto = if i == j.fila {
                        format!("‹  {parte}  ›")
                    } else {
                        (*parte).to_owned()
                    };
                    let r = e.escribir(&texto, -420.0, y, Letra::Mano, 30.0);
                    if i == j.fila {
                        r.color = TEJA;
                    }
                }
            }
        }
        Jugada::Tazas(m) => {
            const TAZAS: [&str; 3] = ["taza_0", "taza_1", "taza_2"];
            const OTRAS: [&str; 3] = ["cosa_0", "cosa_1", "cosa_2"];
            let cerca = m.a_mano();
            for (i, c) in m.cosas.iter().enumerate() {
                let cual = if c.taza { TAZAS[c.cual] } else { OTRAS[c.cual] };
                let s = if cerca == Some(i) { 0.98 } else { 0.88 };
                let cosa = e.objeto(cual, c.p.0, c.p.1 - 20.0, s);
                cosa.giro = (i as f32 * 1.9).sin() * 0.9;
                if c.contada {
                    cosa.color = Color::srgb(0.78, 0.74, 0.74);
                    e.objeto("marca", c.p.0 + 8.0, c.p.1 - 8.0, 0.8);
                }
            }
            e.objeto("mano", m.mano.0 + 14.0, m.mano.1 - 112.0, 0.86);
            let cuantas = NUMEROS[m.contadas().min(NUMEROS.len() - 1)];
            e.objeto("tarjeta", -500.0, 312.0, 1.0).s = v2(0.27, 0.14);
            e.escribir(
                &if m.contadas() == 0 {
                    "Aún no llevo ninguna".to_string()
                } else {
                    format!("Llevo {cuantas}")
                },
                -500.0,
                314.0,
                Letra::Mano,
                28.0,
            );
            if m.falta_la_suya() && v.aviso.is_none() {
                e.objeto("tarjeta", -20.0, 312.0, 1.0).s = v2(0.66, 0.14);
                e.escribir(
                    "Falta una, y en la mesa no queda ninguna.",
                    -20.0,
                    314.0,
                    Letra::Mano,
                    26.0,
                );
            }
        }
        Jugada::Bomba(b) => {
            for i in 0..ratos::AGUJAS {
                let x = -480.0 + 240.0 * i as f32;
                e.objeto("esfera", x, 40.0, 0.98);
                let giro = -b.aguja(i) * 0.95;
                // La aguja gira por su pie, que no es su centro.
                let pie = v2(x, 40.0);
                let aguja = e.objeto("aguja", 0.0, 0.0, 0.86);
                aguja.giro = giro;
                aguja.p = pie + Vec2::from_angle(giro).rotate(v2(0.0, 33.0));
                if i == b.cual {
                    let aro = e.objeto("aro", x, 40.0, 1.42);
                    aro.color = Color::srgb(1.0, 0.86, 0.50);
                    e.objeto("mano", x + 10.0, -150.0, 0.8);
                }
            }
            hilo(e, b.vuelta as f32 / 3.0);
        }
        Jugada::Papeles(j) => {
            const ANIOS: [&str; ratos::HOJAS] = [
                "Año\ncuarenta",
                "Año\nciento seis",
                "Sin fecha",
                "Año\ndoscientos treinta",
                "Año\ntrescientos doce",
                "Año\ncuatrocientos",
            ];
            for (i, hoja) in j.orden.iter().enumerate() {
                let x = -375.0 + 172.0 * i as f32;
                let mio = i == j.cual;
                let y = -110.0 + if mio && j.cogido { 46.0 } else { 0.0 };
                if mio {
                    let c = e.objeto("cerco", x, y - 6.0, 1.0);
                    c.s = v2(0.86, 2.5);
                    c.color = Color::srgb(1.0, 0.86, 0.50);
                }
                let viejo = 1.0 - *hoja as f32 / (ratos::HOJAS - 1) as f32;
                let papel = e.objeto("papel", x, y, 0.94);
                papel.color = Color::srgb(1.0, 1.0 - 0.22 * viejo, 1.0 - 0.58 * viejo);
                papel.giro = (*hoja as f32 * 2.3).sin() * 0.03;
                let r = e.escribir(ANIOS[*hoja], x, y + 62.0, Letra::Mano, 19.0);
                r.ancho = 150.0;
            }
            for (texto, x) in [("lo más viejo", -375.0), ("lo más nuevo", 485.0)] {
                e.escribir(texto, x, 52.0, Letra::Cursiva, 20.0).color = PALIDA;
            }
        }
        Jugada::Pared(j) => {
            let donde = |altura: usize| {
                v2(
                    j.columna(altura) as f32 * 150.0,
                    -258.0 + 96.0 * altura as f32,
                )
            };
            for fila in 1..=j.alto() {
                for col in -3..=3_i32 {
                    let k = (fila * 7) as f32 + col as f32;
                    let suelto = v2((k * 3.1).sin() * 16.0, (k * 5.7).cos() * 9.0);
                    let del_camino = col == j.columna(fila);
                    let mut sitio = v2(col as f32 * 150.0, -258.0 + 96.0 * fila as f32);
                    if !del_camino {
                        sitio += suelto;
                    }
                    e.objeto("agarre", sitio.x, sitio.y, 0.72).giro = (k * 1.3).sin() * 0.2;
                }
            }
            let sube = |e: &mut Escena, quien, altura: usize, aparte: f32| {
                let q = donde(altura);
                e.poner(
                    Que::Figura(quien, if altura == 0 { 0 } else { 1 + altura * 3 % 8 }),
                    q.x + if altura == 0 { aparte } else { 0.0 },
                    q.y + 14.0,
                    0.62,
                );
            };
            if let Some(altura) = j.joel() {
                e.objeto("aro", donde(altura).x, donde(altura).y, 0.6).color =
                    Color::srgb(1.0, 0.86, 0.50);
                sube(e, "narrador", 0, -90.0);
                sube(e, "joel", altura, 90.0);
                e.objeto("tarjeta", 0.0, 310.0, 1.0).s = v2(0.42, 0.14);
                e.escribir("Mira por dónde sube Joel", 0.0, 312.0, Letra::Mano, 28.0);
            } else {
                if let Some(altura) = j.ayuda() {
                    e.objeto("aro", donde(altura).x, donde(altura).y, 0.62);
                }
                let arriba = donde(j.alto());
                e.poner(
                    Que::Figura("joel", 0),
                    arriba.x + 80.0,
                    arriba.y + 66.0,
                    0.62,
                );
                sube(e, "narrador", j.va.min(j.alto()), 0.0);
                e.objeto("tarjeta", 0.0, 310.0, 1.0).s = v2(0.24, 0.14);
                e.escribir("Ahora tú", 0.0, 312.0, Letra::Mano, 28.0);
            }
        }
        Jugada::Silla(j) => la_silla(e, j, t),
    }
    if v.brilla > 0.0 && t > 0.0 {
        let luz = e.poner(Que::Color, 0.0, 0.0, 1.0);
        luz.s = v2(4000.0, 3000.0);
        luz.color = Color::srgba(1.0, 0.94, 0.72, 0.13 * v.brilla);
    }
}

/// La silla de más: cuatro patas de largo distinto y papel doblado debajo.
fn la_silla(e: &mut Escena, j: &ratos::Silla, t: f32) {
    const PLIEGUE: f32 = 16.0;
    // Dónde pisa cada pata: las dos de atrás, algo más arriba y adentro.
    const PIES: [(f32, f32); 4] = [
        (-150.0, -272.0),
        (-82.0, -222.0),
        (82.0, -222.0),
        (150.0, -272.0),
    ];
    let sube = (0..4)
        .map(|i| j.puesto[i] as i32 - j.falta[i] as i32)
        .max()
        .unwrap_or(0)
        .max(0) as f32
        * PLIEGUE;
    let baila = (t * 6.5).sin() * j.cojea() as f32 * 0.011;
    let asiento = v2(20.0, 14.0 + sube);
    let gira = |p: Vec2| asiento + Vec2::from_angle(baila).rotate(p - asiento);
    let pata = |e: &mut Escena, i: usize| {
        let (x, suelo) = PIES[i];
        let abajo = suelo + j.falta[i] as f32 * PLIEGUE + sube;
        let arriba = if i == 1 || i == 2 { -42.0 } else { -68.0 } + sube;
        for k in 0..j.puesto[i] {
            e.objeto("pliegue", 20.0 + x, suelo + (k as f32 + 0.5) * PLIEGUE, 0.8);
        }
        let medio = gira(v2(20.0 + x, (arriba + abajo) / 2.0));
        let dibujo = e.objeto("pata", medio.x, medio.y, 1.0);
        dibujo.s.y = (arriba - abajo) / 172.0;
        dibujo.giro = baila;
        if i == j.cual {
            let aro = e.objeto("cerco", 20.0 + x, suelo + 6.0, 0.62);
            aro.color = Color::srgb(1.0, 0.80, 0.40);
        }
    };
    pata(e, 1);
    pata(e, 2);
    let respaldo = gira(asiento + v2(0.0, 48.0));
    e.objeto("silla", respaldo.x, respaldo.y, 1.12).giro = baila;
    pata(e, 0);
    pata(e, 3);
}

// --- los sprites ----------------------------------------------------------------

#[derive(Component)]
struct CamaraDeLaVisita;
#[derive(Component)]
struct PuestoDeEstampa(usize);
#[derive(Component)]
struct PuestoDeRotulo(usize);

/// Los que hay: lo que más pide una escena, con holgura (lo mira una prueba).
const ESTAMPAS: usize = 72;
const ROTULOS: usize = 16;

/// Cuando ya se sabe lo que enseña la visita en este cuadro.
#[derive(SystemSet, Clone, PartialEq, Eq, Hash, Debug)]
pub(crate) struct VisitaPintada;

/// Si la lámina de la visita ya está cargada y tapa la ventana entera: el
/// mapa de debajo no se ve y no hace falta pintarlo.
#[derive(Resource, Default)]
pub(crate) struct LaminaPuesta(pub(crate) bool);

#[derive(Resource)]
struct Dibujos {
    objetos: Handle<Image>,
    laminas: HashMap<&'static str, Handle<Image>>,
    rostros: HashMap<&'static str, Handle<Image>>,
    figuras: HashMap<&'static str, Handle<Image>>,
}

fn preparar(mut commands: Commands, assets: Res<AssetServer>, piezas: Res<Piezas>) {
    let capa = RenderLayers::layer(CAPA);
    commands.spawn((
        Camera2d,
        Camera {
            order: ORDEN,
            is_active: false,
            clear_color: ClearColorConfig::None,
            ..default()
        },
        capa.clone(),
        CamaraDeLaVisita,
    ));
    for i in 0..ESTAMPAS {
        commands.spawn((
            Sprite::default(),
            Transform::default(),
            Visibility::Hidden,
            capa.clone(),
            PuestoDeEstampa(i),
        ));
    }
    for i in 0..ROTULOS {
        commands.spawn((
            Text2d::new(""),
            piezas.letra(&assets, Letra::Normal, 20.0),
            TextColor(TINTA),
            TextLayout::justify(Justify::Center),
            TextBounds::default(),
            Anchor::CENTER,
            Transform::default(),
            Visibility::Hidden,
            capa.clone(),
            PuestoDeRotulo(i),
        ));
    }
    commands.insert_resource(Dibujos {
        objetos: assets.load("arte/promesas/objetos.png"),
        laminas: HashMap::default(),
        rostros: HashMap::default(),
        figuras: HashMap::default(),
    });
}

/// La celda de un retrato y lo que de ella se enseña: cabeza y hombros.
fn recorte_del_rostro(cuadro: usize) -> Rect {
    let origen = v2((cuadro % 4) as f32 * 256.0, (cuadro / 4) as f32 * 320.0);
    Rect::from_corners(origen + v2(40.0, 12.0), origen + v2(216.0, 212.0))
}

impl Dibujos {
    /// La hoja de la que sale y el trozo que es.
    fn de(&mut self, que: Que, assets: &AssetServer) -> (Handle<Image>, Option<Rect>, Vec2) {
        match que {
            Que::Color => (Handle::default(), None, Vec2::ONE),
            Que::Lamina(n) => {
                let hoja = self
                    .laminas
                    .entry(n)
                    .or_insert_with(|| assets.load(format!("arte/promesas/{n}.png")));
                (hoja.clone(), None, v2(1440.0, 900.0))
            }
            Que::Objeto(n) => {
                let (x, y, w, h) = objetos()[n];
                let r = Rect::new(x, y, x + w, y + h);
                (self.objetos.clone(), Some(r), v2(w, h))
            }
            Que::Rostro(n, cuadro) => {
                let hoja = self
                    .rostros
                    .entry(n)
                    .or_insert_with(|| assets.load(format!("arte/retratos/retrato_{n}_web.png")));
                let r = recorte_del_rostro(cuadro);
                (hoja.clone(), Some(r), r.size())
            }
            Que::Figura(n, cuadro) => {
                let hoja = self
                    .figuras
                    .entry(n)
                    .or_insert_with(|| assets.load(crate::andar::hoja_de(n).0));
                let celda = crate::andar::celda(n, crate::andar::Vista::Espaldas, cuadro) as u32;
                let columnas = crate::andar::COLUMNAS_DE_ANDAR;
                let tam = crate::andar::medida_de_la_celda(n).as_vec2();
                let origen = v2((celda % columnas) as f32, (celda / columnas) as f32) * tam;
                let r = Rect::from_corners(origen, origen + tam);
                (hoja.clone(), Some(r), v2(200.0, 300.0))
            }
        }
    }
}

fn pintar(
    visita: Res<Visita>,
    mut lamina: ResMut<LaminaPuesta>,
    pausa: Res<Pausa>,
    juego: Res<Juego>,
    movimiento: Res<Movimiento>,
    assets: Res<AssetServer>,
    piezas: Res<Piezas>,
    mut dibujos: ResMut<Dibujos>,
    ventana: Query<&Window>,
    mut camara: Query<&mut Camera, With<CamaraDeLaVisita>>,
    mut estampas: Query<
        (
            &PuestoDeEstampa,
            &mut Transform,
            &mut Sprite,
            &mut Visibility,
        ),
        Without<PuestoDeRotulo>,
    >,
    mut rotulos: Query<(
        &PuestoDeRotulo,
        &mut Transform,
        &mut Text2d,
        &mut TextFont,
        &mut TextColor,
        &mut TextLayout,
        &mut TextBounds,
        &mut Anchor,
        &mut Visibility,
    )>,
) {
    let (Ok(mut camara), Ok(v)) = (camara.single_mut(), ventana.single()) else {
        return;
    };
    let activa = visita.en_curso() && !pausa.abierta;
    if camara.is_active != activa {
        camara.is_active = activa;
    }
    if !activa {
        return;
    }
    let cabe = (v.width() / HOJA.x).min(v.height() / HOJA.y);
    let que_se_ve = escena(&visita, &juego.partida, movimiento.reducido);
    let tapa = que_se_ve.estampas.first().is_some_and(|e| {
        matches!(e.que, Que::Lamina(_))
            && e.color.alpha() >= 1.0
            && assets.is_loaded(&dibujos.de(e.que, &assets).0)
    });
    if lamina.0 != tapa {
        lamina.0 = tapa;
        // Quien pinta primero, limpia.
        camara.clear_color = if tapa {
            ClearColorConfig::Custom(Color::BLACK)
        } else {
            ClearColorConfig::None
        };
    }
    for (i, mut tr, mut sprite, mut visible) in &mut estampas {
        let Some(e) = que_se_ve.estampas.get(i.0) else {
            visible.set_if_neq(Visibility::Hidden);
            continue;
        };
        let (hoja, trozo, tam) = dibujos.de(e.que, &assets);
        if sprite.image != hoja {
            sprite.image = hoja;
        }
        sprite.rect = trozo;
        // Las láminas tapan la ventana entera, sea como sea de ancha.
        let s = match e.que {
            Que::Lamina(_) => cabe.max(v.width() / tam.x).max(v.height() / tam.y),
            _ => cabe,
        };
        sprite.custom_size = Some(tam * e.s * s);
        sprite.color = e.color;
        tr.translation = (e.p * cabe).extend(i.0 as f32 * 0.1);
        tr.rotation = Quat::from_rotation_z(e.giro);
        visible.set_if_neq(Visibility::Inherited);
    }
    for (i, mut tr, mut texto, mut fuente, mut color, mut pone, mut caja, mut ancla, mut visible) in
        &mut rotulos
    {
        let Some(r) = que_se_ve.rotulos.get(i.0).filter(|r| !r.texto.is_empty()) else {
            visible.set_if_neq(Visibility::Hidden);
            continue;
        };
        let dice = crate::mando::en_pantalla(&r.texto);
        if texto.0 != *dice {
            texto.0 = dice.into_owned();
        }
        // Se escribe ya a su tamaño: estirada, la letra sale borrosa.
        let quiere = piezas.letra(&assets, r.letra, (r.px * cabe).max(9.0));
        if *fuente != quiere {
            *fuente = quiere;
        }
        color.set_if_neq(TextColor(r.color));
        let justifica = if r.izquierda {
            Justify::Left
        } else {
            Justify::Center
        };
        if pone.justify != justifica {
            pone.justify = justifica;
        }
        let ancho = Some(r.ancho * cabe);
        if caja.width != ancho {
            caja.width = ancho;
        }
        let desde = if r.izquierda {
            Anchor::TOP_LEFT
        } else {
            Anchor::CENTER
        };
        if *ancla != desde {
            *ancla = desde;
        }
        tr.translation = (r.p * cabe).round().extend(50.0);
        visible.set_if_neq(Visibility::Inherited);
    }
}

// --- la nota al margen ----------------------------------------------------------

/// Quién se está presentando al margen, y lo que lleva.
#[derive(Resource, Default)]
struct Nota {
    quien: Option<&'static str>,
    lleva: f32,
}

#[derive(Component)]
struct PapelDeLaNota;
#[derive(Component)]
struct CaraDeLaNota;
#[derive(Component)]
enum LetraDeLaNota {
    Nombre,
    Es,
    Apunte,
}

fn crear_la_nota(mut commands: Commands, assets: Res<AssetServer>, piezas: Res<Piezas>) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(20.0),
                top: Val::Percent(40.0),
                width: Val::Px(400.0),
                padding: UiRect::axes(Val::Px(20.0), Val::Px(14.0)),
                column_gap: Val::Px(14.0),
                align_items: AlignItems::Center,
                ..default()
            },
            Visibility::Hidden,
            crate::valle::SoloValle,
            PapelDeLaNota,
        ))
        .with_child(piezas.fondo(&assets, "rotulo_zona"))
        .with_children(|p| {
            p.spawn((
                Node {
                    width: Val::Px(88.0),
                    height: Val::Px(100.0),
                    flex_shrink: 0.0,
                    ..default()
                },
                ImageNode {
                    rect: Some(recorte_del_rostro(0)),
                    ..default()
                },
                CaraDeLaNota,
            ));
            p.spawn(Node {
                flex_direction: FlexDirection::Column,
                ..default()
            })
            .with_children(|c| {
                for (cual, letra, px) in [
                    (LetraDeLaNota::Nombre, Letra::Mano, 28.0),
                    (LetraDeLaNota::Es, Letra::Cursiva, 15.0),
                    (LetraDeLaNota::Apunte, Letra::Normal, 15.0),
                ] {
                    let color = if letra == Letra::Mano {
                        piezas.mano()
                    } else {
                        piezas.tinta()
                    };
                    c.spawn((
                        Text::new(""),
                        piezas.letra(&assets, letra, px),
                        TextColor(color),
                        cual,
                    ));
                }
            });
        });
}

/// La primera vez que alguien habla, quién es.
fn presentar_al_margen(
    time: Res<Time>,
    assets: Res<AssetServer>,
    vista: Res<Vista>,
    visita: Res<Visita>,
    paneles: Res<Paneles>,
    dialogo: Res<Dialogo>,
    mut juego: ResMut<Juego>,
    mut nota: ResMut<Nota>,
    mut papel: Query<&mut Visibility, With<PapelDeLaNota>>,
    mut cara_: Query<&mut ImageNode, With<CaraDeLaNota>>,
    mut letras: Query<(&LetraDeLaNota, &mut Text)>,
) {
    let a_la_vista = *vista == Vista::Valle
        && !visita.en_curso()
        && !paneles.cuaderno
        && !paneles.a_pantalla_limpia();
    if a_la_vista
        && let Some((quien, _)) = dialogo.voz()
        && let Some(t) = lista().por_presentar(&juego.partida.mundo, &quien)
    {
        promesas::conocer(&mut juego.partida.mundo, &quien);
        let quien = cara(&quien);
        *nota = Nota {
            quien: Some(quien),
            lleva: 0.0,
        };
        for (cual, mut texto) in &mut letras {
            texto.0 = match cual {
                LetraDeLaNota::Nombre => t.nombre.clone().unwrap_or_else(|| nombre(quien)),
                LetraDeLaNota::Es => t.es.clone(),
                LetraDeLaNota::Apunte => t.apunte.clone(),
            };
        }
        if let Ok(mut i) = cara_.single_mut() {
            i.image = assets.load(format!("arte/retratos/retrato_{quien}_web.png"));
        }
    }
    if nota.quien.is_some() && a_la_vista {
        nota.lleva += time.delta_secs();
        // Mientras siga hablando, la nota no se va.
        let habla = dialogo
            .voz()
            .is_some_and(|(q, _)| Some(q.as_str()) == nota.quien);
        if nota.lleva > NOTA_S && !habla {
            nota.quien = None;
        }
    }
    if let Ok(mut v) = papel.single_mut() {
        v.set_if_neq(if nota.quien.is_some() && a_la_vista {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

/// Para quien prueba desde fuera: `window.yssa_promesas`, en JSON.
fn publicar(visita: Res<Visita>, juego: Res<Juego>, nota: Res<Nota>, mut ultimo: Local<String>) {
    let l = lista();
    let (fase, id) = match &visita.fase {
        Fase::Nada => ("nada", ""),
        Fase::Despertar(_) => ("despertar", ""),
        Fase::Yo => ("yo", ""),
        Fase::Lista(_) => ("lista", ""),
        Fase::Tarjeta(i) => ("tarjeta", l.promesas[*i].id.as_str()),
        Fase::Antes(i, _) => ("antes", l.promesas[*i].id.as_str()),
        Fase::Como(i) => ("como", l.promesas[*i].id.as_str()),
        Fase::Jugando(i) => ("jugando", l.promesas[*i].id.as_str()),
        Fase::Cierre(i, _) => ("cierre", l.promesas[*i].id.as_str()),
        Fase::Mesa => ("mesa", ""),
    };
    let mundo = &juego.partida.mundo;
    let hechas = l.renglones(mundo).iter().filter(|(_, h)| *h).count();
    let estado = format!(
        r#"{{"fase":"{fase}","id":"{id}","va":{:.2},"hechas":{hechas},"guia":{},"nota":"{}"}}"#,
        visita.jugada.as_ref().map_or(0.0, Jugada::va),
        mundo.hechos.contains(promesas::GUIA),
        nota.quien.unwrap_or_default(),
    );
    if estado == *ultimo {
        return;
    }
    #[cfg(target_arch = "wasm32")]
    if let Some(w) = web_sys::window() {
        let _ = js_sys::Reflect::set(&w, &"yssa_promesas".into(), &estado.as_str().into());
    }
    *ultimo = estado;
}

pub struct PromesasPlugin;

impl Plugin for PromesasPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Visita>()
            .init_resource::<LaminaPuesta>()
            .init_resource::<Nota>()
            .add_systems(Startup, preparar)
            .add_systems(PostStartup, crear_la_nota)
            .add_systems(
                PreUpdate,
                llevar
                    .after(crate::teclas::leer)
                    .after(bevy::input::InputSystems)
                    .after(crate::inercia::llevar)
                    .after(crate::interfaz::atender_pausa),
            )
            .add_systems(
                Update,
                (
                    sacar_la_lista,
                    empezar_visita.before(crate::valle::hacer_lo_de_cada_dia),
                    presentar_al_margen.after(crate::valle::InterfazEscrita),
                    pintar.in_set(VisitaPintada),
                    publicar,
                )
                    .chain(),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Las fases por las que pasa una partida, con cada rato a medias.
    fn fases() -> Vec<Visita> {
        let mut v = vec![
            Fase::Despertar(0),
            Fase::Despertar(lista().despierta.len() - 1),
            Fase::Yo,
            Fase::Lista(None),
            Fase::Lista(Some(0)),
            Fase::Mesa,
        ];
        for (i, p) in lista().promesas.iter().enumerate() {
            v.extend([Fase::Tarjeta(i), Fase::Como(i), Fase::Jugando(i)]);
            v.extend((0..p.antes.len()).map(|n| Fase::Antes(i, n)));
            v.extend((0..p.cierra.len()).map(|n| Fase::Cierre(i, n)));
        }
        v.into_iter()
            .map(|fase| {
                let mut visita = Visita {
                    t: 1.0,
                    jugado: SE_OFRECE_S + 1.0,
                    aviso: Some(("Todavía baila.", 1.0)),
                    brilla: 1.0,
                    ..default()
                };
                if let Fase::Como(i) | Fase::Jugando(i) | Fase::Cierre(i, _) = fase {
                    visita.jugada = Some(Jugada::nueva(lista().promesas[i].rato, 3));
                }
                visita.fase = fase;
                visita
            })
            .collect()
    }

    #[test]
    fn todo_lo_que_se_pinta_cabe_y_existe() {
        let arte = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/arte");
        let mut p = crate::valle::juego_de_circulo(0).partida;
        for hechas in [false, true] {
            if hechas {
                lista().empezar(&mut p.mundo);
                for q in &lista().promesas {
                    lista().cumplir(&q.id, &mut p.mundo);
                }
                lista().comer(&mut p.mundo);
            }
            for mut v in fases() {
                // También a mitad de los ratos, que es cuando más hay.
                for _ in 0..200 {
                    let e = escena(&v, &p, false);
                    assert!(
                        e.estampas.len() <= ESTAMPAS,
                        "{:?}: {}",
                        v.fase,
                        e.estampas.len()
                    );
                    assert!(
                        e.rotulos.len() <= ROTULOS,
                        "{:?}: {}",
                        v.fase,
                        e.rotulos.len()
                    );
                    for x in &e.estampas {
                        match x.que {
                            Que::Objeto(n) => assert!(objetos().contains_key(n), "{n}"),
                            Que::Lamina(n) => {
                                assert!(arte.join(format!("promesas/{n}.png")).exists(), "{n}");
                            }
                            _ => {}
                        }
                    }
                    if let Some(j) = &mut v.jugada {
                        j.tecla(Tecla::Hacer);
                        j.avanzar(0.1, (0.3, 0.1));
                    } else {
                        break;
                    }
                }
            }
        }
    }

    #[test]
    fn la_lista_sale_en_una_partida_nueva_y_no_en_una_empezada() {
        let mut p = crate::valle::juego_de_circulo(0).partida;
        assert!(es_nueva(&p));
        assert!(pendientes(&p).is_empty() && toca(&p).is_none());
        lista().empezar(&mut p.mundo);
        assert_eq!(
            pendientes(&p).len(),
            lista().promesas.len(),
            "sin el desayuno, con la comida"
        );
        assert_eq!(toca(&p).unwrap().zona, "casa_orla");
        p.avanzar(3.0 * 3600.0);
        assert!(!es_nueva(&p));
        assert!(!es_nueva(&crate::valle::juego_de_circulo(1).partida));
    }

    #[test]
    fn una_partida_nueva_amanece_en_la_cama_y_sin_la_historia_grande() {
        let mut p = crate::valle::juego_de_circulo(0).partida;
        amanecer(&mut p);
        assert!(lista().en_la_cama(&p.mundo) && antes_de_la_historia(&p));
        assert_eq!(toca(&p).unwrap().zona, "casa_narrador");
        let cuentos = |s: Vec<yssa_core::partida::Suceso>| {
            s.iter()
                .any(|s| format!("{s:?}").contains("prologo_cuaderno"))
        };
        assert!(!cuentos(p.mover_a(Some("casa_narrador"))));
        lista().cumplir("desayuno", &mut p.mundo);
        lista().cumplir("tazas", &mut p.mundo);
        assert!(!antes_de_la_historia(&p));
        assert!(cuentos(p.mover_a(Some("casa_emil"))), "ya puede empezar");
        // A los demás círculos no les toca.
        let mut otra = crate::valle::juego_de_circulo(1).partida;
        amanecer(&mut otra);
        assert!(toca(&otra).is_none());
    }

    #[test]
    fn la_hoja_de_cada_cual_dice_quien_es_cuando_ya_se_le_conoce() {
        let mut p = crate::valle::juego_de_circulo(0).partida;
        lista().empezar(&mut p.mundo);
        assert!(quien_es(&p, "orla").is_none());
        lista().cumplir("ollas", &mut p.mundo);
        assert_eq!(quien_es(&p, "orla"), Some("La madre de Clara"));
    }

    #[test]
    fn todos_los_presentados_tienen_cara() {
        for q in lista().gente.keys() {
            assert_eq!(cara(q), q);
        }
        // Y a nadie con cara se le deja sin presentar, salvo a quien todavía
        // no toca conocer.
        for q in crate::rostros::CON_ROSTRO {
            assert!(
                lista().gente.contains_key(q) || ["narrador", "elin", "leira"].contains(&q),
                "{q}"
            );
        }
    }
}
