//! Las casas por dentro: lo que hay en cada una, los encargos de quien vive
//! o trabaja en ella y lo que se cambia en los puestos.
//!
//! Como la vida de cada día y el oficio, nada de esto da fichas ni marca
//! hechos del guion: cuesta lo que se lleva encima y deja trato con la
//! gente. Lo que se lleva hecho va en las `claves` del mundo (`vi_` lo
//! mirado, `e_` los encargos, `tq_` el día del último trueque).

use std::collections::HashSet;

use serde::Deserialize;

use crate::guion::Mundo;
use crate::oficio::{CABE, lleva};

/// Todo lo de `assets/progresion/casas.ron`.
#[derive(Debug, Clone, Deserialize)]
pub struct Casas {
    pub casas: Vec<Casa>,
    pub encargos: Vec<Encargo>,
    pub trueques: Vec<Trueque>,
}

/// Una casa o un comercio en el que se entra.
#[derive(Debug, Clone, Deserialize)]
pub struct Casa {
    /// La zona del mapa que tiene su puerta; dentro, la zona se llama igual.
    pub id: String,
    pub nombre: String,
    /// Quién vive o trabaja aquí.
    pub de: Vec<String>,
    /// Lo que se puede mirar de cerca.
    pub cosas: Vec<Cosa>,
    /// Lo que el guion pone en la zona de la casa pero se hace en la calle
    /// (ids de descubrimientos): dentro no se ofrece.
    #[serde(default)]
    pub en_la_calle: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Cosa {
    pub id: String,
    /// Lo que el narrador anota la primera vez que la mira de cerca.
    pub que: String,
    /// Lo que se fabrica en ella (ids de recetas del oficio): el banco de
    /// casa, el rincón de las velas de Orla, el banco del taller.
    #[serde(default)]
    pub hace: Vec<String>,
}

/// Algo que alguien pide en su casa y que se le lleva.
#[derive(Debug, Clone, Deserialize)]
pub struct Encargo {
    pub id: String,
    pub de: String,
    pub casa: String,
    pub pide: Vec<(String, i32)>,
    #[serde(default)]
    pub da: Vec<(String, i32)>,
    /// Lo que dice al pedirlo y al recibirlo.
    pub pedir: String,
    pub gracias: String,
    /// Lo que el narrador anota después.
    pub nota: String,
}

/// Un cambio de una cosa por otra, una vez al día.
#[derive(Debug, Clone, Deserialize)]
pub struct Trueque {
    pub id: String,
    pub casa: String,
    /// Quién lo atiende, si hace falta que esté.
    #[serde(default)]
    pub con: Option<String>,
    pub das: (String, i32),
    pub recibes: (String, i32),
    pub accion: String,
    pub texto: String,
}

/// Lo que se puede hacer ahora en una casa con `F`.
#[derive(Debug, Clone, Copy)]
pub enum Trato<'a> {
    /// Preguntar qué hace falta.
    Pedir(&'a Encargo),
    /// Llevar lo pedido.
    Entregar(&'a Encargo),
    Cambiar(&'a Trueque),
}

/// Lo que pasó al hacerlo: quién habla y qué dice, lo que se anota y lo
/// que cambió de manos (para que se vea en el personaje).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Hecho {
    pub dice: Option<(String, String)>,
    pub nota: String,
}

fn clave(mundo: &Mundo, k: &str) -> i32 {
    mundo.claves.get(k).copied().unwrap_or(0)
}

fn hoy(mundo: &Mundo) -> i32 {
    mundo.instante.map_or(0, |i| crate::clima::dia_de(i) as i32) + 1
}

fn mover(mundo: &mut Mundo, materia: &str, cuanto: i32) {
    let n = mundo.claves.entry(format!("m_{materia}")).or_insert(0);
    *n = (*n + cuanto).clamp(0, CABE);
}

const PEDIDO: i32 = 1;
const CUMPLIDO: i32 = 2;

impl Casas {
    pub fn leer(texto: &str) -> Result<Casas, ron::error::SpannedError> {
        ron::from_str(texto)
    }

    pub fn casa(&self, id: &str) -> Option<&Casa> {
        self.casas.iter().find(|c| c.id == id)
    }

    /// Las recetas que se hacen en esa cosa de esa casa.
    pub fn se_hace_en(&self, casa: &str, cosa: &str) -> &[String] {
        self.casa(casa)
            .and_then(|c| c.cosas.iter().find(|x| x.id == cosa))
            .map_or(&[], |x| x.hace.as_slice())
    }

    /// ¿Es `que` algo que en la zona de `casa` se hace fuera, en la calle?
    pub fn es_de_la_calle(&self, casa: &str, que: &str) -> bool {
        self.casa(casa)
            .is_some_and(|c| c.en_la_calle.iter().any(|d| d == que))
    }

    /// Mira una cosa de cerca: la primera vez devuelve lo que se anota.
    pub fn mirar(&self, casa: &str, cosa: &str, mundo: &mut Mundo) -> Option<&str> {
        let que = &self.casa(casa)?.cosas.iter().find(|c| c.id == cosa)?.que;
        let k = format!("vi_{casa}_{cosa}");
        (clave(mundo, &k) == 0).then(|| {
            mundo.claves.insert(k, 1);
            que.as_str()
        })
    }

    /// Cuántas cosas de una casa se han mirado ya, y cuántas tiene.
    pub fn mirado(&self, casa: &str, mundo: &Mundo) -> (usize, usize) {
        let Some(c) = self.casa(casa) else {
            return (0, 0);
        };
        let vistas = c
            .cosas
            .iter()
            .filter(|x| clave(mundo, &format!("vi_{casa}_{}", x.id)) > 0)
            .count();
        (vistas, c.cosas.len())
    }

    /// En qué va un encargo.
    pub fn pedido(&self, encargo: &Encargo, mundo: &Mundo) -> bool {
        clave(mundo, &format!("e_{}", encargo.id)) == PEDIDO
    }

    pub fn cumplido(&self, encargo: &Encargo, mundo: &Mundo) -> bool {
        clave(mundo, &format!("e_{}", encargo.id)) == CUMPLIDO
    }

    fn alcanza(&self, pide: &[(String, i32)], mundo: &Mundo) -> bool {
        pide.iter().all(|(m, n)| lleva(mundo, m) >= *n)
    }

    /// Lo que hay a mano en la zona en la que está el narrador, con la
    /// gente que tiene cerca: primero lo que ya se puede entregar, después
    /// lo que se puede preguntar y al final los cambios.
    pub fn a_mano(&self, mundo: &Mundo, cerca: &HashSet<String>) -> Option<Trato<'_>> {
        let zona = mundo.zona.as_deref()?;
        let aqui = |casa: &str, quien: Option<&str>| {
            casa == zona && quien.is_none_or(|q| cerca.contains(q))
        };
        let de_aqui = || self.encargos.iter().filter(|e| aqui(&e.casa, Some(&e.de)));
        if let Some(e) = de_aqui().find(|e| self.pedido(e, mundo) && self.alcanza(&e.pide, mundo)) {
            return Some(Trato::Entregar(e));
        }
        if let Some(e) = de_aqui().find(|e| clave(mundo, &format!("e_{}", e.id)) == 0) {
            return Some(Trato::Pedir(e));
        }
        self.trueques
            .iter()
            .find(|t| {
                aqui(&t.casa, t.con.as_deref())
                    && clave(mundo, &format!("tq_{}", t.id)) != hoy(mundo)
                    && lleva(mundo, &t.das.0) >= t.das.1
                    && lleva(mundo, &t.recibes.0) < CABE
            })
            .map(Trato::Cambiar)
    }

    /// Lo que dice el aviso de `F`.
    pub fn accion(&self, trato: &Trato) -> String {
        match trato {
            Trato::Pedir(e) => format!(
                "Preguntarle a {} qué le hace falta",
                crate::vida::nombre(&e.de)
            ),
            Trato::Entregar(e) => format!("Darle a {} lo que pidió", crate::vida::nombre(&e.de)),
            Trato::Cambiar(t) => t.accion.clone(),
        }
    }

    /// Lo hace. Entregar gasta lo pedido, deja lo que el otro da y sube el
    /// trato con esa persona; cambiar vale una vez al día.
    pub fn hacer(&self, trato: &Trato, mundo: &mut Mundo) -> Hecho {
        match trato {
            Trato::Pedir(e) => {
                mundo.claves.insert(format!("e_{}", e.id), PEDIDO);
                Hecho {
                    dice: Some((e.de.clone(), e.pedir.clone())),
                    nota: String::new(),
                }
            }
            Trato::Entregar(e) => {
                for (m, n) in &e.pide {
                    mover(mundo, m, -n);
                }
                for (m, n) in &e.da {
                    mover(mundo, m, *n);
                }
                mundo.claves.insert(format!("e_{}", e.id), CUMPLIDO);
                *mundo.claves.entry(format!("t_{}", e.de)).or_insert(0) += 2;
                Hecho {
                    dice: Some((e.de.clone(), e.gracias.clone())),
                    nota: e.nota.clone(),
                }
            }
            Trato::Cambiar(t) => {
                mover(mundo, &t.das.0, -t.das.1);
                mover(mundo, &t.recibes.0, t.recibes.1);
                mundo.claves.insert(format!("tq_{}", t.id), hoy(mundo));
                Hecho {
                    dice: None,
                    nota: t.texto.clone(),
                }
            }
        }
    }

    /// Los encargos que están pedidos y sin cumplir, para el cuaderno: de
    /// quién, y qué falta todavía por juntar (en palabras).
    pub fn pendientes(&self, mundo: &Mundo, materia: impl Fn(&str) -> String) -> Vec<String> {
        self.encargos
            .iter()
            .filter(|e| self.pedido(e, mundo))
            .map(|e| {
                let pide: Vec<String> = e
                    .pide
                    .iter()
                    .map(|(m, n)| format!("{} de {}", crate::oficio::cuantas(*n), materia(m)))
                    .collect();
                let casa = self.casa(&e.casa).map_or("", |c| c.nombre.as_str());
                format!(
                    "{} espera {}. {}",
                    crate::vida::nombre(&e.de),
                    pide.join(" y "),
                    casa
                )
            })
            .collect()
    }

    /// Los encargos ya cumplidos, para el cuaderno: a quién y qué se le
    /// llevó (en palabras).
    pub fn cumplidos(&self, mundo: &Mundo, materia: impl Fn(&str) -> String) -> Vec<String> {
        self.encargos
            .iter()
            .filter(|e| self.cumplido(e, mundo))
            .map(|e| {
                let llevado: Vec<String> = e.pide.iter().map(|(m, _)| materia(m)).collect();
                format!("A {}, {}.", crate::vida::nombre(&e.de), llevado.join(" y "))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn casas() -> Casas {
        Casas::leer(include_str!("../../../assets/progresion/casas.ron")).unwrap()
    }

    fn en(zona: &str) -> Mundo {
        Mundo {
            zona: Some(zona.into()),
            ..Mundo::default()
        }
    }

    fn con(quien: &str) -> HashSet<String> {
        HashSet::from([quien.to_owned()])
    }

    #[test]
    fn cada_cosa_se_anota_una_sola_vez() {
        let c = casas();
        let mut m = Mundo::default();
        let casa = &c.casas[0];
        let cosa = &casa.cosas[0];
        assert_eq!(c.mirar(&casa.id, &cosa.id, &mut m), Some(cosa.que.as_str()));
        assert_eq!(c.mirar(&casa.id, &cosa.id, &mut m), None);
        assert_eq!(c.mirado(&casa.id, &m), (1, casa.cosas.len()));
    }

    #[test]
    fn un_encargo_se_pide_se_junta_y_se_entrega() {
        let c = casas();
        for e in &c.encargos {
            let mut m = en(&e.casa);
            // Sin su dueño cerca no hay nada que preguntar.
            assert!(!matches!(
                c.a_mano(&m, &HashSet::new()),
                Some(Trato::Pedir(_) | Trato::Entregar(_))
            ));
            let cerca = con(&e.de);
            let Some(t @ Trato::Pedir(p)) = c.a_mano(&m, &cerca) else {
                panic!("{}: no se puede pedir", e.id);
            };
            assert_eq!(p.id, e.id);
            let dicho = c.hacer(&t, &mut m);
            assert_eq!(dicho.dice.unwrap().0, e.de);
            // Pedido y sin lo que hace falta: no hay nada que entregar.
            assert!(!matches!(c.a_mano(&m, &cerca), Some(Trato::Entregar(_))));
            for (materia, n) in &e.pide {
                m.claves.insert(format!("m_{materia}"), *n);
            }
            let Some(t @ Trato::Entregar(_)) = c.a_mano(&m, &cerca) else {
                panic!("{}: no se puede entregar", e.id);
            };
            let hecho = c.hacer(&t, &mut m);
            assert!(!hecho.nota.is_empty());
            for (materia, _) in &e.pide {
                let queda = lleva(&m, materia);
                let vuelve = e.da.iter().find(|(d, _)| d == materia).map_or(0, |d| d.1);
                assert_eq!(queda, vuelve, "{}", e.id);
            }
            for (materia, n) in &e.da {
                assert!(lleva(&m, materia) >= *n);
            }
            assert!(c.cumplido(e, &m));
            assert!(clave(&m, &format!("t_{}", e.de)) > 0);
            // Y no se vuelve a pedir.
            assert!(!matches!(
                c.a_mano(&m, &cerca),
                Some(Trato::Pedir(_) | Trato::Entregar(_))
            ));
        }
    }

    #[test]
    fn un_trueque_vale_una_vez_al_dia() {
        let c = casas();
        for t in &c.trueques {
            let mut m = en(&t.casa);
            let cerca = t.con.as_deref().map(con).unwrap_or_default();
            // Para no tropezar con un encargo de la misma casa.
            for e in &c.encargos {
                m.claves.insert(format!("e_{}", e.id), CUMPLIDO);
            }
            m.claves.insert(format!("m_{}", t.das.0), t.das.1 * 2);
            let Some(trato @ Trato::Cambiar(x)) = c.a_mano(&m, &cerca) else {
                panic!("{}: no se puede cambiar", t.id);
            };
            assert_eq!(x.casa, t.casa);
            let antes = lleva(&m, &x.recibes.0);
            let hecho = c.hacer(&trato, &mut m);
            assert!(hecho.dice.is_none() && !hecho.nota.is_empty());
            assert_eq!(lleva(&m, &x.recibes.0), antes + x.recibes.1);
            // El mismo, hoy, ya no.
            assert!(!matches!(
                c.a_mano(&m, &cerca),
                Some(Trato::Cambiar(y)) if y.id == x.id
            ));
        }
    }

    #[test]
    fn lo_que_se_pide_y_se_da_existe_y_cabe() {
        let c = casas();
        let oficio =
            crate::oficio::Oficio::leer(include_str!("../../../assets/progresion/oficio.ron"))
                .unwrap();
        let existe = |m: &str| oficio.materias.iter().any(|x| x.id == m);
        for e in &c.encargos {
            assert!(c.casa(&e.casa).is_some(), "{}: casa {}", e.id, e.casa);
            assert!(
                c.casa(&e.casa).unwrap().de.contains(&e.de),
                "{}: {} no es de {}",
                e.id,
                e.de,
                e.casa
            );
            for (m, n) in e.pide.iter().chain(&e.da) {
                assert!(existe(m) && (1..=CABE).contains(n), "{}: {m}", e.id);
            }
        }
        for t in &c.trueques {
            for (m, n) in [&t.das, &t.recibes] {
                assert!(existe(m) && (1..=CABE).contains(n), "{}: {m}", t.id);
            }
        }
        // Un encargo por persona: no se pisan.
        let mut de: Vec<&str> = c.encargos.iter().map(|e| e.de.as_str()).collect();
        de.sort_unstable();
        de.dedup();
        assert_eq!(de.len(), c.encargos.len());
    }

    #[test]
    fn los_textos_no_llevan_cifras_ni_nombran_lo_que_no_se_sabe() {
        let c = casas();
        let vetadas = [
            "sala",
            "salón",
            "salon",
            "auditorio",
            "humano",
            "público",
            "publico",
            "lluvia",
            "llueve",
        ];
        let textos = c
            .casas
            .iter()
            .flat_map(|x| x.cosas.iter().map(|k| &k.que).chain([&x.nombre]))
            .chain(
                c.encargos
                    .iter()
                    .flat_map(|e| [&e.pedir, &e.gracias, &e.nota]),
            )
            .chain(c.trueques.iter().flat_map(|t| [&t.accion, &t.texto]));
        for t in textos {
            assert!(!t.is_empty());
            assert!(!t.chars().any(|ch| ch.is_ascii_digit()), "{t}");
            let bajo = t.to_lowercase();
            for palabra in bajo.split(|ch: char| !ch.is_alphabetic()) {
                assert!(!vetadas.contains(&palabra), "«{palabra}» en: {t}");
            }
        }
    }

    #[test]
    fn lo_que_se_hace_en_un_banco_es_una_receta_de_esa_casa() {
        let casas = casas();
        let oficio =
            crate::oficio::Oficio::leer(include_str!("../../../assets/progresion/oficio.ron"))
                .unwrap();
        let mut con_banco = Vec::new();
        for casa in &casas.casas {
            for cosa in &casa.cosas {
                for id in &cosa.hace {
                    let receta = oficio
                        .recetas
                        .iter()
                        .find(|r| r.id == *id)
                        .unwrap_or_else(|| panic!("{id} no es una receta"));
                    assert_eq!(receta.zona, casa.id, "{id} no se hace en {}", casa.id);
                    con_banco.push(id.as_str());
                }
                assert_eq!(casas.se_hace_en(&casa.id, &cosa.id), cosa.hace.as_slice());
            }
        }
        // Toda receta tiene su sitio dentro de una casa.
        for receta in &oficio.recetas {
            assert!(
                con_banco.contains(&receta.id.as_str()),
                "{} sin banco",
                receta.id
            );
        }
        assert!(casas.se_hace_en("casa_edda", "mesa").is_empty());
    }

    #[test]
    fn lo_de_la_calle_existe_en_el_guion_de_esa_zona() {
        let casas = casas();
        let guion =
            crate::guion::leer(include_str!("../../../assets/guion/circulo_0.ron")).unwrap();
        for casa in &casas.casas {
            for que in &casa.en_la_calle {
                assert!(
                    guion
                        .descubrimientos
                        .iter()
                        .any(|d| d.id == *que && d.zona == casa.id),
                    "{que} no es un descubrimiento de {}",
                    casa.id
                );
                assert!(casas.es_de_la_calle(&casa.id, que));
            }
        }
        // El portón de Edda se arregla en la calle; contar sillas, en la cocina.
        assert!(casas.es_de_la_calle("casa_edda", "porton"));
        assert!(!casas.es_de_la_calle("casa_edda", "conto_sillas"));
        assert!(!casas.es_de_la_calle("casa_orla", "porton"));
    }

    #[test]
    fn las_casas_tienen_puerta_en_el_mapa_y_su_gente_rutina() {
        let c = casas();
        let mapa =
            crate::mapa::leer_zonas(include_str!("../../../assets/mapas/valle_c0/zonas.ron"))
                .unwrap();
        let rutinas =
            crate::rutina::Rutinas::leer(include_str!("../../../assets/progresion/rutinas.ron"))
                .unwrap();
        for casa in &c.casas {
            assert!(
                mapa.puertas.iter().any(|p| p.zona == casa.id),
                "{} no tiene puerta",
                casa.id
            );
            for quien in &casa.de {
                assert!(
                    rutinas.personajes.iter().any(|r| &r.quien == quien),
                    "{quien} no tiene rutina"
                );
            }
        }
        // Quien pide algo en una casa pasa por ella en su rutina.
        for e in &c.encargos {
            let rutina = rutinas
                .personajes
                .iter()
                .find(|r| r.quien == e.de)
                .unwrap_or_else(|| panic!("{} no tiene rutina", e.de));
            assert!(
                rutina.casa == e.casa || rutina.tramos.iter().any(|t| t.zona == e.casa),
                "{} nunca está en {}",
                e.de,
                e.casa
            );
        }
        // Los puestos sin puerta (el mercado) son zonas del mapa.
        for t in &c.trueques {
            assert!(
                c.casa(&t.casa).is_some() || mapa.zonas.iter().any(|z| z.id == t.casa),
                "{}: {}",
                t.id,
                t.casa
            );
        }
    }
}
