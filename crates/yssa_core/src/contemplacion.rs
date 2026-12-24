//! La cubierta de la cápsula: el círculo 5 jugado como contemplación con
//! mando del tiempo.
//!
//! Lo que se mira tiene un paso al que se mueve. El mando acelera o frena
//! lo que se ve hasta dar con él: un brote se mueve en horas, una raíz en
//! días, una hoja que alguien toca, a su paso. La libreta y el silencio
//! usan el mismo mando; a Ada, en cambio, se la escucha soltándolo.
//!
//! No inventa hechos: cada mirada cumple una acción que el guion ya trae,
//! y solo se ofrece cuando el guion la ofrece. Lo que cuesta abajo se lee
//! también del guion.

use serde::Deserialize;

use crate::guion::{Cond, Descubrimiento, Efecto, Mundo};
use crate::partida::{Partida, Suceso};

const DIAS_POR_ANIO: i32 = 365;
/// Lo que tarda el mando en llevar lo que se ve de un paso al siguiente.
const SUAVIDAD_S: f32 = 0.45;
/// Lo que tarda en cerrarse, a su paso, el primer círculo de la libreta; y
/// cuántas veces más tarda cada uno que el de dentro. Es la ley de Emil: a
/// más radio, más lento.
const PRIMER_CIRCULO_S: f32 = 1.2;
const MAS_LENTO: f32 = 3.0;

#[derive(Debug, Clone, Deserialize)]
pub struct Ritmo {
    pub nombre: String,
    /// Segundos de lo que se mira por cada segundo de quien mira.
    pub factor: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Grabada {
    Brote,
    Raiz,
    Planta,
}

/// Una grabación de Nora.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Toma {
    pub id: Grabada,
    pub nombre: String,
    /// El primero y el último de los pasos del mando a los que se mueve.
    pub se_mueve: (usize, usize),
    /// Segundos que hay que verla moverse para darla por vista.
    pub mirar: f32,
}

/// Cómo se ve una toma con el mando en un paso.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Aspecto {
    /// Demasiado despacio: parece inmóvil.
    Quieta,
    SeMueve,
    /// Demasiado deprisa: solo queda un temblor.
    Temblor,
}

impl Toma {
    pub fn aspecto(&self, muesca: usize) -> Aspecto {
        if muesca < self.se_mueve.0 {
            Aspecto::Quieta
        } else if muesca > self.se_mueve.1 {
            Aspecto::Temblor
        } else {
            Aspecto::SeMueve
        }
    }
}

/// Lo que se ve detrás de un gesto sencillo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Lamina {
    Ada,
    Nora,
    /// Ada, Nora e Irene al otro lado de la cinta.
    Todas,
    Hilera,
    /// El Valle, visto desde arriba.
    Abajo,
    Mensaje,
    Libro,
}

/// Cómo se juega una mirada.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub enum Modo {
    /// Seguir la mirada de alguien, un paso cada vez.
    Seguir,
    Grabaciones {
        tomas: Vec<Toma>,
    },
    Subir,
    Empujar,
    /// Quedarse escuchando: tocar algo es dejar de escuchar.
    Escuchar {
        segundos: f32,
    },
    /// Lo que dicen los de abajo junto a lo que dicen los de arriba.
    Tabla {
        pares: Vec<(String, String)>,
    },
    Gesto {
        veces: u32,
        lamina: Lamina,
        /// Lo que se va diciendo, o dando, con cada gesto.
        #[serde(default)]
        pasos: Vec<String>,
    },
    /// Dos ruedas que solo se parecen cuando ya nadie puede medirlas.
    Anillo {
        segundos: f32,
    },
    Circulos {
        cuantos: usize,
    },
    Comillas,
    Silencio {
        segundos: f32,
        /// Los años que pasan abajo mientras dura.
        anios: u32,
        /// El paso más rápido que deja el mando: más ya no sería silencio.
        hasta: usize,
    },
    Paquete,
    Destellos,
    /// Lo que no tiene vuelta: se pide dos veces.
    Decision {
        lamina: Lamina,
    },
    /// Sentarse y dejar que decida la máquina: tocar algo es levantarse.
    Asiento {
        segundos: f32,
    },
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Mirada {
    /// El descubrimiento del guion que cumple.
    pub cumple: String,
    pub nombre: String,
    /// Si es de las que llevan a la última hora.
    pub hilo: bool,
    /// Si ocurre del otro lado, con Irene.
    #[serde(default)]
    pub al_otro_lado: bool,
    /// Lo que se busca, dicho en voz baja.
    pub intencion: String,
    pub modo: Modo,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Contemplacion {
    pub circulo: u8,
    pub zona: String,
    pub al_otro_lado: String,
    pub ritmos: Vec<Ritmo>,
    pub miradas: Vec<Mirada>,
}

/// La condición sin lo de quedarse quieto: de eso se encarga la mirada.
fn sin_quietud(c: &Cond, partida: &Partida) -> bool {
    match c {
        Cond::Quieto { .. } => true,
        Cond::Cuando(c) => sin_quietud(c, partida),
        Cond::Todas(cs) => cs.iter().all(|c| sin_quietud(c, partida)),
        otra => otra.se_cumple(&partida.mundo, &partida.guion.llave),
    }
}

/// Los segundos de quietud que pide una condición.
fn quietud(c: &Cond) -> u32 {
    match c {
        Cond::Quieto { segundos } => *segundos,
        Cond::Cuando(c) => quietud(c),
        Cond::Todas(cs) => cs.iter().map(quietud).max().unwrap_or(0),
        _ => 0,
    }
}

fn nombra(c: &Cond, hecho: &str) -> bool {
    match c {
        Cond::Hizo(id) => id == hecho,
        Cond::Cuando(c) => nombra(c, hecho),
        Cond::Todas(cs) => cs.iter().any(|c| nombra(c, hecho)),
        _ => false,
    }
}

fn dias_de(efectos: &[Efecto]) -> i32 {
    efectos
        .iter()
        .map(|e| match e {
            Efecto::Sumar(clave, n) if clave == "dias_abajo" => *n,
            _ => 0,
        })
        .sum()
}

impl Contemplacion {
    pub fn leer(texto: &str) -> Result<Contemplacion, ron::error::SpannedError> {
        ron::Options::default()
            .with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME)
            .from_str(texto)
    }

    /// Si se está dentro de la cápsula, en su círculo.
    pub fn a_mano(&self, partida: &Partida) -> bool {
        partida.guion.circulo == self.circulo
            && partida
                .mundo
                .zona
                .as_deref()
                .is_some_and(|z| z == self.zona || z == self.al_otro_lado)
    }

    /// Si esa acción del guion se hace en la cubierta y no con la tecla de
    /// mirar.
    pub fn es_de_la_cubierta(&self, partida: &Partida, accion: &str) -> bool {
        partida.guion.circulo == self.circulo && self.miradas.iter().any(|m| m.cumple == accion)
    }

    fn descubrimiento<'a>(&self, partida: &'a Partida, m: &Mirada) -> Option<&'a Descubrimiento> {
        partida
            .guion
            .descubrimientos
            .iter()
            .find(|d| d.id == m.cumple)
    }

    /// Lo que se puede mirar ahora: primero el hilo, después lo demás.
    pub fn ofrecidas(&self, partida: &Partida) -> Vec<usize> {
        let mut v: Vec<usize> = (0..self.miradas.len())
            .filter(|i| {
                let m = &self.miradas[*i];
                !partida.mundo.hechos.contains(&m.cumple)
                    && self
                        .descubrimiento(partida, m)
                        .is_some_and(|d| sin_quietud(&d.requiere, partida))
            })
            .collect();
        v.sort_by_key(|i| !self.miradas[*i].hilo);
        v
    }

    /// Lo que el guion dice de esa mirada.
    pub fn que<'a>(&self, partida: &'a Partida, m: &Mirada) -> &'a str {
        self.descubrimiento(partida, m)
            .map(|d| d.que.as_str())
            .unwrap_or_default()
    }

    /// Lo que trae escrito, si es un mensaje.
    pub fn escrito<'a>(&self, partida: &'a Partida, m: &Mirada) -> Option<&'a str> {
        let ficha = self.descubrimiento(partida, m)?.da_ficha.as_deref()?;
        let f = partida.guion.fichas.iter().find(|f| f.id == ficha)?;
        Some(&f.texto)
    }

    /// Los días que pasan abajo por hacerlo: lo del descubrimiento y lo de
    /// las escenas que trae detrás.
    pub fn cuesta(&self, partida: &Partida, m: &Mirada) -> i32 {
        let propio = self
            .descubrimiento(partida, m)
            .map(|d| dias_de(&d.efectos))
            .unwrap_or(0);
        let escenas: i32 = partida
            .guion
            .escenas
            .iter()
            .filter(|e| nombra(&e.cuando, &m.cumple) && !partida.mundo.hechos.contains(&e.id))
            .map(|e| dias_de(&e.efectos))
            .sum();
        propio + escenas
    }

    /// Da por hecha una mirada: el guion contesta como si se hubiera hecho
    /// en su sitio y con la quietud que pide.
    pub fn cumplir(&self, partida: &mut Partida, m: &Mirada) -> Vec<Suceso> {
        let Some(d) = self.descubrimiento(partida, m) else {
            return Vec::new();
        };
        let (id, zona, pide) = (d.id.clone(), d.zona.clone(), quietud(&d.requiere));
        let antes = partida.mundo.zona.clone();
        let mut sucesos = Vec::new();
        if antes.as_deref() != Some(zona.as_str()) {
            sucesos.extend(partida.mover_a(Some(&zona)));
        }
        partida.mundo.quieto_segundos = partida.mundo.quieto_segundos.max(pide as f32);
        sucesos.extend(partida.explorar(&id));
        // De vuelta dentro, por si la escena que sigue es de aquí.
        if zona != self.zona || antes.as_deref() != Some(self.zona.as_str()) {
            sucesos.extend(partida.mover_a(Some(&self.zona)));
        }
        partida.mundo.quieto_segundos = 0.0;
        sucesos
    }
}

/// Años del Valle, dichos como los diría el narrador.
pub fn tiempo_en_palabras(dias: i32) -> String {
    const HASTA_VEINTINUEVE: [&str; 30] = [
        "",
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
    if dias <= 0 {
        return "ni un día".into();
    }
    if dias < 45 {
        return "unas semanas".into();
    }
    if dias < DIAS_POR_ANIO * 3 / 4 {
        return "unos meses".into();
    }
    let anios = ((dias + DIAS_POR_ANIO / 2) / DIAS_POR_ANIO).max(1) as usize;
    if anios == 1 {
        return "un año".into();
    }
    let hasta_cien = |n: usize| {
        if n < 30 {
            HASTA_VEINTINUEVE[n].to_string()
        } else {
            let (d, u) = (DECENAS[n / 10 - 3], n % 10);
            if u == 0 {
                d.to_string()
            } else {
                format!("{d} y {}", HASTA_VEINTINUEVE[u])
            }
        }
    };
    let n = match anios {
        100 => "cien".to_string(),
        a if a < 100 => hasta_cien(a),
        a if a < 200 => format!("ciento {}", hasta_cien(a - 100)),
        a if a < 300 => format!("doscientos {}", hasta_cien(a - 200)),
        _ => return "varios siglos".into(),
    };
    format!("{} años", n.trim_end())
}

/// Los años que han pasado abajo desde que entró en la cápsula.
pub fn abajo(mundo: &Mundo) -> i32 {
    mundo.claves.get("dias_abajo").copied().unwrap_or(0)
}

/// El mando: en qué paso está y por dónde va lo que se ve, que lo sigue
/// sin saltos.
#[derive(Debug, Clone, PartialEq)]
pub struct Mando {
    pub muesca: usize,
    valor: f32,
}

impl Default for Mando {
    fn default() -> Self {
        Mando::en(1)
    }
}

impl Mando {
    pub fn en(muesca: usize) -> Mando {
        Mando {
            muesca,
            valor: muesca as f32,
        }
    }

    /// Lo mueve un paso, sin pasar de `tope`. Dice si se movió.
    pub fn mover(&mut self, pasos: i32, tope: usize) -> bool {
        let nueva = (self.muesca as i32 + pasos).clamp(0, tope as i32) as usize;
        let cambia = nueva != self.muesca;
        self.muesca = nueva;
        cambia
    }

    pub fn avanzar(&mut self, dt: f32) {
        let hacia = self.muesca as f32;
        let paso = dt / SUAVIDAD_S;
        self.valor += (hacia - self.valor).clamp(-paso, paso);
    }

    /// Dónde está la aguja, entre pasos.
    pub fn valor(&self) -> f32 {
        self.valor
    }

    /// Si la aguja ya llegó al paso elegido.
    pub fn quieto(&self) -> bool {
        (self.valor - self.muesca as f32).abs() < 0.05
    }

    /// Segundos de lo que se mira por segundo de quien mira.
    pub fn factor(&self, ritmos: &[Ritmo]) -> f64 {
        let i = (self.valor.floor() as usize).min(ritmos.len() - 1);
        let j = (i + 1).min(ritmos.len() - 1);
        let f = (self.valor - i as f32).clamp(0.0, 1.0) as f64;
        (ritmos[i].factor.ln() * (1.0 - f) + ritmos[j].factor.ln() * f).exp()
    }

    /// Cuánto corre la mano, o el rato, con el mando ahí: cada paso
    /// multiplica por lo mismo, y «a su paso» es uno.
    pub fn apremio(&self) -> f32 {
        MAS_LENTO.powf(self.valor - 1.0)
    }
}

/// La libreta: cuántos círculos hay cerrados y cuánto lleva el que se dibuja.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Trazo {
    pub cerrados: usize,
    pub parte: f32,
}

impl Trazo {
    pub fn avanzar(&mut self, segundos: f32, cuantos: usize) {
        let mut queda = segundos;
        while self.cerrados < cuantos && queda > 0.0 {
            let dura = PRIMER_CIRCULO_S * MAS_LENTO.powi(self.cerrados as i32);
            let falta = (1.0 - self.parte) * dura;
            if queda < falta {
                self.parte += queda / dura;
                return;
            }
            queda -= falta;
            self.cerrados += 1;
            self.parte = 0.0;
        }
    }
}

/// Tres destellos, una pausa, tres destellos.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Destellos {
    dados: u32,
    desde: f32,
}

impl Destellos {
    /// La pausa que separa los dos grupos, y la que se pasa de larga.
    pub const PAUSA_S: f32 = 0.7;
    const OLVIDO_S: f32 = 6.0;

    pub fn avanzar(&mut self, dt: f32) {
        self.desde += dt;
        if self.dados > 0 && self.desde > Self::OLVIDO_S {
            *self = Destellos::default();
        }
    }

    pub fn dados(&self) -> u32 {
        self.dados
    }

    /// Si después de los tres primeros ya se ha callado lo bastante.
    pub fn hizo_la_pausa(&self) -> bool {
        self.dados == 3 && self.desde >= Self::PAUSA_S
    }

    /// Un destello más. Sin pausa después del tercero vuelve a empezar.
    /// Dice si con este ya está dicho.
    pub fn dar(&mut self) -> bool {
        if self.dados == 3 && self.desde < Self::PAUSA_S {
            self.dados = 0;
        }
        self.dados += 1;
        self.desde = 0.0;
        self.dados >= 6
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::guion;

    const RON: &str = include_str!("../../../assets/progresion/contemplacion.ron");

    fn lee(texto: &str) -> Contemplacion {
        Contemplacion::leer(texto).unwrap()
    }

    fn partida() -> Partida {
        let g = guion::leer(include_str!("../../../assets/guion/circulo_5.ron")).unwrap();
        let mut mundo = Mundo {
            circulo_abierto: 5,
            ..Mundo::default()
        };
        // La carta de Emil viene del círculo anterior.
        mundo.fichas.insert("quita_las_comillas".into());
        let mut p = Partida::nueva(g, mundo, 7);
        p.mover_a(Some("capsula"));
        p
    }

    #[test]
    fn cada_accion_del_guion_tiene_su_mirada_y_ninguna_se_inventa() {
        let c = lee(RON);
        let p = partida();
        let mut del_guion: Vec<&str> = p
            .guion
            .descubrimientos
            .iter()
            .map(|d| d.id.as_str())
            .collect();
        let mut miradas: Vec<&str> = c.miradas.iter().map(|m| m.cumple.as_str()).collect();
        del_guion.sort();
        miradas.sort();
        assert_eq!(miradas, del_guion);
        for m in &c.miradas {
            let d = c.descubrimiento(&p, m).unwrap();
            assert_eq!(m.al_otro_lado, d.zona == c.al_otro_lado, "{}", m.cumple);
            // Lo que el guion pide en segundos es lo que dura la mirada.
            let pide = quietud(&d.requiere) as f32;
            let dura = match m.modo {
                Modo::Gesto {
                    veces, ref pasos, ..
                } => {
                    // Cada gesto dice lo suyo, o ninguno dice nada.
                    assert!(pasos.is_empty() || pasos.len() == veces as usize);
                    0.0
                }
                Modo::Escuchar { segundos }
                | Modo::Silencio { segundos, .. }
                | Modo::Asiento { segundos } => segundos,
                _ => 0.0,
            };
            assert_eq!(pide, dura, "{}", m.cumple);
        }
    }

    /// Juega el círculo solo desde la cubierta, sin lo que se evita.
    fn jugar(p: &mut Partida, evita: &[&str]) -> Vec<String> {
        let c = lee(RON);
        let mut hechas = Vec::new();
        loop {
            let ofrecidas = c.ofrecidas(p);
            let Some(m) = ofrecidas
                .iter()
                .map(|i| &c.miradas[*i])
                .find(|m| !evita.contains(&m.cumple.as_str()))
            else {
                return hechas;
            };
            let sucesos = c.cumplir(p, m);
            assert!(
                sucesos
                    .iter()
                    .any(|s| matches!(s, Suceso::Descubrimiento { id } if *id == m.cumple)),
                "{} no se cumple",
                m.cumple
            );
            assert_eq!(p.mundo.zona.as_deref(), Some("capsula"));
            hechas.push(m.cumple.clone());
        }
    }

    const FINALES: [&str; 3] = [
        "volvio_antes_del_limite",
        "dejo_agotar_la_reserva",
        "envio_la_orden",
    ];

    #[test]
    fn el_circulo_entero_se_juega_desde_la_cubierta() {
        let mut p = partida();
        jugar(&mut p, &FINALES);
        for f in &p.guion.llave.fichas_valle {
            assert!(p.mundo.fichas.contains(f), "{f}");
        }
        assert!(p.mundo.fichas.contains("nos_ven_despacito"));
        assert!(!p.mundo.hechos.contains("la_ultima_hora"));
        // Lo demás se ata en el cuaderno.
        p.atar("error_de_categoria", "hacia_afuera");
        p.atar("la_quise_antes", "hacia_afuera");
        p.atar("nos_ven_despacito", "la_misma_palabra");
        assert!(p.mundo.hechos.contains("la_ultima_hora"));
        // Sin prisa: la última hora ofrece irse, y todo salvo eso.
        jugar(&mut p, &FINALES);
        assert!(p.mundo.hechos.contains("respondio_tres_pausa_tres"));
        assert!(!p.abrio_el_siguiente());
        jugar(&mut p, &FINALES[..2]);
        assert!(p.mundo.hechos.contains("volvio_por_decision"));
        assert!(p.abrio_el_siguiente());
        // Todas las fichas del círculo se ganan mirando.
        for f in &p.guion.fichas {
            assert!(p.mundo.fichas.contains(&f.id), "falta {}", f.id);
        }
    }

    #[test]
    fn el_hilo_solo_basta_para_llegar_a_la_ultima_hora() {
        let c = lee(RON);
        let mut p = partida();
        let de_lado: Vec<&str> = c
            .miradas
            .iter()
            .filter(|m| !m.hilo)
            .map(|m| m.cumple.as_str())
            .collect();
        let hechas = jugar(&mut p, &de_lado);
        assert_eq!(hechas.len(), 11, "{hechas:?}");
        p.atar("error_de_categoria", "hacia_afuera");
        p.atar("la_quise_antes", "hacia_afuera");
        p.atar("nos_ven_despacito", "la_misma_palabra");
        assert!(p.mundo.hechos.contains("la_ultima_hora"));
    }

    #[test]
    fn los_finales_no_salen_los_primeros_ni_por_descuido() {
        let c = lee(RON);
        let mut p = partida();
        let primera = c.ofrecidas(&p)[0];
        assert_eq!(c.miradas[primera].cumple, "la_ventana");
        let m = c.miradas[primera].clone();
        c.cumplir(&mut p, &m);
        let ofrecidas = c.ofrecidas(&p);
        assert_eq!(
            c.miradas[*ofrecidas.last().unwrap()].cumple,
            "volvio_antes_del_limite"
        );
        for m in &c.miradas {
            if ["volvio_antes_del_limite", "envio_la_orden"].contains(&m.cumple.as_str()) {
                assert!(matches!(m.modo, Modo::Decision { .. }));
            }
        }
        // Y ninguna acción del círculo sale suelta con la tecla de mirar.
        assert!(p.al_alcance().iter().all(|id| c.es_de_la_cubierta(&p, id)));
    }

    #[test]
    fn lo_que_cuesta_se_lee_del_guion() {
        let c = lee(RON);
        let mut p = partida();
        let de = |id: &str| c.miradas.iter().find(|m| m.cumple == id).unwrap().clone();
        assert_eq!(c.cuesta(&p, &de("la_ventana")), 4000);
        assert_eq!(c.cuesta(&p, &de("un_filosofo_en_prision")), 1000);
        assert_eq!(c.cuesta(&p, &de("releyo_a_noa")), 0, "pensar no cuesta");
        let antes = abajo(&p.mundo);
        c.cumplir(&mut p, &de("la_ventana"));
        assert_eq!(abajo(&p.mundo) - antes, 4000);
        assert_eq!(tiempo_en_palabras(4000), "once años");
        assert_eq!(tiempo_en_palabras(0), "ni un día");
        assert_eq!(tiempo_en_palabras(400), "un año");
        assert_eq!(tiempo_en_palabras(365 * 31), "treinta y un años");
        assert_eq!(tiempo_en_palabras(365 * 100), "cien años");
        assert_eq!(
            tiempo_en_palabras(365 * 134),
            "ciento treinta y cuatro años"
        );
        assert_eq!(tiempo_en_palabras(365 * 200), "doscientos años");
        for dias in (0..100_000).step_by(97) {
            assert!(!tiempo_en_palabras(dias).contains(|c: char| c.is_ascii_digit()));
        }
    }

    #[test]
    fn cada_toma_se_mueve_a_su_paso_y_no_a_otro() {
        let c = lee(RON);
        let Some(Modo::Grabaciones { tomas }) = c
            .miradas
            .iter()
            .map(|m| m.modo.clone())
            .find(|m| matches!(m, Modo::Grabaciones { .. }))
        else {
            panic!("sin grabaciones");
        };
        // No basta con dejar el mando en un sitio: no hay un paso para todas.
        for muesca in 0..c.ritmos.len() {
            assert!(tomas.iter().any(|t| t.aspecto(muesca) != Aspecto::SeMueve));
        }
        // Al mando le queda algo que enseñar por los dos lados.
        assert!(tomas.iter().any(|t| t.se_mueve.0 == 0));
        for t in &tomas {
            assert_eq!(t.aspecto(c.ritmos.len() - 1), Aspecto::Temblor);
        }
    }

    #[test]
    fn el_mando_llega_sin_saltos_y_no_se_sale() {
        let c = lee(RON);
        let mut m = Mando::default();
        assert!((m.factor(&c.ritmos) - 1.0).abs() < 1e-9);
        assert!(m.mover(1, 5));
        assert!(
            (m.factor(&c.ritmos) - 1.0).abs() < 1e-9,
            "la aguja va detrás"
        );
        m.avanzar(0.1);
        let f = m.factor(&c.ritmos);
        assert!(f > 1.0 && f < 60.0);
        m.avanzar(5.0);
        assert!(m.quieto() && (m.factor(&c.ritmos) - 60.0).abs() < 1e-6);
        for _ in 0..9 {
            m.mover(1, 3);
        }
        assert_eq!(m.muesca, 3);
        assert!(!m.mover(1, 3));
        for _ in 0..9 {
            m.mover(-1, 5);
        }
        m.avanzar(9.0);
        assert_eq!(m.muesca, 0);
        assert!((m.factor(&c.ritmos) - 0.1).abs() < 1e-9);
        assert!((Mando::en(1).apremio() - 1.0).abs() < 1e-6);
        assert!((Mando::en(3).apremio() - 9.0).abs() < 1e-4);
    }

    #[test]
    fn cada_circulo_tarda_mas_que_el_de_dentro() {
        let mut t = Trazo::default();
        t.avanzar(1.2, 7);
        assert_eq!(t.cerrados, 1);
        t.avanzar(1.2, 7);
        assert_eq!(t.cerrados, 1);
        assert!((t.parte - 1.0 / 3.0).abs() < 1e-3);
        // A su paso, los siete no se acaban en un cuarto de hora.
        let mut despacio = Trazo::default();
        despacio.avanzar(900.0, 7);
        assert!(despacio.cerrados < 7);
        // Y no se dibujan más de los que tocan.
        t.avanzar(1e6, 7);
        assert_eq!(
            t,
            Trazo {
                cerrados: 7,
                parte: 0.0
            }
        );
    }

    #[test]
    fn la_sena_es_tres_pausa_tres() {
        let mut d = Destellos::default();
        for _ in 0..3 {
            assert!(!d.dar());
            d.avanzar(0.3);
        }
        assert!(!d.hizo_la_pausa());
        // Sin pausa no es la seña: se empieza otra vez.
        assert!(!d.dar());
        assert_eq!(d.dados(), 1);
        d.dar();
        d.dar();
        d.avanzar(1.0);
        assert!(d.hizo_la_pausa());
        assert!(!d.dar());
        assert!(!d.dar());
        assert!(d.dar());
        // Y si se deja a medias, se olvida.
        let mut d = Destellos::default();
        d.dar();
        d.avanzar(10.0);
        assert_eq!(d.dados(), 0);
    }

    #[test]
    fn los_textos_no_llevan_cifras_ni_palabras_que_descubren() {
        let c = lee(RON);
        let textos = c
            .miradas
            .iter()
            .flat_map(|m| [&m.nombre, &m.intencion])
            .chain(c.miradas.iter().flat_map(|m| match &m.modo {
                Modo::Gesto { pasos, .. } => pasos.iter().collect::<Vec<_>>(),
                _ => Vec::new(),
            }))
            .chain(c.ritmos.iter().map(|r| &r.nombre));
        for t in textos {
            assert!(!t.contains(|c: char| c.is_ascii_digit()), "{t}");
            for no in ["salón", "auditorio", "público", "humano", "lluvia"] {
                assert!(!t.to_lowercase().contains(no), "{t}");
            }
        }
    }
}
