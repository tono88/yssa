//! La cápsula por dentro: el círculo de los tres destellos jugado como
//! puzle de observación en primera persona.
//!
//! Hay un solo gesto: poner la mirada en una cosa y mirarla. Lo que cuesta
//! se sabe antes y se cobra al empezar; pensar, mover los ojos y equivocarse
//! no cuestan. Sobre ese gesto van cinco observaciones: seguir a la cría,
//! ordenar los mensajes rotos, encontrar la luz que respira, tapar la
//! baliza cuando el aparato pasa por encima y mandar una serie y esperar.
//!
//! Nada de esto inventa hechos: cada una cumple un descubrimiento que el
//! guion ya trae, y solo cuando el guion lo ofrece. Lo hecho vive en los
//! hechos de la partida; lo de aquí (una serie a medias, un vaivén) no hace
//! falta guardarlo.

use serde::Deserialize;

use crate::partida::{Partida, Suceso};

/// La clave con los días que han pasado abajo.
pub const DIAS: &str = "dias_abajo";
/// Lo que hay que quedarse quieto para que cuente, según el guion.
pub const QUIETUD_S: f32 = 15.0;

pub type Punto = (f32, f32, f32);

#[derive(Debug, Clone, Deserialize)]
pub struct Capsula {
    pub circulo: u8,
    pub zona: String,
    pub ojo: Punto,
    pub cosas: Vec<Cosa>,
    pub cria: Cria,
    pub mensajes: Vec<Mensaje>,
    pub veces: Vec<Vez>,
    pub no_es: NoEs,
    /// Lo que se busca en todo el círculo.
    pub meta: String,
    /// Lo siguiente en cada momento, en el orden de la historia.
    pub pasos: Vec<Accion>,
}

/// Algo a lo que se puede apuntar con la mirada.
#[derive(Debug, Clone, Deserialize)]
pub struct Cosa {
    pub id: String,
    pub nombre: String,
    pub en: Punto,
    /// En grados, a la vista desde el asiento.
    pub radio: f32,
    /// Si está al otro lado de la portilla.
    #[serde(default)]
    pub fuera: bool,
    /// Lo que se puede hacer con ella, en el orden en que lo trae la historia.
    pub acciones: Vec<Accion>,
    /// Lo que se piensa al mirarla cuando no hay nada que hacerle.
    pub callada: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Accion {
    /// El descubrimiento del guion que cumple.
    pub id: String,
    pub hacer: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Cria {
    pub accion: String,
    pub nombre: String,
    pub hacer: String,
    pub segundos: f32,
    pub ante_la_imagen: String,
    pub con_ella: String,
}

/// Un mensaje de la baliza, tal como llegó.
#[derive(Debug, Clone, Deserialize)]
pub struct Mensaje {
    pub id: String,
    pub llego: u32,
    pub senas: String,
    pub roto: String,
    pub antes: String,
}

/// Una de las tres veces que la cría enseña la luz.
#[derive(Debug, Clone, Deserialize)]
pub struct Vez {
    pub accion: String,
    pub hacer: String,
    /// Si se hace quedándose quieta en vez de pulsando.
    pub quieta: bool,
    pub luces: Vec<Luz>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Luz {
    pub en: (f32, f32),
    pub brilla: Brilla,
}

/// Cómo brilla una luz de la imagen. Solo una respira.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
pub enum Brilla {
    Respira,
    Fija,
    Salta,
    Polvo,
}

#[derive(Debug, Clone, Deserialize)]
pub struct NoEs {
    pub fija: String,
    pub salta: String,
    pub polvo: String,
}

/// Lo que tarda en respirar una vez.
const RESPIRO_S: f32 = 2.6;

impl Brilla {
    /// Cuánto brilla en un momento, de 0 a 1.
    pub fn cuanto(self, t: f32, cual: usize) -> f32 {
        let fase = cual as f32 * 1.7;
        match self {
            Brilla::Respira => {
                let s = (t / RESPIRO_S * std::f32::consts::PI).sin();
                0.12 + 0.88 * s * s
            }
            Brilla::Fija => 0.72,
            // A saltos sin compás: cada tramo de un tercio de segundo, el
            // brillo que le toca.
            Brilla::Salta => {
                let n = (t / 0.34 + fase).floor() as i64 as u32;
                let azar = n.wrapping_mul(2_654_435_761) >> 24;
                if azar % 5 < 2 { 0.95 } else { 0.25 }
            }
            Brilla::Polvo => 0.55,
        }
    }

    /// Cuánto se aparta de su sitio (solo el polvo va flotando).
    pub fn deriva(self, t: f32, cual: usize) -> (f32, f32) {
        if self != Brilla::Polvo {
            return (0.0, 0.0);
        }
        let t = t * 0.22 + cual as f32;
        (t.sin() * 0.07, (t * 1.3).cos() * 0.05)
    }
}

// --- la mirada ---------------------------------------------------------------

/// Hacia dónde se mira, en radianes: `giro` a la derecha y `alza` arriba.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Mirada {
    pub giro: f32,
    pub alza: f32,
}

/// Hasta dónde gira la cabeza de quien está sentado.
pub const GIRO_MAXIMO: f32 = 1.25;
pub const ALZA_MAXIMA: f32 = 0.6;
pub const ALZA_MINIMA: f32 = -1.1;

impl Mirada {
    /// La que lleva de un punto a otro.
    pub fn hacia(ojo: Punto, punto: Punto) -> Mirada {
        let (x, y, z) = (punto.0 - ojo.0, punto.1 - ojo.1, punto.2 - ojo.2);
        Mirada {
            giro: x.atan2(-z),
            alza: y.atan2((x * x + z * z).sqrt()),
        }
    }

    pub fn rumbo(self) -> Punto {
        let (sg, cg) = self.giro.sin_cos();
        let (sa, ca) = self.alza.sin_cos();
        (sg * ca, sa, -cg * ca)
    }

    pub fn a_raya(self) -> Mirada {
        Mirada {
            giro: self.giro.clamp(-GIRO_MAXIMO, GIRO_MAXIMO),
            alza: self.alza.clamp(ALZA_MINIMA, ALZA_MAXIMA),
        }
    }

    /// El ángulo entre dos miradas, en radianes.
    pub fn aparta(self, otra: Mirada) -> f32 {
        let (a, b) = (self.rumbo(), otra.rumbo());
        (a.0 * b.0 + a.1 * b.1 + a.2 * b.2).clamp(-1.0, 1.0).acos()
    }
}

/// De varias cosas a la vista, la que se está mirando: aquella en cuyo
/// radio cae la mirada, y si caen varias, la que queda más centrada.
pub fn apuntada(mirada: Mirada, cosas: &[(Mirada, f32)]) -> Option<usize> {
    cosas
        .iter()
        .enumerate()
        .map(|(i, (m, radio))| (i, mirada.aparta(*m) / radio.to_radians()))
        .filter(|(_, d)| *d <= 1.0)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, _)| i)
}

// --- lo que se puede hacer ---------------------------------------------------

/// Lo que pasó al intentar colocar un mensaje.
#[derive(Debug)]
pub enum Colocado {
    /// Estaba en su sitio: se lee.
    Encaja(Vec<Suceso>),
    /// Le falta otro por delante: lo que se piensa. No cuesta nada.
    Falta(String),
}

/// Cuántos mensajes a los que aún les falta algo por delante se ven a la vez.
const DE_MAS_A_LA_VISTA: usize = 2;

impl Capsula {
    pub fn leer(texto: &str) -> Result<Capsula, String> {
        ron::from_str(texto).map_err(|e| e.to_string())
    }

    /// Si el círculo de esta partida se juega aquí.
    pub fn toca(&self, partida: &Partida) -> bool {
        partida.guion.circulo == self.circulo
    }

    /// Lo que se le puede hacer ahora a una cosa.
    pub fn accion<'a>(&self, partida: &Partida, cosa: &'a Cosa) -> Option<&'a Accion> {
        let a_mano = partida.al_alcance();
        cosa.acciones
            .iter()
            .find(|a| a_mano.contains(&a.id.as_str()))
    }

    /// Los días de abajo que cuesta algo, con lo que la historia encadene:
    /// se ensaya en una copia de la partida.
    pub fn coste(&self, partida: &Partida, accion: &str) -> i32 {
        let dias = |p: &Partida| p.mundo.claves.get(DIAS).copied().unwrap_or(0);
        let mut ensayo = partida.clone();
        ensayo.mundo.quieto_segundos = ensayo.mundo.quieto_segundos.max(QUIETUD_S);
        ensayo.explorar(accion);
        dias(&ensayo) - dias(partida)
    }

    pub fn dias_abajo(&self, partida: &Partida) -> i32 {
        partida.mundo.claves.get(DIAS).copied().unwrap_or(0)
    }

    /// Si los mensajes ya están sobre la consola.
    pub fn hay_mensajes(&self, partida: &Partida) -> bool {
        partida.mundo.hechos.contains("mensajes_desordenados")
            && partida.mundo.zona.as_deref() == Some(self.zona.as_str())
    }

    /// Los que ya están en su sitio, en el orden en que se escribieron, y
    /// entre medias un hueco donde falta alguno que ya llegó.
    pub fn hilo(&self, partida: &Partida) -> Vec<Option<&Mensaje>> {
        let leido = |m: &Mensaje| partida.mundo.hechos.contains(&m.id);
        let Some(ultimo) = self.mensajes.iter().rposition(leido) else {
            return Vec::new();
        };
        let mut hilo: Vec<Option<&Mensaje>> = Vec::new();
        for m in &self.mensajes[..=ultimo] {
            if leido(m) {
                hilo.push(Some(m));
            } else if !matches!(hilo.last(), Some(None)) {
                hilo.push(None);
            }
        }
        hilo
    }

    /// Los mensajes sueltos que se ven: los que ya encajan y un par de los
    /// que todavía no, revueltos como llegaron.
    pub fn sueltos(&self, partida: &Partida) -> Vec<&Mensaje> {
        let a_mano = partida.al_alcance();
        let mut de_mas = 0;
        let mut v: Vec<&Mensaje> = self
            .mensajes
            .iter()
            .filter(|m| !partida.mundo.hechos.contains(&m.id))
            .filter(|m| {
                a_mano.contains(&m.id.as_str()) || {
                    de_mas += 1;
                    de_mas <= DE_MAS_A_LA_VISTA
                }
            })
            .collect();
        v.sort_by_key(|m| m.llego);
        v
    }

    /// Ata un mensaje a continuación de los que ya están.
    pub fn colocar(&self, partida: &mut Partida, id: &str) -> Colocado {
        if partida.al_alcance().contains(&id) {
            return Colocado::Encaja(partida.explorar(id));
        }
        let piensa = self
            .mensajes
            .iter()
            .find(|m| m.id == id)
            .map(|m| m.antes.clone())
            .unwrap_or_default();
        Colocado::Falta(piensa)
    }

    /// La vez de Irene que toca ahora, si toca alguna.
    pub fn vez(&self, partida: &Partida) -> Option<&Vez> {
        partida
            .mundo
            .hechos
            .contains("nadie_la_vio")
            .then_some(())?;
        self.veces
            .iter()
            .find(|v| !partida.mundo.hechos.contains(&v.accion))
    }

    /// Si ya se mandó todo y solo queda esperar a que contesten.
    pub fn toca_esperar(&self, partida: &Partida) -> bool {
        let hechos = &partida.mundo.hechos;
        hechos.contains("mostro_los_primos") && !hechos.contains("tres_destellos")
    }

    /// Lo siguiente que hace avanzar la historia, dicho: lo primero que se
    /// pueda hacer ya, esté en la cápsula o al otro lado.
    pub fn paso(&self, partida: &Partida) -> Option<&str> {
        let a_mano = partida.al_alcance();
        let vez = self.vez(partida).map(|v| v.accion.as_str());
        self.pasos
            .iter()
            .filter(|a| !partida.mundo.hechos.contains(&a.id))
            .find(|a| {
                let id = a.id.as_str();
                vez == Some(id)
                    || id == "tres_destellos" && self.toca_esperar(partida)
                    || a_mano.contains(&id)
            })
            .map(|a| a.hacer.as_str())
    }

    /// Lo que se piensa de una luz que no es.
    pub fn no_es(&self, brilla: Brilla) -> &str {
        match brilla {
            Brilla::Respira => "",
            Brilla::Fija => &self.no_es.fija,
            Brilla::Salta => &self.no_es.salta,
            Brilla::Polvo => &self.no_es.polvo,
        }
    }
}

// --- seguir a la cría ----------------------------------------------------------

/// Por dónde va la cría a los `t` segundos: de un lado a otro entre las
/// hileras, y para un momento detrás de algún tronco.
pub fn por_donde_corre(t: f32) -> Punto {
    let u = t * 0.19;
    let x = 14.0 + 88.0 * u.sin();
    let z = -300.0 + 55.0 * (u * 0.7 + 1.0).cos();
    (x, 12.0, z)
}

/// Cuánto se lleva siguiéndola. Perderla de vista un instante no lo borra.
pub fn seguir(lleva: f32, a_la_vista: bool, dt: f32) -> f32 {
    if a_la_vista {
        lleva + dt
    } else {
        (lleva - dt * 0.5).max(0.0)
    }
}

// --- la lupa -------------------------------------------------------------------

/// El aparato de aumento, que pasa de un lado a otro buscando la estrella.
/// Si la baliza parpadea distinto justo cuando está encima, se corrige
/// hacia aquí; si no, se va detrás de donde la vio.
#[derive(Debug, Clone, PartialEq)]
pub struct Lupa {
    centro: f32,
    ancho: f32,
    t: f32,
    pub aciertos: u32,
}

impl Default for Lupa {
    fn default() -> Self {
        Lupa {
            centro: 0.35,
            ancho: 1.0,
            t: 0.0,
            aciertos: 0,
        }
    }
}

const VAIVEN_S: f32 = 5.6;
/// Lo cerca que tiene que pasar para que cuente.
const ENCIMA: f32 = 0.34;
pub const ACIERTOS_DE_LA_LUPA: u32 = 3;

impl Lupa {
    pub fn pasa(&mut self, dt: f32) {
        if !self.lista() {
            self.t += dt;
        } else {
            self.centro -= self.centro * (dt * 2.0).min(1.0);
            self.ancho -= self.ancho * (dt * 2.0).min(1.0);
        }
    }

    /// Dónde está, de -1 (a la izquierda) a 1; en el 0, encima.
    pub fn donde(&self) -> f32 {
        self.centro + self.ancho * (self.t / VAIVEN_S * std::f32::consts::TAU).sin()
    }

    pub fn encima(&self) -> bool {
        self.donde().abs() <= ENCIMA
    }

    /// Se tapa y se destapa la baliza. Dice si el aparato se acercó.
    pub fn tapar(&mut self) -> bool {
        if self.lista() {
            return true;
        }
        let bien = self.encima();
        if bien {
            self.aciertos += 1;
            self.centro *= 0.4;
            self.ancho *= 0.78;
        } else {
            self.centro = (self.centro + self.donde() * 0.25).clamp(-0.5, 0.5);
        }
        bien
    }

    pub fn lista(&self) -> bool {
        self.aciertos >= ACIERTOS_DE_LA_LUPA
    }
}

// --- las series ----------------------------------------------------------------

/// Lo que se manda por la matriz.
pub fn serie_de(accion: &str) -> &'static [u32] {
    match accion {
        "mostro_uno_dos_tres" => &[1, 2, 3],
        "mostro_los_primos" => &[2, 3, 5, 7],
        _ => &[],
    }
}

/// El hueco que separa un grupo de puntos del siguiente.
const PAUSA_S: f32 = 1.1;

#[derive(Debug, Clone, PartialEq)]
pub enum Toque {
    /// El grupo estaba bien y se queda encendido.
    Grupo,
    /// No era ese número: se borra ese grupo y nada más.
    NoEra(u32),
    /// La serie entera está puesta.
    Completa,
}

/// Una serie de puntos a medio poner.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Serie {
    pub puestos: Vec<u32>,
    pub ahora: u32,
    silencio: f32,
}

impl Serie {
    pub fn tocar(&mut self) {
        self.ahora += 1;
        self.silencio = 0.0;
    }

    pub fn pasa(&mut self, dt: f32, serie: &[u32]) -> Option<Toque> {
        if self.ahora == 0 {
            return None;
        }
        self.silencio += dt;
        if self.silencio < PAUSA_S {
            return None;
        }
        self.silencio = 0.0;
        let van = std::mem::take(&mut self.ahora);
        if serie.get(self.puestos.len()) != Some(&van) {
            return Some(Toque::NoEra(van));
        }
        self.puestos.push(van);
        Some(if self.puestos.len() == serie.len() {
            Toque::Completa
        } else {
            Toque::Grupo
        })
    }
}

/// Los segundos de ellos que van contados mientras se espera, de cuatro.
pub fn segundos_esperados(quieto: f32) -> u32 {
    ((quieto / QUIETUD_S * 4.0).floor().max(0.0) as u32).min(4)
}

/// La luz de la respuesta a los `t` segundos: tres destellos, una pausa y
/// otros tres. De 0 a 1, con subidas suaves.
pub fn respuesta(t: f32) -> f32 {
    const CADA: f32 = 0.95;
    const PAUSA: f32 = 1.4;
    let t = if t < CADA * 3.0 {
        t
    } else {
        let otra = t - CADA * 3.0 - PAUSA;
        if !(0.0..CADA * 3.0).contains(&otra) {
            return 0.0;
        }
        otra
    };
    let s = ((t % CADA) / CADA * std::f32::consts::PI).sin();
    s * s
}

/// Lo que dura la respuesta entera.
pub const RESPUESTA_S: f32 = 7.3;

// --- los números, en palabras ----------------------------------------------------

fn numero(n: i32) -> String {
    const HASTA_29: [&str; 30] = [
        "cero",
        "un",
        "dos",
        "tres",
        "cuatro",
        "cinco",
        "seis",
        "siete",
        "ocho",
        "nueve",
        "diez",
        "once",
        "doce",
        "trece",
        "catorce",
        "quince",
        "dieciséis",
        "diecisiete",
        "dieciocho",
        "diecinueve",
        "veinte",
        "veintiún",
        "veintidós",
        "veintitrés",
        "veinticuatro",
        "veinticinco",
        "veintiséis",
        "veintisiete",
        "veintiocho",
        "veintinueve",
    ];
    const DECENAS: [&str; 7] = [
        "treinta",
        "cuarenta",
        "cincuenta",
        "sesenta",
        "setenta",
        "ochenta",
        "noventa",
    ];
    let n = n.max(0);
    match n {
        0..30 => HASTA_29[n as usize].into(),
        30..100 => {
            let d = DECENAS[(n / 10 - 3) as usize];
            match n % 10 {
                0 => d.into(),
                u => format!("{d} y {}", HASTA_29[u as usize]),
            }
        }
        _ => "muchos".into(),
    }
}

/// Un rato de abajo dicho en palabras: por días hasta los tres meses, y de
/// ahí en adelante por meses y años.
pub fn cuanto(dias: i32) -> String {
    match dias {
        ..=0 => "nada".into(),
        1 => "un día".into(),
        2..90 => format!("{} días", numero(dias)),
        _ => {
            let meses = (dias as f32 / 30.4).round() as i32;
            let (a, m) = (meses / 12, meses % 12);
            let anos = match a {
                0 => String::new(),
                1 => "un año".into(),
                a => format!("{} años", numero(a)),
            };
            let m = match m {
                0 => String::new(),
                1 => "un mes".into(),
                m => format!("{} meses", numero(m)),
            };
            match (anos.is_empty(), m.is_empty()) {
                (false, false) => format!("{anos} y {m}"),
                (false, true) => anos,
                _ => m,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::guion::{self, Mundo};
    use std::collections::HashSet;

    fn capsula() -> Capsula {
        Capsula::leer(include_str!("../../../assets/progresion/capsula.ron")).unwrap()
    }

    fn partida() -> Partida {
        let g = guion::leer(include_str!("../../../assets/guion/circulo_3.ron")).unwrap();
        let mundo = Mundo {
            circulo_abierto: 3,
            ..Mundo::default()
        };
        let mut p = Partida::nueva(g, mundo, 8);
        p.mover_a(Some("capsula"));
        p
    }

    fn hizo(p: &Partida, id: &str) -> bool {
        p.mundo.hechos.contains(id)
    }

    #[test]
    fn cada_accion_existe_en_el_guion_y_no_queda_ninguna_fuera() {
        let c = capsula();
        let p = partida();
        let mut mias: HashSet<&str> = HashSet::new();
        for id in c
            .cosas
            .iter()
            .flat_map(|c| c.acciones.iter().map(|a| a.id.as_str()))
            .chain(c.mensajes.iter().map(|m| m.id.as_str()))
            .chain(c.veces.iter().map(|v| v.accion.as_str()))
            .chain([c.cria.accion.as_str(), "tres_destellos"])
        {
            assert!(mias.insert(id), "«{id}» está dos veces");
        }
        let del_guion: HashSet<&str> = p
            .guion
            .descubrimientos
            .iter()
            .map(|d| d.id.as_str())
            .collect();
        assert_eq!(mias, del_guion);
    }

    #[test]
    fn no_se_escriben_cifras_ni_palabras_que_no_tocan() {
        let texto = include_str!("../../../assets/progresion/capsula.ron");
        for linea in texto.lines().filter(|l| !l.trim_start().starts_with("//")) {
            for (i, trozo) in linea.split('"').enumerate() {
                if i % 2 == 0 {
                    continue;
                }
                let bajo = trozo.to_lowercase();
                assert!(!bajo.chars().any(|c| c.is_ascii_digit()), "{trozo}");
                for no in [
                    "salón",
                    "auditorio",
                    "público",
                    "humano",
                    "lluvia",
                    "jugador",
                ] {
                    assert!(!bajo.contains(no), "«{no}» en «{trozo}»");
                }
            }
        }
    }

    #[test]
    fn ninguna_cosa_tapa_a_otra_desde_el_asiento() {
        let c = capsula();
        for (i, a) in c.cosas.iter().enumerate() {
            let ma = Mirada::hacia(c.ojo, a.en);
            assert_eq!(ma, ma.a_raya(), "«{}» queda fuera de la vista", a.id);
            for b in &c.cosas[i + 1..] {
                let d = ma.aparta(Mirada::hacia(c.ojo, b.en)).to_degrees();
                assert!(
                    d > a.radio.max(b.radio),
                    "«{}» y «{}» están a {d} grados",
                    a.id,
                    b.id
                );
            }
        }
    }

    #[test]
    fn se_mira_lo_que_queda_mas_centrado() {
        let al = |giro: f32| Mirada { giro, alza: 0.0 };
        let cosas = [(al(0.0), 6.0), (al(0.12), 6.0)];
        assert_eq!(apuntada(al(0.01), &cosas), Some(0));
        assert_eq!(apuntada(al(0.09), &cosas), Some(1));
        assert_eq!(apuntada(al(0.6), &cosas), None);
        let m = Mirada::hacia((0.0, 1.0, 0.0), (1.0, 1.0, -1.0));
        assert!((m.giro - std::f32::consts::FRAC_PI_4).abs() < 1e-5 && m.alza.abs() < 1e-5);
    }

    #[test]
    fn el_coste_se_sabe_antes_y_cuenta_lo_que_la_historia_encadena() {
        let c = capsula();
        let mut p = partida();
        // La abertura no cobra nada ella sola: lo cobra ver al del lindero.
        assert_eq!(c.coste(&p, "miro_la_abertura"), 22);
        assert_eq!(c.coste(&p, "guerrero_bajo_el_asiento"), 0);
        let antes = c.dias_abajo(&p);
        p.explorar("miro_la_abertura");
        assert_eq!(c.dias_abajo(&p) - antes, 22);
    }

    #[test]
    fn los_mensajes_solo_encajan_en_orden_y_fallar_no_cuesta() {
        let c = capsula();
        let mut p = partida();
        p.explorar("reviso_la_consola");
        p.explorar("mensajes_desordenados");
        assert!(c.hay_mensajes(&p));
        // De los que se ven, solo uno encaja, y no es el primero de la lista.
        let sueltos: Vec<&str> = c.sueltos(&p).iter().map(|m| m.id.as_str()).collect();
        assert_eq!(sueltos.len(), 3);
        assert_ne!(sueltos[0], "paquete_nudo_veinte");
        let antes = c.dias_abajo(&p);
        for id in sueltos.iter().filter(|i| **i != "paquete_nudo_veinte") {
            let Colocado::Falta(piensa) = c.colocar(&mut p, id) else {
                panic!("«{id}» no debía encajar");
            };
            assert!(!piensa.is_empty());
        }
        assert_eq!(c.dias_abajo(&p), antes);
        // Quien los coloca todos los lee todos, sin quedarse atascado.
        p.explorar("miro_la_abertura");
        for _ in 0..c.mensajes.len() {
            let id = c
                .sueltos(&p)
                .iter()
                .map(|m| m.id.clone())
                .find(|id| p.al_alcance().contains(&id.as_str()))
                .expect("siempre hay uno que encaja");
            assert!(matches!(c.colocar(&mut p, &id), Colocado::Encaja(_)));
        }
        assert!(c.sueltos(&p).is_empty());
        assert!(c.hilo(&p).iter().all(Option::is_some));
    }

    #[test]
    fn el_hilo_ensena_los_huecos() {
        let c = capsula();
        let mut p = partida();
        p.explorar("reviso_la_consola");
        p.explorar("mensajes_desordenados");
        assert!(c.hilo(&p).is_empty());
        for id in [
            "paquete_nudo_veinte",
            "paquete_clara_nudos",
            "paquete_noa_camina",
        ] {
            c.colocar(&mut p, id);
        }
        let hilo: Vec<Option<&str>> = c
            .hilo(&p)
            .iter()
            .map(|m| m.map(|m| m.id.as_str()))
            .collect();
        assert_eq!(
            hilo,
            [
                Some("paquete_nudo_veinte"),
                Some("paquete_clara_nudos"),
                None,
                Some("paquete_noa_camina")
            ]
        );
    }

    #[test]
    fn en_cada_vez_respira_una_luz_y_solo_una() {
        for v in capsula().veces {
            let respiran = v.luces.iter().filter(|l| l.brilla == Brilla::Respira);
            assert_eq!(respiran.count(), 1);
        }
        // Respirar es subir y bajar a compás: a cada vuelta, lo mismo.
        let r = |t| Brilla::Respira.cuanto(t, 0);
        assert!((r(0.7) - r(0.7 + RESPIRO_S)).abs() < 1e-3);
        assert!(r(RESPIRO_S / 2.0) > 0.95 && r(0.0) < 0.2);
        assert_eq!(Brilla::Fija.cuanto(0.0, 1), Brilla::Fija.cuanto(9.0, 1));
        let saltos: Vec<f32> = (0..40)
            .map(|i| Brilla::Salta.cuanto(i as f32 * 0.34, 2))
            .collect();
        assert!(saltos.contains(&0.95) && saltos.contains(&0.25));
    }

    #[test]
    fn la_cria_no_se_borra_por_perderla_un_momento() {
        let mut lleva = 0.0;
        for _ in 0..20 {
            lleva = seguir(lleva, true, 0.1);
        }
        lleva = seguir(lleva, false, 0.1);
        assert!(lleva > 1.9);
        assert_eq!(seguir(0.0, false, 1.0), 0.0);
        // Y corre a un paso que se puede seguir con los ojos.
        for i in 0..400 {
            let t = i as f32 * 0.1;
            let ojo = capsula().ojo;
            let a = Mirada::hacia(ojo, por_donde_corre(t));
            let b = Mirada::hacia(ojo, por_donde_corre(t + 0.1));
            assert!(a.aparta(b).to_degrees() < 0.6, "a los {t} s");
            assert!(a.giro.abs().to_degrees() < 24.0, "se sale de la portilla");
        }
    }

    #[test]
    fn la_lupa_se_acerca_si_se_tapa_cuando_pasa_por_encima() {
        let mut l = Lupa::default();
        let mut toques = 0;
        while !l.lista() && toques < 50 {
            l.pasa(0.05);
            if l.encima() {
                assert!(l.tapar());
                toques += 1;
            }
        }
        assert_eq!(toques, ACIERTOS_DE_LA_LUPA);
        // Tapar a destiempo no la pierde nunca del todo.
        let mut l = Lupa::default();
        for i in 0..2000 {
            l.pasa(0.05);
            if i % 7 == 0 && !l.encima() {
                assert!(!l.tapar());
            }
            assert!(l.donde().abs() <= 1.5);
        }
        assert_eq!(l.aciertos, 0);
        assert!((0..200).any(|_| {
            l.pasa(0.05);
            l.encima()
        }));
    }

    #[test]
    fn la_serie_se_pone_por_grupos_y_un_error_solo_borra_el_suyo() {
        let serie = serie_de("mostro_uno_dos_tres");
        let mut s = Serie::default();
        let grupo = |s: &mut Serie, n: u32| {
            for _ in 0..n {
                s.tocar();
                assert_eq!(s.pasa(0.3, serie), None);
            }
            s.pasa(PAUSA_S, serie)
        };
        assert_eq!(grupo(&mut s, 1), Some(Toque::Grupo));
        assert_eq!(grupo(&mut s, 4), Some(Toque::NoEra(4)));
        assert_eq!(s.puestos, [1]);
        assert_eq!(grupo(&mut s, 2), Some(Toque::Grupo));
        assert_eq!(grupo(&mut s, 3), Some(Toque::Completa));
        assert_eq!(s.pasa(5.0, serie), None, "callar no cuenta como grupo");
    }

    #[test]
    fn la_respuesta_son_tres_y_tres() {
        let mut destellos = 0;
        let mut alta = false;
        let mut t = 0.0;
        while t < RESPUESTA_S {
            let si = respuesta(t) > 0.5;
            destellos += u32::from(si && !alta);
            alta = si;
            t += 0.02;
        }
        assert_eq!(destellos, 6);
        assert_eq!(respuesta(RESPUESTA_S), 0.0);
        assert_eq!(segundos_esperados(0.0), 0);
        assert_eq!(segundos_esperados(QUIETUD_S), 4);
    }

    #[test]
    fn el_tiempo_se_dice_en_palabras() {
        assert_eq!(cuanto(1), "un día");
        assert_eq!(cuanto(22), "veintidós días");
        assert_eq!(cuanto(55), "cincuenta y cinco días");
        assert_eq!(cuanto(110), "cuatro meses");
        assert_eq!(cuanto(365), "un año");
        assert_eq!(cuanto(700), "un año y once meses");
        assert_eq!(cuanto(760), "dos años y un mes");
    }

    /// Siguiendo solo lo que dice el papel se llega al cuaderno, y de ahí al
    /// siguiente círculo; nunca se queda mudo por el camino.
    #[test]
    fn siguiendo_solo_el_paso_que_se_ensena_se_acaba_el_circulo() {
        let c = capsula();
        let mut p = partida();
        for a in &c.pasos {
            // Cada cosa pide su propia quietud: lo que pasa la gasta.
            p.mundo.quieto_segundos = QUIETUD_S;
            if a.id == "siguio_enviando_senales" {
                assert!(c.paso(&p).is_none(), "antes hay que atar los cabos");
                p.atar("era_yo", "tres_y_tres");
                p.atar("tres_y_tres", "tres_veces");
            }
            assert_eq!(c.paso(&p), Some(a.hacer.as_str()));
            let de_ella = c.veces.iter().any(|v| v.accion == a.id);
            p.mover_a(Some(if de_ella { "sala" } else { "capsula" }));
            p.explorar(&a.id);
            assert!(hizo(&p, &a.id), "«{}»", a.id);
            p.mover_a(Some("capsula"));
        }
        assert!(p.abrio_el_siguiente());
    }

    /// El círculo entero, de la cápsula al siguiente, por estas reglas.
    #[test]
    fn el_circulo_se_juega_entero_mirando() {
        let c = capsula();
        let mut p = partida();
        assert!(hizo(&p, "doce_segundos"));
        let cosa = |id: &str| c.cosas.iter().find(|c| c.id == id).unwrap();
        let mirar = |p: &mut Partida, id: &str| {
            let a = c
                .accion(p, cosa(id))
                .unwrap_or_else(|| panic!("nada en «{id}»"));
            p.explorar(&a.id);
        };
        mirar(&mut p, "abertura");
        mirar(&mut p, "consola");
        p.explorar(&c.cria.accion);
        assert!(hizo(&p, "la_cria_senala"));
        mirar(&mut p, "consola");
        assert!(c.vez(&p).is_none());
        mirar(&mut p, "pantalla");
        p.mover_a(Some("sala"));
        assert!(hizo(&p, "sala_reflejo"));
        for _ in 0..3 {
            p.mundo.quieto_segundos = QUIETUD_S;
            let v = c.vez(&p).unwrap().accion.clone();
            p.explorar(&v);
            assert!(hizo(&p, &v), "«{v}»");
        }
        assert!(c.vez(&p).is_none());
        p.mover_a(Some("capsula"));
        mirar(&mut p, "baliza");
        assert!(hizo(&p, "me_vio"));
        mirar(&mut p, "matriz");
        mirar(&mut p, "matriz");
        assert_eq!(
            c.accion(&p, cosa("matriz")).unwrap().id,
            "repitio_antes_de_tiempo"
        );
        p.mundo.quieto_segundos = QUIETUD_S;
        p.explorar("tres_destellos");
        assert!(hizo(&p, "algo_decidio_contestar"));
        // La matriz calla hasta que se atan los cabos en el cuaderno.
        assert!(c.accion(&p, cosa("matriz")).is_none());
        p.atar("era_yo", "tres_y_tres");
        p.atar("tres_y_tres", "tres_veces");
        mirar(&mut p, "matriz");
        assert!(p.abrio_el_siguiente());
    }
}
