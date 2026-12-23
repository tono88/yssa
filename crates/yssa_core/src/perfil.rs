//! Movimiento de perfil: las grietas y galerías se recorren de lado.
//!
//! Lógica pura y de paso fijo, para probarla sin ventana: gravedad, salto
//! (con un instante de gracia al dejar el borde), plataformas macizas,
//! pasarelas que se atraviesan desde abajo y cuerdas por las que se sube y
//! se baja. No hay combate ni caídas que maten: caerse cuesta tiempo, nada
//! más. Las unidades son px del nivel, con la y hacia arriba.

use serde::Deserialize;

/// Un rectángulo del nivel: esquina de abajo a la izquierda y tamaño.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Caja {
    pub x: f32,
    pub y: f32,
    pub ancho: f32,
    pub alto: f32,
}

impl Caja {
    pub const fn nueva(x: f32, y: f32, ancho: f32, alto: f32) -> Caja {
        Caja { x, y, ancho, alto }
    }

    fn derecha(&self) -> f32 {
        self.x + self.ancho
    }

    fn arriba(&self) -> f32 {
        self.y + self.alto
    }

    fn toca(&self, otra: &Caja) -> bool {
        self.x < otra.derecha()
            && otra.x < self.derecha()
            && self.y < otra.arriba()
            && otra.y < self.arriba()
    }
}

/// Una cuerda o escalera: se sube y se baja por ella entre dos alturas.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Cuerda {
    pub x: f32,
    pub abajo: f32,
    pub arriba: f32,
    /// Una cuerda de oficio: solo la usa quien tiene el saber de la región
    /// (`Escenario::oficio`).
    #[serde(default)]
    pub oficio: bool,
}

/// Un puente de cuerda: se pisa desde arriba como una pasarela, pero cuelga
/// entre dos puntos y se anda por su curva. No deja caer a quien lo cruza.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Puente {
    pub de: (f32, f32),
    pub a: (f32, f32),
    /// Cuánto cuelga en el centro, en px.
    #[serde(default)]
    pub comba: f32,
}

impl Puente {
    /// La altura de las tablas en `x`, si el puente pasa por ahí.
    pub fn altura(&self, x: f32) -> Option<f32> {
        let (x0, x1) = (self.de.0.min(self.a.0), self.de.0.max(self.a.0));
        if x < x0 || x > x1 || x1 <= x0 {
            return None;
        }
        let t = (x - self.de.0) / (self.a.0 - self.de.0);
        Some(self.de.1 + (self.a.1 - self.de.1) * t - self.comba * 4.0 * t * (1.0 - t))
    }
}

/// A cuánto del cuerpo puede quedar una cuerda para agarrarla: con margen,
/// para no pedir puntería.
const AGARRE: f32 = 12.0;

/// Lo que se sube de un paso sin saltar: el desnivel de un puente.
const ESCALON: f32 = 16.0;

/// Una región de perfil: lo que se pisa y por donde se trepa.
#[derive(Debug, Clone, PartialEq, Deserialize, Default)]
pub struct Nivel {
    /// Roca: no se atraviesa por ningún lado.
    #[serde(default)]
    pub macizos: Vec<Caja>,
    /// Pasarelas: se pisan desde arriba y se atraviesan desde abajo.
    #[serde(default)]
    pub pasarelas: Vec<Caja>,
    #[serde(default)]
    pub cuerdas: Vec<Cuerda>,
    #[serde(default)]
    pub puentes: Vec<Puente>,
}

pub fn leer(texto: &str) -> Result<Nivel, ron::error::SpannedError> {
    ron::from_str(texto)
}

/// Un secreto de sala y dónde hay que ponerse para verlo.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Secreto {
    /// El id del descubrimiento del guion.
    pub id: String,
    /// Los pies de quien lo mira, en px del dibujo.
    pub sitio: (f32, f32),
    /// Dónde va el ancla de su dibujo, si no es en el mismo sitio (por
    /// ejemplo, un clavo en la pared).
    #[serde(default)]
    pub pieza: Option<(f32, f32)>,
}

/// Algo que se puede mirar de cerca en la pared: no es un secreto ni
/// cambia nada, solo dice una línea cada vez que se mira.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Lectura {
    pub id: String,
    /// Los pies de quien lo mira, en px del dibujo.
    pub sitio: (f32, f32),
    /// Lo que se dice al mirarlo: una línea por vez, en ronda.
    pub lineas: Vec<String>,
    /// Queda bajo el agua alta: solo se lee con el agua baja.
    #[serde(default)]
    pub con_agua_baja: bool,
}

/// Para leer una pared basta pasar por delante.
const CERCA_DE_UNA_LECTURA: f32 = 44.0;

/// Hay que estar casi encima de un secreto para verlo.
const CERCA_DE_UN_SECRETO: f32 = 30.0;

/// Una región de perfil lista para jugar: el nivel, por dónde se entra y
/// se sale, y dónde está su cámara.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Escenario {
    /// La región del mundo a la que pertenece (id de la progresión).
    pub region: String,
    /// La puerta del mundo por la que se entra: su boca.
    pub puerta: String,
    /// La cámara de la progresión que hay dentro, si hay alguna.
    #[serde(default)]
    pub camara_id: Option<String>,
    pub ancho: f32,
    pub alto: f32,
    /// Dónde está la boca en el mapa cenital, en px del mapa pintado.
    pub boca_en_el_mapa: (f32, f32),
    /// Dónde aparece el narrador al bajar (los pies).
    pub entrada: (f32, f32),
    /// Desde dónde se vuelve a subir.
    pub boca: Caja,
    /// Los pies de quien mira por la cámara, si la región tiene una.
    #[serde(default)]
    pub camara: Option<(f32, f32)>,
    /// El cuerpo del narrador a la escala de este dibujo.
    #[serde(default)]
    pub andar: Andar,
    /// El saber (habilidad de la progresión) que piden las cuerdas de
    /// oficio de esta región.
    #[serde(default)]
    pub oficio: Option<String>,
    /// Quién enseña ese saber aquí dentro y dónde espera (los pies); y
    /// adónde se va cuando el narrador ya ha mirado por la cámara.
    #[serde(default)]
    pub maestro: Option<Maestro>,
    /// Secretos de sala (#76): rincones fuera del camino con algo pequeño
    /// que encontrar. Son descubrimientos del guion; aquí solo va el sitio.
    #[serde(default)]
    pub secretos: Vec<Secreto>,
    /// Lo que hay escrito o pintado en las paredes y se mira de cerca.
    #[serde(default)]
    pub lecturas: Vec<Lectura>,
    /// El agua de un nivel inundado, si lo hay.
    #[serde(default)]
    pub agua: Option<Agua>,
    /// La bomba que la baja: dónde se acciona (los pies) y el eje de su palanca.
    #[serde(default)]
    pub bomba: Option<Bomba>,
    /// La balsa que cruza el agua alta: dónde está amarrada y su ancho.
    #[serde(default)]
    pub balsa: Option<Balsa>,
    /// Un puente que está partido hasta que alguien lo rehace: cuál es (su
    /// puesto en `nivel.puentes`) y las dos mitades que quedan colgando.
    #[serde(default)]
    pub rota: Option<Rota>,
    /// Argollas donde se puede tender una cuerda propia: desde entonces
    /// queda ahí y ahorra la vuelta.
    #[serde(default)]
    pub argollas: Vec<Argolla>,
    /// Pasos a otra región de perfil.
    #[serde(default)]
    pub pasos: Vec<Pasadizo>,
    /// Otras salidas al mapa, que se abren desde dentro.
    #[serde(default)]
    pub salidas: Vec<Salida>,
    pub nivel: Nivel,
}

/// Una argolla clavada en lo alto. La cuerda se echa desde abajo, que es
/// adonde se llega dando la vuelta.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Argolla {
    pub id: String,
    pub x: f32,
    pub abajo: f32,
    pub arriba: f32,
}

/// Un paso entre dos regiones de perfil. Cada región escribe su extremo,
/// con el mismo `id`; `abre` dice desde qué lado se puede abrir la primera
/// vez.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Pasadizo {
    pub id: String,
    /// Los pies de quien está delante.
    pub sitio: (f32, f32),
    /// La región a la que lleva y dónde se aparece en ella.
    pub a: String,
    pub llega: (f32, f32),
    #[serde(default)]
    pub abre: bool,
    pub nombre: String,
}

/// Una salida al mapa que solo se abre desde dentro: después, también se
/// entra por ella.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Salida {
    pub id: String,
    pub sitio: (f32, f32),
    pub en_el_mapa: (f32, f32),
    pub nombre: String,
}

/// A qué distancia se alcanza una argolla, un paso o una salida.
const CERCA_DE_UN_ATAJO: f32 = 26.0;

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Rota {
    pub puente: usize,
    pub mitades: Vec<Puente>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Maestro {
    pub quien: String,
    pub espera: (f32, f32),
    pub despues: (f32, f32),
}

/// El agua de un nivel inundado, en px del dibujo con la y hacia arriba.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Agua {
    pub x0: f32,
    pub x1: f32,
    /// La superficie con el agua alta y con el agua baja.
    pub alta: f32,
    pub baja: f32,
    /// La línea oscura de la pared hasta donde sube: lo que enseña Mara
    /// («mira la pared, no el agua»).
    pub mancha: f32,
}

impl Agua {
    /// La superficie para un nivel de 0 (baja) a 1 (alta).
    pub fn superficie(&self, nivel: f32) -> f32 {
        self.baja + (self.alta - self.baja) * nivel.clamp(0.0, 1.0)
    }

    /// ¿Cubre el agua a quien tiene los pies en `c`? Con el agua por
    /// encima de la cintura no se pasa: se sale empapado.
    pub fn cubre(&self, c: &Cuerpo, a: &Andar, nivel: f32) -> bool {
        c.x > self.x0 && c.x < self.x1 && self.superficie(nivel) - c.y > a.alto * 0.6
    }

    /// ¿Va vadeando? Los pies dentro del agua, sin que lo cubra.
    pub fn vadea(&self, c: &Cuerpo, a: &Andar, nivel: f32) -> bool {
        c.x > self.x0 && c.x < self.x1 && self.superficie(nivel) > c.y && !self.cubre(c, a, nivel)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Bomba {
    pub x: f32,
    pub y: f32,
    pub eje: (f32, f32),
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Balsa {
    /// El centro de la balsa amarrada, a lo largo del agua.
    pub x: f32,
    pub ancho: f32,
}

pub fn leer_escenario(texto: &str) -> Result<Escenario, ron::error::SpannedError> {
    ron::from_str(texto)
}

impl Escenario {
    pub fn en_la_boca(&self, c: &Cuerpo) -> bool {
        self.boca.toca(&Caja::nueva(c.x - 1.0, c.y, 2.0, 2.0))
    }

    /// El nivel tal como está para el narrador: sin las cuerdas de oficio
    /// si no tiene el saber, y con el puente partido si nadie lo ha rehecho.
    pub fn nivel_para(&self, sabe: bool, rehecha: bool) -> Nivel {
        let mut nivel = if sabe {
            self.nivel.clone()
        } else {
            self.nivel.sin_oficio()
        };
        if let Some(rota) = self.rota.as_ref().filter(|_| !rehecha)
            && rota.puente < nivel.puentes.len()
        {
            nivel.puentes.remove(rota.puente);
            nivel.puentes.extend(rota.mitades.iter().copied());
        }
        nivel
    }

    /// ¿Está a mano un sitio? De pie en la misma terraza y a dos pasos.
    pub fn a_mano(&self, c: &Cuerpo, (x, y): (f32, f32)) -> bool {
        (c.x - x).abs() <= 80.0 && (c.y - y).abs() <= 24.0
    }

    /// El secreto que el cuerpo tiene delante, si está de pie junto a uno.
    fn junto_a(&self, c: &Cuerpo, (x, y): (f32, f32)) -> bool {
        c.en_suelo && (c.x - x).abs() <= CERCA_DE_UN_ATAJO && (c.y - y).abs() <= 12.0
    }

    /// La argolla bajo la que se está, de pie: desde ahí se echa la cuerda.
    pub fn argolla_a_mano(&self, c: &Cuerpo) -> Option<&Argolla> {
        self.argollas
            .iter()
            .find(|a| self.junto_a(c, (a.x, a.abajo)))
    }

    pub fn pasadizo_a_mano(&self, c: &Cuerpo) -> Option<&Pasadizo> {
        self.pasos.iter().find(|p| self.junto_a(c, p.sitio))
    }

    pub fn salida_a_mano(&self, c: &Cuerpo) -> Option<&Salida> {
        self.salidas.iter().find(|s| self.junto_a(c, s.sitio))
    }

    /// Las cuerdas que el narrador ha tendido aquí, según diga `tendida`.
    pub fn tendidas(&self, tendida: &dyn Fn(&str) -> bool) -> Vec<Cuerda> {
        self.argollas
            .iter()
            .filter(|a| tendida(&a.id))
            .map(|a| Cuerda {
                x: a.x,
                abajo: a.abajo,
                arriba: a.arriba,
                oficio: false,
            })
            .collect()
    }

    pub fn secreto_a_mano(&self, c: &Cuerpo) -> Option<&Secreto> {
        self.secretos.iter().find(|s| {
            c.en_suelo
                && (c.x - s.sitio.0).abs() <= CERCA_DE_UN_SECRETO
                && (c.y - s.sitio.1).abs() <= 24.0
        })
    }

    /// Lo que el cuerpo tiene delante para mirar de cerca, y su número.
    pub fn lectura_a_mano(&self, c: &Cuerpo, agua_baja: bool) -> Option<(usize, &Lectura)> {
        self.lecturas.iter().enumerate().find(|(_, l)| {
            c.en_suelo
                && (agua_baja || !l.con_agua_baja)
                && (c.x - l.sitio.0).abs() <= CERCA_DE_UNA_LECTURA
                && (c.y - l.sitio.1).abs() <= 24.0
        })
    }

    /// ¿Hay junto al cuerpo una cuerda de oficio?
    pub fn cuerda_de_oficio_cerca(&self, c: &Cuerpo) -> bool {
        self.nivel.cuerdas.iter().any(|q| {
            q.oficio && (c.x - q.x).abs() <= 30.0 && c.y >= q.abajo - 2.0 && c.y <= q.arriba + 2.0
        })
    }

    /// ¿Está en el zócalo de la cámara? Hay que estar de pie justo delante
    /// de su hueco: pararse cerca no basta.
    pub fn junto_a_la_camara(&self, c: &Cuerpo) -> bool {
        self.camara
            .is_some_and(|(x, y)| (c.x - x).abs() <= 26.0 && (c.y - y).abs() <= 24.0)
    }

    /// ¿Está en la terraza de la cámara, a unos pasos de ella?
    pub fn cerca_de_la_camara(&self, c: &Cuerpo) -> bool {
        self.camara
            .is_some_and(|(x, y)| (c.x - x).abs() <= 150.0 && (c.y - y).abs() <= 24.0)
    }
}

/// Cómo se mueve el narrador de perfil. Es el mismo en todas las regiones:
/// el viajero no cambia.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(default)]
pub struct Andar {
    pub velocidad: f32,
    pub gravedad: f32,
    pub salto: f32,
    pub trepar: f32,
    /// Tope de caída, para que no atraviese el suelo en un paso.
    pub caida_maxima: f32,
    /// Segundos tras dejar un borde en los que aún se puede saltar.
    pub gracia: f32,
    /// Segundos que se recuerda un salto pedido antes de tocar suelo: quien
    /// pulsa un pelo antes de caer salta igual, en cuanto pisa.
    pub memoria: f32,
    /// Tamaño del cuerpo (los pies en el centro de la base).
    pub ancho: f32,
    pub alto: f32,
    /// Cuánto tarda en coger y soltar el paso, en px/s². Cero: al instante.
    pub empuje: f32,
}

/// La zancada va a tantas veces el paso, durante tanto, y pide un respiro.
pub const ZANCADA: f32 = 2.6;
pub const ZANCADA_S: f32 = 0.17;
const RESPIRO_DE_ZANCADA: f32 = 0.45;
/// Tras tocar la pared, cuánto se puede tardar en apoyarse en ella.
const PARED_RECIENTE: f32 = 0.12;
/// Tras apoyarse, cuánto se va sin mando, para despegarse de la roca.
const SIN_MANDO: f32 = 0.16;
/// Quien suelta el salto pronto sube menos: se queda con esta parte.
const SALTO_CORTO: f32 = 0.5;

impl Default for Andar {
    fn default() -> Self {
        Andar {
            velocidad: 180.0,
            gravedad: 1500.0,
            salto: 560.0,
            trepar: 130.0,
            caida_maxima: 900.0,
            gracia: 0.1,
            memoria: 0.14,
            ancho: 22.0,
            alto: 52.0,
            empuje: 0.0,
        }
    }
}

impl Andar {
    /// Altura máxima de un salto, en px.
    pub fn altura_de_salto(&self) -> f32 {
        self.salto * self.salto / (2.0 * self.gravedad)
    }

    /// Lo más lejos que llega un salto en llano, en px.
    pub fn largo_de_salto(&self) -> f32 {
        self.velocidad * 2.0 * self.salto / self.gravedad
    }
}

/// Lo que pide quien juega en este paso.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Mando {
    /// De -1 (izquierda) a 1 (derecha).
    pub lado: f32,
    /// De -1 (bajar) a 1 (subir): para cuerdas y para dejarse caer de una pasarela.
    pub alto: f32,
    /// Acaba de pulsar saltar.
    pub saltar: bool,
    /// Ya no mantiene el salto: si aún sube, sube menos.
    pub suelta: bool,
    /// Acaba de pedir una zancada.
    pub zancada: bool,
    /// Lo que el narrador ha aprendido: la zancada (de andar el lindero) y
    /// el apoyo en la pared (de Joel).
    pub sabe_zancada: bool,
    pub sabe_apoyo: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Cuerpo {
    /// Los pies.
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub en_suelo: bool,
    pub en_cuerda: bool,
    /// Segundos desde que dejó de pisar.
    pub en_el_aire: f32,
    /// Lo que queda por recordar de un salto pedido en el aire.
    pub salto_pedido: f32,
    /// Hacia dónde mira: -1 o 1 (0 hasta que se mueve: vale por derecha).
    pub mira: f32,
    /// Lo que queda de la zancada en curso y hacia dónde va.
    pub zancada_s: f32,
    pub zancada_lado: f32,
    /// Lo que falta para poder dar otra.
    pub zancada_espera: f32,
    /// Ya dio la zancada de este salto: hasta pisar no hay otra.
    pub zancada_en_el_aire: bool,
    /// La última pared que tocó de lado (-1 a su izquierda, 1 a su derecha)
    /// y hace cuánto.
    pub pared: f32,
    pub pared_s: f32,
    /// La pared en la que se apoyó por última vez: no vale dos veces
    /// seguidas la misma, hay que pisar o cambiar de pared.
    pub apoyo_de: f32,
    /// Lo que queda sin mando tras apoyarse.
    pub sin_mando: f32,
}

impl Cuerpo {
    pub fn en(x: f32, y: f32) -> Cuerpo {
        Cuerpo {
            x,
            y,
            ..Default::default()
        }
    }

    fn caja(&self, a: &Andar) -> Caja {
        Caja::nueva(self.x - a.ancho / 2.0, self.y, a.ancho, a.alto)
    }
}

/// Paso fijo de la simulación, en segundos.
pub const PASO: f32 = 1.0 / 120.0;

impl Nivel {
    /// El mismo nivel para quien no tiene el saber: sin cuerdas de oficio.
    pub fn sin_oficio(&self) -> Nivel {
        Nivel {
            cuerdas: self.cuerdas.iter().copied().filter(|q| !q.oficio).collect(),
            ..self.clone()
        }
    }

    fn cuerda_en(&self, c: &Cuerpo, a: &Andar) -> Option<&Cuerda> {
        self.cuerdas.iter().find(|q| {
            (c.x - q.x).abs() <= a.ancho / 2.0 + AGARRE
                && c.y >= q.abajo - 2.0
                && c.y <= q.arriba + 2.0
        })
    }

    /// Avanza `dt` segundos en pasos fijos.
    pub fn avanzar(&self, cuerpo: &mut Cuerpo, mando: Mando, a: &Andar, dt: f32) {
        let pasos = (dt / PASO).ceil().clamp(1.0, 24.0) as usize;
        let h = dt / pasos as f32;
        let mut mando = mando;
        for _ in 0..pasos {
            self.paso(cuerpo, mando, a, h);
            // El salto y la zancada son pulsaciones: solo cuentan en el
            // primer paso.
            mando.saltar = false;
            mando.zancada = false;
        }
    }

    /// Una cuerda puede atravesar una losa. Quien la suelta con el cuerpo
    /// dentro de la roca sale por el lado más cercano: de pie encima si ya
    /// tenía los pies dentro, o colgando justo debajo si solo asomaba la
    /// cabeza. Sin esto, la roca lo escupía de lado hasta la pared.
    fn sacar_de_la_roca(&self, c: &mut Cuerpo, a: &Andar) {
        for m in &self.macizos {
            if c.caja(a).toca(m) {
                c.y = if c.y >= m.y { m.arriba() } else { m.y - a.alto };
            }
        }
    }

    /// Si el cuerpo pisa roca (no tablas), el sitio donde está: ahí se
    /// vuelve a poner a quien se cae. Un poco hacia dentro de la losa, para
    /// no reaparecer en el canto.
    pub fn suelo_firme(&self, c: &Cuerpo, a: &Andar) -> Option<(f32, f32)> {
        if !c.en_suelo {
            return None;
        }
        self.macizos
            .iter()
            .find(|m| (c.y - m.arriba()).abs() < 1.0 && c.x >= m.x && c.x <= m.derecha())
            .map(|m| {
                let dentro = a.ancho.min(m.ancho / 2.0);
                (c.x.clamp(m.x + dentro, m.derecha() - dentro), m.arriba())
            })
    }

    fn paso(&self, c: &mut Cuerpo, mando: Mando, a: &Andar, h: f32) {
        // Cuerdas: se agarran pidiendo subir o bajar junto a una.
        let colgaba = c.en_cuerda;
        if let Some(cuerda) = self.cuerda_en(c, a) {
            let quiere = mando.alto.abs() > 0.3;
            // En los extremos, pidiendo seguir, se suelta y pisa como
            // cualquiera; de lado, sin subir ni bajar, también se suelta.
            let al_pie = mando.alto < 0.0 && c.y <= cuerda.abajo + 1.0;
            let en_la_cima = mando.alto > 0.0 && c.y >= cuerda.arriba - 0.5;
            let de_lado = !quiere && mando.lado.abs() > 0.3;
            if (c.en_cuerda || quiere) && !al_pie && !en_la_cima && !de_lado {
                if mando.saltar {
                    c.salto_pedido = 0.0;
                    c.en_cuerda = false;
                    c.vy = a.salto * 0.7;
                } else {
                    c.en_cuerda = true;
                    c.salto_pedido = 0.0;
                    c.zancada_s = 0.0;
                    c.zancada_en_el_aire = false;
                    c.apoyo_de = 0.0;
                    c.x = cuerda.x;
                    c.vx = 0.0;
                    c.vy = 0.0;
                    c.y = (c.y + mando.alto.clamp(-1.0, 1.0) * a.trepar * h)
                        .clamp(cuerda.abajo, cuerda.arriba);
                    c.en_suelo = false;
                    c.en_el_aire = 0.0;
                    return;
                }
            }
            c.en_cuerda = false;
        } else {
            c.en_cuerda = false;
        }
        if colgaba {
            self.sacar_de_la_roca(c, a);
        }

        let lado = mando.lado.clamp(-1.0, 1.0);
        if lado != 0.0 {
            c.mira = lado.signum();
        }
        c.zancada_espera = (c.zancada_espera - h).max(0.0);
        c.pared_s += h;
        if mando.zancada
            && mando.sabe_zancada
            && c.zancada_espera <= 0.0
            && (c.en_suelo || !c.zancada_en_el_aire)
        {
            c.zancada_s = ZANCADA_S;
            c.zancada_lado = if c.mira < 0.0 { -1.0 } else { 1.0 };
            c.zancada_espera = RESPIRO_DE_ZANCADA;
            c.zancada_en_el_aire = !c.en_suelo;
        }
        let en_zancada = c.zancada_s > 0.0;
        if en_zancada {
            // La zancada va recta: ni cae ni sube mientras dura.
            c.zancada_s -= h;
            c.vx = c.zancada_lado * a.velocidad * ZANCADA;
            c.vy = c.vy.min(0.0).max(-a.gravedad * h);
            if c.zancada_s <= 0.0 {
                c.vx = c.zancada_lado * a.velocidad;
            }
        } else {
            let quiere = lado * a.velocidad;
            c.sin_mando = (c.sin_mando - h).max(0.0);
            if c.sin_mando > 0.0 {
                // Recién apoyado en la pared, el cuerpo va a donde iba.
            } else if a.empuje <= 0.0 {
                c.vx = quiere;
            } else {
                // En el aire se gobierna algo menos que pisando.
                let ritmo = a.empuje * if c.en_suelo { 1.0 } else { 0.7 } * h;
                c.vx += (quiere - c.vx).clamp(-ritmo, ritmo);
            }
        }
        // Apoyo en la pared: en el aire, pegado a la roca, un pie contra
        // ella y arriba. No vale dos veces seguidas la misma pared.
        if mando.saltar
            && mando.sabe_apoyo
            && !c.en_suelo
            && c.en_el_aire > a.gracia
            && c.pared_s <= PARED_RECIENTE
            && c.pared != 0.0
            && c.apoyo_de != c.pared
        {
            c.apoyo_de = c.pared;
            c.vy = a.salto * 0.92;
            c.vx = -c.pared * a.velocidad * 1.1;
            c.mira = -c.pared;
            c.sin_mando = SIN_MANDO;
            c.zancada_s = 0.0;
            c.salto_pedido = 0.0;
            c.en_el_aire = a.gracia + 1.0;
        } else {
            self.saltar_si_toca(c, mando, a, h);
        }
        if mando.suelta && !en_zancada && c.vy > a.salto * SALTO_CORTO && c.sin_mando <= 0.0 {
            c.vy = a.salto * SALTO_CORTO;
        }
        if !en_zancada {
            c.vy = (c.vy - a.gravedad * h).max(-a.caida_maxima);
        }
        self.mover_y_chocar(c, mando, a, h);
    }

    fn saltar_si_toca(&self, c: &mut Cuerpo, mando: Mando, a: &Andar, h: f32) {
        c.salto_pedido = if mando.saltar {
            a.memoria
        } else {
            (c.salto_pedido - h).max(0.0)
        };
        let pide = mando.saltar || c.salto_pedido > 0.0;
        if pide && (c.en_suelo || c.en_el_aire <= a.gracia) && c.vy <= 0.0 {
            // Una pulsación, un salto.
            c.salto_pedido = 0.0;
            c.vy = a.salto;
            c.en_suelo = false;
            c.en_el_aire = a.gracia + 1.0;
            c.zancada_s = 0.0;
        }
    }

    fn mover_y_chocar(&self, c: &mut Cuerpo, mando: Mando, a: &Andar, h: f32) {
        // Primero de lado: la roca frena.
        c.x += c.vx * h;
        let caja = c.caja(a);
        for m in &self.macizos {
            if caja.toca(m) {
                // Un reborde bajo se sube andando: así se pasa del puente
                // a la terraza sin tropezar.
                if c.vy <= 0.0 && m.arriba() - c.y <= ESCALON {
                    c.y = m.arriba();
                    c.vy = 0.0;
                    continue;
                }
                // Se sale por el lado por el que menos se ha metido, no por
                // el que dice la velocidad: quien pisa el borde de una losa
                // con un pie y echa a andar hacia fuera no la atraviesa.
                let por_la_izquierda = caja.derecha() - m.x;
                let por_la_derecha = m.derecha() - caja.x;
                c.x = if por_la_izquierda < por_la_derecha {
                    c.pared = 1.0;
                    m.x - a.ancho / 2.0
                } else {
                    c.pared = -1.0;
                    m.derecha() + a.ancho / 2.0
                };
                c.pared_s = 0.0;
                c.vx = 0.0;
                c.zancada_s = 0.0;
            }
        }

        // Luego en vertical: se pisa o se da con la cabeza.
        let antes = c.y;
        c.y += c.vy * h;
        let mut pisa = false;
        let caja = c.caja(a);
        for m in &self.macizos {
            if caja.toca(m) {
                if c.vy <= 0.0 {
                    c.y = m.arriba();
                    pisa = true;
                } else {
                    c.y = m.y - a.alto;
                }
                c.vy = 0.0;
            }
        }
        // Pasarelas: solo sostienen a quien venía de arriba y no pide bajar.
        let baja = mando.alto < -0.5;
        if c.vy <= 0.0 && !baja {
            let caja = c.caja(a);
            for p in &self.pasarelas {
                let cae_encima = antes >= p.arriba() - 0.01 && c.y <= p.arriba();
                if cae_encima && caja.x < p.derecha() && p.x < caja.derecha() {
                    c.y = p.arriba();
                    c.vy = 0.0;
                    pisa = true;
                }
            }
        }
        // Puentes: sostienen a quien viene de arriba o los va andando.
        if c.vy <= 0.0 {
            for p in &self.puentes {
                // Quien ya pisaba sigue pegado a las tablas cuesta abajo:
                // no va dando saltitos, y puede saltar desde el borde.
                let pegado = c.en_suelo && c.y - ESCALON <= p.altura(c.x).unwrap_or(f32::MIN);
                if let Some(tablas) = p.altura(c.x)
                    && (c.y <= tablas || pegado)
                    && antes >= tablas - ESCALON
                {
                    c.y = tablas;
                    c.vy = 0.0;
                    pisa = true;
                }
            }
        }
        c.en_suelo = pisa;
        c.en_el_aire = if pisa { 0.0 } else { c.en_el_aire + h };
        if pisa {
            c.zancada_en_el_aire = false;
            c.apoyo_de = 0.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Hallazgo del tester 1: de pie en la pasarela de arriba, junto a la
    /// terraza izquierda, derecha + abajo + salto mandaba el cuerpo a
    /// (489, −295), dentro de la pared.
    #[test]
    fn saltar_pisando_el_canto_de_una_losa_no_atraviesa_la_roca() {
        let e = leer_escenario(include_str!("../../../assets/mundo/grieta_norte.ron")).unwrap();
        let n = e.nivel_para(false, false);
        let mut c = Cuerpo::en(e.entrada.0, e.entrada.1);
        let pasos = [
            (8, -1.0, 0.0, false),
            (53, -1.0, -1.0, false),
            (1, 1.0, -1.0, true),
            (40, 0.0, 0.0, false),
        ];
        for (veces, lado, alto, saltar) in pasos {
            for _ in 0..veces {
                let antes = c;
                n.avanzar(
                    &mut c,
                    Mando {
                        lado,
                        alto,
                        saltar,
                        ..Default::default()
                    },
                    &e.andar,
                    1.0 / 60.0,
                );
                assert!(
                    (c.x - antes.x).abs() < 30.0 && (c.y - antes.y).abs() < 30.0,
                    "de {antes:?} a {c:?}"
                );
            }
        }
        assert!(c.y > 500.0 && c.x > 600.0, "{c:?}");
    }

    #[test]
    fn los_secretos_estan_en_suelo_firme_y_fuera_del_camino() {
        let e = leer_escenario(include_str!("../../../assets/mundo/grieta_norte.ron")).unwrap();
        let guion =
            crate::guion::leer(include_str!("../../../assets/guion/circulo_1.ron")).unwrap();
        assert!(!e.secretos.is_empty());
        let n = e.nivel_para(true, true);
        for s in &e.secretos {
            assert!(
                guion.descubrimientos.iter().any(|d| d.id == s.id),
                "{} no está en el guion",
                s.id
            );
            let mut c = Cuerpo::en(s.sitio.0, s.sitio.1);
            c.en_suelo = true;
            assert!(n.suelo_firme(&c, &e.andar).is_some(), "{}", s.id);
            assert_eq!(e.secreto_a_mano(&c).map(|x| &x.id), Some(&s.id));
            // Fuera del camino: ni cuerdas ni cámara al lado, y quien va
            // de la pasarela al torno no lo pisa.
            for q in &e.nivel.cuerdas {
                c.x = q.x;
                assert!(
                    e.secreto_a_mano(&c).is_none(),
                    "{} junto a una cuerda",
                    s.id
                );
            }
            if let Some((x, y)) = e.camara {
                let mut c = Cuerpo::en(x, y);
                c.en_suelo = true;
                assert!(e.secreto_a_mano(&c).is_none());
            }
        }
    }

    #[test]
    fn el_suelo_firme_es_la_roca_y_no_las_tablas() {
        let e = leer_escenario(include_str!("../../../assets/mundo/grieta_norte.ron")).unwrap();
        let n = e.nivel_para(true, false);
        // En la terraza del torno, sí; y nunca en el mismo canto.
        let mut c = Cuerpo::en(1195.0, 720.0);
        c.en_suelo = true;
        let (x, y) = n.suelo_firme(&c, &e.andar).unwrap();
        assert!(x >= 1193.0 + e.andar.ancho && y == 720.0, "{x} {y}");
        // En mitad de la pasarela, no.
        let mut c = Cuerpo::en(900.0, 640.0);
        c.en_suelo = true;
        assert_eq!(n.suelo_firme(&c, &e.andar), None);
        // En el aire, tampoco.
        assert_eq!(n.suelo_firme(&Cuerpo::en(1250.0, 720.0), &e.andar), None);
    }

    #[test]
    fn sin_el_saber_de_joel_no_se_baja_por_el_torno() {
        let e = leer_escenario(include_str!("../../../assets/mundo/grieta_norte.ron")).unwrap();
        assert_eq!(e.oficio.as_deref(), Some("rutas_y_cuerdas"));
        let torno = *e.nivel.cuerdas.iter().find(|c| c.oficio).unwrap();
        let cerrado = e.nivel.sin_oficio();
        assert_eq!(cerrado.cuerdas.len(), e.nivel.cuerdas.len() - 1);
        // De pie arriba del torno, pidiendo bajar: sin el saber no pasa nada.
        let baja = Mando {
            lado: 0.0,
            alto: -1.0,
            saltar: false,
            ..Default::default()
        };
        let mut c = Cuerpo::en(torno.x, torno.arriba);
        assert!(e.cuerda_de_oficio_cerca(&c));
        for _ in 0..120 {
            cerrado.avanzar(&mut c, baja, &e.andar, 1.0 / 60.0);
        }
        assert!((c.y - torno.arriba).abs() < 1.0 && !c.en_cuerda);
        for _ in 0..120 {
            e.nivel.avanzar(&mut c, baja, &e.andar, 1.0 / 60.0);
        }
        assert!(c.y < torno.arriba - 100.0);
        // Joel espera donde se llega sin su saber, y la cámara queda donde
        // no se llega sin él: de pie en una terraza, a un paso del torno.
        let m = e.maestro.as_ref().unwrap();
        assert_eq!(m.quien, "joel");
        assert!((m.espera.1 - torno.arriba).abs() < 1.0);
        assert!(e.a_mano(&Cuerpo::en(torno.x, torno.arriba), m.espera));
        assert!((m.despues.1 - torno.abajo).abs() < 1.0);
    }

    #[test]
    fn la_pasarela_rota_se_cruza_saltando_y_rehecha_andando() {
        let e = leer_escenario(include_str!("../../../assets/mundo/grieta_norte.ron")).unwrap();
        let rota = e.rota.clone().expect("la grieta tiene su pasarela rota");
        let (izquierda, derecha) = (rota.mitades[0], rota.mitades[1]);
        let hueco = (izquierda.a.0, derecha.de.0);
        assert!(hueco.1 - hueco.0 > 80.0 && hueco.1 - hueco.0 < 130.0);
        let partido = e.nivel_para(true, false);
        assert_eq!(partido.puentes.len(), e.nivel.puentes.len() + 1);
        let camara = e.camara.unwrap();
        // Anda hacia un lado y, si se le pide, salta al llegar al borde.
        let cruzar = |nivel: &Nivel, desde: f32, lado: f32, salta: bool| {
            let mut c = Cuerpo::en(desde, 600.0);
            let mut saltado = false;
            for _ in 0..600 {
                let al_borde = if lado < 0.0 {
                    c.x <= hueco.1 + 6.0
                } else {
                    c.x >= hueco.0 - 6.0
                };
                let saltar = salta && !saltado && c.en_suelo && al_borde;
                saltado |= saltar;
                let mando = Mando {
                    lado,
                    alto: 0.0,
                    saltar,
                    ..Default::default()
                };
                nivel.avanzar(&mut c, mando, &e.andar, 1.0 / 60.0);
            }
            c
        };
        // Desde la terraza del torno hacia la cámara.
        let sin_saltar = cruzar(&partido, 1150.0, -1.0, false);
        assert!(sin_saltar.y < 300.0, "sin saltar se cae: {sin_saltar:?}");
        let saltando = cruzar(&partido, 1150.0, -1.0, true);
        assert!(
            saltando.en_suelo && (saltando.y - camara.1).abs() < 2.0 && saltando.x < 560.0,
            "saltando se llega a la cámara: {saltando:?}"
        );
        // Y de vuelta, que nadie se quede encerrado del lado de la cámara.
        let de_vuelta = cruzar(&partido, 760.0, 1.0, true);
        assert!(
            de_vuelta.en_suelo && de_vuelta.x > 1200.0 && de_vuelta.y > 470.0,
            "se vuelve saltando: {de_vuelta:?}"
        );
        // Rehecha, se cruza andando.
        let andando = cruzar(&e.nivel_para(true, true), 1150.0, -1.0, false);
        assert!(andando.en_suelo && (andando.y - camara.1).abs() < 2.0);
    }

    #[test]
    fn soltar_la_cuerda_dentro_de_una_losa_no_expulsa_del_nivel() {
        let e = leer_escenario(include_str!("../../../assets/mundo/grieta_norte.ron")).unwrap();
        let torno = e.nivel.cuerdas.iter().find(|c| c.x > 1200.0).unwrap();
        // A cada altura de la cuerda, se suelta de lado o saltando.
        let mut y = torno.abajo + 2.0;
        while y < torno.arriba {
            for (lado, saltar) in [(-1.0, false), (1.0, false), (-1.0, true), (1.0, true)] {
                let mut c = Cuerpo {
                    en_cuerda: true,
                    ..Cuerpo::en(torno.x, y)
                };
                let mut mando = Mando {
                    lado,
                    alto: 0.0,
                    saltar,
                    ..Default::default()
                };
                for _ in 0..240 {
                    e.nivel.avanzar(&mut c, mando, &e.andar, 1.0 / 60.0);
                    mando.saltar = false;
                    assert!(
                        (480.0..=1420.0).contains(&c.x) && (-10.0..=1000.0).contains(&c.y),
                        "desde y={y} con lado={lado} y salto={saltar} acaba en ({}, {})",
                        c.x,
                        c.y
                    );
                }
            }
            y += 7.0;
        }
    }

    fn nivel() -> Nivel {
        Nivel {
            macizos: vec![
                // Suelo, un escalón y una pared.
                Caja::nueva(0.0, -40.0, 1000.0, 40.0),
                Caja::nueva(300.0, 0.0, 100.0, 80.0),
                Caja::nueva(700.0, 0.0, 40.0, 400.0),
            ],
            pasarelas: vec![Caja::nueva(480.0, 120.0, 140.0, 8.0)],
            cuerdas: vec![Cuerda {
                x: 650.0,
                abajo: 0.0,
                arriba: 300.0,
                oficio: false,
            }],
            ..Default::default()
        }
    }

    fn correr(n: &Nivel, c: &mut Cuerpo, mando: Mando, segundos: f32) {
        let a = Andar::default();
        let cuadros = (segundos * 60.0) as usize;
        for i in 0..cuadros {
            let m = Mando {
                saltar: mando.saltar && i == 0,
                ..mando
            };
            n.avanzar(c, m, &a, 1.0 / 60.0);
        }
    }

    const GRIETA: &str = include_str!("../../../assets/mundo/grieta_norte.ron");
    const GALERIAS: &str = include_str!("../../../assets/mundo/galerias_viejas.ron");

    #[test]
    fn en_las_galerias_viejas_se_baja_a_la_orilla_de_la_bomba_y_se_vuelve() {
        let e = leer_escenario(GALERIAS).unwrap();
        let lado = |l: f32| Mando {
            lado: l,
            ..Default::default()
        };
        let alto = |v: f32| Mando {
            alto: v,
            ..Default::default()
        };
        let [boca, pozo_alto, pozo_bajo] = e.nivel.cuerdas[..] else {
            panic!("tres cuerdas: la boca y dos escalas");
        };
        let bomba = e.bomba.unwrap();
        let junto_a = |x: f32| move |c: &Cuerpo| (c.x - x).abs() < 4.0 && c.en_suelo;
        // Las escalas cuelgan en medio de los pozos: se llega a ellas ya
        // sin suelo debajo, y se agarran al pedir subir o bajar.
        let en_el_pozo = |x: f32| move |c: &Cuerpo| (c.x - x).abs() < 4.0;

        let mut c = Cuerpo::en(e.entrada.0, e.entrada.1);
        c.en_cuerda = true;
        assert!(e.en_la_boca(&c), "{c:?}");
        // Cuerda de la boca abajo, galería de arriba hasta el pozo (pasando
        // la tabla sin caer), escala abajo.
        assert!(hasta(&e, &mut c, alto(-1.0), 8.0, |c| c.en_suelo), "{c:?}");
        assert!((c.y - boca.abajo).abs() < 1.0, "{c:?}");
        assert!(
            hasta(&e, &mut c, lado(1.0), 12.0, en_el_pozo(pozo_alto.x)),
            "{c:?}"
        );
        assert!(
            hasta(&e, &mut c, alto(-1.0), 8.0, |c| c.en_suelo
                && c.y < pozo_alto.abajo + 2.0),
            "{c:?}"
        );
        // Galería del medio hacia la izquierda hasta el otro pozo, y abajo.
        assert!(
            hasta(&e, &mut c, lado(-1.0), 12.0, en_el_pozo(pozo_bajo.x)),
            "{c:?}"
        );
        assert!(
            hasta(&e, &mut c, alto(-1.0), 8.0, |c| c.en_suelo
                && c.y < pozo_bajo.abajo + 2.0),
            "{c:?}"
        );
        // La bomba está en la orilla, antes del agua.
        assert!(hasta(&e, &mut c, lado(1.0), 6.0, junto_a(bomba.x)), "{c:?}");
        assert!((c.y - bomba.y).abs() < 1.0, "{c:?}");
        let agua = e.agua.unwrap();
        assert!(bomba.x < agua.x0 && !agua.vadea(&c, &e.andar, 1.0));
        // Y se vuelve por donde se vino hasta la boca. Arriba de cada
        // escala se sale del pozo de un paso largo hacia la galería.
        let salir = |l: f32| Mando {
            lado: l,
            saltar: true,
            ..Default::default()
        };
        assert!(
            hasta(&e, &mut c, lado(-1.0), 6.0, en_el_pozo(pozo_bajo.x)),
            "{c:?}"
        );
        assert!(
            hasta(&e, &mut c, alto(1.0), 8.0, |c| c.y
                >= pozo_bajo.arriba - 1.0),
            "{c:?}"
        );
        assert!(hasta(&e, &mut c, salir(1.0), 3.0, |c| c.en_suelo), "{c:?}");
        assert!(
            (c.y - pozo_alto.abajo).abs() < 1.0,
            "sale a la galería del medio: {c:?}"
        );
        assert!(
            hasta(&e, &mut c, lado(1.0), 12.0, en_el_pozo(pozo_alto.x)),
            "{c:?}"
        );
        assert!(
            hasta(&e, &mut c, alto(1.0), 8.0, |c| c.y
                >= pozo_alto.arriba - 1.0),
            "{c:?}"
        );
        assert!(hasta(&e, &mut c, salir(-1.0), 3.0, |c| c.en_suelo), "{c:?}");
        assert!(
            (c.y - boca.abajo).abs() < 1.0,
            "sale a la galería de arriba: {c:?}"
        );
        assert!(
            hasta(&e, &mut c, lado(-1.0), 12.0, |c| (c.x - boca.x).abs() < 4.0),
            "{c:?}"
        );
        assert!(
            hasta(&e, &mut c, alto(1.0), 8.0, |c| e.en_la_boca(c)
                && c.y >= boca.arriba - 1.0),
            "{c:?}"
        );
    }

    #[test]
    fn el_agua_alta_cubre_y_la_baja_se_vadea_hasta_la_camara() {
        let e = leer_escenario(GALERIAS).unwrap();
        let agua = e.agua.unwrap();
        let camara = e.camara.unwrap();
        let en_medio = Cuerpo::en((agua.x0 + agua.x1) / 2.0, camara.1);
        assert!(agua.cubre(&en_medio, &e.andar, 1.0));
        assert!(!agua.cubre(&en_medio, &e.andar, 0.0));
        assert!(agua.vadea(&en_medio, &e.andar, 0.0));
        // La mancha de la pared queda por encima del agua alta.
        assert!(agua.mancha > agua.alta && agua.alta > agua.baja);
        // La cámara está en la orilla seca, al otro lado del agua.
        assert!(camara.0 > agua.x1);
        // Con el agua baja se llega andando desde la bomba.
        let mut c = Cuerpo::en(e.bomba.unwrap().x, camara.1);
        c.en_suelo = true;
        let derecha = Mando {
            lado: 1.0,
            ..Default::default()
        };
        assert!(
            hasta(&e, &mut c, derecha, 10.0, |c| e.junto_a_la_camara(c)),
            "{c:?}"
        );
        // La balsa está amarrada dentro del agua.
        let balsa = e.balsa.unwrap();
        assert!(balsa.x - balsa.ancho / 2.0 > agua.x0 && balsa.x + balsa.ancho / 2.0 < agua.x1);
    }

    #[test]
    fn por_la_boca_de_las_galerias_no_se_sale_al_techo() {
        // Hallazgo del tester 1: recién bajado, saltar de lado desde la
        // cuerda dejaba al narrador andando por encima del techo.
        let e = leer_escenario(GALERIAS).unwrap();
        for lado in [-1.0, 1.0] {
            let mut c = Cuerpo::en(e.entrada.0, e.entrada.1);
            let mando = Mando {
                lado,
                saltar: true,
                ..Default::default()
            };
            for _ in 0..(6.0 * 60.0) as usize {
                e.nivel.avanzar(&mut c, mando, &e.andar, 1.0 / 60.0);
                assert!(
                    c.y < 979.0 || (176.0..=274.0).contains(&c.x),
                    "fuera del pozo, por encima del techo: {:?}",
                    (c.x, c.y)
                );
            }
        }
    }

    #[test]
    fn lo_que_se_lee_en_las_galerias_esta_en_suelo_firme_y_no_estorba() {
        let e = leer_escenario(GALERIAS).unwrap();
        assert!(e.lecturas.len() >= 6);
        for l in &e.lecturas {
            assert!(!l.lineas.is_empty(), "{}", l.id);
            // Nunca se nombra lo que la puerta azul es de verdad.
            assert!(l.lineas.iter().all(|t| !t.to_lowercase().contains("tapón")));
            let mut c = Cuerpo::en(l.sitio.0, l.sitio.1 + 4.0);
            for _ in 0..30 {
                e.nivel
                    .avanzar(&mut c, Mando::default(), &e.andar, 1.0 / 60.0);
            }
            assert!(
                c.en_suelo && (c.y - l.sitio.1).abs() < 2.0,
                "{}: {:?}",
                l.id,
                (c.x, c.y)
            );
            assert_eq!(e.lectura_a_mano(&c, true).map(|(_, x)| &x.id), Some(&l.id));
            // Lo que queda bajo el agua alta no se lee con ella.
            assert_eq!(e.lectura_a_mano(&c, false).is_some(), !l.con_agua_baja);
            assert!(e.secreto_a_mano(&c).is_none(), "{}", l.id);
        }
        for s in &e.secretos {
            let mut c = Cuerpo::en(s.sitio.0, s.sitio.1 + 4.0);
            for _ in 0..30 {
                e.nivel
                    .avanzar(&mut c, Mando::default(), &e.andar, 1.0 / 60.0);
            }
            assert!(c.en_suelo && (c.y - s.sitio.1).abs() < 2.0, "{}", s.id);
        }
    }

    #[test]
    fn al_atril_se_llega_saltando_el_pozo_de_la_galeria_del_medio() {
        // El secreto queda fuera del camino: andando se cae al pozo; con
        // un salto se cruza al rincón del fondo, y se vuelve igual.
        let e = leer_escenario(GALERIAS).unwrap();
        let atril = e
            .secretos
            .iter()
            .find(|s| s.id == "atril_de_piedra")
            .unwrap();
        let cruzar = |desde: f32, lado: f32, salta: bool| {
            let mut c = Cuerpo::en(desde, 343.0);
            let mut saltado = false;
            for _ in 0..(4.0 * 60.0) as usize {
                let al_borde = if lado < 0.0 {
                    c.x <= 528.0
                } else {
                    c.x >= 404.0
                };
                let saltar = salta && !saltado && al_borde && c.en_suelo;
                saltado |= saltar;
                // Cruzado el pozo, se para a un paso del otro lado.
                let llego = if lado < 0.0 { c.x < 300.0 } else { c.x > 600.0 };
                let mando = Mando {
                    lado: if llego { 0.0 } else { lado },
                    saltar,
                    ..Default::default()
                };
                e.nivel.avanzar(&mut c, mando, &e.andar, 1.0 / 60.0);
            }
            c
        };
        let c = cruzar(600.0, -1.0, true);
        assert!(
            c.en_suelo && (c.y - 343.0).abs() < 2.0 && c.x < 422.0,
            "{:?}",
            (c.x, c.y)
        );
        assert!(cruzar(600.0, -1.0, false).y < 100.0);
        let v = cruzar(atril.sitio.0, 1.0, true);
        assert!(
            v.en_suelo && (v.y - 343.0).abs() < 2.0 && v.x > 510.0,
            "{:?}",
            (v.x, v.y)
        );
    }

    #[test]
    fn las_galerias_son_de_la_progresion() {
        let e = leer_escenario(GALERIAS).unwrap();
        let mundo =
            crate::progresion::leer(include_str!("../../../assets/progresion/valle.ron")).unwrap();
        let texto = format!("{mundo:?}");
        for id in [&e.region, &e.puerta, e.camara_id.as_ref().unwrap()] {
            assert!(texto.contains(&format!("\"{id}\"")), "{id}");
        }
    }

    /// Juega con un mando fijo hasta que se cumple algo, con tope de tiempo.
    fn hasta(
        e: &Escenario,
        c: &mut Cuerpo,
        mando: Mando,
        segundos: f32,
        fin: impl Fn(&Cuerpo) -> bool,
    ) -> bool {
        for _ in 0..(segundos * 60.0) as usize {
            if fin(c) {
                return true;
            }
            e.nivel.avanzar(c, mando, &e.andar, 1.0 / 60.0);
        }
        fin(c)
    }

    #[test]
    fn en_la_grieta_del_norte_se_llega_a_la_camara_y_se_vuelve() {
        let e = leer_escenario(GRIETA).unwrap();
        let lado = |l: f32| Mando {
            lado: l,
            ..Default::default()
        };
        let alto = |v: f32| Mando {
            alto: v,
            ..Default::default()
        };
        let camara = e.camara.unwrap();
        let mut cuerdas = e.nivel.cuerdas.clone();
        cuerdas.sort_by(|p, q| p.x.total_cmp(&q.x));
        let (de_la_boca, del_torno) = (cuerdas[0], cuerdas[1]);

        // Se aparece agarrado a la cuerda de la boca y se baja al puente.
        let mut c = Cuerpo::en(e.entrada.0, e.entrada.1);
        c.en_cuerda = true;
        assert!(e.en_la_boca(&c), "se aparece en la boca: {c:?}");
        assert!(hasta(&e, &mut c, alto(-1.0), 8.0, |c| c.en_suelo), "{c:?}");
        // Puente arriba hasta la terraza del torno, y por su cuerda abajo.
        assert!(
            hasta(&e, &mut c, lado(1.0), 8.0, |c| (c.x - del_torno.x).abs()
                < 4.0
                && c.en_suelo),
            "{c:?}"
        );
        assert!(
            hasta(&e, &mut c, alto(-1.0), 8.0, |c| c.en_suelo
                && c.y < del_torno.abajo + 2.0),
            "{c:?}"
        );
        // El puente de abajo lleva a la cámara.
        assert!(
            hasta(&e, &mut c, lado(-1.0), 12.0, |c| e.junto_a_la_camara(c)
                && (c.x - camara.0).abs() < 6.0),
            "{c:?}"
        );
        assert!(c.en_suelo, "{c:?}");
        // Y se vuelve por donde se vino, hasta salir por la boca.
        assert!(
            hasta(&e, &mut c, lado(1.0), 12.0, |c| (c.x - del_torno.x).abs()
                < 4.0
                && c.en_suelo),
            "{c:?}"
        );
        assert!(
            hasta(&e, &mut c, alto(1.0), 8.0, |c| c.en_suelo
                && c.y >= del_torno.arriba - 1.0),
            "{c:?}"
        );
        assert!(
            hasta(&e, &mut c, lado(-1.0), 8.0, |c| (c.x - de_la_boca.x).abs()
                < 4.0),
            "{c:?}"
        );
        assert!(
            hasta(&e, &mut c, alto(1.0), 8.0, |c| e.en_la_boca(c)
                && c.y >= de_la_boca.arriba - 1.0),
            "{c:?}"
        );
    }

    #[test]
    fn de_la_grieta_no_se_cae_nadie() {
        // Andando a un lado u otro sin parar, y saltando, nunca se sale del
        // dibujo por abajo: no hay caídas sin vuelta.
        let e = leer_escenario(GRIETA).unwrap();
        for sentido in [-1.0, 1.0] {
            let mut c = Cuerpo::en(e.entrada.0, e.entrada.1);
            c.en_cuerda = true;
            hasta(
                &e,
                &mut c,
                Mando {
                    alto: -1.0,
                    ..Default::default()
                },
                8.0,
                |c| c.en_suelo,
            );
            for cuadro in 0..60 * 30 {
                let mando = Mando {
                    lado: sentido,
                    alto: 0.0,
                    saltar: cuadro % 45 == 0,
                    ..Default::default()
                };
                e.nivel.avanzar(&mut c, mando, &e.andar, 1.0 / 60.0);
                assert!(c.y > 0.0 && c.x > 0.0 && c.x < e.ancho, "{c:?}");
            }
        }
    }

    #[test]
    fn el_escenario_cabe_en_sus_medidas() {
        let e = leer_escenario(GRIETA).unwrap();
        for m in &e.nivel.pasarelas {
            assert!(m.x >= 0.0 && m.derecha() <= e.ancho, "{m:?}");
        }
        for q in &e.nivel.cuerdas {
            assert!(q.x > 0.0 && q.x < e.ancho && q.arriba <= e.alto, "{q:?}");
        }
        let p =
            crate::progresion::leer(include_str!("../../../assets/progresion/valle.ron")).unwrap();
        let region = p.region(&e.region).expect("la región existe");
        assert_eq!(region.vista, crate::progresion::Vista::Perfil);
        // Se entra por una boca del mundo y la cámara de dentro es una de
        // las del guion.
        let (destino, puerta) = p
            .puerta(&e.puerta)
            .expect("la boca es una puerta del mundo");
        assert_eq!(destino.id, e.region);
        assert_eq!(puerta.umbral, crate::progresion::Umbral::Boca);
        let camara = e.camara_id.as_deref().expect("la grieta tiene cámara");
        let camara = p.camaras.iter().find(|c| c.id == camara).unwrap();
        assert!(region.zonas.contains(&camara.zona));
    }

    #[test]
    fn un_puente_se_anda_cuesta_arriba_y_no_deja_caer() {
        let n = Nivel {
            macizos: vec![Caja::nueva(0.0, -40.0, 100.0, 40.0)],
            puentes: vec![Puente {
                de: (100.0, 0.0),
                a: (500.0, 120.0),
                comba: 30.0,
            }],
            ..Default::default()
        };
        let mut c = Cuerpo::en(50.0, 0.0);
        let derecha = Mando {
            lado: 1.0,
            alto: -1.0,
            ..Default::default()
        };
        correr(&n, &mut c, derecha, 2.0);
        assert!(c.en_suelo && c.x > 380.0 && c.y > 60.0, "{c:?}");
    }

    #[test]
    fn cae_y_se_posa_en_el_suelo() {
        let n = nivel();
        let mut c = Cuerpo::en(100.0, 200.0);
        correr(&n, &mut c, Mando::default(), 1.5);
        assert!(c.en_suelo && c.y.abs() < 0.01, "{c:?}");
    }

    #[test]
    fn la_roca_frena_y_el_salto_la_supera() {
        let n = nivel();
        let a = Andar::default();
        let mut c = Cuerpo::en(200.0, 0.0);
        correr(
            &n,
            &mut c,
            Mando {
                lado: 1.0,
                ..Default::default()
            },
            2.0,
        );
        // Andando no pasa del escalón.
        assert!((c.x - (300.0 - a.ancho / 2.0)).abs() < 0.5, "{c:?}");
        // El escalón (80 px) cabe en un salto.
        assert!(a.altura_de_salto() > 80.0);
        correr(
            &n,
            &mut c,
            Mando {
                lado: 1.0,
                saltar: true,
                ..Default::default()
            },
            0.8,
        );
        assert!(
            c.en_suelo && (c.y - 80.0).abs() < 0.01 && c.x > 300.0,
            "{c:?}"
        );
    }

    #[test]
    fn solo_se_salta_pisando_o_recien_dejado_el_borde() {
        let n = nivel();
        let mut c = Cuerpo::en(100.0, 0.0);
        correr(&n, &mut c, Mando::default(), 0.2);
        correr(
            &n,
            &mut c,
            Mando {
                saltar: true,
                ..Default::default()
            },
            0.1,
        );
        let subiendo = c.vy;
        assert!(subiendo > 0.0);
        // En el aire, otro salto no hace nada.
        let a = Andar::default();
        n.avanzar(
            &mut c,
            Mando {
                saltar: true,
                ..Default::default()
            },
            &a,
            1.0 / 60.0,
        );
        assert!(c.vy < subiendo);
    }

    #[test]
    fn un_salto_pedido_un_pelo_antes_de_pisar_no_se_pierde() {
        let n = nivel();
        let a = Andar::default();
        let salta = Mando {
            saltar: true,
            ..Default::default()
        };
        // Cayendo sobre el suelo desde `alto`, pide el salto en el aire y
        // cuenta cuántos saltos salen de esa única pulsación.
        let saltos = |alto: f32, dt: f32| {
            let mut c = Cuerpo {
                en_el_aire: 1.0,
                vy: -300.0,
                ..Cuerpo::en(100.0, alto)
            };
            n.avanzar(&mut c, salta, &a, dt);
            let (mut saltos, mut antes) = (0, c.vy);
            for _ in 0..(1.5 / dt) as usize {
                n.avanzar(&mut c, Mando::default(), &a, dt);
                saltos += usize::from(antes <= 0.0 && c.vy > 0.0);
                antes = c.vy;
            }
            saltos
        };
        // A 60 y a 20 cuadros por segundo, un solo salto.
        assert_eq!(saltos(24.0, 1.0 / 60.0), 1);
        assert_eq!(saltos(30.0, 1.0 / 20.0), 1);
        // Pedido demasiado pronto, se olvida: nadie salta sin querer.
        assert_eq!(saltos(200.0, 1.0 / 60.0), 0);
    }

    #[test]
    fn la_pasarela_se_atraviesa_desde_abajo_y_se_pisa_desde_arriba() {
        let n = nivel();
        // Desde arriba se posa.
        let mut c = Cuerpo::en(550.0, 200.0);
        correr(&n, &mut c, Mando::default(), 1.0);
        assert!(c.en_suelo && (c.y - 128.0).abs() < 0.01, "{c:?}");
        // Pidiendo bajar, se deja caer al suelo.
        correr(
            &n,
            &mut c,
            Mando {
                alto: -1.0,
                ..Default::default()
            },
            1.0,
        );
        assert!(c.en_suelo && c.y.abs() < 0.01, "{c:?}");
        // Desde abajo, saltando, la cabeza no choca.
        correr(
            &n,
            &mut c,
            Mando {
                saltar: true,
                ..Default::default()
            },
            0.25,
        );
        assert!(c.y > 60.0, "{c:?}");
    }

    #[test]
    fn por_la_cuerda_se_sube_y_se_baja() {
        let n = nivel();
        let mut c = Cuerpo::en(650.0, 0.0);
        correr(&n, &mut c, Mando::default(), 0.2);
        correr(
            &n,
            &mut c,
            Mando {
                alto: 1.0,
                ..Default::default()
            },
            1.0,
        );
        assert!(c.en_cuerda && c.y > 100.0 && c.vy == 0.0, "{c:?}");
        // Quieto en la cuerda no se cae.
        let y = c.y;
        correr(&n, &mut c, Mando::default(), 0.5);
        assert_eq!(c.y, y);
        correr(
            &n,
            &mut c,
            Mando {
                alto: -1.0,
                ..Default::default()
            },
            3.0,
        );
        correr(&n, &mut c, Mando::default(), 0.3);
        assert!(c.en_suelo && c.y.abs() < 0.01, "{c:?}");
    }

    #[test]
    fn no_atraviesa_el_suelo_ni_con_un_cuadro_largo() {
        let n = nivel();
        let a = Andar::default();
        let mut c = Cuerpo::en(100.0, 2000.0);
        for _ in 0..40 {
            // Un tirón de 150 ms, peor que la meta de 100 ms.
            n.avanzar(&mut c, Mando::default(), &a, 0.15);
        }
        assert!(c.en_suelo && c.y.abs() < 0.01, "{c:?}");
        // En un paso fijo nunca avanza más que el grosor del suelo.
        assert!(a.caida_maxima * PASO < 40.0);
    }

    // ---- Movimiento con saberes y atajos ----

    fn pasillo() -> Nivel {
        // Un suelo con un hueco de 260 px y, a la derecha, una chimenea:
        // dos paredes a 90 px con una repisa arriba a la izquierda.
        Nivel {
            macizos: vec![
                Caja::nueva(0.0, -100.0, 400.0, 100.0),
                Caja::nueva(660.0, -100.0, 900.0, 100.0),
                Caja::nueva(1000.0, 0.0, 60.0, 260.0),
                Caja::nueva(1150.0, 0.0, 60.0, 600.0),
            ],
            pasarelas: vec![],
            puentes: vec![],
            cuerdas: vec![],
        }
    }

    fn agil() -> Andar {
        Andar {
            velocidad: 250.0,
            empuje: 2600.0,
            ancho: 26.0,
            alto: 95.0,
            ..Default::default()
        }
    }

    /// Corre a la derecha desde `x` y salta en `salta_en`; con `zancada`,
    /// la da en lo alto del salto. Devuelve dónde acaba.
    fn cruzar(sabe: bool) -> Cuerpo {
        let (n, a) = (pasillo(), agil());
        let mut c = Cuerpo::en(200.0, 0.0);
        c.en_suelo = true;
        let mut salto = false;
        let mut dio = false;
        for _ in 0..400 {
            let saltar = !salto && c.x >= 380.0;
            salto |= saltar;
            let zancada = salto && !dio && c.vy <= 40.0 && !c.en_suelo;
            dio |= zancada;
            let mando = Mando {
                lado: 1.0,
                saltar,
                zancada,
                sabe_zancada: sabe,
                ..Default::default()
            };
            n.avanzar(&mut c, mando, &a, 1.0 / 60.0);
            if c.y < -80.0 || (c.en_suelo && c.x > 660.0) {
                break;
            }
        }
        c
    }

    #[test]
    fn la_zancada_cruza_lo_que_un_salto_no() {
        let a = agil();
        assert!(
            a.largo_de_salto() < 260.0,
            "el hueco tiene que pedir zancada"
        );
        let sin = cruzar(false);
        assert!(sin.y < -50.0, "sin zancada se cae: {sin:?}");
        let con = cruzar(true);
        assert!(con.en_suelo && con.x > 660.0, "con zancada llega: {con:?}");
    }

    #[test]
    fn solo_hay_una_zancada_por_salto_y_pide_respiro() {
        let (n, a) = (pasillo(), agil());
        let mut c = Cuerpo::en(100.0, 0.0);
        c.en_suelo = true;
        let pide = Mando {
            lado: 1.0,
            zancada: true,
            sabe_zancada: true,
            ..Default::default()
        };
        n.avanzar(&mut c, pide, &a, 1.0 / 60.0);
        assert!(c.vx > a.velocidad * 2.0, "{c:?}");
        // Pedirla otra vez enseguida no hace nada.
        for _ in 0..12 {
            n.avanzar(&mut c, pide, &a, 1.0 / 60.0);
        }
        assert!(
            c.vx <= a.velocidad + 1.0,
            "tras la zancada vuelve al paso: {c:?}"
        );
        // Quien no sabe no la da.
        let mut c = Cuerpo::en(100.0, 0.0);
        c.en_suelo = true;
        let no_sabe = Mando {
            sabe_zancada: false,
            ..pide
        };
        n.avanzar(&mut c, no_sabe, &a, 1.0 / 60.0);
        assert!(c.vx <= a.velocidad);
    }

    #[test]
    fn el_paso_se_coge_y_se_suelta_sin_golpes() {
        let (n, a) = (pasillo(), agil());
        let mut c = Cuerpo::en(100.0, 0.0);
        c.en_suelo = true;
        let anda = Mando {
            lado: 1.0,
            ..Default::default()
        };
        n.avanzar(&mut c, anda, &a, 1.0 / 60.0);
        assert!(
            c.vx > 0.0 && c.vx < a.velocidad,
            "arranca poco a poco: {}",
            c.vx
        );
        for _ in 0..12 {
            n.avanzar(&mut c, anda, &a, 1.0 / 60.0);
        }
        assert!((c.vx - a.velocidad).abs() < 1.0);
        for _ in 0..12 {
            n.avanzar(&mut c, Mando::default(), &a, 1.0 / 60.0);
        }
        assert_eq!(c.vx, 0.0);
    }

    #[test]
    fn soltar_pronto_el_salto_lo_deja_corto() {
        let (n, a) = (pasillo(), agil());
        let alto = |suelta_tras: usize| {
            let mut c = Cuerpo::en(100.0, 0.0);
            c.en_suelo = true;
            let mut cima = 0.0f32;
            for k in 0..90 {
                let mando = Mando {
                    saltar: k == 0,
                    suelta: k >= suelta_tras,
                    ..Default::default()
                };
                n.avanzar(&mut c, mando, &a, 1.0 / 60.0);
                cima = cima.max(c.y);
            }
            cima
        };
        let (largo, corto) = (alto(90), alto(3));
        assert!((largo - a.altura_de_salto()).abs() < 6.0, "{largo}");
        assert!(
            corto < largo * 0.6 && corto > 15.0,
            "{corto} frente a {largo}"
        );
    }

    /// Dentro de la chimenea, salta y se va apoyando en las paredes.
    fn trepar_la_chimenea(sabe: bool) -> f32 {
        let (n, a) = (pasillo(), agil());
        let mut c = Cuerpo::en(1105.0, 0.0);
        c.en_suelo = true;
        let mut cima = 0.0f32;
        let mut lado = 1.0;
        for k in 0..600 {
            // Empuja contra una pared; al tocarla, se apoya y cambia de lado.
            let toca = !c.en_suelo && c.pared_s < 0.02 && c.en_el_aire > 0.2;
            let saltar = k == 0 || (toca && c.pared == lado);
            let mando = Mando {
                lado,
                saltar,
                sabe_apoyo: sabe,
                ..Default::default()
            };
            n.avanzar(&mut c, mando, &a, 1.0 / 120.0);
            if saltar && k > 0 && sabe {
                lado = -lado;
            }
            cima = cima.max(c.y);
        }
        cima
    }

    #[test]
    fn el_apoyo_sube_por_donde_hay_dos_paredes() {
        let a = agil();
        let sin = trepar_la_chimenea(false);
        assert!(
            sin <= a.altura_de_salto() + 2.0,
            "sin apoyo no pasa del salto: {sin}"
        );
        let con = trepar_la_chimenea(true);
        assert!(
            con >= 260.0,
            "con apoyo sale por arriba de la repisa: {con}"
        );
    }

    #[test]
    fn no_vale_apoyarse_dos_veces_en_la_misma_pared() {
        let (n, a) = (pasillo(), agil());
        // Contra la pared alta de la derecha, sin otra enfrente.
        let mut c = Cuerpo::en(1280.0, 0.0);
        c.en_suelo = true;
        let mut cima = 0.0f32;
        for k in 0..500 {
            let toca = !c.en_suelo && c.pared_s < 0.02 && c.en_el_aire > 0.2;
            let mando = Mando {
                lado: -1.0,
                saltar: k == 0 || toca,
                sabe_apoyo: true,
                ..Default::default()
            };
            n.avanzar(&mut c, mando, &a, 1.0 / 120.0);
            cima = cima.max(c.y);
        }
        // Un salto y un apoyo; no una escalera hasta arriba.
        assert!(cima > a.altura_de_salto() + 20.0, "{cima}");
        assert!(cima < a.altura_de_salto() * 2.4, "{cima}");
    }

    fn de_pie_en(n: &Nivel, a: &Andar, (x, y): (f32, f32)) -> bool {
        let mut c = Cuerpo::en(x, y + 2.0);
        for _ in 0..30 {
            n.avanzar(&mut c, Mando::default(), a, 1.0 / 60.0);
        }
        c.en_suelo && (c.y - y).abs() < 1.0 && (c.x - x).abs() < 1.0
    }

    #[test]
    fn los_atajos_estan_donde_se_pisa_y_casan_entre_regiones() {
        let todos = [
            leer_escenario(GRIETA).unwrap(),
            leer_escenario(GALERIAS).unwrap(),
        ];
        let mut atajos = 0;
        for e in &todos {
            // Con todo abierto: el saber de la región y la pasarela rehecha.
            let n = e.nivel_para(true, true);
            for arg in &e.argollas {
                atajos += 1;
                assert!(
                    de_pie_en(&n, &e.andar, (arg.x, arg.abajo)),
                    "{} abajo",
                    arg.id
                );
                assert!(
                    arg.arriba > arg.abajo + e.andar.altura_de_salto(),
                    "{}",
                    arg.id
                );
                // Tendida, se sube por ella y se queda de pie arriba.
                let mut con = n.clone();
                con.cuerdas.extend(e.tendidas(&|_| true));
                let mut c = Cuerpo::en(arg.x, arg.abajo);
                c.en_suelo = true;
                let sube = Mando {
                    alto: 1.0,
                    ..Default::default()
                };
                for _ in 0..600 {
                    con.avanzar(&mut c, sube, &e.andar, 1.0 / 60.0);
                }
                assert!(c.y >= arg.arriba - 1.0, "{} no sube: {c:?}", arg.id);
                assert_eq!(e.tendidas(&|_| false).len(), 0);
            }
            for p in &e.pasos {
                atajos += 1;
                assert!(de_pie_en(&n, &e.andar, p.sitio), "{} en {}", p.id, e.region);
                let otra = todos
                    .iter()
                    .find(|o| o.region == p.a)
                    .expect("la otra región");
                let vuelta = otra
                    .pasos
                    .iter()
                    .find(|q| q.id == p.id)
                    .unwrap_or_else(|| panic!("{} no tiene vuelta", p.id));
                assert_eq!(vuelta.sitio, p.llega, "{}", p.id);
                assert_eq!(vuelta.llega, p.sitio, "{}", p.id);
                assert_eq!(vuelta.a, e.region);
                assert_ne!(vuelta.abre, p.abre, "{} se abre por un solo lado", p.id);
                let mut c = Cuerpo::en(p.sitio.0, p.sitio.1);
                c.en_suelo = true;
                assert_eq!(e.pasadizo_a_mano(&c).map(|q| &q.id), Some(&p.id));
                // No pisa el zócalo de la cámara: ahí, quieto, se cruza.
                if let Some((cx, cy)) = e.camara {
                    assert!((p.sitio.0 - cx).abs() > 60.0 || p.sitio.1 != cy, "{}", p.id);
                }
            }
            for s in &e.salidas {
                atajos += 1;
                assert!(de_pie_en(&n, &e.andar, s.sitio), "{}", s.id);
                if let Some((cx, cy)) = e.camara {
                    assert!((s.sitio.0 - cx).abs() > 60.0 || s.sitio.1 != cy, "{}", s.id);
                }
            }
        }
        assert!(atajos >= 4);
    }
}
