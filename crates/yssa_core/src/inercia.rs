//! La inercia: lo que de cada círculo no reconoce a quien no es de él.
//!
//! El narrador lleva encima otra hora. En cada círculo, menos en el suyo,
//! hay algo que por eso no lo ve: el polvo que brilla, la onda larga, los
//! suyos vistos deprisa, lo que pasa por encima de la mesa, los círculos sin
//! borde, la luz que vigila. No son enemigos y no se les hace nada: lo
//! empujan hacia fuera, como a cualquier cosa que no va a su paso. Un roce
//! se gana dejando que pasen cerca sin que lo arrastren, hasta que lo
//! reconocen; se pierde saliéndose del círculo, y eso solo cuesta tiempo.
//!
//! Las medidas son las del círculo del roce: el centro es (0, 0) y el borde
//! está a 1. Aquí no se dibuja nada (`inercia.rs` del juego) y todo sale
//! igual para la misma semilla. Los textos y cuándo toca cada roce están en
//! `assets/progresion/inercia.ron`.

use std::f32::consts::{PI, TAU};

use serde::Deserialize;

use crate::guion::Mundo;

pub type Punto = (f32, f32);

/// Cuántas veces se cruza el narrador con lo de cada círculo.
pub const VUELTAS: usize = 3;
/// Lo que ocupa el narrador.
pub const CUERPO: f32 = 0.05;
/// A partir de aquí el borde está cerca: se avisa.
pub const ORILLA: f32 = 0.78;

/// Entre estas dos distancias se va frenando el paso que va hacia fuera.
const FRENA_DESDE: f32 = 0.72;
const FRENA_DEL_TODO: f32 = 0.86;

const PASO: f32 = 0.82;
const PASO_QUIETO: f32 = 0.27;
/// Lo que tarda en coger y en soltar el paso (más, más seco).
const AGARRE: f32 = 6.5;
const AGARRE_EMPUJADO: f32 = 2.4;
const EMPUJE: f32 = 1.2;
/// Tras un empujón, lo que tarda en volver a ser dueño de su paso y lo que
/// tarda en poder recibir otro.
const ATURDE_S: f32 = 0.3;
const RESPIRO_S: f32 = 0.95;
/// Lo que se olvida con cada empujón.
const OLVIDA: f32 = 0.07;
/// Hasta dónde llega «pasar cerca».
const CERCA: f32 = 0.17;
/// La inercia que tira hacia fuera: al empezar, lo que crece por segundo y
/// lo más que llega a tirar.
const DERIVA: f32 = 0.03;
const DERIVA_CRECE: f32 = 0.0035;
const DERIVA_TOPE: f32 = 0.2;
/// Ningún roce dura más: a esta hora se queda fuera.
const DURA_COMO_MUCHO: f32 = 70.0;
/// El polvo va a donde el narrador estaba hace este rato.
pub const RETRASO_S: f32 = 0.9;
const PASO_DE_LA_ESTELA: f32 = 0.05;

/// Lo que en cada círculo no lo reconoce.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Elemento {
    /// Círculo 1. Va a donde el narrador estaba, no a donde está.
    Polvo,
    /// Círculo 2. Arrastra lo que se mueve; a lo quieto le pasa por encima.
    Onda,
    /// Círculo 3. Los suyos, tan deprisa que solo son una raya.
    Enjambre,
    /// Círculo 4. Enorme y sin prisa. Se pasa por los pliegues.
    Manga,
    /// Círculo 5. Crecen sin borde. Se pasa por donde están abiertos.
    Circulos,
    /// Círculo 6. Empuja a quien se escabulle; a quien se para, lo lee.
    Luz,
}

/// Dónde se despierta quien pierde.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Vuelve {
    /// En su cama, en su casa del Valle.
    Cama,
    /// En el asiento de la cápsula: allí no hay otra casa.
    Asiento,
    /// En el patio donde estuvo su casa.
    Patio,
}

/// Lo que se lee de lo de un círculo y cuándo aparece.
#[derive(Debug, Clone, Deserialize)]
pub struct Amenaza {
    pub circulo: u8,
    pub elemento: Elemento,
    pub nombre: String,
    /// Por qué no lo reconoce, en la voz del narrador.
    pub porque: String,
    /// Qué hay que hacer.
    pub como: String,
    /// Lo que se nota cuando se acerca.
    pub viene: String,
    /// Hechos del guion: con cada uno, toca otra vuelta.
    pub tras: Vec<String>,
    /// Lo que se lee al reconocerlo, una por vuelta.
    pub reconoce: Vec<String>,
    /// Lo que se lee al quedarse fuera.
    pub fuera: String,
    /// Dónde se despierta después.
    pub vuelve: Vuelve,
    /// Lo que cuesta quedarse fuera, en minutos del Valle.
    pub minutos: u32,
    /// Y dentro de la cápsula, en días de abajo.
    pub dias: i32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Inercia {
    pub amenazas: Vec<Amenaza>,
}

pub fn leer(texto: &str) -> Result<Inercia, ron::error::SpannedError> {
    ron::from_str(texto)
}

fn clave(circulo: u8) -> String {
    format!("in_{circulo}")
}

fn clave_de_fallos(circulo: u8) -> String {
    format!("in_f_{circulo}")
}

/// Cuántas veces lo ha reconocido ya lo de ese círculo.
pub fn veces(mundo: &Mundo, circulo: u8) -> usize {
    mundo
        .claves
        .get(&clave(circulo))
        .map_or(0, |n| (*n).max(0) as usize)
}

/// Cuántas veces seguidas se ha quedado fuera en la vuelta de ahora.
pub fn fallos(mundo: &Mundo, circulo: u8) -> usize {
    mundo
        .claves
        .get(&clave_de_fallos(circulo))
        .map_or(0, |n| (*n).max(0) as usize)
}

pub fn apuntar_reconocido(mundo: &mut Mundo, circulo: u8) {
    *mundo.claves.entry(clave(circulo)).or_insert(0) += 1;
    mundo.claves.remove(&clave_de_fallos(circulo));
}

pub fn apuntar_fuera(mundo: &mut Mundo, circulo: u8) {
    *mundo.claves.entry(clave_de_fallos(circulo)).or_insert(0) += 1;
}

impl Inercia {
    pub fn de(&self, circulo: u8) -> Option<&Amenaza> {
        self.amenazas.iter().find(|a| a.circulo == circulo)
    }

    /// La vuelta que toca ahora en ese círculo, si la historia ha llegado
    /// a ella. Cuentan los hechos que hayan pasado, en cualquier orden.
    pub fn toca(&self, circulo: u8, mundo: &Mundo) -> Option<(&Amenaza, usize)> {
        let a = self.de(circulo)?;
        let pasados = a.tras.iter().filter(|h| mundo.hechos.contains(*h)).count();
        let van = veces(mundo, circulo);
        (van < pasados.min(VUELTAS)).then_some((a, van))
    }
}

/// Lo que anda por el círculo del roce.
#[derive(Debug, Clone, PartialEq)]
pub enum Cuerpo {
    /// Un puñado de polvo que persigue la estela.
    Grano {
        p: Punto,
        v: Punto,
        r: f32,
        edad: f32,
    },
    /// Algo largo que cruza de lado a lado: avanza hacia `rumbo` y va por
    /// `s` (de -1,4 a 1,4). `huecos` son los sitios, a lo ancho, por donde
    /// se pasa; sin huecos, solo se pasa quieto.
    Frente {
        rumbo: f32,
        s: f32,
        vel: f32,
        grueso: f32,
        huecos: Vec<f32>,
        medio: f32,
        /// Ya le ha pasado por encima: no vuelve a contar.
        paso: bool,
    },
    /// Un golpe que se ve venir: cuando `falta` llega a cero, cae.
    Palmada { p: Punto, r: f32, falta: f32 },
    /// Una raya que cruza en un parpadeo; `falta` es lo que se la ve venir.
    Rafaga {
        rumbo: f32,
        lado: f32,
        falta: f32,
        queda: f32,
    },
    /// Un aro que crece desde el centro, abierto por dos sitios opuestos.
    Aro {
        r: f32,
        vel: f32,
        hueco: f32,
        medio: f32,
        giro: f32,
        paso: bool,
    },
    /// Una luz redonda que busca.
    Foco { p: Punto, r: f32, fase: Punto },
}

/// Lo que se ve venir una palmada y una ráfaga.
pub const AVISO_DE_PALMADA: f32 = 0.95;
const DURA_LA_PALMADA: f32 = 0.22;
pub const DURA_LA_RAFAGA: f32 = 0.24;
const ANCHO_DE_LA_RAFAGA: f32 = 0.06;
/// Lo que se puede andar dentro de la luz antes de que empuje.
const AGUANTA_LA_LUZ_S: f32 = 0.45;
const GRUESO_DEL_ARO: f32 = 0.035;

/// Lo que ocurrió en un instante del roce, para que se oiga y se vea.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Eco {
    /// Lo han empujado.
    Empujon,
    /// Algo ha pasado cerca sin tocarlo: lo reconocen un poco más.
    Cerca,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fin {
    Reconocido,
    Fuera,
}

/// Lo que quiere quien juega: hacia dónde (y hacia arriba) y si se queda
/// quieto.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Mando {
    pub hacia: Punto,
    pub quieto: bool,
}

/// Un roce en marcha.
#[derive(Debug, Clone)]
pub struct Roce {
    pub elemento: Elemento,
    vuelta: usize,
    /// De 0 (entero) a 1: cuánto afloja. Sube con cada vez que se ha
    /// quedado fuera y con la opción «suave».
    blando: f32,
    pub p: Punto,
    pub v: Punto,
    pub t: f32,
    /// Cuánto lo reconocen, de 0 a 1.
    pub reconocen: f32,
    pub cuerpos: Vec<Cuerpo>,
    pub fin: Option<Fin>,
    /// Lo que le queda de no poder recibir otro empujón.
    pub respiro: f32,
    aturdido: f32,
    quieto: bool,
    /// Lo que lleva moviéndose dentro de una luz.
    en_la_luz: f32,
    estela: Vec<Punto>,
    desde_la_estela: f32,
    /// Lo que falta para lo siguiente de cada clase.
    esperas: [f32; 2],
    salidos: u32,
    azar: u32,
}

fn largo(p: Punto) -> f32 {
    p.0.hypot(p.1)
}

fn unidad(p: Punto) -> Punto {
    let l = largo(p);
    if l < 1e-5 {
        (0.0, 0.0)
    } else {
        (p.0 / l, p.1 / l)
    }
}

fn hacia(angulo: f32) -> Punto {
    (angulo.cos(), angulo.sin())
}

fn escalar(a: Punto, b: Punto) -> f32 {
    a.0 * b.0 + a.1 * b.1
}

/// La diferencia entre dos ángulos, por el lado corto.
fn entre_angulos(a: f32, b: f32) -> f32 {
    ((a - b + PI).rem_euclid(TAU) - PI).abs()
}

/// Dónde está la luz que busca, según el rato que lleva.
fn sitio_de_la_luz(fase: Punto, t: f32, prisa: f32) -> Punto {
    let r = 0.36 + 0.26 * (t * 0.41 * prisa + fase.1).sin();
    let a = fase.0 + t * 0.62 * prisa * if fase.1 > PI { -1.0 } else { 1.0 };
    (r * a.cos(), r * a.sin())
}

impl Roce {
    pub fn nuevo(elemento: Elemento, vuelta: usize, blando: f32, semilla: u32) -> Roce {
        // En el centro, salvo donde del centro sale todo; y lejos de la luz,
        // que hay que ir a buscarla.
        let p = match elemento {
            Elemento::Circulos => (0.0, -0.3),
            Elemento::Luz => (0.0, -0.6),
            _ => (0.0, 0.0),
        };
        let mut r = Roce {
            elemento,
            vuelta: vuelta.min(VUELTAS - 1),
            blando: blando.clamp(0.0, 1.0),
            p,
            v: (0.0, 0.0),
            t: 0.0,
            reconocen: 0.0,
            cuerpos: Vec::new(),
            fin: None,
            respiro: 0.0,
            aturdido: 0.0,
            quieto: false,
            en_la_luz: 0.0,
            estela: vec![p; (RETRASO_S / PASO_DE_LA_ESTELA) as usize + 1],
            desde_la_estela: 0.0,
            esperas: [1.3, 2.8],
            salidos: 0,
            azar: semilla.wrapping_mul(2_654_435_761) | 1,
        };
        if elemento == Elemento::Luz {
            for i in 0..2 + r.vuelta {
                let fase = (TAU * i as f32 / (2 + r.vuelta) as f32, r.tira() * TAU);
                r.cuerpos.push(Cuerpo::Foco {
                    p: sitio_de_la_luz(fase, 0.0, r.prisa()),
                    r: 0.2,
                    fase,
                });
            }
        }
        r
    }

    /// Un número entre 0 y 1.
    fn tira(&mut self) -> f32 {
        self.azar ^= self.azar << 13;
        self.azar ^= self.azar >> 17;
        self.azar ^= self.azar << 5;
        (self.azar >> 8) as f32 / (1u32 << 24) as f32
    }

    /// Lo deprisa que va todo: más en cada vuelta, menos si se afloja.
    fn prisa(&self) -> f32 {
        (1.0 + 0.16 * self.vuelta as f32) * (1.0 - 0.35 * self.blando)
    }

    /// Dónde cree lo de este círculo que está el narrador.
    pub fn donde_lo_ven(&self) -> Punto {
        self.estela[0]
    }

    /// Si se ha quedado a su hora: lo pide y ya apenas se mueve.
    pub fn esta_quieto(&self) -> bool {
        self.quieto && largo(self.v) < PASO_QUIETO + 0.05
    }

    /// Lo cerca que está de salirse, de 0 a 1.
    pub fn en_la_orilla(&self) -> f32 {
        ((largo(self.p) - ORILLA) / (1.0 - ORILLA)).clamp(0.0, 1.0)
    }

    /// La inercia que tira hacia fuera.
    fn deriva(&self) -> f32 {
        (DERIVA + DERIVA_CRECE * self.t).min(DERIVA_TOPE) * (1.0 - 0.6 * self.blando)
    }

    /// Un instante. Los pasos largos los trocea quien llama.
    pub fn avanzar(&mut self, dt: f32, mando: Mando) -> Vec<Eco> {
        let mut ecos = Vec::new();
        if self.fin.is_some() || dt <= 0.0 {
            return ecos;
        }
        self.t += dt;
        self.respiro = (self.respiro - dt).max(0.0);
        self.aturdido = (self.aturdido - dt).max(0.0);
        self.quieto = mando.quieto;
        self.andar(dt, mando);
        self.dejar_estela(dt);
        self.sacar(dt);
        let mut cuerpos = std::mem::take(&mut self.cuerpos);
        cuerpos.retain_mut(|c| self.mover(c, dt, &mut ecos));
        // Lo que sacó `mover` (nada, hoy) y lo que sigue en danza.
        cuerpos.append(&mut self.cuerpos);
        self.cuerpos = cuerpos;
        if self.reconocen >= 1.0 {
            self.reconocen = 1.0;
            self.fin = Some(Fin::Reconocido);
        } else if largo(self.p) > 1.0 || self.t > DURA_COMO_MUCHO {
            self.fin = Some(Fin::Fuera);
        }
        ecos
    }

    fn andar(&mut self, dt: f32, mando: Mando) {
        let d = mando.hacia;
        let mut d = if largo(d) > 1.0 { unidad(d) } else { d };
        // Nadie se sale por su propio pie: cerca del borde, lo que en el paso
        // tira hacia fuera se apaga. De ahí solo sacan los empujones y la
        // inercia.
        let f = unidad(self.p);
        let hacia_fuera = escalar(d, f).max(0.0);
        let freno =
            ((largo(self.p) - FRENA_DESDE) / (FRENA_DEL_TODO - FRENA_DESDE)).clamp(0.0, 1.0);
        d.0 -= f.0 * hacia_fuera * freno;
        d.1 -= f.1 * hacia_fuera * freno;
        let paso = if mando.quieto { PASO_QUIETO } else { PASO };
        let agarre = if self.aturdido > 0.0 {
            AGARRE_EMPUJADO
        } else {
            AGARRE
        };
        let k = 1.0 - (-agarre * dt).exp();
        self.v.0 += (d.0 * paso - self.v.0) * k;
        self.v.1 += (d.1 * paso - self.v.1) * k;
        let deriva = self.deriva() * (largo(self.p) * 4.0).min(1.0);
        self.p.0 += (self.v.0 + f.0 * deriva) * dt;
        self.p.1 += (self.v.1 + f.1 * deriva) * dt;
    }

    fn dejar_estela(&mut self, dt: f32) {
        self.desde_la_estela += dt;
        while self.desde_la_estela >= PASO_DE_LA_ESTELA {
            self.desde_la_estela -= PASO_DE_LA_ESTELA;
            self.estela.remove(0);
            self.estela.push(self.p);
        }
    }

    fn empujar(&mut self, rumbo: Punto, ecos: &mut Vec<Eco>) {
        if self.respiro > 0.0 {
            return;
        }
        let f = unidad(self.p);
        let u = unidad((rumbo.0 + f.0 * 0.6, rumbo.1 + f.1 * 0.6));
        let mut fuerza = EMPUJE * (1.0 - 0.35 * self.blando);
        if self.elemento == Elemento::Circulos {
            // Ya empujan derecho hacia fuera: con menos basta.
            fuerza *= 0.8;
        }
        self.v = (u.0 * fuerza, u.1 * fuerza);
        self.respiro = RESPIRO_S;
        self.aturdido = ATURDE_S;
        self.reconocen = (self.reconocen - OLVIDA).max(0.0);
        ecos.push(Eco::Empujon);
    }

    fn reconocer(&mut self, cuanto: f32, ecos: &mut Vec<Eco>) {
        self.reconocen += cuanto * (1.0 + 0.4 * self.blando) / (1.0 + 0.2 * self.vuelta as f32);
        ecos.push(Eco::Cerca);
    }

    /// Si alguna onda estará encima del narrador antes de `segundos`.
    fn llega_una_onda(&self, segundos: f32) -> bool {
        self.cuerpos.iter().any(|c| match c {
            Cuerpo::Frente {
                rumbo,
                s,
                vel,
                grueso,
                ..
            } => {
                let falta = escalar(self.p, hacia(*rumbo)) - s;
                let margen = grueso + CUERPO + 0.12;
                falta > -margen && falta < vel * segundos + margen
            }
            _ => false,
        })
    }

    /// Lo que va entrando en el círculo.
    fn sacar(&mut self, dt: f32) {
        let prisa = self.prisa();
        for e in &mut self.esperas {
            *e -= dt;
        }
        let toca = [self.esperas[0] <= 0.0, self.esperas[1] <= 0.0];
        match self.elemento {
            Elemento::Polvo => {
                if toca[0] {
                    let a = self.tira() * TAU;
                    let r = 0.035 + 0.02 * self.tira();
                    let (x, y) = hacia(a);
                    self.cuerpos.push(Cuerpo::Grano {
                        p: (x * 1.12, y * 1.12),
                        v: (-x * 0.4, -y * 0.4),
                        r,
                        edad: 0.0,
                    });
                    self.esperas[0] = 0.85 / prisa;
                }
            }
            Elemento::Onda => {
                if toca[0] {
                    let rumbo = self.tira() * TAU;
                    self.cuerpos.push(Cuerpo::Frente {
                        rumbo,
                        s: -1.3,
                        vel: 0.62 * prisa,
                        grueso: 0.07,
                        huecos: Vec::new(),
                        medio: 0.0,
                        paso: false,
                    });
                    self.esperas[0] = 2.9 / prisa;
                }
                // Nunca cae una palmada donde toca estarse quieto.
                if toca[1] && !self.llega_una_onda(AVISO_DE_PALMADA + 0.35) {
                    self.cuerpos.push(Cuerpo::Palmada {
                        p: self.p,
                        r: 0.2,
                        falta: AVISO_DE_PALMADA,
                    });
                    self.esperas[1] = 1.45 / prisa;
                }
            }
            Elemento::Enjambre => {
                if toca[0] {
                    let rumbo = self.tira() * TAU;
                    let n = (-rumbo.sin(), rumbo.cos());
                    // Pasan por donde anda, no justo por encima.
                    let lado = escalar(self.p, n) + (self.tira() - 0.5) * 0.3;
                    self.cuerpos.push(Cuerpo::Rafaga {
                        rumbo,
                        lado,
                        falta: 0.85 / prisa,
                        queda: DURA_LA_RAFAGA,
                    });
                    self.salidos += 1;
                    // De tres en tres, y un respiro.
                    let pausa = if self.salidos.is_multiple_of(3) {
                        1.25
                    } else {
                        0.42
                    };
                    self.esperas[0] = pausa / prisa;
                }
            }
            Elemento::Manga => {
                if toca[0] {
                    let cuarto = (self.tira() * 4.0) as u32;
                    let rumbo = cuarto as f32 * TAU / 4.0 + (self.tira() - 0.5) * 0.5;
                    let uno = (self.tira() - 0.5) * 1.1;
                    let otro = if uno > 0.0 { uno - 0.75 } else { uno + 0.75 };
                    self.cuerpos.push(Cuerpo::Frente {
                        rumbo,
                        s: -1.4,
                        vel: 0.4 * prisa,
                        grueso: 0.17,
                        huecos: vec![uno, otro],
                        medio: 0.17 + 0.05 * self.blando - 0.015 * self.vuelta as f32,
                        paso: false,
                    });
                    self.esperas[0] = 3.3 / prisa;
                }
            }
            Elemento::Circulos => {
                if toca[0] {
                    let hueco = self.tira() * TAU;
                    let giro = (self.tira() - 0.5) * 0.5;
                    self.cuerpos.push(Cuerpo::Aro {
                        r: 0.02,
                        vel: 0.25 * prisa,
                        hueco,
                        medio: 0.68 + 0.15 * self.blando - 0.04 * self.vuelta as f32,
                        giro,
                        paso: false,
                    });
                    self.esperas[0] = 2.1 / prisa;
                }
            }
            Elemento::Luz => {}
        }
    }

    /// Mueve una cosa y mira qué le hace al narrador. Devuelve si sigue.
    fn mover(&mut self, c: &mut Cuerpo, dt: f32, ecos: &mut Vec<Eco>) -> bool {
        let prisa = self.prisa();
        let quieto = self.esta_quieto();
        match c {
            Cuerpo::Grano { p, v, r, edad } => {
                *edad += dt;
                let a = self.donde_lo_ven();
                let quiere = unidad((a.0 - p.0, a.1 - p.1));
                let vel = 0.56 * prisa;
                // Al principio gira bien; con la edad se cansa y sigue recto.
                let k = 1.0 - (-(2.6 - 0.5 * *edad).max(0.0) * dt).exp();
                v.0 += (quiere.0 * vel - v.0) * k;
                v.1 += (quiere.1 * vel - v.1) * k;
                p.0 += v.0 * dt;
                p.1 += v.1 * dt;
                let lejos = largo((p.0 - self.p.0, p.1 - self.p.1));
                if lejos < *r + CUERPO {
                    self.empujar(unidad(*v), ecos);
                    return false;
                }
                // Una vez pasado de largo (se aleja) ya cuenta como cerca.
                let se_aleja = escalar(*v, (self.p.0 - p.0, self.p.1 - p.1)) < 0.0;
                if lejos < *r + CUERPO + CERCA && se_aleja {
                    self.reconocer(0.055, ecos);
                    // Lo ha visto: deja de buscarlo y se va.
                    *edad = 99.0;
                    return false;
                }
                *edad < 6.5 && largo(*p) < 1.5
            }
            Cuerpo::Frente {
                rumbo,
                s,
                vel,
                grueso,
                huecos,
                medio,
                paso,
            } => {
                let d = hacia(*rumbo);
                let n = (-d.1, d.0);
                let (aqui, ancho) = (escalar(self.p, d), escalar(self.p, n));
                *s += *vel * dt;
                let en_hueco = huecos.iter().any(|h| (ancho - h).abs() < *medio - CUERPO);
                let encima = (aqui - *s).abs() < *grueso + CUERPO;
                let a_salvo = if huecos.is_empty() { quieto } else { en_hueco };
                if encima && !a_salvo && !*paso {
                    self.empujar(d, ecos);
                }
                // Acaba de pasarle entero por encima.
                let detras = aqui + *grueso + CUERPO;
                if !*paso && *s > detras {
                    *paso = true;
                    if self.respiro == 0.0 {
                        self.reconocer(if huecos.is_empty() { 0.16 } else { 0.19 }, ecos);
                    }
                }
                *s < 1.4
            }
            Cuerpo::Palmada { p, r, falta } => {
                let caia = *falta > 0.0;
                *falta -= dt;
                if *falta <= 0.0 {
                    let d = (self.p.0 - p.0, self.p.1 - p.1);
                    if largo(d) < *r + CUERPO * 0.5 {
                        let u = if largo(d) < 1e-3 { (0.0, 1.0) } else { d };
                        self.empujar(unidad(u), ecos);
                    } else if caia && largo(d) < *r + CERCA {
                        self.reconocer(0.015, ecos);
                    }
                }
                *falta > -DURA_LA_PALMADA
            }
            Cuerpo::Rafaga {
                rumbo,
                lado,
                falta,
                queda,
            } => {
                if *falta > 0.0 {
                    *falta -= dt;
                    return true;
                }
                let d = hacia(*rumbo);
                let lejos = (escalar(self.p, (-d.1, d.0)) - *lado).abs();
                let pasaba = *queda == DURA_LA_RAFAGA;
                *queda -= dt;
                if lejos < ANCHO_DE_LA_RAFAGA + CUERPO {
                    self.empujar(d, ecos);
                } else if pasaba && lejos < ANCHO_DE_LA_RAFAGA + CUERPO + CERCA {
                    self.reconocer(0.055, ecos);
                }
                *queda > 0.0
            }
            Cuerpo::Aro {
                r,
                vel,
                hueco,
                medio,
                giro,
                paso,
            } => {
                *r += *vel * dt;
                *hueco += *giro * dt;
                let lejos = largo(self.p);
                let angulo = self.p.1.atan2(self.p.0);
                // Muy cerca del centro el hueco no se distingue: arrastra.
                let ancho = (*medio - CUERPO / lejos.max(CUERPO)).max(0.0);
                let en_hueco = entre_angulos(angulo, *hueco) < ancho
                    || entre_angulos(angulo, *hueco + PI) < ancho;
                if (lejos - *r).abs() < GRUESO_DEL_ARO + CUERPO && !en_hueco && !*paso {
                    let f = if lejos < 0.02 {
                        hacia(*hueco)
                    } else {
                        unidad(self.p)
                    };
                    self.empujar(f, ecos);
                }
                let detras = lejos + GRUESO_DEL_ARO + CUERPO;
                if !*paso && *r > detras {
                    *paso = true;
                    if self.respiro == 0.0 {
                        self.reconocer(0.12, ecos);
                    }
                }
                *r < 1.15
            }
            Cuerpo::Foco { p, r, fase } => {
                *p = sitio_de_la_luz(*fase, self.t, prisa);
                let lejos = largo((self.p.0 - p.0, self.p.1 - p.1));
                if lejos < *r {
                    if quieto {
                        // La luz lo lee, si él se deja.
                        let antes = (self.reconocen * 12.0) as u32;
                        self.reconocen += 0.055 * dt * (1.0 + 0.4 * self.blando)
                            / (1.0 + 0.12 * self.vuelta as f32);
                        if (self.reconocen * 12.0) as u32 != antes {
                            ecos.push(Eco::Cerca);
                        }
                        self.en_la_luz = 0.0;
                    } else if largo(self.v) > PASO_QUIETO + 0.05 {
                        // Deja un momento para pararse antes de empujar.
                        self.en_la_luz += dt;
                        if self.en_la_luz < AGUANTA_LA_LUZ_S {
                            return true;
                        }
                        self.en_la_luz = 0.0;
                        let d = (self.p.0 - p.0, self.p.1 - p.1);
                        self.empujar(unidad(d), ecos);
                    }
                }
                true
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DATOS: &str = include_str!("../../../assets/progresion/inercia.ron");
    const TODOS: [Elemento; 6] = [
        Elemento::Polvo,
        Elemento::Onda,
        Elemento::Enjambre,
        Elemento::Manga,
        Elemento::Circulos,
        Elemento::Luz,
    ];
    const CUADRO: f32 = 1.0 / 60.0;
    /// Lo que mira por delante quien juega bien, en veinteavos de segundo.
    const HORIZONTE: usize = 34;

    /// Lo que haría quien juega bien: prueba unos cuantos rumbos en una
    /// copia, un poco por delante, y se queda con el que mejor acaba.
    fn jugar(elemento: Elemento, vuelta: usize, blando: f32, semilla: u32) -> Roce {
        jugar_asi(elemento, vuelta, blando, semilla, 6, 0.0)
    }

    /// Como `jugar`, pero decidiendo solo cada tantos cuadros y pulsando mal
    /// una parte de las veces.
    fn jugar_asi(
        elemento: Elemento,
        vuelta: usize,
        blando: f32,
        semilla: u32,
        cada: usize,
        yerra: f32,
    ) -> Roce {
        let mut dado = Roce::nuevo(Elemento::Polvo, 0, 0.0, semilla + 77);
        let mut r = Roce::nuevo(elemento, vuelta, blando, semilla);
        let mut mando = Mando::default();
        while r.fin.is_none() {
            let mut mejor = f32::MIN;
            for i in 0..18 {
                let m = Mando {
                    hacia: match i % 9 {
                        8 => (0.0, 0.0),
                        k => hacia(k as f32 * TAU / 8.0),
                    },
                    quieto: i >= 9,
                };
                let mut copia = r.clone();
                let mut empujones = 0;
                for _ in 0..HORIZONTE {
                    let ecos = copia.avanzar(1.0 / 20.0, m);
                    empujones += ecos.iter().filter(|e| **e == Eco::Empujon).count();
                }
                let mut nota = copia.reconocen * 14.0 - empujones as f32 * 4.0;
                nota -= largo(copia.p).powi(2) * 1.2;
                if copia.fin == Some(Fin::Fuera) {
                    nota -= 50.0;
                }
                if elemento == Elemento::Luz {
                    // La luz hay que ir a buscarla.
                    let cerca = copia.cuerpos.iter().map(|c| match c {
                        Cuerpo::Foco { p, .. } => largo((p.0 - copia.p.0, p.1 - copia.p.1)),
                        _ => 9.0,
                    });
                    nota -= cerca.fold(9.0, f32::min) * 1.5;
                }
                if nota > mejor {
                    (mejor, mando) = (nota, m);
                }
            }
            if dado.tira() < yerra {
                mando = Mando {
                    hacia: hacia(dado.tira() * TAU),
                    quieto: false,
                };
            }
            for _ in 0..cada {
                r.avanzar(CUADRO, mando);
            }
        }
        r
    }

    fn sin_tocar_nada(elemento: Elemento, quieto: bool, semilla: u32) -> Roce {
        let mut r = Roce::nuevo(elemento, 0, 0.0, semilla);
        let m = Mando {
            hacia: (0.0, 0.0),
            quieto,
        };
        while r.fin.is_none() {
            r.avanzar(CUADRO, m);
        }
        r
    }

    #[test]
    fn quien_juega_bien_acaba_reconocido_en_las_tres_vueltas() {
        let mut mal = Vec::new();
        for e in TODOS {
            for vuelta in 0..VUELTAS {
                let partidas: Vec<Roce> = (1..=6).map(|s| jugar(e, vuelta, 0.0, s)).collect();
                let bien = partidas
                    .iter()
                    .filter(|r| r.fin == Some(Fin::Reconocido))
                    .count();
                let media = partidas.iter().map(|r| r.t).sum::<f32>() / 6.0;
                let tiempos: Vec<(i32, f32)> = partidas
                    .iter()
                    .map(|r| (r.t as i32, (r.reconocen * 100.0).round()))
                    .collect();
                println!("{e:?} vuelta {vuelta}: {bien}/6, {media:.0} s {tiempos:?}");
                if bien < 5 || !(12.0..50.0).contains(&media) {
                    mal.push((e, vuelta, bien, media));
                }
            }
        }
        assert!(mal.is_empty(), "{mal:?}");
    }

    /// Que se pueda perder de verdad, sin que sea cuestión de suerte.
    #[test]
    fn quien_juega_despistado_pierde_a_menudo_y_menos_si_va_suave() {
        let gana = |e, vuelta, blando| {
            (1..=20)
                .filter(|s| jugar_asi(e, vuelta, blando, *s, 18, 0.25).fin == Some(Fin::Reconocido))
                .count()
        };
        let suma = |vuelta, blando| {
            TODOS
                .iter()
                .map(|e| gana(*e, vuelta, blando))
                .sum::<usize>()
        };
        for vuelta in 0..VUELTAS {
            let (entera, suave) = (suma(vuelta, 0.0), suma(vuelta, 0.5));
            println!("vuelta {vuelta}: {entera}/120 entera, {suave}/120 suave");
            assert!((12..90).contains(&entera), "vuelta {vuelta}: {entera}");
            assert!(suave > entera + 12, "vuelta {vuelta}: {suave} y {entera}");
        }
    }

    #[test]
    fn no_hacer_nada_no_basta_nunca() {
        for e in TODOS {
            for quieto in [false, true] {
                let bien = (1..=8)
                    .filter(|s| sin_tocar_nada(e, quieto, *s).fin == Some(Fin::Reconocido))
                    .count();
                println!("{e:?} quieto={quieto}: {bien}/8");
                assert!(bien <= 1, "{e:?} (quieto: {quieto}) sale solo {bien} de 8");
            }
        }
    }

    #[test]
    fn un_empujon_no_echa_a_nadie_del_centro_pero_varios_si() {
        let mut r = Roce::nuevo(Elemento::Polvo, 0, 0.0, 3);
        r.p = (0.0, 0.0);
        r.empujar((1.0, 0.0), &mut Vec::new());
        r.cuerpos.clear();
        r.esperas = [99.0; 2];
        for _ in 0..60 {
            r.avanzar(CUADRO, Mando::default());
        }
        assert!(r.fin.is_none() && (0.25..0.7).contains(&r.p.0), "{:?}", r.p);
    }

    #[test]
    fn andar_hacia_el_borde_no_basta_para_salirse() {
        // Quien prueba las teclas deja una apretada: que no pierda por eso.
        for hacia in [(1.0, 0.0), (0.0, -1.0), (-0.7, 0.7)] {
            let mut r = Roce::nuevo(Elemento::Polvo, 0, 0.0, 3);
            let m = Mando {
                hacia,
                quieto: false,
            };
            for _ in 0..180 {
                r.cuerpos.clear();
                r.esperas = [99.0; 2];
                r.avanzar(CUADRO, m);
            }
            assert!(r.fin.is_none(), "{hacia:?} a los {} s", r.t);
            // Pero ahí la inercia se lo va llevando.
            assert!(r.en_la_orilla() > 0.3, "{:?}", r.p);
        }
    }

    #[test]
    fn el_polvo_va_a_donde_estaba() {
        let mut r = Roce::nuevo(Elemento::Polvo, 0, 0.0, 3);
        let m = Mando {
            hacia: (1.0, 0.0),
            quieto: false,
        };
        for _ in 0..30 {
            r.avanzar(CUADRO, m);
        }
        assert!(r.p.0 > 0.2 && r.donde_lo_ven().0 < 0.05);
    }

    #[test]
    fn cada_circulo_menos_el_primero_tiene_lo_suyo() {
        let d = leer(DATOS).unwrap();
        assert!(d.de(0).is_none(), "el Valle se queda en calma");
        for (c, e) in (1..=6).zip(TODOS) {
            let a = d.de(c).unwrap();
            assert_eq!(a.elemento, e);
            assert_eq!((a.tras.len(), a.reconoce.len()), (VUELTAS, VUELTAS));
            // Dentro de la cápsula se paga en días; fuera, en rato.
            assert_eq!(a.dias > 0, (3..=5).contains(&c));
            assert_eq!(a.minutos > 0, !(3..=5).contains(&c));
            let textos = [&a.nombre, &a.porque, &a.como, &a.viene, &a.fuera];
            for t in textos.into_iter().chain(&a.reconoce) {
                assert!(
                    !t.is_empty() && !t.chars().any(|l| l.is_ascii_digit()),
                    "{t}"
                );
                assert!(!t.contains('—') && !t.contains("enemig"), "{t}");
            }
        }
    }

    #[test]
    fn cada_vuelta_sale_de_algo_que_pasa_en_su_guion() {
        let d = leer(DATOS).unwrap();
        for a in &d.amenazas {
            let ruta = format!(
                "{}/../../assets/guion/circulo_{}.ron",
                env!("CARGO_MANIFEST_DIR"),
                a.circulo
            );
            let g = crate::guion::leer(&std::fs::read_to_string(ruta).unwrap()).unwrap();
            for h in &a.tras {
                let esta = g.escenas.iter().any(|e| e.id == *h)
                    || g.descubrimientos.iter().any(|x| x.id == *h);
                assert!(esta, "círculo {}: {h}", a.circulo);
            }
        }
    }

    #[test]
    fn las_vueltas_siguen_a_la_historia_y_no_se_repiten() {
        let d = leer(DATOS).unwrap();
        let mut m = Mundo::default();
        assert!(d.toca(1, &m).is_none());
        let tras = d.de(1).unwrap().tras.clone();
        // En otro orden también cuenta.
        m.hechos.insert(tras[1].clone());
        assert_eq!(d.toca(1, &m).unwrap().1, 0);
        apuntar_fuera(&mut m, 1);
        assert_eq!((d.toca(1, &m).unwrap().1, fallos(&m, 1)), (0, 1));
        apuntar_reconocido(&mut m, 1);
        assert!(d.toca(1, &m).is_none());
        assert_eq!(fallos(&m, 1), 0);
        m.hechos.extend(tras);
        assert_eq!(d.toca(1, &m).unwrap().1, 1);
        apuntar_reconocido(&mut m, 1);
        apuntar_reconocido(&mut m, 1);
        assert!(d.toca(1, &m).is_none());
    }
}
