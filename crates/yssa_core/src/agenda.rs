//! La agenda del círculo 2: las semanas que quedan hasta el ensayo, vistas
//! como un tablero. Es el círculo jugado como juego de gestión contra el
//! calendario.
//!
//! No añade nada al guion: las citas son sus eventos (con el día y la hora
//! que ya traen), y el trabajo son descubrimientos suyos que aquí llevan
//! horas en vez de hacerse de una tecla. Lo que se decide es dónde se está
//! cada día: el sótano pide horas seguidas y la casa llama a su hora.

use serde::Deserialize;

use crate::clima::minutos_de;
use crate::guion::{Cond, Dia, Hora, Instante};
use crate::partida::{Partida, Suceso};
use crate::pista::Pista;

const DIA: u64 = 1440;

/// Cuántos renglones deja la página izquierda para el tablero pintado.
pub const HUECO_DEL_TABLERO: usize = 8;
/// Dónde se apunta lo trabajado en el día, y qué día era.
const TRABAJADO: &str = "ag_hoy";
const DIA_DE_TRABAJO: &str = "ag_dia";
/// Lo que se lee cuando hoy ya no se puede trabajar más.
pub const NO_CABE_HOY: &str = "Con sueño no se toca esto. Mañana.";

/// Cuántas cosas por hacer caben en la lista.
const CABEN: usize = 6;

/// Cómo se apunta un evento del guion en la agenda.
#[derive(Debug, Clone, Deserialize)]
pub struct Cita {
    pub evento: String,
    pub nombre: String,
    /// El hecho desde el que se sabe la fecha; sin él, se sabe siempre.
    #[serde(default)]
    pub desde: Option<String>,
}

/// Un descubrimiento del guion que lleva horas de trabajo.
#[derive(Debug, Clone, Deserialize)]
pub struct Tarea {
    pub cumple: String,
    pub nombre: String,
    pub horas: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Agenda {
    pub circulo: u8,
    /// Semanas que se pintan en el tablero.
    pub semanas: u32,
    /// El evento para el que se prepara todo, cómo se dice y el hecho
    /// desde el que se sabe su fecha.
    pub plazo: String,
    pub plazo_dice: String,
    pub plazo_desde: String,
    /// Con este hecho la agenda ya no hace falta: se cierra.
    pub hasta: String,
    /// Las horas de trabajo que aguanta un día, y entre qué horas.
    pub jornada: u32,
    pub de_hora: u32,
    pub a_hora: u32,
    pub citas: Vec<Cita>,
    pub tareas: Vec<Tarea>,
}

/// Cómo quedó, o va a quedar, una cita.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Estado {
    PorVenir,
    /// Con la ventana abierta ahora mismo.
    Abierta,
    Atendida,
    Perdida,
}

/// Una cita en su día.
#[derive(Debug, Clone, PartialEq)]
pub struct Apunte {
    pub evento: String,
    pub nombre: String,
    pub lugar: String,
    pub hora: Hora,
    pub estado: Estado,
}

/// Lo que se puede ir a hacer ahora.
#[derive(Debug, Clone, PartialEq)]
pub enum Que {
    /// Una cita con la ventana abierta.
    Cita,
    /// Trabajo que lleva horas: el índice de la tarea.
    Tarea(usize),
    /// Donde sigue la historia.
    Cabo,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Pendiente {
    pub que: Que,
    pub nombre: String,
    pub lugar: String,
    /// Minutos que le quedan: de ventana a una cita, de trabajo a una tarea.
    pub quedan: u64,
}

fn clave(partida: &Partida, k: &str) -> u64 {
    partida.mundo.claves.get(k).copied().unwrap_or(0).max(0) as u64
}

fn ahora(partida: &Partida) -> u64 {
    minutos_de(partida.instante())
}

fn minuto_de(semana: u32, dia: Dia, hora: Hora) -> u64 {
    (semana as u64 * 7 + dia.indice() as u64) * DIA + hora.0 as u64 * 60 + hora.1 as u64
}

/// Cuándo cae un evento, si su disparador lo dice.
enum Fecha {
    Una(u32, Dia, Hora),
    CadaSemana(Dia, Hora),
}

fn fecha(c: &Cond) -> Option<Fecha> {
    match c {
        Cond::Momento {
            semana, dia, desde, ..
        } => Some(Fecha::Una(*semana, *dia, *desde)),
        Cond::CadaSemana { dia, desde, .. } => Some(Fecha::CadaSemana(*dia, *desde)),
        Cond::Todas(cs) => cs.iter().find_map(fecha),
        Cond::Cuando(c) => fecha(c),
        _ => None,
    }
}

/// Con menos que esto no merece la pena ponerse, en minutos.
const UN_RATO: u64 = 30;

pub fn nombre_del_dia(dia: Dia) -> &'static str {
    [
        "lunes",
        "martes",
        "miércoles",
        "jueves",
        "viernes",
        "sábado",
        "domingo",
    ][dia.indice() as usize]
}

/// El día en que se está: «Jueves, segunda semana».
pub fn dia_en_letras(i: Instante) -> String {
    let dia = nombre_del_dia(i.dia);
    let mut letras = dia.chars();
    let dia: String = letras
        .next()
        .map(|c| c.to_uppercase().chain(letras).collect())
        .unwrap_or_default();
    match ordinal(i.semana + 1) {
        // Desde ahí se pierde la cuenta.
        "otra" => dia,
        semana => format!("{dia}, {semana} semana"),
    }
}

fn ordinal(semana: u32) -> &'static str {
    match semana {
        1 => "primera",
        2 => "segunda",
        3 => "tercera",
        4 => "cuarta",
        5 => "quinta",
        6 => "sexta",
        7 => "séptima",
        8 => "octava",
        9 => "novena",
        10 => "décima",
        11 => "undécima",
        12 => "duodécima",
        _ => "otra",
    }
}

fn en_letras(n: u64) -> &'static str {
    const N: [&str; 22] = [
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
    ];
    N.get(n as usize).copied().unwrap_or("muchos")
}

/// A qué hora, como se dice en casa: sin cifras.
pub fn a_que_hora(hora: Hora) -> String {
    let h = hora.0;
    let parte = match h {
        0..=4 => "de la madrugada",
        5..=11 => "de la mañana",
        12 => "",
        13..=19 => "de la tarde",
        _ => "de la noche",
    };
    if h == 12 && hora.1 == 0 {
        return "a mediodía".into();
    }
    let doce = match h % 12 {
        0 => 12,
        x => x,
    };
    let media = if hora.1 >= 30 { " y media" } else { "" };
    if doce == 1 {
        format!("a la una{media} {parte}").trim_end().to_owned()
    } else {
        let n = match doce {
            2..=12 => en_letras(doce as u64),
            _ => "doce",
        };
        format!("a las {n}{media} {parte}").trim_end().to_owned()
    }
}

/// Cuánto trabajo es, dicho de palabra.
pub fn cuanto_trabajo(minutos: u64) -> String {
    match minutos {
        0..=45 => "un rato".into(),
        46..=89 => "una hora".into(),
        90..=269 => format!("{} horas", en_letras((minutos + 30) / 60)),
        270..=419 => "medio día".into(),
        420..=600 => "un día de trabajo".into(),
        601..=840 => "día y medio".into(),
        _ => "dos días".into(),
    }
}

/// Cuánto se tarda en llegar andando: lo que mide el camino, a paso del
/// narrador, y un rato más si hay que cambiar de hoja.
pub fn viaje_min(distancia_px: f32, otra_hoja: bool) -> u32 {
    // 230 px por segundo de andar, y cinco minutos del Valle por segundo.
    let andando = (distancia_px.max(0.0) / 230.0 * 5.0).round() as u32;
    andando.clamp(10, 150) + if otra_hoja { 60 } else { 0 }
}

impl Agenda {
    pub fn leer(texto: &str) -> Result<Agenda, String> {
        ron::from_str(texto).map_err(|e| format!("agenda.ron: {e}"))
    }

    /// Si en este círculo se lleva agenda, y todavía hace falta.
    pub fn abierta(&self, partida: &Partida) -> bool {
        partida.guion.circulo == self.circulo
            && !partida.mundo.hechos.contains(&self.hasta)
            && !partida.terminada()
    }

    /// Si esa acción del guion lleva horas: no se hace de una tecla.
    pub fn es_tarea(&self, accion: &str) -> bool {
        self.tareas.iter().any(|t| t.cumple == accion)
    }

    /// La semana y el día de hoy.
    pub fn hoy(&self, partida: &Partida) -> (u32, Dia) {
        let i = partida.instante();
        (i.semana, i.dia)
    }

    /// Cómo se llama una cita en la agenda.
    fn nombre_de(&self, evento: &str) -> Option<&Cita> {
        self.citas.iter().find(|c| c.evento == evento)
    }

    /// Las citas apuntadas para un día, por su hora.
    pub fn dia(&self, partida: &Partida, semana: u32, dia: Dia) -> Vec<Apunte> {
        let ahora = ahora(partida);
        let abiertos: Vec<&str> = partida
            .eventos_abiertos()
            .map(|(e, _)| e.id.as_str())
            .collect();
        let mut apuntes: Vec<Apunte> = partida
            .guion
            .eventos
            .iter()
            .filter_map(|e| {
                let cita = self.nombre_de(&e.id)?;
                if cita
                    .desde
                    .as_ref()
                    .is_some_and(|h| !partida.mundo.hechos.contains(h))
                {
                    return None;
                }
                let hora = match fecha(&e.disparador)? {
                    Fecha::Una(s, d, h) if s == semana && d == dia => h,
                    Fecha::CadaSemana(d, h) if d == dia => h,
                    _ => return None,
                };
                let empieza = minuto_de(semana, dia, hora);
                let acaba = empieza + e.ventana_min as u64;
                let estado = if empieza > ahora {
                    Estado::PorVenir
                } else if abiertos.contains(&e.id.as_str()) && ahora <= acaba {
                    Estado::Abierta
                } else if partida.notas.iter().any(|n| {
                    n.evento == e.id && (empieza..=acaba + 1).contains(&minutos_de(n.cuando))
                }) {
                    Estado::Perdida
                } else {
                    Estado::Atendida
                };
                Some(Apunte {
                    evento: e.id.clone(),
                    nombre: cita.nombre.clone(),
                    lugar: e.lugar.clone(),
                    hora,
                    estado,
                })
            })
            .collect();
        apuntes.sort_by_key(|a| a.hora);
        apuntes
    }

    /// Los días que faltan para lo que se prepara; `None` si ya pasó o
    /// todavía no se sabe la fecha.
    pub fn dias_para_el_plazo(&self, partida: &Partida) -> Option<u64> {
        if !partida.mundo.hechos.contains(&self.plazo_desde) {
            return None;
        }
        let e = partida.guion.eventos.iter().find(|e| e.id == self.plazo)?;
        let Fecha::Una(s, d, _) = fecha(&e.disparador)? else {
            return None;
        };
        let (hs, hd) = self.hoy(partida);
        let hoy = hs as u64 * 7 + hd.indice() as u64;
        (s as u64 * 7 + d.indice() as u64).checked_sub(hoy)
    }

    /// El trabajo que le queda a una tarea, en minutos.
    fn queda_de(&self, partida: &Partida, tarea: &Tarea) -> u64 {
        (tarea.horas as u64 * 60).saturating_sub(clave(partida, &format!("ag_{}", tarea.cumple)))
    }

    /// Lo que se puede ir a hacer ahora, en el orden en que se lee: primero
    /// quien espera, luego el trabajo, luego por dónde sigue la historia.
    pub fn pendientes(&self, partida: &Partida) -> Vec<Pendiente> {
        let mut p: Vec<Pendiente> = partida
            .eventos_abiertos()
            .map(|(e, quedan)| Pendiente {
                que: Que::Cita,
                nombre: self
                    .nombre_de(&e.id)
                    .map_or_else(|| "Te esperan".to_owned(), |c| c.nombre.clone()),
                lugar: e.lugar.clone(),
                quedan,
            })
            .collect();
        let mundo = &partida.mundo;
        for (i, t) in self.tareas.iter().enumerate() {
            let Some(d) = partida
                .guion
                .descubrimientos
                .iter()
                .find(|d| d.id == t.cumple)
            else {
                continue;
            };
            if mundo.hechos.contains(&d.id) || !d.requiere.se_cumple(mundo, &partida.guion.llave) {
                continue;
            }
            p.push(Pendiente {
                que: Que::Tarea(i),
                nombre: t.nombre.clone(),
                lugar: d.zona.clone(),
                quedan: self.queda_de(partida, t),
            });
        }
        if let Some(Pista::Lugar(zona)) = self.cabo(partida)
            && !p.iter().any(|x| x.lugar == zona)
        {
            p.push(Pendiente {
                que: Que::Cabo,
                nombre: "Por donde sigue".to_owned(),
                lugar: zona.to_owned(),
                quedan: 0,
            });
        }
        p.truncate(CABEN);
        p
    }

    /// Por dónde seguir. Hasta el día del plazo la llave del círculo queda
    /// detrás de una fecha y no de un sitio: señalarla mandaría a esperar
    /// donde aún no hay nada. Mientras tanto se señala lo que lo prepara, y
    /// si ya está todo, nada.
    pub fn cabo<'a>(&self, partida: &'a Partida) -> Option<Pista<'a>> {
        if !self.abierta(partida) || partida.mundo.hechos.contains(&self.plazo) {
            return partida.pista();
        }
        std::iter::once(&self.plazo_desde)
            .chain(self.tareas.iter().map(|t| &t.cumple))
            .find_map(|h| partida.paso_hacia(h))
            .map(Pista::Lugar)
    }

    /// Trabaja unos minutos en una tarea, estando en su sitio. Cuando se
    /// acaba, se cumple en el guion. Dice si quedó hecha.
    pub fn trabajar(
        &self,
        partida: &mut Partida,
        tarea: usize,
        minutos: u64,
    ) -> (bool, Vec<Suceso>) {
        let Some(t) = self.tareas.get(tarea) else {
            return (false, Vec::new());
        };
        if !partida.al_alcance().contains(&t.cumple.as_str()) {
            return (false, Vec::new());
        }
        let k = format!("ag_{}", t.cumple);
        let lleva = (clave(partida, &k) + minutos).min(t.horas as u64 * 60);
        // Lo trabajado hoy se cuenta desde el día en que se hace.
        let hoy = self.trabajado_hoy(partida) + minutos;
        let dia = ahora(partida) / DIA;
        let claves = &mut partida.mundo.claves;
        claves.insert(DIA_DE_TRABAJO.to_owned(), dia as i32);
        claves.insert(TRABAJADO.to_owned(), hoy as i32);
        partida.mundo.claves.insert(k, lleva as i32);
        if lleva < t.horas as u64 * 60 {
            return (false, Vec::new());
        }
        (true, partida.explorar(&t.cumple))
    }

    /// Los minutos que ya se han trabajado hoy.
    fn trabajado_hoy(&self, partida: &Partida) -> u64 {
        let claves = &partida.mundo.claves;
        if claves.get(DIA_DE_TRABAJO).copied() == Some((ahora(partida) / DIA) as i32) {
            clave(partida, TRABAJADO)
        } else {
            0
        }
    }

    /// Los minutos de trabajo que aún caben hoy si se empieza dentro de un
    /// rato: con sueño o de noche no se toca nada de lo que hay que traer
    /// de vuelta.
    pub fn cabe_hoy(&self, partida: &Partida, dentro_de: u64) -> u64 {
        let empieza = ahora(partida) % DIA + dentro_de;
        if empieza < self.de_hora as u64 * 60 {
            return 0;
        }
        (self.a_hora as u64 * 60)
            .saturating_sub(empieza)
            .min((self.jornada as u64 * 60).saturating_sub(self.trabajado_hoy(partida)))
    }

    /// Los minutos que faltan para poder seguir la tarea que cumple algo del
    /// guion: nada, si hoy todavía cabe. Los pocos minutos que sobran al final del
    /// día no cuentan, salvo que basten para acabarla.
    pub fn hasta_poder_seguir(&self, partida: &Partida, accion: &str) -> u64 {
        let cabe = self.cabe_hoy(partida, 0);
        let queda = self
            .tareas
            .iter()
            .find(|t| t.cumple == accion)
            .map_or(0, |t| self.queda_de(partida, t));
        if cabe > 0 && (cabe >= UN_RATO || cabe >= queda) {
            return 0;
        }
        self.hasta_que_abre(partida)
    }

    fn hasta_que_abre(&self, partida: &Partida) -> u64 {
        let (del_dia, empieza) = (ahora(partida) % DIA, self.de_hora as u64 * 60);
        if del_dia < empieza {
            empieza - del_dia
        } else {
            empieza + DIA - del_dia
        }
    }

    /// Si esa tarea se puede seguir aquí y ahora.
    pub fn a_mano(&self, partida: &Partida, tarea: usize) -> bool {
        self.tareas
            .get(tarea)
            .is_some_and(|t| partida.al_alcance().contains(&t.cumple.as_str()))
    }

    /// El trabajo que le queda a una tarea, en minutos.
    pub fn queda(&self, partida: &Partida, tarea: usize) -> u64 {
        self.tareas
            .get(tarea)
            .map_or(0, |t| self.queda_de(partida, t))
    }

    /// Las dos páginas. `nombre` dice cómo se llama cada zona y `camino`,
    /// los minutos que se tarda en llegar a ella (nada, si ya se está). El
    /// cursor de la derecha solo cuenta en el día de hoy.
    pub fn hoja(
        &self,
        partida: &Partida,
        (semana, dia): (u32, Dia),
        cursor: usize,
        nombre: &dyn Fn(&str) -> String,
        camino: &dyn Fn(&str) -> Option<u32>,
    ) -> (String, String) {
        let hoy = self.hoy(partida);
        let mut izquierda = format!("La agenda{}", "\n".repeat(HUECO_DEL_TABLERO + 1));
        izquierda += &format!(
            "Hoy es {}, {} semana.\n",
            nombre_del_dia(hoy.1),
            ordinal(hoy.0 + 1)
        );
        izquierda += &match self.dias_para_el_plazo(partida) {
            Some(0) => format!("Hoy es {}.\n", self.plazo_dice),
            Some(1) => format!("Mañana es {}.\n", self.plazo_dice),
            Some(n) => format!("Faltan {} días para {}.\n", en_letras(n), self.plazo_dice),
            None => String::new(),
        };
        izquierda += "Ocre: por venir. Verde: estuviste.\nRojo: faltaste.";

        let es_hoy = (semana, dia) == hoy;
        let mut derecha = if es_hoy {
            String::from("Hoy\n")
        } else {
            format!(
                "El {} de la {} semana\n",
                nombre_del_dia(dia),
                ordinal(semana + 1)
            )
        };
        let apuntes = self.dia(partida, semana, dia);
        if apuntes.is_empty() {
            derecha += "Nada apuntado.\n";
        }
        for a in &apuntes {
            let como = match a.estado {
                Estado::PorVenir => "",
                Estado::Abierta => " Es ahora.",
                Estado::Atendida => " Estuviste.",
                Estado::Perdida => " Faltaste.",
            };
            derecha += &format!("· {}, {}.{como}\n", a.nombre, a_que_hora(a.hora));
        }
        if !es_hoy {
            if (semana, dia.indice()) > (hoy.0, hoy.1.indice()) {
                derecha += "\nF  dejar que llegue ese día.\nSi alguien llama antes, se para.";
            }
            return (izquierda, derecha.trim_end().to_owned());
        }
        derecha += "\nPor hacer\n";
        let pendientes = self.pendientes(partida);
        if pendientes.is_empty() {
            derecha += "Nada que no pueda esperar.";
            return (izquierda, derecha);
        }
        let cursor = cursor.min(pendientes.len() - 1);
        for (i, p) in pendientes.iter().enumerate() {
            let marca = if i == cursor { "»" } else { "·" };
            derecha += &format!("{marca} {}\n", p.nombre);
        }
        let p = &pendientes[cursor];
        let sitio = nombre(&p.lugar);
        derecha += "\n";
        derecha += &match p.que {
            Que::Cita => format!("{sitio}. Te esperan todavía: {}.", cuanto_trabajo(p.quedan)),
            Que::Tarea(_) => format!("{sitio}. Trabajo que queda: {}.", cuanto_trabajo(p.quedan)),
            Que::Cabo => format!("{sitio}."),
        };
        // El coste, a la vista antes de gastarlo.
        let de_camino = camino(&p.lugar);
        derecha += &match de_camino {
            Some(minutos) => format!("\nEl camino: {}.", cuanto_trabajo(minutos as u64)),
            None => "\nYa estás allí.".to_owned(),
        };
        if p.que == Que::Cita && de_camino.is_some_and(|m| m as u64 >= p.quedan) {
            derecha += "\nYa no llegarías a tiempo.";
        }
        // Y lo que ese trabajo se llevaría por delante, dicho antes de ir.
        if let Que::Tarea(_) = p.que {
            let camino = de_camino.unwrap_or(0) as u64;
            let cabe = self.cabe_hoy(partida, camino);
            if cabe == 0 {
                derecha += &format!("\n{NO_CABE_HOY}");
            } else if cabe < p.quedan {
                derecha += &format!("\nHoy cabe: {}.", cuanto_trabajo(cabe));
            }
            let fin = ahora(partida) + camino + p.quedan.min(cabe);
            let pisa = apuntes
                .iter()
                .find(|a| a.estado == Estado::PorVenir && minuto_de(semana, dia, a.hora) < fin);
            if let Some(a) = pisa {
                derecha += &format!("\nAntes de acabar te llamarán: {}.", a.nombre);
            }
        }
        (izquierda, derecha)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::guion::{self, Mundo};
    use crate::vida::{RENGLONES_DE_UNA_HOJA, renglones};

    const AGENDA: &str = include_str!("../../../assets/progresion/agenda.ron");
    const CIRCULO_2: &str = include_str!("../../../assets/guion/circulo_2.ron");

    fn agenda() -> Agenda {
        Agenda::leer(AGENDA).expect("agenda.ron")
    }

    fn circulo_2() -> Partida {
        let g = guion::leer(CIRCULO_2).expect("circulo_2.ron");
        let mundo = Mundo {
            circulo_abierto: 2,
            ..Default::default()
        };
        Partida::nueva(g, mundo, 7)
    }

    fn nombre(zona: &str) -> String {
        format!("Instituto · {}", zona.replace('_', " "))
    }

    #[test]
    fn todo_lo_de_la_agenda_esta_en_el_guion() {
        let (a, p) = (agenda(), circulo_2());
        assert_eq!(a.circulo, p.guion.circulo);
        for c in &a.citas {
            let e = p
                .guion
                .eventos
                .iter()
                .find(|e| e.id == c.evento)
                .unwrap_or_else(|| panic!("{} no es un evento del guion", c.evento));
            // Lo que se sabe de antemano tiene día en el guion.
            if c.desde.is_none() {
                assert!(
                    fecha(&e.disparador).is_some(),
                    "{} no tiene día en el guion: no se puede apuntar",
                    c.evento
                );
            }
        }
        for t in &a.tareas {
            assert!(
                p.guion.descubrimientos.iter().any(|d| d.id == t.cumple),
                "{} no es una acción del guion",
                t.cumple
            );
            assert!(t.horas > 0);
        }
        assert!(p.guion.eventos.iter().any(|e| e.id == a.plazo));
    }

    #[test]
    fn el_primer_dia_ya_se_sabe_cuanto_falta_y_que_hay_el_sabado() {
        let (a, mut p) = (agenda(), circulo_2());
        assert!(a.abierta(&p));
        let (semana, dia) = a.hoy(&p);
        assert_eq!(dia, Dia::Lunes);
        // Mientras no haya fecha en la pared del sótano, no se cuenta.
        assert_eq!(a.dias_para_el_plazo(&p), None);
        assert!(a.dia(&p, 4, Dia::Lunes).is_empty());
        p.mundo.hechos.insert(a.plazo_desde.clone());
        assert_eq!(a.dias_para_el_plazo(&p), Some(28));
        assert_eq!(a.dia(&p, 4, Dia::Lunes).len(), 1);
        let sabado = a.dia(&p, semana, Dia::Sabado);
        assert!(
            sabado
                .iter()
                .any(|x| x.evento == "ev_sabado_medir_c2" && x.estado == Estado::PorVenir),
            "{sabado:?}"
        );
    }

    #[test]
    fn faltar_y_estar_se_apuntan_distinto() {
        let (a, mut p) = (agenda(), circulo_2());
        let (semana, _) = a.hoy(&p);
        // El sábado en el terreno; el domingo, en ninguna parte.
        p.avanzar(5.0 * 86400.0 + 2.0 * 3600.0);
        p.mover_a(Some("terreno"));
        p.avanzar(6.0 * 3600.0);
        p.mover_a(None);
        p.avanzar(2.0 * 86400.0);
        let sabado = a.dia(&p, semana, Dia::Sabado);
        assert_eq!(sabado[0].estado, Estado::Atendida, "{sabado:?}");
        let domingo = a.dia(&p, semana, Dia::Domingo);
        assert_eq!(domingo[0].estado, Estado::Perdida, "{domingo:?}");
    }

    #[test]
    fn el_trabajo_lleva_sus_horas_y_al_acabar_lo_cumple_el_guion() {
        let (a, mut p) = (agenda(), circulo_2());
        let i = a
            .tareas
            .iter()
            .position(|t| t.cumple == "comparo_grabaciones_con_emil")
            .expect("la tarea");
        let lista = a.pendientes(&p);
        let en_lista = lista
            .iter()
            .find(|x| x.que == Que::Tarea(i))
            .expect("se ofrece desde el primer día");
        assert_eq!(en_lista.lugar, "sotano");
        // Lejos del sótano no se adelanta nada.
        assert!(!a.trabajar(&mut p, i, 60).0);
        assert_eq!(
            a.pendientes(&p)
                .iter()
                .find(|x| x.que == Que::Tarea(i))
                .map(|x| x.quedan),
            Some(en_lista.quedan)
        );
        p.mover_a(Some("sotano"));
        let total = a.tareas[i].horas as u64 * 60;
        assert!(!a.trabajar(&mut p, i, total - 30).0);
        assert!(!p.mundo.hechos.contains("comparo_grabaciones_con_emil"));
        let (hecho, _) = a.trabajar(&mut p, i, 30);
        assert!(hecho);
        assert!(p.mundo.hechos.contains("comparo_grabaciones_con_emil"));
        assert!(!a.pendientes(&p).iter().any(|x| x.que == Que::Tarea(i)));
    }

    #[test]
    fn las_paginas_caben_y_no_llevan_cifras() {
        let (a, mut p) = (agenda(), circulo_2());
        let mut vistas = Vec::new();
        for paso in 0..30 {
            let hoy = a.hoy(&p);
            for cursor in 0..CABEN {
                vistas.push(a.hoja(&p, hoy, cursor, &nombre, &|_| Some(95)));
            }
            vistas.push(a.hoja(&p, (hoy.0, Dia::Domingo), 0, &nombre, &|_| None));
            p.avanzar(17.0 * 3600.0);
            if paso % 3 == 0 {
                p.mover_a(Some("casa_narrador"));
            }
        }
        for (izquierda, derecha) in vistas {
            for pagina in [&izquierda, &derecha] {
                assert!(
                    renglones(pagina) <= RENGLONES_DE_UNA_HOJA,
                    "no cabe ({} renglones):\n{pagina}",
                    renglones(pagina)
                );
                assert!(
                    !pagina.chars().any(|c| c.is_ascii_digit()),
                    "lleva cifras:\n{pagina}"
                );
            }
        }
    }

    #[test]
    fn la_tarea_avisa_de_la_cita_que_se_llevaria_por_delante() {
        let (a, mut p) = (agenda(), circulo_2());
        // Del lunes a las siete al sábado a las siete: la cita de medir es a las ocho.
        p.avanzar(5.0 * 24.0 * 3600.0);
        let hoy = a.hoy(&p);
        assert_eq!(hoy.1, Dia::Sabado);
        let (_, derecha) = a.hoja(&p, hoy, 0, &nombre, &|_| Some(30));
        assert!(
            derecha.contains("Antes de acabar te llamarán: Medir con Ari."),
            "{derecha}"
        );
        // Un día sin citas no avisa de nada.
        let (a, p) = (agenda(), circulo_2());
        let (_, derecha) = a.hoja(&p, a.hoy(&p), 0, &nombre, &|_| Some(30));
        assert!(!derecha.contains("Antes de acabar"), "{derecha}");
    }

    #[test]
    fn la_agenda_dice_si_ya_no_se_llega_a_una_cita() {
        let (a, mut p) = (agenda(), circulo_2());
        // Sábado, un rato antes de que Ari deje de medir.
        p.avanzar((5.0 * 24.0 + 4.7) * 3600.0);
        let hoy = a.hoy(&p);
        let lejos = a.hoja(&p, hoy, 0, &nombre, &|_| Some(90)).1;
        assert!(lejos.contains("Ya no llegarías a tiempo."), "{lejos}");
        let cerca = a.hoja(&p, hoy, 0, &nombre, &|_| Some(5)).1;
        assert!(cerca.contains("Te esperan todavía"), "{cerca}");
        assert!(!cerca.contains("Ya no llegarías"), "{cerca}");
    }

    #[test]
    fn quien_ya_trabajo_su_jornada_espera_a_la_siguiente() {
        let (a, mut p) = (agenda(), circulo_2());
        let tarea = a.tareas[0].cumple.clone();
        assert_eq!(a.hasta_poder_seguir(&p, &tarea), 0);
        // De las siete de la mañana a las diez de la noche.
        p.avanzar(15.0 * 3600.0);
        assert_eq!(a.cabe_hoy(&p, 0), 0);
        assert_eq!(a.hasta_poder_seguir(&p, &tarea), 8 * 60);
        p.avanzar(8.0 * 3600.0);
        assert_eq!(a.hasta_poder_seguir(&p, &tarea), 0);
    }

    #[test]
    fn por_unos_minutos_no_se_manda_a_trabajar() {
        let (a, mut p) = (agenda(), circulo_2());
        let tarea = a.tareas[0].cumple.clone();
        assert_eq!(a.hasta_poder_seguir(&p, &tarea), 0);
        while a.cabe_hoy(&p, 0) > 10 {
            p.avanzar(60.0);
        }
        assert!(a.cabe_hoy(&p, 0) > 0);
        assert!(a.hasta_poder_seguir(&p, &tarea) > 8 * 60);
    }

    #[test]
    fn por_donde_sigue_no_manda_a_esperar_al_dia_del_ensayo() {
        let (a, mut p) = (agenda(), circulo_2());
        // La llave del círculo está en la meseta, detrás del ensayo; antes
        // hay que preparar el viaje en el sótano.
        assert_eq!(p.pista(), None);
        assert_eq!(a.cabo(&p), Some(Pista::Lugar("sotano")));
        // Pasado el ensayo, vuelve a mandar la llave.
        p.mundo.hechos.insert(a.plazo.clone());
        assert_eq!(a.cabo(&p), p.pista());
    }

    #[test]
    fn el_trabajo_va_por_jornadas_y_llega_a_tiempo_quien_no_lo_deja() {
        // Quien trabaja su jornada cada día, sin faltar a las citas de
        // media mañana, acaba antes del jueves de la segunda semana, que
        // es cuando Vera habla en el sótano; y no antes del lunes.
        let (a, mut p) = (agenda(), circulo_2());
        p.mover_a(Some("sotano"));
        let mut acabo = None;
        for hora in 0..35 * 24u64 {
            // Los días de cita, por la mañana no se está.
            let (_, dia) = a.hoy(&p);
            let cita = matches!(dia, Dia::Sabado | Dia::Domingo) && hora % 24 < 8;
            p.acercarse(["vera".to_owned(), "mara".to_owned()].into());
            let libre = (0..a.tareas.len()).find(|i| a.a_mano(&p, *i));
            if let Some(i) = libre
                && !cita
                && a.cabe_hoy(&p, 0) >= 60
            {
                a.trabajar(&mut p, i, 60);
            }
            if p.mundo.hechos.contains("firma_de_mara") {
                acabo = Some(ahora(&p) / DIA);
                break;
            }
            p.avanzar(3600.0);
        }
        let dia = acabo.expect("se acaba a tiempo para el ensayo");
        assert!((7..=9).contains(&dia), "acaba el día {dia}");
    }

    #[test]
    fn con_sueno_no_se_trabaja() {
        let (a, mut p) = (agenda(), circulo_2());
        assert_eq!(a.cabe_hoy(&p, 0), 8 * 60);
        p.mover_a(Some("sotano"));
        a.trabajar(&mut p, 0, 7 * 60);
        assert_eq!(a.cabe_hoy(&p, 0), 60);
        // De noche, nada; y al día siguiente se empieza de cero.
        p.avanzar(15.0 * 3600.0);
        assert_eq!(a.cabe_hoy(&p, 0), 0);
        let (_, derecha) = a.hoja(&p, a.hoy(&p), 0, &nombre, &|_| None);
        assert!(derecha.contains(NO_CABE_HOY), "{derecha}");
        p.avanzar(9.0 * 3600.0);
        assert_eq!(a.cabe_hoy(&p, 0), 8 * 60);
        // Desde un día que no ha llegado se ofrece esperarlo.
        let (_, otro) = a.hoja(&p, (1, Dia::Lunes), 0, &nombre, &|_| None);
        assert!(otro.contains("dejar que llegue"), "{otro}");
        let (_, ayer) = a.hoja(&p, (0, Dia::Lunes), 0, &nombre, &|_| None);
        assert!(!ayer.contains("dejar que llegue"), "{ayer}");
    }

    #[test]
    fn las_horas_se_dicen_como_en_casa() {
        assert_eq!(a_que_hora((8, 0)), "a las ocho de la mañana");
        assert_eq!(a_que_hora((12, 0)), "a mediodía");
        assert_eq!(a_que_hora((20, 0)), "a las ocho de la noche");
        assert_eq!(a_que_hora((17, 0)), "a las cinco de la tarde");
        assert_eq!(a_que_hora((13, 30)), "a la una y media de la tarde");
        assert_eq!(a_que_hora((5, 0)), "a las cinco de la mañana");
        assert_eq!(cuanto_trabajo(180), "tres horas");
        assert_eq!(cuanto_trabajo(360), "medio día");
        assert_eq!(cuanto_trabajo(480), "un día de trabajo");
        assert_eq!(viaje_min(0.0, false), 10);
        assert_eq!(viaje_min(2300.0, false), 50);
        assert_eq!(viaje_min(100000.0, true), 210);
    }
}
