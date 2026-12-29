//! El oficio del Valle: recoger lo que la tierra suelta, sembrar la franja
//! de cultivo y hacer cosas con las manos.
//!
//! De los libros: se guarda semilla desde la Larga Noche, se siembra donde
//! está la luz, el agua es la de la condensación, y al pie de los grandes
//! árboles se acumula un sedimento fino que abona. Aquí solo se recoge lo
//! que ya ha caído: nadie raspa.
//!
//! Nada de esto da fichas ni toca el guion. Lo que se lleva encima, lo
//! sembrado y lo tendido van en las claves del mundo y se guardan con él.

use serde::Deserialize;

use crate::clima::{self, Tiempo};
use crate::guion::Mundo;
use crate::vida::Hecho;

#[derive(Debug, Clone, Deserialize)]
pub struct Oficio {
    pub materias: Vec<Materia>,
    pub sitios: Vec<Sitio>,
    pub cultivos: Vec<Cultivo>,
    pub bancales: Vec<Bancal>,
    pub recetas: Vec<Receta>,
}

/// Algo que se lleva encima.
#[derive(Debug, Clone, Deserialize)]
pub struct Materia {
    pub id: String,
    /// Como se escribe en una lista: «fibra», «cordel».
    pub nombre: String,
    /// Para qué sirve, en una línea del cuaderno.
    pub sirve: String,
}

/// Un sitio del mapa donde se recoge algo que vuelve con los días.
#[derive(Debug, Clone, Deserialize)]
pub struct Sitio {
    pub id: String,
    pub zona: String,
    /// En px del mapa pintado.
    pub sitio: (f32, f32),
    pub da: String,
    pub cuanto: i32,
    /// Días que tarda en volver a haber.
    pub vuelve_en: i32,
    /// Solo con ese tiempo (`"aire"`, `"gotea"`, `"seco"`).
    #[serde(default)]
    pub con: Option<String>,
    pub accion: String,
    pub texto: String,
    pub minutos: u32,
    /// El dibujo de `vegetacion` que lo señala en el mapa.
    #[serde(default)]
    pub dibujo: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Cultivo {
    pub id: String,
    pub nombre: String,
    /// Días regados que tarda en estar para recoger.
    pub dias: i32,
    pub da: Vec<(String, i32)>,
}

/// Un bancal de la franja de cultivo. Cada uno es de un cultivo.
#[derive(Debug, Clone, Deserialize)]
pub struct Bancal {
    pub zona: String,
    pub sitio: (f32, f32),
    pub cultivo: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Receta {
    pub id: String,
    pub nombre: String,
    pub pide: Vec<(String, i32)>,
    pub da: (String, i32),
    /// Dónde se hace.
    pub zona: String,
    pub minutos: u32,
    /// La costumbre y el grado que hacen falta para que salga.
    #[serde(default)]
    pub sabe: Option<(String, usize)>,
    pub texto: String,
}

/// Lo que se puede hacer con las manos en el sitio donde se está.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Faena {
    Recoger { sitio: String },
    Sembrar { bancal: usize },
    Regar { bancal: usize },
    Abonar { bancal: usize },
    Cosechar { bancal: usize },
}

/// Cómo está un bancal, para dibujarlo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Etapa {
    Vacio,
    Sembrado,
    Brote,
    Mata,
    Maduro,
}

/// A qué distancia se alcanza un sitio o un bancal.
pub const A_MANO: f32 = 46.0;
/// Lo que cabe en el depósito de la franja, en riegos.
pub const DEPOSITO_LLENO: i32 = 6;
/// Lo que deja en el depósito un día que gotea.
const POR_DIA_DE_GOTEO: i32 = 3;
/// Cuánto se puede llevar encima de cada cosa.
pub const CABE: i32 = 9;

fn clave(mundo: &Mundo, k: &str) -> i32 {
    mundo.claves.get(k).copied().unwrap_or(0)
}

fn hoy(mundo: &Mundo) -> i32 {
    mundo.instante.map_or(0, |i| clima::dia_de(i) as i32)
}

fn tiempo(mundo: &Mundo) -> Tiempo {
    mundo
        .instante
        .map_or(Tiempo::Templado, |i| clima::clima(i).tiempo)
}

/// Cuánto se lleva de algo.
pub fn lleva(mundo: &Mundo, materia: &str) -> i32 {
    clave(mundo, &format!("m_{materia}"))
}

fn dar(mundo: &mut Mundo, materia: &str, cuanto: i32) {
    let n = mundo.claves.entry(format!("m_{materia}")).or_insert(0);
    *n = (*n + cuanto).clamp(0, CABE);
}

fn cerca(a: (f32, f32), b: (f32, f32)) -> bool {
    (a.0 - b.0).hypot(a.1 - b.1) <= A_MANO
}

impl Oficio {
    pub fn leer(texto: &str) -> Result<Oficio, ron::error::SpannedError> {
        ron::from_str(texto)
    }

    pub fn materia<'a>(&'a self, id: &'a str) -> &'a str {
        self.materias
            .iter()
            .find(|m| m.id == id)
            .map_or(id, |m| m.nombre.as_str())
    }

    fn cultivo(&self, bancal: usize) -> Option<&Cultivo> {
        let b = self.bancales.get(bancal)?;
        self.cultivos.iter().find(|c| c.id == b.cultivo)
    }

    /// Pone al día lo que pasó en la franja mientras no se miraba: cada día
    /// que goteó o se regó, lo sembrado crece; cada día que goteó, el
    /// depósito sube. Hay que llamarlo antes de leer o cambiar la franja.
    pub fn poner_al_dia(&self, mundo: &mut Mundo) {
        let hoy = hoy(mundo);
        let visto = clave(mundo, "of_dia");
        if visto >= hoy {
            return;
        }
        let mut deposito = clave(mundo, "of_deposito");
        // Como mucho se repasan diez semanas: más allá, ya da igual.
        for dia in visto.max(hoy - 70)..hoy {
            let goteo = clima::goteo_el_dia(dia as u32);
            if goteo {
                deposito = (deposito + POR_DIA_DE_GOTEO).min(DEPOSITO_LLENO);
            }
            for b in 0..self.bancales.len() {
                if clave(mundo, &format!("b{b}_dia")) == 0 {
                    continue;
                }
                let regado = clave(mundo, &format!("b{b}_riego")) == dia + 1;
                if goteo || regado {
                    *mundo.claves.entry(format!("b{b}_crece")).or_insert(0) += 1;
                }
            }
        }
        mundo.claves.insert("of_deposito".into(), deposito);
        mundo.claves.insert("of_dia".into(), hoy);
    }

    /// Riegos que quedan en el depósito de la franja.
    pub fn deposito(&self, mundo: &Mundo) -> i32 {
        clave(mundo, "of_deposito")
    }

    pub fn etapa(&self, bancal: usize, mundo: &Mundo) -> Etapa {
        let Some(cultivo) = self.cultivo(bancal) else {
            return Etapa::Vacio;
        };
        if clave(mundo, &format!("b{bancal}_dia")) == 0 {
            return Etapa::Vacio;
        }
        let crece = clave(mundo, &format!("b{bancal}_crece"));
        if crece >= cultivo.dias {
            Etapa::Maduro
        } else if crece * 2 >= cultivo.dias {
            Etapa::Mata
        } else if crece > 0 {
            Etapa::Brote
        } else {
            Etapa::Sembrado
        }
    }

    fn regado_hoy(&self, bancal: usize, mundo: &Mundo) -> bool {
        clave(mundo, &format!("b{bancal}_riego")) == hoy(mundo) + 1 || tiempo(mundo).gotea()
    }

    /// Si en ese sitio hay ahora algo que recoger.
    pub fn hay(&self, sitio: &Sitio, mundo: &Mundo) -> bool {
        let cogido = clave(mundo, &format!("r_{}", sitio.id));
        let vuelto = cogido == 0 || hoy(mundo) + 1 - cogido >= sitio.vuelve_en;
        vuelto
            && sitio
                .con
                .as_deref()
                .is_none_or(|con| tiempo(mundo).cumple(con))
    }

    /// Lo que las manos harían ahora, en ese punto del mapa.
    pub fn a_mano(&self, donde: (f32, f32), mundo: &Mundo) -> Option<Faena> {
        if let Some(s) = self
            .sitios
            .iter()
            .find(|s| cerca(donde, s.sitio) && self.hay(s, mundo) && lleva(mundo, &s.da) < CABE)
        {
            return Some(Faena::Recoger {
                sitio: s.id.clone(),
            });
        }
        let bancal = self.bancales.iter().position(|b| cerca(donde, b.sitio))?;
        Some(match self.etapa(bancal, mundo) {
            Etapa::Maduro => Faena::Cosechar { bancal },
            Etapa::Vacio if lleva(mundo, "semilla") > 0 => Faena::Sembrar { bancal },
            Etapa::Vacio => return None,
            _ if !self.regado_hoy(bancal, mundo) && self.deposito(mundo) > 0 => {
                Faena::Regar { bancal }
            }
            _ if lleva(mundo, "sedimento") > 0
                && clave(mundo, &format!("b{bancal}_abono")) == 0 =>
            {
                Faena::Abonar { bancal }
            }
            _ => return None,
        })
    }

    /// El rótulo de la tecla.
    pub fn accion(&self, faena: &Faena) -> String {
        match faena {
            Faena::Recoger { sitio } => self
                .sitios
                .iter()
                .find(|s| s.id == *sitio)
                .map_or(String::new(), |s| s.accion.clone()),
            Faena::Sembrar { bancal } => format!(
                "Sembrar {}",
                self.cultivo(*bancal).map_or("", |c| c.nombre.as_str())
            ),
            Faena::Regar { .. } => "Regar con agua del depósito".into(),
            Faena::Abonar { .. } => "Echar sedimento al pie".into(),
            Faena::Cosechar { .. } => "Recoger lo que ha dado".into(),
        }
    }

    /// Hace la faena. `grado` dice cuánta costumbre hay de algo (`recoger`,
    /// `huerto`): lo que es costumbre rinde más y cuesta menos.
    pub fn hacer(
        &self,
        faena: &Faena,
        mundo: &mut Mundo,
        grado: &dyn Fn(&Mundo, &str) -> usize,
    ) -> Hecho {
        self.poner_al_dia(mundo);
        let mut hecho = Hecho::default();
        let dia = hoy(mundo) + 1;
        let costumbre = match faena {
            Faena::Recoger { .. } => "recoger",
            _ => "huerto",
        };
        let antes = grado(mundo, costumbre);
        match faena {
            Faena::Recoger { sitio } => {
                let Some(s) = self.sitios.iter().find(|s| s.id == *sitio) else {
                    return hecho;
                };
                // Manos hechas encuentran una más.
                let cuanto = s.cuanto + i32::from(antes >= 2);
                dar(mundo, &s.da, cuanto);
                mundo.claves.insert(format!("r_{}", s.id), dia);
                hecho.minutos = s.minutos;
                hecho.texto = s.texto.clone();
            }
            Faena::Sembrar { bancal } => {
                let Some(c) = self.cultivo(*bancal) else {
                    return hecho;
                };
                dar(mundo, "semilla", -1);
                mundo.claves.insert(format!("b{bancal}_dia"), dia);
                mundo.claves.insert(format!("b{bancal}_crece"), 0);
                mundo.claves.remove(&format!("b{bancal}_abono"));
                hecho.minutos = 25;
                hecho.texto = format!(
                    "Abres la tierra con dos dedos, dejas la semilla de {} y la tapas sin apretar. Se siembra donde está la luz, no donde está la costumbre.",
                    c.nombre
                );
            }
            Faena::Regar { bancal } => {
                *mundo.claves.entry("of_deposito".into()).or_insert(0) -= 1;
                mundo.claves.insert(format!("b{bancal}_riego"), dia);
                hecho.minutos = 15;
                hecho.texto = if self.deposito(mundo) == 0 {
                    "Riegas despacio, al pie. Era lo último del depósito: hasta que no gotee, no hay más.".into()
                } else {
                    "Traes agua del depósito y riegas despacio, al pie, para que no se la lleve la tierra seca.".into()
                };
            }
            Faena::Abonar { bancal } => {
                dar(mundo, "sedimento", -1);
                mundo.claves.insert(format!("b{bancal}_abono"), 1);
                *mundo.claves.entry(format!("b{bancal}_crece")).or_insert(0) += 1;
                hecho.minutos = 10;
                hecho.texto = "Esparces el sedimento alrededor del tallo. Es fino y oscuro, y la tierra lo toma enseguida.".into();
            }
            Faena::Cosechar { bancal } => {
                let Some(c) = self.cultivo(*bancal) else {
                    return hecho;
                };
                let mut dicho = Vec::new();
                for (materia, cuanto) in &c.da {
                    let cuanto = cuanto + i32::from(antes >= 2 && materia != "semilla");
                    dar(mundo, materia, cuanto);
                    dicho.push(self.materia(materia).to_owned());
                }
                for k in ["dia", "crece", "riego", "abono"] {
                    mundo.claves.remove(&format!("b{bancal}_{k}"));
                }
                hecho.minutos = 30;
                hecho.texto = format!(
                    "Recoges lo que ha dado el bancal: {}. Apartas semilla antes que nada, como se ha hecho siempre.",
                    en_lista(&dicho)
                );
            }
        }
        // Lo que ya es costumbre se hace en menos rato.
        hecho.minutos = hecho.minutos * (10 - 2 * antes.min(3) as u32) / 10;
        *mundo.claves.entry(format!("c_{costumbre}")).or_insert(0) += 1;
        hecho
    }

    /// Por qué una receta no sale ahora; `None` si sale.
    pub fn falta_para(
        &self,
        receta: &Receta,
        mundo: &Mundo,
        grado: &dyn Fn(&Mundo, &str) -> usize,
    ) -> Option<String> {
        if let Some((costumbre, g)) = &receta.sabe
            && grado(mundo, costumbre) < *g
        {
            return Some("todavía no me sale: me falta banco".into());
        }
        let faltan: Vec<String> = receta
            .pide
            .iter()
            .filter(|(m, n)| lleva(mundo, m) < *n)
            .map(|(m, _)| self.materia(m).to_owned())
            .collect();
        if !faltan.is_empty() {
            return Some(format!("me falta {}", en_lista(&faltan)));
        }
        if mundo.zona.as_deref() != Some(receta.zona.as_str()) {
            return Some("aquí no hay dónde".into());
        }
        (lleva(mundo, &receta.da.0) >= CABE).then(|| "no me cabe más".into())
    }

    /// Hace una receta, si sale.
    pub fn fabricar(
        &self,
        id: &str,
        mundo: &mut Mundo,
        grado: &dyn Fn(&Mundo, &str) -> usize,
    ) -> Result<Hecho, String> {
        let receta = self
            .recetas
            .iter()
            .find(|r| r.id == id)
            .ok_or_else(|| String::from("no sé hacer eso"))?;
        if let Some(falta) = self.falta_para(receta, mundo, grado) {
            return Err(falta);
        }
        for (materia, cuanto) in &receta.pide {
            dar(mundo, materia, -cuanto);
        }
        dar(mundo, &receta.da.0, receta.da.1);
        let antes = grado(mundo, "banco");
        Ok(Hecho {
            minutos: receta.minutos * (10 - 2 * antes.min(3) as u32) / 10,
            texto: receta.texto.clone(),
            notas: Vec::new(),
        })
    }

    /// Gasta una cosa hecha (una cuerda al tenderla, una tabla al ponerla).
    pub fn gastar(&self, mundo: &mut Mundo, materia: &str) -> bool {
        if lleva(mundo, materia) <= 0 {
            return false;
        }
        dar(mundo, materia, -1);
        true
    }

    /// La hoja del cuaderno: a la izquierda lo que se lleva y cómo va la
    /// franja; a la derecha lo que se sabe hacer, con el cursor.
    pub fn hoja(
        &self,
        mundo: &Mundo,
        cursor: usize,
        grado: &dyn Fn(&Mundo, &str) -> usize,
        lugar: &dyn Fn(&str) -> String,
    ) -> (String, String) {
        let mut izquierda = String::from("Lo que llevo");
        let llevo: Vec<&Materia> = self
            .materias
            .iter()
            .filter(|m| lleva(mundo, &m.id) > 0)
            .collect();
        if llevo.is_empty() {
            izquierda += "\nNada todavía. Se recoge lo que\nla tierra suelta: fibra en el lindero,\nsemilla donde la guardan.";
        }
        for m in llevo {
            izquierda += &format!(
                "\n· {}, {}: {}",
                m.nombre,
                cuantas(lleva(mundo, &m.id)),
                m.sirve
            );
        }
        let mut franja = String::from("La franja de cultivo");
        let sembrados = (0..self.bancales.len())
            .filter(|b| self.etapa(*b, mundo) != Etapa::Vacio)
            .count();
        if sembrados == 0 {
            franja += "\nNada sembrado.";
        }
        for b in 0..self.bancales.len() {
            let como = match self.etapa(b, mundo) {
                Etapa::Vacio => continue,
                Etapa::Sembrado => "sembrado, sin asomar",
                Etapa::Brote => "ya asoma",
                Etapa::Mata => "a media altura",
                Etapa::Maduro => "para recoger",
            };
            franja += &format!(
                "\n· {}: {como}",
                self.cultivo(b).map_or("", |c| c.nombre.as_str())
            );
        }
        franja += match self.deposito(mundo) {
            0 => "\nEl depósito está seco.",
            1 | 2 => "\nEn el depósito queda poca agua.",
            n if n >= DEPOSITO_LLENO => "\nEl depósito está lleno.",
            _ => "\nEl depósito tiene agua.",
        };
        let mut derecha = String::from("Lo que sé hacer");
        for (i, r) in self.recetas.iter().enumerate() {
            let marca = if i == cursor { "»" } else { "·" };
            let pide: Vec<String> = r
                .pide
                .iter()
                .map(|(m, n)| format!("{} ({})", self.materia(m), cuantas(*n)))
                .collect();
            derecha += &format!("\n{marca} {}: {}", r.nombre, en_lista(&pide));
            if i == cursor {
                derecha += &match self.falta_para(r, mundo, grado) {
                    None => "\n   F para hacerlo aquí.".to_owned(),
                    Some(f) if f == "aquí no hay dónde" => {
                        format!("\n   Se hace en {}.", lugar(&r.zona))
                    }
                    Some(f) => format!("\n   Ahora no: {f}."),
                };
            }
        }
        // La franja va a la derecha: a la izquierda, con todo lo que se
        // puede llevar encima, ya no cabía.
        derecha += "\n\n";
        derecha += &franja;
        (izquierda, derecha)
    }
}

/// Un número pequeño, en palabras: en el cuaderno no hay cifras.
pub fn cuantas(n: i32) -> &'static str {
    const N: [&str; 10] = [
        "ninguna", "una", "dos", "tres", "cuatro", "cinco", "seis", "siete", "ocho", "nueve",
    ];
    N[n.clamp(0, 9) as usize]
}

fn en_lista(cosas: &[String]) -> String {
    match cosas {
        [] => String::new(),
        [una] => una.clone(),
        [varias @ .., ultima] => format!("{} y {}", varias.join(", "), ultima),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::guion::Instante;
    use crate::mapa::{self, Mapa};

    fn oficio() -> Oficio {
        Oficio::leer(include_str!("../../../assets/progresion/oficio.ron")).unwrap()
    }

    fn el_dia(dia: u32, hora: u8, zona: &str) -> Mundo {
        Mundo {
            instante: Some(Instante::desde_segundos(
                dia as f64 * 86_400.0 + hora as f64 * 3600.0,
            )),
            zona: Some(zona.into()),
            ..Default::default()
        }
    }

    fn pasar_a(m: &mut Mundo, dia: u32, hora: u8) {
        m.instante = Some(Instante::desde_segundos(
            dia as f64 * 86_400.0 + hora as f64 * 3600.0,
        ));
    }

    fn sin_costumbre(_: &Mundo, _: &str) -> usize {
        0
    }

    #[test]
    fn lo_escrito_cabe_en_el_mapa_y_se_pisa() {
        let o = oficio();
        let datos =
            mapa::leer_zonas(include_str!("../../../assets/mapas/valle_c0/zonas.ron")).unwrap();
        let m = Mapa::nuevo(
            datos,
            Vec::new(),
            8,
            include_bytes!("../../../assets/mapas/valle_c0/rejilla.bin").to_vec(),
        )
        .unwrap();
        let sabe = |id: &str| o.materias.iter().any(|x| x.id == id);
        for s in &o.sitios {
            assert!(m.caminable(s.sitio.0, s.sitio.1), "{} cae en roca", s.id);
            let zona = m.zona_en(s.sitio.0, s.sitio.1).map(|z| z.id.as_str());
            assert_eq!(zona, Some(s.zona.as_str()), "{}", s.id);
            assert!(sabe(&s.da) && s.cuanto > 0 && s.vuelve_en > 0, "{}", s.id);
        }
        for (i, b) in o.bancales.iter().enumerate() {
            assert!(m.caminable(b.sitio.0, b.sitio.1), "bancal {i} en roca");
            let zona = m.zona_en(b.sitio.0, b.sitio.1).map(|z| z.id.as_str());
            assert_eq!(zona, Some(b.zona.as_str()), "bancal {i}");
            assert!(o.cultivos.iter().any(|c| c.id == b.cultivo), "bancal {i}");
            // Cada bancal tiene su sitio: no se pisan.
            for otro in &o.bancales[..i] {
                assert!(!cerca(b.sitio, otro.sitio), "bancal {i} pegado a otro");
            }
        }
        for r in &o.recetas {
            assert!(m.datos.zonas.iter().any(|z| z.id == r.zona), "{}", r.id);
            assert!(
                sabe(&r.da.0) && r.pide.iter().all(|(x, _)| sabe(x)),
                "{}",
                r.id
            );
        }
        for c in &o.cultivos {
            assert!(
                c.da.iter().any(|(x, _)| x == "semilla"),
                "{} no deja semilla",
                c.id
            );
        }
        // Ni cifras ni palabras de la sala en lo que se lee.
        let mut textos: Vec<&str> = Vec::new();
        textos.extend(
            o.sitios
                .iter()
                .flat_map(|s| [s.accion.as_str(), s.texto.as_str()]),
        );
        textos.extend(
            o.recetas
                .iter()
                .flat_map(|r| [r.nombre.as_str(), r.texto.as_str()]),
        );
        textos.extend(
            o.materias
                .iter()
                .flat_map(|x| [x.nombre.as_str(), x.sirve.as_str()]),
        );
        for t in textos {
            let bajo = t.to_lowercase();
            assert!(!t.chars().any(|c| c.is_ascii_digit()), "{t}");
            for no in [
                "salón",
                "auditorio",
                "humano",
                "público",
                "lluvia",
                "llueve",
            ] {
                assert!(!bajo.contains(no), "«{no}» en: {t}");
            }
        }
    }

    #[test]
    fn lo_recogido_vuelve_con_los_dias() {
        let o = oficio();
        let s = o.sitios.iter().find(|s| s.con.is_none()).unwrap();
        let mut m = el_dia(0, 10, &s.zona);
        let faena = o.a_mano(s.sitio, &m).expect("hay algo que recoger");
        assert_eq!(
            faena,
            Faena::Recoger {
                sitio: s.id.clone()
            }
        );
        let hecho = o.hacer(&faena, &mut m, &sin_costumbre);
        assert_eq!(lleva(&m, &s.da), s.cuanto);
        assert!(hecho.minutos > 0 && !hecho.texto.is_empty());
        assert_ne!(
            o.a_mano(s.sitio, &m),
            Some(faena.clone()),
            "el mismo día ya no hay"
        );
        pasar_a(&mut m, s.vuelve_en as u32, 10);
        assert_eq!(o.a_mano(s.sitio, &m), Some(faena));
        // Lejos del sitio no se ofrece.
        assert_eq!(o.a_mano((s.sitio.0 + 200.0, s.sitio.1), &m), None);
    }

    #[test]
    fn lo_que_pide_un_tiempo_solo_sale_con_el() {
        let o = oficio();
        let s = o
            .sitios
            .iter()
            .find(|s| s.con.is_some())
            .expect("algo del clima");
        let con = s.con.as_deref().unwrap();
        let (mut si, mut no) = (false, false);
        for h in 0..(28 * 24) {
            let mut m = el_dia(0, 0, &s.zona);
            m.instante = Some(Instante::desde_segundos(h as f64 * 3600.0));
            let hace = clima::clima(m.instante.unwrap()).tiempo.cumple(con);
            assert_eq!(o.hay(s, &m), hace);
            si |= hace;
            no |= !hace;
        }
        assert!(si && no, "«{con}» tiene que darse a veces");
    }

    #[test]
    fn se_siembra_se_riega_y_se_recoge() {
        let o = oficio();
        let b = &o.bancales[0];
        let dias = o.cultivo(0).unwrap().dias;
        let mut m = el_dia(0, 9, &b.zona);
        assert_eq!(
            o.a_mano(b.sitio, &m),
            None,
            "sin semilla no hay nada que hacer"
        );
        dar(&mut m, "semilla", 1);
        m.claves.insert("of_deposito".into(), DEPOSITO_LLENO);
        let sembrar = o.a_mano(b.sitio, &m).unwrap();
        assert_eq!(sembrar, Faena::Sembrar { bancal: 0 });
        o.hacer(&sembrar, &mut m, &sin_costumbre);
        assert_eq!(lleva(&m, "semilla"), 0);
        assert_eq!(o.etapa(0, &m), Etapa::Sembrado);
        // Día a día: se riega si no gotea, y crece un día por día regado.
        let mut dia = 0;
        while o.etapa(0, &m) != Etapa::Maduro {
            assert!(dia < 40, "no madura nunca");
            if let Some(f @ Faena::Regar { .. }) = o.a_mano(b.sitio, &m) {
                o.hacer(&f, &mut m, &sin_costumbre);
            }
            dia += 1;
            pasar_a(&mut m, dia, 9);
            o.poner_al_dia(&mut m);
            m.claves.insert("of_deposito".into(), DEPOSITO_LLENO);
        }
        assert!(dia >= dias as u32, "maduró antes de tiempo");
        let cosechar = o.a_mano(b.sitio, &m).unwrap();
        assert_eq!(cosechar, Faena::Cosechar { bancal: 0 });
        o.hacer(&cosechar, &mut m, &sin_costumbre);
        assert!(lleva(&m, "semilla") >= 1, "la cosecha devuelve semilla");
        assert_eq!(o.etapa(0, &m), Etapa::Vacio);
        assert!(clave(&m, "c_huerto") > 0);
    }

    #[test]
    fn sin_agua_lo_sembrado_espera() {
        let o = oficio();
        let b = &o.bancales[0];
        // Se busca una racha seca de tres días.
        let seco = (0..200u32)
            .find(|d| (0..3).all(|k| !clima::goteo_el_dia(d + k)))
            .expect("alguna racha seca");
        let mut m = el_dia(seco, 9, &b.zona);
        o.poner_al_dia(&mut m);
        m.claves.insert("of_deposito".into(), 0);
        dar(&mut m, "semilla", 1);
        o.hacer(&Faena::Sembrar { bancal: 0 }, &mut m, &sin_costumbre);
        pasar_a(&mut m, seco + 3, 9);
        o.poner_al_dia(&mut m);
        assert_eq!(o.etapa(0, &m), Etapa::Sembrado, "sin agua no asoma");
        assert_eq!(o.deposito(&m), 0);
        if !clima::clima(m.instante.unwrap()).tiempo.gotea() {
            assert_eq!(
                o.a_mano(b.sitio, &m),
                None,
                "con el depósito seco no se riega"
            );
        }
    }

    #[test]
    fn el_deposito_se_llena_cuando_gotea() {
        let o = oficio();
        let mojado = (0..200u32).find(|d| clima::goteo_el_dia(*d)).unwrap();
        let mut m = el_dia(mojado, 9, "terreno");
        o.poner_al_dia(&mut m);
        m.claves.insert("of_deposito".into(), 0);
        pasar_a(&mut m, mojado + 1, 9);
        o.poner_al_dia(&mut m);
        assert!(o.deposito(&m) > 0);
        pasar_a(&mut m, mojado + 60, 9);
        o.poner_al_dia(&mut m);
        assert!(o.deposito(&m) <= DEPOSITO_LLENO);
    }

    #[test]
    fn las_recetas_piden_lo_suyo_su_sitio_y_su_banco() {
        let o = oficio();
        let cordel = o
            .recetas
            .iter()
            .find(|r| r.sabe.is_none())
            .expect("algo de principiante");
        let mut m = el_dia(0, 10, "ninguna");
        assert!(o.fabricar(&cordel.id, &mut m, &sin_costumbre).is_err());
        for (materia, n) in &cordel.pide {
            dar(&mut m, materia, *n);
        }
        let falta = o.fabricar(&cordel.id, &mut m, &sin_costumbre).unwrap_err();
        assert_eq!(falta, "aquí no hay dónde");
        m.zona = Some(cordel.zona.clone());
        let hecho = o.fabricar(&cordel.id, &mut m, &sin_costumbre).unwrap();
        assert!(hecho.minutos > 0);
        assert_eq!(lleva(&m, &cordel.da.0), cordel.da.1);
        assert!(cordel.pide.iter().all(|(x, _)| lleva(&m, x) == 0));
        // Lo fino pide costumbre de banco.
        let fina = o
            .recetas
            .iter()
            .find(|r| r.sabe.is_some())
            .expect("algo de oficio");
        let mut m = el_dia(0, 10, &fina.zona);
        for (materia, n) in &fina.pide {
            dar(&mut m, materia, *n);
        }
        assert!(o.fabricar(&fina.id, &mut m, &sin_costumbre).is_err());
        assert!(o.fabricar(&fina.id, &mut m, &|_, _| 3).is_ok());
        assert!(o.gastar(&mut m, &fina.da.0));
    }

    #[test]
    fn la_hoja_se_lee_sin_cifras() {
        let o = oficio();
        let mut m = el_dia(2, 10, "taller");
        dar(&mut m, "fibra", 4);
        dar(&mut m, "semilla", 1);
        o.hacer(&Faena::Sembrar { bancal: 0 }, &mut m, &sin_costumbre);
        for cursor in 0..o.recetas.len() {
            let (a, b) = o.hoja(&m, cursor, &sin_costumbre, &|z| z.to_owned());
            assert!(
                a.contains("fibra, cuatro") && b.contains("sembrado"),
                "{a}\n{b}"
            );
            assert!(b.contains('»'));
            assert!(!(a + &b).chars().any(|c| c.is_ascii_digit()));
        }
    }
}
