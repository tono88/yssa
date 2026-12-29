//! Los ratos de «Lo que prometí»: nueve cosas cortas, cada una de alguien.
//!
//! Ninguna se pierde. Equivocarse se nota, y quien se equivoca mucho lo
//! tiene más fácil a la siguiente. Aquí solo hay reglas: qué se oye, qué
//! se ve y qué se dice lo pone quien las dibuja.
//!
//! - Pañal (Noa): paso a paso, y sin prisa cuando se quiere ir.
//! - Ollas (Orla): tres a la vez, y cada una se remueve dos veces.
//! - Mecer (Clara y Noa): tres golpes y un silencio. El silencio cuenta.
//! - Vigilante (Ari): se inventa entero, menos los ojos, que son cosa suya.
//! - Tazas (Emil): contarlas todas sin contar ninguna dos veces.
//! - Bomba (Mara): encontrar la aguja que no va con las demás.
//! - Papeles (Ilse): ponerlos por su año sin leerlos.
//! - Pared (Joel): mirar por dónde sube él y subir igual.
//! - Silla (Edda): calzar la que siempre sobra.

use serde::Deserialize;

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq, Hash)]
pub enum Rato {
    Panal,
    Ollas,
    Mecer,
    Vigilante,
    Tazas,
    Bomba,
    Papeles,
    Pared,
    Silla,
}

impl Rato {
    pub const TODOS: [Rato; 9] = [
        Rato::Panal,
        Rato::Ollas,
        Rato::Mecer,
        Rato::Vigilante,
        Rato::Tazas,
        Rato::Bomba,
        Rato::Papeles,
        Rato::Pared,
        Rato::Silla,
    ];
}

/// Lo que se pulsa.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tecla {
    Izquierda,
    Derecha,
    Arriba,
    Abajo,
    Hacer,
}

/// Lo que pasa y conviene que se oiga o se vea.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Eco {
    /// Se mueve algo.
    Paso,
    Bien,
    Mal,
    /// Un golpe del compás.
    Pulso,
    /// Algo cambia: otra vuelta, otra parte.
    Cambia,
}

/// Un rato en marcha.
#[derive(Debug, Clone)]
pub enum Jugada {
    Panal(Panal),
    Ollas(Ollas),
    Mecer(Mecer),
    Vigilante(Vigilante),
    Tazas(Tazas),
    Bomba(Bomba),
    Papeles(Papeles),
    Pared(Pared),
    Silla(Silla),
}

impl Jugada {
    pub fn nueva(rato: Rato, semilla: u32) -> Jugada {
        match rato {
            Rato::Panal => Jugada::Panal(Panal::default()),
            Rato::Ollas => Jugada::Ollas(Ollas::default()),
            Rato::Mecer => Jugada::Mecer(Mecer::default()),
            Rato::Vigilante => Jugada::Vigilante(Vigilante::default()),
            Rato::Tazas => Jugada::Tazas(Tazas::nueva()),
            Rato::Bomba => Jugada::Bomba(Bomba::nueva(semilla)),
            Rato::Papeles => Jugada::Papeles(Papeles::default()),
            Rato::Pared => Jugada::Pared(Pared::nueva(semilla)),
            Rato::Silla => Jugada::Silla(Silla::default()),
        }
    }

    pub fn tecla(&mut self, t: Tecla) -> Option<Eco> {
        match self {
            Jugada::Panal(j) => j.tecla(t),
            Jugada::Ollas(j) => j.tecla(t),
            Jugada::Mecer(j) => j.tecla(t),
            Jugada::Vigilante(j) => j.tecla(t),
            Jugada::Tazas(j) => j.tecla(t),
            Jugada::Bomba(j) => j.tecla(t),
            Jugada::Papeles(j) => j.tecla(t),
            Jugada::Pared(j) => j.tecla(t),
            Jugada::Silla(j) => j.tecla(t),
        }
    }

    /// Pasa `dt`. `hacia` es la dirección que se mantiene pulsada, con la
    /// vertical hacia arriba.
    pub fn avanzar(&mut self, dt: f32, hacia: (f32, f32)) -> Option<Eco> {
        match self {
            Jugada::Panal(j) => j.avanzar(dt),
            Jugada::Ollas(j) => j.avanzar(dt),
            Jugada::Mecer(j) => j.avanzar(dt),
            Jugada::Vigilante(j) => j.avanzar(dt),
            Jugada::Tazas(j) => {
                j.mover(dt, hacia);
                None
            }
            Jugada::Bomba(j) => {
                j.t += dt;
                None
            }
            Jugada::Pared(j) => j.avanzar(dt),
            Jugada::Silla(j) => {
                j.t += dt;
                None
            }
            Jugada::Papeles(_) => None,
        }
    }

    pub fn acabada(&self) -> bool {
        match self {
            Jugada::Panal(j) => j.paso >= PASOS_DEL_PANAL.len(),
            Jugada::Ollas(j) => j.hechas >= 1.0,
            Jugada::Mecer(j) => j.calma >= 1.0,
            Jugada::Vigilante(j) => j.acabado(),
            Jugada::Tazas(j) => j.contadas() == j.cosas.iter().filter(|c| c.taza).count(),
            Jugada::Bomba(j) => j.vuelta >= VUELTAS_DE_LA_BOMBA,
            Jugada::Papeles(j) => !j.cogido && j.en_orden(),
            Jugada::Pared(j) => j.vuelta >= TRAMOS_DE_PARED.len(),
            Jugada::Silla(j) => j.firme,
        }
    }

    /// Cuánto lleva hecho, de 0 a 1.
    pub fn va(&self) -> f32 {
        let de = |a: usize, b: usize| a as f32 / b as f32;
        match self {
            Jugada::Panal(j) => de(j.paso, PASOS_DEL_PANAL.len()),
            Jugada::Ollas(j) => j.hechas.min(1.0),
            Jugada::Mecer(j) => j.calma.clamp(0.0, 1.0),
            Jugada::Vigilante(j) => j.ojos() as f32 / 6.0,
            Jugada::Tazas(j) => de(j.contadas(), j.cosas.iter().filter(|c| c.taza).count()),
            Jugada::Bomba(j) => de(j.vuelta, VUELTAS_DE_LA_BOMBA),
            Jugada::Papeles(j) => de(j.en_su_sitio(), HOJAS),
            Jugada::Pared(j) => de(j.vuelta, TRAMOS_DE_PARED.len()),
            Jugada::Silla(j) => f32::from(u8::from(j.firme)),
        }
    }
}

/// El siguiente de una serie que siempre sale igual para la misma semilla.
fn azar(semilla: &mut u32) -> u32 {
    *semilla = semilla.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    *semilla >> 16
}

/// Pasa al de al lado, si lo hay. Devuelve dónde estaba.
fn mover(i: &mut usize, t: Tecla, cuantos: usize) -> usize {
    let antes = *i;
    *i = match t {
        Tecla::Izquierda => i.saturating_sub(1),
        Tecla::Derecha => (*i + 1).min(cuantos - 1),
        _ => *i,
    };
    antes
}

// --- Orla ---------------------------------------------------------------------

/// Lo que tardan en hacerse las tres si nadie las descuida.
const SE_HACEN_S: f32 = 24.0;
/// Una olla que nadie remueve en este rato deja de hacerse.
const SIN_REMOVER_S: f32 = 6.0;

#[derive(Debug, Clone)]
pub struct Ollas {
    /// Lo cerca que está cada una de subirse, de 0 a 1.
    pub calor: [f32; 3],
    pub cual: usize,
    /// A esta le falta la segunda vuelta de cuchara.
    pub media: bool,
    pub hechas: f32,
    pub subidas: u32,
    desde_que_removio: f32,
}

impl Default for Ollas {
    fn default() -> Self {
        Ollas {
            calor: [0.35, 0.55, 0.2],
            cual: 1,
            media: false,
            hechas: 0.0,
            subidas: 0,
            desde_que_removio: 0.0,
        }
    }
}

impl Ollas {
    fn tecla(&mut self, t: Tecla) -> Option<Eco> {
        if t != Tecla::Hacer {
            let antes = mover(&mut self.cual, t, 3);
            // Quien se va a media vuelta tiene que empezarla otra vez.
            self.media &= antes == self.cual;
            return (antes != self.cual).then_some(Eco::Paso);
        }
        self.media = !self.media;
        if self.media {
            return Some(Eco::Paso);
        }
        let c = &mut self.calor[self.cual];
        *c = (*c - 0.6).max(0.08);
        self.desde_que_removio = 0.0;
        Some(Eco::Bien)
    }

    fn avanzar(&mut self, dt: f32) -> Option<Eco> {
        const SUBE: [f32; 3] = [0.085, 0.125, 0.065];
        // Con cada una que se sube, Orla baja un poco el fuego.
        let fuego = 0.88_f32.powi(self.subidas.min(5) as i32);
        self.desde_que_removio += dt;
        if self.desde_que_removio < SIN_REMOVER_S {
            self.hechas += dt / SE_HACEN_S;
        }
        let mut eco = None;
        for (c, sube) in self.calor.iter_mut().zip(SUBE) {
            *c += sube * fuego * dt;
            if *c >= 1.0 {
                *c = 0.5;
                self.subidas += 1;
                eco = Some(Eco::Mal);
            }
        }
        eco
    }
}

// --- Noa, por la mañana -------------------------------------------------------

/// Lo que hay que hacer, en orden.
pub const PASOS_DEL_PANAL: [Tecla; 8] = [
    Tecla::Abajo,
    Tecla::Arriba,
    Tecla::Izquierda,
    Tecla::Derecha,
    Tecla::Abajo,
    Tecla::Izquierda,
    Tecla::Derecha,
    Tecla::Arriba,
];
/// Antes de qué pasos se gira para irse.
const SE_VA_ANTES_DE: [usize; 3] = [2, 5, 7];
/// Lo que tarda en decidir si una cara le hace gracia.
pub const SE_LO_PIENSA_S: f32 = 1.3;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Noa {
    /// Se deja.
    Tranquila,
    /// Se está dando la vuelta.
    SeVa,
    /// Mira la cara que se le ha puesto. Lo que lleva mirándola.
    SeLoPiensa(f32),
}

/// Cambiarla paso a paso. Cuando se quiere ir no vale sujetarla: se le hace
/// una cara y se espera a que se ría, que es cosa suya y tarda.
#[derive(Debug, Clone)]
pub struct Panal {
    pub paso: usize,
    pub noa: Noa,
    /// Lo que hace que se rio por última vez.
    pub risa: f32,
    /// Las veces que ya se ha girado.
    giros: usize,
}

impl Default for Panal {
    fn default() -> Self {
        Panal {
            paso: 0,
            noa: Noa::Tranquila,
            risa: 99.0,
            giros: 0,
        }
    }
}

impl Panal {
    fn tecla(&mut self, t: Tecla) -> Option<Eco> {
        let toca = *PASOS_DEL_PANAL.get(self.paso)?;
        match (self.noa, t) {
            (Noa::Tranquila, Tecla::Hacer) => {
                self.risa = 0.0;
                Some(Eco::Paso)
            }
            (Noa::Tranquila, t) if t == toca => {
                self.paso += 1;
                if SE_VA_ANTES_DE.get(self.giros) == Some(&self.paso) {
                    self.giros += 1;
                    self.noa = Noa::SeVa;
                }
                Some(Eco::Bien)
            }
            // Con prisa, vuelve a empezar a pensárselo.
            (Noa::SeVa | Noa::SeLoPiensa(_), Tecla::Hacer) => {
                self.noa = Noa::SeLoPiensa(0.0);
                Some(Eco::Paso)
            }
            _ => Some(Eco::Mal),
        }
    }

    fn avanzar(&mut self, dt: f32) -> Option<Eco> {
        self.risa += dt;
        let Noa::SeLoPiensa(lleva) = &mut self.noa else {
            return None;
        };
        *lleva += dt;
        if *lleva < SE_LO_PIENSA_S {
            return None;
        }
        self.noa = Noa::Tranquila;
        self.risa = 0.0;
        Some(Eco::Cambia)
    }
}

// --- Clara y Noa --------------------------------------------------------------

/// Lo que dura cada tiempo del compás.
pub const TIEMPO_S: f32 = 0.85;
/// Los golpes que hacen falta para que se duerma.
const GOLPES: f32 = 15.0;

/// Cuatro tiempos: tres golpes suaves y uno en que no se hace nada.
#[derive(Debug, Clone)]
pub struct Mecer {
    pub t: f32,
    pub calma: f32,
    /// El último tiempo en que ya se dio un golpe.
    dado: Option<u32>,
    ultimo: u32,
    /// Lo que queda por ver del último acierto o fallo.
    pub eco: Option<(bool, f32)>,
}

impl Default for Mecer {
    fn default() -> Self {
        Mecer {
            t: 0.0,
            calma: 0.0,
            dado: None,
            ultimo: u32::MAX,
            eco: None,
        }
    }
}

impl Mecer {
    /// En qué tiempo del compás se está, de 0 a 3, y cuánto lleva de él.
    pub fn tiempo(&self) -> (u32, f32) {
        let v = self.t / TIEMPO_S;
        (v as u32 % 4, v.fract())
    }

    fn tecla(&mut self, t: Tecla) -> Option<Eco> {
        if t != Tecla::Hacer {
            return None;
        }
        // A quien le cuesta se le espera un poco más.
        let holgura = if self.t > 40.0 { 0.42 } else { 0.3 };
        let v = self.t / TIEMPO_S;
        let cerca = v.round();
        let cual = cerca as u32;
        let bien = (v - cerca).abs() <= holgura && cual % 4 != 3 && self.dado != Some(cual);
        self.dado = Some(cual);
        self.eco = Some((bien, 0.5));
        if bien {
            self.calma += 1.0 / GOLPES;
            Some(Eco::Bien)
        } else {
            self.calma = (self.calma - 0.04).max(0.0);
            Some(Eco::Mal)
        }
    }

    fn avanzar(&mut self, dt: f32) -> Option<Eco> {
        self.t += dt;
        if let Some((_, queda)) = &mut self.eco {
            *queda -= dt;
            if *queda <= 0.0 {
                self.eco = None;
            }
        }
        let cual = (self.t / TIEMPO_S) as u32;
        let nuevo = cual != self.ultimo;
        self.ultimo = cual;
        (nuevo && cual % 4 != 3).then_some(Eco::Pulso)
    }
}

// --- Ari ----------------------------------------------------------------------

/// Cuántos hay de cada cosa: cuerpos, bocas, brazos y colores.
pub const PARTES: [usize; 4] = [3, 3, 3, 4];
/// Lo que tarda Ari en dibujar cada ojo.
const UN_OJO_S: f32 = 0.45;

#[derive(Debug, Clone, Default)]
pub struct Vigilante {
    pub partes: [usize; 4],
    pub fila: usize,
    /// Desde que se le da a Ari para que lo acabe.
    acaba: Option<f32>,
}

impl Vigilante {
    pub fn lo_acaba_ari(&self) -> bool {
        self.acaba.is_some()
    }

    /// Los ojos que ya tiene. Nadie los elige: siempre son seis.
    pub fn ojos(&self) -> usize {
        self.acaba.map_or(0, |t| (t / UN_OJO_S) as usize).min(6)
    }

    fn acabado(&self) -> bool {
        self.acaba.is_some_and(|t| t > UN_OJO_S * 6.0 + 1.4)
    }

    fn tecla(&mut self, t: Tecla) -> Option<Eco> {
        if self.acaba.is_some() {
            return None;
        }
        let hay = PARTES[self.fila];
        let parte = &mut self.partes[self.fila];
        match t {
            Tecla::Arriba => self.fila = (self.fila + PARTES.len() - 1) % PARTES.len(),
            Tecla::Abajo => self.fila = (self.fila + 1) % PARTES.len(),
            Tecla::Izquierda => *parte = (*parte + hay - 1) % hay,
            Tecla::Derecha => *parte = (*parte + 1) % hay,
            Tecla::Hacer => {
                self.acaba = Some(0.0);
                return Some(Eco::Cambia);
            }
        }
        Some(Eco::Paso)
    }

    fn avanzar(&mut self, dt: f32) -> Option<Eco> {
        let antes = self.ojos();
        *self.acaba.as_mut()? += dt;
        (self.ojos() > antes).then_some(Eco::Paso)
    }
}

// --- Emil ---------------------------------------------------------------------

/// La mesa mide esto; el origen está en el centro y la vertical sube.
pub const MESA: (f32, f32) = (1180.0, 520.0);
const ALCANCE: f32 = 62.0;
const PASO_DE_LA_MANO: f32 = 460.0;

/// Algo de la mesa de Emil. `cual` elige el dibujo dentro de los suyos.
#[derive(Debug, Clone, Copy)]
pub struct Cosa {
    pub p: (f32, f32),
    pub taza: bool,
    pub cual: usize,
    pub contada: bool,
}

#[derive(Debug, Clone)]
pub struct Tazas {
    pub cosas: Vec<Cosa>,
    pub mano: (f32, f32),
    /// La última que se contó dos veces, o que no era taza, y cuándo.
    pub otra_vez: bool,
}

impl Tazas {
    fn nueva() -> Tazas {
        // Dónde está cada cosa: tazas y lo que las tapa o se les parece.
        // La última no se ve hasta que faltan números.
        const TAZAS: [(f32, f32, usize); 10] = [
            (-470.0, 150.0, 0),
            (-330.0, -60.0, 1),
            (-505.0, -165.0, 2),
            (-170.0, 175.0, 1),
            (-90.0, -185.0, 0),
            (60.0, 40.0, 2),
            (205.0, 190.0, 0),
            (300.0, -140.0, 1),
            (140.0, -205.0, 2),
            (480.0, 60.0, 0),
        ];
        const OTRAS: [(f32, f32, usize); 6] = [
            (-385.0, 175.0, 0),
            (-230.0, -150.0, 1),
            (-40.0, 120.0, 2),
            (360.0, 60.0, 1),
            (425.0, -200.0, 0),
            (-440.0, -20.0, 2),
        ];
        let cosa = |taza| {
            move |(x, y, cual): &(f32, f32, usize)| Cosa {
                p: (*x, *y),
                taza,
                cual: *cual,
                contada: false,
            }
        };
        Tazas {
            cosas: OTRAS
                .iter()
                .map(cosa(false))
                .chain(TAZAS.iter().map(cosa(true)))
                // La que lleva Emil en la mano.
                .chain([(EN_SU_MANO.0, EN_SU_MANO.1, 1)].iter().map(cosa(true)))
                .collect(),
            mano: (0.0, -60.0),
            otra_vez: false,
        }
    }

    pub fn contadas(&self) -> usize {
        self.cosas.iter().filter(|c| c.contada).count()
    }

    /// Ya no queda ninguna en la mesa: falta la que lleva Emil.
    pub fn falta_la_suya(&self) -> bool {
        let quedan = self.cosas.iter().filter(|c| c.taza && !c.contada);
        quedan.count() == 1 && self.cosas.last().is_some_and(|c| !c.contada)
    }

    /// Lo que la mano tiene más cerca.
    pub fn a_mano(&self) -> Option<usize> {
        let ultima = self.cosas.len() - 1;
        self.cosas
            .iter()
            .enumerate()
            .filter(|(i, c)| *i != ultima || c.contada || self.falta_la_suya())
            .map(|(i, c)| (i, (c.p.0 - self.mano.0).hypot(c.p.1 - self.mano.1)))
            .filter(|(_, d)| *d < ALCANCE)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }

    fn mover(&mut self, dt: f32, hacia: (f32, f32)) {
        let largo = hacia.0.hypot(hacia.1).max(1.0);
        let (mx, my) = (MESA.0 / 2.0, MESA.1 / 2.0);
        self.mano.0 = (self.mano.0 + hacia.0 / largo * PASO_DE_LA_MANO * dt).clamp(-mx, mx);
        self.mano.1 = (self.mano.1 + hacia.1 / largo * PASO_DE_LA_MANO * dt).clamp(-my, my);
    }

    fn tecla(&mut self, t: Tecla) -> Option<Eco> {
        if t != Tecla::Hacer {
            return None;
        }
        let i = self.a_mano()?;
        let c = &mut self.cosas[i];
        self.otra_vez = !c.taza || c.contada;
        if self.otra_vez {
            return Some(Eco::Mal);
        }
        c.contada = true;
        Some(if self.falta_la_suya() {
            Eco::Cambia
        } else {
            Eco::Bien
        })
    }
}

/// Dónde tiene Emil la suya.
pub const EN_SU_MANO: (f32, f32) = (560.0, 176.0);

// --- Mara ---------------------------------------------------------------------

pub const AGUJAS: usize = 5;
const VUELTAS_DE_LA_BOMBA: usize = 3;

#[derive(Debug, Clone)]
pub struct Bomba {
    pub t: f32,
    pub cual: usize,
    pub vuelta: usize,
    /// La que no va con las demás.
    mala: usize,
    fallos: u32,
    semilla: u32,
}

impl Bomba {
    fn nueva(semilla: u32) -> Bomba {
        let mut b = Bomba {
            t: 0.0,
            cual: AGUJAS / 2,
            vuelta: 0,
            mala: 0,
            fallos: 0,
            semilla,
        };
        b.otra();
        b
    }

    fn otra(&mut self) {
        // Nunca la misma dos veces seguidas.
        let salto = 1 + azar(&mut self.semilla) as usize % (AGUJAS - 1);
        self.mala = (self.mala + salto) % AGUJAS;
        self.fallos = 0;
    }

    /// Por dónde va cada aguja, de -1 a 1.
    pub fn aguja(&self, i: usize) -> f32 {
        // Cada vez se aparta menos del compás de las otras; y a quien no la
        // encuentra se le nota más.
        let tarde = [1.7, 1.05, 0.72][self.vuelta.min(2)] + 0.22 * self.fallos.min(5) as f32;
        let fase = if i == self.mala { tarde } else { 0.0 };
        let v = (self.t * 2.4 - fase).sin();
        // Un golpe de bomba, no un péndulo: sube deprisa y baja despacio.
        v + 0.22 * (2.0 * (self.t * 2.4 - fase)).sin()
    }

    fn tecla(&mut self, t: Tecla) -> Option<Eco> {
        if t != Tecla::Hacer {
            let antes = mover(&mut self.cual, t, AGUJAS);
            return (antes != self.cual).then_some(Eco::Paso);
        }
        if self.cual != self.mala {
            self.fallos += 1;
            return Some(Eco::Mal);
        }
        self.vuelta += 1;
        if self.vuelta < VUELTAS_DE_LA_BOMBA {
            self.otra();
        }
        Some(Eco::Bien)
    }
}

// --- Ilse ---------------------------------------------------------------------

pub const HOJAS: usize = 6;
/// La que no trae año: solo se sabe lo vieja que es por lo amarilla.
pub const SIN_ANIO: usize = 2;

/// Seis papeles, por número de más viejo a más nuevo.
#[derive(Debug, Clone)]
pub struct Papeles {
    pub orden: [usize; HOJAS],
    pub cual: usize,
    pub cogido: bool,
}

impl Default for Papeles {
    fn default() -> Self {
        Papeles {
            orden: [3, 0, 5, 2, 4, 1],
            cual: 0,
            cogido: false,
        }
    }
}

impl Papeles {
    pub fn en_orden(&self) -> bool {
        self.en_su_sitio() == HOJAS
    }

    pub fn en_su_sitio(&self) -> usize {
        let sitios = self.orden.iter().enumerate();
        sitios.filter(|(i, h)| i == *h).count()
    }

    fn tecla(&mut self, t: Tecla) -> Option<Eco> {
        if t == Tecla::Hacer {
            self.cogido = !self.cogido;
            return Some(if self.cogido || !self.en_orden() {
                Eco::Paso
            } else {
                Eco::Bien
            });
        }
        let antes = mover(&mut self.cual, t, HOJAS);
        if self.cogido {
            self.orden.swap(antes, self.cual);
        }
        (antes != self.cual).then_some(Eco::Paso)
    }
}

// --- Joel ---------------------------------------------------------------------

/// Cuántos agarres tiene cada tramo.
const TRAMOS_DE_PARED: [usize; 3] = [3, 4, 5];
/// Lo que tarda Joel en pasar de uno a otro.
const UN_AGARRE_S: f32 = 0.75;
/// Tantas caídas y se vuelve a ver cuál toca.
const YA_SE_AYUDA: u32 = 2;

#[derive(Debug, Clone)]
pub struct Pared {
    pub vuelta: usize,
    /// Por dónde se sube: cada paso, a la izquierda, recto o a la derecha.
    ruta: Vec<Tecla>,
    /// Por cuál va Joel mientras enseña; `None`, sube el narrador.
    ensena: Option<f32>,
    pub va: usize,
    pub fallos: u32,
    semilla: u32,
}

impl Pared {
    fn nueva(semilla: u32) -> Pared {
        let mut p = Pared {
            vuelta: 0,
            ruta: Vec::new(),
            ensena: None,
            va: 0,
            fallos: 0,
            semilla,
        };
        p.otro_tramo();
        p
    }

    fn otro_tramo(&mut self) {
        self.ruta.clear();
        let mut columna = 0_i32;
        for _ in 0..TRAMOS_DE_PARED[self.vuelta.min(TRAMOS_DE_PARED.len() - 1)] {
            let mut t = [Tecla::Izquierda, Tecla::Arriba, Tecla::Derecha]
                [azar(&mut self.semilla) as usize % 3];
            if columna + lado(t) > 2 || columna + lado(t) < -2 {
                t = Tecla::Arriba;
            }
            // Todo recto no hay quien no lo sepa.
            if self.ruta.ends_with(&[Tecla::Arriba]) && t == Tecla::Arriba {
                t = if columna > 0 {
                    Tecla::Izquierda
                } else {
                    Tecla::Derecha
                };
            }
            columna += lado(t);
            self.ruta.push(t);
        }
        self.a_mirar();
    }

    fn a_mirar(&mut self) {
        self.va = 0;
        self.ensena = Some(0.0);
    }

    pub fn alto(&self) -> usize {
        self.ruta.len()
    }

    /// En qué columna, de -2 a 2, cae el agarre de esa altura (0 es el suelo).
    pub fn columna(&self, altura: usize) -> i32 {
        self.ruta[..altura].iter().map(|t| lado(*t)).sum()
    }

    /// Hasta qué altura ha subido Joel, si está enseñando.
    pub fn joel(&self) -> Option<usize> {
        self.ensena
            .map(|t| ((t / UN_AGARRE_S) as usize).min(self.ruta.len()))
    }

    /// El agarre que toca, para quien ya se ha soltado varias veces.
    pub fn ayuda(&self) -> Option<usize> {
        (self.ensena.is_none() && self.fallos >= YA_SE_AYUDA).then_some(self.va + 1)
    }

    fn tecla(&mut self, t: Tecla) -> Option<Eco> {
        // Lo recto se sube igual con arriba que con la de hacer.
        let t = match t {
            Tecla::Hacer => Tecla::Arriba,
            Tecla::Abajo => return None,
            t => t,
        };
        if self.ensena.is_some() {
            return None;
        }
        if self.ruta[self.va] != t {
            self.fallos += 1;
            self.a_mirar();
            return Some(Eco::Mal);
        }
        self.va += 1;
        if self.va < self.ruta.len() {
            return Some(Eco::Paso);
        }
        self.vuelta += 1;
        if self.vuelta < TRAMOS_DE_PARED.len() {
            self.fallos = 0;
            self.otro_tramo();
        }
        Some(Eco::Bien)
    }

    fn avanzar(&mut self, dt: f32) -> Option<Eco> {
        let antes = self.joel()?;
        let t = self.ensena.as_mut()?;
        *t += dt;
        if *t > UN_AGARRE_S * (self.ruta.len() as f32 + 1.4) {
            self.ensena = None;
            return Some(Eco::Cambia);
        }
        (self.joel()? > antes).then_some(Eco::Pulso)
    }
}

fn lado(t: Tecla) -> i32 {
    match t {
        Tecla::Izquierda => -1,
        Tecla::Derecha => 1,
        _ => 0,
    }
}

// --- Edda ---------------------------------------------------------------------

/// Lo que cabe debajo de una pata.
const PLIEGUES: u32 = 4;

#[derive(Debug, Clone)]
pub struct Silla {
    /// Lo que a cada pata le falta para llegar al suelo, en pliegues de papel.
    pub falta: [u32; 4],
    pub puesto: [u32; 4],
    pub cual: usize,
    /// Alguien se sentó y no se movió.
    pub firme: bool,
    pub t: f32,
}

impl Default for Silla {
    fn default() -> Self {
        Silla {
            falta: [2, 0, 3, 1],
            puesto: [0; 4],
            cual: 0,
            firme: false,
            t: 0.0,
        }
    }
}

impl Silla {
    /// El aire que queda bajo una pata, con las otras en el suelo: la más
    /// larga siempre toca.
    pub fn aire(&self, i: usize) -> i32 {
        let hueco = |i: usize| self.falta[i] as i32 - self.puesto[i] as i32;
        hueco(i) - (0..4).map(hueco).min().unwrap_or(0)
    }

    /// Lo que cojea: el aire de la peor pata.
    pub fn cojea(&self) -> i32 {
        (0..4).map(|i| self.aire(i)).max().unwrap_or(0)
    }

    fn tecla(&mut self, t: Tecla) -> Option<Eco> {
        let puesto = &mut self.puesto[self.cual];
        match t {
            Tecla::Izquierda | Tecla::Derecha => {
                let antes = mover(&mut self.cual, t, 4);
                (antes != self.cual).then_some(Eco::Paso)
            }
            Tecla::Arriba if *puesto < PLIEGUES => {
                *puesto += 1;
                Some(Eco::Paso)
            }
            Tecla::Abajo if *puesto > 0 => {
                *puesto -= 1;
                Some(Eco::Paso)
            }
            Tecla::Hacer => {
                self.firme = self.cojea() == 0;
                Some(if self.firme { Eco::Bien } else { Eco::Mal })
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 30.0;

    /// Juega como quien ha entendido el rato, y dice cuánto ha tardado.
    fn jugar(j: &mut Jugada) -> f32 {
        let mut t = 0.0;
        while !j.acabada() {
            assert!(t < 90.0, "no se acaba: {j:?}");
            let mut hacia = (0.0, 0.0);
            let tecla = match j {
                Jugada::Panal(p) => match p.noa {
                    Noa::Tranquila => Some(PASOS_DEL_PANAL[p.paso]),
                    Noa::SeVa => Some(Tecla::Hacer),
                    Noa::SeLoPiensa(_) => None,
                },
                Jugada::Ollas(o) => {
                    let peor = (0..3)
                        .max_by(|a, b| o.calor[*a].total_cmp(&o.calor[*b]))
                        .unwrap();
                    (o.calor[peor] > 0.6).then(|| ir(o.cual, peor))
                }
                Jugada::Mecer(m) => {
                    let (cual, lleva) = m.tiempo();
                    (cual < 3 && lleva < DT / TIEMPO_S).then_some(Tecla::Hacer)
                }
                Jugada::Vigilante(_) | Jugada::Papeles(_) if t < DT => None,
                Jugada::Vigilante(_) => Some(Tecla::Hacer),
                Jugada::Tazas(m) => {
                    let ultima = m.cosas.len() - 1;
                    let i = (0..=ultima)
                        .find(|i| m.cosas[*i].taza && !m.cosas[*i].contada)
                        .unwrap();
                    let (p, q) = (m.cosas[i].p, m.mano);
                    let falta = (p.0 - q.0, p.1 - q.1);
                    if falta.0.hypot(falta.1) > 12.0 {
                        hacia = falta;
                    }
                    (m.a_mano() == Some(i)).then_some(Tecla::Hacer)
                }
                Jugada::Bomba(b) => Some(ir(b.cual, b.mala)),
                Jugada::Papeles(p) => Some(ordenar(p)),
                Jugada::Pared(p) => p.ensena.is_none().then(|| p.ruta[p.va]),
                Jugada::Silla(s) => Some(match (0..4).find(|i| s.falta[*i] != s.puesto[*i]) {
                    Some(i) if i == s.cual => Tecla::Arriba,
                    Some(i) => ir(s.cual, i),
                    None => Tecla::Hacer,
                }),
            };
            if let Some(k) = tecla {
                j.tecla(k);
            }
            j.avanzar(DT, hacia);
            t += DT;
        }
        t
    }

    fn ir(de: usize, a: usize) -> Tecla {
        match a.cmp(&de) {
            std::cmp::Ordering::Less => Tecla::Izquierda,
            std::cmp::Ordering::Equal => Tecla::Hacer,
            std::cmp::Ordering::Greater => Tecla::Derecha,
        }
    }

    /// Lleva a su sitio, de izquierda a derecha, el primero que no lo está.
    fn ordenar(p: &Papeles) -> Tecla {
        let sitio = (0..HOJAS).find(|i| p.orden[*i] != *i).unwrap_or(p.cual);
        if p.cogido {
            return ir(p.cual, sitio.min(p.cual));
        }
        let donde = p.orden.iter().position(|h| *h == sitio).unwrap();
        ir(p.cual, donde)
    }

    #[test]
    fn todos_los_ratos_se_acaban_en_menos_de_un_minuto() {
        for rato in Rato::TODOS {
            for semilla in 0..12 {
                let mut j = Jugada::nueva(rato, semilla);
                assert!(!j.acabada(), "{rato:?} empieza hecho");
                let t = jugar(&mut j);
                assert!(t < 60.0, "{rato:?}: {t}");
                assert!((j.va() - 1.0).abs() < 0.01, "{rato:?}: {}", j.va());
            }
        }
    }

    #[test]
    fn quien_no_hace_nada_no_acaba_ninguno() {
        for rato in Rato::TODOS {
            let mut j = Jugada::nueva(rato, 1);
            for _ in 0..(60.0 / DT) as usize {
                j.avanzar(DT, (0.0, 0.0));
            }
            assert!(!j.acabada(), "{rato:?}");
        }
    }

    #[test]
    fn orla_remueve_dos_veces() {
        let mut o = Ollas::default();
        let antes = o.calor[1];
        o.tecla(Tecla::Hacer);
        assert_eq!(o.calor[1], antes);
        o.tecla(Tecla::Hacer);
        assert!(o.calor[1] < antes);
        // Una vuelta aquí y otra allá no es remover ninguna.
        let antes = o.calor;
        for t in [Tecla::Hacer, Tecla::Izquierda, Tecla::Hacer] {
            o.tecla(t);
        }
        assert_eq!(o.calor, antes);
    }

    #[test]
    fn a_noa_no_se_le_mete_prisa() {
        let mut p = Panal::default();
        assert_eq!(p.tecla(Tecla::Izquierda), Some(Eco::Mal), "va en orden");
        p.tecla(Tecla::Abajo);
        p.tecla(Tecla::Arriba);
        assert_eq!(p.noa, Noa::SeVa);
        assert_eq!(p.tecla(Tecla::Izquierda), Some(Eco::Mal), "no se deja");
        // Una cara tras otra no le da tiempo a reírse.
        for _ in 0..10 {
            p.tecla(Tecla::Hacer);
            assert_eq!(p.avanzar(SE_LO_PIENSA_S * 0.8), None);
        }
        assert_eq!(p.avanzar(SE_LO_PIENSA_S * 0.3), Some(Eco::Cambia));
        assert_eq!(p.tecla(Tecla::Izquierda), Some(Eco::Bien));
    }

    #[test]
    fn en_el_silencio_no_se_mece() {
        let mut m = Mecer {
            t: TIEMPO_S * 3.0,
            ..Default::default()
        };
        assert_eq!(m.tecla(Tecla::Hacer), Some(Eco::Mal));
        m.t = TIEMPO_S * 5.0;
        assert_eq!(m.tecla(Tecla::Hacer), Some(Eco::Bien));
        // El mismo golpe no vale dos veces.
        assert_eq!(m.tecla(Tecla::Hacer), Some(Eco::Mal));
    }

    #[test]
    fn el_vigilante_acaba_siempre_con_seis_ojos() {
        let mut j = Jugada::nueva(Rato::Vigilante, 0);
        for t in [Tecla::Derecha, Tecla::Abajo, Tecla::Izquierda] {
            j.tecla(t);
        }
        jugar(&mut j);
        let Jugada::Vigilante(v) = j else {
            unreachable!()
        };
        assert_eq!((v.partes, v.ojos()), ([1, 2, 0, 0], 6));
    }

    #[test]
    fn la_taza_que_falta_la_lleva_emil() {
        let mut t = Tazas::nueva();
        t.mano = EN_SU_MANO;
        assert_eq!(t.a_mano(), None, "todavía no se cae en la cuenta");
        let ultima = t.cosas.len() - 1;
        for c in t.cosas[..ultima].iter_mut().filter(|c| c.taza) {
            c.contada = true;
        }
        assert!(t.falta_la_suya());
        assert_eq!(t.a_mano(), Some(ultima));
        assert_eq!(t.tecla(Tecla::Hacer), Some(Eco::Bien));
        assert_eq!(
            t.tecla(Tecla::Hacer),
            Some(Eco::Mal),
            "no se cuenta dos veces"
        );
    }

    #[test]
    fn a_quien_se_suelta_mucho_se_le_ensena_el_agarre() {
        let mut p = Pared::nueva(4);
        for _ in 0..YA_SE_AYUDA {
            p.ensena = None;
            assert_eq!(p.ayuda(), None);
            let otra = if p.ruta[0] == Tecla::Izquierda {
                Tecla::Derecha
            } else {
                Tecla::Izquierda
            };
            assert_eq!(p.tecla(otra), Some(Eco::Mal));
            assert!(p.joel().is_some(), "Joel lo enseña otra vez");
        }
        p.ensena = None;
        assert_eq!(p.ayuda(), Some(1));
    }

    #[test]
    fn la_silla_vale_tambien_si_se_calzan_todas_de_mas() {
        let mut s = Silla {
            puesto: [3, 1, 4, 2],
            ..Default::default()
        };
        assert_eq!(s.cojea(), 0);
        assert_eq!(s.tecla(Tecla::Hacer), Some(Eco::Bien));
        assert!(s.firme);
    }
}
