//! El guion: un archivo RON por círculo en `assets/guion/`.
//!
//! El juego es de exploración, no de elegir diálogos: no hay menús de respuesta.
//! Todo se dispara por lo que el jugador hace en el mundo (dónde está, a qué
//! hora, qué tocó, a qué llegó tarde). El contrato del formato está en
//! `assets/guion/LEEME.md`; estas estructuras son su lectura en Rust.

use std::collections::{BTreeSet, HashMap, HashSet};

use serde::{Deserialize, Serialize};

/// Hora del día en el Valle: (hora, minuto).
pub type Hora = (u8, u8);

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Guion {
    pub circulo: u8,
    pub titulo: String,
    pub pregunta: String,
    /// Semanas del Valle que dura el círculo.
    pub semanas: u32,
    /// El cuaderno de Ilse.
    pub fichas: Vec<Ficha>,
    /// Diálogo ambiental con condición y efectos.
    pub escenas: Vec<Escena>,
    /// Avisos con ventana de tiempo: el bucle simultáneo.
    pub eventos: Vec<Evento>,
    /// Lo que se encuentra explorando una zona.
    pub descubrimientos: Vec<Descubrimiento>,
    /// «Qué pasaría si», con precio y regreso al canon.
    pub ramas: Vec<Rama>,
    /// Fichas que abren el siguiente círculo.
    pub llave: Llave,
    /// Fichas de literatura que otra persona puede releer y volver prueba.
    #[serde(default)]
    pub relecturas: Vec<Relectura>,
    /// Lo que contesta cada cual cuando la ficha que le enseñan no es para él.
    #[serde(default)]
    pub no_es_para_mi: Vec<Linea>,
    /// Toda pareja de fichas que el guion puede defender, con lo que el
    /// narrador deduce al atarlas. Es la lista que manda.
    #[serde(default)]
    pub enlaces: Vec<Enlace>,
    /// Lo que se contesta cuando dos fichas no encajan, según por qué.
    #[serde(default)]
    pub fallos: Vec<Fallo>,
    /// El objetivo visible del cuaderno, según cuántos cabos faltan.
    #[serde(default)]
    pub objetivos: Vec<Objetivo>,
    /// Lo que se lee si se agotan las semanas sin abrir el círculo siguiente.
    #[serde(default)]
    pub fin_de_tramo: Vec<Linea>,
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Enlace {
    pub a: String,
    pub b: String,
    pub deduce: String,
}

/// Por qué no encajan dos fichas, en orden de prioridad.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TipoFallo {
    YaAtadas,
    CaboComun,
    FaltaPuente,
    Literatura,
    MismoObservador,
    MismoLugar,
    OtroCirculo,
    SinRelacion,
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Fallo {
    pub tipo: TipoFallo,
    pub lineas: Vec<Linea>,
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Objetivo {
    pub faltan: u32,
    pub texto: String,
}

/// «Releer con otros»: el jugador lleva una ficha de literatura a la vista
/// hasta una persona; si es la indicada, la relee con sus palabras y la
/// ficha pasa a ser prueba, con su anotación al pie.
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Relectura {
    pub id: String,
    pub ficha: String,
    pub con: String,
    /// Lo que el narrador anota al pie de la ficha a lápiz: sugiere a quién
    /// llevarla sin decir el nombre del todo.
    #[serde(default)]
    pub pista: String,
    pub cuando: Cond,
    pub lineas: Vec<Linea>,
    pub anotacion: String,
    pub efectos: Vec<Efecto>,
}

/// De dónde sale un texto: de los tomos, tal cual, o es ampliación.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
pub enum Fuente {
    Libro,
    Nuevo,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
pub enum Marca {
    Prueba,
    /// El narrador tiende a descartarlas; revisarlas con otros las vuelve pruebas.
    Literatura,
}

/// Las cinco actividades del bucle, que ocurren a la vez.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq, Hash)]
pub enum Actividad {
    Vivir,
    Observar,
    Deducir,
    Acoplarse,
    Pagar,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Dia {
    Lunes,
    Martes,
    Miercoles,
    Jueves,
    Viernes,
    Sabado,
    Domingo,
}

impl Dia {
    /// 0 = lunes … 6 = domingo.
    pub fn indice(self) -> u32 {
        self as u32
    }

    pub fn desde_indice(i: u32) -> Dia {
        const DIAS: [Dia; 7] = [
            Dia::Lunes,
            Dia::Martes,
            Dia::Miercoles,
            Dia::Jueves,
            Dia::Viernes,
            Dia::Sabado,
            Dia::Domingo,
        ];
        DIAS[(i % 7) as usize]
    }
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Ficha {
    pub id: String,
    pub texto: String,
    pub observador: String,
    pub lugar: String,
    pub anio: Option<u32>,
    pub marca: Marca,
    /// Fichas con las que el jugador puede atarla en el cuaderno.
    pub une_con: Vec<String>,
    pub fuente: Fuente,
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Linea {
    pub quien: String,
    pub texto: String,
    /// Lo que se ve, no lo que se dice: va a animación o a texto de ambiente.
    #[serde(default)]
    pub acotacion: Option<String>,
    pub fuente: Fuente,
}

/// Señas de que una frase de una acotación le habla a quien hace el juego
/// (la cámara, la interfaz, el jugador) y no cuenta lo que se ve en el mundo.
const DE_DIRECCION: [&str; 32] = [
    "jugador",
    "vista 3d",
    " 2d",
    "cámara a ",
    "la cámara queda",
    "la cámara sube",
    "la cámara sale",
    "la cámara se ",
    "la cámara colapsa",
    "la cámara empieza",
    "momento de cámara",
    "la interfaz",
    "el juego",
    "en pantalla",
    "dos controles",
    "contador discreto",
    "el mapa",
    "del mapa",
    "el narrador se ve y se mueve",
    "el narrador sigue igual",
    "vista de irene",
    "reloj de la sala",
    "la misma toma",
    "fantasmas cerca",
    // Lo que se anota de un final para quien lo escribe.
    "final «",
    "la cinta existe;",
    "no hay derrota total",
    "después se ofrece",
    // Cuándo vale una línea lo decide el guion, no quien la lee.
    "solo si ",
    "si joel ya lo sabía",
    "la promesa sigue en pie",
    "se ve al narrador como",
];

/// Lo que en una frase que sí se lee sobra para quien juega.
const SOBRA: [(&str, &str); 3] = [
    // Que sea la última imagen lo sabe quien la pone, no quien la ve.
    ("Última imagen: ", ""),
    ("Insectos lejos: ", ""),
    (", fuera del encuadre", ""),
];

impl Linea {
    /// Lo que de la acotación se puede leer como texto de ambiente: las
    /// frases que cuentan lo que se ve. Las que dirigen la cámara, la
    /// interfaz o al jugador son para quien hace el juego y no se enseñan.
    /// El guion no se toca: aquí solo se decide qué se escribe en pantalla.
    pub fn ambiente(&self) -> Option<String> {
        let acotacion = self.acotacion.as_deref()?;
        let mut se_ve = String::new();
        // Una cita puede traer puntos dentro: mientras no se cierra, lo que
        // sigue corre la suerte de la frase que la abrió.
        let (mut abiertas, mut callada) = (0, false);
        for frase in acotacion.split_inclusive(". ") {
            if abiertas == 0 {
                let f = frase.to_lowercase();
                callada = f.contains('`') || DE_DIRECCION.iter().any(|d| f.contains(d));
            }
            abiertas += frase.matches('«').count() as i32 - frase.matches('»').count() as i32;
            if !callada {
                se_ve += frase;
            }
        }
        for (sobra, queda) in SOBRA {
            se_ve = se_ve.replace(sobra, queda);
        }
        let se_ve = se_ve.trim();
        let mut letras = se_ve.chars();
        let primera = letras.next()?;
        Some(primera.to_uppercase().chain(letras).collect())
    }
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Escena {
    pub id: String,
    pub lugar: String,
    pub actividad: Actividad,
    pub cuando: Cond,
    pub lineas: Vec<Linea>,
    pub efectos: Vec<Efecto>,
    /// Escena del canon a la que regresa una variante. Puede estar en otro círculo.
    pub vuelve_a: Option<String>,
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Evento {
    pub id: String,
    pub disparador: Cond,
    pub actividad: Actividad,
    pub aviso: Option<Linea>,
    pub lugar: String,
    /// Minutos del Valle que el jugador tiene para atenderlo.
    pub ventana_min: u32,
    pub si_atiendes: Option<String>,
    pub si_no_atiendes: Vec<Efecto>,
    /// Corta cualquier otra actividad (solo la alarma de desprendimiento).
    pub interrumpe: bool,
    /// Lo que el jugador lee cuando lo dejó pasar, en voz de un personaje. Si el
    /// evento se repite, cada vez se usa la variante siguiente; la última se queda.
    #[serde(default)]
    pub sin_ti: Vec<Linea>,
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Descubrimiento {
    pub id: String,
    pub zona: String,
    pub que: String,
    pub requiere: Cond,
    pub da_ficha: Option<String>,
    pub efectos: Vec<Efecto>,
    pub fuente: Fuente,
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Rama {
    pub id: String,
    pub disparador: Cond,
    pub cambia: String,
    pub precio: String,
    pub vuelve_a: String,
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Llave {
    pub fichas_valle: Vec<String>,
    pub fichas_sala: Vec<String>,
    pub nota: String,
    pub abre: u8,
}

/// Condiciones del mundo. Nunca una opción de diálogo.
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub enum Cond {
    Siempre,
    /// El jugador ya tiene las fichas de la llave del círculo.
    LlaveLista,
    EnZona(String),
    Cerca(String),
    /// Una escena vista, un evento disparado o una acción en el mundo.
    Hizo(String),
    NoHizo(String),
    TieneFicha(String),
    /// Lleva un instrumento o sabe algo que abre rutas (replanteo, #65).
    Tiene(String),
    /// El círculo `n` ya está abierto.
    Circulo(u8),
    /// Una ventana concreta: semana contada desde el inicio del círculo.
    Momento {
        semana: u32,
        dia: Dia,
        desde: Hora,
        hasta: Hora,
    },
    CadaSemana {
        dia: Dia,
        desde: Hora,
        hasta: Hora,
    },
    Cuando(Box<Cond>),
    /// El jugador lleva este tiempo sin moverse: esperar también es actuar.
    Quieto {
        segundos: u32,
    },
    Todas(Vec<Cond>),
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub enum Efecto {
    DarFicha(String),
    Marcar(String),
    Sumar(String, i32),
    Fijar(String, i32),
    Vinculo(String, i32),
    Promesa {
        id: String,
        texto: String,
    },
    Cumplir(String),
    AbrirCirculo(u8),
    /// Gana un instrumento o un saber.
    DarHabilidad(String),
}

/// Lee un guion desde el texto de un archivo `.ron`.
pub fn leer(texto: &str) -> Result<Guion, ron::error::SpannedError> {
    ron::from_str(texto)
}

/// El instante del Valle dentro de un círculo.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct Instante {
    /// Semana contada desde el inicio del círculo.
    pub semana: u32,
    pub dia: Dia,
    pub hora: Hora,
}

impl Instante {
    /// A partir de los segundos del Valle transcurridos en el círculo. El
    /// círculo empieza un lunes a medianoche.
    pub fn desde_segundos(segundos_valle: f64) -> Instante {
        let minutos = (segundos_valle.max(0.0) / 60.0).floor() as u64;
        let dias = minutos / (24 * 60);
        let del_dia = minutos % (24 * 60);
        Instante {
            semana: (dias / 7) as u32,
            dia: Dia::desde_indice((dias % 7) as u32),
            hora: ((del_dia / 60) as u8, (del_dia % 60) as u8),
        }
    }
}

/// Lo que el juego sabe del jugador para evaluar una condición.
/// Va tal cual en la partida guardada: un campo nuevo que falte en una
/// partida vieja toma su valor de fábrica.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Mundo {
    pub instante: Option<Instante>,
    pub zona: Option<String>,
    /// Personajes a distancia de interacción.
    pub cerca: HashSet<String>,
    /// Escenas vistas, eventos disparados y acciones hechas.
    pub hechos: HashSet<String>,
    pub fichas: HashSet<String>,
    /// Instrumentos y saberes que abren rutas.
    pub habilidades: BTreeSet<String>,
    /// Segundos que el jugador lleva sin moverse.
    pub quieto_segundos: f32,
    /// Claves de estado que pasan de un círculo a otro (`nudos_ari`, `tardanzas`…).
    pub claves: HashMap<String, i32>,
    pub vinculos: HashMap<String, i32>,
    /// Promesas abiertas: id y texto.
    pub promesas: HashMap<String, String>,
    pub promesas_cumplidas: HashSet<String>,
    /// Círculo más alto abierto.
    pub circulo_abierto: u8,
    /// Pares de fichas que el jugador ató en el cuaderno (cada par, ordenado).
    pub ataduras: BTreeSet<(String, String)>,
    /// Fichas de literatura que nadie ha releído todavía: siguen a lápiz y
    /// no cuentan para la llave.
    pub a_lapiz: HashSet<String>,
    /// Fichas releídas, con la anotación que les dejó quien las releyó.
    pub releidas: HashMap<String, String>,
    /// La ficha que el narrador lleva a la vista, para enseñársela a alguien.
    pub en_la_mano: Option<String>,
}

impl Mundo {
    /// El par, siempre en el mismo orden, para que (a, b) y (b, a) sean uno.
    pub fn par(a: &str, b: &str) -> (String, String) {
        if a <= b {
            (a.to_owned(), b.to_owned())
        } else {
            (b.to_owned(), a.to_owned())
        }
    }

    pub fn estan_atadas(&self, a: &str, b: &str) -> bool {
        self.ataduras.contains(&Mundo::par(a, b))
    }

    /// ¿La ficha forma parte de alguna hipótesis?
    pub fn atada(&self, ficha: &str) -> bool {
        self.ataduras.iter().any(|(a, b)| a == ficha || b == ficha)
    }

    /// Las fichas a las que está atada una dada.
    pub fn atadas_a<'a>(&'a self, ficha: &'a str) -> impl Iterator<Item = &'a str> {
        self.ataduras.iter().filter_map(move |(a, b)| {
            if a == ficha {
                Some(b.as_str())
            } else if b == ficha {
                Some(a.as_str())
            } else {
                None
            }
        })
    }
}

impl Cond {
    /// Todo lo que esta condición pide que se haya hecho (o no): los `Hizo` y `NoHizo`.
    pub fn hechos_pedidos<'a>(&'a self, a: &mut Vec<&'a str>) {
        match self {
            Cond::Hizo(id) | Cond::NoHizo(id) => a.push(id),
            Cond::Cuando(c) => c.hechos_pedidos(a),
            Cond::Todas(v) => v.iter().for_each(|c| c.hechos_pedidos(a)),
            _ => {}
        }
    }

    /// A quiénes pide tener cerca esta condición.
    pub fn pide_cerca(&self) -> Vec<&str> {
        match self {
            Cond::Cerca(q) => vec![q],
            Cond::Todas(v) => v.iter().flat_map(Cond::pide_cerca).collect(),
            Cond::Cuando(c) => c.pide_cerca(),
            _ => Vec::new(),
        }
    }

    /// La zona que pide esta condición, si pide alguna (la primera que nombre).
    pub fn zona_pedida(&self) -> Option<&str> {
        match self {
            Cond::EnZona(z) => Some(z),
            Cond::Todas(v) => v.iter().find_map(Cond::zona_pedida),
            Cond::Cuando(c) => c.zona_pedida(),
            _ => None,
        }
    }
}

/// El último círculo en que se puede ir a ver a la gente del Valle de siempre.
const ULTIMO_CON_EL_VALLE_VIVO: u8 = 2;

impl Guion {
    /// Lo que se trae del círculo anterior al empezar este: las fichas que
    /// ya están en el cuaderno, para seguir atándolas con lo nuevo, y lo
    /// que hace falta para releerlas. Las escenas y las citas de entonces
    /// se quedan en su círculo, menos las que enseñan un saber que aún no se
    /// tiene y que aquí nadie más enseña: sin ellas, una puerta que lo pida
    /// quedaría cerrada para siempre. Eso acaba al entrar en la cápsula: desde
    /// ahí no se llega a esa gente, y al volver han pasado doscientos veinte años.
    pub fn heredar(&mut self, anterior: &Guion, mundo: &Mundo) {
        let ganadas: Vec<Ficha> = anterior
            .fichas
            .iter()
            .filter(|f| mundo.fichas.contains(&f.id))
            .filter(|f| self.fichas.iter().all(|mia| mia.id != f.id))
            .cloned()
            .collect();
        self.fichas.splice(0..0, ganadas);
        for e in &anterior.enlaces {
            if self.enlace(&e.a, &e.b).is_none() {
                self.enlaces.push(e.clone());
            }
        }
        for r in &anterior.relecturas {
            let pendiente = mundo.fichas.contains(&r.ficha) && !mundo.hechos.contains(&r.id);
            if pendiente && self.relecturas.iter().all(|mia| mia.id != r.id) {
                self.relecturas.push(r.clone());
            }
        }
        let ensena = |e: &Efecto| match e {
            Efecto::DarHabilidad(h) => Some(h.clone()),
            _ => None,
        };
        let aqui: Vec<String> = (self.escenas.iter().flat_map(|e| &e.efectos))
            .chain(self.descubrimientos.iter().flat_map(|d| &d.efectos))
            .filter_map(ensena)
            .collect();
        let falta = |efectos: &[Efecto]| {
            efectos
                .iter()
                .filter_map(ensena)
                .any(|h| !mundo.habilidades.contains(&h) && !aqui.contains(&h))
                && self.circulo <= ULTIMO_CON_EL_VALLE_VIVO
        };
        for e in anterior.escenas.iter().filter(|e| falta(&e.efectos)) {
            if self.escenas.iter().all(|mia| mia.id != e.id) {
                self.escenas.push(e.clone());
            }
        }
        for d in anterior.descubrimientos.iter() {
            if falta(&d.efectos) && self.descubrimientos.iter().all(|mia| mia.id != d.id) {
                self.descubrimientos.push(d.clone());
            }
        }
        for l in &anterior.no_es_para_mi {
            if self.no_es_para_mi.iter().all(|mia| mia.quien != l.quien) {
                self.no_es_para_mi.push(l.clone());
            }
        }
    }

    /// Las fichas que entran al cuaderno a lápiz: las de literatura.
    pub fn de_literatura(&self) -> impl Iterator<Item = &str> {
        self.fichas
            .iter()
            .filter(|f| f.marca == Marca::Literatura)
            .map(|f| f.id.as_str())
    }

    /// El enlace escrito entre dos fichas, en cualquier orden.
    pub fn enlace(&self, a: &str, b: &str) -> Option<&Enlace> {
        self.enlaces
            .iter()
            .find(|e| (e.a == a && e.b == b) || (e.a == b && e.b == a))
    }

    /// ¿Encajan dos fichas? Mandan los `enlaces`; `une_con` vale también
    /// (basta con que una nombre a la otra).
    pub fn se_pueden_atar(&self, a: &str, b: &str) -> bool {
        let nombra = |x: &str, y: &str| {
            self.fichas
                .iter()
                .any(|f| f.id == x && f.une_con.iter().any(|u| u == y))
        };
        a != b && (self.enlace(a, b).is_some() || nombra(a, b) || nombra(b, a))
    }

    /// Todas las fichas con las que encaja una dada.
    pub fn encaja_con(&self, ficha: &str) -> HashSet<&str> {
        let mut otras: HashSet<&str> = HashSet::new();
        for e in &self.enlaces {
            if e.a == ficha {
                otras.insert(&e.b);
            } else if e.b == ficha {
                otras.insert(&e.a);
            }
        }
        for f in &self.fichas {
            if f.id == ficha {
                otras.extend(f.une_con.iter().map(String::as_str));
            } else if f.une_con.iter().any(|u| u == ficha) {
                otras.insert(&f.id);
            }
        }
        otras
    }

    /// Por qué no encajan dos fichas que el jugador quiso atar.
    pub fn por_que_no(&self, a: &str, b: &str, mundo: &Mundo) -> TipoFallo {
        if mundo.estan_atadas(a, b) {
            return TipoFallo::YaAtadas;
        }
        let de_a = self.encaja_con(a);
        let comunes: Vec<&str> = self
            .encaja_con(b)
            .into_iter()
            .filter(|x| de_a.contains(x))
            .collect();
        if comunes.iter().any(|x| mundo.fichas.contains(*x)) {
            return TipoFallo::CaboComun;
        }
        if !comunes.is_empty() {
            return TipoFallo::FaltaPuente;
        }
        if mundo.a_lapiz.contains(a) || mundo.a_lapiz.contains(b) {
            return TipoFallo::Literatura;
        }
        let ficha = |id: &str| self.fichas.iter().find(|f| f.id == id);
        match (ficha(a), ficha(b)) {
            (Some(x), Some(y)) if x.observador == y.observador => TipoFallo::MismoObservador,
            (Some(x), Some(y)) if x.lugar == y.lugar => TipoFallo::MismoLugar,
            (Some(_), Some(_)) => TipoFallo::SinRelacion,
            _ => TipoFallo::OtroCirculo,
        }
    }

    /// El texto del objetivo para los cabos que faltan (el más cercano por arriba).
    pub fn objetivo(&self, faltan: usize) -> Option<&str> {
        self.objetivos
            .iter()
            .filter(|o| o.faltan as usize <= faltan)
            .max_by_key(|o| o.faltan)
            .map(|o| o.texto.as_str())
    }
}

fn en_ventana(hora: Hora, desde: Hora, hasta: Hora) -> bool {
    hora >= desde && hora <= hasta
}

impl Cond {
    /// ¿Se cumple ahora? `llave` es la del círculo en curso.
    pub fn se_cumple(&self, mundo: &Mundo, llave: &Llave) -> bool {
        match self {
            Cond::Siempre => true,
            Cond::LlaveLista => llave.lista(mundo),
            Cond::EnZona(z) => mundo.zona.as_deref() == Some(z.as_str()),
            Cond::Cerca(p) => mundo.cerca.contains(p),
            Cond::Hizo(id) => mundo.hechos.contains(id),
            Cond::NoHizo(id) => !mundo.hechos.contains(id),
            Cond::TieneFicha(id) => mundo.fichas.contains(id),
            Cond::Tiene(id) => mundo.habilidades.contains(id),
            Cond::Circulo(n) => mundo.circulo_abierto >= *n,
            Cond::Momento {
                semana,
                dia,
                desde,
                hasta,
            } => mundo.instante.is_some_and(|i| {
                i.semana == *semana && i.dia == *dia && en_ventana(i.hora, *desde, *hasta)
            }),
            Cond::CadaSemana { dia, desde, hasta } => mundo
                .instante
                .is_some_and(|i| i.dia == *dia && en_ventana(i.hora, *desde, *hasta)),
            Cond::Cuando(c) => c.se_cumple(mundo, llave),
            Cond::Quieto { segundos } => mundo.quieto_segundos >= *segundos as f32,
            Cond::Todas(cs) => cs.iter().all(|c| c.se_cumple(mundo, llave)),
        }
    }
}

impl Cond {
    /// Si pedía un día de una semana que ya pasó, pide ese mismo día de
    /// cualquier semana.
    fn que_vuelva(&mut self, ahora: u32) {
        match self {
            Cond::Momento {
                semana,
                dia,
                desde,
                hasta,
            } if *semana < ahora => {
                *self = Cond::CadaSemana {
                    dia: *dia,
                    desde: *desde,
                    hasta: *hasta,
                };
            }
            Cond::Todas(cs) => cs.iter_mut().for_each(|c| c.que_vuelva(ahora)),
            _ => {}
        }
    }
}

impl Guion {
    /// Quien se pierde un día no se queda sin círculo: la escena que da una
    /// ficha de la llave y solo pasaba un día vuelve a pasar cada semana
    /// hasta que se ve. Lo que no abre nada se pierde, como siempre.
    pub(crate) fn que_vuelva_lo_que_abre(&mut self, mundo: &Mundo, semana: u32) {
        let llave = &self.llave;
        let abre = |e: &Efecto| {
            matches!(e, Efecto::DarFicha(f) if !mundo.fichas.contains(f)
                && (llave.fichas_valle.contains(f) || llave.fichas_sala.contains(f)))
        };
        for e in &mut self.escenas {
            if !mundo.hechos.contains(&e.id) && e.efectos.iter().any(abre) {
                e.cuando.que_vuelva(semana);
            }
        }
    }
}

impl Llave {
    /// Subir de círculo exige todas las pistas del Valle y todas las de la sala.
    /// La llave no se recibe: se arma. Hace falta tener todas sus fichas,
    /// haber atado cada una a otra en el cuaderno y que ninguna siga a lápiz
    /// (la literatura no cuenta hasta que otra persona la relee). Primero los datos; después
    /// las ideas.
    pub fn lista(&self, mundo: &Mundo) -> bool {
        self.fichas_valle
            .iter()
            .chain(&self.fichas_sala)
            .all(|f| mundo.fichas.contains(f) && mundo.atada(f) && !mundo.a_lapiz.contains(f))
    }
}

impl Efecto {
    pub fn aplicar(&self, mundo: &mut Mundo) {
        match self {
            Efecto::DarFicha(id) => {
                mundo.fichas.insert(id.clone());
            }
            Efecto::Marcar(accion) => {
                mundo.hechos.insert(accion.clone());
            }
            Efecto::Sumar(clave, n) => *mundo.claves.entry(clave.clone()).or_insert(0) += n,
            Efecto::Fijar(clave, n) => {
                mundo.claves.insert(clave.clone(), *n);
            }
            Efecto::Vinculo(quien, n) => *mundo.vinculos.entry(quien.clone()).or_insert(0) += n,
            Efecto::Promesa { id, texto } => {
                mundo.promesas.insert(id.clone(), texto.clone());
            }
            Efecto::Cumplir(id) => {
                mundo.promesas.remove(id);
                mundo.promesas_cumplidas.insert(id.clone());
            }
            Efecto::AbrirCirculo(n) => mundo.circulo_abierto = mundo.circulo_abierto.max(*n),
            Efecto::DarHabilidad(id) => {
                mundo.habilidades.insert(id.clone());
            }
        }
    }
}

/// Comprueba que un conjunto de guiones (todos los círculos) es coherente.
/// Devuelve la lista de problemas; vacía si todo está bien.
pub fn validar(guiones: &[Guion]) -> Vec<String> {
    let mut problemas = Vec::new();
    let mut ids: HashSet<&str> = HashSet::new();
    let mut escenas: HashSet<&str> = HashSet::new();
    let mut fichas: HashSet<&str> = HashSet::new();
    for g in guiones {
        for f in &g.fichas {
            if !fichas.insert(&f.id) {
                problemas.push(format!("círculo {}: ficha repetida: {}", g.circulo, f.id));
            }
        }
        for e in &g.escenas {
            registrar(&mut ids, &e.id, "escenas", g.circulo, &mut problemas);
            escenas.insert(&e.id);
        }
        for e in &g.eventos {
            registrar(&mut ids, &e.id, "eventos", g.circulo, &mut problemas);
        }
        for d in &g.descubrimientos {
            registrar(
                &mut ids,
                &d.id,
                "descubrimientos",
                g.circulo,
                &mut problemas,
            );
        }
        for r in &g.ramas {
            registrar(&mut ids, &r.id, "ramas", g.circulo, &mut problemas);
        }
    }

    // Quién entrega cada ficha.
    let mut entregadas: BTreeSet<&str> = BTreeSet::new();
    for g in guiones {
        let c = g.circulo;
        let citar = |id: &str, donde: &str, problemas: &mut Vec<String>| {
            if !fichas.contains(id) {
                problemas.push(format!(
                    "círculo {c}: {donde} cita una ficha que no existe: {id}"
                ));
            }
        };
        let efectos = g
            .escenas
            .iter()
            .flat_map(|e| e.efectos.iter().map(move |x| (e.id.as_str(), x)))
            .chain(
                g.eventos
                    .iter()
                    .flat_map(|e| e.si_no_atiendes.iter().map(move |x| (e.id.as_str(), x))),
            )
            .chain(
                g.descubrimientos
                    .iter()
                    .flat_map(|d| d.efectos.iter().map(move |x| (d.id.as_str(), x))),
            );
        for (donde, efecto) in efectos {
            if let Efecto::DarFicha(id) = efecto {
                citar(id, donde, &mut problemas);
                entregadas.insert(id);
            }
        }
        for d in &g.descubrimientos {
            if let Some(id) = &d.da_ficha {
                citar(id, &d.id, &mut problemas);
                entregadas.insert(id);
            }
        }
        for f in &g.fichas {
            for otra in &f.une_con {
                citar(otra, &format!("ficha {}", f.id), &mut problemas);
            }
        }
        for id in g.llave.fichas_valle.iter().chain(&g.llave.fichas_sala) {
            citar(id, "la llave", &mut problemas);
        }

        let destino = |id: &str, donde: &str, problemas: &mut Vec<String>| {
            if !escenas.contains(id) {
                problemas.push(format!(
                    "círculo {c}: {donde} apunta a una escena que no existe: {id}"
                ));
            }
        };
        for e in &g.escenas {
            if let Some(id) = &e.vuelve_a {
                destino(id, &format!("vuelve_a de {}", e.id), &mut problemas);
            }
        }
        for e in &g.eventos {
            if let Some(id) = &e.si_atiendes {
                destino(id, &format!("si_atiendes de {}", e.id), &mut problemas);
            }
        }
        for r in &g.ramas {
            destino(
                &r.vuelve_a,
                &format!("vuelve_a de {}", r.id),
                &mut problemas,
            );
        }
    }
    // Todo `Hizo(x)` tiene que poder ocurrir: x es una escena, un evento, un
    // descubrimiento o una relectura, o lo marca algún efecto. Si no, lo que
    // dependa de x es inalcanzable jugando.
    let mut ocurre: HashSet<&str> = ids.clone();
    for g in guiones {
        ocurre.extend(g.relecturas.iter().map(|r| r.id.as_str()));
        let efectos = g
            .escenas
            .iter()
            .flat_map(|e| &e.efectos)
            .chain(g.eventos.iter().flat_map(|e| &e.si_no_atiendes))
            .chain(g.descubrimientos.iter().flat_map(|d| &d.efectos))
            .chain(g.relecturas.iter().flat_map(|r| &r.efectos));
        for e in efectos {
            if let Efecto::Marcar(x) = e {
                ocurre.insert(x);
            }
        }
    }
    for g in guiones {
        let conds = g
            .escenas
            .iter()
            .map(|e| (e.id.as_str(), &e.cuando))
            .chain(g.eventos.iter().map(|e| (e.id.as_str(), &e.disparador)))
            .chain(
                g.descubrimientos
                    .iter()
                    .map(|d| (d.id.as_str(), &d.requiere)),
            )
            .chain(g.ramas.iter().map(|r| (r.id.as_str(), &r.disparador)))
            .chain(g.relecturas.iter().map(|r| (r.id.as_str(), &r.cuando)));
        for (donde, cond) in conds {
            let mut pedidos = Vec::new();
            cond.hechos_pedidos(&mut pedidos);
            for x in pedidos {
                if !ocurre.contains(x) {
                    problemas.push(format!(
                        "círculo {}: {donde} pide «{x}», que nada en el juego puede hacer",
                        g.circulo
                    ));
                }
            }
        }
    }
    for g in guiones {
        for f in &g.fichas {
            if !entregadas.contains(f.id.as_str()) {
                problemas.push(format!(
                    "círculo {}: nadie entrega la ficha {}",
                    g.circulo, f.id
                ));
            }
        }
    }
    problemas
}

/// Los ids de escenas, eventos, descubrimientos y ramas comparten espacio
/// entre todos los círculos, porque `Hizo("id")` los nombra sin distinguir.
fn registrar<'a>(
    ids: &mut HashSet<&'a str>,
    id: &'a str,
    que: &str,
    circulo: u8,
    problemas: &mut Vec<String>,
) {
    if !ids.insert(id) {
        problemas.push(format!("círculo {circulo}: id repetido en {que}: {id}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn con_acotacion(a: &str) -> Linea {
        Linea {
            quien: "narrador".into(),
            texto: "…".into(),
            acotacion: Some(a.into()),
            fuente: Fuente::Nuevo,
        }
    }

    #[test]
    fn de_la_acotacion_se_lee_lo_que_se_ve_y_no_la_direccion() {
        // Lo que cuenta el mundo se lee entero.
        assert_eq!(
            con_acotacion("Tiende el cordel.").ambiente().as_deref(),
            Some("Tiende el cordel.")
        );
        // De una acotación mixta queda lo que se ve.
        assert_eq!(
            con_acotacion("Solo se oye el tic. La cámara empieza a subir.")
                .ambiente()
                .as_deref(),
            Some("Solo se oye el tic.")
        );
        assert_eq!(
            con_acotacion("El nudo lo hace Elin. El jugador solo mira.")
                .ambiente()
                .as_deref(),
            Some("El nudo lo hace Elin.")
        );
        // La que solo dirige no se enseña.
        assert_eq!(
            con_acotacion(
                "La cámara queda libre dentro de la sala. El narrador sigue igual, sentado, con el reloj en la mano."
            )
            .ambiente(),
            None
        );
        // De un final se lee lo que se ve, no lo que se anota de él.
        assert_eq!(
            con_acotacion("La Cinta existe; Ada se queda sin planos. Última imagen: una mujer mayor, en el taller.")
                .ambiente()
                .as_deref(),
            Some("Una mujer mayor, en el taller.")
        );
        // Una cámara que está en el mundo sí se cuenta.
        assert!(
            con_acotacion("Tres de la madrugada. Cámara térmica.")
                .ambiente()
                .is_some_and(|a| a.contains("Cámara térmica"))
        );
        // Sin acotación no hay nada que leer.
        let mut sin = con_acotacion("x");
        sin.acotacion = None;
        assert_eq!(sin.ambiente(), None);
        // Una cita con puntos dentro no se queda a medias.
        assert_eq!(
            con_acotacion(
                "Final «Uno». Después se ofrece otro, con la frase: «Vuelve. Pero no tú»."
            )
            .ambiente(),
            None
        );
        assert_eq!(
            con_acotacion("Señala hacia arriba, fuera del encuadre.")
                .ambiente()
                .as_deref(),
            Some("Señala hacia arriba.")
        );
        assert_eq!(
            con_acotacion("Insectos lejos: en la pared, el Valle es un enjambre.")
                .ambiente()
                .as_deref(),
            Some("En la pared, el Valle es un enjambre.")
        );
    }

    const MUESTRA: &str = r#"
    Guion(
        circulo: 0, titulo: "El Valle", pregunta: "¿Qué son?", semanas: 6,
        fichas: [
            Ficha(id: "a", texto: "Anoto que está.", observador: "Agricultor", lugar: "lindero",
                  anio: Some(391), marca: Prueba, une_con: ["b"], fuente: Libro),
            Ficha(id: "b", texto: "Las crónicas.", observador: "Edda", lugar: "casa_edda",
                  anio: None, marca: Literatura, une_con: [], fuente: Nuevo),
        ],
        escenas: [
            Escena(id: "prologo", lugar: "mapa", actividad: Observar, cuando: Siempre,
                lineas: [Linea(quien: "cuaderno", texto: "Año 391.", fuente: Libro)],
                efectos: [DarFicha("a")], vuelve_a: None),
            Escena(id: "terreno", lugar: "terreno", actividad: Vivir,
                cuando: Todas([EnZona("terreno"), CadaSemana(dia: Sabado, desde: (8, 0), hasta: (12, 0))]),
                lineas: [Linea(quien: "ari", texto: "Creció.", acotacion: Some("Tiende el cordel."), fuente: Libro)],
                efectos: [Sumar("nudos_ari", 1), Vinculo("ari", 1), Cumplir("sabado_terreno")],
                vuelve_a: Some("prologo")),
        ],
        eventos: [
            Evento(id: "ev_foto", disparador: Momento(semana: 2, dia: Lunes, desde: (16, 0), hasta: (16, 0)),
                actividad: Vivir, aviso: Some(Linea(quien: "clara", texto: "¿Vienes?", fuente: Libro)),
                lugar: "escuela", ventana_min: 5, si_atiendes: Some("terreno"),
                si_no_atiendes: [Sumar("tardanzas", 1), Promesa(id: "p", texto: "Llegar.")],
                interrumpe: false),
        ],
        descubrimientos: [
            Descubrimiento(id: "mano", zona: "galerias", que: "Una mano ocre.",
                requiere: Cuando(Quieto(segundos: 15)), da_ficha: Some("b"),
                efectos: [Marcar("vio_la_mano"), Fijar("secreto_erik", 0)], fuente: Libro),
        ],
        ramas: [
            Rama(id: "rama", disparador: Todas([TieneFicha("b"), NoHizo("vio_la_mano"), Cerca("vera"), LlaveLista]),
                cambia: "Algo.", precio: "Algo.", vuelve_a: "prologo"),
        ],
        llave: Llave(fichas_valle: ["a"], fichas_sala: ["b"], nota: "Nota.", abre: 1),
    )"#;

    fn muestra() -> Guion {
        leer(MUESTRA).expect("la muestra debe cargar")
    }

    #[test]
    fn lee_todas_las_formas_del_formato() {
        let g = muestra();
        assert_eq!(g.fichas.len(), 2);
        assert_eq!(g.escenas[0].lineas[0].acotacion, None);
        assert_eq!(
            g.escenas[1].lineas[0].acotacion.as_deref(),
            Some("Tiende el cordel.")
        );
        assert!(matches!(
            g.eventos[0].disparador,
            Cond::Momento {
                semana: 2,
                dia: Dia::Lunes,
                ..
            }
        ));
        assert_eq!(g.llave.abre, 1);
        assert!(validar(&[g]).is_empty());
    }

    #[test]
    fn el_instante_sale_del_reloj_del_valle() {
        // Dos semanas, cinco días (sábado), 9:30.
        let s = ((2 * 7 + 5) * 24 * 3600 + 9 * 3600 + 30 * 60) as f64;
        let i = Instante::desde_segundos(s);
        assert_eq!((i.semana, i.dia, i.hora), (2, Dia::Sabado, (9, 30)));
    }

    #[test]
    fn las_condiciones_miran_el_mundo_no_un_menu() {
        let g = muestra();
        let mut m = Mundo::default();
        let cuando = &g.escenas[1].cuando;
        assert!(!cuando.se_cumple(&m, &g.llave));
        m.zona = Some("terreno".into());
        m.instante = Some(Instante {
            semana: 4,
            dia: Dia::Sabado,
            hora: (9, 0),
        });
        assert!(cuando.se_cumple(&m, &g.llave));
        m.instante = Some(Instante {
            semana: 4,
            dia: Dia::Sabado,
            hora: (12, 1),
        });
        assert!(!cuando.se_cumple(&m, &g.llave));

        // Esperar también es actuar.
        let quieto = &g.descubrimientos[0].requiere;
        m.quieto_segundos = 14.0;
        assert!(!quieto.se_cumple(&m, &g.llave));
        m.quieto_segundos = 15.0;
        assert!(quieto.se_cumple(&m, &g.llave));
    }

    #[test]
    fn los_efectos_cambian_el_estado_y_abren_la_llave() {
        let g = muestra();
        let mut m = Mundo::default();
        for e in &g.eventos[0].si_no_atiendes {
            e.aplicar(&mut m);
        }
        assert_eq!(m.claves["tardanzas"], 1);
        assert!(m.promesas.contains_key("p"));
        Efecto::Cumplir("p".into()).aplicar(&mut m);
        assert!(m.promesas.is_empty() && m.promesas_cumplidas.contains("p"));

        assert!(!g.llave.lista(&m));
        Efecto::DarFicha("a".into()).aplicar(&mut m);
        Efecto::DarFicha("b".into()).aplicar(&mut m);
        // Con las fichas en la mano todavía no: falta atarlas.
        assert!(!g.llave.lista(&m));
        m.ataduras.insert(Mundo::par("b", "a"));
        assert!(m.estan_atadas("a", "b") && m.atada("a") && m.atada("b"));
        assert!(g.llave.lista(&m));
        Efecto::AbrirCirculo(1).aplicar(&mut m);
        Efecto::DarHabilidad("lampara".into()).aplicar(&mut m);
        assert!(m.habilidades.contains("lampara"));
        // Las condiciones del replanteo: lo que lleva y el círculo abierto.
        assert!(Cond::Tiene("lampara".into()).se_cumple(&m, &g.llave));
        assert!(!Cond::Tiene("captador".into()).se_cumple(&m, &g.llave));
        assert!(Cond::Circulo(1).se_cumple(&m, &g.llave));
        assert!(!Cond::Circulo(2).se_cumple(&m, &g.llave));
        assert_eq!(m.circulo_abierto, 1);
    }

    #[test]
    fn validar_encuentra_los_cabos_sueltos() {
        let mut g = muestra();
        g.ramas[0].vuelve_a = "no_existe".into();
        g.escenas[0].efectos.clear(); // ya nadie entrega la ficha «a»
        g.fichas[0].une_con = vec!["fantasma".into()];
        let p = validar(&[g]);
        assert!(p.iter().any(|x| x.contains("no_existe")), "{p:?}");
        assert!(
            p.iter().any(|x| x.contains("nadie entrega la ficha a")),
            "{p:?}"
        );
        assert!(p.iter().any(|x| x.contains("fantasma")), "{p:?}");
    }

    /// Carga todos los `.ron` de `assets/guion/` y comprueba que encajan entre sí.
    #[test]
    fn los_guiones_del_repositorio_cargan_y_son_coherentes() {
        let carpeta = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/guion");
        let Ok(entradas) = std::fs::read_dir(&carpeta) else {
            return; // todavía no hay guion en esta rama
        };
        let mut guiones = Vec::new();
        for entrada in entradas.flatten() {
            let ruta = entrada.path();
            if ruta.extension().is_some_and(|e| e == "ron") {
                let texto = std::fs::read_to_string(&ruta).unwrap();
                match leer(&texto) {
                    Ok(g) => guiones.push(g),
                    Err(e) => panic!("{}: {e}", ruta.display()),
                }
            }
        }
        let problemas = validar(&guiones);
        assert!(problemas.is_empty(), "{}", problemas.join("\n"));
    }
}
