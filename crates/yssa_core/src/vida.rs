//! La vida de cada día en el Valle: quehaceres del narrador, las historias
//! de la gente y lo que el narrador va sabiendo de sus costumbres.
//!
//! Nada de esto da fichas ni toca el guion: se paga con lo único que el
//! narrador tiene, que es el tiempo. Los datos están en
//! `assets/progresion/vida.ron`. Lo que se lleva hecho va en las `claves`
//! del mundo, así que viaja con la partida guardada.

use crate::guion::{Cond, Dia, Hora, Llave, Mundo};
use crate::rutina::{Paradero, Rutinas};
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Vida {
    pub costumbres: Vec<Costumbre>,
    pub quehaceres: Vec<Quehacer>,
    pub hilos: Vec<Hilo>,
}

/// Una costumbre del narrador: se hace a fuerza de repetir sus quehaceres.
#[derive(Debug, Clone, Deserialize)]
pub struct Costumbre {
    pub id: String,
    pub nombre: String,
    /// Veces que hacen falta para cada grado y lo que el narrador anota al
    /// llegar, de menos a más.
    pub grados: Vec<(u32, String)>,
    /// Lo que se aprende al llegar a un grado (1, 2 o 3): el saber y la
    /// nota que lo cuenta.
    #[serde(default)]
    pub da: Vec<(usize, String, String)>,
}

/// Algo que el narrador puede hacer cada día en un sitio y a unas horas.
#[derive(Debug, Clone, Deserialize)]
pub struct Quehacer {
    pub id: String,
    pub costumbre: String,
    pub zona: String,
    pub dias: Vec<Dia>,
    pub desde: Hora,
    pub hasta: Hora,
    /// Lo que dice el aviso de la tecla.
    pub accion: String,
    pub texto: String,
    pub minutos: u32,
    #[serde(default = "siempre")]
    pub si: Cond,
    /// Solo con ese tiempo (`"seco"`, `"aire"`, `"bruma"`, `"gotea"`).
    #[serde(default)]
    pub con: Option<String>,
}

/// La historia de alguien: se sigue estando con esa persona en los
/// momentos de su semana que la cuentan, uno detrás de otro.
#[derive(Debug, Clone, Deserialize)]
pub struct Hilo {
    pub id: String,
    pub de: String,
    pub titulo: String,
    pub pasos: Vec<Paso>,
    /// Lo que queda anotado al terminarla.
    pub cierre: String,
    /// Lo que esa persona le deja enseñado al narrador: el saber y la nota.
    #[serde(default)]
    pub da: Option<(String, String)>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Paso {
    pub dias: Vec<Dia>,
    pub desde: Hora,
    pub hasta: Hora,
    pub zona: String,
    pub accion: String,
    pub texto: String,
    pub minutos: u32,
    /// Lo que el narrador sabe de este momento antes de vivirlo: se lee
    /// en el cuaderno y dice cuándo y dónde, sin cifras.
    pub pista: String,
}

fn siempre() -> Cond {
    Cond::Siempre
}

/// Lo que se puede hacer ahora mismo con la tecla de siempre.
#[derive(Debug, Clone, PartialEq)]
pub enum Oferta {
    /// El paso que toca de la historia de alguien que está al lado.
    Paso {
        hilo: String,
    },
    Quehacer {
        id: String,
    },
    /// Quedarse un rato con quien está al lado, en lo que esté haciendo.
    Acompanar {
        quien: String,
        tramo: usize,
    },
}

/// Lo que pasó al hacerlo.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Hecho {
    /// Minutos del Valle que costó.
    pub minutos: u32,
    /// Lo que se cuenta en pantalla.
    pub texto: String,
    /// Lo que el narrador anota al margen (un grado nuevo, una historia cerrada).
    pub notas: Vec<String>,
}

/// Minutos que se pasan con alguien al acompañarlo.
const RATO: u32 = 30;
/// Veces que hay que tratar a alguien para cada grado de trato.
const TRATOS: [(i32, &str); 3] = [(1, "de vista"), (3, "de saludo"), (6, "de confianza")];

fn dia_absoluto(mundo: &Mundo) -> i32 {
    mundo
        .instante
        .map_or(0, |i| (i.semana * 7 + i.dia.indice()) as i32)
}

fn en_horas(mundo: &Mundo, dias: &[Dia], desde: Hora, hasta: Hora) -> bool {
    mundo
        .instante
        .is_some_and(|i| dias.contains(&i.dia) && i.hora >= desde && i.hora < hasta)
}

fn clave(mundo: &Mundo, k: &str) -> i32 {
    mundo.claves.get(k).copied().unwrap_or(0)
}

/// ¿Ya se hizo hoy lo que apunta esa clave?
fn hoy(mundo: &Mundo, k: &str) -> bool {
    clave(mundo, k) == dia_absoluto(mundo) + 1
}

fn marcar_hoy(mundo: &mut Mundo, k: String) {
    let dia = dia_absoluto(mundo) + 1;
    mundo.claves.insert(k, dia);
}

impl Vida {
    pub fn leer(texto: &str) -> Result<Vida, ron::error::SpannedError> {
        ron::from_str(texto)
    }

    /// Cuántos pasos lleva de una historia.
    pub fn pasos_dados(&self, mundo: &Mundo, hilo: &str) -> usize {
        clave(mundo, &format!("h_{hilo}")).max(0) as usize
    }

    /// El grado de una costumbre: 0 si aún no lo es.
    pub fn grado(&self, mundo: &Mundo, costumbre: &str) -> usize {
        let veces = clave(mundo, &format!("c_{costumbre}"));
        self.costumbres
            .iter()
            .find(|c| c.id == costumbre)
            .map_or(0, |c| {
                c.grados.iter().filter(|(n, _)| veces >= *n as i32).count()
            })
    }

    /// El paso que toca de la historia de alguien que está cerca, si este
    /// es su momento. Como mucho, un paso de cada historia por día.
    fn paso_a_mano(&self, rutinas: &Rutinas, mundo: &Mundo, llave: &Llave) -> Option<&Hilo> {
        self.hilos.iter().find(|h| {
            let Some(paso) = h.pasos.get(self.pasos_dados(mundo, &h.id)) else {
                return false;
            };
            let en_su_sitio = mundo.zona.as_deref() == Some(paso.zona.as_str())
                || rutinas.paradero(&h.de, mundo, llave) == Some(Paradero::Zona(&paso.zona));
            mundo.cerca.contains(&h.de)
                && en_horas(mundo, &paso.dias, paso.desde, paso.hasta)
                && en_su_sitio
                && !hoy(mundo, &format!("hd_{}", h.id))
        })
    }

    /// Lo que la tecla de siempre haría ahora. Primero las historias, luego
    /// lo de cada día, y si no, quedarse con quien esté.
    pub fn a_mano(&self, rutinas: &Rutinas, mundo: &Mundo, llave: &Llave) -> Option<Oferta> {
        if let Some(h) = self.paso_a_mano(rutinas, mundo, llave) {
            return Some(Oferta::Paso { hilo: h.id.clone() });
        }
        let quehacer = self.quehaceres.iter().find(|q| {
            mundo.zona.as_deref() == Some(q.zona.as_str())
                && en_horas(mundo, &q.dias, q.desde, q.hasta)
                && q.si.se_cumple(mundo, llave)
                && q.con.as_deref().is_none_or(|con| {
                    mundo
                        .instante
                        .is_some_and(|i| crate::clima::clima(i).tiempo.cumple(con))
                })
                && !hoy(mundo, &format!("q_{}", q.id))
        });
        if let Some(q) = quehacer {
            return Some(Oferta::Quehacer { id: q.id.clone() });
        }
        // Por orden de nombre, para que no cambie de un cuadro al siguiente.
        let mut cerca: Vec<&String> = mundo.cerca.iter().collect();
        cerca.sort();
        cerca.into_iter().find_map(|quien| {
            let (tramo, _) = rutinas
                .tramo(quien, mundo, llave)
                // Quien está esperando no está en un rato de los suyos.
                .filter(|(tramo, _)| *tramo < crate::rutina::ESPERANDO)?;
            (!hoy(mundo, &format!("td_{quien}"))).then(|| Oferta::Acompanar {
                quien: quien.clone(),
                tramo,
            })
        })
    }

    /// Lo que dice el aviso de la tecla para una oferta.
    pub fn accion(&self, oferta: &Oferta, mundo: &Mundo) -> String {
        match oferta {
            Oferta::Paso { hilo } => self
                .hilos
                .iter()
                .find(|h| h.id == *hilo)
                .and_then(|h| h.pasos.get(self.pasos_dados(mundo, hilo)))
                .map(|p| p.accion.clone())
                .unwrap_or_default(),
            Oferta::Quehacer { id } => self
                .quehaceres
                .iter()
                .find(|q| q.id == *id)
                .map(|q| q.accion.clone())
                .unwrap_or_default(),
            Oferta::Acompanar { quien, .. } => {
                format!("Quedarte un rato con {}", nombre(quien))
            }
        }
    }

    /// Hace lo ofrecido: lo apunta en el mundo y dice qué pasó y cuánto
    /// costó. El tiempo lo cobra quien llama.
    pub fn hacer(&self, oferta: &Oferta, rutinas: &Rutinas, mundo: &mut Mundo) -> Hecho {
        let mut hecho = Hecho::default();
        match oferta {
            Oferta::Paso { hilo } => {
                let Some(h) = self.hilos.iter().find(|h| h.id == *hilo) else {
                    return hecho;
                };
                let dados = self.pasos_dados(mundo, hilo);
                let Some(paso) = h.pasos.get(dados) else {
                    return hecho;
                };
                hecho.minutos = paso.minutos;
                hecho.texto = paso.texto.clone();
                mundo.claves.insert(format!("h_{hilo}"), dados as i32 + 1);
                marcar_hoy(mundo, format!("hd_{hilo}"));
                self.tratar(&h.de, mundo, &mut hecho);
                if dados + 1 == h.pasos.len() {
                    mundo.hechos.insert(format!("hilo_{hilo}"));
                    hecho.notas.push(format!("«{}». {}", h.titulo, h.cierre));
                    if let Some((saber, nota)) = &h.da
                        && mundo.habilidades.insert(saber.clone())
                    {
                        hecho.notas.push(nota.clone());
                    }
                } else if dados == 0 {
                    hecho.notas.push(format!(
                        "Abro una hoja para {}: «{}».",
                        nombre(&h.de),
                        h.titulo
                    ));
                }
            }
            Oferta::Quehacer { id } => {
                let Some(q) = self.quehaceres.iter().find(|q| q.id == *id) else {
                    return hecho;
                };
                let antes = self.grado(mundo, &q.costumbre);
                // Lo que ya es costumbre se hace en menos rato.
                hecho.minutos = q.minutos * (10 - 2 * antes.min(3) as u32) / 10;
                hecho.texto = q.texto.clone();
                *mundo
                    .claves
                    .entry(format!("c_{}", q.costumbre))
                    .or_insert(0) += 1;
                marcar_hoy(mundo, format!("q_{id}"));
                self.al_repetir(&q.costumbre, antes, mundo, &mut hecho);
            }
            Oferta::Acompanar { quien, tramo } => {
                let hace = rutinas
                    .personajes
                    .iter()
                    .find(|r| r.quien == *quien)
                    .and_then(|r| r.tramos.get(*tramo))
                    .map(|t| t.hace.as_str())
                    .unwrap_or_default();
                hecho.minutos = RATO;
                hecho.texto = format!("Te quedas un rato con {}. {hace}", nombre(quien))
                    .trim_end()
                    .to_owned();
                // Quien lleva fruto lo comparte: el rato cuenta doble.
                let fruto = mundo.claves.get("m_fruto").copied().unwrap_or(0);
                if fruto > 0 && !hoy(mundo, &format!("td_{quien}")) {
                    mundo.claves.insert("m_fruto".into(), fruto - 1);
                    hecho.texto += " Sacas un fruto. Lo parte en dos y te devuelve la mitad.";
                    *mundo.claves.entry(format!("t_{quien}")).or_insert(0) += 1;
                }
                self.tratar(quien, mundo, &mut hecho);
            }
        }
        hecho
    }

    fn trajo_algo(&self, texto: &str) -> bool {
        texto.contains("Sacas un fruto")
    }

    /// Tras repetir una costumbre (aquí o en el oficio): si con esta vez
    /// sube de grado, lo anota y entrega lo que ese grado enseña.
    pub fn al_repetir(&self, costumbre: &str, antes: usize, mundo: &mut Mundo, hecho: &mut Hecho) {
        let ahora = self.grado(mundo, costumbre);
        let Some(c) = self.costumbres.iter().find(|c| c.id == costumbre) else {
            return;
        };
        if ahora <= antes {
            return;
        }
        hecho
            .notas
            .push(format!("{}: {}", c.nombre, c.grados[ahora - 1].1));
        for (grado, saber, nota) in &c.da {
            if *grado <= ahora && mundo.habilidades.insert(saber.clone()) {
                hecho.notas.push(nota.clone());
            }
        }
    }

    /// El trato con alguien: 0 sin trato, 1 de vista, 2 de saludo, 3 de
    /// confianza.
    pub fn trato(&self, mundo: &Mundo, quien: &str) -> usize {
        let veces = clave(mundo, &format!("t_{quien}"));
        TRATOS.iter().filter(|(n, _)| veces >= *n).count()
    }

    /// El próximo momento de la historia de alguien: cuántos minutos faltan
    /// para que empiece su siguiente paso (0 si es ahora mismo). Solo lo
    /// sabe quien ya se trata de saludo con esa persona.
    pub fn minutos_hasta_su_hora(&self, mundo: &Mundo, quien: &str) -> Option<u32> {
        if self.trato(mundo, quien) < 2 {
            return None;
        }
        let ahora = mundo.instante?;
        self.hilos
            .iter()
            .filter(|h| h.de == quien)
            .filter_map(|h| h.pasos.get(self.pasos_dados(mundo, &h.id)))
            .filter_map(|paso| {
                let de_hoy = ahora.hora.0 as i32 * 60 + ahora.hora.1 as i32;
                (0..8).find_map(|mas| {
                    let dia = Dia::desde_indice(ahora.dia.indice() + mas);
                    if !paso.dias.contains(&dia) {
                        return None;
                    }
                    let (desde, hasta) = (
                        paso.desde.0 as i32 * 60 + paso.desde.1 as i32,
                        paso.hasta.0 as i32 * 60 + paso.hasta.1 as i32,
                    );
                    if mas == 0 && de_hoy >= hasta {
                        return None;
                    }
                    Some((mas as i32 * 1440 + desde - de_hoy).max(0) as u32)
                })
            })
            .min()
    }

    /// Un rato con alguien cuenta una vez al día.
    fn tratar(&self, quien: &str, mundo: &mut Mundo, hecho: &mut Hecho) {
        if hoy(mundo, &format!("td_{quien}")) {
            return;
        }
        marcar_hoy(mundo, format!("td_{quien}"));
        let veces = mundo.claves.entry(format!("t_{quien}")).or_insert(0);
        *veces += 1;
        // Con un regalo se sube de dos en dos: cuenta el grado que se cruza.
        if let Some((_, trato)) = TRATOS
            .iter()
            .rev()
            .find(|(n, _)| *n == *veces || *n == *veces - 1 && self.trajo_algo(&hecho.texto))
        {
            hecho
                .notas
                .push(format!("Con {} ya me trato {trato}.", nombre(quien)));
        }
    }

    /// Si ver ahora a `quien` en esa zona es ver el momento que le toca de
    /// su historia, lo que el narrador anota (una sola vez por momento).
    pub fn pista_al_ver(&self, quien: &str, zona: &str, mundo: &Mundo) -> Option<String> {
        self.hilos.iter().filter(|h| h.de == quien).find_map(|h| {
            let dados = self.pasos_dados(mundo, &h.id);
            let paso = h.pasos.get(dados)?;
            (paso.zona == zona
                && en_horas(mundo, &paso.dias, paso.desde, paso.hasta)
                && !mundo.claves.contains_key(&format!("p_{}_{dados}", h.id)))
            .then(|| paso.pista.clone())
        })
    }

    /// Deja dicho que esa pista ya se anotó.
    pub fn pista_anotada(&self, quien: &str, mundo: &mut Mundo) {
        for h in self.hilos.iter().filter(|h| h.de == quien) {
            let dados = self.pasos_dados(mundo, &h.id);
            mundo.claves.insert(format!("p_{}_{dados}", h.id), 1);
        }
    }

    /// El narrador vio a alguien en lo suyo: lo recordará en el cuaderno.
    /// Devuelve `true` si es la primera vez.
    pub fn ver(&self, quien: &str, tramo: usize, mundo: &mut Mundo) -> bool {
        mundo
            .claves
            .insert(format!("v_{quien}_{tramo}"), 1)
            .is_none()
    }

    /// La gente de la que el narrador sabe algo, por orden de rutina.
    pub fn conocidos<'a>(&self, rutinas: &'a Rutinas, mundo: &Mundo) -> Vec<&'a str> {
        rutinas
            .personajes
            .iter()
            .filter(|r| {
                clave(mundo, &format!("t_{}", r.quien)) > 0
                    || (0..r.tramos.len())
                        .any(|i| mundo.claves.contains_key(&format!("v_{}_{i}", r.quien)))
            })
            .map(|r| r.quien.as_str())
            .collect()
    }

    /// La hoja de una persona en el cuaderno: cómo la trata el narrador, lo
    /// que sabe de su semana y por dónde va su historia. `lugar` da el
    /// nombre de una zona.
    pub fn hoja_de(
        &self,
        quien: &str,
        rutinas: &Rutinas,
        mundo: &Mundo,
        lugar: &dyn Fn(&str) -> String,
    ) -> String {
        let mut s = nombre(quien);
        let veces = clave(mundo, &format!("t_{quien}"));
        if let Some((_, trato)) = TRATOS.iter().rev().find(|(n, _)| veces >= *n) {
            s += &format!(" · {trato}");
        }
        for h in self.hilos.iter().filter(|h| h.de == quien) {
            let dados = self.pasos_dados(mundo, &h.id);
            if dados == 0 {
                continue;
            }
            s += &format!("\n\n«{}»", h.titulo);
            match h.pasos.get(dados) {
                Some(p) => s += &format!("\nMe falta: {}", p.pista),
                None => s += &format!("\n{}", h.cierre),
            }
        }
        // Si aún no hay historia abierta, queda lo que le llamó la atención.
        for h in self.hilos.iter().filter(|h| h.de == quien) {
            if self.pasos_dados(mundo, &h.id) == 0
                && mundo.claves.contains_key(&format!("p_{}_0", h.id))
                && let Some(p) = h.pasos.first()
            {
                s += &format!("\n\nMe fijé: {}", p.pista);
            }
        }
        let Some(r) = rutinas.personajes.iter().find(|r| r.quien == quien) else {
            return s;
        };
        // Primero lo de hoy, que es lo que se viene a mirar; lo de otros
        // días, hasta donde dé la hoja.
        let hoy = mundo.instante.map(|i| i.dia);
        let mut vistos: Vec<(bool, String)> = r
            .tramos
            .iter()
            .enumerate()
            .filter(|(i, t)| {
                t.zona != "fuera" && mundo.claves.contains_key(&format!("v_{quien}_{i}"))
            })
            .map(|(_, t)| {
                let linea = format!(
                    "\n· {}, {}: {}.",
                    dias_en_palabras(&t.dias),
                    franja(t.desde),
                    lugar(&t.zona)
                );
                (
                    hoy.is_some_and(|d| t.dias.contains(&d)),
                    mayuscula_tras_punto(&linea),
                )
            })
            .collect();
        vistos.sort_by_key(|(de_hoy, _)| !de_hoy);
        if !vistos.is_empty() {
            // El título y su renglón en blanco.
            let mut quedan = RENGLONES_DE_UNA_HOJA.saturating_sub(renglones(&s) + 2);
            s += "\n\nDónde anda";
            let total = vistos.len();
            for (i, (_, v)) in vistos.iter().enumerate() {
                let ocupa = renglones(v.trim_start_matches('\n'));
                // Si no cabe todo, el último renglón dice que hay más.
                let ultimo = i + 1 == total;
                if ocupa + usize::from(!ultimo) > quedan {
                    s += "\n· Y más apuntes, de otros días.";
                    break;
                }
                quedan -= ocupa;
                s += v;
            }
        }
        s
    }

    /// La hoja de las costumbres del narrador.
    pub fn hoja_de_costumbres(&self, mundo: &Mundo) -> String {
        const GRADOS: [&str; 4] = ["", "empezada", "de la casa", "de siempre"];
        let mut s = String::from("Costumbres");
        let mut alguna = false;
        for c in &self.costumbres {
            let g = self.grado(mundo, &c.id);
            if g == 0 {
                continue;
            }
            alguna = true;
            s += &format!("\n· {}, {}.", c.nombre, GRADOS[g.min(3)]);
        }
        if !alguna {
            s += "\nNinguna todavía. Se hacen a fuerza\nde repetir lo de cada día.";
        }
        s
    }
}

/// Los renglones que caben en una página del cuaderno y las letras que
/// entran en cada uno, contadas por lo bajo: la letra no es de ancho fijo.
pub const RENGLONES_DE_UNA_HOJA: usize = 17;
const LETRAS_POR_RENGLON: usize = 41;

/// Cuántos renglones ocupa un texto en una página del cuaderno, contando
/// los que se parten por largos.
pub fn renglones(texto: &str) -> usize {
    texto
        .lines()
        .map(|l| l.chars().count().max(1).div_ceil(LETRAS_POR_RENGLON))
        .sum()
}

fn mayuscula_tras_punto(linea: &str) -> String {
    // «\n· entre semana…» -> «\n· Entre semana…»
    let mut salida = String::with_capacity(linea.len());
    let mut toca = false;
    for c in linea.chars() {
        if toca && c.is_alphabetic() {
            salida.extend(c.to_uppercase());
            toca = false;
        } else {
            if c == '·' {
                toca = true;
            }
            salida.push(c);
        }
    }
    salida
}

pub fn nombre(quien: &str) -> String {
    let mut c = quien.chars();
    match c.next() {
        Some(p) => p.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

/// A qué altura del día empieza algo, sin cifras.
pub fn franja(desde: Hora) -> &'static str {
    match desde.0 {
        0..=5 => "de madrugada",
        6..=7 => "al amanecer",
        8..=11 => "por la mañana",
        12..=14 => "a mediodía",
        15..=17 => "por la tarde",
        18..=20 => "al caer la luz",
        _ => "de noche",
    }
}

pub fn dias_en_palabras(dias: &[Dia]) -> String {
    use Dia::*;
    let tiene = |d: Dia| dias.contains(&d);
    let laborables = [Lunes, Martes, Miercoles, Jueves, Viernes]
        .iter()
        .all(|d| tiene(*d));
    match (laborables, tiene(Sabado), tiene(Domingo)) {
        (true, true, true) => return "cada día".into(),
        (true, true, false) => return "de lunes a sábado".into(),
        (true, false, false) => return "entre semana".into(),
        _ => {}
    }
    let nombres: Vec<&str> = [
        (Lunes, "lunes"),
        (Martes, "martes"),
        (Miercoles, "miércoles"),
        (Jueves, "jueves"),
        (Viernes, "viernes"),
        (Sabado, "sábados"),
        (Domingo, "domingos"),
    ]
    .iter()
    .filter(|(d, _)| tiene(*d))
    .map(|(_, n)| *n)
    .collect();
    match nombres.as_slice() {
        [] => String::new(),
        [uno] => format!("los {uno}"),
        [varios @ .., ultimo] => format!("los {} y {ultimo}", varios.join(", ")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::guion::{self, Instante};
    use crate::mapa;

    fn rutinas() -> Rutinas {
        Rutinas::leer(include_str!("../../../assets/progresion/rutinas.ron")).unwrap()
    }

    fn vida() -> Vida {
        Vida::leer(include_str!("../../../assets/progresion/vida.ron")).unwrap()
    }

    fn llave() -> Llave {
        guion::leer(include_str!("../../../assets/guion/circulo_0.ron"))
            .unwrap()
            .llave
    }

    fn a_las(semana: u32, dia: Dia, hora: Hora, zona: &str, cerca: &[&str]) -> Mundo {
        Mundo {
            instante: Some(Instante { semana, dia, hora }),
            zona: Some(zona.into()),
            cerca: cerca.iter().map(|c| c.to_string()).collect(),
            ..Default::default()
        }
    }

    fn mover(m: &mut Mundo, semana: u32, dia: Dia, hora: Hora, zona: &str, cerca: &[&str]) {
        let otro = a_las(semana, dia, hora, zona, cerca);
        m.instante = otro.instante;
        m.zona = otro.zona;
        m.cerca = otro.cerca;
    }

    #[test]
    fn lo_escrito_cabe_en_el_mapa_y_en_las_rutinas() {
        let (v, r, ll) = (vida(), rutinas(), llave());
        let mapa = mapa::leer_zonas(include_str!("../../../assets/mapas/valle_c0/zonas.ron"))
            .expect("zonas.ron");
        let en_el_mapa = |z: &str| mapa.zonas.iter().any(|x| x.id == z);
        for q in &v.quehaceres {
            assert!(en_el_mapa(&q.zona), "{}: {}", q.id, q.zona);
            assert!(
                v.costumbres.iter().any(|c| c.id == q.costumbre),
                "{}: {}",
                q.id,
                q.costumbre
            );
            assert!(q.desde < q.hasta && !q.dias.is_empty(), "{}", q.id);
        }
        for c in &v.costumbres {
            assert_eq!(c.grados.len(), 3, "{}", c.id);
            assert!(c.grados.windows(2).all(|g| g[0].0 < g[1].0), "{}", c.id);
        }
        // Cada paso de una historia cae en un momento en que esa persona
        // está de verdad allí, a la vista, todos los días que dice.
        for h in &v.hilos {
            assert_eq!(h.pasos.len(), 3, "{}", h.id);
            for (i, p) in h.pasos.iter().enumerate() {
                assert!(en_el_mapa(&p.zona), "{}: {}", h.id, p.zona);
                let al_final = if p.hasta.1 == 0 {
                    (p.hasta.0 - 1, 59)
                } else {
                    (p.hasta.0, p.hasta.1 - 1)
                };
                for dia in &p.dias {
                    for hora in [p.desde, al_final] {
                        let m = a_las(0, *dia, hora, &p.zona, &[]);
                        assert_eq!(
                            r.paradero(&h.de, &m, &ll),
                            Some(Paradero::Zona(&p.zona)),
                            "{} paso {i} el {dia:?} a las {hora:?}",
                            h.id
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn nada_de_lo_que_se_lee_lleva_cifras_ni_nombra_la_sala() {
        let v = vida();
        let mut textos: Vec<&str> = Vec::new();
        for c in &v.costumbres {
            textos.push(&c.nombre);
            textos.extend(c.grados.iter().map(|(_, t)| t.as_str()));
        }
        for q in &v.quehaceres {
            textos.extend([q.accion.as_str(), q.texto.as_str()]);
        }
        for h in &v.hilos {
            textos.extend([h.titulo.as_str(), h.cierre.as_str()]);
            for p in &h.pasos {
                textos.extend([p.accion.as_str(), p.texto.as_str(), p.pista.as_str()]);
            }
        }
        for t in textos {
            assert!(!t.chars().any(|c| c.is_ascii_digit()), "{t}");
            let t = t.to_lowercase();
            for no in ["salón", "auditorio", "humano", "público"] {
                assert!(!t.contains(no), "{t}");
            }
        }
    }

    #[test]
    fn un_quehacer_se_hace_una_vez_al_dia_y_se_vuelve_costumbre() {
        let (v, r, ll) = (vida(), rutinas(), llave());
        let mut m = a_las(0, Dia::Lunes, (9, 0), "mercado_sur", &[]);
        let oferta = v.a_mano(&r, &m, &ll).expect("el pan");
        assert_eq!(
            oferta,
            Oferta::Quehacer {
                id: "comprar_el_pan".into()
            }
        );
        assert_eq!(v.accion(&oferta, &m), "Comprar el pan");
        let primero = v.hacer(&oferta, &r, &mut m);
        assert_eq!(primero.minutos, 30);
        assert_eq!(primero.notas.len(), 1, "el primer día se anota");
        assert_eq!(v.a_mano(&r, &m, &ll), None, "hoy ya está");
        // Fuera de hora, tampoco.
        mover(&mut m, 0, Dia::Martes, (15, 0), "mercado_sur", &[]);
        assert_eq!(v.a_mano(&r, &m, &ll), None);
        // A fuerza de días sube de grado y cuesta menos rato.
        let mut notas = 1;
        let mut ultimo = primero.minutos;
        for d in 1..9 {
            mover(
                &mut m,
                d / 7,
                Dia::desde_indice(d % 7),
                (9, 0),
                "mercado_sur",
                &[],
            );
            let oferta = v.a_mano(&r, &m, &ll).expect("cada día");
            let h = v.hacer(&oferta, &r, &mut m);
            notas += h.notas.len();
            ultimo = h.minutos;
        }
        assert_eq!(v.grado(&m, "pan"), 3);
        assert_eq!(notas, 3, "una nota por grado");
        assert!(ultimo < primero.minutos);
        assert!(
            m.hechos.is_empty() && m.vinculos.is_empty(),
            "no toca el guion"
        );
    }

    #[test]
    fn una_historia_se_sigue_paso_a_paso_en_su_dia_y_su_hora() {
        let (v, r, ll) = (vida(), rutinas(), llave());
        // Edda come sola el martes a mediodía; antes de esa hora no hay paso.
        let mut m = a_las(0, Dia::Martes, (12, 0), "casa_edda", &["edda"]);
        assert!(!matches!(v.a_mano(&r, &m, &ll), Some(Oferta::Paso { .. })));
        mover(&mut m, 0, Dia::Martes, (13, 10), "casa_edda", &["edda"]);
        let paso = v.a_mano(&r, &m, &ll).expect("el segundo plato");
        assert_eq!(
            paso,
            Oferta::Paso {
                hilo: "segundo_plato".into()
            }
        );
        let h = v.hacer(&paso, &r, &mut m);
        assert!(h.texto.contains("dos platos"));
        assert_eq!(v.pasos_dados(&m, "segundo_plato"), 1);
        // El mismo día no se da otro paso, aunque sea su hora.
        mover(
            &mut m,
            0,
            Dia::Martes,
            (18, 30),
            "casa_edda_corredor",
            &["edda"],
        );
        assert!(!matches!(v.a_mano(&r, &m, &ll), Some(Oferta::Paso { .. })));
        // El tercero no vale antes que el segundo.
        mover(
            &mut m,
            0,
            Dia::Miercoles,
            (18, 30),
            "casa_edda_corredor",
            &["edda"],
        );
        assert!(!matches!(v.a_mano(&r, &m, &ll), Some(Oferta::Paso { .. })));
        mover(
            &mut m,
            0,
            Dia::Jueves,
            (7, 30),
            "casa_edda_fondo",
            &["edda"],
        );
        let paso = v.a_mano(&r, &m, &ll).expect("los frascos");
        v.hacer(&paso, &r, &mut m);
        mover(
            &mut m,
            0,
            Dia::Viernes,
            (18, 30),
            "casa_edda_corredor",
            &["edda"],
        );
        let paso = v.a_mano(&r, &m, &ll).expect("el corredor");
        let fin = v.hacer(&paso, &r, &mut m);
        assert!(fin.notas.iter().any(|n| n.contains("El segundo plato")));
        assert!(m.hechos.contains("hilo_segundo_plato"));
        assert!(m.vinculos.is_empty(), "el vínculo del guion no se toca");
        // Y ya no hay más pasos: queda acompañarla, otro día.
        mover(&mut m, 1, Dia::Lunes, (13, 10), "casa_edda", &["edda"]);
        assert!(matches!(
            v.a_mano(&r, &m, &ll),
            Some(Oferta::Acompanar { .. })
        ));
        let hoja = v.hoja_de("edda", &r, &m, &|z| z.to_owned());
        assert!(
            hoja.contains("«El segundo plato»") && hoja.contains("de saludo"),
            "{hoja}"
        );
    }

    #[test]
    fn la_hoja_de_alguien_cabe_aunque_se_sepa_todo_de_su_semana() {
        let (v, r) = (vida(), rutinas());
        for quien in ["edda", "clara", "ari", "joel", "emil"] {
            let mut m = a_las(0, Dia::Jueves, (16, 0), "casa_orla", &[]);
            // Se le ha visto en todos sus sitios y su historia va empezada.
            for i in 0..20 {
                m.claves.insert(format!("v_{quien}_{i}"), 1);
            }
            m.claves.insert(format!("t_{quien}"), 9);
            for h in v.hilos.iter().filter(|h| h.de == quien) {
                m.claves.insert(format!("h_{}", h.id), 1);
            }
            let hoja = v.hoja_de(quien, &r, &m, &|z| z.replace('_', " "));
            assert!(
                renglones(&hoja) <= RENGLONES_DE_UNA_HOJA,
                "{quien}: {} renglones\n{hoja}",
                renglones(&hoja)
            );
            assert!(hoja.contains("Dónde anda"), "{hoja}");
        }
        // Lo de hoy va delante: un jueves, la tarde de Edda en casa de Orla.
        let mut m = a_las(0, Dia::Jueves, (16, 0), "casa_orla", &[]);
        for i in 0..20 {
            m.claves.insert(format!("v_edda_{i}"), 1);
        }
        let hoja = v.hoja_de("edda", &r, &m, &|z| z.replace('_', " "));
        let jueves = hoja.find("Los jueves").expect("lo del jueves");
        let domingos = hoja.find("Los domingos").unwrap_or(usize::MAX);
        assert!(jueves < domingos, "{hoja}");
        // Y quien tiene poco apuntado lo ve todo, sin aviso de que hay más.
        let mut m = a_las(0, Dia::Jueves, (16, 0), "casa_orla", &[]);
        m.claves.insert("v_edda_0".into(), 1);
        let hoja = v.hoja_de("edda", &r, &m, &|z| z.to_owned());
        assert!(!hoja.contains("Y más apuntes"), "{hoja}");
    }

    #[test]
    fn acompanar_cuenta_lo_que_hace_y_el_cuaderno_lo_recuerda() {
        let (v, r, ll) = (vida(), rutinas(), llave());
        // Clara no tiene historia aquí: la del guion es la suya.
        let mut m = a_las(0, Dia::Sabado, (16, 30), "barrio_luz", &["clara"]);
        // Si ese sábado hace el tiempo de un quehacer del barrio, ya está hecho.
        marcar_hoy(&mut m, "q_polvo_en_la_franja".into());
        let oferta = v.a_mano(&r, &m, &ll).expect("acompañar");
        let Oferta::Acompanar { quien, tramo } = &oferta else {
            panic!("{oferta:?}");
        };
        assert_eq!(quien, "clara");
        assert!(v.ver("clara", *tramo, &mut m));
        assert!(
            !v.ver("clara", *tramo, &mut m),
            "solo la primera vez es nuevo"
        );
        let h = v.hacer(&oferta, &r, &mut m);
        assert!(h.texto.contains("Pasea a Noa"), "{}", h.texto);
        assert_eq!(h.minutos, RATO);
        assert_eq!(v.a_mano(&r, &m, &ll), None, "una vez al día");
        assert_eq!(v.conocidos(&r, &m), vec!["clara"]);
        let hoja = v.hoja_de("clara", &r, &m, &|z| z.replace('_', " "));
        assert!(
            hoja.contains("Los sábados, por la tarde: barrio luz."),
            "{hoja}"
        );
        assert!(!hoja.chars().any(|c| c.is_ascii_digit()), "{hoja}");
    }

    #[test]
    fn los_dias_y_las_horas_se_dicen_sin_cifras() {
        use Dia::*;
        assert_eq!(
            dias_en_palabras(&[Lunes, Martes, Miercoles, Jueves, Viernes]),
            "entre semana"
        );
        assert_eq!(dias_en_palabras(&[Martes, Jueves]), "los martes y jueves");
        assert_eq!(dias_en_palabras(&[Domingo]), "los domingos");
        assert_eq!(franja((13, 0)), "a mediodía");
        assert_eq!(franja((19, 0)), "al caer la luz");
    }

    #[test]
    fn los_quehaceres_del_clima_piden_su_tiempo() {
        let (v, r, ll) = (vida(), rutinas(), llave());
        let q = v
            .quehaceres
            .iter()
            .find(|q| q.id == "contar_el_goteo")
            .unwrap();
        let (mut con, mut sin) = (0, 0);
        for h in 0..(21 * 24) {
            let i = Instante::desde_segundos(h as f64 * 3600.0);
            if i.hora < q.desde || i.hora >= q.hasta {
                continue;
            }
            let m = a_las(i.semana, i.dia, i.hora, &q.zona, &[]);
            let gotea = crate::clima::clima(i).tiempo.gotea();
            let ofrece = v.a_mano(&r, &m, &ll) == Some(Oferta::Quehacer { id: q.id.clone() });
            assert_eq!(
                ofrece, gotea,
                "semana {} {:?} {:?}",
                i.semana, i.dia, i.hora
            );
            con += u32::from(gotea);
            sin += u32::from(!gotea);
        }
        assert!(con > 0 && sin > 0);
        for q in v.quehaceres.iter().filter_map(|q| q.con.as_deref()) {
            assert!(
                ["seco", "aire", "bruma", "gotea", "alta"].contains(&q),
                "{q}"
            );
        }
    }

    #[test]
    fn las_costumbres_y_las_historias_ensenan_saberes() {
        let (v, r, ll) = (vida(), rutinas(), llave());
        // El primer paseo por el lindero ya deja la zancada.
        let mut m = a_las(0, Dia::Lunes, (17, 0), "lindero", &[]);
        marcar_hoy(&mut m, "q_hebra_al_aire".into());
        let oferta = v.a_mano(&r, &m, &ll).expect("caminar el lindero");
        let hecho = v.hacer(&oferta, &r, &mut m);
        assert!(m.habilidades.contains("zancada"), "{hecho:?}");
        assert!(hecho.notas.iter().any(|n| n.contains("zancada")));
        // Lo que enseña cada cosa tiene nombre y nota, y no se repite.
        let mut saberes: Vec<&str> = v
            .costumbres
            .iter()
            .flat_map(|c| {
                c.da.iter().map(|(g, s, n)| {
                    assert!((1..=3).contains(g) && !n.is_empty(), "{}", c.id);
                    s.as_str()
                })
            })
            .chain(
                v.hilos
                    .iter()
                    .filter_map(|h| h.da.as_ref().map(|(s, _)| s.as_str())),
            )
            .collect();
        let cuantos = saberes.len();
        saberes.sort();
        saberes.dedup();
        assert_eq!(saberes.len(), cuantos);
        for s in [
            "zancada",
            "apoyo",
            "dejar_correr",
            "hasta_la_luz",
            "pronostico",
        ] {
            assert!(saberes.contains(&s), "{s}");
        }
    }

    #[test]
    fn un_fruto_compartido_cuenta_doble_y_la_hora_de_alguien_se_sabe() {
        let (v, r, ll) = (vida(), rutinas(), llave());
        let mut m = a_las(0, Dia::Sabado, (16, 30), "barrio_luz", &["clara"]);
        marcar_hoy(&mut m, "q_polvo_en_la_franja".into());
        m.claves.insert("m_fruto".into(), 1);
        let oferta = v.a_mano(&r, &m, &ll).unwrap();
        let hecho = v.hacer(&oferta, &r, &mut m);
        assert!(hecho.texto.contains("fruto"), "{}", hecho.texto);
        assert_eq!(m.claves.get("m_fruto"), Some(&0));
        assert_eq!(m.claves.get("t_clara"), Some(&2));
        // Sin trato no se sabe la hora de nadie; con trato, sí, y cae en su día.
        let mut m = a_las(0, Dia::Lunes, (7, 0), "plaza_mayor", &[]);
        assert_eq!(v.minutos_hasta_su_hora(&m, "edda"), None);
        m.claves.insert("t_edda".into(), 3);
        let faltan = v
            .minutos_hasta_su_hora(&m, "edda")
            .expect("la hora de Edda");
        let paso = &v.hilos.iter().find(|h| h.de == "edda").unwrap().pasos[0];
        let llega = Instante::desde_segundos((7 * 60 + faltan) as f64 * 60.0);
        assert!(
            paso.dias.contains(&llega.dia) && llega.hora >= paso.desde && llega.hora < paso.hasta
        );
        assert_eq!(v.trato(&m, "edda"), 2);
    }
}
