//! Los animales del Valle: dónde viven, cuándo salen y qué hacen cuando
//! alguien se acerca.
//!
//! No cambian las reglas de nada: ni dan ni piden. Están porque el Valle
//! está vivo. Tres costumbres los gobiernan:
//!
//! - **cada uno a su hora y con su tiempo**: los pájaros con la luz, las
//!   liebres cuando amanece y cuando cae la tarde, las ranas si gotea, las
//!   polillas de noche en torno a las casas con lumbre;
//! - **nada aparece ni se va de golpe a la vista** (la misma regla que la
//!   gente): se entra y se sale andando, volando o por una grieta;
//! - **quien se queda quieto los ve de cerca**: corriendo se espantan; parado,
//!   dejan que uno esté a dos pasos, y las mariposas se arriman.
//!
//! Aquí solo hay reglas, sin motor. Lo pinta `yssa_game::fauna`.

use crate::clima::Tiempo;
use crate::mapa::Mapa;

type P = (f32, f32);

fn lejos(a: P, b: P) -> f32 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

fn entre(a: P, b: P, k: f32) -> P {
    (a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k)
}

/// Un azar pequeño y repetible: cada animal lleva el suyo.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Dado(u32);

impl Dado {
    fn nuevo(i: i32, j: i32, sal: u32) -> Dado {
        let h = (i as u32)
            .wrapping_mul(374_761_393)
            .wrapping_add((j as u32).wrapping_mul(668_265_263))
            .wrapping_add(sal.wrapping_mul(2_246_822_519));
        let mut d = Dado(h ^ 0x9E37_79B9);
        d.tirar();
        d.tirar();
        d
    }

    /// Entre 0 y 1.
    fn tirar(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9E37_79B9);
        let mut z = self.0;
        z = (z ^ (z >> 16)).wrapping_mul(0x85EB_CA6B);
        z = (z ^ (z >> 13)).wrapping_mul(0xC2B2_AE35);
        ((z ^ (z >> 16)) & 0x00ff_ffff) as f32 / 16_777_216.0
    }

    fn de(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.tirar()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Especie {
    /// El número es su plumaje: pardo, azul u ocre.
    Pajaro(u8),
    Liebre,
    Lagartija,
    Rana,
    /// El número es su color: ámbar o lila.
    Mariposa(u8),
    Polilla,
    Libelula,
    /// Los de cultivo, que en el instituto crían por millares.
    Escarabajo,
}

/// La hora y el tiempo que hace.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cielo {
    pub hora: f32,
    pub tiempo: Tiempo,
}

impl Especie {
    /// ¿Sale con este cielo? `suyo` (de 0 a 1) corre un poco la hora de cada
    /// uno, para que no lleguen ni se vayan todos a la vez.
    pub fn sale(self, cielo: Cielo, suyo: f32) -> bool {
        let h = cielo.hora + (suyo - 0.5) * 0.9;
        let mojado = cielo.tiempo.gotea();
        let alta = cielo.tiempo == Tiempo::Alta;
        match self {
            Especie::Pajaro(_) => (6.2..19.6).contains(&h) && !(alta && suyo > 0.25),
            Especie::Liebre => {
                !alta && ((5.5..9.6).contains(&h) || (16.6..21.0).contains(&h) || suyo < 0.35)
            }
            Especie::Lagartija => {
                (9.0..18.2).contains(&h) && !mojado && cielo.tiempo != Tiempo::Bruma
            }
            Especie::Rana => mojado || cielo.tiempo == Tiempo::Bruma || !(8.5..18.5).contains(&h),
            Especie::Mariposa(_) | Especie::Libelula => {
                (8.0..18.8).contains(&h) && !mojado && cielo.tiempo != Tiempo::Bruma
            }
            Especie::Polilla => !(6.4..19.4).contains(&h) && !alta,
            Especie::Escarabajo => (6.5..20.5).contains(&h) && !alta,
        }
    }

    /// Desde qué distancia lo espanta alguien que se mueve.
    fn susto(self) -> f32 {
        match self {
            Especie::Pajaro(_) => 58.0,
            Especie::Liebre => 84.0,
            Especie::Lagartija => 44.0,
            Especie::Rana => 36.0,
            _ => 0.0,
        }
    }

    /// ¿Va por el aire aunque no huya?
    fn revolotea(self) -> bool {
        matches!(
            self,
            Especie::Mariposa(_) | Especie::Polilla | Especie::Libelula
        )
    }
}

/// Quieto, lo que espanta alguien se encoge a esta parte.
const QUIETO_ASUSTA: f32 = 0.42;
/// Segundos parado para que los animales se confíen.
const SE_CONFIAN_A: f32 = 1.6;
/// Y para que una mariposa se arrime, y desde cuánto.
const SE_ARRIMA_A: f32 = 3.0;
const SE_ARRIMA_DESDE: f32 = 120.0;
/// Lo que se cuenta como a la vista por fuera del cuadro.
const MARGEN: f32 = 34.0;
/// Fuera de esto no se le hace vivir: al volver, estará en su sitio.
const MUY_LEJOS: f32 = 420.0;
/// En px del mapa por segundo.
const VUELA_A: f32 = 185.0;
const CORRE_A: f32 = 205.0;
/// Quien se espanta avisa a los de su bando que tiene cerca.
const SE_OYE: f32 = 130.0;

/// Alguien que pasa: dónde está y si va andando.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Paso {
    pub donde: P,
    pub anda: bool,
}

/// Un sitio alto donde posarse: en qué punto del suelo cae y a qué altura.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Percha {
    pub pie: P,
    pub alto: f32,
}

/// Lo que un animal sabe de lo que lo rodea.
pub struct Entorno<'a> {
    pub mapa: &'a Mapa,
    /// Lo que enseña la cámara, en px del mapa: x0, y0, x1, y1.
    pub ventana: (f32, f32, f32, f32),
    pub cielo: Cielo,
    pub narrador: Paso,
    /// Segundos que lleva parado el narrador.
    pub parado: f32,
    /// La demás gente, y el perro.
    pub otros: &'a [Paso],
    pub perchas: &'a [Percha],
    pub dt: f32,
}

impl Entorno<'_> {
    fn fuera(&self, p: P, margen: f32) -> bool {
        let (x0, y0, x1, y1) = self.ventana;
        p.0 < x0 - margen || p.0 > x1 + margen || p.1 < y0 - margen || p.1 > y1 + margen * 1.8
    }

    /// Lo que asusta a uno que está en `p`, si algo lo asusta.
    fn amenaza(&self, especie: Especie, p: P, alto: f32) -> Option<P> {
        let radio = especie.susto();
        if radio <= 0.0 || alto > 26.0 {
            return None;
        }
        let del_narrador = if self.narrador.anda || self.parado < SE_CONFIAN_A {
            radio
        } else {
            radio * QUIETO_ASUSTA
        };
        if lejos(self.narrador.donde, p) < del_narrador {
            return Some(self.narrador.donde);
        }
        // La gente del Valle va a lo suyo: asusta menos, y sentada, nada.
        self.otros
            .iter()
            .find(|o| o.anda && lejos(o.donde, p) < radio * 0.55)
            .map(|o| o.donde)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Estado {
    /// No está: vuelve cuando pase el descanso y toque.
    Ausente { descanso: f32 },
    /// En su sitio, con una postura que dura.
    Quieto { pose: u8, dura: f32 },
    /// Por el aire, de un punto a otro.
    Vuela {
        de: (P, f32),
        a: (P, f32),
        dura: f32,
        se_va: bool,
    },
    /// Por el suelo, lejos de lo que lo asustó.
    Corre { rumbo: f32, dura: f32, se_va: bool },
    /// Mariposas, polillas y libélulas: a su aire en torno a algo.
    Ronda { posada: f32 },
}

/// Un animal, con su casa y su manera de estar.
#[derive(Debug, Clone, PartialEq)]
pub struct Animal {
    pub especie: Especie,
    /// Los que van juntos comparten bando.
    pub bando: u32,
    casa: (P, f32),
    pub pos: P,
    /// A qué altura del suelo está, en px.
    pub alto: f32,
    /// Mira a la derecha.
    pub derecha: bool,
    /// De 0 (no se ve) a 1.
    pub presencia: f32,
    estado: Estado,
    t: f32,
    suyo: f32,
    sobresalto: Option<f32>,
    /// En torno a qué ronda, si ronda.
    centro: P,
    dado: Dado,
}

impl Animal {
    pub fn nuevo(especie: Especie, casa: P, alto: f32, bando: u32) -> Animal {
        let mut dado = Dado::nuevo(casa.0 as i32, casa.1 as i32, bando.wrapping_add(7));
        Animal {
            especie,
            bando,
            casa: (casa, alto),
            pos: casa,
            alto,
            derecha: dado.tirar() < 0.5,
            presencia: 0.0,
            estado: Estado::Ausente { descanso: 0.0 },
            t: dado.de(0.0, 40.0),
            suyo: dado.tirar(),
            sobresalto: None,
            centro: casa,
            dado,
        }
    }

    pub fn casa(&self) -> P {
        self.casa.0
    }

    /// ¿Hay que hacerlo vivir con esta ventana?
    pub fn a_mano(&self, ventana: (f32, f32, f32, f32)) -> bool {
        let (x0, y0, x1, y1) = ventana;
        let cerca = |p: P| {
            p.0 > x0 - MUY_LEJOS
                && p.0 < x1 + MUY_LEJOS
                && p.1 > y0 - MUY_LEJOS
                && p.1 < y1 + MUY_LEJOS
        };
        cerca(self.casa.0) || (self.presencia > 0.0 && cerca(self.pos))
    }

    /// Mientras no se le ve, vuelve a su sitio.
    pub fn olvidar(&mut self) {
        self.estado = Estado::Ausente { descanso: 0.0 };
        self.presencia = 0.0;
        self.sobresalto = None;
        (self.pos, self.alto) = self.casa;
        self.centro = self.casa.0;
    }

    /// Alguien de su bando ha echado a volar en `donde`.
    pub fn oir(&mut self, donde: P) {
        if matches!(self.estado, Estado::Quieto { .. })
            && self.sobresalto.is_none()
            && lejos(donde, self.pos) < SE_OYE
        {
            self.sobresalto = Some(self.dado.de(0.04, 0.38));
        }
    }

    pub fn huye(&self) -> bool {
        matches!(
            self.estado,
            Estado::Vuela { se_va: true, .. } | Estado::Corre { .. }
        )
    }

    fn asentar(&mut self) {
        self.estado = if self.especie.revolotea() {
            Estado::Ronda { posada: 0.0 }
        } else {
            Estado::Quieto {
                pose: 0,
                dura: self.dado.de(0.3, 2.5),
            }
        };
    }

    /// Un instante de su vida. Devuelve si acaba de espantarse.
    pub fn vivir(&mut self, e: &Entorno) -> bool {
        self.t += e.dt;
        let toca = self.especie.sale(e.cielo, self.suyo);
        match self.estado {
            Estado::Ausente { descanso } => {
                self.volver(e, toca, descanso - e.dt);
                false
            }
            Estado::Ronda { posada } => {
                self.rondar(e, toca, posada);
                false
            }
            Estado::Quieto { pose, dura } => self.estar(e, toca, pose, dura),
            Estado::Vuela { de, a, dura, se_va } => {
                self.volar(e, de, a, dura, se_va);
                false
            }
            Estado::Corre { rumbo, dura, se_va } => {
                self.correr(e, rumbo, dura, se_va);
                false
            }
        }
    }

    /// Volver a casa, sin que se le vea aparecer.
    fn volver(&mut self, e: &Entorno, toca: bool, descanso: f32) {
        self.estado = Estado::Ausente { descanso };
        self.presencia = 0.0;
        if !toca {
            return;
        }
        let (casa, alto) = self.casa;
        // Lo que no se ve ya estaba ahí.
        if e.fuera(casa, MARGEN) {
            (self.pos, self.alto) = (casa, alto);
            self.centro = casa;
            self.presencia = 1.0;
            self.asentar();
            return;
        }
        if descanso > 0.0 || e.amenaza(self.especie, casa, 0.0).is_some() {
            return;
        }
        match self.especie {
            Especie::Pajaro(_) => {
                let desde = self.por_donde_asoma(e, casa);
                self.presencia = 1.0;
                self.echar_a_volar((desde, 130.0), (casa, alto), false);
            }
            Especie::Liebre => {
                // Si no puede entrar andando, espera a que no se le vea.
                self.estado = Estado::Ausente { descanso: 4.0 };
            }
            // Lo pequeño sale de entre las matas o de una grieta.
            _ => {
                (self.pos, self.alto) = (casa, alto);
                self.centro = casa;
                self.asentar();
            }
        }
    }

    /// Un punto justo fuera del cuadro, por el lado más cercano a `a`.
    fn por_donde_asoma(&mut self, e: &Entorno, a: P) -> P {
        let (x0, y0, x1, _) = e.ventana;
        let fuera = MARGEN + 30.0;
        let sube = self.dado.de(-160.0, 60.0);
        if self.dado.tirar() < 0.25 {
            (a.0 + sube, y0 - fuera - 40.0)
        } else if a.0 - x0 < x1 - a.0 {
            (x0 - fuera, a.1 + sube)
        } else {
            (x1 + fuera, a.1 + sube)
        }
    }

    fn echar_a_volar(&mut self, de: (P, f32), a: (P, f32), se_va: bool) {
        self.derecha = a.0.0 >= de.0.0;
        (self.pos, self.alto) = de;
        self.t = 0.0;
        self.estado = Estado::Vuela {
            de,
            a,
            dura: (lejos(de.0, a.0) / VUELA_A).max(0.35),
            se_va,
        };
    }

    fn estar(&mut self, e: &Entorno, toca: bool, pose: u8, dura: f32) -> bool {
        // Lo pequeño acaba de asomar poco a poco.
        self.presencia = (self.presencia + e.dt / 0.8).min(1.0);
        let oido = self.sobresalto.map(|s| s - e.dt);
        self.sobresalto = oido.filter(|s| *s > 0.0);
        let de_oidas = oido.is_some() && self.sobresalto.is_none();
        let amenaza = e.amenaza(self.especie, self.pos, self.alto);
        if amenaza.is_some() || de_oidas || !toca {
            self.sobresalto = None;
            self.irse(e, amenaza.unwrap_or(e.narrador.donde), !toca);
            return amenaza.is_some();
        }
        let dura = dura - e.dt;
        if dura > 0.0 {
            self.moverse_en_el_sitio(e, pose);
            self.estado = Estado::Quieto { pose, dura };
            return false;
        }
        let (pose, dura) = self.otra_pose(e);
        self.estado = Estado::Quieto { pose, dura };
        false
    }

    /// Lo que hace ahora: 0 es estar, y lo demás depende de cada uno.
    fn otra_pose(&mut self, _e: &Entorno) -> (u8, f32) {
        let k = self.dado.tirar();
        match self.especie {
            Especie::Pajaro(_) if self.alto > 1.0 => match k {
                k if k < 0.45 => (0, self.dado.de(0.8, 3.0)),
                k if k < 0.9 => (1, self.dado.de(0.5, 1.6)),
                _ => {
                    self.derecha = !self.derecha;
                    (0, self.dado.de(0.6, 2.0))
                }
            },
            Especie::Pajaro(_) => match k {
                k if k < 0.30 => (0, self.dado.de(0.4, 1.4)),
                k if k < 0.48 => (1, self.dado.de(0.4, 1.0)),
                k if k < 0.78 => (2, self.dado.de(0.5, 1.6)),
                _ => {
                    // Un saltito; sin alejarse de los suyos.
                    let vuelta = self.casa.0.0 - self.pos.0;
                    self.derecha = if vuelta.abs() > 26.0 {
                        vuelta > 0.0
                    } else {
                        self.dado.tirar() < 0.5
                    };
                    (3, 0.24)
                }
            },
            Especie::Liebre => match k {
                k if k < 0.35 => (0, self.dado.de(1.2, 3.5)),
                k if k < 0.55 => (1, self.dado.de(0.3, 0.7)),
                k if k < 0.88 => (2, self.dado.de(2.0, 5.0)),
                _ => {
                    let vuelta = self.casa.0.0 - self.pos.0;
                    self.derecha = if vuelta.abs() > 30.0 {
                        vuelta > 0.0
                    } else {
                        !self.derecha
                    };
                    (3, 0.36)
                }
            },
            Especie::Lagartija => match k {
                k if k < 0.8 => (0, self.dado.de(2.0, 7.0)),
                _ => {
                    let vuelta = self.casa.0.0 - self.pos.0;
                    self.derecha = if vuelta.abs() > 14.0 {
                        vuelta > 0.0
                    } else {
                        !self.derecha
                    };
                    (3, 0.2)
                }
            },
            Especie::Rana => match k {
                k if k < 0.55 => (0, self.dado.de(1.5, 5.0)),
                k if k < 0.95 => (1, self.dado.de(1.2, 2.4)),
                _ => {
                    self.derecha = !self.derecha;
                    (0, 1.0)
                }
            },
            _ => {
                // El escarabajo anda, para y da la vuelta.
                let vuelta = self.casa.0.0 - self.pos.0;
                if vuelta.abs() > 24.0 {
                    self.derecha = vuelta > 0.0;
                }
                if k < 0.7 {
                    (3, self.dado.de(1.5, 5.0))
                } else {
                    (0, self.dado.de(0.6, 2.2))
                }
            }
        }
    }

    /// Los pasos cortos que se dan sin irse.
    fn moverse_en_el_sitio(&mut self, e: &Entorno, pose: u8) {
        if pose != 3 {
            return;
        }
        let rapidez = match self.especie {
            Especie::Pajaro(_) => 34.0,
            Especie::Liebre => 40.0,
            Especie::Lagartija => 90.0,
            _ => 7.0,
        };
        let x = self.pos.0 + if self.derecha { rapidez } else { -rapidez } * e.dt;
        if e.mapa.caminable(x, self.pos.1) {
            self.pos.0 = x;
        } else {
            self.derecha = !self.derecha;
        }
    }

    /// Se marcha: porque algo lo asusta o porque ya no es su hora.
    fn irse(&mut self, e: &Entorno, de_que: P, no_es_su_hora: bool) {
        let huida = (self.pos.1 - de_que.1).atan2(self.pos.0 - de_que.0);
        match self.especie {
            Especie::Pajaro(_) => {
                let aqui = (self.pos, self.alto);
                // A un tejado cercano, si queda más lejos de lo que asusta.
                if !no_es_su_hora && self.dado.tirar() < 0.45 {
                    let seguro = |p: &&Percha| {
                        let d = lejos(p.pie, self.pos);
                        (50.0..300.0).contains(&d)
                            && lejos(p.pie, de_que) > lejos(self.pos, de_que) + 20.0
                    };
                    let cuantas = e.perchas.iter().filter(seguro).count();
                    if cuantas > 0 {
                        let cual = (self.dado.tirar() * cuantas as f32) as usize;
                        if let Some(p) = e.perchas.iter().filter(seguro).nth(cual.min(cuantas - 1))
                        {
                            let en = (p.pie.0 + self.dado.de(-7.0, 7.0), p.pie.1);
                            self.echar_a_volar(aqui, (en, p.alto), false);
                            return;
                        }
                    }
                }
                let a = huida + self.dado.de(-0.6, 0.6);
                let (x0, y0, x1, y1) = e.ventana;
                let d = (x1 - x0).hypot(y1 - y0) * 0.75 + 160.0;
                // Siempre algo hacia arriba: es como mejor se ve.
                let hasta = (
                    self.pos.0 + a.cos() * d,
                    self.pos.1 + a.sin() * d * 0.6 - 60.0,
                );
                self.echar_a_volar(aqui, (hasta, 170.0), true);
            }
            Especie::Liebre | Especie::Lagartija | Especie::Rana => {
                self.t = 0.0;
                let dura = match self.especie {
                    Especie::Liebre => 6.0,
                    Especie::Lagartija => 0.45,
                    _ => 0.8,
                };
                self.derecha = huida.cos() >= 0.0;
                self.estado = Estado::Corre {
                    rumbo: huida,
                    dura,
                    se_va: true,
                };
            }
            _ => {
                // El escarabajo se mete en la tierra.
                self.estado = Estado::Corre {
                    rumbo: huida,
                    dura: 0.0,
                    se_va: true,
                };
            }
        }
    }

    fn volar(&mut self, e: &Entorno, de: (P, f32), a: (P, f32), dura: f32, se_va: bool) {
        let k = (self.t / dura).clamp(0.0, 1.0);
        // Arranca de golpe y se posa despacio.
        let s = if se_va { k } else { 1.0 - (1.0 - k).powf(1.7) };
        self.pos = entre(de.0, a.0, s);
        let arco = (lejos(de.0, a.0) * 0.16).min(46.0);
        self.alto = de.1 + (a.1 - de.1) * s + arco * (s * std::f32::consts::PI).sin();
        if se_va {
            // Ya no se ve ni él ni su altura: se fue.
            let en_pantalla = (self.pos.0, self.pos.1 - self.alto);
            if k >= 1.0 || (e.fuera(en_pantalla, MARGEN) && e.fuera(self.pos, MARGEN)) {
                self.presencia = 0.0;
                self.estado = Estado::Ausente {
                    descanso: self.dado.de(9.0, 24.0),
                };
            }
        } else if k >= 1.0 {
            (self.pos, self.alto) = a;
            self.asentar();
            // Fuera de casa se está un rato, y se vuelve.
            if lejos(self.pos, self.casa.0) > 40.0 {
                self.estado = Estado::Quieto {
                    pose: 0,
                    dura: self.dado.de(1.0, 3.0),
                };
            }
        }
    }

    fn correr(&mut self, e: &Entorno, rumbo: f32, dura: f32, se_va: bool) {
        let dura = dura - e.dt;
        let se_acaba = dura <= 0.0;
        // Lo pequeño se cuela por una grieta; la liebre, solo sin testigos.
        let grande = self.especie == Especie::Liebre;
        if grande && e.fuera(self.pos, MARGEN) {
            self.presencia = 0.0;
            self.estado = Estado::Ausente {
                descanso: self.dado.de(12.0, 30.0),
            };
            return;
        }
        if se_acaba && !grande {
            self.presencia = (self.presencia - e.dt / 0.35).max(0.0);
            if self.presencia <= 0.0 {
                self.estado = Estado::Ausente {
                    descanso: self.dado.de(10.0, 25.0),
                };
            } else {
                self.estado = Estado::Corre { rumbo, dura, se_va };
            }
            return;
        }
        if se_acaba && e.amenaza(self.especie, self.pos, 0.0).is_none() {
            // Ya está lejos: se para a mirar.
            self.casa.0 = self.pos;
            self.estado = Estado::Quieto {
                pose: 1,
                dura: self.dado.de(1.0, 2.0),
            };
            return;
        }
        let paso = CORRE_A
            * e.dt
            * match self.especie {
                Especie::Lagartija => 0.7,
                Especie::Rana => 0.4,
                _ => 1.0,
            };
        // Si no se puede por ahí, tuerce hasta que se pueda.
        let mut nuevo = rumbo;
        for giro in [0.0, 0.5, -0.5, 1.1, -1.1, 1.9, -1.9, 2.8] {
            let r = rumbo + giro;
            let p = (
                self.pos.0 + r.cos() * paso.max(0.01),
                self.pos.1 + r.sin() * paso.max(0.01),
            );
            let mira = (self.pos.0 + r.cos() * 12.0, self.pos.1 + r.sin() * 12.0);
            if e.mapa.caminable(p.0, p.1) && e.mapa.caminable(mira.0, mira.1) {
                self.pos = p;
                nuevo = r;
                break;
            }
        }
        if nuevo.cos().abs() > 0.2 {
            self.derecha = nuevo.cos() > 0.0;
        }
        self.alto = match self.especie {
            Especie::Liebre => 7.0 * (self.t * 11.0).sin().abs(),
            Especie::Rana => 11.0 * (self.t * 7.8).sin().abs(),
            _ => 0.0,
        };
        self.estado = Estado::Corre {
            rumbo: nuevo,
            dura,
            se_va,
        };
    }

    fn rondar(&mut self, e: &Entorno, toca: bool, posada: f32) {
        // Lo que revolotea se va desvaneciendo con su hora, sin prisa.
        let hacia = if toca { e.dt / 1.4 } else { -e.dt / 1.4 };
        self.presencia = (self.presencia + hacia).clamp(0.0, 1.0);
        if !toca && self.presencia <= 0.0 {
            self.estado = Estado::Ausente { descanso: 0.0 };
            return;
        }
        let antes = self.pos;
        let (casa, alto) = self.casa;
        let f = self.suyo * 40.0;
        let t = self.t;
        match self.especie {
            Especie::Mariposa(_) => {
                // Se arrima a quien lleva un rato quieto.
                let atrae =
                    e.parado > SE_ARRIMA_A && lejos(casa, e.narrador.donde) < SE_ARRIMA_DESDE;
                let hacia = if atrae {
                    entre(casa, e.narrador.donde, 0.8)
                } else {
                    casa
                };
                let k = (e.dt * 0.5).min(1.0);
                self.centro = entre(self.centro, hacia, k);
                if posada > 0.0 {
                    self.estado = Estado::Ronda {
                        posada: posada - e.dt,
                    };
                    self.t -= e.dt * 0.85;
                    return;
                }
                let quiere = (
                    self.centro.0 + (t * 0.55 + f).sin() * 26.0 + (t * 1.7 + f).sin() * 8.0,
                    self.centro.1 + (t * 0.42 + f * 1.3).cos() * 15.0,
                );
                self.pos = entre(self.pos, quiere, (e.dt * 2.4).min(1.0));
                self.alto = 13.0 + 6.0 * (t * 1.1 + f).sin() + 2.6 * (t * 6.3).sin();
                // De vez en cuando se posa en su flor.
                if !atrae && self.alto < 9.0 && self.dado.tirar() < e.dt * 0.5 {
                    self.estado = Estado::Ronda {
                        posada: self.dado.de(1.4, 3.6),
                    };
                }
            }
            Especie::Polilla => {
                let r = 11.0 + 7.0 * (t * 0.9 + f).sin();
                let a = t * (1.7 + self.suyo) + f;
                self.pos = (casa.0 + a.cos() * r * 1.2, casa.1);
                self.alto = alto + a.sin() * r * 0.8 + 2.0 * (t * 7.0).sin();
            }
            _ => {
                // La libélula: parada en el aire y, de pronto, en otro sitio.
                let vez = (t / 1.6 + self.suyo).floor();
                let mut d = Dado::nuevo(vez as i32, (self.suyo * 1e4) as i32, 3);
                let quiere = (casa.0 + d.de(-46.0, 46.0), casa.1 + d.de(-24.0, 24.0));
                self.pos = entre(self.pos, quiere, (e.dt * 6.0).min(1.0));
                self.alto = 15.0 + 2.0 * (t * 3.0).sin();
            }
        }
        if (self.pos.0 - antes.0).abs() > 0.12 {
            self.derecha = self.pos.0 > antes.0;
        }
    }

    /// Qué dibujo le toca (los de `tools/arte/fauna.py`, sin el plumaje).
    pub fn cuadro(&self) -> &'static str {
        let vez = |por_s: f32, de: usize| (self.t * por_s) as usize % de;
        const ALETEO: [&str; 4] = ["vuela_a", "vuela_b", "vuela_c", "vuela_b"];
        const ALAS: [&str; 4] = ["a", "b", "c", "b"];
        match (self.especie, self.estado) {
            (Especie::Pajaro(_), Estado::Vuela { dura, se_va, .. }) => {
                // Al llegar, planea un poco antes de posarse.
                if !se_va && (0.62..0.8).contains(&(self.t / dura)) {
                    "vuela_b"
                } else {
                    ALETEO[vez(15.0, 4)]
                }
            }
            (Especie::Pajaro(_), Estado::Quieto { pose: 1, .. }) => "mira",
            (Especie::Pajaro(_), Estado::Quieto { pose: 2, .. }) => {
                if vez(3.2, 3) == 2 {
                    "posado"
                } else {
                    "pica"
                }
            }
            (Especie::Pajaro(_), _) => "posado",
            (Especie::Liebre, Estado::Corre { .. } | Estado::Quieto { pose: 3, .. }) => {
                ["salta_a", "salta_b"][vez(7.0, 2)]
            }
            (Especie::Liebre, Estado::Quieto { pose: 1, .. }) => "oreja",
            (Especie::Liebre, Estado::Quieto { pose: 2, .. }) => "come",
            (Especie::Liebre, _) => "sentada",
            (Especie::Lagartija, Estado::Corre { .. } | Estado::Quieto { pose: 3, .. }) => {
                ["a", "b"][vez(13.0, 2)]
            }
            (Especie::Lagartija, _) => "quieta",
            (Especie::Rana, Estado::Corre { dura, .. }) if dura > 0.0 => "salta",
            (Especie::Rana, Estado::Quieto { pose: 1, .. }) if vez(3.4, 2) == 1 => "croa",
            (Especie::Rana, _) => "quieta",
            (Especie::Escarabajo, Estado::Quieto { pose: 3, .. }) => ["a", "b"][vez(7.0, 2)],
            (Especie::Escarabajo, _) => "a",
            (Especie::Libelula, _) => ["a", "b"][vez(18.0, 2)],
            (_, Estado::Ronda { posada }) if posada > 0.0 => ALAS[vez(5.0, 4)],
            _ => ALAS[vez(12.0, 4)],
        }
    }

    /// El salto pequeño de quien brinca sin irse.
    pub fn brinco(&self) -> f32 {
        match (self.especie, self.estado) {
            (Especie::Pajaro(_), Estado::Quieto { pose: 3, dura }) => {
                4.0 * (dura / 0.24 * std::f32::consts::PI).sin().max(0.0)
            }
            (Especie::Liebre, Estado::Quieto { pose: 3, dura }) => {
                5.0 * (dura / 0.36 * std::f32::consts::PI).sin().max(0.0)
            }
            _ => 0.0,
        }
    }

    /// ¿Está croando justo ahora? (para el sonido)
    pub fn croa(&self) -> bool {
        matches!(
            (self.especie, self.estado),
            (Especie::Rana, Estado::Quieto { pose: 1, .. })
        )
    }

    /// ¿Está posado y tranquilo? (quien canta, canta así)
    pub fn posado(&self) -> bool {
        matches!(self.estado, Estado::Quieto { pose: 0 | 1, .. })
    }
}

/// Zonas con techo, de piedra pulida o por donde se entra y se sale sin
/// parar: ahí no vive nadie.
fn sin_fauna(zona: &str) -> bool {
    zona.starts_with("instituto_")
        || matches!(
            zona,
            "laboratorio_biologia"
                | "direccion"
                | "escuela_tecnica"
                | "laboratorio"
                | "sotano"
                | "archivo_tercer_sotano"
                | "carpinteria_sala"
                | "casa_edda_corredor"
                | "casa_orla_entrada"
                | "salon_de_actos"
                | "capsula"
                | "cobertizo"
                | "gimnasio"
        )
}

/// Lo que hay en el mapa que a un animal le importa.
#[derive(Debug, Clone, Default)]
pub struct Sitios {
    pub perchas: Vec<Percha>,
    pub flores: Vec<P>,
    /// Juncos, pilas y charcos.
    pub agua: Vec<P>,
    /// Las luces de las casas: el punto del suelo y la altura de la lumbre.
    pub lumbres: Vec<Percha>,
    /// La tierra sembrada: x0, y0, x1, y1.
    pub franjas: Vec<(f32, f32, f32, f32)>,
}

/// De cuánto en cuánto se prueba a poner un bando, una liebre, una lagartija.
const ENTRE_BANDOS: f32 = 235.0;
const ENTRE_LIEBRES: f32 = 540.0;
const ENTRE_LAGARTIJAS: f32 = 300.0;
/// Lo que se deja libre delante de una puerta.
const ANTE_LA_PUERTA: f32 = 48.0;

/// Todos los animales de una hoja. Siempre salen los mismos. `tapado` dice
/// si una casa esconde ese punto.
pub fn poblar(mapa: &Mapa, sitios: &Sitios, tapado: impl Fn(P) -> bool) -> Vec<Animal> {
    let vale = |p: P| {
        [
            (0.0, 0.0),
            (10.0, 0.0),
            (-10.0, 0.0),
            (0.0, 9.0),
            (0.0, -9.0),
        ]
        .iter()
        .all(|d| mapa.caminable(p.0 + d.0, p.1 + d.1))
            && mapa.zona_en(p.0, p.1).is_none_or(|z| !sin_fauna(&z.id))
            && !tapado(p)
            && (mapa.datos.puertas.iter()).all(|q| lejos((q.x, q.y), p) > ANTE_LA_PUERTA)
    };
    let (ancho, alto) = mapa.datos.tamano;
    let origen = mapa.origen();
    let rejilla = |paso: f32, sal: u32| {
        let (n, m) = ((ancho as f32 / paso) as i32, (alto as f32 / paso) as i32);
        (0..m).flat_map(move |j| {
            (0..n).map(move |i| {
                let mut d = Dado::nuevo(i, j, sal);
                let x = origen.0 + (i as f32 + d.de(0.15, 0.85)) * paso;
                let y = origen.1 + (j as f32 + d.de(0.15, 0.85)) * paso;
                ((x, y), d)
            })
        })
    };
    let mut todos = Vec::new();
    let mut bando = 0;
    // Bandos de tres a cinco pájaros, casi todos del mismo plumaje.
    for (c, mut d) in rejilla(ENTRE_BANDOS, 1) {
        if d.tirar() > 0.40 || !vale(c) {
            continue;
        }
        bando += 1;
        let pluma = (d.tirar() * 3.0) as u8;
        for _ in 0..3 + (d.tirar() * 3.0) as usize {
            let p = (c.0 + d.de(-34.0, 34.0), c.1 + d.de(-20.0, 20.0));
            if vale(p) {
                let pluma = if d.tirar() < 0.82 {
                    pluma
                } else {
                    (pluma + 1) % 3
                };
                todos.push(Animal::nuevo(Especie::Pajaro(pluma), p, 0.0, bando));
            }
        }
    }
    // Y alguno en los tejados.
    for (i, p) in sitios.perchas.iter().enumerate() {
        let mut d = Dado::nuevo(p.pie.0 as i32, p.pie.1 as i32, 2);
        if d.tirar() < 0.2 {
            let pluma = (d.tirar() * 3.0) as u8;
            let de_quien = 10_000 + i as u32;
            todos.push(Animal::nuevo(
                Especie::Pajaro(pluma),
                p.pie,
                p.alto,
                de_quien,
            ));
        }
    }
    let campo = |p: P| {
        mapa.zona_en(p.0, p.1).is_none_or(|z| {
            matches!(
                z.id.as_str(),
                "salon" | "lindero" | "terreno" | "terreno_base_arbol" | "borde_poniente"
            )
        })
    };
    for (p, mut d) in rejilla(ENTRE_LIEBRES, 3) {
        if d.tirar() < 0.55 && vale(p) && campo(p) {
            todos.push(Animal::nuevo(Especie::Liebre, p, 0.0, 20_000));
        }
    }
    for (p, mut d) in rejilla(ENTRE_LAGARTIJAS, 4) {
        let piedra = mapa.zona_en(p.0, p.1).is_some_and(|z| {
            matches!(
                z.id.as_str(),
                "piedra_poniente"
                    | "mirador"
                    | "galerias_viejas"
                    | "grietas_norte"
                    | "regreso"
                    | "borde_poniente"
            )
        });
        if d.tirar() < 0.45 && piedra && vale(p) {
            todos.push(Animal::nuevo(Especie::Lagartija, p, 0.0, 20_001));
        }
    }
    let mut antes: Vec<P> = Vec::new();
    // Una cada tantas flores, y no en la de al lado.
    for f in &sitios.flores {
        let mut d = Dado::nuevo(f.0 as i32, f.1 as i32, 5);
        if d.tirar() < 0.3 && antes.iter().all(|a| lejos(*a, *f) > 95.0) {
            antes.push(*f);
            let color = (d.tirar() * 2.0) as u8;
            todos.push(Animal::nuevo(Especie::Mariposa(color), *f, 0.0, 20_002));
        }
    }
    antes.clear();
    for a in &sitios.agua {
        if antes.iter().any(|q| lejos(*q, *a) < 70.0) {
            continue;
        }
        antes.push(*a);
        let mut d = Dado::nuevo(a.0 as i32, a.1 as i32, 6);
        for _ in 0..2 {
            let p = (a.0 + d.de(-34.0, 34.0), a.1 + d.de(4.0, 26.0));
            if vale(p) {
                todos.push(Animal::nuevo(Especie::Rana, p, 0.0, 20_003));
            }
        }
        if d.tirar() < 0.7 {
            todos.push(Animal::nuevo(Especie::Libelula, *a, 0.0, 20_004));
        }
    }
    for l in &sitios.lumbres {
        for k in 0..2 {
            let p = (l.pie.0 + k as f32 * 5.0, l.pie.1);
            todos.push(Animal::nuevo(Especie::Polilla, p, l.alto, 20_005));
        }
    }
    for (x0, y0, x1, y1) in &sitios.franjas {
        for (p, mut d) in rejilla(88.0, 7) {
            let dentro = p.0 > *x0 && p.0 < *x1 && p.1 > *y0 && p.1 < *y1;
            if dentro && d.tirar() < 0.6 && mapa.caminable(p.0, p.1) {
                todos.push(Animal::nuevo(Especie::Escarabajo, p, 0.0, 20_006));
            }
        }
    }
    todos
}

// --- los que cruzan alto ------------------------------------------------------

/// Un bando que cruza en punta de flecha, muy por encima de los tejados.
#[derive(Debug, Clone, PartialEq)]
pub struct Travesia {
    /// Cuánto falta para la próxima.
    espera: f32,
    /// Dónde va el que guía y hacia dónde, mientras cruzan.
    guia: Option<(P, P)>,
    dado: Dado,
    pub cuantos: usize,
}

/// Lo que se abre la punta por cada puesto, en px: hacia atrás y al lado.
const PUNTA: P = (26.0, 19.0);
const CRUZAN_A: f32 = 105.0;

impl Default for Travesia {
    fn default() -> Self {
        Travesia {
            espera: 7.0,
            guia: None,
            dado: Dado::nuevo(4, 96, 11),
            cuantos: 0,
        }
    }
}

impl Travesia {
    /// Avanza. `ventana` es lo que se ve; `sale` dice si es hora de volar.
    pub fn vivir(&mut self, ventana: (f32, f32, f32, f32), sale: bool, dt: f32) {
        let (x0, y0, x1, y1) = ventana;
        let centro = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
        let radio = (x1 - x0).hypot(y1 - y0) / 2.0 + 60.0;
        if let Some((p, v)) = &mut self.guia {
            p.0 += v.0 * dt;
            p.1 += v.1 * dt;
            // Se acaba cuando el último ya salió del cuadro y se alejan.
            let cola = self.cuantos.div_ceil(2) as f32 * 33.0;
            let hacia = (p.0 - centro.0) * v.0 + (p.1 - centro.1) * v.1;
            if hacia > 0.0 && lejos(*p, centro) > radio + cola {
                self.guia = None;
                self.espera = self.dado.de(26.0, 70.0);
            }
            return;
        }
        self.espera -= dt;
        if self.espera > 0.0 || !sale {
            return;
        }
        self.cuantos = 4 + (self.dado.tirar() * 4.0) as usize;
        // De lado a lado, algo en cuesta; unas veces a oriente y otras no.
        let mut a = self.dado.de(-0.45, 0.45);
        if self.dado.tirar() < 0.5 {
            a += std::f32::consts::PI;
        }
        let v = (a.cos() * CRUZAN_A, a.sin() * CRUZAN_A);
        let lado = self.dado.de(-0.5, 0.5) * (y1 - y0);
        let p = (
            centro.0 - a.cos() * radio - a.sin() * lado,
            centro.1 - a.sin() * radio + a.cos() * lado,
        );
        self.guia = Some((p, v));
    }

    /// Dónde va el de un puesto (0 es el que guía) y hacia dónde mira, en
    /// radianes con la y hacia abajo.
    pub fn puesto(&self, i: usize, t: f32) -> Option<(P, f32)> {
        let (p, v) = self.guia?;
        if i >= self.cuantos {
            return None;
        }
        let a = v.1.atan2(v.0);
        let fila = i.div_ceil(2) as f32;
        let lado = if i.is_multiple_of(2) { 1.0 } else { -1.0 };
        let (s, c) = a.sin_cos();
        let atras = fila * PUNTA.0 + 3.0 * (t * 0.7 + i as f32 * 1.9).sin();
        let al_lado = lado * fila * PUNTA.1 + 3.0 * (t * 0.5 + i as f32 * 2.7).cos();
        Some((
            (p.0 - c * atras - s * al_lado, p.1 - s * atras + c * al_lado),
            a,
        ))
    }
}

// --- el perro de Joel ---------------------------------------------------------

/// El perro de tres patas que Joel sacó de una galería inundada. Va donde va
/// él; si Joel está en una casa, lo espera echado junto a la puerta.
#[derive(Debug, Clone, PartialEq)]
pub struct Perro {
    pub pos: P,
    pub derecha: bool,
    pub anda: bool,
    /// Falso hasta que se sabe dónde está Joel.
    pub esta: bool,
    parado: f32,
    andado: f32,
    t: f32,
    dado: Dado,
    camino: Vec<P>,
    a_donde: P,
}

impl Default for Perro {
    fn default() -> Self {
        Perro {
            pos: (0.0, 0.0),
            derecha: true,
            anda: false,
            esta: false,
            parado: 0.0,
            andado: 0.0,
            t: 0.0,
            dado: Dado::nuevo(3, 3, 3),
            camino: Vec::new(),
            a_donde: (0.0, 0.0),
        }
    }
}

/// Lo que se separa de Joel sin ir detrás, y dónde se le pone.
const SUELTO: f32 = 58.0;
const JUNTO: f32 = 32.0;
const TROTA_A: f32 = 135.0;
/// A partir de aquí no ha podido seguirlo: Joel se fue sin que se le viera.
const PERDIDO: f32 = 620.0;

impl Perro {
    /// `joel` es dónde pisa; `quien`, dónde está el narrador.
    pub fn vivir(&mut self, mapa: &Mapa, joel: P, quien: P, se_ve: impl Fn(P) -> bool, dt: f32) {
        self.t += dt;
        let lado = if self.pos.0 >= joel.0 { JUNTO } else { -JUNTO };
        let a_su_lado = |lado: f32| {
            let p = (joel.0 + lado, joel.1 + 7.0);
            if mapa.caminable(p.0, p.1) {
                p
            } else {
                mapa.caminable_cerca(joel.0 - lado, joel.1 + 7.0)
            }
        };
        let d = lejos(self.pos, joel);
        // Sin testigos, ya está con él.
        if !self.esta || d > PERDIDO || (d > SUELTO * 2.0 && !se_ve(self.pos) && !se_ve(joel)) {
            self.pos = a_su_lado(lado);
            self.derecha = joel.0 > self.pos.0;
            self.esta = true;
            self.anda = false;
            self.camino.clear();
            return;
        }
        if self.anda {
            // Joel se movió: se busca otro camino.
            if lejos(self.a_donde, joel) > JUNTO * 2.0 {
                self.ir_a(mapa, a_su_lado(lado));
            }
        } else if d > SUELTO {
            self.ir_a(mapa, a_su_lado(lado));
        }
        if !self.anda {
            self.parado += dt;
            // Si se acerca alguien de la casa, lo mira.
            let hacia = if lejos(quien, self.pos) < 90.0 {
                quien
            } else {
                joel
            };
            if (hacia.0 - self.pos.0).abs() > 6.0 {
                self.derecha = hacia.0 > self.pos.0;
            }
            return;
        }
        // Cuanto más atrás se queda, más aprieta.
        let mut resta = (TROTA_A + (d - SUELTO).max(0.0) * 0.8).min(300.0) * dt;
        while resta > 0.0
            && let Some(&p) = self.camino.last()
        {
            let hasta = lejos(self.pos, p);
            if (p.0 - self.pos.0).abs() > 1.5 {
                self.derecha = p.0 > self.pos.0;
            }
            if hasta <= resta {
                self.pos = p;
                self.camino.pop();
            } else {
                self.pos = entre(self.pos, p, resta / hasta);
            }
            self.andado += hasta.min(resta);
            resta -= hasta;
        }
        if self.camino.is_empty() {
            self.anda = false;
            self.parado = 0.0;
        }
    }

    fn ir_a(&mut self, mapa: &Mapa, a: P) {
        self.a_donde = a;
        self.camino = mapa
            .camino(self.pos, a)
            .unwrap_or_else(|| vec![self.pos, a]);
        self.camino.reverse();
        self.anda = !self.camino.is_empty();
        self.t = 0.0;
    }

    /// Qué dibujo le toca. `cerca` es si el narrador está a dos pasos.
    pub fn cuadro(&self, cerca: bool) -> &'static str {
        if self.anda {
            const PASO: [&str; 4] = ["anda_a", "anda_b", "anda_c", "anda_d"];
            return PASO[(self.andado / 8.0) as usize % 4];
        }
        let mueve = ((self.t * 5.0) as usize).is_multiple_of(2);
        // Contento de ver al narrador, aunque estuviera echado.
        if cerca {
            return if mueve { "cola" } else { "sentado" };
        }
        match self.parado {
            p if p < 1.6 => "huele",
            p if p < 9.0 => {
                if self.t % 4.0 < 0.9 && mueve {
                    "cola"
                } else {
                    "sentado"
                }
            }
            _ if self.t % 6.5 < 0.5 => "echado_oreja",
            _ => "echado",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mapa::{Mapa, leer_rincones, leer_zonas};

    const DT: f32 = 1.0 / 30.0;
    const DE_DIA: Cielo = Cielo {
        hora: 11.0,
        tiempo: Tiempo::Templado,
    };

    fn valle() -> Mapa {
        let zonas = include_str!("../../../assets/mapas/valle_c0/zonas.ron");
        let rincones = include_str!("../../../assets/mapas/valle_c0/rincones.ron");
        let rejilla = include_bytes!("../../../assets/mapas/valle_c0/rejilla.bin");
        Mapa::nuevo(
            leer_zonas(zonas).unwrap(),
            leer_rincones(rincones).unwrap(),
            8,
            rejilla.to_vec(),
        )
        .unwrap()
    }

    fn ventana_en(c: P) -> (f32, f32, f32, f32) {
        (c.0 - 290.0, c.1 - 165.0, c.0 + 290.0, c.1 + 165.0)
    }

    fn entorno<'a>(mapa: &'a Mapa, centro: P, quien: Paso, perchas: &'a [Percha]) -> Entorno<'a> {
        Entorno {
            mapa,
            ventana: ventana_en(centro),
            cielo: DE_DIA,
            narrador: quien,
            parado: if quien.anda { 0.0 } else { 9.0 },
            otros: &[],
            perchas,
            dt: DT,
        }
    }

    const NADIE: Paso = Paso {
        donde: (-9000.0, -9000.0),
        anda: false,
    };

    /// Comprueba que a la vista ni salta ni aparece ni desaparece de golpe.
    fn sin_golpes(antes: &Animal, ahora: &Animal, e: &Entorno) {
        let se_ve = |a: &Animal| {
            a.presencia > 0.0 && !(e.fuera(a.pos, 0.0) && e.fuera((a.pos.0, a.pos.1 - a.alto), 0.0))
        };
        if se_ve(antes) || se_ve(ahora) {
            let cambio = (antes.presencia - ahora.presencia).abs();
            assert!(cambio <= DT / 0.35 + 1e-3, "{antes:?}\n{ahora:?}");
        }
        if se_ve(antes) && se_ve(ahora) {
            assert!(lejos(antes.pos, ahora.pos) < 16.0, "{antes:?}\n{ahora:?}");
            assert!(
                (antes.alto - ahora.alto).abs() < 14.0,
                "{antes:?}\n{ahora:?}"
            );
        }
    }

    #[test]
    fn cada_uno_sale_a_su_hora() {
        let a = |hora, tiempo| Cielo { hora, tiempo };
        let dia = a(12.0, Tiempo::Templado);
        let noche = a(23.0, Tiempo::Templado);
        for i in 0..=10 {
            let s = i as f32 / 10.0;
            assert!(Especie::Pajaro(0).sale(dia, s) && !Especie::Pajaro(0).sale(noche, s));
            assert!(Especie::Polilla.sale(noche, s) && !Especie::Polilla.sale(dia, s));
            assert!(Especie::Liebre.sale(a(7.5, Tiempo::Bruma), s));
            assert!(Especie::Rana.sale(a(12.0, Tiempo::Gotea), s) && !Especie::Rana.sale(dia, s));
            assert!(!Especie::Mariposa(0).sale(a(12.0, Tiempo::Alta), s));
        }
        // Al anochecer no se van todos a la vez.
        let quedan = |h| {
            (0..100)
                .filter(|i| Especie::Pajaro(0).sale(a(h, Tiempo::Templado), *i as f32 / 100.0))
                .count()
        };
        assert!(quedan(19.0) == 100 && quedan(20.2) == 0);
        assert!((20..80).contains(&quedan(19.6)));
    }

    #[test]
    fn corriendo_se_espantan_y_quieto_se_dejan_ver() {
        let mapa = valle();
        let casa = mapa.caminable_cerca(740.0, 1230.0);
        let mut a = Animal::nuevo(Especie::Pajaro(0), casa, 0.0, 1);
        // Llega sin que se le vea, y se posa.
        a.vivir(&entorno(&mapa, (casa.0 + 3000.0, casa.1), NADIE, &[]));
        assert_eq!((a.presencia, a.pos), (1.0, casa));
        // Alguien parado a cuarenta pasos no lo mueve en un minuto.
        let quieto = Paso {
            donde: (casa.0 + 60.0, casa.1),
            anda: false,
        };
        for _ in 0..1800 {
            let antes = a.clone();
            let e = entorno(&mapa, casa, quieto, &[]);
            assert!(!a.vivir(&e));
            sin_golpes(&antes, &a, &e);
        }
        assert!(lejos(a.pos, casa) < 60.0);
        // Pero si pasa andando al lado, vuela, y a la vista no se esfuma.
        let corre = Paso {
            donde: (a.pos.0 - 30.0, a.pos.1),
            anda: true,
        };
        assert!(a.vivir(&entorno(&mapa, casa, corre, &[])));
        let mut se_fue = false;
        for _ in 0..300 {
            let antes = a.clone();
            let e = entorno(&mapa, casa, corre, &[]);
            a.vivir(&e);
            sin_golpes(&antes, &a, &e);
            se_fue |= a.presencia == 0.0;
        }
        assert!(se_fue);
        // Y cuando ya no hay nadie, vuelve a su sitio volando.
        for _ in 0..1200 {
            let antes = a.clone();
            let e = entorno(&mapa, casa, NADIE, &[]);
            a.vivir(&e);
            sin_golpes(&antes, &a, &e);
        }
        assert!(a.posado() || a.presencia == 1.0);
        assert!(lejos(a.pos, casa) < 60.0);
    }

    #[test]
    fn el_bando_se_levanta_junto() {
        let casa = (740.0, 1230.0);
        let mapa = valle();
        let mut a = Animal::nuevo(Especie::Pajaro(1), casa, 0.0, 4);
        a.vivir(&entorno(&mapa, (casa.0 + 3000.0, casa.1), NADIE, &[]));
        a.oir((casa.0 + 50.0, casa.1));
        for _ in 0..15 {
            a.vivir(&entorno(&mapa, casa, NADIE, &[]));
        }
        assert!(matches!(a.estado, Estado::Vuela { .. }));
    }

    #[test]
    fn nadie_aparece_de_golpe_en_todo_un_dia() {
        let mapa = valle();
        let sitios = Sitios {
            flores: vec![(760.0, 1300.0), (640.0, 1180.0)],
            agua: vec![(800.0, 1250.0)],
            lumbres: vec![Percha {
                pie: (700.0, 1200.0),
                alto: 20.0,
            }],
            perchas: vec![Percha {
                pie: (650.0, 1100.0),
                alto: 90.0,
            }],
            franjas: vec![(2250.0, 1120.0, 2700.0, 1640.0)],
        };
        let mut todos = poblar(&mapa, &sitios, |_| false);
        for a in &mut todos {
            a.olvidar();
        }
        let mut t = 0.0_f32;
        // El narrador va y viene por el camino del lindero mientras pasan
        // las horas: primero, cerca de la plaza; luego, por el terreno.
        while t < 260.0 {
            let k = t / 260.0;
            let x = 700.0 + 1800.0 * k + 60.0 * (t * 0.7).sin();
            let y = 1290.0 + 180.0 * (k * 3.0).sin();
            let tiempo = [Tiempo::Templado, Tiempo::Gotea, Tiempo::Alta, Tiempo::Seco]
                [(k * 7.9) as usize % 4];
            let e = Entorno {
                cielo: Cielo {
                    hora: 5.0 + 18.5 * k,
                    tiempo,
                },
                ..entorno(
                    &mapa,
                    (x, y),
                    Paso {
                        donde: (x, y),
                        anda: true,
                    },
                    &sitios.perchas,
                )
            };
            for a in &mut todos {
                if !a.a_mano(e.ventana) {
                    if a.presencia > 0.0 {
                        a.olvidar();
                    }
                    continue;
                }
                let antes = a.clone();
                a.vivir(&e);
                sin_golpes(&antes, a, &e);
                if a.presencia > 0.0 {
                    assert!(!a.cuadro().is_empty());
                }
            }
            t += DT;
        }
    }

    #[test]
    fn hay_de_todo_y_no_demasiado() {
        let mapa = valle();
        let sitios = Sitios::default();
        let todos = poblar(&mapa, &sitios, |_| false);
        let cuantos = |f: fn(&Especie) -> bool| todos.iter().filter(|a| f(&a.especie)).count();
        let pajaros = cuantos(|e| matches!(e, Especie::Pajaro(_)));
        assert!((60..260).contains(&pajaros), "{pajaros} pájaros");
        let liebres = cuantos(|e| *e == Especie::Liebre);
        assert!((4..20).contains(&liebres), "{liebres} liebres");
        let lagartijas = cuantos(|e| *e == Especie::Lagartija);
        assert!((4..30).contains(&lagartijas), "{lagartijas} lagartijas");
        for a in &todos {
            assert!(mapa.caminable(a.casa.0.0, a.casa.0.1));
        }
        // Y siempre los mismos.
        assert_eq!(todos, poblar(&mapa, &sitios, |_| false));
    }

    #[test]
    fn el_bando_alto_cruza_entero_y_descansa() {
        let mut v = Travesia::default();
        let ventana = ventana_en((1000.0, 1000.0));
        let (x0, y0, x1, y1) = ventana;
        let dentro = |p: P| p.0 > x0 && p.0 < x1 && p.1 > y0 && p.1 < y1;
        let (mut cruces, mut vistos, mut volaba) = (0, 0, false);
        for i in 0..(30.0 * 300.0) as usize {
            let t = i as f32 * DT;
            let antes = volaba;
            v.vivir(ventana, true, DT);
            volaba = v.puesto(0, t).is_some();
            if volaba && !antes {
                cruces += 1;
                // Nadie nace dentro del cuadro.
                for i in 0..v.cuantos {
                    assert!(!dentro(v.puesto(i, t).unwrap().0));
                }
            }
            vistos += (0..9)
                .filter_map(|i| v.puesto(i, t))
                .filter(|p| dentro(p.0))
                .count();
        }
        assert!((3..12).contains(&cruces), "{cruces}");
        assert!(vistos > 100);
        // De noche no sale nadie nuevo.
        let mut v = Travesia::default();
        for _ in 0..6000 {
            v.vivir(ventana, false, DT);
        }
        assert_eq!(v.puesto(0, 0.0), None);
    }

    #[test]
    fn el_perro_va_con_joel_y_nunca_da_saltos() {
        let mapa = valle();
        let mut joel = mapa.caminable_cerca(640.0, 1250.0);
        let mut p = Perro::default();
        p.vivir(&mapa, joel, (0.0, 0.0), |_| true, DT);
        assert!(p.esta && lejos(p.pos, joel) < SUELTO);
        let hasta = mapa.caminable_cerca(1000.0, 1352.0);
        let mut camino = mapa.camino(joel, hasta).unwrap();
        camino.reverse();
        for _ in 0..600 {
            if let Some(&a) = camino.last() {
                let d = lejos(joel, a);
                let k = 120.0 * DT;
                joel = if d <= k { a } else { entre(joel, a, k / d) };
                if d <= k {
                    camino.pop();
                }
            }
            let antes = p.pos;
            p.vivir(&mapa, joel, (0.0, 0.0), |_| true, DT);
            assert!(lejos(antes, p.pos) <= 300.0 * DT + 0.01);
            assert!(lejos(p.pos, joel) < 200.0);
        }
        assert!(!p.anda && lejos(p.pos, joel) <= SUELTO);
        // Al rato se echa; si el narrador se acerca, mueve la cola.
        assert!(p.cuadro(false).starts_with("echado"));
        assert!(["cola", "sentado"].contains(&p.cuadro(true)));
        // Si Joel se fue a otra hoja sin que se viera, aparece a su lado.
        p.vivir(&mapa, (joel.0 + 900.0, joel.1), (0.0, 0.0), |_| false, DT);
        assert!(!p.anda);
    }
}
