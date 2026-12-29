//! La cubierta de la cápsula: el círculo 5 jugado como contemplación con
//! mando del tiempo.
//!
//! Las reglas están en `yssa_core::contemplacion`. Aquí lo que se mira ocupa
//! la pantalla: una lámina dentro del canto de la cubierta, a la derecha lo
//! que hay a la vista y, abajo, lo que se busca y el mando. Cada cuadro se
//! dibuja de nuevo como una lista de piezas (`Lienzo`), que luego se copia a
//! un puñado fijo de nodos: así lo que se ve es una función de lo que pasa.
//!
//! Mientras la cubierta está abierta las teclas son suyas: se las queda
//! antes de que lleguen al mapa. Las líneas del guion, el cuaderno, la pausa
//! y lo que se lee a pantalla limpia siguen siendo los de siempre.

use std::f32::consts::{PI, TAU};
use std::sync::LazyLock;

use bevy::input::ButtonState;
use bevy::input::keyboard::{KeyboardFocusLost, KeyboardInput};
use bevy::prelude::*;
use bevy::ui::widget::NodeImageMode;
use yssa_core::contemplacion::{
    Aspecto, Contemplacion, Destellos, Grabada, Lamina, Mando, Mirada, Modo, Toma, Trazo, abajo,
    tiempo_en_palabras,
};
use yssa_core::partida::Partida;

use crate::interfaz::{Letra, Movimiento, Pausa, Piezas};
use crate::teclas::Pulsadas;
use crate::valle::{Bitacora, Dialogo, Juego, MapaDelValle, Paneles, Vista};

const CONTEMPLACION_RON: &str = include_str!("../../../assets/progresion/contemplacion.ron");

static CONTEMPLACION: LazyLock<Contemplacion> = LazyLock::new(|| {
    Contemplacion::leer(CONTEMPLACION_RON).expect("contemplacion.ron debe cargar")
});

fn contemplacion() -> &'static Contemplacion {
    &CONTEMPLACION
}

/// Si desde aquí se puede mirar por la cubierta.
pub(crate) fn a_mano(partida: &Partida) -> bool {
    contemplacion().a_mano(partida)
}

/// Si esa acción del guion se hace en la cubierta y no con la tecla de mirar.
pub(crate) fn es_de_la_cubierta(partida: &Partida, accion: &str) -> bool {
    contemplacion().es_de_la_cubierta(partida, accion)
}

// --- lo que hay a la vista ---------------------------------------------------

/// Una línea de la lista de lo que se puede mirar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Renglon {
    /// Algo que el guion ofrece.
    Mirar(usize),
    /// Las grabaciones, ya vistas: se vuelven a poner sin que cueste.
    Repasar(usize),
    /// El Valle, sin más que verlo.
    Abajo,
    /// Los mensajes ya abiertos, en la repisa.
    Repisa,
}

impl Renglon {
    fn mirada(self) -> Option<&'static Mirada> {
        match self {
            Renglon::Mirar(i) | Renglon::Repasar(i) => contemplacion().miradas.get(i),
            _ => None,
        }
    }

    fn nombre(self) -> String {
        match self {
            Renglon::Mirar(_) => self.mirada().map(|m| m.nombre.clone()).unwrap_or_default(),
            Renglon::Repasar(_) => self
                .mirada()
                .map(|m| format!("{}, otra vez", m.nombre))
                .unwrap_or_default(),
            Renglon::Abajo => "El Valle, abajo".into(),
            Renglon::Repisa => "La repisa".into(),
        }
    }

    fn es_del_hilo(self) -> bool {
        matches!(self, Renglon::Mirar(_)) && self.mirada().is_some_and(|m| m.hilo)
    }
}

/// Lo que se puede mirar ahora: el hilo, lo de lado, lo que siempre está y,
/// al final del todo, lo que acaba el círculo antes de tiempo.
fn renglones(p: &Partida) -> Vec<Renglon> {
    let c = contemplacion();
    let (acaban, sigue): (Vec<usize>, Vec<usize>) = c.ofrecidas(p).into_iter().partition(|i| {
        let m = &c.miradas[*i];
        !m.hilo && matches!(m.modo, Modo::Decision { .. } | Modo::Asiento { .. })
    });
    let mut v: Vec<Renglon> = sigue.into_iter().map(Renglon::Mirar).collect();
    v.extend(
        c.miradas
            .iter()
            .enumerate()
            .filter(|(_, m)| {
                matches!(m.modo, Modo::Grabaciones { .. }) && p.mundo.hechos.contains(&m.cumple)
            })
            .map(|(i, _)| Renglon::Repasar(i)),
    );
    if !repisa(p).is_empty() {
        v.push(Renglon::Repisa);
    }
    v.push(Renglon::Abajo);
    v.extend(acaban.into_iter().map(Renglon::Mirar));
    v
}

fn clave_de_repisa(cumple: &str) -> String {
    format!("c5_repisa_{cumple}")
}

/// Los mensajes abiertos, en el orden en que se dejaron.
fn repisa(p: &Partida) -> Vec<usize> {
    let c = contemplacion();
    let mut v: Vec<usize> = (0..c.miradas.len())
        .filter(|i| {
            let m = &c.miradas[*i];
            matches!(m.modo, Modo::Paquete) && p.mundo.hechos.contains(&m.cumple)
        })
        .collect();
    v.sort_by_key(|i| {
        let clave = clave_de_repisa(&c.miradas[*i].cumple);
        p.mundo
            .claves
            .get(&clave)
            .copied()
            .unwrap_or(100 + *i as i32)
    });
    v
}

/// Lo que se dice antes de algo que no tiene vuelta.
fn antes_de_decidir(p: &Partida, m: &Mirada) -> &'static str {
    let hizo = |h: &str| p.mundo.hechos.contains(h);
    match m.cumple.as_str() {
        "envio_la_orden" if !hizo("transfirio_todo") => {
            "Ada se queda sin los planos. No habrá otro momento para dárselos."
        }
        "envio_la_orden" if !hizo("respondio_tres_pausa_tres") => {
            "No has contestado a los tres destellos. ¿Volver ya?"
        }
        "envio_la_orden" => "Está todo dado. ¿Volver?",
        _ => "Si vuelves ahora, lo que falta por mirar se queda sin mirar. ¿Volver ya?",
    }
}

/// Lo que cuesta, dicho antes de gastarlo.
fn precio(p: &Partida, m: &Mirada) -> String {
    match contemplacion().cuesta(p, m) {
        0 => "Abajo no pasa ni un día.".into(),
        dias => {
            let cuanto = tiempo_en_palabras(dias);
            let pasa = if cuanto.starts_with("un ") {
                "pasará"
            } else {
                "pasarán"
            };
            format!("Abajo {pasa} {cuanto}.")
        }
    }
}

// --- una mirada en marcha ----------------------------------------------------

/// Lo que tarda en darse por hecha una mirada cuando ya está todo hecho.
const CIERRE_S: f32 = 1.4;
/// Lo que se deja leer la palabra tachada antes de seguir.
const CIERRE_DEL_SILENCIO_S: f32 = 5.0;
/// Lo que se espera con el mando donde no es antes de decir algo.
const PISTA_S: f32 = 6.0;
/// Lo que se tarda, como poco, en decir que sí a algo sin vuelta.
const PENSARLO_S: f32 = 0.6;
/// El rato que el narrador no puede mirar la pantalla tras ver el brote.
const APARTA_LA_VISTA_S: f32 = 8.0;
/// Los pasos hasta la ventana: la pantalla de la pared, la consola, el vidrio.
const PASOS_A_LA_VENTANA: u32 = 2;

/// Por dónde va lo que se está mirando.
#[derive(Debug, Clone, Default)]
struct Mira {
    /// Segundos desde que se abrió, y desde que no se toca nada.
    t: f32,
    quieto: f32,
    mando: Mando,
    /// Segundos que han pasado al otro lado del mando.
    sim: f64,
    paso: u32,
    /// Lo que lleva hecho algo que se hace manteniendo la tecla, de 0 a 1.
    parte: f32,
    cursor: usize,
    toma: usize,
    /// Las grabaciones que ya se vieron moverse, y lo que se lleva viendo esta.
    vistas: [bool; 3],
    viendo: f32,
    /// Segundos de la planta desde que la tocan.
    toque: Option<f64>,
    trazo: Trazo,
    destellos: Destellos,
    /// La vuelta que llevan las ruedas de Emil y de Nora.
    vuelta: f32,
    aviso: &'static str,
    /// Segundos desde que está hecha.
    cierre: Option<f32>,
}

/// Qué pasa después de una tecla.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tras {
    Sigue,
    /// Volver a la lista.
    Dejar,
    /// En la repisa: poner delante el mensaje elegido.
    Delante,
}

impl Mira {
    fn hecha(&mut self) {
        self.cierre.get_or_insert(0.0);
        self.aviso = "";
    }

    /// Hasta dónde llega el mando en esta mirada; `None` si no hay mando.
    fn tope(renglon: Renglon) -> Option<usize> {
        let ultimo = contemplacion().ritmos.len() - 1;
        match renglon.mirada().map(|m| &m.modo) {
            None => (renglon == Renglon::Abajo).then_some(ultimo),
            Some(Modo::Grabaciones { .. } | Modo::Anillo { .. } | Modo::Circulos { .. }) => {
                Some(ultimo)
            }
            Some(Modo::Silencio { hasta, .. }) => Some(*hasta),
            Some(_) => None,
        }
    }

    fn cambiar_de_toma(&mut self, toma: usize) {
        self.toma = toma;
        self.sim = 0.0;
        self.viendo = 0.0;
        self.toque = None;
        self.quieto = 0.0;
        self.aviso = "";
    }

    fn tecla(&mut self, tecla: KeyCode, renglon: Renglon, p: &Partida) -> Tras {
        use KeyCode::*;
        if matches!(tecla, KeyQ | Tab) {
            return Tras::Dejar;
        }
        if self.cierre.is_some() {
            return Tras::Sigue;
        }
        self.quieto = 0.0;
        let lado = match tecla {
            KeyA | ArrowLeft => -1,
            KeyD | ArrowRight => 1,
            _ => 0,
        };
        let alto = match tecla {
            KeyW | ArrowUp => -1,
            KeyS | ArrowDown => 1,
            _ => 0,
        };
        let hace = matches!(tecla, KeyF | KeyE);
        if lado != 0
            && let Some(tope) = Mira::tope(renglon)
        {
            self.mando.mover(lado, tope);
            self.viendo = 0.0;
            self.aviso = "";
            return Tras::Sigue;
        }
        let rueda =
            |i: usize, pasos: i32, n: usize| (i as i32 + pasos).rem_euclid(n as i32) as usize;
        if renglon == Renglon::Repisa {
            let n = repisa(p).len().max(1);
            self.cursor = rueda(self.cursor.min(n - 1), lado + alto, n);
            return if hace { Tras::Delante } else { Tras::Sigue };
        }
        let Some(m) = renglon.mirada() else {
            return Tras::Sigue;
        };
        match &m.modo {
            Modo::Seguir if hace && self.paso < PASOS_A_LA_VENTANA => self.paso += 1,
            Modo::Grabaciones { tomas } => {
                if alto != 0 {
                    self.cambiar_de_toma(rueda(self.toma, alto, tomas.len()));
                } else if hace && tomas[self.toma].id == Grabada::Planta {
                    self.toque = Some(0.0);
                }
            }
            Modo::Tabla { pares } => {
                let quedan = pares.len() - self.paso as usize;
                if quedan == 0 {
                    return Tras::Sigue;
                }
                if alto != 0 {
                    self.cursor = rueda(self.cursor, alto, quedan);
                    self.aviso = "";
                } else if hace {
                    let sueltas = sueltas(pares.len(), self.paso as usize);
                    if sueltas[self.cursor.min(quedan - 1)] == self.paso as usize {
                        self.paso += 1;
                        self.cursor = 0;
                        self.aviso = "";
                        if self.paso as usize == pares.len() {
                            self.hecha();
                        }
                    } else {
                        self.aviso = "Se parecen. Pero no es la misma.";
                    }
                }
            }
            Modo::Gesto { veces, .. } if hace => {
                self.paso += 1;
                if self.paso >= *veces {
                    self.hecha();
                }
            }
            Modo::Comillas if hace => {
                self.paso += 1;
                if self.paso >= 2 {
                    self.hecha();
                }
            }
            Modo::Paquete if hace => {
                if self.paso == 0 {
                    self.paso = 1;
                    self.t = 0.0;
                } else if self.t > PENSARLO_S {
                    self.hecha();
                }
            }
            Modo::Destellos if hace && self.destellos.dar() => self.hecha(),
            // Como todo lo que no tiene vuelta en la cápsula: con su tecla,
            // y después de leer lo que se pregunta.
            Modo::Decision { .. } if tecla == Enter => return Tras::Dejar,
            Modo::Decision { .. } if tecla == crate::desvios::TECLA && self.t > PENSARLO_S => {
                self.hecha();
            }
            Modo::Escuchar { .. } => self.aviso = "Ada espera a que sueltes el mando.",
            Modo::Asiento { .. } => return Tras::Dejar,
            _ => {}
        }
        Tras::Sigue
    }

    /// Pasa el rato. `manos` dice si se mantiene la tecla de hacer; devuelve
    /// si la mirada ya se puede dar por hecha.
    fn avanzar(&mut self, dt: f32, manos: bool, renglon: Renglon) -> bool {
        let c = contemplacion();
        self.t += dt;
        self.quieto = if manos { 0.0 } else { self.quieto + dt };
        self.mando.avanzar(dt);
        let corre = dt as f64 * self.mando.factor(&c.ritmos);
        self.sim += corre;
        let modo = renglon.mirada().map(|m| &m.modo);
        if let Some(cierre) = &mut self.cierre {
            *cierre += dt;
            let dura = match modo {
                Some(Modo::Silencio { .. }) => CIERRE_DEL_SILENCIO_S,
                _ => CIERRE_S,
            };
            return *cierre >= dura;
        }
        match modo {
            Some(Modo::Seguir) => {
                let hacia = self.paso as f32;
                self.parte += (hacia - self.parte).clamp(-dt / 0.9, dt / 0.9);
                if self.parte >= PASOS_A_LA_VENTANA as f32 {
                    self.viendo += dt;
                    if self.viendo > 2.5 {
                        self.hecha();
                    }
                }
            }
            Some(Modo::Grabaciones { tomas }) => {
                self.ver_la_toma(dt, corre, tomas);
                // Al volver a ponerlas no hay nada que dar por hecho.
                if self.vistas.iter().all(|v| *v)
                    && self.viendo < 0.0
                    && matches!(renglon, Renglon::Mirar(_))
                {
                    self.hecha();
                }
            }
            Some(modo @ (Modo::Subir | Modo::Empujar)) => {
                let dura = if *modo == Modo::Subir { 2.0 } else { 2.6 };
                if manos {
                    self.parte = (self.parte + dt / dura).min(1.0);
                }
                if self.parte >= 1.0 {
                    self.hecha();
                }
            }
            Some(Modo::Escuchar { segundos }) => {
                if self.quieto > 2.0 {
                    self.aviso = "";
                }
                // Lo ya oído se pierde despacio: soltar vuelve a acercarla.
                self.parte = if self.quieto <= 0.4 {
                    (self.parte - dt * 1.5).max(0.0)
                } else {
                    self.parte + dt / segundos
                };
                if self.quieto >= *segundos {
                    self.hecha();
                }
            }
            Some(Modo::Asiento { segundos }) if self.quieto >= *segundos => self.hecha(),
            Some(Modo::Anillo { segundos }) => {
                self.vuelta = (self.vuelta + dt * 0.12 * self.mando.apremio()).fract();
                let arriba = self.mando.muesca + 1 == c.ritmos.len() && self.mando.quieto();
                self.viendo = if arriba { self.viendo + dt } else { 0.0 };
                self.aviso = if arriba {
                    "Aquí ya no hay quien las mida."
                } else if self.quieto > PISTA_S {
                    "Una vuelve a entrar en sí misma. Las otras van en fila. Todavía."
                } else {
                    self.aviso
                };
                if self.viendo >= *segundos {
                    self.hecha();
                }
            }
            Some(Modo::Circulos { cuantos }) => {
                self.trazo.avanzar(dt * self.mando.apremio(), *cuantos);
                let despacio = self.mando.muesca < 3 && self.trazo.cerrados >= 1;
                self.aviso = if self.quieto > PISTA_S && despacio {
                    "Cada uno tarda más que el de dentro. La mano puede ir más deprisa."
                } else {
                    ""
                };
                if self.trazo.cerrados >= *cuantos {
                    self.hecha();
                }
            }
            Some(Modo::Silencio { segundos, .. }) => {
                self.parte = (self.parte + dt * self.mando.apremio() / segundos).min(1.0);
                if self.parte >= 1.0 {
                    self.hecha();
                }
            }
            Some(Modo::Destellos) => {
                self.destellos.avanzar(dt);
                self.aviso = if self.destellos.hizo_la_pausa() {
                    "Ahora, otras tres."
                } else {
                    ""
                };
            }
            _ => {}
        }
        false
    }

    /// Una grabación: cuenta lo que se la ve moverse y, si el mando está
    /// donde no es, al rato lo dice.
    fn ver_la_toma(&mut self, dt: f32, corre: f64, tomas: &[Toma]) {
        let toma = &tomas[self.toma];
        if let Some(toque) = &mut self.toque {
            *toque += corre;
        }
        // Ya se vio: se deja ver un momento y se pasa a la que falte.
        if self.viendo < 0.0 {
            self.viendo = (self.viendo + dt).min(-0.001);
            if self.viendo >= -0.001 {
                match (0..tomas.len()).find(|i| !self.vistas[*i]) {
                    Some(falta) => self.cambiar_de_toma(falta),
                    None => self.viendo = 0.0,
                }
            }
            return;
        }
        let aspecto = toma.aspecto(self.mando.muesca);
        let se_mueve = aspecto == Aspecto::SeMueve
            && self.mando.quieto()
            && match toma.id {
                Grabada::Planta => self.toque.is_some_and(|t| t > 0.4 && pliegue(0, t) > 0.02),
                _ => true,
            };
        if se_mueve {
            self.viendo += dt;
            self.aviso = "";
            let vista = match toma.id {
                Grabada::Planta => self.toque.is_some_and(|t| t > DURA_EL_PLIEGUE_S),
                _ => self.viendo >= toma.mirar,
            };
            if vista && !self.vistas[self.toma] {
                self.vistas[self.toma] = true;
                self.viendo = -2.6;
            }
            return;
        }
        if self.quieto > PISTA_S {
            self.aviso = match (toma.id, aspecto) {
                (Grabada::Planta, Aspecto::SeMueve) => "Está abierta. Alguien la toca.",
                (_, Aspecto::Temblor) => "Solo un temblor. Más despacio.",
                (_, Aspecto::Quieta) => "Nada todavía. Más deprisa.",
                (_, Aspecto::SeMueve) => "",
            };
        }
    }
}

/// Las frases de los otros que quedan sin su pareja, barajadas siempre igual:
/// la primera nunca es la que toca.
fn sueltas(cuantas: usize, atadas: usize) -> Vec<usize> {
    let quedan: Vec<usize> = (atadas..cuantas).collect();
    let n = quedan.len();
    (0..n).map(|i| quedan[(i + 1) % n]).collect()
}

/// Lo que tarda la planta en cerrarse entera, en segundos suyos.
const DURA_EL_PLIEGUE_S: f64 = 1.9;
const FOLIOLOS: usize = 9;

fn suave(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Lo cerrado que está el foliolo `i` (0, el de la punta) a esos segundos de
/// que la toquen. Se cierra en una ola; se abre a los diez minutos.
fn pliegue(i: usize, desde_el_toque: f64) -> f32 {
    let cierra = suave(((desde_el_toque - 0.4 - i as f64 * 0.12) / 0.5) as f32);
    let abre = suave(((desde_el_toque - 600.0 - i as f64 * 40.0) / 300.0) as f32);
    cierra * (1.0 - abre)
}

// --- la cubierta -------------------------------------------------------------

#[derive(Resource, Default)]
pub(crate) struct Cubierta {
    abierta: bool,
    /// Ya se asomó sola al empezar el círculo.
    asomada: bool,
    cursor: usize,
    mirando: Option<(Renglon, Mira)>,
    /// Lo último que se hizo, tal como quedó: es lo que se ve al leer.
    ultima: Option<(usize, Mira)>,
    /// La tecla de hacer está pulsada.
    manos: bool,
    /// Segundos que lleva abierta: con ellos respira lo que está vivo.
    reloj: f32,
    /// De 0 (la lista al lado) a 1 (solo lo que se mira).
    grande: f32,
    /// Lo que queda del fundido entre una imagen y otra.
    fundido: f32,
    imagen: Option<Imagen>,
    /// Segundos desde que cambió la imagen.
    desde_la_imagen: f32,
    /// De personas (0) a árboles (1), en la despedida.
    arboles: f32,
    /// Ya se sabe que llegó la última hora.
    ultima_hora: bool,
    /// Lo que queda sin poder mirar la pantalla.
    aparta: f32,
    /// La última nota del margen y lo que lleva a la vista.
    nota: String,
    edad_de_la_nota: f32,
}

/// Qué imagen se ve, para fundir al cambiar.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Imagen {
    De(Renglon),
    Habla(&'static str),
    /// Todavía de espaldas, sin haber mirado nada.
    DeEspaldas,
    Copas,
    /// El reloj de pared que alguien pone en la mano a quien volvió antes.
    Reloj,
    Despedida,
}

impl Cubierta {
    /// Si se está mirando por ella.
    pub(crate) fn abierta(&self) -> bool {
        self.abierta
    }

    /// Lo que se mira pide decidir: hacerlo o dejarlo.
    pub(crate) fn decidiendo(&self) -> bool {
        self.mirando
            .as_ref()
            .and_then(|(r, _)| r.mirada())
            .is_some_and(|m| matches!(m.modo, Modo::Decision { .. }))
    }

    pub(crate) fn a_la_vista(&self, p: &Partida, paneles: &Paneles, vista: &Vista) -> bool {
        self.abierta
            && a_mano(p)
            && *vista == Vista::Valle
            && !paneles.cuaderno
            && !paneles.a_pantalla_limpia()
    }

    fn elegido(&self, p: &Partida) -> Renglon {
        let v = renglones(p);
        v[self.cursor.min(v.len() - 1)]
    }

    /// Una tecla con la cubierta delante y nada que leer. Devuelve si hay
    /// que dejarla pasar (el cuaderno).
    fn tecla(&mut self, tecla: KeyCode, p: &mut Partida) -> bool {
        use KeyCode::*;
        if let Some((renglon, mira)) = &mut self.mirando {
            match mira.tecla(tecla, *renglon, p) {
                Tras::Sigue => {}
                Tras::Dejar => self.mirando = None,
                Tras::Delante => {
                    let mut orden = repisa(p);
                    if mira.cursor < orden.len() {
                        let elegido = orden.remove(mira.cursor);
                        orden.insert(0, elegido);
                        mira.cursor = 0;
                    }
                    for (sitio, i) in orden.into_iter().enumerate() {
                        let clave = clave_de_repisa(&contemplacion().miradas[i].cumple);
                        p.mundo.claves.insert(clave, sitio as i32);
                    }
                }
            }
            return false;
        }
        let cuantos = renglones(p).len();
        self.cursor = self.cursor.min(cuantos - 1);
        match tecla {
            KeyW | ArrowUp => self.cursor = (self.cursor + cuantos - 1) % cuantos,
            KeyS | ArrowDown => self.cursor = (self.cursor + 1) % cuantos,
            KeyF | KeyE if self.aparta <= 0.0 => {
                self.mirando = Some((self.elegido(p), Mira::default()));
                // La pulsación que abre no empieza ya a empujar.
                self.manos = false;
            }
            KeyQ => self.abierta = false,
            Tab => return true,
            _ => {}
        }
        false
    }

    /// Pasa el rato con la cubierta delante. Devuelve lo que se acaba de
    /// cumplir, para que el guion conteste.
    fn avanzar(&mut self, dt: f32, p: &Partida, dialogo: &Dialogo, vivo: bool) -> Option<usize> {
        let leyendo = !dialogo.vacio();
        self.reloj += dt;
        self.desde_la_imagen += dt;
        self.edad_de_la_nota += dt;
        self.fundido = (self.fundido - dt / 0.45).max(0.0);
        let hacia = if self.mirando.is_some() || leyendo {
            1.0
        } else {
            0.0
        };
        let paso = if vivo { dt / 0.5 } else { 1.0 };
        self.grande += (hacia - self.grande).clamp(-paso, paso);
        // Con la última hora cambia todo lo que hay a la vista: se señala lo
        // primero de ella.
        let llego = p.mundo.hechos.contains("la_ultima_hora");
        if llego && !self.ultima_hora {
            self.cursor = renglones(p)
                .iter()
                .position(|r| r.mirada().is_some_and(|m| m.cumple == "transfirio_todo"))
                .unwrap_or(0);
        }
        self.ultima_hora = llego;
        let imagen = self.que_imagen(p, dialogo);
        if self.imagen != Some(imagen) {
            self.imagen = Some(imagen);
            self.fundido = 1.0;
            self.desde_la_imagen = 0.0;
        }
        if imagen == Imagen::Despedida {
            // El guion lo cuenta en cinco líneas; en la tercera se frenan.
            let hacia = match dialogo.cola.len() {
                4.. => 0.0,
                3 => 0.45,
                _ => 1.0,
            };
            self.arboles += (hacia - self.arboles).clamp(0.0, dt / 5.0);
        } else {
            self.arboles = 0.0;
        }
        if leyendo {
            return None;
        }
        self.aparta = (self.aparta - dt).max(0.0);
        let (renglon, mira) = self.mirando.as_mut()?;
        if !mira.avanzar(dt, self.manos, *renglon) {
            return None;
        }
        let Renglon::Mirar(i) = *renglon else {
            return None;
        };
        self.ultima = self.mirando.take().map(|(_, m)| (i, m));
        if contemplacion().miradas[i].modo == Modo::Empujar {
            self.aparta = APARTA_LA_VISTA_S;
        }
        Some(i)
    }

    /// Lo que se ve: lo que se mira, lo que se leía o lo que hay bajo el
    /// cursor.
    fn que_imagen(&self, p: &Partida, dialogo: &Dialogo) -> Imagen {
        let acaba = |i: usize| {
            matches!(
                contemplacion().miradas[i].cumple.as_str(),
                "envio_la_orden" | "dejo_agotar_la_reserva"
            )
        };
        if let Some((renglon, _)) = &self.mirando {
            return Imagen::De(*renglon);
        }
        if dialogo.vacio() {
            return Imagen::De(self.elegido(p));
        }
        // Lo que se cuenta de alguien va antes de lo que dice: ya se le ve.
        let quien = dialogo
            .cola
            .iter()
            .take(2)
            .map(|(q, _)| q.to_lowercase())
            .find(|q| !q.is_empty())
            .unwrap_or_default();
        match &self.ultima {
            None => Imagen::DeEspaldas,
            Some((i, _)) if acaba(*i) => Imagen::Despedida,
            Some((i, _)) => {
                let modo = &contemplacion().miradas[*i].modo;
                match (quien.as_str(), modo) {
                    ("noa", Modo::Decision { .. }) => Imagen::Reloj,
                    ("nora", _) => Imagen::Habla("nora"),
                    ("ada", Modo::Escuchar { .. }) => Imagen::Habla("ada_sentada"),
                    ("ada", _) => Imagen::Habla("ada"),
                    (_, Modo::Seguir) => Imagen::Copas,
                    _ => Imagen::De(Renglon::Mirar(*i)),
                }
            }
        }
    }
}

// --- el lienzo ---------------------------------------------------------------

/// El tamaño para el que están pintadas las láminas y para el que está
/// pensada la mesa donde van.
const LAMINA: Vec2 = Vec2::new(1200.0, 675.0);
const MESA: Vec2 = Vec2::new(1280.0, 720.0);

/// Una pieza dibujada: por su centro, girada y teñida. Sin nombre es un
/// rectángulo liso.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Pieza {
    que: &'static str,
    en: Vec2,
    tam: Vec2,
    giro: f32,
    color: Color,
    /// Qué trozo del dibujo se ve, en sus px; entero si no se dice.
    trozo: Option<Rect>,
}

#[derive(Clone, PartialEq)]
struct Letrero {
    texto: String,
    /// La esquina de arriba a la izquierda, o el centro de arriba.
    en: Vec2,
    ancho: f32,
    px: f32,
    letra: Letra,
    color: Color,
    centrado: bool,
}

/// Lo que se ve en un cuadro: lo de dentro de la lámina, en sus medidas, y
/// lo que la rodea, en las de la mesa.
#[derive(Default)]
struct Lienzo {
    dentro: Vec<Pieza>,
    letras_dentro: Vec<Letrero>,
    fuera: Vec<Pieza>,
    letras_fuera: Vec<Letrero>,
}

const PAPEL: Color = Color::srgb(0.957, 0.925, 0.851);
const TINTA: Color = Color::srgb(0.20, 0.14, 0.10);
const TINTA_DE_LADO: Color = Color::srgb(0.40, 0.32, 0.26);
const A_MANO: Color = Color::srgb(0.27, 0.22, 0.36);
const OSCURO: Color = Color::srgb(0.10, 0.09, 0.12);

impl Lienzo {
    fn foto(&mut self, que: &'static str, alfa: f32) {
        self.pieza(que, LAMINA / 2.0, LAMINA, 0.0, alfa);
    }

    fn pieza(&mut self, que: &'static str, en: Vec2, tam: Vec2, giro: f32, alfa: f32) {
        self.tinte(que, en, tam, giro, Color::WHITE.with_alpha(alfa));
    }

    fn tinte(&mut self, que: &'static str, en: Vec2, tam: Vec2, giro: f32, color: Color) {
        if color.alpha() > 0.004 {
            self.dentro.push(Pieza {
                que,
                en,
                tam,
                giro,
                color,
                trozo: None,
            });
        }
    }

    /// Una pieza de la que solo se ve lo que cae dentro de un marco;
    /// `natural` es lo que mide su dibujo.
    fn asomada(&mut self, que: &'static str, r: Rect, natural: Vec2, marco: Rect) {
        let ve = r.intersect(marco);
        if ve.is_empty() {
            return;
        }
        let q = natural / r.size();
        self.dentro.push(Pieza {
            que,
            en: ve.center(),
            tam: ve.size(),
            giro: 0.0,
            color: Color::WHITE,
            trozo: Some(Rect::from_corners(
                (ve.min - r.min) * q,
                (ve.max - r.min) * q,
            )),
        });
    }

    /// Un tallo o una raíz: trazos seguidos que se pisan, a lo largo de una
    /// línea dada por puntos.
    fn hebra(&mut self, que: &'static str, puntos: &[(Vec2, f32)], alfa: f32) {
        for par in puntos.windows(2) {
            let ((a, grueso), (b, _)) = (par[0], par[1]);
            let largo = (b - a).length() * 2.4 + grueso;
            self.pieza(
                que,
                (a + b) / 2.0,
                v(largo, grueso),
                (b - a).to_angle(),
                alfa,
            );
        }
    }

    fn velo(&mut self, color: Color) {
        self.tinte("", LAMINA / 2.0, LAMINA, 0.0, color);
    }

    /// Una hoja sujeta por el rabillo.
    fn hoja(&mut self, que: &'static str, rabillo: Vec2, tam: Vec2, giro: f32, alfa: f32) {
        let centro = rabillo + Vec2::from_angle(giro) * tam.x / 2.0;
        self.pieza(que, centro, tam, giro, alfa);
    }

    fn escribir(&mut self, texto: impl Into<String>, en: Vec2, ancho: f32, px: f32, color: Color) {
        self.letras_dentro.push(Letrero {
            texto: texto.into(),
            en,
            ancho,
            px,
            letra: Letra::Mano,
            color,
            centrado: true,
        });
    }

    fn rotular(
        &mut self,
        texto: impl Into<String>,
        en: Vec2,
        ancho: f32,
        px: f32,
        letra: Letra,
        color: Color,
    ) {
        self.letras_fuera.push(Letrero {
            texto: texto.into(),
            en,
            ancho,
            px,
            letra,
            color,
            centrado: false,
        });
    }
}

/// Lo que mueve lo que se dibuja, además de la propia mirada.
#[derive(Clone, Copy)]
struct Aire {
    /// Segundos de reloj; quieto si se pidió menos movimiento.
    reloj: f32,
    vivo: bool,
}

impl Aire {
    fn vaiven(self, cada: f32, desfase: f32) -> f32 {
        if self.vivo {
            (self.reloj / cada * TAU + desfase).sin()
        } else {
            0.0
        }
    }

    /// Si en este momento parpadea alguien.
    fn parpadea(self) -> bool {
        self.vivo && self.reloj % 4.3 < 0.14
    }
}

fn v(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

/// Un número al azar, siempre el mismo para la misma semilla.
fn azar(n: usize) -> f32 {
    ((n as f32 * 12.9898).sin() * 43_758.547).rem_euclid(1.0)
}

fn retrato(l: &mut Lienzo, quien: &'static str, habla: bool, aire: Aire) {
    let (cierra, abre) = match quien {
        "ada" => ("ada_cierra", ""),
        "nora" => ("nora_cierra", ""),
        "ada_sentada" => ("ada_sentada_cierra", "ada_sentada_habla"),
        "todas" => ("todas_cierran", ""),
        _ => ("", ""),
    };
    l.foto(quien, 1.0);
    if !cierra.is_empty() && aire.parpadea() {
        l.foto(cierra, 1.0);
    }
    if habla && !abre.is_empty() && aire.vaiven(0.42, 0.0) + aire.vaiven(1.1, 1.0) > 0.35 {
        l.foto(abre, 1.0);
    }
}

fn lamina_de(l: &mut Lienzo, lamina: Lamina, aire: Aire) {
    match lamina {
        Lamina::Ada => retrato(l, "ada", false, aire),
        Lamina::Nora => retrato(l, "nora", false, aire),
        Lamina::Todas => retrato(l, "todas", false, aire),
        Lamina::Hilera => l.foto("hilera", 1.0),
        Lamina::Abajo => el_valle(l, 0.0, None, aire),
        Lamina::Mensaje => {
            l.foto("libreta", 1.0);
            l.escribir("No me acuerdo de ti.", v(600.0, 210.0), 900.0, 62.0, A_MANO);
            l.escribir("Lo arreglé yo.", v(600.0, 340.0), 900.0, 62.0, A_MANO);
        }
        Lamina::Libro => {
            l.foto("libreta", 1.0);
            l.escribir(
                "La posesión entera, simultánea y perfecta de una vida sin término.",
                v(600.0, 220.0),
                760.0,
                56.0,
                A_MANO,
            );
        }
    }
}

/// La calle a la que se acerca la mirada cuando va despacio.
const LA_CALLE: Vec2 = Vec2::new(640.0, 505.0);
/// Por dónde anda la gente: la altura de cada calle y hacia dónde.
const CALLES: [(f32, f32); 6] = [
    (548.0, 1.0),
    (575.0, -1.0),
    (446.0, 1.0),
    (470.0, -1.0),
    (300.0, 1.0),
    (180.0, -1.0),
];
/// La hoja de siluetas: lo que mide cada una y cuántos tiempos tiene el paso.
const SILUETA: Vec2 = Vec2::new(100.0, 150.0);
const TIEMPOS: usize = 8;

/// El Valle visto desde arriba. Con el mando, su polvo con prisa se vuelve
/// gente: `mirando` trae el paso al que se mira y si solo queda una estela
/// que se reconoce.
fn el_valle(l: &mut Lienzo, sim: f64, mirando: Option<(f32, bool)>, aire: Aire) {
    // Un poco crecida, para que no asome el borde roto del mapa.
    let (tam, medio) = (LAMINA * 1.25, v(742.0, 413.0));
    let Some((valor, queda)) = mirando else {
        l.pieza("valle_abajo", medio, tam, 0.0, 1.0);
        return;
    };
    // Cuanto más despacio se mira, más cerca se está y más cuerpo tienen.
    let cerca = 1.0 - suave(valor / 1.1);
    let z = 1.0 + 1.1 * cerca;
    let foco = (LAMINA / 2.0).lerp(LA_CALLE, cerca);
    let en = |p: Vec2| (p - foco) * z + LAMINA / 2.0;
    l.pieza("valle_abajo", en(medio), tam * z, 0.0, 1.0);
    l.velo(OSCURO.with_alpha(0.34));
    let calido = Color::srgb(1.0, 0.90, 0.66);
    // Los días, si van despacio como para contarlos.
    if valor > 2.4 && aire.vivo {
        let noche = 0.5 - 0.5 * ((sim / 86_400.0).fract() as f32 * TAU).cos();
        let cuenta = suave((valor - 2.4) / 0.4) * (1.0 - suave((valor - 3.1) / 0.6));
        l.velo(Color::srgb(0.10, 0.12, 0.30).with_alpha(0.38 * noche * cuenta));
    }
    // Más deprisa que un paso ya no hay nadie: hay por dónde se pasa.
    let raya = suave((valor - 1.1) / 0.9);
    let calma = suave((valor - 3.4) / 0.8);
    for (i, (y, _)) in CALLES.into_iter().enumerate() {
        for k in 0..5 {
            let late = 0.5 + 0.5 * aire.vaiven(1.1 + 0.3 * azar(i * 7 + k), k as f32 * 2.1);
            let fuerza = raya * (0.20 + 0.34 * late * (1.0 - calma) + 0.12 * calma);
            l.tinte(
                "luz",
                en(v(120.0 + 240.0 * k as f32, y)),
                v(440.0, 22.0 + 10.0 * calma) * z,
                0.0,
                calido.with_alpha(fuerza),
            );
        }
    }
    let cuerpo = suave((0.75 - valor) / 0.75);
    for i in 0..18 {
        let (y, hacia) = CALLES[i % CALLES.len()];
        // A su paso, un segundo suyo es media calle: por eso son polvo.
        let andado = sim * (260.0 + 160.0 * azar(i) as f64) + azar(i + 30) as f64 * 1500.0;
        let x = (andado % 1500.0) as f32 - 150.0;
        let x = if hacia > 0.0 { x } else { 1200.0 - x };
        let sitio = en(v(x, y + 10.0 * (azar(i + 60) - 0.5)));
        let mota = 1.0 - raya;
        l.tinte(
            "luz",
            sitio,
            v(30.0, 13.0) * (1.0 + 0.6 * cerca),
            0.0,
            calido.with_alpha(0.85 * mota * (1.0 - cuerpo)),
        );
        if cuerpo > 0.01 {
            let tiempo = 1 + (andado / 4.6) as usize % TIEMPOS;
            let fila = i % 3 + if hacia > 0.0 { 0 } else { 3 };
            fantasma(
                l,
                sitio,
                tiempo,
                fila,
                Color::WHITE.with_alpha(0.72 * cuerpo),
            );
        }
    }
    if queda {
        // La última estela cálida, más quieta que las otras.
        let sitio = en(v(668.0, 512.0));
        let late = 0.34 + 0.06 * aire.vaiven(5.0, 0.0);
        let suya = Color::srgb(1.0, 0.74, 0.36);
        l.tinte(
            "luz",
            sitio,
            Vec2::splat(74.0 * z),
            0.0,
            suya.with_alpha(late),
        );
        if cuerpo > 0.01 {
            fantasma(
                l,
                sitio,
                0,
                0,
                Color::srgb(1.0, 0.84, 0.56).with_alpha(cuerpo),
            );
        } else {
            l.tinte("luz", sitio, v(15.0, 24.0), 0.0, suya);
        }
    }
}

/// Alguien de abajo, sin cara ni nombre: `tiempo` 0 es de pie.
fn fantasma(l: &mut Lienzo, pies: Vec2, tiempo: usize, fila: usize, color: Color) {
    let esquina = v(tiempo as f32, fila as f32) * SILUETA;
    l.dentro.push(Pieza {
        que: "gente",
        en: pies - v(0.0, SILUETA.y * 0.42),
        tam: SILUETA,
        giro: 0.0,
        color,
        trozo: Some(Rect::from_corners(esquina, esquina + SILUETA)),
    });
}

/// Lo que se ve por la ventana de Nora, a cualquier tamaño.
fn los_verdes(l: &mut Lienzo, centro: Vec2, escala: f32, aire: Aire) {
    let en = |p: Vec2| centro + (p - LAMINA / 2.0) * escala;
    l.pieza("ventana_cielo", centro, LAMINA * escala, 0.0, 1.0);
    l.pieza("ventana_troncos", centro, LAMINA * escala, 0.0, 1.0);
    const MATA: Vec2 = Vec2::new(460.0, 360.0);
    const MATAS: [(f32, f32, f32, &str); 9] = [
        (90.0, 40.0, 1.0, "follaje_0"),
        (330.0, -10.0, 1.1, "follaje_1"),
        (600.0, 40.0, 1.0, "follaje_2"),
        (860.0, -10.0, 1.1, "follaje_3"),
        (1110.0, 50.0, 1.0, "follaje_0"),
        (210.0, 190.0, 0.7, "follaje_2"),
        (500.0, 170.0, 0.6, "follaje_3"),
        (760.0, 190.0, 0.65, "follaje_1"),
        (1010.0, 200.0, 0.7, "follaje_2"),
    ];
    for (i, (x, y, s, que)) in MATAS.into_iter().enumerate() {
        let f = i as f32 * 1.7;
        let mece = v(
            aire.vaiven(5.2, f) * 9.0 + aire.vaiven(2.3, f * 2.0) * 3.0,
            aire.vaiven(4.1, f + 1.0) * 5.0,
        );
        // En una pantalla las hojas no se salen del marco.
        l.asomada(
            que,
            Rect::from_center_size(en(v(x, y) + mece), MATA * s * escala),
            MATA,
            Rect::from_center_size(centro, LAMINA * escala),
        );
    }
}

fn dibujar_seguir(l: &mut Lienzo, m: &Mira, aire: Aire) {
    // Primero en la pantalla de la pared, luego en la consola; al final no
    // hay pantalla: es el vidrio.
    let (a, b) = (suave(m.parte), suave(m.parte - 1.0));
    let escala = 0.36 + 0.28 * a + 0.36 * b;
    let centro = v(300.0, 225.0)
        .lerp(v(560.0, 320.0), a)
        .lerp(LAMINA / 2.0, b);
    if m.parte < 1.99 {
        l.foto("nora_sin_ventana", 1.0);
        l.velo(OSCURO.with_alpha(0.45 * a));
        // El hueco de la imagen no llega del todo a los bordes del canto.
        let tam = LAMINA * escala;
        l.tinte("", centro, tam + v(18.0, 18.0), 0.0, OSCURO);
    }
    los_verdes(l, centro, escala, aire);
    if m.parte < 1.99 {
        // En pantalla, el verde llega con rayas.
        for i in 0..6 {
            let y = centro.y + (i as f32 - 2.5) / 6.0 * LAMINA.y * escala;
            l.tinte(
                "",
                v(centro.x, y),
                v(LAMINA.x * escala, 2.0),
                0.0,
                OSCURO.with_alpha(0.16 * (1.0 - b)),
            );
        }
    } else {
        l.foto("ventana_marco", (m.viendo * 2.0).min(1.0));
    }
}

/// Lo que se ve en una grabación por el paso al que va, aparte de lo que se
/// busca: a cada paso, algo que solo está ahí.
fn lo_de_cada_paso(l: &mut Lienzo, m: &Mira, aire: Aire, suelo: f32) {
    let bajo_tierra = suelo < 200.0;
    let valor = m.mando.valor();
    let cerca = |paso: f32| (1.0 - (valor - paso).abs() * 1.6).clamp(0.0, 1.0);
    // Más despacio que ellos: una gota que tarda en caer, un insecto que rema.
    let lento = cerca(0.0);
    if lento > 0.0 {
        let cae = (m.sim / 3.2).fract() as f32;
        let (de, a) = if bajo_tierra {
            // Aquí se filtra.
            (suelo + 10.0, 640.0)
        } else {
            (120.0, suelo)
        };
        let y = de + (a - de) * (cae * 1.6 - 0.4).clamp(0.0, 1.0).powi(2);
        l.pieza("gota", v(820.0, y), v(26.0, 34.0), 0.0, lento);
    }
    if lento > 0.0 && !bajo_tierra {
        let en = v(
            320.0 + 120.0 * (m.t * 0.20).sin(),
            250.0 + 26.0 * (m.t * 0.7).sin(),
        );
        let aleteo = (m.sim * TAU as f64 * 6.0).sin() as f32;
        for lado in [-1.0, 1.0] {
            l.pieza(
                "ala",
                en + v(-6.0 + 10.0 * lado, -20.0),
                v(56.0, 32.0),
                -0.9 + lado * 0.3 + aleteo * 0.7,
                0.8 * lento,
            );
        }
        l.pieza("bicho", en, v(66.0, 50.0), 0.0, lento);
    }
    // A su paso, el mismo insecto cruza y ya no está.
    let normal = cerca(1.0);
    if normal > 0.0 {
        let cruza = (m.sim / 5.0).fract() as f32;
        let x = -80.0 + 1500.0 * cruza;
        let y = if bajo_tierra {
            suelo - 24.0 + 6.0 * (cruza * 5.0).sin()
        } else {
            suelo - 150.0 + 60.0 * (cruza * 21.0).sin()
        };
        l.pieza("bicho", v(x, y), v(40.0, 30.0), 0.1, 0.85 * normal);
    }
    // En minutos, la luz de la ventana se corre por la pared.
    let minutos = cerca(2.0);
    if minutos > 0.0 && !bajo_tierra {
        let corre = (m.sim / 2400.0).fract() as f32;
        for i in 0..2 {
            l.tinte(
                "",
                v(-200.0 + 1600.0 * corre + i as f32 * 210.0, suelo * 0.5),
                v(150.0, suelo + 60.0),
                0.22,
                Color::srgb(1.0, 0.95, 0.70).with_alpha(0.24 * minutos),
            );
        }
    }
    // En horas, los días; más deprisa, ni eso: una luz que no es ninguna.
    if valor > 2.4 {
        let noche = 0.5 - 0.5 * ((m.sim / 86_400.0).fract() as f32 * TAU).cos();
        // Al pasar de un día por cada pocos segundos deja de parpadear.
        let distingue = if aire.vivo {
            1.0 - suave((valor - 3.1) / 0.6)
        } else {
            0.0
        };
        let cuanto = 0.30 * (noche * distingue + 0.45 * (1.0 - distingue));
        l.velo(Color::srgb(0.16, 0.18, 0.36).with_alpha(cuanto * suave((valor - 2.4) / 0.5)));
    }
}

fn dibujar_brote(l: &mut Lienzo, m: &Mira, aire: Aire) {
    l.foto("fondo_brote", 1.0);
    let valor = m.mando.valor();
    let dias = (m.sim / 86_400.0) as f32;
    let crece = 0.62 + 0.38 * (1.0 - (-dias / 4.0).exp());
    let alto = 390.0 * crece;
    let pie = v(600.0, 545.0);
    // Más deprisa de la cuenta no se ve moverse: se ve dónde ha estado.
    let emborrona = suave((valor - 3.2) / 0.7);
    let fantasmas = if emborrona > 0.02 { 3 } else { 1 };
    for f in 0..fantasmas {
        let vuelta = (m.sim / 7200.0).fract() as f32 * TAU;
        let fase = vuelta * (1.0 - emborrona) + f as f32 * TAU / 3.0 * emborrona;
        let tiembla = if aire.vivo {
            emborrona * 5.0 * (aire.reloj * 31.0 + f as f32 * 2.0).sin()
        } else {
            0.0
        };
        let alfa = 1.0 - emborrona * 0.62;
        let punto = |u: f32| {
            let dobla = u * u;
            pie + v(
                105.0 * dobla * fase.sin() + 30.0 * u * (u * PI).sin() + tiembla * u,
                -alto * u + 34.0 * dobla * (1.0 - fase.cos()) * 0.5,
            )
        };
        let n = 24;
        let tallo: Vec<(Vec2, f32)> = (0..=n)
            .map(|i| i as f32 / n as f32)
            .map(|u| (punto(u), 25.0 - 12.0 * u))
            .collect();
        l.hebra("tallo", &tallo, alfa);
        // Las hojas: se abren de día y se recogen de noche.
        let noche = 0.5 - 0.5 * ((m.sim / 86_400.0).fract() as f32 * TAU).cos();
        let recoge = noche * (1.0 - emborrona) + 0.5 * emborrona;
        for (u, tam) in [(0.42, 0.72), (0.70, 0.86), (0.985, 1.0)] {
            let nudo = punto(u);
            let inclina = (punto(u + 0.015) - punto(u - 0.015)).to_angle() + PI / 2.0;
            for lado in [-1.0, 1.0] {
                let sube = 0.25 + 0.85 * recoge;
                let giro = if lado > 0.0 { -sube } else { PI + sube };
                l.hoja(
                    "hoja",
                    nudo,
                    v(190.0, 88.0) * tam * (0.6 + 0.4 * crece),
                    giro + inclina,
                    alfa,
                );
            }
        }
    }
    lo_de_cada_paso(l, m, aire, 540.0);
}

/// Por donde baja la raíz: al llegar a la piedra se aparta.
const CAMINO_DE_LA_RAIZ: [Vec2; 8] = [
    Vec2::new(640.0, 96.0),
    Vec2::new(655.0, 180.0),
    Vec2::new(620.0, 262.0),
    Vec2::new(500.0, 292.0),
    Vec2::new(438.0, 370.0),
    Vec2::new(476.0, 468.0),
    Vec2::new(590.0, 540.0),
    Vec2::new(650.0, 650.0),
];

fn en_la_raiz(u: f32) -> Vec2 {
    let n = CAMINO_DE_LA_RAIZ.len();
    let x = u.clamp(0.0, 1.0) * (n - 1) as f32;
    let i = (x as usize).min(n - 2);
    let t = x - i as f32;
    let p = |k: i32| CAMINO_DE_LA_RAIZ[k.clamp(0, n as i32 - 1) as usize];
    let (a, b, c, d) = (
        p(i as i32 - 1),
        p(i as i32),
        p(i as i32 + 1),
        p(i as i32 + 2),
    );
    0.5 * ((2.0 * b)
        + (c - a) * t
        + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t
        + (3.0 * b - a - 3.0 * c + d) * t * t * t)
}

fn dibujar_raiz(l: &mut Lienzo, m: &Mira, aire: Aire) {
    l.foto("fondo_raiz", 1.0);
    let valor = m.mando.valor();
    // Seis días para rodear la piedra, dos de respiro, y otra vez.
    let dias = (m.sim / 86_400.0 % 8.0) as f32;
    let borra = suave((valor - 4.2) / 0.6);
    let u = (0.24 + 0.76 * (dias / 6.0).min(1.0)) * (1.0 - borra) + borra;
    let alfa = if dias > 7.4 {
        1.0 - (dias - 7.4) / 0.6 * (1.0 - borra)
    } else {
        1.0
    } * (1.0 - 0.45 * borra);
    let n = 60;
    let hasta = (u * n as f32) as usize;
    let tiembla = |i: usize| {
        if aire.vivo {
            borra * 4.0 * (aire.reloj * 29.0 + i as f32).sin()
        } else {
            0.0
        }
    };
    for i in 0..=hasta {
        let w = i as f32 / n as f32;
        // Las raicillas, detrás de la punta.
        if i % 5 == 3 && u - w > 0.06 {
            let brota = ((u - w) * 6.0).min(1.0);
            let lado = if i % 2 == 0 { 0.5 } else { PI - 0.5 };
            let tam = v(70.0 * brota, 7.0);
            let giro = lado + (azar(i) - 0.5) * 0.7;
            let en = en_la_raiz(w) + Vec2::from_angle(giro) * tam.x / 2.0;
            l.pieza("raiz", en, tam, giro, 0.7 * alfa);
        }
    }
    let hilo: Vec<(Vec2, f32)> = (0..=hasta)
        .map(|i| {
            let w = i as f32 / n as f32;
            let grueso = 13.0 + 18.0 * ((u - w) * 2.2).min(1.0);
            (en_la_raiz(w) + v(tiembla(i), 0.0), grueso)
        })
        .collect();
    l.hebra("raiz", &hilo, alfa);
    // La punta tantea.
    let tantea = (m.sim / 5400.0).fract() as f32 * TAU;
    let suelta = 1.0 - suave((valor - 3.3) / 0.5);
    l.pieza(
        "raiz",
        en_la_raiz(u + 0.012) + v(tantea.cos() * 7.0 * suelta, 4.0),
        Vec2::splat(14.0),
        0.0,
        alfa,
    );
    lo_de_cada_paso(l, m, aire, 100.0);
}

fn dibujar_planta(l: &mut Lienzo, m: &Mira, aire: Aire) {
    l.foto("fondo_planta", 1.0);
    let valor = m.mando.valor();
    let toque = m.toque.unwrap_or(-1.0);
    let borra = if valor > 2.6 { 0.35 } else { 1.0 };
    let (base, punta) = (v(210.0, 470.0), v(860.0, 300.0));
    // El tallo entero cede un poco cuando se cierra.
    let cede = pliegue(FOLIOLOS, toque) * 34.0;
    let eje = |u: f32| base.lerp(punta, u) + v(0.0, -70.0 * (u * PI).sin() + cede * u * u);
    let tallo: Vec<(Vec2, f32)> = (0..=30)
        .map(|i| i as f32 / 30.0)
        .map(|u| (eje(u), 20.0 - 10.0 * u))
        .collect();
    l.hebra("tallo", &tallo, 1.0);
    for i in 0..FOLIOLOS {
        let u = 1.0 - i as f32 * 0.095;
        let largo = (eje(u) - eje(u - 0.02)).to_angle();
        let cierra = pliegue(i, toque);
        let abre = 1.35 - 1.12 * cierra + aire.vaiven(4.0, i as f32) * 0.03;
        let tam = v(168.0, 52.0 - 18.0 * cierra) * (0.72 + 0.28 * (u * PI).sin());
        for lado in [-1.0, 1.0] {
            l.hoja("foliolo", eje(u), tam, largo + lado * abre, borra);
        }
    }
    // El dedo llega, toca y se va.
    if (0.0..6.0).contains(&toque) {
        let t = toque as f32;
        let llega = suave(t / 0.4);
        let se_va = suave((t - 0.9) / 1.6);
        let lejos = 420.0 * (1.0 - llega) + 460.0 * se_va;
        l.pieza("dedo", v(1150.0 + lejos, 306.0), v(520.0, 200.0), 0.0, 1.0);
    }
    lo_de_cada_paso(l, m, aire, 560.0);
}

fn dibujar_toma(l: &mut Lienzo, m: &Mira, toma: &Toma, aire: Aire) {
    match toma.id {
        Grabada::Brote => dibujar_brote(l, m, aire),
        Grabada::Raiz => dibujar_raiz(l, m, aire),
        Grabada::Planta => dibujar_planta(l, m, aire),
    }
    if m.viendo < 0.0 {
        let color = if toma.id == Grabada::Raiz {
            PAPEL
        } else {
            A_MANO
        };
        l.escribir("Se mueve.", v(930.0, 70.0), 400.0, 72.0, color);
    }
}

fn dibujar_subir(l: &mut Lienzo, m: &Mira) {
    l.foto("irene_ventana", 1.0);
    let (va, sube) = (suave(m.parte / 0.35), suave((m.parte - 0.35) / 0.65));
    l.pieza("silla", v(600.0, 540.0), v(200.0, 220.0), 0.0, 1.0);
    // El vaho, cuando la cara llega al vidrio.
    let vaho = m.cierre.unwrap_or(0.0) / CIERRE_S;
    let pies = v(430.0 + 170.0 * va, 640.0 - 120.0 * sube);
    let tam = v(300.0, 470.0) * 0.74;
    l.tinte(
        "luz",
        pies + v(0.0, -tam.y * 0.86),
        Vec2::splat(290.0 * vaho.min(1.0)),
        0.0,
        Color::srgba(1.0, 1.0, 1.0, 0.75),
    );
    l.pieza("irene_espaldas", pies - v(0.0, tam.y / 2.0), tam, 0.0, 1.0);
}

fn dibujar_empujar(l: &mut Lienzo, m: &Mira) {
    l.foto("suelo_del_vasito", 1.0);
    let p = suave(m.parte);
    l.pieza(
        "irene_de_rodillas",
        v(600.0, 215.0 + 42.0 * p),
        v(520.0, 470.0) * 0.78,
        0.0,
        1.0,
    );
    let tam = v(300.0, 420.0) * (0.40 + 0.16 * p);
    // La base llega hasta la cinta y no la pasa.
    let base = 440.0 + 112.0 * p;
    l.pieza("vasito", v(600.0, base - tam.y / 2.0), tam, 0.0, 1.0);
}

fn dibujar_tabla(l: &mut Lienzo, m: &Mira, pares: &[(String, String)]) {
    l.foto("libreta", 1.0);
    let suave_ = TINTA_DE_LADO;
    l.escribir("Lo que leía Aron", v(330.0, 46.0), 480.0, 38.0, suave_);
    l.escribir("Lo que cantan ellos", v(880.0, 46.0), 480.0, 38.0, suave_);
    let hechos = m.paso as usize;
    let sueltas = sueltas(pares.len(), hechos);
    for (i, (suyo, _)) in pares.iter().enumerate() {
        let y = 150.0 + i as f32 * 160.0;
        let color = match i.cmp(&hechos) {
            std::cmp::Ordering::Greater => A_MANO.with_alpha(0.45),
            _ => A_MANO,
        };
        l.escribir(suyo, v(330.0, y), 500.0, 42.0, color);
        if i < hechos {
            l.escribir(&pares[i].1, v(880.0, y), 540.0, 42.0, A_MANO);
            l.tinte("", v(605.0, y + 30.0), v(70.0, 3.0), 0.0, A_MANO);
        } else {
            let k = i - hechos;
            let elegida = k == m.cursor.min(sueltas.len() - 1);
            let color = if elegida {
                TINTA
            } else {
                A_MANO.with_alpha(0.55)
            };
            if elegida {
                l.tinte(
                    "",
                    v(880.0, y + 28.0),
                    v(540.0, 110.0),
                    0.0,
                    Color::srgba(0.86, 0.68, 0.36, 0.30),
                );
            }
            l.escribir(&pares[sueltas[k]].1, v(880.0, y), 540.0, 42.0, color);
        }
    }
}

const DIENTES: usize = 55;

fn dibujar_anillo(l: &mut Lienzo, m: &Mira) {
    l.foto("libreta", 1.0);
    let valor = m.mando.valor();
    l.escribir("Emil", v(320.0, 40.0), 300.0, 46.0, TINTA_DE_LADO);
    l.escribir("Nora", v(870.0, 40.0), 300.0, 46.0, TINTA_DE_LADO);
    // La cola de lo que gira: a toda prisa da la vuelta y se muerde.
    let cola = 0.10 + 0.92 * suave((valor - 1.0) / 3.8);
    let curva = suave((valor - 2.6) / 2.2);
    for i in 0..DIENTES {
        let u = i as f32 / DIENTES as f32;
        let detras = (m.vuelta - u).rem_euclid(1.0);
        let luz = (1.0 - detras / cola)
            .clamp(0.0, 1.0)
            .max(suave((valor - 4.0) / 0.9));
        let alfa = 0.20 + 0.80 * luz;
        let tinta = Color::srgb(0.62, 0.30, 0.20).with_alpha(alfa);
        let angulo = u * TAU - PI / 2.0;
        let radio = Vec2::from_angle(angulo) * 170.0;
        let tam = v(25.0, 13.0 + 7.0 * luz);
        l.tinte(
            "trazo",
            v(320.0, 340.0) + radio,
            tam,
            angulo + PI / 2.0,
            tinta,
        );
        // Las eras, una detrás de otra: cada una nace, crece y se apaga.
        let era = u * 5.0;
        let lomo = (era.fract() * PI).sin();
        let fila = v(640.0 + 460.0 * u, 380.0 - 70.0 * lomo);
        let baja = ((era.fract() * PI).cos() * 70.0 * PI / 92.0).atan();
        let en = fila.lerp(v(870.0, 340.0) + radio, curva);
        let giro = -baja * (1.0 - curva) + (angulo + PI / 2.0) * curva;
        l.tinte("trazo", en, tam, giro, tinta);
    }
}

fn dibujar_circulos(l: &mut Lienzo, m: &Mira, cuantos: usize) {
    l.foto("libreta", 1.0);
    let centro = v(600.0, 330.0);
    for k in 0..cuantos {
        let parte = match k.cmp(&m.trazo.cerrados) {
            std::cmp::Ordering::Less => 1.0,
            std::cmp::Ordering::Equal => m.trazo.parte,
            std::cmp::Ordering::Greater => 0.0,
        };
        if parte <= 0.0 {
            continue;
        }
        let radio = 34.0 * 1.62f32.powi(k as i32);
        let rayas = 16 + 7 * k;
        let largo = TAU * radio / rayas as f32 * 1.12;
        for i in 0..(parte * rayas as f32).ceil() as usize {
            let a = i as f32 / rayas as f32 * TAU - PI / 2.0;
            let en = centro + Vec2::from_angle(a) * (radio + (azar(i + k * 50) - 0.5) * 3.0);
            // Lo que no cabe en la hoja no se dibuja.
            if en.x < -40.0 || en.x > 1240.0 || en.y < -30.0 || en.y > 705.0 {
                continue;
            }
            l.tinte("trazo", en, v(largo, 13.0), a + PI / 2.0, A_MANO);
        }
    }
}

fn dibujar_comillas(l: &mut Lienzo, m: &Mira) {
    l.foto("libreta", 1.0);
    let y = 260.0;
    l.escribir("Acoplamiento temporal", v(600.0, y), 900.0, 84.0, A_MANO);
    // Borradas, dejan la goma.
    for (i, (que, x)) in [("«", 256.0), ("»", 952.0)].into_iter().enumerate() {
        if m.paso as usize > i {
            l.tinte(
                "trazo",
                v(x, y + 58.0),
                v(86.0, 60.0),
                0.2,
                Color::srgba(0.75, 0.68, 0.58, 0.22),
            );
        } else {
            l.escribir(que, v(x, y), 120.0, 84.0, A_MANO);
        }
    }
}

/// Dónde se pinta el reloj de pared: la hora del silencio y el de Noa.
const RELOJ: Vec2 = Vec2::new(600.0, 270.0);

/// Una aguja del reloj de pared, con el giro contado desde las doce.
fn aguja(l: &mut Lienzo, giro: f32, largo: f32, grueso: f32) {
    let giro = giro - PI / 2.0;
    let en = RELOJ + Vec2::from_angle(giro) * largo / 2.0;
    l.tinte("", en, v(largo, grueso), giro, TINTA);
}

fn dibujar_silencio(l: &mut Lienzo, m: &Mira, anios: u32, aire: Aire) {
    if let Some(cierre) = m.cierre {
        // La palabra, y una sola línea.
        l.foto("libreta", 1.0);
        l.escribir("contradicción", v(600.0, 250.0), 900.0, 96.0, A_MANO);
        let largo = 460.0 * suave((cierre - 0.8) / 1.6);
        l.tinte(
            "trazo",
            v(370.0 + largo / 2.0, 322.0),
            v(largo, 10.0),
            -0.01,
            A_MANO,
        );
        return;
    }
    el_valle(l, 0.0, None, aire);
    l.velo(OSCURO.with_alpha(0.62));
    l.pieza("esfera", RELOJ, Vec2::splat(300.0), 0.0, 0.92);
    // Los seis minutos de dentro, y el segundero.
    aguja(l, m.parte * TAU * 0.1, 96.0, 6.0);
    aguja(l, m.parte * TAU * 6.0, 118.0, 2.0);
    let dias = (m.parte * anios as f32 * 365.0) as i32;
    if dias > 0 {
        let texto = format!("En el Valle, {}.", tiempo_en_palabras(dias));
        l.escribir(texto, v(600.0, 480.0), 900.0, 50.0, PAPEL);
    }
}

fn dibujar_paquete(l: &mut Lienzo, m: &Mira, escrito: &str) {
    l.foto("libreta", 1.0);
    if m.paso == 0 {
        l.pieza("paquete", v(600.0, 320.0), v(450.0, 312.0), -0.03, 1.0);
        return;
    }
    let abre = suave(m.t / 0.5);
    if abre < 1.0 {
        l.pieza(
            "paquete",
            v(600.0, 320.0 + 90.0 * abre),
            v(450.0, 312.0) * (1.0 + 0.1 * abre),
            -0.03,
            1.0 - abre,
        );
    }
    l.escribir(
        escrito,
        v(600.0, 170.0),
        860.0,
        46.0,
        A_MANO.with_alpha(abre),
    );
}

fn dibujar_destellos(l: &mut Lienzo, m: &Mira, aire: Aire) {
    retrato(l, "todas", false, aire);
    let dados = m.destellos.dados();
    // El resplandor del último, sobre las caras.
    let brilla = (1.0 - m.quieto / 0.45).clamp(0.0, 1.0);
    if dados > 0 {
        l.velo(Color::srgb(1.0, 0.93, 0.66).with_alpha(0.32 * brilla));
    }
    for i in 0..6u32 {
        let x = 600.0 + (i as f32 - 2.5) * 74.0 + if i < 3 { -48.0 } else { 48.0 };
        let en = v(x, 632.0);
        let color = if i < dados {
            Color::srgb(1.0, 0.88, 0.50)
        } else {
            OSCURO.with_alpha(0.45)
        };
        if i < dados {
            l.tinte("luz", en, Vec2::splat(84.0), 0.0, color.with_alpha(0.55));
        }
        l.tinte("luz", en, Vec2::splat(38.0), 0.0, color);
    }
}

fn dibujar_repisa(l: &mut Lienzo, p: &Partida, m: &Mira) {
    l.foto("libreta", 1.0);
    let orden = repisa(p);
    let n = orden.len();
    let elegido = m.cursor.min(n.saturating_sub(1));
    for (k, i) in orden.iter().enumerate() {
        let x = 600.0 + (k as f32 - (n as f32 - 1.0) / 2.0) * 270.0;
        let sube = if k == elegido { 22.0 } else { 0.0 };
        l.pieza(
            "paquete",
            v(x, 540.0 - sube),
            v(210.0, 146.0),
            (azar(*i) - 0.5) * 0.12,
            if k == elegido { 1.0 } else { 0.6 },
        );
    }
    if let Some(i) = orden.get(elegido) {
        let c = contemplacion();
        let escrito = c.escrito(p, &c.miradas[*i]).unwrap_or_default();
        l.escribir(escrito, v(600.0, 60.0), 960.0, 40.0, A_MANO);
    }
}

fn dibujar(l: &mut Lienzo, renglon: Renglon, m: &Mira, p: &Partida, aire: Aire) {
    let mirada = match renglon {
        Renglon::Abajo => {
            let queda = p.mundo.hechos.contains("ningun_mensaje_mas");
            return el_valle(l, m.sim, Some((m.mando.valor(), queda)), aire);
        }
        Renglon::Repisa => return dibujar_repisa(l, p, m),
        Renglon::Mirar(_) | Renglon::Repasar(_) => renglon.mirada(),
    };
    let Some(mirada) = mirada else {
        return;
    };
    match &mirada.modo {
        Modo::Seguir => dibujar_seguir(l, m, aire),
        Modo::Grabaciones { tomas } => {
            dibujar_toma(l, m, &tomas[m.toma.min(tomas.len() - 1)], aire)
        }
        Modo::Subir => dibujar_subir(l, m),
        Modo::Empujar => dibujar_empujar(l, m),
        Modo::Escuchar { .. } => {
            retrato(l, "ada_sentada", m.parte > 0.5, aire);
            l.foto("ada_sentada_agua", 1.0 - suave(m.parte / 0.85));
        }
        Modo::Tabla { pares } => dibujar_tabla(l, m, pares),
        Modo::Gesto { lamina, .. } => lamina_de(l, *lamina, aire),
        Modo::Anillo { .. } => dibujar_anillo(l, m),
        Modo::Circulos { cuantos } => dibujar_circulos(l, m, *cuantos),
        Modo::Comillas => dibujar_comillas(l, m),
        Modo::Silencio { anios, .. } => dibujar_silencio(l, m, *anios, aire),
        Modo::Paquete => {
            dibujar_paquete(l, m, contemplacion().escrito(p, mirada).unwrap_or_default())
        }
        Modo::Destellos => dibujar_destellos(l, m, aire),
        Modo::Decision { lamina } => lamina_de(l, *lamina, aire),
        Modo::Asiento { segundos } => {
            // Miran a otro lado, y la luz se va yendo.
            l.foto("espaldas", 1.0);
            l.velo(OSCURO.with_alpha(0.7 * suave(m.quieto / segundos)));
        }
    }
}

/// Lo que se busca, o lo que se acaba de decir, bajo la lámina.
fn lo_que_se_busca(renglon: Renglon, m: &Mira, p: &Partida) -> String {
    if !m.aviso.is_empty() {
        return m.aviso.into();
    }
    let Some(mirada) = renglon.mirada() else {
        return match renglon {
            Renglon::Repisa => String::new(),
            _ => "A nuestro paso, polvo con prisa. Más despacio que ellos, gente.".into(),
        };
    };
    match &mirada.modo {
        Modo::Seguir => match m.paso {
            0 => "La pantalla de la pared.".into(),
            1 => "La consola.".into(),
            _ => "Al otro lado del vidrio.".into(),
        },
        Modo::Grabaciones { tomas } => {
            format!("{} Ahora, {}.", mirada.intencion, tomas[m.toma].nombre)
        }
        // No se cuenta nada mientras se escucha, ni durante el silencio.
        Modo::Escuchar { .. } if m.t > 5.0 => String::new(),
        Modo::Silencio { .. } if m.t > 8.0 => String::new(),
        Modo::Silencio { .. } => "La espalda contra el asiento.".into(),
        Modo::Asiento { .. } => "Si no tocas nada, la máquina decide por ti.".into(),
        Modo::Decision { .. } => format!(
            "{} {} No tiene vuelta.",
            mirada.intencion,
            antes_de_decidir(p, mirada)
        ),
        Modo::Circulos { .. } => match m.trazo.cerrados {
            0 => mirada.intencion.clone(),
            1 => "El nuestro.".into(),
            2 => "El de ellos.".into(),
            3 => "El de los árboles verdes.".into(),
            4 | 5 => "Y otro.".into(),
            _ => "Este ya no cabe.".into(),
        },
        Modo::Paquete if m.paso > 0 => "Dejarlo en la repisa.".into(),
        Modo::Gesto { pasos, .. } if m.paso > 0 && !pasos.is_empty() => {
            pasos[..(m.paso as usize).min(pasos.len())].join(" ")
        }
        _ => mirada.intencion.clone(),
    }
}

/// Las teclas que valen ahora.
fn ayuda(cubierta: &Cubierta, leyendo: bool) -> String {
    if leyendo {
        return String::new();
    }
    let Some((renglon, m)) = &cubierta.mirando else {
        return "W S  elegir     F  mirar     Tab  cuaderno     Q  dejar la cubierta     Esc  pausa"
            .into();
    };
    let mut s = String::new();
    if Mira::tope(*renglon).is_some() {
        s += "A  más despacio     D  más deprisa     ";
    }
    s += match renglon.mirada().map(|m| &m.modo) {
        None if *renglon == Renglon::Repisa => "A D  elegir     F  ponerlo el primero     ",
        None => "",
        Some(Modo::Grabaciones { tomas }) if tomas[m.toma].id == Grabada::Planta => {
            "F  tocarla     W S  otra grabación     "
        }
        Some(Modo::Grabaciones { .. }) => "W S  otra grabación     ",
        Some(Modo::Seguir) if m.paso < PASOS_A_LA_VENTANA => "F  seguir su mirada     ",
        Some(Modo::Subir) => "F (sin soltar)  subirse     ",
        Some(Modo::Empujar) => "F (sin soltar)  empujar     ",
        Some(Modo::Tabla { .. }) => "W S  elegir     F  ponerlas juntas     ",
        Some(Modo::Comillas) => "F  borrar     ",
        Some(Modo::Paquete) if m.paso == 0 => "F  abrirlo     ",
        Some(Modo::Paquete) => "F  dejarlo en la repisa     ",
        Some(Modo::Destellos) => "F  un destello     ",
        Some(Modo::Decision { .. }) => "X  hacerlo     ",
        Some(Modo::Gesto { pasos, lamina, .. }) if pasos.is_empty() => match lamina {
            Lamina::Mensaje | Lamina::Libro => "F  leerlo     ",
            Lamina::Hilera => "F  dejarlas estar     ",
            _ => "F  quedarse un momento     ",
        },
        Some(Modo::Gesto { veces: 4.., .. }) => "F  pasárselo     ",
        Some(Modo::Gesto { .. }) => "F  decirlo     ",
        _ => "",
    };
    s += match renglon.mirada().map(|m| &m.modo) {
        Some(Modo::Asiento { .. }) => "Cualquier tecla  levantarse",
        Some(Modo::Decision { .. }) => "Enter  todavía no",
        _ => "Q  dejarlo",
    };
    s
}

/// Lo más que cabe en la lista sin correrla.
const CABEN: usize = 9;
const PASO_DE_LA_LISTA: f32 = 33.0;

fn mezcla(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Dónde va la lámina en la mesa: al lado de la lista, o sola y más grande.
fn sitio_de_la_lamina(grande: f32) -> Rect {
    let g = suave(grande);
    let ancho = mezcla(780.0, 968.0, g);
    let alto = ancho * LAMINA.y / LAMINA.x;
    let (x, y) = (mezcla(44.0, 156.0, g), mezcla(38.0, 40.0, g));
    Rect::new(x, y, x + ancho, y + alto)
}

/// Todo lo que se ve, de una vez.
fn pintar(c: &Cubierta, p: &Partida, dialogo: &Dialogo, vivo: bool) -> Lienzo {
    let mut l = Lienzo::default();
    let aire = Aire {
        reloj: c.reloj,
        vivo,
    };
    let leyendo = !dialogo.vacio();
    let nueva = Mira::default();
    match c.que_imagen(p, dialogo) {
        Imagen::De(renglon) => {
            let mira = match (&c.mirando, &c.ultima) {
                (Some((_, m)), _) => m,
                (None, Some((_, m))) if leyendo => m,
                _ => &nueva,
            };
            dibujar(&mut l, renglon, mira, p, aire);
        }
        Imagen::Habla(quien) => {
            let habla = dialogo.cola.first().is_some_and(|(q, _)| !q.is_empty());
            retrato(&mut l, quien, habla, aire);
        }
        Imagen::DeEspaldas => l.foto("espaldas", 1.0),
        Imagen::Copas => {
            // Desde arriba, y alejándose muy despacio.
            let lejos = 1.18 - 0.14 * suave(c.desde_la_imagen / 26.0);
            l.pieza("copas_verdes", LAMINA / 2.0, LAMINA * lejos, 0.0, 1.0);
        }
        Imagen::Reloj => {
            el_valle(&mut l, 0.0, None, aire);
            l.velo(Color::srgb(0.30, 0.20, 0.12).with_alpha(0.55));
            let entra = suave(c.desde_la_imagen / 1.4);
            let late = 0.30 + 0.05 * aire.vaiven(4.0, 0.0);
            let calido = Color::srgb(1.0, 0.86, 0.58).with_alpha(late * entra);
            l.tinte("luz", RELOJ, Vec2::splat(640.0), 0.0, calido);
            l.pieza("esfera", RELOJ, Vec2::splat(300.0), 0.0, entra);
            // No atrasa: cada segundo, un paso.
            let segundos = if aire.vivo {
                c.desde_la_imagen.floor()
            } else {
                0.0
            };
            aguja(&mut l, TAU * 0.86, 74.0, 8.0 * entra);
            aguja(&mut l, TAU * (0.31 + segundos / 3600.0), 104.0, 6.0 * entra);
            aguja(&mut l, TAU * segundos / 60.0, 118.0, 2.0 * entra);
        }
        Imagen::Despedida => {
            // Al volverse árboles dejan de parpadear, y el gesto se queda a
            // mitad.
            let quietas = Aire {
                vivo: vivo && c.arboles <= 0.0,
                ..aire
            };
            retrato(&mut l, "todas", false, quietas);
            if c.ultima
                .as_ref()
                .is_some_and(|(i, _)| contemplacion().miradas[*i].cumple == "envio_la_orden")
            {
                l.foto("todas_adios", suave(c.desde_la_imagen / 1.2));
            }
            l.foto("todas_arboles", suave(c.arboles));
        }
    }
    if c.aparta > 0.0 && !leyendo {
        l.velo(PAPEL.with_alpha((c.aparta / 0.8).min(1.0)));
        let texto = "Un rato sin mirar la pantalla.";
        let alfa = (c.aparta / 0.8).min(1.0);
        l.escribir(texto, v(600.0, 290.0), 900.0, 50.0, A_MANO.with_alpha(alfa));
    }
    if c.fundido > 0.0 && vivo {
        l.velo(PAPEL.with_alpha(suave(c.fundido) * 0.95));
    }
    la_mesa(&mut l, c, p, leyendo);
    l
}

/// Lo que rodea a la lámina: el canto, la lista, el mando y las teclas.
fn la_mesa(l: &mut Lienzo, c: &Cubierta, p: &Partida, leyendo: bool) {
    let r = sitio_de_la_lamina(c.grande);
    let e = r.width() / LAMINA.x;
    l.fuera.push(Pieza {
        que: "cubierta",
        en: r.center(),
        tam: v(1296.0, 770.0) * e,
        giro: 0.0,
        color: Color::WHITE,
        trozo: None,
    });
    let liso = |en: Vec2, tam: Vec2, color: Color| Pieza {
        que: "",
        en,
        tam,
        giro: 0.0,
        color,
        trozo: None,
    };
    // Los mensajes ya abiertos se quedan a la vista, sobre el canto.
    if c.mirando.is_none() && !leyendo {
        for (k, i) in repisa(p).into_iter().enumerate() {
            l.fuera.push(Pieza {
                que: "paquete",
                en: v(r.min.x + 60.0 + k as f32 * 66.0, r.max.y + 6.0),
                tam: v(58.0, 40.0),
                giro: (azar(i) - 0.5) * 0.25,
                color: Color::WHITE,
                trozo: None,
            });
        }
    }
    if leyendo {
        return;
    }
    l.rotular(
        ayuda(c, leyendo),
        v(44.0, 685.0),
        1200.0,
        19.0,
        Letra::Normal,
        TINTA_DE_LADO,
    );
    if let Some((renglon, m)) = &c.mirando {
        if m.cierre.is_some() {
            return;
        }
        // Lo que no tiene vuelta se avisa entero, aunque ocupe dos líneas.
        let decide = renglon
            .mirada()
            .is_some_and(|m| matches!(m.modo, Modo::Decision { .. }));
        l.rotular(
            lo_que_se_busca(*renglon, m, p),
            v(156.0, 616.0),
            980.0,
            if decide { 25.0 } else { 32.0 },
            Letra::Mano,
            A_MANO,
        );
        // Lo que hay que mantener enseña cuánto lleva.
        if let Some(tope) = Mira::tope(*renglon) {
            let (x, y, ancho) = (170.0, 671.0, 420.0);
            l.fuera
                .push(liso(v(x + ancho / 2.0, y), v(ancho, 3.0), TINTA_DE_LADO));
            for i in 0..=tope {
                let en = v(x + ancho * i as f32 / tope as f32, y);
                l.fuera.push(liso(en, v(3.0, 13.0), TINTA_DE_LADO));
            }
            let en = v(x + ancho * m.mando.valor() / tope as f32, y);
            l.fuera.push(Pieza {
                que: "perilla",
                en,
                tam: Vec2::splat(30.0),
                giro: m.mando.valor() * 0.8,
                color: Color::WHITE,
                trozo: None,
            });
            let paso = &contemplacion().ritmos[m.mando.muesca].nombre;
            l.rotular(
                format!("Lo miras {paso}"),
                v(x + ancho + 34.0, y - 15.0),
                560.0,
                21.0,
                Letra::Normal,
                TINTA,
            );
        }
        return;
    }
    // La lista.
    let x = 868.0;
    l.rotular(
        "Abajo, desde que entraste:",
        v(x, 18.0),
        390.0,
        17.0,
        Letra::Normal,
        TINTA_DE_LADO,
    );
    l.rotular(
        tiempo_en_palabras(abajo(&p.mundo)),
        v(x, 40.0),
        390.0,
        27.0,
        Letra::Normal,
        TINTA,
    );
    let lista = renglones(p);
    let elegido = c.cursor.min(lista.len() - 1);
    let desde = (elegido + 1)
        .saturating_sub(CABEN - 1)
        .min(lista.len().saturating_sub(CABEN));
    let arriba = 92.0;
    for (k, renglon) in lista.iter().enumerate().skip(desde).take(CABEN) {
        let y = arriba + (k - desde) as f32 * PASO_DE_LA_LISTA;
        if k == elegido {
            l.fuera.push(liso(
                v(x + 190.0, y + 14.0),
                v(404.0, 31.0),
                Color::srgba(0.86, 0.68, 0.36, 0.38),
            ));
        }
        let color = if renglon.es_del_hilo() {
            TINTA
        } else {
            TINTA_DE_LADO
        };
        l.rotular(renglon.nombre(), v(x, y), 400.0, 20.0, Letra::Normal, color);
    }
    let mas = lista.len().saturating_sub(desde + CABEN);
    let mut y = arriba + lista.len().min(CABEN) as f32 * PASO_DE_LA_LISTA;
    if mas > 0 {
        l.rotular(
            "y algo más abajo…",
            v(x, y),
            390.0,
            16.0,
            Letra::Cursiva,
            TINTA_DE_LADO,
        );
        y += 22.0;
    }
    // Sin nada del hilo por mirar, lo que queda es atar.
    let queda_hilo = lista.iter().any(|r| r.es_del_hilo());
    if !queda_hilo && p.cabos_que_faltan() > 0 {
        l.rotular(
            "Lo demás se ata en el cuaderno (Tab).",
            v(x, y + 8.0),
            390.0,
            21.0,
            Letra::Normal,
            Color::srgb(0.55, 0.22, 0.14),
        );
        y += 40.0;
    }
    if !c.nota.is_empty() {
        l.rotular(
            // Lo que alguien dijo ya trae sus comillas.
            c.nota.replace("««", "«").replace("»»", "»"),
            v(x, y + 12.0),
            386.0,
            25.0,
            Letra::Mano,
            A_MANO,
        );
    }
    // Lo que es lo elegido, y lo que cuesta.
    let renglon = lista[elegido];
    let (que, cuesta) = match renglon {
        Renglon::Mirar(i) => {
            let m = &contemplacion().miradas[i];
            (contemplacion().que(p, m).to_owned(), precio(p, m))
        }
        Renglon::Repasar(_) => (
            "Un brote, una raíz, una planta que alguien toca. Se dejan mirar otra vez.".into(),
            "Abajo no pasa ni un día.".into(),
        ),
        Renglon::Abajo => (
            "La mesa entera, bajo la cubierta. A nuestro paso, polvo con prisa.".into(),
            "Abajo no pasa ni un día.".into(),
        ),
        Renglon::Repisa => (
            "Los mensajes que ya abriste. Se pueden volver a leer, y dejar en el orden que quieras."
                .into(),
            "Abajo no pasa ni un día.".into(),
        ),
    };
    l.rotular(que, v(44.0, 530.0), 1190.0, 24.0, Letra::Normal, TINTA);
    l.rotular(
        cuesta,
        v(44.0, 652.0),
        900.0,
        22.0,
        Letra::Cursiva,
        Color::srgb(0.55, 0.22, 0.14),
    );
}

// --- los nodos ---------------------------------------------------------------

/// Los nodos que se reparten las piezas de cada cuadro.
const PIEZAS_DENTRO: usize = 400;
const LETRAS_DENTRO: usize = 12;
const PIEZAS_FUERA: usize = 28;
const LETRAS_FUERA: usize = 22;

#[derive(Component)]
struct VeloDeLaCubierta;
#[derive(Component)]
struct MesaDeLaCubierta;
#[derive(Component)]
struct Cuadro;
/// Con qué letra está escrito un letrero, para no pedirla cada vez.
#[derive(Component, Default)]
struct ConLetra(Option<(u8, i32)>);
#[derive(Component)]
struct Globo;
#[derive(Component)]
struct QuienHabla;
#[derive(Component)]
struct LoQueDice;
#[derive(Component)]
struct ComoSeguir;

#[derive(Resource, Default)]
struct Nodos {
    dentro: Vec<Entity>,
    letras_dentro: Vec<Entity>,
    fuera: Vec<Entity>,
    letras_fuera: Vec<Entity>,
    /// Las láminas ya pedidas: se quedan cargadas mientras dure el círculo.
    imagenes: std::collections::HashMap<&'static str, Handle<Image>>,
}

/// Todo lo que se dibuja, para tenerlo cargado antes de que haga falta.
const LAMINAS: [&str; 50] = [
    "todas",
    "todas_cierran",
    "todas_arboles",
    "todas_adios",
    "gente",
    "ada_sentada",
    "ada_sentada_cierra",
    "ada_sentada_habla",
    "ada_sentada_agua",
    "nora",
    "nora_sin_ventana",
    "nora_cierra",
    "ada",
    "ada_cierra",
    "espaldas",
    "hilera",
    "ventana_cielo",
    "ventana_troncos",
    "ventana_marco",
    "copas_verdes",
    "irene_ventana",
    "suelo_del_vasito",
    "fondo_brote",
    "fondo_raiz",
    "fondo_planta",
    "libreta",
    "valle_abajo",
    "follaje_0",
    "follaje_1",
    "follaje_2",
    "follaje_3",
    "silla",
    "irene_espaldas",
    "irene_de_rodillas",
    "vasito",
    "tallo",
    "raiz",
    "hoja",
    "foliolo",
    "dedo",
    "bicho",
    "ala",
    "gota",
    "trazo",
    "paquete",
    "luz",
    "cubierta",
    "perilla",
    "esfera",
    "",
];

fn ruta(que: &str) -> String {
    if que == "esfera" {
        "arte/valle/piezas/esfera.png".into()
    } else {
        format!("arte/valle/contemplar/{que}.png")
    }
}

fn suelto() -> Node {
    Node {
        position_type: PositionType::Absolute,
        ..default()
    }
}

fn montar(
    mut commands: Commands,
    mut nodos: ResMut<Nodos>,
    assets: Res<AssetServer>,
    piezas: Res<Piezas>,
) {
    let imagen = |c: &mut Commands| {
        c.spawn((
            suelto(),
            UiTransform::IDENTITY,
            ImageNode::default().with_mode(NodeImageMode::Stretch),
            Visibility::Hidden,
        ))
        .id()
    };
    let letrero = |c: &mut Commands| {
        c.spawn((
            suelto(),
            Text::new(""),
            TextLayout::default(),
            piezas.letra(&assets, Letra::Normal, 20.0),
            TextColor(TINTA),
            ConLetra::default(),
            Visibility::Hidden,
        ))
        .id()
    };
    nodos.dentro = (0..PIEZAS_DENTRO).map(|_| imagen(&mut commands)).collect();
    nodos.letras_dentro = (0..LETRAS_DENTRO).map(|_| letrero(&mut commands)).collect();
    nodos.fuera = (0..PIEZAS_FUERA).map(|_| imagen(&mut commands)).collect();
    nodos.letras_fuera = (0..LETRAS_FUERA).map(|_| letrero(&mut commands)).collect();
    let cuadro = commands
        .spawn((
            Node {
                overflow: Overflow::clip(),
                ..suelto()
            },
            Cuadro,
        ))
        .add_children(&nodos.dentro)
        .add_children(&nodos.letras_dentro)
        .id();
    // Lo que se dice va sobre su propio papel, siempre en el mismo sitio.
    let globo = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                ..suelto()
            },
            BackgroundColor(PAPEL.with_alpha(0.97)),
            Visibility::Hidden,
            Globo,
        ))
        .with_children(|g| {
            g.spawn((
                Text::new(""),
                piezas.letra(&assets, Letra::Normal, 19.0),
                TextColor(Color::srgb(0.55, 0.22, 0.14)),
                QuienHabla,
            ));
            g.spawn((
                Text::new(""),
                piezas.letra(&assets, Letra::Normal, 24.0),
                TextColor(TINTA),
                LoQueDice,
            ));
            g.spawn((
                Node {
                    right: Val::Px(22.0),
                    bottom: Val::Px(8.0),
                    ..suelto()
                },
                Text::new("Enter  seguir"),
                piezas.letra(&assets, Letra::Normal, 17.0),
                TextColor(TINTA_DE_LADO),
                ComoSeguir,
            ));
        })
        .id();
    let mesa = commands
        .spawn((suelto(), MesaDeLaCubierta))
        .add_child(cuadro)
        .add_children(&nodos.fuera)
        .add_children(&nodos.letras_fuera)
        .add_child(globo)
        .id();
    commands
        .spawn((
            Node {
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                display: Display::None,
                overflow: Overflow::clip(),
                ..suelto()
            },
            BackgroundColor(PAPEL),
            // Por encima de la barra de ayuda y del cuaderno, por debajo de
            // la pausa.
            GlobalZIndex(13),
            VeloDeLaCubierta,
        ))
        .add_child(mesa);
}

/// Las teclas y el paso del rato, antes de que el mapa las vea.
#[allow(clippy::too_many_arguments)]
fn mirar_por_la_cubierta(
    tiempo: Res<Time<Virtual>>,
    mut eventos: MessageReader<KeyboardInput>,
    mut sin_foco: MessageReader<KeyboardFocusLost>,
    (mut pulsadas, mut teclado): (ResMut<Pulsadas>, ResMut<ButtonInput<KeyCode>>),
    (vista, pausa, movimiento): (Res<Vista>, Res<Pausa>, Res<Movimiento>),
    mapa: Res<MapaDelValle>,
    mut juego: ResMut<Juego>,
    mut bitacora: ResMut<Bitacora>,
    mut dialogo: ResMut<Dialogo>,
    mut paneles: ResMut<Paneles>,
    mut cubierta: ResMut<Cubierta>,
) {
    // Si se mantiene la tecla se sabe aquí: al resto del juego no le llega.
    for e in eventos.read() {
        if matches!(e.key_code, KeyCode::KeyF | KeyCode::KeyE) && !e.repeat {
            cubierta.manos = e.state == ButtonState::Pressed;
        }
    }
    if sin_foco.read().next().is_some() {
        cubierta.manos = false;
    }
    if pausa.abierta {
        return;
    }
    if !a_mano(&juego.partida) {
        if cubierta.abierta || cubierta.asomada {
            *cubierta = Cubierta::default();
        }
        return;
    }
    if !cubierta.abierta {
        let libre = *vista == Vista::Valle && !paneles.cuaderno && !paneles.a_pantalla_limpia();
        let pide = dialogo.vacio() && pulsadas.una(crate::valle::TECLA_DE_HACER);
        // Al entrar en el círculo la cubierta es lo primero que se ve.
        if libre && (pide || !cubierta.asomada) {
            cubierta.abierta = true;
            cubierta.asomada = true;
            cubierta.nota = String::new();
            pulsadas.vaciar();
            teclado.reset_all();
        }
        return;
    }
    if !cubierta.a_la_vista(&juego.partida, &paneles, &vista) {
        return;
    }
    let teclas = pulsadas.todas();
    let deja_pasar = if dialogo.vacio() {
        // Todas le llegan a la cubierta, aunque alguna ya haya pasado.
        let mut pasa = false;
        for t in teclas {
            pasa |= cubierta.tecla(t, &mut juego.partida);
        }
        pasa
    } else {
        // Aquí no hay prisa: cada línea espera a quien la lee.
        dialogo.esperar();
        teclas
            .iter()
            .any(|t| matches!(t, KeyCode::Enter | KeyCode::Space))
    };
    if !deja_pasar {
        pulsadas.vaciar();
    }
    teclado.reset_all();
    let dt = tiempo.delta_secs();
    let vivo = !movimiento.reducido;
    if let Some(i) = cubierta.avanzar(dt, &juego.partida, &dialogo, vivo) {
        let sucesos = contemplacion().cumplir(&mut juego.partida, &contemplacion().miradas[i]);
        crate::valle::contar(
            &juego.partida,
            &mapa.0,
            sucesos,
            &mut bitacora,
            &mut dialogo,
            Some(&mut paneles),
        );
        cubierta.cursor = 0;
    }
    if let Some(nota) = bitacora.notas().first()
        && *nota != cubierta.nota
    {
        cubierta.nota = nota.clone();
        cubierta.edad_de_la_nota = 0.0;
    }
}

fn poner<T: PartialEq>(donde: &mut T, que: T) -> bool {
    let cambia = *donde != que;
    if cambia {
        *donde = que;
    }
    cambia
}

/// Coloca un nodo sin tocarlo si ya estaba en su sitio.
fn colocar(nodo: &mut Mut<Node>, r: Rect) {
    let (x, y) = (Val::Px(r.min.x), Val::Px(r.min.y));
    let (w, h) = (Val::Px(r.width()), Val::Px(r.height()));
    if nodo.left != x || nodo.top != y || nodo.width != w || nodo.height != h {
        nodo.left = x;
        nodo.top = y;
        nodo.width = w;
        nodo.height = h;
    }
}

#[allow(clippy::too_many_arguments)]
fn pintar_la_cubierta(
    cubierta: Res<Cubierta>,
    juego: Res<Juego>,
    dialogo: Res<Dialogo>,
    paneles: Res<Paneles>,
    vista: Res<Vista>,
    movimiento: Res<Movimiento>,
    assets: Res<AssetServer>,
    piezas: Res<Piezas>,
    (ventana, escala): (Query<&Window>, Res<UiScale>),
    mut nodos: ResMut<Nodos>,
    mut cajas: ParamSet<(
        Query<&mut Node, With<VeloDeLaCubierta>>,
        Query<&mut Node, With<MesaDeLaCubierta>>,
        Query<&mut Node, With<Cuadro>>,
        Query<(&mut Node, &mut Visibility), With<Globo>>,
        Query<(&mut Node, &mut UiTransform, &mut ImageNode, &mut Visibility)>,
        Query<
            (
                &mut Node,
                &mut Text,
                &mut TextLayout,
                &mut TextFont,
                &mut TextColor,
                &mut ConLetra,
                &mut Visibility,
            ),
            (
                Without<ImageNode>,
                Without<QuienHabla>,
                Without<LoQueDice>,
                Without<ComoSeguir>,
            ),
        >,
    )>,
    mut voces: ParamSet<(
        Query<(&mut Text, &mut TextFont), With<QuienHabla>>,
        Query<(&mut Text, &mut TextFont), With<LoQueDice>>,
        Query<&mut TextFont, With<ComoSeguir>>,
    )>,
    mut tamano_del_globo: Local<i32>,
) {
    let se_ve = cubierta.a_la_vista(&juego.partida, &paneles, &vista);
    if let Ok(mut velo) = cajas.p0().single_mut() {
        let pone = if se_ve { Display::Flex } else { Display::None };
        if velo.display != pone {
            velo.display = pone;
        }
    }
    if a_mano(&juego.partida) && nodos.imagenes.is_empty() {
        // Se piden todas al llegar: ninguna aparece tarde.
        for que in LAMINAS {
            let h = if que.is_empty() {
                Handle::default()
            } else {
                assets.load(ruta(que))
            };
            nodos.imagenes.insert(que, h);
        }
    }
    if !se_ve {
        return;
    }
    let Ok(ventana) = ventana.single() else {
        return;
    };
    // La mesa entera cabe en la ventana, y crece con ella.
    let hay = v(ventana.width(), ventana.height()) / escala.0.max(0.01);
    let k = (hay.x / MESA.x).min(hay.y / MESA.y);
    let esquina = (hay - MESA * k) / 2.0;
    if let Ok(mut mesa) = cajas.p1().single_mut() {
        colocar(&mut mesa, Rect::from_corners(esquina, esquina + MESA * k));
    }
    let r = sitio_de_la_lamina(cubierta.grande);
    if let Ok(mut cuadro) = cajas.p2().single_mut() {
        colocar(&mut cuadro, Rect::from_corners(r.min * k, r.max * k));
    }
    let lienzo = pintar(&cubierta, &juego.partida, &dialogo, !movimiento.reducido);
    let e = r.width() / LAMINA.x * k;
    {
        let mut q = cajas.p4();
        for (ids, dibujadas, e) in [
            (&nodos.dentro, &lienzo.dentro, e),
            (&nodos.fuera, &lienzo.fuera, k),
        ] {
            for (n, id) in ids.iter().enumerate() {
                let Ok((mut nodo, mut giro, mut imagen, mut ve)) = q.get_mut(*id) else {
                    continue;
                };
                let Some(pieza) = dibujadas.get(n) else {
                    ve.set_if_neq(Visibility::Hidden);
                    continue;
                };
                ve.set_if_neq(Visibility::Inherited);
                colocar(
                    &mut nodo,
                    Rect::from_center_size(pieza.en * e, pieza.tam * e),
                );
                let g = Rot2::radians(pieza.giro);
                if giro.rotation != g {
                    giro.rotation = g;
                }
                if imagen.color != pieza.color {
                    imagen.color = pieza.color;
                }
                if imagen.rect != pieza.trozo {
                    imagen.rect = pieza.trozo;
                }
                if let Some(h) = nodos.imagenes.get(pieza.que)
                    && imagen.image != *h
                {
                    imagen.image = h.clone();
                }
            }
        }
    }
    {
        let mut q = cajas.p5();
        for (ids, escritos, e) in [
            (&nodos.letras_dentro, &lienzo.letras_dentro, e),
            (&nodos.letras_fuera, &lienzo.letras_fuera, k),
        ] {
            for (n, id) in ids.iter().enumerate() {
                let Ok((mut nodo, mut texto, mut caja, mut letra, mut color, mut con, mut ve)) =
                    q.get_mut(*id)
                else {
                    continue;
                };
                let Some(letrero) = escritos.get(n) else {
                    ve.set_if_neq(Visibility::Hidden);
                    continue;
                };
                ve.set_if_neq(Visibility::Inherited);
                let x = if letrero.centrado {
                    letrero.en.x - letrero.ancho / 2.0
                } else {
                    letrero.en.x
                };
                let (x, y, w) = (
                    Val::Px(x * e),
                    Val::Px(letrero.en.y * e),
                    Val::Px(letrero.ancho * e),
                );
                if nodo.left != x || nodo.top != y || nodo.width != w {
                    nodo.left = x;
                    nodo.top = y;
                    nodo.width = w;
                }
                if texto.0 != letrero.texto {
                    texto.0.clone_from(&letrero.texto);
                }
                let justo = if letrero.centrado {
                    Justify::Center
                } else {
                    Justify::Left
                };
                if caja.justify != justo {
                    caja.justify = justo;
                }
                // La letra va en px enteros: si no, cada tamaño intermedio
                // de una transición sería un atlas nuevo.
                let px = (letrero.px * e).round().max(8.0);
                if poner(&mut con.0, Some((letrero.letra as u8, px as i32))) {
                    *letra = piezas.letra(&assets, letrero.letra, px);
                }
                if color.0 != letrero.color {
                    color.0 = letrero.color;
                }
            }
        }
    }
    let voz = dialogo.cola.first();
    if let Ok((mut nodo, mut ve)) = cajas.p3().single_mut() {
        ve.set_if_neq(if voz.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        let abajo = Val::Px(16.0 * k);
        if nodo.bottom != abajo || nodo.width != Val::Px(1080.0 * k) {
            nodo.bottom = abajo;
            nodo.left = Val::Px(100.0 * k);
            nodo.width = Val::Px(1080.0 * k);
            nodo.min_height = Val::Px(112.0 * k);
            nodo.padding = UiRect::new(
                Val::Px(30.0 * k),
                Val::Px(30.0 * k),
                Val::Px(14.0 * k),
                Val::Px(30.0 * k),
            );
            nodo.row_gap = Val::Px(3.0 * k);
            nodo.border_radius = BorderRadius::all(Val::Px(10.0 * k));
        }
    }
    let Some((quien, texto)) = voz else {
        return;
    };
    let cambia = poner(&mut *tamano_del_globo, (k * 100.0) as i32);
    let firma =
        if quien.is_empty() || quien.starts_with('~') || quien.eq_ignore_ascii_case("narrador") {
            String::new()
        } else {
            crate::valle::nombre(quien)
        };
    if let Ok((mut t, mut letra)) = voces.p0().single_mut() {
        if t.0 != firma {
            t.0 = firma;
        }
        if cambia {
            *letra = piezas.letra(&assets, Letra::Normal, 19.0 * k);
        }
    }
    if let Ok((mut t, mut letra)) = voces.p1().single_mut() {
        if t.0 != *texto {
            t.0.clone_from(texto);
        }
        if cambia {
            *letra = piezas.letra(&assets, Letra::Normal, 24.0 * k);
        }
    }
    if let Ok(mut letra) = voces.p2().single_mut()
        && cambia
    {
        *letra = piezas.letra(&assets, Letra::Normal, 17.0 * k);
    }
}

/// Lo que ve quien prueba desde fuera: en la web, `window.yssa_contemplar`.
fn estado(c: &Cubierta, p: &Partida, dialogo: &Dialogo) -> String {
    let que = |r: &Renglon| match r {
        Renglon::Mirar(i) => contemplacion().miradas[*i].cumple.clone(),
        Renglon::Repasar(i) => format!("{}+", contemplacion().miradas[*i].cumple),
        Renglon::Abajo => "abajo".into(),
        Renglon::Repisa => "repisa".into(),
    };
    let lista = renglones(p)
        .iter()
        .map(|r| format!(r#""{}""#, que(r)))
        .collect::<Vec<_>>()
        .join(",");
    let mirando = c.mirando.as_ref().map_or("null".into(), |(r, m)| {
        format!(
            r#"{{"que":"{}","t":{:.0},"muesca":{},"paso":{},"toma":{},"parte":{:.2},"aviso":"{}","hecha":{}}}"#,
            que(r),
            m.t,
            m.mando.muesca,
            m.paso,
            m.toma,
            m.parte,
            m.aviso,
            m.cierre.is_some()
        )
    });
    format!(
        r#"{{"abierta":{},"cursor":{},"lista":[{lista}],"mirando":{mirando},"lineas":{},"dias_abajo":{},"faltan":{},"aparta":{}}}"#,
        c.abierta,
        c.cursor,
        dialogo.cola.len(),
        abajo(&p.mundo),
        p.cabos_que_faltan(),
        c.aparta > 0.0,
    )
}

fn publicar(
    cubierta: Res<Cubierta>,
    juego: Res<Juego>,
    dialogo: Res<Dialogo>,
    mut ultimo: Local<String>,
) {
    if !cubierta.asomada {
        return;
    }
    let estado = estado(&cubierta, &juego.partida, &dialogo);
    if *ultimo == estado {
        return;
    }
    #[cfg(target_arch = "wasm32")]
    if let Some(w) = web_sys::window() {
        let _ = js_sys::Reflect::set(&w, &"yssa_contemplar".into(), &estado.as_str().into());
    }
    *ultimo = estado;
}

pub struct ContemplarPlugin;

impl Plugin for ContemplarPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Cubierta>()
            .init_resource::<Nodos>()
            .add_systems(Startup, montar)
            // Después de leer las teclas y de la pausa, antes que nada más.
            .add_systems(
                RunFixedMainLoop,
                mirar_por_la_cubierta.in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop),
            )
            .add_systems(
                Update,
                (pintar_la_cubierta, publicar).after(crate::valle::InterfazEscrita),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CUADRO: f32 = 1.0 / 30.0;

    fn partida() -> Partida {
        let mut p = crate::valle::juego_de_circulo(5).partida;
        p.mover_a(Some("capsula"));
        p
    }

    fn mirada(cumple: &str) -> Renglon {
        let i = contemplacion()
            .miradas
            .iter()
            .position(|m| m.cumple == cumple)
            .unwrap();
        Renglon::Mirar(i)
    }

    /// Deja pasar el rato; dice si la mirada se dio por hecha.
    fn rato(m: &mut Mira, r: Renglon, segundos: f32, manos: bool) -> bool {
        (0..(segundos / CUADRO) as usize).any(|_| m.avanzar(CUADRO, manos, r))
    }

    fn pulsar(m: &mut Mira, r: Renglon, p: &Partida, teclas: &[KeyCode]) {
        for t in teclas {
            m.tecla(*t, r, p);
        }
    }

    #[test]
    fn los_sistemas_no_se_pisan_unos_datos_a_otros() {
        // Bevy lo comprueba al prepararlos, y si no, no arranca el juego.
        let mut mundo = World::new();
        IntoSystem::into_system(montar).initialize(&mut mundo);
        IntoSystem::into_system(mirar_por_la_cubierta).initialize(&mut mundo);
        IntoSystem::into_system(pintar_la_cubierta).initialize(&mut mundo);
        IntoSystem::into_system(publicar).initialize(&mut mundo);
    }

    #[test]
    fn todas_las_laminas_que_se_piden_estan_en_el_disco() {
        for que in LAMINAS.iter().filter(|q| !q.is_empty()) {
            let archivo = format!("{}/../../assets/{}", env!("CARGO_MANIFEST_DIR"), ruta(que));
            assert!(std::path::Path::new(&archivo).exists(), "{archivo}");
        }
    }

    #[test]
    fn lo_que_se_dibuja_cabe_en_los_nodos_y_esta_cargado() {
        let p = partida();
        let mut c = Cubierta {
            abierta: true,
            ..Default::default()
        };
        let callado = Dialogo::default();
        for i in 0..contemplacion().miradas.len() {
            let r = Renglon::Mirar(i);
            for muesca in 0..contemplacion().ritmos.len() {
                for paso in 0..2 {
                    for sim in [0.0, 3.0, 40_000.0, 500_000.0] {
                        let m = Mira {
                            mando: Mando::en(muesca),
                            paso,
                            sim,
                            parte: 0.9,
                            toma: paso as usize + 1,
                            toque: Some(sim),
                            trazo: Trazo {
                                cerrados: 6,
                                parte: 0.99,
                            },
                            ..Default::default()
                        };
                        c.mirando = Some((r, m));
                        let l = pintar(&c, &p, &callado, true);
                        let que = r.nombre();
                        assert!(l.dentro.len() <= PIEZAS_DENTRO, "{que}: {}", l.dentro.len());
                        assert!(l.letras_dentro.len() <= LETRAS_DENTRO, "{que}");
                        assert!(l.fuera.len() <= PIEZAS_FUERA, "{que}");
                        assert!(l.letras_fuera.len() <= LETRAS_FUERA, "{que}");
                        assert!(!l.dentro.is_empty(), "{que} no enseña nada");
                        for pieza in l.dentro.iter().chain(&l.fuera) {
                            assert!(LAMINAS.contains(&pieza.que), "{}", pieza.que);
                            assert!(pieza.en.is_finite() && pieza.tam.is_finite(), "{que}");
                        }
                    }
                }
            }
        }
        // Y la lista entera, con todo lo que se puede acumular.
        c.mirando = None;
        let l = pintar(&c, &p, &callado, true);
        assert!(l.letras_fuera.len() <= LETRAS_FUERA);
        assert!(l.dentro.len() <= PIEZAS_DENTRO);
    }

    #[test]
    fn el_circulo_se_juega_entero_con_las_teclas() {
        use KeyCode::*;
        let mut p = partida();
        let mut c = Cubierta {
            abierta: true,
            asomada: true,
            ..Default::default()
        };
        let callado = Dialogo::default();
        let mut segundos = 0.0f32;
        let mut hechas = Vec::new();
        // Lo que haría quien ya sabe qué pide cada mirada.
        let jugar = |c: &mut Cubierta, p: &mut Partida, segundos: &mut f32, cumple: &str| {
            let sitio = renglones(p)
                .iter()
                .position(|r| *r == mirada(cumple))
                .unwrap_or_else(|| panic!("no se ofrece {cumple}"));
            c.cursor = sitio;
            c.aparta = 0.0;
            assert!(!c.tecla(KeyF, p));
            let modo = &contemplacion().miradas[match mirada(cumple) {
                Renglon::Mirar(i) => i,
                _ => unreachable!(),
            }]
            .modo;
            for cuadro in 0..(500.0 / CUADRO) as usize {
                if cuadro % 30 == 15 {
                    let m = &c.mirando.as_ref().unwrap().1;
                    let sube = |hasta: usize, m: &Mira| (m.mando.muesca < hasta).then_some(KeyD);
                    let tecla = match modo {
                        Modo::Subir | Modo::Empujar => {
                            c.manos = true;
                            None
                        }
                        Modo::Escuchar { .. } | Modo::Asiento { .. } => None,
                        Modo::Grabaciones { .. } => match m.toma {
                            0 => sube(3, m),
                            1 => sube(4, m),
                            _ if m.mando.muesca > 1 => Some(KeyA),
                            _ if m.toque.is_none() => Some(KeyF),
                            _ => None,
                        },
                        Modo::Anillo { .. } | Modo::Circulos { .. } => sube(5, m),
                        Modo::Silencio { hasta, .. } => sube(*hasta, m),
                        Modo::Tabla { pares } => {
                            let quedan = sueltas(pares.len(), m.paso as usize);
                            if quedan.get(m.cursor) == Some(&(m.paso as usize)) {
                                Some(KeyF)
                            } else {
                                Some(KeyS)
                            }
                        }
                        Modo::Destellos => (m.destellos.dados() != 3
                            || m.destellos.hizo_la_pausa())
                        .then_some(KeyF),
                        Modo::Decision { .. } => (m.t > 1.0).then_some(KeyX),
                        _ => Some(KeyF),
                    };
                    if let Some(t) = tecla {
                        c.tecla(t, p);
                    }
                }
                *segundos += CUADRO;
                if let Some(i) = c.avanzar(CUADRO, p, &callado, true) {
                    contemplacion().cumplir(p, &contemplacion().miradas[i]);
                    assert!(p.mundo.hechos.contains(cumple), "{cumple}");
                    c.manos = false;
                    return;
                }
            }
            panic!("{cumple} no se acaba nunca");
        };
        let finales = [
            "volvio_antes_del_limite",
            "dejo_agotar_la_reserva",
            "envio_la_orden",
        ];
        for _ in 0..2 {
            while let Some(Renglon::Mirar(i)) = renglones(&p).into_iter().find(|r| {
                matches!(r, Renglon::Mirar(i)
                    if !finales.contains(&contemplacion().miradas[*i].cumple.as_str()))
            }) {
                let cumple = contemplacion().miradas[i].cumple.clone();
                jugar(&mut c, &mut p, &mut segundos, &cumple);
                hechas.push(cumple);
            }
            p.atar("error_de_categoria", "hacia_afuera");
            p.atar("la_quise_antes", "hacia_afuera");
            p.atar("nos_ven_despacito", "la_misma_palabra");
        }
        jugar(&mut c, &mut p, &mut segundos, "envio_la_orden");
        assert!(p.abrio_el_siguiente());
        assert!(p.mundo.hechos.contains("respondio_tres_pausa_tres"));
        // Es el círculo más corto: sin contar lo que se lee, no pasa de
        // unos minutos, ni con todo lo que se puede dejar.
        assert!(segundos < 6.0 * 60.0, "{segundos} s para {hechas:?}");
    }

    #[test]
    fn lo_que_no_tiene_vuelta_se_pregunta_y_va_con_su_tecla() {
        let p = partida();
        let r = mirada("volvio_antes_del_limite");
        let mut m = Mira::default();
        assert!(!rato(&mut m, r, 60.0, false), "solo no pasa nada");
        // La tecla de hacer no lo hace, por mucho que se insista.
        pulsar(
            &mut m,
            r,
            &p,
            &[KeyCode::KeyF, KeyCode::KeyE, KeyCode::KeyF],
        );
        assert!(m.cierre.is_none());
        assert!(lo_que_se_busca(r, &m, &p).contains("No tiene vuelta"));
        assert_eq!(m.tecla(KeyCode::Enter, r, &p), Tras::Dejar);
        // Ni la suya, si llega antes de poder leer.
        let mut m = Mira::default();
        pulsar(&mut m, r, &p, &[crate::desvios::TECLA]);
        assert!(m.cierre.is_none());
        assert!(!rato(&mut m, r, 1.0, false));
        pulsar(&mut m, r, &p, &[crate::desvios::TECLA]);
        assert!(rato(&mut m, r, 3.0, false));
        // Y no sale además por fuera.
        assert!(crate::desvios::a_mano(&p).is_none());
        // Y volver sin haber dado los planos lo dice.
        let Some(orden) = mirada("envio_la_orden").mirada() else {
            panic!()
        };
        assert!(antes_de_decidir(&p, orden).contains("planos"));
    }

    #[test]
    fn el_asiento_solo_decide_si_no_se_toca_nada() {
        let p = partida();
        let r = mirada("dejo_agotar_la_reserva");
        let mut m = Mira::default();
        assert!(!rato(&mut m, r, 50.0, false));
        assert_eq!(m.tecla(KeyCode::KeyD, r, &p), Tras::Dejar);
        assert!(rato(&mut Mira::default(), r, 63.0, false));
    }

    #[test]
    fn a_ada_se_la_escucha_soltando_el_mando() {
        let p = partida();
        let r = mirada("escucho_a_ada");
        let mut m = Mira::default();
        assert!(!rato(&mut m, r, 12.0, false));
        let cerca = m.parte;
        pulsar(&mut m, r, &p, &[KeyCode::KeyD]);
        assert!(!rato(&mut m, r, 0.4, false));
        assert!(m.parte < cerca, "tocar algo la aleja");
        assert!(!rato(&mut m, r, 12.0, false));
        assert!(rato(&mut m, r, 6.0, false));
    }

    #[test]
    fn el_silencio_dura_seis_minutos_y_el_mando_solo_los_aprieta() {
        let p = partida();
        let r = mirada("seis_minutos");
        let mut m = Mira::default();
        assert!(!rato(&mut m, r, 355.0, false));
        assert!(rato(&mut m, r, 12.0, false));
        let mut m = Mira::default();
        pulsar(&mut m, r, &p, &[KeyCode::KeyD; 9]);
        assert_eq!(m.mando.muesca, 3);
        assert!(!rato(&mut m, r, 30.0, false));
        assert!(rato(&mut m, r, 20.0, false));
    }

    #[test]
    fn a_un_paso_que_no_es_la_grabacion_dice_hacia_donde() {
        let p = partida();
        let r = mirada("miro_las_grabaciones_de_nora");
        let mut m = Mira::default();
        rato(&mut m, r, 5.0, false);
        assert!(m.aviso.is_empty(), "primero se deja probar");
        rato(&mut m, r, 2.0, false);
        assert!(m.aviso.contains("Más deprisa"));
        pulsar(&mut m, r, &p, &[KeyCode::KeyD; 4]);
        rato(&mut m, r, 7.0, false);
        assert!(m.aviso.contains("Más despacio"));
        pulsar(&mut m, r, &p, &[KeyCode::KeyA; 2]);
        rato(&mut m, r, 6.0, false);
        assert!(m.vistas[0], "a su paso, el brote se mueve");
    }

    #[test]
    fn la_planta_se_cierra_en_una_ola_y_se_abre_al_rato() {
        assert_eq!(pliegue(0, 0.0), 0.0);
        assert!(pliegue(0, 0.8) > pliegue(4, 0.8));
        assert!(pliegue(FOLIOLOS - 1, DURA_EL_PLIEGUE_S) > 0.99);
        assert!(pliegue(0, 500.0) > 0.99);
        assert_eq!(pliegue(0, 5000.0), 0.0);
    }

    #[test]
    fn la_primera_frase_de_la_tabla_nunca_es_la_que_toca() {
        assert_eq!(sueltas(3, 0), vec![1, 2, 0]);
        assert_eq!(sueltas(3, 1), vec![2, 1]);
        assert_eq!(sueltas(3, 2), vec![2]);
        assert!(sueltas(3, 3).is_empty());
    }

    #[test]
    fn la_repisa_recuerda_el_orden_en_que_se_dejo() {
        let mut p = partida();
        assert!(repisa(&p).is_empty());
        for h in ["paquete_bateria_de_mara", "paquete_ari_cincuenta_y_uno"] {
            p.mundo.hechos.insert(h.into());
        }
        let antes = repisa(&p);
        assert_eq!(antes.len(), 2);
        let mut c = Cubierta {
            abierta: true,
            mirando: Some((Renglon::Repisa, Mira::default())),
            ..Default::default()
        };
        c.tecla(KeyCode::KeyD, &mut p);
        c.tecla(KeyCode::KeyF, &mut p);
        assert_eq!(repisa(&p), vec![antes[1], antes[0]]);
    }

    #[test]
    fn lo_que_acaba_el_circulo_va_lo_ultimo_y_los_textos_van_sin_cifras() {
        let mut p = partida();
        let m = &contemplacion().miradas[0];
        contemplacion().cumplir(&mut p, m);
        assert_eq!(
            renglones(&p).last(),
            Some(&mirada("volvio_antes_del_limite"))
        );
        assert_eq!(
            precio(&p, mirada("releyo_a_noa").mirada().unwrap()),
            "Abajo no pasa ni un día."
        );
        let mut c = Cubierta {
            abierta: true,
            ..Default::default()
        };
        let callado = Dialogo::default();
        for i in 0..renglones(&p).len() {
            c.cursor = i;
            c.mirando = None;
            for abre in [false, true] {
                if abre {
                    c.mirando = Some((renglones(&p)[i], Mira::default()));
                }
                for l in &pintar(&c, &p, &callado, true).letras_fuera {
                    assert!(
                        !l.texto.contains(|c: char| c.is_ascii_digit()),
                        "{}",
                        l.texto
                    );
                    let bajo = l.texto.to_lowercase();
                    for no in ["salón", "auditorio", "público", "humano", "lluvia"] {
                        assert!(!bajo.contains(no), "{}", l.texto);
                    }
                }
            }
        }
    }

    #[test]
    fn el_estado_que_se_publica_es_json_bien_cerrado() {
        let p = partida();
        let mut c = Cubierta::default();
        for mirando in [None, Some((Renglon::Abajo, Mira::default()))] {
            c.mirando = mirando;
            let s = estado(&c, &p, &Dialogo::default());
            assert_eq!(s.matches('{').count(), s.matches('}').count(), "{s}");
            assert_eq!(s.matches('"').count() % 2, 0, "{s}");
        }
    }
}
