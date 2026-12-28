//! «Lo que prometí»: la lista con la que se conoce a la gente.
//!
//! El narrador apunta todo lo que promete y casi todo lo cumple tarde. La
//! primera semana, antes de que la historia empiece a poner fechas, esa
//! lista lleva a cada uno de los suyos: quién es, un rato haciendo con él
//! algo que solo se hace con él, y lo que ese rato dice del narrador.
//!
//! Los textos están en `assets/progresion/promesas.ron` y los ratos se
//! juegan con `crate::ratos`. Nada de esto da fichas ni marca hechos del
//! guion: solo conoce gente. Se puede dejar la lista en el bolsillo.

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::guion::{Dia, Instante, Mundo};
use crate::ratos::Rato;

/// Está en todas las partidas que empezaron con la lista.
pub const EMPEZADA: &str = "promesas_empezadas";
/// Mientras la lista manda: el objetivo es ella y su gente espera.
pub const GUIA: &str = "promesas_guian";
/// La comida que cierra la lista.
pub const MESA: &str = "promesa_mesa";
/// La semana en que la historia empieza a poner fechas (cuenta desde cero).
pub const HASTA_LA_SEMANA: u32 = 2;
/// A quién se le puede cumplir algo: de día.
const ABRE: u8 = 7;
const CIERRA: u8 = 21;
/// La comida del domingo, en casa de Edda.
const COMIDA: std::ops::Range<u8> = 11..15;
const DIA: u64 = 24 * 60;

/// Cómo se presenta a alguien.
#[derive(Debug, Clone, Deserialize)]
pub struct Tarjeta {
    /// Cómo se llama, si no basta con su nombre.
    #[serde(default)]
    pub nombre: Option<String>,
    /// Qué es del narrador.
    pub es: String,
    /// Lo que el narrador apuntó de esa persona, en una o dos frases.
    pub apunte: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Frase {
    /// Vacío, lo cuenta el narrador.
    pub quien: String,
    pub texto: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Promesa {
    pub id: String,
    pub quien: String,
    pub zona: String,
    /// Las que han de estar cumplidas antes.
    #[serde(default)]
    pub tras: Vec<String>,
    pub rato: Rato,
    /// Cómo está apuntada en la lista.
    pub lista: String,
    /// Lo que se lee como objetivo.
    pub objetivo: String,
    /// Lo que dice al verlo llegar.
    pub saluda: String,
    /// Qué hay que hacer, en palabras.
    pub como: String,
    /// Con qué teclas.
    pub teclas: String,
    /// Lo que se dice al acabar.
    pub cierra: Vec<Frase>,
    /// Lo que el rato dice del narrador.
    pub de_mi: String,
    pub minutos: u32,
    /// Escenas del guion que esperan a que la persona esté presentada.
    #[serde(default)]
    pub guarda: Vec<String>,
}

impl Promesa {
    pub fn clave(&self) -> String {
        format!("promesa_{}", self.id)
    }

    pub fn cumplida(&self, mundo: &Mundo) -> bool {
        mundo.hechos.contains(&self.clave())
    }
}

/// La comida del domingo, con todos.
#[derive(Debug, Clone, Deserialize)]
pub struct Mesa {
    pub quien: String,
    pub zona: String,
    pub lista: String,
    pub objetivo: String,
    pub accion: String,
    pub titulo: String,
    pub texto: String,
    /// Quiénes están, por su sitio alrededor de la mesa.
    pub estan: Vec<String>,
    pub minutos: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Promesas {
    pub yo: Tarjeta,
    pub titulo: String,
    pub promesas: Vec<Promesa>,
    pub mesa: Mesa,
    pub gente: BTreeMap<String, Tarjeta>,
}

/// Lo que la lista ofrece con quien se tiene al lado.
#[derive(Debug, Clone, Copy)]
pub enum Ofrece<'a> {
    Promesa(&'a Promesa),
    Mesa(&'a Mesa),
}

/// Lo que la lista manda hacer ahora.
#[derive(Debug, Clone, PartialEq)]
pub struct Toca<'a> {
    pub id: String,
    pub que: &'a str,
    pub zona: &'a str,
    /// Los minutos que faltan para que se pueda.
    pub espera: u64,
}

fn marca_de_espera(escena: &str) -> String {
    format!("{EN_ESPERA}{escena}")
}

/// Con esto delante, una escena del guion no salta todavía.
pub(crate) const EN_ESPERA: &str = "en_espera:";

/// Si esa escena espera a que se conozca a alguien.
pub(crate) fn espera(mundo: &Mundo, escena: &str) -> bool {
    mundo.hechos.contains(GUIA) && mundo.hechos.contains(&marca_de_espera(escena))
}

impl Promesas {
    pub fn leer(texto: &str) -> Result<Promesas, ron::error::SpannedError> {
        ron::from_str(texto)
    }

    /// El narrador saca la lista.
    pub fn empezar(&self, mundo: &mut Mundo) {
        mundo.hechos.insert(EMPEZADA.into());
        mundo.hechos.insert(GUIA.into());
        for escena in self.promesas.iter().flat_map(|p| &p.guarda) {
            if !mundo.hechos.contains(escena) {
                mundo.hechos.insert(marca_de_espera(escena));
            }
        }
    }

    /// La guarda en el bolsillo: ya no manda ni nadie espera por ella, pero
    /// lo prometido sigue en pie para quien se acerque.
    pub fn guardar(&self, mundo: &mut Mundo) {
        mundo.hechos.remove(GUIA);
        mundo.hechos.retain(|h| !h.starts_with(EN_ESPERA));
    }

    /// Cuando la historia empieza a poner fechas, la lista se aparta sola.
    pub fn se_pasa(&self, mundo: &Mundo, circulo: u8) -> bool {
        mundo.hechos.contains(GUIA)
            && (circulo > 0
                || mundo.hechos.contains(MESA)
                || mundo.instante.is_some_and(|i| i.semana >= HASTA_LA_SEMANA))
    }

    fn se_puede(&self, p: &Promesa, mundo: &Mundo) -> bool {
        !p.cumplida(mundo)
            && p.tras
                .iter()
                .all(|t| mundo.hechos.contains(&format!("promesa_{t}")))
    }

    /// La siguiente de la lista.
    pub fn siguiente(&self, mundo: &Mundo) -> Option<&Promesa> {
        self.promesas.iter().find(|p| self.se_puede(p, mundo))
    }

    fn todas(&self, mundo: &Mundo) -> bool {
        self.promesas.iter().all(|p| p.cumplida(mundo))
    }

    /// Lo que se puede cumplir aquí y ahora.
    pub fn a_mano(&self, mundo: &Mundo) -> Option<Ofrece<'_>> {
        if !mundo.hechos.contains(EMPEZADA) {
            return None;
        }
        // El escalón o el fondo de una casa son también la casa: basta con
        // tener cerca a quien se le prometió.
        let aqui = |quien: &str, zona: &str| {
            mundo.zona.as_deref().is_some_and(|z| {
                z.strip_prefix(zona)
                    .is_some_and(|resto| resto.is_empty() || resto.starts_with('_'))
            }) && mundo.cerca.contains(quien)
        };
        let promesa = self
            .promesas
            .iter()
            .find(|p| aqui(&p.quien, &p.zona) && self.se_puede(p, mundo));
        if let Some(p) = promesa {
            return Some(Ofrece::Promesa(p));
        }
        let m = &self.mesa;
        (aqui(&m.quien, &m.zona)
            && self.todas(mundo)
            && !mundo.hechos.contains(MESA)
            && mundo.instante.is_some_and(es_la_comida))
        .then_some(Ofrece::Mesa(m))
    }

    /// Lo que manda la lista. `None` si no manda, o si solo queda esperar a
    /// la comida: mientras, el Valle sigue con lo suyo.
    pub fn toca(&self, mundo: &Mundo) -> Option<Toca<'_>> {
        if !mundo.hechos.contains(GUIA) {
            return None;
        }
        let ahora = mundo.instante?;
        if let Some(p) = self.siguiente(mundo) {
            return Some(Toca {
                id: p.clave(),
                que: &p.objetivo,
                zona: &p.zona,
                espera: hasta_que_abra(ahora),
            });
        }
        let falta = u64::from(COMIDA.start) * 60;
        let van = u64::from(ahora.hora.0) * 60 + u64::from(ahora.hora.1);
        (ahora.dia == Dia::Domingo
            && ahora.hora.0 < COMIDA.end
            && self.todas(mundo)
            && !mundo.hechos.contains(MESA))
        .then(|| Toca {
            id: MESA.into(),
            que: &self.mesa.objetivo,
            zona: &self.mesa.zona,
            espera: falta.saturating_sub(van),
        })
    }

    /// Una promesa cumplida: se conoce a esa persona y se la trata más.
    pub fn cumplir(&self, id: &str, mundo: &mut Mundo) {
        let Some(p) = self.promesas.iter().find(|p| p.id == id) else {
            return;
        };
        if !mundo.hechos.insert(p.clave()) {
            return;
        }
        *mundo.claves.entry(format!("t_{}", p.quien)).or_insert(0) += 1;
        conocer(mundo, &p.quien);
        for escena in &p.guarda {
            mundo.hechos.remove(&marca_de_espera(escena));
        }
    }

    pub fn comer(&self, mundo: &mut Mundo) {
        mundo.hechos.insert(MESA.into());
        for q in &self.mesa.estan {
            conocer(mundo, q);
        }
    }

    /// Si hay que decir quién es alguien que acaba de tomar la palabra. A
    /// quien está en la lista lo presenta la lista.
    pub fn por_presentar(&self, mundo: &Mundo, quien: &str) -> Option<&Tarjeta> {
        if !mundo.hechos.contains(EMPEZADA) || conocido(mundo, quien) {
            return None;
        }
        let en_la_lista = mundo.hechos.contains(GUIA)
            && self
                .promesas
                .iter()
                .any(|p| p.quien == quien && !p.cumplida(mundo));
        if en_la_lista {
            return None;
        }
        self.gente.get(quien)
    }

    /// Los renglones de la lista: lo apuntado y si ya está tachado.
    pub fn renglones(&self, mundo: &Mundo) -> Vec<(&str, bool)> {
        self.promesas
            .iter()
            .map(|p| (p.lista.as_str(), p.cumplida(mundo)))
            .chain([(self.mesa.lista.as_str(), mundo.hechos.contains(MESA))])
            .collect()
    }
}

/// Cuenta como presentada: ya se dijo quién es.
pub fn conocer(mundo: &mut Mundo, quien: &str) {
    mundo.claves.insert(format!("pr_{quien}"), 1);
}

pub fn conocido(mundo: &Mundo, quien: &str) -> bool {
    mundo.claves.contains_key(&format!("pr_{quien}"))
}

fn es_la_comida(i: Instante) -> bool {
    i.dia == Dia::Domingo && COMIDA.contains(&i.hora.0)
}

fn hasta_que_abra(i: Instante) -> u64 {
    if (ABRE..CIERRA).contains(&i.hora.0) {
        return 0;
    }
    let van = u64::from(i.hora.0) * 60 + u64::from(i.hora.1);
    (u64::from(ABRE) * 60 + DIA - van) % DIA
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::guion::{self, Cond};
    use crate::partida::Partida;
    use crate::rutina::{Paradero, Rutinas};

    fn lista() -> Promesas {
        Promesas::leer(include_str!("../../../assets/progresion/promesas.ron")).unwrap()
    }

    fn a_las(dia: Dia, hora: u8) -> Mundo {
        Mundo {
            instante: Some(Instante {
                semana: 0,
                dia,
                hora: (hora, 0),
            }),
            ..Default::default()
        }
    }

    fn junto_a(mundo: &mut Mundo, quien: &str, zona: &str) {
        mundo.zona = Some(zona.into());
        mundo.cerca = [quien.to_owned()].into();
    }

    fn textos(l: &Promesas) -> Vec<String> {
        let mut v = vec![
            l.titulo.clone(),
            l.mesa.texto.clone(),
            l.mesa.titulo.clone(),
        ];
        for t in l.gente.values().chain([&l.yo]) {
            v.extend([t.es.clone(), t.apunte.clone()]);
        }
        for p in &l.promesas {
            v.extend([
                p.lista.clone(),
                p.objetivo.clone(),
                p.saluda.clone(),
                p.como.clone(),
                p.de_mi.clone(),
            ]);
            v.extend(p.cierra.iter().map(|f| f.texto.clone()));
        }
        v
    }

    #[test]
    fn la_lista_se_cumple_entera_y_acaba_en_la_mesa() {
        let l = lista();
        let mut m = a_las(Dia::Lunes, 8);
        assert!(l.toca(&m).is_none() && l.a_mano(&m).is_none());
        l.empezar(&mut m);
        let mut orden = Vec::new();
        while let Some(p) = l.siguiente(&m) {
            assert_eq!(l.toca(&m).unwrap().zona, p.zona);
            junto_a(&mut m, &p.quien, &p.zona);
            assert!(matches!(l.a_mano(&m), Some(Ofrece::Promesa(q)) if q.id == p.id));
            orden.push(p.quien.as_str());
            l.cumplir(&p.id, &mut m);
            assert!(conocido(&m, &p.quien));
        }
        assert_eq!(orden[..3], ["orla", "clara", "ari"], "primero, los de casa");
        assert_eq!(orden.len(), 8);
        // Hasta el domingo, el objetivo vuelve a ser el de la historia.
        assert!(l.toca(&m).is_none());
        m.instante.as_mut().unwrap().dia = Dia::Domingo;
        let toca = l.toca(&m).unwrap();
        assert_eq!((toca.zona, toca.espera), ("casa_edda", 180));
        junto_a(&mut m, "edda", "casa_edda");
        assert!(l.a_mano(&m).is_none());
        m.instante.as_mut().unwrap().hora = (12, 0);
        assert!(matches!(l.a_mano(&m), Some(Ofrece::Mesa(_))));
        l.comer(&mut m);
        assert!(l.a_mano(&m).is_none() && l.toca(&m).is_none());
        assert!(l.se_pasa(&m, 0));
    }

    #[test]
    fn de_noche_no_se_llama_a_ninguna_puerta() {
        let l = lista();
        for (hora, falta) in [(7, 0), (20, 0), (21, 600), (23, 480), (3, 240)] {
            let mut m = a_las(Dia::Martes, hora);
            l.empezar(&mut m);
            assert_eq!(l.toca(&m).unwrap().espera, falta, "a las {hora}");
        }
    }

    #[test]
    fn en_el_bolsillo_ni_manda_ni_hace_esperar_pero_sigue_en_pie() {
        let l = lista();
        let mut m = a_las(Dia::Lunes, 8);
        l.empezar(&mut m);
        assert!(espera(&m, "archivo_ilse"));
        l.guardar(&mut m);
        assert!(l.toca(&m).is_none() && !espera(&m, "archivo_ilse"));
        // En el escalón también; en la zona de al lado, no.
        for (zona, vale) in [
            ("casa_orla", true),
            ("casa_orla_entrada", true),
            ("casa_orlandina", false),
        ] {
            junto_a(&mut m, "orla", zona);
            assert_eq!(l.a_mano(&m).is_some(), vale, "{zona}");
        }
    }

    #[test]
    fn la_lista_se_aparta_cuando_la_historia_pone_fechas() {
        let l = lista();
        let mut m = a_las(Dia::Lunes, 8);
        l.empezar(&mut m);
        assert!(!l.se_pasa(&m, 0));
        assert!(l.se_pasa(&m, 1));
        m.instante.as_mut().unwrap().semana = HASTA_LA_SEMANA;
        assert!(l.se_pasa(&m, 0));
    }

    #[test]
    fn a_quien_espera_se_le_encuentra_donde_dice_la_lista() {
        let l = lista();
        let r = Rutinas::leer(include_str!("../../../assets/progresion/rutinas.ron")).unwrap();
        let g = guion::leer(include_str!("../../../assets/guion/circulo_0.ron")).unwrap();
        for dia in (0..7).map(Dia::desde_indice) {
            for hora in ABRE..CIERRA {
                let mut m = a_las(dia, hora);
                l.empezar(&mut m);
                for p in &l.promesas {
                    let donde = r.paradero(&p.quien, &m, &g.llave);
                    assert_eq!(
                        donde,
                        Some(Paradero::Zona(p.zona.as_str())),
                        "{} el {dia:?} a las {hora}",
                        p.quien
                    );
                }
                // Cumplida, cada cual vuelve a lo suyo.
                let suyo: Vec<_> = {
                    let m = a_las(dia, hora);
                    l.promesas
                        .iter()
                        .map(|p| r.paradero(&p.quien, &m, &g.llave))
                        .collect()
                };
                for p in &l.promesas {
                    l.cumplir(&p.id, &mut m);
                }
                for (p, suyo) in l.promesas.iter().zip(suyo) {
                    assert_eq!(r.paradero(&p.quien, &m, &g.llave), suyo);
                }
            }
        }
    }

    #[test]
    fn lo_del_guion_espera_a_que_se_conozca_a_quien_habla() {
        let l = lista();
        let g = guion::leer(include_str!("../../../assets/guion/circulo_0.ron")).unwrap();
        for p in &l.promesas {
            for escena in &p.guarda {
                let e = g.escenas.iter().find(|e| e.id == *escena).expect(escena);
                // Solo se hace esperar a lo que salta por llegar: lo que
                // tiene día no espera a nadie.
                assert!(matches!(&e.cuando, Cond::EnZona(z) if *z == p.zona));
            }
        }
        let mut mundo = Mundo::default();
        l.empezar(&mut mundo);
        let mut p = Partida::nueva(g, mundo, 8);
        p.mover_a(Some("archivo"));
        assert!(!p.mundo.hechos.contains("archivo_ilse"));
        l.cumplir("papeles", &mut p.mundo);
        p.avanzar(60.0);
        assert!(p.mundo.hechos.contains("archivo_ilse"));
    }

    #[test]
    fn a_cada_cual_se_le_presenta_una_vez() {
        let l = lista();
        let mut m = a_las(Dia::Lunes, 8);
        // En una partida de antes no se presenta a quien ya se conoce.
        assert!(l.por_presentar(&m, "vera").is_none());
        l.empezar(&mut m);
        assert!(l.por_presentar(&m, "vera").is_some());
        assert!(l.por_presentar(&m, "orla").is_none(), "va con su promesa");
        conocer(&mut m, "vera");
        assert!(l.por_presentar(&m, "vera").is_none());
        l.guardar(&mut m);
        assert!(l.por_presentar(&m, "orla").is_some());
    }

    #[test]
    fn los_textos_caben_y_no_adelantan_nada() {
        let l = lista();
        for t in textos(&l) {
            assert!(!t.chars().any(|c| c.is_ascii_digit()), "con cifras: {t}");
            let bajo = t.to_lowercase();
            for no in ["liv", "deuda", "matrícula", "humano", "gigante"] {
                assert!(
                    !bajo.split(|c: char| !c.is_alphabetic()).any(|p| p == no),
                    "adelanta «{no}»: {t}"
                );
            }
        }
        for p in &l.promesas {
            assert!(l.gente.contains_key(&p.quien), "{}", p.quien);
            assert!(p.lista.chars().count() <= 52, "{}", p.lista);
            assert!(p.objetivo.chars().count() <= 90, "{}", p.objetivo);
            assert!(p.saluda.chars().count() <= 150, "{}", p.saluda);
            assert!(p.como.chars().count() <= 190, "{}", p.como);
            assert!(p.cierra.len() <= 4);
            assert!(p.minutos <= 40);
        }
        for (q, t) in &l.gente {
            assert!(t.es.chars().count() <= 60, "{q}: {}", t.es);
            assert!(t.apunte.chars().count() <= 190, "{q}: {}", t.apunte);
        }
        // De quien no se sabe todavía no se dice nada.
        assert!(!l.gente.contains_key("elin") && !l.gente.contains_key("leira"));
    }
}
