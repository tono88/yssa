//! Lo que en cada círculo no reconoce al narrador, visto y jugado.
//!
//! Las reglas del roce están en `yssa_core::inercia` y los textos en
//! `assets/progresion/inercia.ron`. Aquí se decide cuándo aparece y se pinta:
//!
//! - andando (círculos 1, 2 y 6), algo sale lejos y sigue los pasos del
//!   narrador un poco tarde. La pantalla se cierra y late según se acerca.
//!   Se le puede dejar atrás; si alcanza, empieza el roce;
//! - en la cápsula (3 a 5) no hay a dónde ir: se nota que viene y llega.
//!
//! Durante el roce el mundo se para como en la pausa: el tiempo del juego
//! no corre y ninguna tecla llega a nadie más. Se pinta encima de todo con
//! su propia cámara. Nunca sale con algo por leer, con el cuaderno abierto
//! ni con una cita esperando, y perderlo solo cuesta tiempo.
//!
//! En la pausa se elige «Amenazas: enteras, suaves o ninguna». Para probar:
//! `?inercia=0` las quita y `?encuentro=<círculo>` (o `<círculo>.<vuelta>`)
//! empieza en ese roce. Estado en `window.yssa_inercia`.

use std::f32::consts::{FRAC_PI_2, TAU};
use std::sync::LazyLock;

use bevy::camera::visibility::RenderLayers;
use bevy::input::ButtonState;
use bevy::input::keyboard::KeyboardInput;
use bevy::prelude::*;
use bevy::text::TextBounds;
use bevy::window::WindowFocused;
use yssa_core::inercia::{self, Cuerpo, Eco, Elemento, Fin, Inercia, Mando, Roce, Vuelve};
use yssa_core::partida::Partida;

use crate::andar::{COLUMNAS_DE_ANDAR, FILAS_DE_ANDAR, Mirada, TIEMPOS_DEL_PASO};
use crate::interfaz::{Letra, Movimiento, Pausa, Piezas};
use crate::sonido::{Efecto, QueSuene};
use crate::teclas::Pulsadas;
use crate::valle::{
    Bitacora, Dialogo, Juego, MapaDelValle, Narrador, Paneles, Vista, leyendo_balance, parametro,
};

const DATOS: &str = include_str!("../../../assets/progresion/inercia.ron");

fn datos() -> &'static Inercia {
    static LEIDO: LazyLock<Inercia> = LazyLock::new(|| {
        inercia::leer(DATOS).unwrap_or_else(|e| panic!("assets/progresion/inercia.ron: {e}"))
    });
    &LEIDO
}

/// La capa y el orden de la cámara del roce: por encima de todas.
const CAPA: usize = 12;
const ORDEN: isize = 20;

/// Rato tranquilo que tiene que pasar antes de que salga.
const CALMA_S: f32 = 5.0;
/// Entre un roce y el siguiente, como poco; y tras perder, menos: mientras
/// no lo reconozca, vuelve a por él.
const DESCANSO_S: f32 = 75.0;
const DESCANSO_AL_PERDER_S: f32 = 40.0;
/// A las tantas veces seguidas de perder se recuerda que se puede suavizar.
const PERDER_MUCHO: usize = 3;
/// Lo que ha de quedarle a una cita para que algo salga al paso: algo
/// más de lo que se pierde al quedarse fuera.
const MARGEN_DE_UNA_CITA_MIN: u64 = 180;
/// Lo que se ve venir en la cápsula.
const VIENE_S: f32 = 3.2;
/// Lo que ronda por el mapa antes de cansarse.
const RONDA_S: f32 = 55.0;
/// A qué distancia sale, a cuál alcanza y lo deprisa que va (px del mapa).
const SALE_A: f32 = 430.0;
const ALCANZA_A: f32 = 30.0;
const PASO_DE_LA_RONDA: f32 = 105.0;
/// Va a donde el narrador estaba hace este rato.
const TARDE_S: f32 = 1.6;
/// Lo que se queda en pantalla el final de un roce, si nadie lo pasa.
const FINAL_S: f32 = 7.0;
/// Quien no pulsa nada en la primera página acaba empezando igual.
const LECTURA_S: f32 = 40.0;
/// El paso más largo con que se mueve el roce de una vez.
const PASO_MAXIMO: f32 = 1.0 / 60.0;

/// Cuánto aprietan las amenazas: lo elige quien juega, en la pausa.
#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tension {
    Entera,
    Suave,
    Ninguna,
}

impl Tension {
    pub fn nombre(self) -> &'static str {
        match self {
            Tension::Entera => "enteras",
            Tension::Suave => "suaves",
            Tension::Ninguna => "ninguna",
        }
    }

    pub fn siguiente(&mut self) {
        *self = Tension::desde((*self as u8 + 1) % 3);
    }

    fn desde(n: u8) -> Tension {
        match n {
            1 => Tension::Suave,
            2 => Tension::Ninguna,
            _ => Tension::Entera,
        }
    }

    /// Lo que se afloja. Entera no regala nada: hay que hacerlo bien. Suave,
    /// un poco más cada vez que se pierde.
    fn blando(self, fallos: usize) -> f32 {
        match self {
            Tension::Suave => (0.5 + 0.2 * fallos as f32).min(1.0),
            _ => 0.0,
        }
    }
}

impl Default for Tension {
    fn default() -> Self {
        if parametro("inercia").as_deref() == Some("0") {
            return Tension::Ninguna;
        }
        Tension::desde(crate::guardado::opciones().amenazas.unwrap_or(0))
    }
}

/// Lo que ronda por el mapa.
#[derive(Debug, Clone)]
struct Ronda {
    p: Vec2,
    edad: f32,
    /// Por dónde ha ido el narrador: cuándo y dónde.
    pasos: Vec<(f32, Vec2)>,
}

impl Ronda {
    /// Un instante. Devuelve lo que le falta para alcanzar.
    fn seguir(&mut self, narrador: Vec2, dt: f32) -> f32 {
        self.edad += dt;
        self.pasos.push((self.edad, narrador));
        // Se queda con el último paso que ya es viejo, y los de después.
        while self.pasos.len() > 1 && self.pasos[1].0 <= self.edad - TARDE_S {
            self.pasos.remove(0);
        }
        let quiere = self.pasos[0].1 - self.p;
        self.p += quiere.clamp_length_max(PASO_DE_LA_RONDA * dt);
        (self.p.distance(narrador) - ALCANZA_A).max(0.0)
    }
}

#[derive(Debug, Clone, Default)]
enum Fase {
    #[default]
    Nada,
    /// Anda por el mapa detrás del narrador.
    Ronda(Ronda),
    /// En la cápsula: ya se nota.
    Viene(f32),
    /// Se lee qué es, con el mundo parado.
    Leyendo(f32),
    Roce,
    /// Se lee cómo acabó.
    Final(f32, Fin),
}

/// El roce en curso y lo que hace falta para pintarlo.
#[derive(Resource)]
pub(crate) struct Encuentro {
    fase: Fase,
    circulo: u8,
    vuelta: usize,
    roce: Option<Roce>,
    /// Lo que falta para que pueda salir otro, y lo que se lleva en calma.
    descanso: f32,
    calma: f32,
    /// Lo cerca que está lo que ronda, de 0 a 1.
    apremio: f32,
    teclas: Vec<KeyCode>,
    mirada: Mirada,
    andado: f32,
    /// Cuánto tiembla y cuánto brilla todavía por lo último que pasó.
    tiembla: f32,
    brilla: f32,
    latido: f32,
    semilla: u32,
    /// Lo que pide quien prueba: empezar en un roce.
    pedido: Option<(u8, usize)>,
    /// Acaba de perder: toca despertar en casa.
    despierta: bool,
}

impl Default for Encuentro {
    fn default() -> Self {
        Encuentro {
            fase: Fase::Nada,
            circulo: 0,
            vuelta: 0,
            roce: None,
            descanso: 0.0,
            calma: 0.0,
            apremio: 0.0,
            teclas: Vec::new(),
            mirada: Mirada::default(),
            andado: 0.0,
            tiembla: 0.0,
            brilla: 0.0,
            latido: 0.0,
            semilla: 1,
            despierta: false,
            pedido: parametro("encuentro").and_then(|p| leer_pedido(&p)),
        }
    }
}

/// `3` o `3.2`: el círculo y, si se dice, la vuelta (de 1 a 3).
fn leer_pedido(texto: &str) -> Option<(u8, usize)> {
    let (c, v) = texto.split_once('.').unwrap_or((texto, "1"));
    let circulo = c.trim().parse().ok().filter(|c| datos().de(*c).is_some())?;
    let vuelta: usize = v.trim().parse().ok()?;
    Some((circulo, vuelta.clamp(1, inercia::VUELTAS) - 1))
}

impl Encuentro {
    /// Con el mundo parado: se lee, se juega o se acaba.
    pub(crate) fn en_curso(&self) -> bool {
        matches!(self.fase, Fase::Leyendo(_) | Fase::Roce | Fase::Final(..))
    }

    fn mando(&self) -> Mando {
        let pulsa = |a, b| (self.teclas.contains(&a) || self.teclas.contains(&b)) as i8 as f32;
        Mando {
            hacia: (
                pulsa(KeyCode::KeyD, KeyCode::ArrowRight)
                    - pulsa(KeyCode::KeyA, KeyCode::ArrowLeft),
                pulsa(KeyCode::KeyW, KeyCode::ArrowUp) - pulsa(KeyCode::KeyS, KeyCode::ArrowDown),
            ),
            quieto: self.teclas.contains(&KeyCode::Space)
                || self.teclas.contains(&KeyCode::ShiftLeft)
                || self.teclas.contains(&KeyCode::ShiftRight),
        }
    }

    fn empezar(&mut self, circulo: u8, vuelta: usize) {
        self.circulo = circulo;
        self.vuelta = vuelta;
        self.roce = None;
        self.teclas.clear();
        self.apremio = 0.0;
        self.fase = Fase::Leyendo(0.0);
    }

    fn a_jugar(&mut self, elemento: Elemento, fallos: usize, tension: Tension) {
        let blando = tension.blando(fallos);
        self.semilla = self.semilla.wrapping_add(1);
        self.roce = Some(Roce::nuevo(elemento, self.vuelta, blando, self.semilla));
        self.mirada = Mirada::default();
        self.fase = Fase::Roce;
    }
}

/// Si al perder se despierta en casa. En la cápsula no hay más casa que el
/// asiento; y un roce pedido para probar, antes de que la historia llegue a
/// él, no saca a nadie de donde está.
fn vuelve_a_su_casa(partida: &Partida, circulo: u8) -> bool {
    datos()
        .toca(circulo, &partida.mundo)
        .is_some_and(|(a, _)| a.vuelve != Vuelve::Asiento)
        && partida.guion.circulo == circulo
}

/// Quien perdió despierta en su casa, detrás de un lavado del papel.
fn despertar(
    mut encuentro: ResMut<Encuentro>,
    juego: Res<Juego>,
    mapa: Res<MapaDelValle>,
    interiores: Res<crate::interiores::Interiores>,
    mut hojas: ResMut<crate::hojas::Hojas>,
    narrador: Query<&Transform, With<Narrador>>,
) {
    if !encuentro.despierta || hojas.cambiando() {
        return;
    }
    encuentro.despierta = false;
    let p = &juego.partida;
    let aqui = || {
        let n = narrador.single().ok()?;
        Some(crate::valle::a_px(&mapa.0, n.translation.truncate()))
    };
    let sitio = if !vuelve_a_su_casa(p, p.guion.circulo) {
        aqui().map(|px| (hojas.actual(), px))
    } else if crate::regreso::es(p) {
        hojas.llegada_a(crate::regreso::su_casa(p))
    } else {
        interiores
            .junto_a_su_cama()
            .map(|px| (crate::hojas::INTERIORES, px))
    };
    if let Some((hoja, px)) = sitio {
        hojas.ir_a_px(hoja, px);
    }
}

/// Lo que pasa en el Valle, para quien se quedó fuera: rato fuera de la
/// cápsula, días abajo dentro de ella.
fn cobrar(partida: &mut Partida, circulo: u8) -> Vec<yssa_core::partida::Suceso> {
    let Some(a) = datos().de(circulo) else {
        return Vec::new();
    };
    if vuelve_a_su_casa(partida, circulo) {
        // Ese rato lo pasa durmiendo en su casa, no donde perdió.
        partida.mundo.zona = Some(crate::regreso::su_casa(partida).into());
    }
    inercia::apuntar_fuera(&mut partida.mundo, circulo);
    if a.dias > 0 {
        *partida.mundo.claves.entry("dias_abajo".into()).or_insert(0) += a.dias;
    }
    crate::banco::laboratorio().perdonar_la_cuerda(partida, a.minutos);
    partida.avanzar(f64::from(a.minutos) * 60.0)
}

/// El roce, con el tiempo de verdad: el del juego está parado.
pub(crate) fn llevar(
    real: Res<Time<Real>>,
    pausa: Res<Pausa>,
    tension: Res<Tension>,
    mapa: Res<MapaDelValle>,
    mut tiempo: ResMut<Time<Virtual>>,
    mut encuentro: ResMut<Encuentro>,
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
    let e = &mut *encuentro;
    if !e.en_curso() {
        eventos.clear();
        focos.clear();
        return;
    }
    let se_fue = focos.read().any(|f| !f.focused);
    if pausa.abierta || se_fue {
        eventos.clear();
        e.teclas.clear();
        return;
    }
    let mut seguir = false;
    for t in eventos.read() {
        e.teclas.retain(|k| *k != t.key_code);
        if t.state == ButtonState::Pressed {
            e.teclas.push(t.key_code);
            seguir |=
                !t.repeat && matches!(t.key_code, KeyCode::Enter | KeyCode::KeyE | KeyCode::KeyF);
        }
    }
    tiempo.pause();
    pulsadas.vaciar();
    teclado.reset_all();
    let dt = real.delta_secs().min(0.1);
    e.tiembla = (e.tiembla - dt * 2.6).max(0.0);
    e.brilla = (e.brilla - dt * 2.0).max(0.0);
    let Some(amenaza) = datos().de(e.circulo) else {
        e.fase = Fase::Nada;
        return;
    };
    match e.fase.clone() {
        Fase::Leyendo(t) => {
            e.fase = Fase::Leyendo(t + dt);
            // Un respiro, para que no se pase con la tecla de otra cosa.
            if (seguir && t > 0.5) || t > LECTURA_S {
                let fallos = inercia::fallos(&juego.partida.mundo, e.circulo);
                e.a_jugar(amenaza.elemento, fallos, *tension);
                suena.0.push(Efecto::Cruce);
            }
        }
        Fase::Roce => {
            let mando = e.mando();
            let Some(roce) = &mut e.roce else {
                e.fase = Fase::Nada;
                return;
            };
            let mut queda = dt;
            while queda > 0.0 {
                let paso = queda.min(PASO_MAXIMO);
                queda -= paso;
                for eco in roce.avanzar(paso, mando) {
                    match eco {
                        Eco::Empujon => {
                            e.tiembla = 1.0;
                            suena.0.push(Efecto::Caida);
                        }
                        Eco::Cerca => {
                            e.brilla = 1.0;
                            suena.0.push(Efecto::Boton);
                        }
                    }
                }
            }
            let anda = Vec2::from(roce.v).length();
            if anda > 0.12 && mando.hacia != (0.0, 0.0) {
                e.andado += anda * dt;
                e.mirada.girar(mando.hacia, 0.05, dt);
            } else {
                e.andado = 0.0;
            }
            // El corazón va con lo cerca que está la orilla.
            e.latido -= dt;
            let orilla = roce.en_la_orilla();
            if orilla > 0.0 && e.latido <= 0.0 {
                e.latido = 1.0 - 0.55 * orilla;
                suena.0.push(Efecto::Latido);
            }
            if let Some(fin) = roce.fin {
                e.fase = Fase::Final(0.0, fin);
                e.teclas.clear();
                suena.0.push(match fin {
                    Fin::Reconocido => Efecto::VuelveLaLuz,
                    Fin::Fuera => Efecto::Perdido,
                });
            }
        }
        Fase::Final(t, fin) => {
            e.fase = Fase::Final(t + dt, fin);
            if !(seguir && t > 0.7) && t < FINAL_S {
                return;
            }
            let p = &mut juego.partida;
            let (nota, sucesos) = match fin {
                Fin::Reconocido => {
                    inercia::apuntar_reconocido(&mut p.mundo, e.circulo);
                    (amenaza.reconoce[e.vuelta].clone(), Vec::new())
                }
                Fin::Fuera => (amenaza.fuera.clone(), cobrar(p, e.circulo)),
            };
            let fallos = inercia::fallos(&p.mundo, e.circulo);
            e.despierta = fin == Fin::Fuera;
            e.descanso = match fin {
                Fin::Reconocido => DESCANSO_S,
                Fin::Fuera => DESCANSO_AL_PERDER_S,
            };
            e.calma = 0.0;
            e.fase = Fase::Nada;
            e.roce = None;
            crate::valle::contar(
                p,
                &mapa.0,
                sucesos,
                &mut bitacora,
                &mut dialogo,
                Some(&mut paneles),
            );
            if fallos >= PERDER_MUCHO && *tension == Tension::Entera {
                bitacora.anotar("En la pausa, «Amenazas» se puede poner más suave.".into());
            }
            bitacora.anotar(nota);
            tiempo.unpause();
        }
        Fase::Nada | Fase::Ronda(_) | Fase::Viene(_) => {}
    }
}

/// Si nada le ocupa las manos: ni algo que leer, ni una grieta, ni un final.
pub(crate) fn se_puede_hacer_algo(
    partida: &Partida,
    vista: &Vista,
    paneles: &Paneles,
    dialogo: &Dialogo,
    perfil: &crate::grieta::Perfil,
) -> bool {
    *vista == Vista::Valle
        && !leyendo_balance(vista, paneles)
        && !paneles.a_pantalla_limpia()
        && !paneles.cuaderno
        && dialogo.vacio()
        && !perfil.ocupado()
        && !perfil.en_camara
        && !partida.terminada()
}

/// Si el narrador está a lo suyo: nada que leer, nada a medias, nadie
/// esperándolo. Solo entonces puede salir algo.
pub(crate) fn a_lo_suyo(
    partida: &Partida,
    vista: &Vista,
    paneles: &Paneles,
    dialogo: &Dialogo,
    perfil: &crate::grieta::Perfil,
) -> bool {
    se_puede_hacer_algo(partida, vista, paneles, dialogo, perfil)
        // Quien está quieto porque la historia se lo pide, a lo suyo está.
        && !partida.la_quietud_lleva_a_algo()
        // Con una cita a punto de pasarse no se le quita el tiempo a nadie.
        && partida
            .eventos_abiertos()
            .all(|(_, quedan)| quedan > MARGEN_DE_UNA_CITA_MIN)
        && crate::circulos::final_alcanzado(&partida.mundo).is_none()
}

/// Decide cuándo sale y lleva lo que ronda por el mapa.
fn vigilar(
    time: Res<Time>,
    tension: Res<Tension>,
    vista: Res<Vista>,
    paneles: Res<Paneles>,
    dialogo: Res<Dialogo>,
    perfil: Res<crate::grieta::Perfil>,
    hojas: Res<crate::hojas::Hojas>,
    espera: Res<crate::esperar::Espera>,
    juego: Res<Juego>,
    mut bitacora: ResMut<Bitacora>,
    mut encuentro: ResMut<Encuentro>,
    mut suena: ResMut<QueSuene>,
    narrador: Query<&Transform, With<Narrador>>,
) {
    let e = &mut *encuentro;
    if e.en_curso() {
        return;
    }
    let dt = time.delta_secs();
    e.descanso = (e.descanso - dt).max(0.0);
    let p = &juego.partida;
    let libre = a_lo_suyo(p, &vista, &paneles, &dialogo, &perfil) && !hojas.cambiando() && dt > 0.0;
    if let Some((circulo, vuelta)) = e.pedido
        && libre
    {
        e.pedido = None;
        e.empezar(circulo, vuelta);
        return;
    }
    let en_la_capsula = crate::circulos::dentro_de_la_capsula(p);
    // Donde lo de fuera no llega: bajo techo, abajo en una grieta, dormido.
    let a_cubierto = !en_la_capsula
        && (hojas.bajo_techo()
            || crate::hojas::encerrado(p)
            || perfil.ocupado()
            || espera.corriendo());
    let toca = datos().toca(p.guion.circulo, &p.mundo);
    let Some((amenaza, vuelta)) = toca.filter(|_| *tension != Tension::Ninguna) else {
        e.fase = Fase::Nada;
        e.apremio = 0.0;
        return;
    };
    let Ok(n) = narrador.single() else { return };
    let n = n.translation.truncate();
    match &mut e.fase {
        Fase::Nada => {
            e.apremio = (e.apremio - dt).max(0.0);
            e.calma = if libre && !a_cubierto {
                e.calma + dt
            } else {
                0.0
            };
            if e.calma < CALMA_S || e.descanso > 0.0 {
                return;
            }
            e.calma = 0.0;
            bitacora.anotar(amenaza.viene.clone());
            suena.0.push(Efecto::SeApoya);
            e.semilla = e.semilla.wrapping_add((time.elapsed_secs() * 60.0) as u32);
            e.fase = if en_la_capsula {
                Fase::Viene(0.0)
            } else {
                let a = e.semilla as f32 * 2.4;
                Fase::Ronda(Ronda {
                    p: n + Vec2::from_angle(a) * SALE_A,
                    edad: 0.0,
                    pasos: vec![(0.0, n)],
                })
            };
        }
        Fase::Viene(t) => {
            if !libre {
                return;
            }
            *t += dt;
            e.apremio = (*t / VIENE_S).min(1.0);
            if *t >= VIENE_S {
                let circulo = amenaza.circulo;
                e.empezar(circulo, vuelta);
            }
        }
        Fase::Ronda(r) => {
            if p.la_quietud_lleva_a_algo() {
                // Al silencio que pide la historia no lo interrumpe nada.
                e.fase = Fase::Nada;
                return;
            }
            // Mientras se lee o se habla, espera donde está.
            if !libre && !a_cubierto {
                return;
            }
            let falta = r.seguir(n, dt);
            let lejos = r.p.distance(n) > SALE_A * 3.0;
            if a_cubierto || lejos || r.edad > RONDA_S {
                // Se la dejó atrás: ya volverá.
                e.fase = Fase::Nada;
                e.descanso = DESCANSO_S;
                return;
            }
            e.apremio = (1.0 - falta / (SALE_A - ALCANZA_A)).clamp(0.0, 1.0);
            if falta <= 0.0 {
                let circulo = amenaza.circulo;
                e.empezar(circulo, vuelta);
            }
        }
        Fase::Leyendo(_) | Fase::Roce | Fase::Final(..) => {}
    }
    if e.apremio > 0.25 && !e.en_curso() {
        e.latido -= dt;
        if e.latido <= 0.0 {
            e.latido = 1.5 - 0.95 * e.apremio;
            suena.0.push(Efecto::Latido);
        }
    }
}

// --- lo que se ve -------------------------------------------------------------

#[derive(Component)]
struct CamaraDelRoce;

/// Las piezas fijas del roce.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
enum Pieza {
    Velo,
    Hoja,
    Narrador,
    /// Donde lo de ese círculo cree que está.
    Tarde,
    Orilla,
    Nombre,
    Cuerpo,
    Pie,
}

/// Una pincelada de las que se reparten en cada cuadro: en el roce (su
/// puesto) o en el mapa.
#[derive(Component)]
struct Pincelada(usize);
#[derive(Component)]
struct PinceladaDelMapa(usize);

const PINCELADAS: usize = 230;
const PINCELADAS_DEL_MAPA: usize = 26;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Pincel {
    Mancha,
    Claro,
    Onda,
    Tela,
    Raya,
}

/// Una pincelada puesta: con qué, dónde, girada cuánto, de qué tamaño y color.
#[derive(Clone, Copy, Debug)]
struct Trazo {
    pincel: Pincel,
    p: Vec2,
    giro: f32,
    tam: Vec2,
    color: Srgba,
}

#[derive(Resource)]
struct Pinceles {
    mancha: Handle<Image>,
    claro: Handle<Image>,
    onda: Handle<Image>,
    tela: Handle<Image>,
    raya: Handle<Image>,
    hojas: [Handle<Image>; 6],
}

impl Pinceles {
    fn de(&self, p: Pincel) -> &Handle<Image> {
        match p {
            Pincel::Mancha => &self.mancha,
            Pincel::Claro => &self.claro,
            Pincel::Onda => &self.onda,
            Pincel::Tela => &self.tela,
            Pincel::Raya => &self.raya,
        }
    }
}

fn preparar(
    mut commands: Commands,
    assets: Res<AssetServer>,
    piezas: Res<Piezas>,
    mut rejillas: ResMut<Assets<TextureAtlasLayout>>,
) {
    let mia = |n: &str| assets.load::<Image>(format!("arte/inercia/{n}.png"));
    let pinceles = Pinceles {
        mancha: mia("mancha"),
        claro: assets.load("arte/valle/planos/claro.png"),
        onda: assets.load("arte/valle/planos/onda.png"),
        tela: mia("tela"),
        raya: mia("raya"),
        hojas: std::array::from_fn(|i| mia(&format!("hoja_{}", i + 1))),
    };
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
        CamaraDelRoce,
    ));
    let (hoja_de_andar, ..) = crate::andar::hoja_de("narrador");
    let andando: Handle<Image> = assets.load(hoja_de_andar);
    let rejilla = rejillas.add(TextureAtlasLayout::from_grid(
        UVec2::new(200, 300),
        COLUMNAS_DE_ANDAR,
        FILAS_DE_ANDAR,
        None,
        None,
    ));
    let figura = || {
        Sprite::from_atlas_image(
            andando.clone(),
            TextureAtlas {
                layout: rejilla.clone(),
                index: 0,
            },
        )
    };
    let de = |image: Handle<Image>| Sprite { image, ..default() };
    for (pieza, sprite, z) in [
        (
            Pieza::Velo,
            Sprite::from_color(Color::srgba(0.16, 0.13, 0.12, 0.0), Vec2::ONE),
            0.0,
        ),
        (Pieza::Hoja, de(pinceles.hojas[0].clone()), 1.0),
        (Pieza::Tarde, figura(), 3.0),
        (Pieza::Narrador, figura(), 6.0),
        (Pieza::Orilla, de(mia("orilla")), 20.0),
    ] {
        commands.spawn((
            sprite,
            Transform::from_xyz(0.0, 0.0, z),
            Visibility::Hidden,
            capa.clone(),
            pieza,
        ));
    }
    for (pieza, letra, px) in [
        (Pieza::Nombre, Letra::Normal, 34.0),
        (Pieza::Cuerpo, Letra::Mano, 27.0),
        (Pieza::Pie, Letra::Normal, 20.0),
    ] {
        commands.spawn((
            Text2d::new(""),
            piezas.letra(&assets, letra, px),
            TextColor(piezas.tinta()),
            TextLayout::justify(Justify::Center),
            TextBounds::default(),
            Transform::from_xyz(0.0, 0.0, 22.0),
            Visibility::Hidden,
            capa.clone(),
            pieza,
        ));
    }
    for i in 0..PINCELADAS {
        commands.spawn((
            de(pinceles.mancha.clone()),
            Transform::default(),
            Visibility::Hidden,
            capa.clone(),
            Pincelada(i),
        ));
    }
    for i in 0..PINCELADAS_DEL_MAPA {
        commands.spawn((
            de(pinceles.mancha.clone()),
            Transform::default(),
            Visibility::Hidden,
            crate::valle::DelMapa,
            PinceladaDelMapa(i),
        ));
    }
    commands.insert_resource(pinceles);
}

const fn tinta(r: f32, g: f32, b: f32, a: f32) -> Srgba {
    Srgba::new(r, g, b, a)
}

/// El color de lo de cada círculo.
fn color_de(e: Elemento) -> Srgba {
    match e {
        Elemento::Polvo => tinta(0.62, 0.49, 0.30, 0.95),
        Elemento::Onda => tinta(0.24, 0.46, 0.55, 0.9),
        Elemento::Enjambre => tinta(0.29, 0.31, 0.38, 0.95),
        Elemento::Manga => tinta(0.42, 0.52, 0.46, 1.0),
        Elemento::Circulos => tinta(0.33, 0.50, 0.28, 0.9),
        Elemento::Luz => tinta(0.86, 0.30, 0.22, 0.62),
    }
}

/// Un número entre 0 y 1 que sale siempre igual para el mismo.
fn azar(i: usize) -> f32 {
    ((i as f32 * 12.9898).sin() * 43_758.547).rem_euclid(1.0)
}

/// Lo que se pinta de un roce, en las medidas del círculo (radio 1).
fn trazos_del_roce(r: &Roce, t: f32) -> Vec<Trazo> {
    let mut v = Vec::new();
    let color = color_de(r.elemento);
    let mut poner = |pincel, p: Vec2, giro: f32, tam: Vec2, color: Srgba| {
        v.push(Trazo {
            pincel,
            p,
            giro,
            tam,
            color,
        });
    };
    // La sombra, debajo de los pies.
    poner(
        Pincel::Claro,
        Vec2::from(r.p) - Vec2::new(0.0, 0.075),
        0.0,
        Vec2::new(0.2, 0.09),
        tinta(0.23, 0.17, 0.33, 0.6),
    );
    if r.esta_quieto() {
        // A su hora: un cerco de calma alrededor.
        poner(
            Pincel::Onda,
            Vec2::from(r.p),
            0.0,
            Vec2::splat(0.36 + 0.015 * (t * 3.0).sin()),
            tinta(1.0, 0.97, 0.82, 0.95),
        );
    }
    for (i, c) in r.cuerpos.iter().enumerate() {
        match c {
            Cuerpo::Grano { p, v, r: radio, .. } => {
                let (p, v) = (Vec2::from(*p), Vec2::from(*v));
                for k in 0..4 {
                    let f = k as f32;
                    let vaiven = Vec2::from_angle(t * 5.0 + f * 2.1 + i as f32) * 0.016;
                    let mut c = color;
                    c.alpha *= 1.0 - 0.2 * f;
                    poner(
                        Pincel::Mancha,
                        p - v * 0.09 * f + vaiven,
                        t + f,
                        Vec2::splat(radio * (2.9 - 0.5 * f)),
                        c,
                    );
                }
                // Lo que brilla.
                poner(
                    Pincel::Claro,
                    p,
                    0.0,
                    Vec2::splat(radio * (2.0 + 0.5 * (t * 9.0 + i as f32).sin())),
                    tinta(1.0, 0.93, 0.66, 1.0),
                );
            }
            Cuerpo::Frente {
                rumbo,
                s,
                grueso,
                huecos,
                medio,
                ..
            } => {
                let d = Vec2::from_angle(*rumbo);
                let n = d.perp();
                if huecos.is_empty() {
                    // Una pincelada tras otra, de lado a lado del círculo.
                    const CUANTAS: usize = 24;
                    for k in 0..CUANTAS * 2 {
                        let fila = (k / CUANTAS) as f32;
                        let ancho = ((k % CUANTAS) as f32 + 0.5) / CUANTAS as f32 * 2.0 - 1.0;
                        let onda = 0.02 * (ancho * 9.0 + t * 2.0).sin();
                        let p = d * (s + onda - fila * 0.075) + n * ancho;
                        if p.length() > 0.98 {
                            continue;
                        }
                        let mut c = color;
                        c.alpha *= 0.85 - 0.5 * fila;
                        let g = grueso * (2.3 - 0.7 * fila);
                        poner(Pincel::Mancha, p, ancho * 7.0, Vec2::new(g, g * 1.15), c);
                    }
                } else {
                    // Los trozos de tela entre un pliegue y otro.
                    let mut h = huecos.clone();
                    h.sort_by(f32::total_cmp);
                    let mut desde = -1.35;
                    for (a, b) in h
                        .iter()
                        .map(|h| (h - medio, h + medio))
                        .chain([(1.35, 1.35)])
                    {
                        let largo = a - desde;
                        if largo > 0.02 {
                            let centro = n * (desde + largo / 2.0);
                            let tam = Vec2::new(largo * 1.04, grueso * 2.5);
                            let giro = rumbo + FRAC_PI_2;
                            // Primero llega la sombra.
                            poner(
                                Pincel::Tela,
                                d * (s + 0.3) + centro,
                                giro,
                                tam,
                                tinta(0.12, 0.1, 0.2, 0.26),
                            );
                            poner(Pincel::Tela, d * *s + centro, giro, tam, color);
                        }
                        desde = b;
                    }
                }
            }
            Cuerpo::Palmada { p, r: radio, falta } => {
                let p = Vec2::from(*p);
                if *falta > 0.0 {
                    let f = 1.0 - falta / inercia::AVISO_DE_PALMADA;
                    let mut c = tinta(0.45, 0.24, 0.2, 0.25 + 0.4 * f);
                    poner(Pincel::Claro, p, 0.0, Vec2::splat(radio * 2.2), c);
                    c.alpha = 0.9;
                    poner(
                        Pincel::Onda,
                        p,
                        0.0,
                        Vec2::splat(radio * 2.4 * (2.0 - f)),
                        c,
                    );
                } else {
                    poner(
                        Pincel::Mancha,
                        p,
                        azar(i) * TAU,
                        Vec2::splat(radio * 2.8),
                        tinta(0.5, 0.27, 0.22, 0.85),
                    );
                }
            }
            Cuerpo::Rafaga {
                rumbo,
                lado,
                falta,
                queda,
            } => {
                let d = Vec2::from_angle(*rumbo);
                let eje = d.perp() * *lado;
                if *falta > 0.0 {
                    let mut c = color;
                    c.alpha = 0.32 + 0.2 * (t * 22.0).sin();
                    poner(Pincel::Claro, eje, *rumbo, Vec2::new(2.7, 0.05), c);
                } else {
                    let f = 1.0 - queda / inercia::DURA_LA_RAFAGA;
                    let p = eje + d * (f * 1.6 - 0.8);
                    poner(Pincel::Raya, p, *rumbo, Vec2::new(1.9, 0.17), color);
                    poner(
                        Pincel::Raya,
                        p - d * 0.5,
                        rumbo + TAU / 2.0,
                        Vec2::new(1.6, 0.13),
                        color,
                    );
                }
            }
            Cuerpo::Aro {
                r: radio,
                hueco,
                medio,
                ..
            } => {
                let n = ((radio * TAU / 0.085) as usize).clamp(6, 64);
                for k in 0..n {
                    let a = k as f32 / n as f32 * TAU;
                    // Abierto por los dos lados.
                    let del_hueco = (a - hueco + FRAC_PI_2).rem_euclid(TAU / 2.0) - FRAC_PI_2;
                    if del_hueco.abs() < *medio {
                        continue;
                    }
                    let p = Vec2::from_angle(a) * *radio;
                    if p.length() > 0.98 {
                        continue;
                    }
                    let g = 0.092 + 0.022 * azar(k + i * 7);
                    poner(Pincel::Mancha, p, a * 3.0, Vec2::splat(g), color);
                }
            }
            Cuerpo::Foco { p, r: radio, .. } => {
                let p = Vec2::from(*p);
                poner(Pincel::Claro, p, 0.0, Vec2::splat(radio * 3.0), color);
                poner(
                    Pincel::Claro,
                    p,
                    0.0,
                    Vec2::splat(radio * 1.7),
                    tinta(1.0, 0.86, 0.6, 0.8),
                );
                poner(
                    Pincel::Onda,
                    p,
                    0.0,
                    Vec2::splat(radio * 2.44),
                    tinta(0.8, 0.22, 0.16, 0.95),
                );
            }
        }
    }
    // Alrededor, cuánto lo reconocen: el cerco se va dorando desde arriba.
    const MARCAS: usize = 56;
    for k in 0..MARCAS {
        let f = k as f32 / MARCAS as f32;
        let a = FRAC_PI_2 - f * TAU;
        let hecho = f < r.reconocen;
        poner(
            Pincel::Mancha,
            Vec2::from_angle(a) * 1.035,
            a,
            Vec2::splat(if hecho { 0.075 } else { 0.034 }),
            if hecho {
                tinta(0.95, 0.72, 0.24, 1.0)
            } else {
                tinta(0.86, 0.8, 0.7, 0.55)
            },
        );
    }
    v
}

/// Lo que ronda, pintado en el mapa, en px y alrededor de su sitio.
fn trazos_de_la_ronda(e: Elemento, t: f32, asoma: f32) -> Vec<Trazo> {
    let mut v = Vec::new();
    let mut c = color_de(e);
    match e {
        Elemento::Onda => {
            for k in 0..5 {
                let f = (t * 0.35 + k as f32 / 5.0).fract();
                c.alpha = (f * std::f32::consts::PI).sin() * 0.95 * asoma;
                v.push(Trazo {
                    pincel: Pincel::Onda,
                    p: Vec2::ZERO,
                    giro: 0.0,
                    tam: Vec2::new(40.0 + 150.0 * f, 28.0 + 105.0 * f),
                    color: c,
                });
            }
        }
        Elemento::Luz => {
            let late = 1.0 + 0.06 * (t * 4.0).sin();
            for (lado, color) in [
                (150.0, tinta(0.9, 0.2, 0.14, 0.75 * asoma)),
                (90.0, tinta(1.0, 0.75, 0.5, 0.8 * asoma)),
            ] {
                v.push(Trazo {
                    pincel: Pincel::Claro,
                    p: Vec2::ZERO,
                    giro: 0.0,
                    tam: Vec2::new(lado, lado * 0.72) * late,
                    color,
                });
            }
        }
        _ => {
            for i in 0..24 {
                let (a, b) = (azar(i), azar(i + 50));
                let giro = a * TAU + t * (0.6 + b);
                let r = 8.0 + 40.0 * b;
                let brilla = i % 4 == 0;
                let color = if brilla {
                    tinta(1.0, 0.9, 0.6, 0.95 * asoma)
                } else {
                    let mut c = c;
                    c.alpha *= (0.5 + 0.4 * a) * asoma;
                    c
                };
                v.push(Trazo {
                    pincel: if brilla {
                        Pincel::Claro
                    } else {
                        Pincel::Mancha
                    },
                    p: Vec2::new(r * giro.cos(), r * 0.7 * giro.sin()),
                    giro,
                    tam: Vec2::splat(if brilla { 13.0 } else { 9.0 + 13.0 * b }),
                    color,
                });
            }
        }
    }
    v
}

fn poner_trazo(
    trazo: &Trazo,
    pinceles: &Pinceles,
    (tr, sprite, visible): (&mut Transform, &mut Sprite, &mut Visibility),
    (centro, escala, z): (Vec2, f32, f32),
) {
    *visible = Visibility::Inherited;
    tr.translation = (centro + trazo.p * escala).extend(z);
    tr.rotation = Quat::from_rotation_z(trazo.giro);
    let imagen = pinceles.de(trazo.pincel);
    if sprite.image != *imagen {
        sprite.image = imagen.clone();
    }
    sprite.custom_size = Some(trazo.tam * escala);
    sprite.color = trazo.color.into();
}

/// Pinta lo que ronda por el mapa.
fn pintar_la_ronda(
    time: Res<Time>,
    encuentro: Res<Encuentro>,
    pinceles: Res<Pinceles>,
    juego: Res<Juego>,
    mut pinceladas: Query<(
        &PinceladaDelMapa,
        &mut Transform,
        &mut Sprite,
        &mut Visibility,
    )>,
) {
    let trazos = match (&encuentro.fase, datos().de(juego.partida.guion.circulo)) {
        (Fase::Ronda(r), Some(a)) => {
            let asoma = (r.edad / 1.5).min(1.0) * ((RONDA_S - r.edad) / 2.0).clamp(0.0, 1.0);
            Some((
                r.p,
                trazos_de_la_ronda(a.elemento, time.elapsed_secs(), asoma),
            ))
        }
        _ => None,
    };
    for (i, mut tr, mut sprite, mut visible) in &mut pinceladas {
        match trazos
            .as_ref()
            .and_then(|(p, t)| t.get(i.0).map(|t| (*p, t)))
        {
            Some((p, trazo)) => poner_trazo(
                trazo,
                &pinceles,
                (&mut tr, &mut sprite, &mut visible),
                (p, 1.0, 1.7 + i.0 as f32 * 0.001),
            ),
            None => {
                visible.set_if_neq(Visibility::Hidden);
            }
        }
    }
}

/// Lo que se juega, dicho antes de empezar.
fn si_pierdes(vuelve: Vuelve) -> &'static str {
    match vuelve {
        Vuelve::Cama => "Si te saca del círculo, despiertas en casa y pierdes horas.",
        Vuelve::Asiento => "Si te saca del círculo, abajo pasan muchos días.",
        Vuelve::Patio => "Si te saca del círculo, despiertas en el patio y pierdes horas.",
    }
}

/// Lo que se lee en cada momento: el título, lo que hay dentro del círculo
/// y el renglón de abajo.
fn textos(e: &Encuentro) -> [String; 3] {
    let nada = || [String::new(), String::new(), String::new()];
    let Some(a) = datos().de(e.circulo) else {
        return nada();
    };
    match &e.fase {
        Fase::Leyendo(_) => [
            a.nombre.clone(),
            format!("{}\n\n{}", a.porque, a.como),
            format!("{}   Enter  empezar", si_pierdes(a.vuelve)),
        ],
        Fase::Roce => [
            String::new(),
            String::new(),
            format!("{}\nWASD  andar     Espacio  quedarse quieto", a.como),
        ],
        Fase::Final(_, fin) => [
            match fin {
                Fin::Reconocido => "Te reconoce".into(),
                Fin::Fuera => "Has perdido".into(),
            },
            match fin {
                Fin::Reconocido => a.reconoce[e.vuelta].clone(),
                Fin::Fuera => a.fuera.clone(),
            },
            match (fin, a.vuelve) {
                (Fin::Reconocido, _) => "Enter  seguir".into(),
                (_, Vuelve::Cama) => "Enter  despertar en casa".into(),
                (_, Vuelve::Asiento) => "Enter  despertar en el asiento".into(),
                (_, Vuelve::Patio) => "Enter  despertar en el patio".into(),
            },
        ],
        _ => nada(),
    }
}

/// Con mando, los botones: quien los nombra en el resto del juego solo mira
/// los textos de la interfaz, y estos van sobre el dibujo.
fn en_pantalla(textos: [String; 3]) -> [String; 3] {
    if crate::mando::se_juega_con_mando() {
        textos.map(|t| crate::mando::con_botones(&t).into_owned())
    } else {
        textos
    }
}

fn pintar(
    real: Res<Time<Real>>,
    encuentro: Res<Encuentro>,
    pausa: Res<Pausa>,
    movimiento: Res<Movimiento>,
    pinceles: Res<Pinceles>,
    ventana: Query<&Window>,
    mut camara: Query<&mut Camera, With<CamaraDelRoce>>,
    mut piezas: Query<
        (&Pieza, &mut Transform, &mut Sprite, &mut Visibility),
        (Without<Pincelada>, Without<Text2d>),
    >,
    mut letras: Query<
        (
            &Pieza,
            &mut Transform,
            &mut Text2d,
            &mut TextBounds,
            &mut TextColor,
            &mut Visibility,
        ),
        Without<Pincelada>,
    >,
    mut pinceladas: Query<(&Pincelada, &mut Transform, &mut Sprite, &mut Visibility)>,
) {
    let (Ok(mut camara), Ok(v)) = (camara.single_mut(), ventana.single()) else {
        return;
    };
    let e = &*encuentro;
    let en_curso = e.en_curso();
    let activa = (en_curso || e.apremio > 0.01) && !pausa.abierta;
    if camara.is_active != activa {
        camara.is_active = activa;
    }
    if !activa {
        return;
    }
    let t = real.elapsed_secs();
    let pantalla = Vec2::new(v.width(), v.height());
    let radio = (pantalla.y * 0.39).min(pantalla.x * 0.4);
    let mut centro = Vec2::new(0.0, pantalla.y * 0.065);
    if !movimiento.reducido {
        centro += Vec2::new((t * 61.0).sin(), (t * 47.0).cos()) * e.tiembla * radio * 0.02;
    }
    let entra = match e.fase {
        Fase::Leyendo(t) => (t / 0.45).min(1.0),
        _ => 1.0,
    };
    let jugando = e.roce.as_ref().filter(|_| matches!(e.fase, Fase::Roce));
    let orilla = jugando.map_or(e.apremio * 0.85, |r| 0.25 + 0.65 * r.en_la_orilla());
    let ver = |si: bool| {
        if si {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        }
    };
    for (pieza, mut tr, mut sprite, mut visible) in &mut piezas {
        match pieza {
            Pieza::Velo => {
                visible.set_if_neq(ver(en_curso));
                sprite.custom_size = Some(pantalla);
                sprite.color.set_alpha(0.9 * entra);
            }
            Pieza::Hoja => {
                visible.set_if_neq(ver(en_curso));
                let imagen = &pinceles.hojas[(e.circulo.clamp(1, 6) - 1) as usize];
                if sprite.image != *imagen {
                    sprite.image = imagen.clone();
                }
                tr.translation = centro.extend(1.0);
                sprite.custom_size = Some(Vec2::splat(radio * 2.09 * (0.9 + 0.1 * entra)));
                let luz = 1.0 + 0.05 * e.brilla;
                sprite.color = Color::linear_rgba(luz, luz, luz, entra);
            }
            Pieza::Orilla => {
                visible.set_if_neq(ver(orilla > 0.01));
                sprite.custom_size = Some(pantalla * 1.02);
                let late = if movimiento.reducido {
                    0.0
                } else {
                    0.08 * (t * 5.0).sin()
                };
                sprite.color = Color::srgba(0.14, 0.09, 0.14, (orilla + late).clamp(0.0, 1.0));
            }
            Pieza::Narrador | Pieza::Tarde => {
                let Some(r) = jugando else {
                    visible.set_if_neq(Visibility::Hidden);
                    continue;
                };
                let tarde = *pieza == Pieza::Tarde;
                visible.set_if_neq(ver(!tarde || r.elemento == Elemento::Polvo));
                let p = Vec2::from(if tarde { r.donde_lo_ven() } else { r.p });
                let alto = radio * 0.46;
                let z = if tarde { 3.0 } else { 6.0 };
                // Lo que cuenta es el cuerpo, un poco por encima de los pies.
                tr.translation = (centro + p * radio + Vec2::new(0.0, alto * 0.22)).extend(z);
                sprite.custom_size = Some(Vec2::new(alto * 2.0 / 3.0, alto));
                let paso = if e.andado > 0.0 {
                    1 + crate::andar::cuadro_del_paso(e.andado, 0.36, TIEMPOS_DEL_PASO)
                } else {
                    0
                };
                sprite.flip_x = e.mirada.en_espejo("narrador");
                if let Some(atlas) = &mut sprite.texture_atlas {
                    atlas.index = crate::andar::celda("narrador", e.mirada.vista, paso);
                }
                let parpadea = r.respiro > 0.0 && (t * 16.0).sin() > 0.0;
                sprite.color = Color::srgba(
                    1.0,
                    1.0,
                    1.0,
                    match (tarde, parpadea) {
                        (true, _) => 0.3,
                        (_, true) => 0.5,
                        _ => 1.0,
                    },
                );
            }
            _ => {}
        }
    }
    let trazos = jugando.map(|r| trazos_del_roce(r, t)).unwrap_or_default();
    for (i, mut tr, mut sprite, mut visible) in &mut pinceladas {
        match trazos.get(i.0) {
            Some(trazo) => {
                // La tela pasa por encima de todo; lo demás, por debajo.
                let z = if trazo.pincel == Pincel::Tela {
                    7.0
                } else {
                    4.0
                };
                poner_trazo(
                    trazo,
                    &pinceles,
                    (&mut tr, &mut sprite, &mut visible),
                    (centro, radio, z + i.0 as f32 * 0.002),
                );
            }
            None => {
                visible.set_if_neq(Visibility::Hidden);
            }
        }
    }
    let [nombre, cuerpo, pie] = en_pantalla(textos(e));
    let escala = (radio / 312.0).clamp(0.45, 1.6);
    for (pieza, mut tr, mut texto, mut cabe, mut color, mut visible) in &mut letras {
        let (dice, donde, ancho, claro) = match pieza {
            Pieza::Nombre => (&nombre, centro + Vec2::new(0.0, radio * 0.56), 1.3, false),
            Pieza::Cuerpo => (&cuerpo, centro - Vec2::new(0.0, radio * 0.08), 1.42, false),
            _ => {
                let y = -pantalla.y / 2.0 + (pantalla.y / 2.0 + centro.y - radio * 1.09) * 0.5;
                (&pie, Vec2::new(0.0, y), 3.0, true)
            }
        };
        visible.set_if_neq(ver(en_curso && !dice.is_empty()));
        if texto.0 != *dice {
            texto.0.clone_from(dice);
        }
        let ancho = Some(ancho * radio / escala);
        if cabe.width != ancho {
            cabe.width = ancho;
        }
        tr.translation = donde.extend(22.0);
        tr.scale = Vec3::splat(escala);
        let quiere = if claro {
            Color::srgba(0.96, 0.92, 0.84, entra)
        } else {
            Color::srgba(0.24, 0.15, 0.09, entra)
        };
        if color.0 != quiere {
            color.0 = quiere;
        }
    }
}

/// Para quien prueba desde fuera: `window.yssa_inercia`, en JSON. `cosas`
/// son los puntos de lo que se mueve suelto (polvo, luces, palmadas).
fn publicar(encuentro: Res<Encuentro>, juego: Res<Juego>, mut ultimo: Local<String>) {
    let e = &*encuentro;
    let (fase, sitio) = match &e.fase {
        Fase::Nada => ("nada", None),
        Fase::Ronda(r) => ("ronda", Some(r.p)),
        Fase::Viene(_) => ("viene", None),
        Fase::Leyendo(_) => ("leyendo", None),
        Fase::Roce => ("roce", None),
        Fase::Final(_, Fin::Reconocido) => ("reconocido", None),
        Fase::Final(_, Fin::Fuera) => ("fuera", None),
    };
    let punto = |(x, y): (f32, f32)| format!("[{x:.2},{y:.2}]");
    let roce = e.roce.as_ref().map_or("null".into(), |r| {
        let cosas: Vec<String> = r
            .cuerpos
            .iter()
            .filter_map(|c| match c {
                Cuerpo::Grano { p, .. } | Cuerpo::Foco { p, .. } | Cuerpo::Palmada { p, .. } => {
                    Some(punto(*p))
                }
                _ => None,
            })
            .collect();
        format!(
            r#"{{"p":{},"reconocen":{:.2},"quieto":{},"t":{:.1},"cosas":[{}]}}"#,
            punto(r.p),
            r.reconocen,
            r.esta_quieto(),
            r.t,
            cosas.join(",")
        )
    });
    let circulo = juego.partida.guion.circulo;
    let estado = format!(
        r#"{{"fase":"{fase}","circulo":{circulo},"veces":{},"fallos":{},"descanso":{:.0},"apremio":{:.2},"sitio":{},"roce":{roce}}}"#,
        inercia::veces(&juego.partida.mundo, circulo),
        inercia::fallos(&juego.partida.mundo, circulo),
        e.descanso,
        e.apremio,
        sitio.map_or("null".into(), |p| punto((p.x, p.y))),
    );
    if estado == *ultimo {
        return;
    }
    #[cfg(target_arch = "wasm32")]
    if let Some(w) = web_sys::window() {
        let _ = js_sys::Reflect::set(&w, &"yssa_inercia".into(), &estado.as_str().into());
    }
    *ultimo = estado;
}

pub struct InerciaPlugin;

impl Plugin for InerciaPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Encuentro>()
            .init_resource::<Tension>()
            .add_systems(Startup, preparar)
            .add_systems(
                PreUpdate,
                llevar
                    .after(crate::teclas::leer)
                    .after(bevy::input::InputSystems)
                    .after(crate::interfaz::atender_pausa),
            )
            .add_systems(
                Update,
                (
                    (despertar, vigilar)
                        .chain()
                        .run_if(resource_exists::<crate::hojas::Hojas>),
                    pintar_la_ronda,
                    pintar,
                    publicar,
                )
                    .chain(),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lo_que_ronda_va_detras_y_se_le_puede_dejar_atras() {
        let mut r = Ronda {
            p: Vec2::new(-SALE_A, 0.0),
            edad: 0.0,
            pasos: vec![(0.0, Vec2::ZERO)],
        };
        // Andando sin parar no alcanza nunca.
        let mut n = Vec2::ZERO;
        for _ in 0..600 {
            n.x += 230.0 / 60.0;
            assert!(r.seguir(n, 1.0 / 60.0) > 0.0);
        }
        // A quien se queda parado, sí.
        let alcanza = (0..1800).any(|_| r.seguir(n, 1.0 / 60.0) == 0.0);
        assert!(alcanza);
    }

    #[test]
    fn quedarse_fuera_cuesta_dias_en_la_capsula_y_un_rato_en_el_valle() {
        let mut p = crate::valle::juego_de_circulo(4).partida;
        cobrar(&mut p, 4);
        assert_eq!(p.mundo.claves["dias_abajo"], 22);
        assert_eq!(inercia::fallos(&p.mundo, 4), 1);
        let mut p = crate::valle::juego_de_circulo(1).partida;
        let antes = p.instante();
        cobrar(&mut p, 1);
        assert_ne!(p.instante(), antes);
        assert!(!p.mundo.claves.contains_key("dias_abajo"));
    }

    #[test]
    fn con_algo_por_leer_no_sale_nada() {
        let juego = crate::valle::juego_de_circulo(1);
        let perfil = crate::grieta::Perfil::nuevo();
        let libre = |paneles: &Paneles, dialogo: &Dialogo| {
            a_lo_suyo(&juego.partida, &Vista::Valle, paneles, dialogo, &perfil)
        };
        assert!(libre(&Paneles::default(), &Dialogo::default()));
        let mut d = Dialogo::default();
        d.decir("emil", "Ven a ver esto.");
        assert!(!libre(&Paneles::default(), &d));
        let mut p = Paneles::default();
        p.abrir_por(0);
        assert!(!libre(&p, &Dialogo::default()));
    }

    #[test]
    fn quien_pierde_despierta_en_su_casa_y_en_la_capsula_en_el_asiento() {
        for (circulo, casa) in [
            (1, Some("casa_narrador")),
            (2, Some("casa_narrador")),
            (3, None),
            (4, None),
            (5, None),
            (6, Some("patio_del_viajero")),
        ] {
            let mut p = crate::valle::juego_de_circulo(circulo).partida;
            // Sin que la historia haya llegado, no mueve a nadie.
            assert!(!vuelve_a_su_casa(&p, circulo), "círculo {circulo}");
            let a = datos().de(circulo).unwrap();
            p.mundo.hechos.insert(a.tras[0].clone());
            assert_eq!(vuelve_a_su_casa(&p, circulo), casa.is_some());
            p.mundo.zona = Some("plaza".into());
            cobrar(&mut p, circulo);
            assert_eq!(p.mundo.zona.as_deref(), Some(casa.unwrap_or("plaza")));
            // Y lo que no lo reconoció sigue pendiente.
            assert!(datos().toca(circulo, &p.mundo).is_some());
        }
        let hojas = crate::hojas::Hojas::nuevas(crate::valle::cargar_mapa());
        let cama = crate::interiores::Interiores::cargar()
            .junto_a_su_cama()
            .unwrap();
        assert!(hojas.mapas()[crate::hojas::INTERIORES].contiene(cama.0, cama.1));
        let (hoja, _) = hojas.llegada_a("patio_del_viajero").unwrap();
        assert_eq!(hoja, crate::hojas::REGRESO);
    }

    #[test]
    fn entera_no_regala_nada_y_suave_afloja_al_perder() {
        assert_eq!(Tension::Entera.blando(5), 0.0);
        assert!(Tension::Suave.blando(2) > Tension::Suave.blando(0));
    }

    #[test]
    fn a_quien_calla_porque_la_historia_lo_pide_no_le_sale_nada() {
        let perfil = crate::grieta::Perfil::nuevo();
        // El final sin pulsos, la casa de madera y la hora del silencio.
        for (circulo, zona, hechos) in [
            (
                6,
                "patio_del_viajero",
                &["un_nudo_nuevo", "llego_un_sabado"][..],
            ),
            (6, "cobertizo", &["caja_de_guerreros"][..]),
            (1, "taller_arno", &["consejo"][..]),
        ] {
            let mut p = crate::valle::juego_de_circulo(circulo).partida;
            p.mundo.zona = Some(zona.into());
            let sale = |p: &Partida| {
                a_lo_suyo(
                    p,
                    &Vista::Valle,
                    &Paneles::default(),
                    &Dialogo::default(),
                    &perfil,
                )
            };
            p.mundo.quieto_segundos = 3.0;
            assert!(sale(&p), "{zona}: aún no pide nada");
            p.mundo
                .hechos
                .extend(hechos.iter().map(|h| (*h).to_owned()));
            for quieto in [0.1, 3.0, 14.0, 20.0] {
                p.mundo.quieto_segundos = quieto;
                assert!(!sale(&p), "{zona} a los {quieto} s");
            }
            // Andando, en cambio, la tensión sigue.
            p.mundo.quieto_segundos = 0.0;
            assert!(sale(&p), "{zona}: andando");
        }
    }

    #[test]
    fn una_cita_abierta_solo_lo_para_cuando_va_a_pasarse() {
        let mut p = crate::valle::juego_de_circulo(1).partida;
        let perfil = crate::grieta::Perfil::nuevo();
        let (mut con_margen, mut sin_margen) = (0, 0);
        for _ in 0..7 * 24 * 4 {
            p.avanzar(15.0 * 60.0);
            let Some(queda) = p.eventos_abiertos().map(|(_, q)| q).min() else {
                continue;
            };
            let sale = a_lo_suyo(
                &p,
                &Vista::Valle,
                &Paneles::default(),
                &Dialogo::default(),
                &perfil,
            );
            assert_eq!(sale, queda > MARGEN_DE_UNA_CITA_MIN);
            *(if sale {
                &mut con_margen
            } else {
                &mut sin_margen
            }) += 1;
        }
        assert!(con_margen > 0 && sin_margen > 0);
    }

    #[test]
    fn lo_que_se_pinta_cabe_en_las_pinceladas_que_hay() {
        for (_, a) in (1..=6).filter_map(|c| datos().de(c).map(|a| (c, a))) {
            for vuelta in 0..inercia::VUELTAS {
                let mut r = Roce::nuevo(a.elemento, vuelta, 0.0, 5);
                let mut mas = 0;
                for _ in 0..1500 {
                    // Aquí nadie lo saca: solo se mira cuánto hay a la vez.
                    r.p = (0.0, 0.0);
                    r.fin = None;
                    r.avanzar(1.0 / 60.0, Mando::default());
                    mas = mas.max(trazos_del_roce(&r, 0.0).len());
                }
                assert!(mas <= PINCELADAS, "{:?}: {mas}", a.elemento);
            }
            let del_mapa = trazos_de_la_ronda(a.elemento, 0.0, 1.0).len();
            assert!(del_mapa <= PINCELADAS_DEL_MAPA);
        }
    }

    #[test]
    fn se_puede_pedir_un_roce_para_probarlo() {
        assert_eq!(leer_pedido("3"), Some((3, 0)));
        assert_eq!(leer_pedido("6.3"), Some((6, 2)));
        assert_eq!(leer_pedido("0"), None);
        assert_eq!(leer_pedido("nada"), None);
    }

    #[test]
    fn las_amenazas_se_eligen_en_la_pausa_y_dan_la_vuelta() {
        let mut t = Tension::Entera;
        let mut nombres = vec![t.nombre()];
        for _ in 0..3 {
            t.siguiente();
            nombres.push(t.nombre());
        }
        assert_eq!(nombres, ["enteras", "suaves", "ninguna", "enteras"]);
    }
}
