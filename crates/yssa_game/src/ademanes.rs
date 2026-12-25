//! El narrador, a la vista: camina hasta el tablero antes de usarlo, pone la
//! mano en lo que mira, empuja la puerta por la que entra y, mientras está
//! en un sitio, hace lo que haría cualquiera allí.
//!
//! Qué gesto va con qué está en `assets/progresion/gestos.ron`; los dibujos
//! los hace `tools/arte/gestos_narrador.py`. Aquí se intercalan: al pulsar
//! una tecla de hacer, la pulsación se guarda, se ve el gesto y, cuando la
//! mano llega, la tecla se entrega a quien la esperaba. Las reglas no se
//! enteran. Nunca se le quita el mando a nadie: con una tecla de andar
//! apretada, o pulsando otra vez, lo pedido se hace al momento. Con «reducir
//! movimiento» no hay nada de esto.

use std::collections::{HashMap, HashSet};

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use yssa_core::ademanes::{Ademanes, Alrededor, TOCAR};
use yssa_core::oficio::Faena;
use yssa_core::vida::Oferta;

use crate::reposo::Reposos;
use crate::teclas::Pulsadas;
use crate::valle::{
    Dialogo, Figura, Juego, MapaDelValle, Narrador, NarradorAndando, Paneles, TECLA_DE_HACER,
    Vista, a_px,
};

const GESTOS_RON: &str = include_str!("../../../assets/progresion/gestos.ron");

pub(crate) const TECLAS_DE_ANDAR: [KeyCode; 8] = [
    KeyCode::KeyW,
    KeyCode::KeyA,
    KeyCode::KeyS,
    KeyCode::KeyD,
    KeyCode::ArrowUp,
    KeyCode::ArrowDown,
    KeyCode::ArrowLeft,
    KeyCode::ArrowRight,
];

/// Lo que puede tardar en llegar a un tablero antes de darlo por hecho.
const CAMINATA_S: f32 = 3.0;
/// A cuánto de un punto del camino, en px, se da por pisado.
const PISADO: f32 = 4.0;
/// Lo que mide una celda de los caminos, con holgura, en px.
const CELDA: f32 = 12.0;
/// Quieto tanto rato, ya se fija en el sitio al que ha llegado.
const AL_PARARSE_S: f32 = 0.35;
/// Entre un gesto y otro mientras está quieto.
const ENTRE_GESTOS: (f32, f32) = (5.0, 9.0);
/// Lo que espera un gesto a que se pare, si iba andando.
const CADUCA_S: f32 = 6.0;
/// Desde cuánto se saluda a alguien, en px.
const PARA_SALUDAR: f32 = 110.0;
/// Lo que hay que andar de un tirón para llegar acalorado, en px.
const UN_BUEN_TRECHO: f32 = 2600.0;
/// Lo que va mirando alrededor al entrar andando en un sitio.
const MIRA_AL_PASAR_S: f32 = 1.4;
/// Lo menos que dura una manera de andar, para que no parpadee.
const ANDAR_ASI_S: f32 = 0.5;

/// Un gesto en marcha.
#[derive(Debug, Clone, PartialEq)]
struct EnCurso {
    nombre: String,
    t: f32,
    /// Cuándo llega la mano y cuándo acaba.
    toca: f32,
    dura: f32,
    /// La tecla que se entrega cuando la mano llega.
    tecla: Option<KeyCode>,
    /// Si mientras dura no se anda (abrir una puerta).
    sujeta: bool,
}

/// Camino de un tablero.
#[derive(Debug, Clone)]
struct Caminata {
    ruta: Vec<(f32, f32)>,
    lleva: f32,
    mira: (f32, f32),
    gesto: String,
    tecla: KeyCode,
}

/// Un gesto que espera a que el narrador se pare.
#[derive(Debug, Clone)]
struct Pendiente {
    gesto: String,
    edad: f32,
    mira: Option<(f32, f32)>,
}

#[derive(Resource)]
pub(crate) struct Ademan {
    reglas: Ademanes,
    gesto: Option<EnCurso>,
    camino: Option<Caminata>,
    /// Lo que falta hasta el punto del camino al que va, en px del mundo.
    falta: Option<Vec2>,
    pendiente: Option<Pendiente>,
    ultimo: String,
    /// Lo que falta para hacer algo por su cuenta.
    espera: f32,
    azar: u32,
    /// El último final que se ofreció: se avisa antes, sin gesto.
    final_avisado: Option<String>,
}

impl Default for Ademan {
    fn default() -> Self {
        Ademan {
            reglas: Ademanes::leer(GESTOS_RON).expect("assets/progresion/gestos.ron debe cargar"),
            gesto: None,
            camino: None,
            falta: None,
            pendiente: None,
            ultimo: String::new(),
            espera: ENTRE_GESTOS.0,
            azar: 0x9E37_79B9,
            final_avisado: None,
        }
    }
}

impl Ademan {
    /// El gesto que hay que pintar y por dónde va.
    pub(crate) fn a_la_vista(&self) -> Option<(&str, f32)> {
        self.gesto.as_ref().map(|g| (g.nombre.as_str(), g.t))
    }

    /// Hacia dónde anda por su cuenta: lo que le falta, en px del mundo.
    pub(crate) fn guia(&self) -> Option<Vec2> {
        self.falta
    }

    /// Si está en algo que no se deja a medias.
    pub(crate) fn sujeta(&self) -> bool {
        self.gesto.as_ref().is_some_and(|g| g.sujeta)
    }

    /// Que haga este gesto en cuanto se pare.
    pub(crate) fn cuando_se_pare(&mut self, gesto: &str, mira: Option<(f32, f32)>) {
        self.pendiente = Some(Pendiente {
            gesto: gesto.to_owned(),
            edad: 0.0,
            mira,
        });
    }

    /// Lo que hace ante una cosa de una casa.
    pub(crate) fn ante(&mut self, cosa: &str, donde: (f32, f32)) {
        let gesto = self.reglas.ante(cosa).to_owned();
        self.cuando_se_pare(&gesto, Some(donde));
    }

    /// La mano en la puerta. Mientras dura, no se anda.
    pub(crate) fn abrir_la_puerta(&mut self, reposos: &Reposos) {
        self.camino = None;
        self.falta = None;
        self.empezar(reposos, "abrir_puerta", None);
        if let Some(g) = &mut self.gesto {
            g.sujeta = true;
        }
    }

    /// Ya ha pasado: vuelve a andar.
    pub(crate) fn soltar(&mut self) {
        self.gesto = None;
    }

    fn empezar(&mut self, reposos: &Reposos, nombre: &str, tecla: Option<KeyCode>) -> bool {
        let Some((toca, dura)) = reposos.cuanto_dura_el_gesto(nombre) else {
            return false;
        };
        self.gesto = Some(EnCurso {
            nombre: nombre.to_owned(),
            t: 0.0,
            toca,
            dura,
            tecla,
            sujeta: false,
        });
        nombre.clone_into(&mut self.ultimo);
        self.espera = self.entre(ENTRE_GESTOS);
        self.pendiente = None;
        true
    }

    fn entre(&mut self, (a, b): (f32, f32)) -> f32 {
        a + (b - a) * (self.tirar() % 1000) as f32 / 1000.0
    }

    fn tirar(&mut self) -> u32 {
        // xorshift: no hace falta más para no repetirse.
        self.azar ^= self.azar << 13;
        self.azar ^= self.azar >> 17;
        self.azar ^= self.azar << 5;
        self.azar
    }

    /// Pasa el tiempo del gesto; devuelve la tecla si la mano acaba de llegar.
    fn avanzar(&mut self, dt: f32) -> Option<KeyCode> {
        let g = self.gesto.as_mut()?;
        g.t += dt;
        let tecla = if g.t >= g.toca { g.tecla.take() } else { None };
        if g.t >= g.dura {
            self.gesto = None;
        }
        tecla
    }

    /// Deja lo que esté haciendo. Lo que se había pedido y aún no se ha
    /// hecho, se hace ya: lo devuelve.
    fn dejarlo(&mut self) -> Option<KeyCode> {
        self.gesto.take().and_then(|g| g.tecla)
    }

    /// Todo fuera, sin entregar nada.
    fn olvidar(&mut self) {
        self.gesto = None;
        self.camino = None;
        self.falta = None;
        self.pendiente = None;
    }
}

/// Lo que se va a hacer con una tecla.
#[derive(Debug, Clone, Default, PartialEq)]
struct Pide {
    gesto: String,
    /// Lo que tiene delante, en px del juego.
    mira: Option<(f32, f32)>,
    /// El tablero al que va antes.
    puesto: Option<String>,
}

fn con(gesto: &str, mira: Option<(f32, f32)>) -> Pide {
    Pide {
        gesto: gesto.to_owned(),
        mira,
        puesto: None,
    }
}

fn en_el_puesto(id: &str) -> Pide {
    Pide {
        puesto: Some(id.to_owned()),
        ..Pide::default()
    }
}

/// Lo que hay en el mundo para saber qué hace cada tecla. Es lo mismo que
/// miran quienes la atienden.
#[derive(SystemParam)]
struct Escena<'w> {
    vista: Res<'w, Vista>,
    mapa: Res<'w, MapaDelValle>,
    juego: Res<'w, Juego>,
    dialogo: Res<'w, Dialogo>,
    paneles: Res<'w, Paneles>,
    perfil: Res<'w, crate::grieta::Perfil>,
    hojas: Res<'w, crate::hojas::Hojas>,
    interiores: Res<'w, crate::interiores::Interiores>,
    oficio: Res<'w, crate::oficio::OficioDelValle>,
    vida: Res<'w, crate::vida::VidaDelValle>,
    rutinas: Res<'w, crate::vecindario::RutinasDelValle>,
    cubierta: Res<'w, crate::contemplar::Cubierta>,
    espera: Res<'w, crate::esperar::Espera>,
}

impl Escena<'_> {
    /// Si el narrador está a la vista y con las manos libres.
    fn libre(&self) -> bool {
        *self.vista == Vista::Valle
            && !crate::valle::leyendo_balance(&self.vista, &self.paneles)
            && !self.paneles.cuaderno
            && !self.paneles.a_pantalla_limpia()
            && !self.hojas.cambiando()
            && !self.perfil.ocupado_cambiando()
            && !self.perfil.en_capsula
            && !self.perfil.en_camara
            && !self.cubierta.abierta()
            && !self.juego.partida.terminada()
    }

    fn de_perfil(&self) -> bool {
        self.perfil.activo
    }

    /// Qué gesto pide esta tecla aquí. Nada, si no hay nada que hacer o si
    /// no es cosa de las manos.
    fn que_pide(
        &self,
        tecla: KeyCode,
        aqui: (f32, f32),
        gente: &[(&'static str, (f32, f32))],
        ademan: &mut Ademan,
    ) -> Option<Pide> {
        let p = &self.juego.partida;
        if tecla == crate::desvios::TECLA {
            // La primera vez pregunta; la segunda va a hacerlo.
            let pregunta = crate::desvios::pregunta_a_mano(p)?;
            return (self.dialogo.cola.first().map(|(_, t)| t) == Some(&pregunta))
                .then(|| en_el_puesto("control_de_retorno"));
        }
        if !self.dialogo.vacio() || self.espera.corriendo() {
            return None;
        }
        if self.de_perfil() {
            return (tecla == KeyCode::KeyE)
                .then(|| self.de_perfil_pide())
                .flatten();
        }
        if tecla == KeyCode::KeyE {
            self.mirar_pide(aqui, ademan)
        } else {
            self.hacer_pide(aqui, gente, &ademan.reglas)
        }
    }

    /// Abajo, en las grietas y las galerías.
    fn de_perfil_pide(&self) -> Option<Pide> {
        let p = &self.perfil;
        if !p.de_pie_y_quieto() || p.en_la_boca() {
            return None;
        }
        if p.secreto_a_mano().is_some() {
            return Some(con(TOCAR, None));
        }
        if let Some(pista) = p.pista_de_atajo.filter(|t| t.starts_with("E ")) {
            let gesto = if pista.contains("portón") {
                "abrir_puerta"
            } else {
                "trabajar"
            };
            return Some(con(gesto, None));
        }
        let pista = p.pista_de_region.filter(|t| t.starts_with("E "))?;
        let gesto = if pista.contains("mirar") || pista.contains("leer") {
            TOCAR
        } else {
            "accionar"
        };
        Some(con(gesto, None))
    }

    /// La E: mirar algo de cerca, o bajar por una boca.
    fn mirar_pide(&self, aqui: (f32, f32), ademan: &mut Ademan) -> Option<Pide> {
        if let Some(boca) = self.perfil.boca_a_mano_en(aqui) {
            return Some(con("recoger", Some(boca)));
        }
        let p = &self.juego.partida;
        let dentro = self.hojas.bajo_techo().then_some(&self.interiores.casas);
        let id = crate::valle::a_mano(p, &self.mapa.0, aqui, dentro)?;
        // De un final se avisa antes: solo a la segunda se va a ello.
        if p.es_un_final(id) && ademan.final_avisado.as_deref() != Some(id) {
            ademan.final_avisado = Some(id.to_owned());
            return None;
        }
        let que = &p.guion.descubrimientos.iter().find(|d| d.id == id)?.que;
        let hoja = self.hojas.actual();
        if let Some(puesto) = ademan.reglas.puesto_de_lo_que_dice(hoja, que) {
            return Some(en_el_puesto(&puesto.id));
        }
        let rincon = self
            .mapa
            .0
            .rincon(id)
            .map(|r| r.pos)
            .or_else(|| self.interiores.cosa_cerca(aqui).map(|(_, donde)| donde));
        Some(con(ademan.reglas.de_lo_que_dice(que), rincon))
    }

    /// La F: lo de cada día, en el mismo orden en que se atiende
    /// (`valle::hacer_lo_de_cada_dia`).
    fn hacer_pide(
        &self,
        aqui: (f32, f32),
        gente: &[(&'static str, (f32, f32))],
        reglas: &Ademanes,
    ) -> Option<Pide> {
        let p = &self.juego.partida;
        if crate::regreso::es(p) {
            return crate::brote::gesto_del_cuidado(p, &self.mapa.0, aqui)
                .map(|(gesto, donde)| con(gesto, Some(donde)));
        }
        if crate::contemplar::a_mano(p) {
            return Some(en_el_puesto("consola"));
        }
        if crate::banco::a_mano(p) {
            return Some(en_el_puesto("banco_de_medir"));
        }
        if crate::matriz::a_mano(p) {
            return Some(en_el_puesto("matriz_de_luces"));
        }
        let (oficio, vida) = (&self.oficio.0, &self.vida.0);
        if crate::interiores::en_el_banco(p, &self.interiores, oficio, vida, aqui).is_some() {
            let banco = self.interiores.cosa_cerca(aqui).map(|(_, donde)| donde);
            return Some(con("trabajar", banco));
        }
        let mas_cerca = || {
            gente
                .iter()
                .map(|(_, donde)| *donde)
                .filter(|d| lejos(*d, aqui) <= PARA_SALUDAR)
                .min_by(|a, b| lejos(*a, aqui).total_cmp(&lejos(*b, aqui)))
        };
        if crate::interiores::a_mano(p, &self.interiores, aqui).is_some() {
            return Some(con(TOCAR, mas_cerca()));
        }
        if let Some(faena) = crate::oficio::a_mano(p, oficio, aqui) {
            let bancal = |i: &usize| oficio.bancales.get(*i).map(|b| b.sitio);
            return Some(match &faena {
                Faena::Recoger { sitio } => con(
                    "recoger",
                    oficio
                        .sitios
                        .iter()
                        .find(|s| s.id == *sitio)
                        .map(|s| s.sitio),
                ),
                Faena::Regar { bancal: i } => con("regar", bancal(i)),
                Faena::Sembrar { bancal: i }
                | Faena::Abonar { bancal: i }
                | Faena::Cosechar { bancal: i } => con("recoger", bancal(i)),
            });
        }
        match crate::vida::a_mano(p, vida, &self.rutinas.0)? {
            Oferta::Quehacer { id } => {
                let q = vida.quehaceres.iter().find(|q| q.id == id)?;
                Some(con(reglas.de_costumbre(&q.costumbre), None))
            }
            Oferta::Paso { .. } => Some(con("mano_al_pecho", mas_cerca())),
            Oferta::Acompanar { quien, .. } => {
                let donde = gente.iter().find(|(q, _)| *q == quien).map(|(_, d)| *d);
                Some(con("acomodarse", donde))
            }
        }
    }
}

fn lejos(a: (f32, f32), b: (f32, f32)) -> f32 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// De px del mapa (la y baja) a un rumbo en pantalla (la y sube).
fn hacia(desde: (f32, f32), hasta: (f32, f32)) -> Vec2 {
    Vec2::new(hasta.0 - desde.0, desde.1 - hasta.1)
}

type GenteDelMapa<'w, 's> = Query<'w, 's, &'static crate::vecindario::Personaje>;

fn donde_estan(gente: &GenteDelMapa) -> Vec<(&'static str, (f32, f32))> {
    gente
        .iter()
        .filter_map(|p| Some((p.quien, p.donde_pisa()?)))
        .collect()
}

/// Antes de que nadie lea las teclas: si lo que se pide se hace con las
/// manos, primero se ve.
fn intercalar(
    time: Res<Time>,
    escena: Escena,
    reposos: Res<Reposos>,
    movimiento: Res<crate::interfaz::Movimiento>,
    teclado: Res<ButtonInput<KeyCode>>,
    mut pulsadas: ResMut<Pulsadas>,
    mut ademan: ResMut<Ademan>,
    mut narrador: Query<(&Transform, &mut Figura), With<Narrador>>,
    gente: GenteDelMapa,
) {
    let Ok((sitio, mut figura)) = narrador.single_mut() else {
        return;
    };
    if movimiento.reducido || reposos.parado() {
        ademan.olvidar();
        return;
    }
    // En pausa no pasa nada.
    let dt = time.delta_secs().min(0.25);
    if dt == 0.0 {
        return;
    }
    if !escena.libre() {
        // La puerta sigue abriéndose mientras cambia la hoja; lo demás se
        // deja, y el tablero que se acaba de abrir no espera a la mano.
        if ademan.sujeta() {
            ademan.avanzar(dt);
        } else {
            ademan.olvidar();
        }
        return;
    }
    let aqui = a_px(&escena.mapa.0, sitio.translation.truncate());
    let anda = teclado.any_pressed(TECLAS_DE_ANDAR) || pulsadas.alguna(&TECLAS_DE_ANDAR);

    if anda && !ademan.sujeta() {
        // Quien echa a andar manda: el paseo al tablero se queda en nada, y
        // lo que la mano iba a hacer se hace ya.
        ademan.camino = None;
        ademan.falta = None;
        if let Some(tecla) = ademan.dejarlo() {
            pulsadas.reponer(tecla);
            return;
        }
    }

    // De camino a un tablero.
    if let Some(mut c) = ademan.camino.take() {
        c.lleva += dt;
        while c.ruta.first().is_some_and(|p| lejos(*p, aqui) <= PISADO) {
            c.ruta.remove(0);
        }
        let otra_vez = pulsadas.quitar(c.tecla);
        match c.ruta.first() {
            Some(p) if c.lleva < CAMINATA_S && !otra_vez => {
                ademan.falta = Some(hacia(aqui, *p));
                ademan.camino = Some(c);
            }
            _ => {
                ademan.falta = None;
                figura.mirar_hacia(hacia(aqui, c.mira));
                if otra_vez || !ademan.empezar(&reposos, &c.gesto, Some(c.tecla)) {
                    pulsadas.reponer(c.tecla);
                }
            }
        }
        return;
    }

    // La mano llega: lo que se pidió, se hace.
    let a_medias = ademan.gesto.as_ref().and_then(|g| g.tecla);
    if let Some(tecla) = a_medias.filter(|t| pulsadas.una(*t)) {
        // Otra vez la misma tecla: sin esperar a la mano.
        if let Some(g) = &mut ademan.gesto {
            g.tecla = None;
        }
        let _ = tecla;
        return;
    }
    if let Some(tecla) = ademan.avanzar(dt) {
        pulsadas.reponer(tecla);
        return;
    }
    if ademan.sujeta() || a_medias.is_some() {
        return;
    }

    for tecla in [KeyCode::KeyE, TECLA_DE_HACER, crate::desvios::TECLA] {
        if anda || !pulsadas.una(tecla) {
            continue;
        }
        let gente = donde_estan(&gente);
        let Some(pide) = escena.que_pide(tecla, aqui, &gente, &mut ademan) else {
            continue;
        };
        if let Some(puesto) = pide
            .puesto
            .as_deref()
            .and_then(|id| ademan.reglas.puesto(id))
            .cloned()
        {
            let en = |p| crate::hojas::a_px_del_juego(puesto.hoja, p);
            let (pisa, mira) = (en(puesto.pisa), en(puesto.mira));
            if let Some(mut ruta) = escena.mapa.0.camino(aqui, pisa) {
                // El primer punto es la celda en la que ya está: ir a su
                // centro sería dar un paso atrás.
                if ruta.first().is_some_and(|p| lejos(*p, aqui) <= CELDA) {
                    ruta.remove(0);
                }
                ruta.push(pisa);
                ademan.dejarlo();
                ademan.camino = Some(Caminata {
                    ruta,
                    lleva: 0.0,
                    mira,
                    gesto: puesto.gesto,
                    tecla,
                });
                pulsadas.quitar(tecla);
            }
            return;
        }
        if let Some(mira) = pide.mira {
            figura.mirar_hacia(hacia(aqui, mira));
        }
        if ademan.empezar(&reposos, &pide.gesto, Some(tecla)) {
            pulsadas.quitar(tecla);
        }
        return;
    }
}

/// Lo que recuerda de por dónde ha pasado.
#[derive(Default)]
struct Memoria {
    zona: Option<String>,
    /// Los sitios en los que ya se ha fijado (arriba o de perfil, abajo),
    /// con el día.
    vistos: HashMap<(String, bool), i64>,
    /// A quién ha saludado ya, con el día.
    saludados: HashMap<String, i64>,
    cerca: HashSet<String>,
    fichas: Option<usize>,
    abajo: bool,
    /// Lo andado de un tirón, en px, y dónde estaba.
    andado: f32,
    estaba: Option<(f32, f32)>,
    llega: Option<String>,
}

/// Parado en un sitio, hace lo que haría cualquiera allí.
fn a_su_aire(
    time: Res<Time>,
    escena: Escena,
    reposos: Res<Reposos>,
    movimiento: Res<crate::interfaz::Movimiento>,
    clima: Res<crate::clima::ClimaDelValle>,
    luz: Res<crate::relieve::LuzDelDia>,
    mut ademan: ResMut<Ademan>,
    mut gestos: ResMut<crate::gestos::Gestos>,
    mut m: Local<Memoria>,
    mut narrador: Query<(&Transform, &mut Figura), With<Narrador>>,
    gente: GenteDelMapa,
) {
    let Ok((sitio, mut figura)) = narrador.single_mut() else {
        return;
    };
    if movimiento.reducido || reposos.parado() || !escena.libre() {
        return;
    }
    let dt = time.delta_secs().min(0.25);
    let p = &escena.juego.partida;
    let hoy = p
        .mundo
        .instante
        .map_or(0, |i| i64::from(i.semana) * 7 + i.dia as i64);
    let aqui = a_px(&escena.mapa.0, sitio.translation.truncate());
    let abajo = escena.de_perfil();

    // --- lo que pasa a su alrededor ---
    // Abajo, el sitio es la región.
    let zona = if abajo {
        Some(escena.perfil.region().to_owned())
    } else {
        p.mundo.zona.clone()
    };
    if zona != m.zona || abajo != m.abajo {
        if let Some(z) = &zona
            && m.vistos.get(&(z.clone(), abajo)) != Some(&hoy)
        {
            m.vistos.insert((z.clone(), abajo), hoy);
            m.llega = Some(z.clone());
        }
        m.zona.clone_from(&zona);
    }
    if m.abajo && !abajo {
        ademan.cuando_se_pare("sacudirse", None);
    }
    m.abajo = abajo;
    let fichas = p.mundo.fichas.len();
    if m.fichas.is_some_and(|antes| fichas > antes) {
        ademan.cuando_se_pare("anotar", None);
    }
    m.fichas = Some(fichas);
    let salto = m.estaba.map_or(0.0, |antes| lejos(antes, aqui));
    m.estaba = Some(aqui);
    // Un cambio de hoja no es andar.
    if salto < 200.0 {
        m.andado += salto;
    }
    if p.mundo.cerca != m.cerca {
        let nuevo = p
            .mundo
            .cerca
            .iter()
            .filter(|q| m.saludados.get(*q) != Some(&hoy))
            .find_map(|q| {
                let donde = donde_estan(&gente).into_iter().find(|(g, _)| *g == q)?.1;
                (lejos(donde, aqui) <= PARA_SALUDAR).then(|| (q.clone(), donde))
            });
        if let Some((quien, donde)) = nuevo {
            m.saludados.insert(quien, hoy);
            ademan.cuando_se_pare("saludar", Some(donde));
        }
        m.cerca.clone_from(&p.mundo.cerca);
    }

    // --- lo que hace él ---
    if let Some(espera) = &mut ademan.pendiente {
        espera.edad += dt;
        if espera.edad > CADUCA_S {
            ademan.pendiente = None;
        }
    }
    let quieto = if abajo {
        escena.perfil.lleva_quieto()
    } else {
        figura.lleva_quieto()
    };
    if ademan.gesto.is_some() || ademan.camino.is_some() || quieto < AL_PARARSE_S {
        return;
    }
    if let Some(ya) = ademan.pendiente.take() {
        if let Some(mira) = ya.mira.filter(|_| !abajo) {
            figura.mirar_hacia(hacia(aqui, mira));
        }
        ademan.empezar(&reposos, &ya.gesto, None);
        return;
    }
    let trecho = std::mem::take(&mut m.andado);
    if let Some(z) = m.llega.take()
        && let Some(gesto) = ademan.reglas.al_llegar(&z).map(str::to_owned)
    {
        ademan.empezar(&reposos, &gesto, None);
        return;
    }
    if trecho > UN_BUEN_TRECHO {
        let gesto = if ademan.tirar().is_multiple_of(2) {
            "secarse_la_frente"
        } else {
            "estirarse"
        };
        ademan.empezar(&reposos, gesto, None);
        return;
    }
    ademan.espera -= dt;
    if ademan.espera > 0.0 {
        return;
    }
    let fuera = !abajo && escena.hojas.a_la_intemperie(p);
    let azar = ademan.tirar();
    let gesto = ademan
        .reglas
        .elegir(
            Alrededor {
                zona: zona.as_deref(),
                tiempo: fuera.then(|| clima.tiempo()),
                de_noche: luz.noche > 0.6,
            },
            azar,
            &ademan.ultimo,
        )
        .map(str::to_owned);
    if let Some(gesto) = gesto {
        // Lejos del Valle, lo que se mira en la mano es el cordel.
        if gesto == "mirar_la_mano" && p.guion.circulo >= 3 {
            gestos.tomar(crate::gestos::Objeto::Cordel);
        }
        ademan.empezar(&reposos, &gesto, None);
    }
}

/// Las maneras de andar que tiene, además de la suya.
const ANDARES: [&str; 3] = ["rozar", "mirar", "abrigado"];

fn hoja_del_andar(cual: usize) -> String {
    match cual {
        0 => "arte/valle/narrador_perfil/narrador_andar_200x300.png".to_owned(),
        n => format!(
            "arte/valle/narrador_perfil/narrador_andar_{}_200x300.png",
            ANDARES[n - 1]
        ),
    }
}

/// Cuál le va ahora: entre las matas las roza, al llegar a un sitio nuevo
/// lo mira, y con mal tiempo va abrigado. 0 es la de siempre.
fn como_anda(entre_matas: bool, llega: bool, mal_tiempo: bool) -> usize {
    match (llega, mal_tiempo, entre_matas) {
        (true, ..) => 2,
        (_, true, _) => 3,
        (.., true) => 1,
        _ => 0,
    }
}

/// Cambia la hoja de andar según por dónde va.
fn andar_segun_el_sitio(
    time: Res<Time>,
    assets: Res<AssetServer>,
    escena: Escena,
    movimiento: Res<crate::interfaz::Movimiento>,
    clima: Res<crate::clima::ClimaDelValle>,
    matas: Res<crate::vegetacion::EntreMatas>,
    ademan: Res<Ademan>,
    mut hojas: Local<Vec<Handle<Image>>>,
    (mut puesta, mut lleva): (Local<usize>, Local<f32>),
    (mut zona, mut mirando): (Local<Option<String>>, Local<f32>),
    figura: Query<&Figura, With<Narrador>>,
    mut dibujo: Query<&mut Sprite, With<NarradorAndando>>,
) {
    if hojas.is_empty() {
        *hojas = (0..=ANDARES.len())
            .map(|i| assets.load(hoja_del_andar(i)))
            .collect();
    }
    let (Ok(figura), Ok(mut sprite)) = (figura.single(), dibujo.single_mut()) else {
        return;
    };
    let dt = time.delta_secs();
    *lleva += dt;
    *mirando = (*mirando - dt).max(0.0);
    let p = &escena.juego.partida;
    if *zona != p.mundo.zona {
        zona.clone_from(&p.mundo.zona);
        let mira = p
            .mundo
            .zona
            .as_deref()
            .and_then(|z| ademan.reglas.al_llegar(z))
            .is_some_and(|g| g.starts_with("mirar_a"));
        if mira {
            *mirando = MIRA_AL_PASAR_S;
        }
    }
    use yssa_core::clima::Tiempo;
    let fuera = escena.hojas.a_la_intemperie(p);
    let toca = if movimiento.reducido || figura.paso().is_none() {
        0
    } else {
        como_anda(
            fuera && matas.0,
            *mirando > 0.0,
            fuera && matches!(clima.tiempo(), Tiempo::Gotea | Tiempo::Alta | Tiempo::Aire),
        )
    };
    if toca != *puesta && (*lleva >= ANDAR_ASI_S || toca == 0) {
        *puesta = toca;
        *lleva = 0.0;
        sprite.image = hojas[toca].clone();
    }
}

pub struct AdemanesPlugin;

impl Plugin for AdemanesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Ademan>()
            .add_systems(
                PreUpdate,
                intercalar
                    .after(crate::teclas::leer)
                    .after(crate::interfaz::atender_pausa)
                    .after(crate::inercia::llevar)
                    .run_if(resource_exists::<crate::hojas::Hojas>),
            )
            .add_systems(
                Update,
                (a_su_aire, andar_segun_el_sitio)
                    .before(crate::valle::animar_narrador)
                    .run_if(resource_exists::<crate::hojas::Hojas>),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn todos_los_gestos_que_se_nombran_estan_dibujados() {
        let ademan = Ademan::default();
        let reposos = Reposos::default();
        let fijos = [
            "abrir_puerta",
            "trabajar",
            "accionar",
            "recoger",
            "regar",
            "anotar",
            "sacudirse",
            "saludar",
            "estirarse",
            "secarse_la_frente",
            "mano_al_pecho",
            "nuca",
            TOCAR,
        ];
        for g in ademan.reglas.nombrados().chain(fijos) {
            let (toca, dura) = reposos
                .cuanto_dura_el_gesto(g)
                .unwrap_or_else(|| panic!("«{g}» no está dibujado en todas las vistas"));
            assert!(toca > 0.0 && toca < dura, "{g}: {toca} de {dura}");
            // Sutil es también no hacer esperar.
            assert!(toca <= 0.9, "{g} tarda {toca} s en llegar");
        }
        for i in 0..=ANDARES.len() {
            let ruta = format!(
                "{}/../../assets/{}",
                env!("CARGO_MANIFEST_DIR"),
                hoja_del_andar(i)
            );
            let bytes = std::fs::read(&ruta).unwrap_or_else(|_| panic!("falta {ruta}"));
            let lado = |i: usize| u32::from_be_bytes(bytes[i..i + 4].try_into().unwrap());
            assert_eq!((lado(16), lado(20)), (1800, 1500), "{ruta}");
        }
    }

    #[test]
    fn los_sitios_con_gestos_existen() {
        let hojas = crate::hojas::Hojas::nuevas(crate::valle::cargar_mapa());
        let mut hay: HashSet<&str> = hojas
            .mapas()
            .iter()
            .flat_map(|m| m.datos.zonas.iter().map(|z| z.id.as_str()))
            .collect();
        let perfil = crate::grieta::Perfil::nuevo();
        hay.extend(perfil.regiones());
        for sitio in &Ademan::default().reglas.sitios {
            for zona in &sitio.zonas {
                assert!(
                    hay.contains(zona.as_str()),
                    "«{zona}» no está en ningún mapa"
                );
            }
        }
    }

    #[test]
    fn a_cada_tablero_se_llega_andando() {
        let hojas = crate::hojas::Hojas::nuevas(crate::valle::cargar_mapa());
        for p in &Ademan::default().reglas.puestos {
            let en = |q| crate::hojas::a_px_del_juego(p.hoja, q);
            let (pisa, mira) = (en(p.pisa), en(p.mira));
            let mapa = &hojas.mapas()[p.hoja];
            assert!(mapa.caminable(pisa.0, pisa.1), "{} no se pisa", p.id);
            assert!(lejos(pisa, mira) < 60.0, "{} queda lejos", p.id);
            let zona = &mapa.zona_en(pisa.0, pisa.1).expect("está en una zona").id;
            let desde = crate::valle::aparicion(mapa, Some(zona));
            assert!(mapa.camino(desde, pisa).is_some(), "{} sin camino", p.id);
        }
    }

    #[test]
    fn la_tecla_llega_con_la_mano_y_solo_una_vez() {
        let reposos = Reposos::default();
        let mut a = Ademan::default();
        assert!(a.empezar(&reposos, TOCAR, Some(KeyCode::KeyE)));
        let mut entregas = 0;
        let mut t = 0.0;
        while a.gesto.is_some() && t < 10.0 {
            t += 0.05;
            entregas += a.avanzar(0.05).is_some() as u32;
        }
        assert_eq!(entregas, 1);
        assert!(t < 4.0);
        // Si se deja a medias, lo pedido no se pierde.
        a.empezar(&reposos, TOCAR, Some(KeyCode::KeyE));
        assert_eq!(a.dejarlo(), Some(KeyCode::KeyE));
        assert_eq!(a.dejarlo(), None);
    }

    #[test]
    fn anda_segun_por_donde_va() {
        assert_eq!(como_anda(false, false, false), 0);
        assert_eq!(ANDARES[como_anda(true, false, false) - 1], "rozar");
        assert_eq!(ANDARES[como_anda(true, false, true) - 1], "abrigado");
        assert_eq!(ANDARES[como_anda(true, true, true) - 1], "mirar");
    }
}
