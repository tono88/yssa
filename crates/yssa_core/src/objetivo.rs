//! Qué se busca y qué toca hacer ahora.
//!
//! Dos cosas que quien juega tiene que poder contestar siempre: para qué
//! está en este círculo (la meta) y cuál es el siguiente paso (qué hacer,
//! dónde y, si todavía no toca, cuándo).
//!
//! El paso sale del guion, no de una lista aparte: se parte de lo que abre
//! el círculo siguiente y se baja por lo que cada cosa pide hasta dar con
//! algo que ya se pueda hacer. Si a todo le falta una fecha, el paso es la
//! que llegue antes. Las palabras están en `assets/progresion/objetivos.ron`.

use std::collections::{BTreeMap, HashMap};

use serde::Deserialize;

use crate::clima::minutos_de;
use crate::guion::{Cond, Dia, Efecto, Hora, Instante, Relectura};
use crate::partida::{HORAS_DE_MERCADO, Partida, es_de_mercado};

const DIA: u64 = 24 * 60;
const SEMANA: u64 = 7 * DIA;

/// Lo que hay que hacer ahora.
#[derive(Debug, Clone, PartialEq)]
pub enum Paso<'a> {
    /// Ir a un sitio y hacer algo del guion. Con `espera`, los minutos que
    /// faltan para que se pueda.
    Hacer {
        id: &'a str,
        lugar: &'a str,
        espera: u64,
    },
    /// Llevar una ficha a lápiz a quien la entienda.
    Releer(&'a Relectura),
    /// Buscarle pareja en el cuaderno a esta ficha.
    Atar(&'a str),
}

impl Paso<'_> {
    pub fn espera(&self) -> u64 {
        match self {
            Paso::Hacer { espera, .. } => *espera,
            _ => 0,
        }
    }
}

/// Lo que pide la puerta que cierra un sitio, si alguna lo cierra.
pub type Puerta<'p, 'a> = &'p dyn Fn(&str) -> Option<&'a Cond>;

/// Lo que a un paso le falta y alguien puede traer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Falta<'a> {
    Hecho(&'a str),
    Ficha(&'a str),
    Saber(&'a str),
}

impl Falta<'_> {
    fn la_trae(&self, id: &str, efectos: &[Efecto], da_ficha: Option<&str>) -> bool {
        let en = |si: &dyn Fn(&Efecto) -> bool| efectos.iter().any(si);
        match self {
            Falta::Hecho(h) => id == *h || en(&|e| matches!(e, Efecto::Marcar(m) if m == h)),
            Falta::Ficha(f) => {
                da_ficha == Some(*f) || en(&|e| matches!(e, Efecto::DarFicha(d) if d == f))
            }
            Falta::Saber(s) => en(&|e| matches!(e, Efecto::DarHabilidad(d) if d == s)),
        }
    }
}

/// Lo que pide una condición, visto desde ahora.
#[derive(Default)]
struct Pide<'a> {
    faltas: Vec<Falta<'a>>,
    espera: u64,
    /// Ya no puede cumplirse: pasó su día o se hizo lo contrario.
    imposible: bool,
}

/// Los minutos que faltan para una ventana del día que empieza en `inicio`
/// y dura hasta `fin`, o `None` si ya se cerró.
fn hasta_la_ventana(ahora: u64, inicio: u64, fin: u64) -> Option<u64> {
    if ahora < inicio {
        Some(inicio - ahora)
    } else {
        (ahora < fin.max(inicio + 1)).then_some(0)
    }
}

fn del_dia(h: Hora) -> u64 {
    h.0 as u64 * 60 + h.1 as u64
}

struct Busca<'p, 'a> {
    partida: &'a Partida,
    puerta: Puerta<'p, 'a>,
    ahora: u64,
    /// Lo que se está buscando por encima: para no dar vueltas.
    abiertas: Vec<Falta<'a>>,
    hallado: HashMap<Falta<'a>, Option<Paso<'a>>>,
}

impl<'p, 'a> Busca<'p, 'a> {
    fn nueva(partida: &'a Partida, puerta: Puerta<'p, 'a>) -> Self {
        Busca {
            partida,
            puerta,
            ahora: minutos_de(partida.instante()),
            abiertas: Vec::new(),
            hallado: HashMap::new(),
        }
    }

    fn mirar(&self, c: &'a Cond, a: &mut Pide<'a>) {
        let mundo = &self.partida.mundo;
        match c {
            Cond::Hizo(id) if !mundo.hechos.contains(id) => a.faltas.push(Falta::Hecho(id)),
            Cond::TieneFicha(id) if !mundo.fichas.contains(id) => a.faltas.push(Falta::Ficha(id)),
            Cond::Tiene(id) if !mundo.habilidades.contains(id) => a.faltas.push(Falta::Saber(id)),
            Cond::NoHizo(id) => a.imposible |= mundo.hechos.contains(id),
            Cond::Circulo(n) => a.imposible |= mundo.circulo_abierto < *n,
            Cond::LlaveLista => a.imposible |= !self.partida.guion.llave.lista(mundo),
            Cond::Momento {
                semana,
                dia,
                desde,
                hasta,
            } => {
                let base = *semana as u64 * SEMANA + dia.indice() as u64 * DIA;
                match hasta_la_ventana(self.ahora, base + del_dia(*desde), base + del_dia(*hasta)) {
                    Some(m) => a.espera = a.espera.max(m),
                    None => a.imposible = true,
                }
            }
            Cond::CadaSemana { dia, desde, hasta } => {
                let base = self.ahora / SEMANA * SEMANA + dia.indice() as u64 * DIA;
                let (desde, hasta) = (base + del_dia(*desde), base + del_dia(*hasta));
                let m = hasta_la_ventana(self.ahora, desde, hasta)
                    .unwrap_or(desde + SEMANA - self.ahora);
                a.espera = a.espera.max(m);
            }
            Cond::Cuando(c) => self.mirar(c, a),
            Cond::Todas(cs) => cs.iter().for_each(|c| self.mirar(c, a)),
            _ => {}
        }
    }

    /// Qué hacer para que ocurra algo que pasa en `lugar` cuando se cumple
    /// `cond`: ello mismo, si no le falta nada, o lo primero que le falta.
    fn hacia(&mut self, id: &'a str, lugar: &'a str, cond: &'a Cond) -> Option<Paso<'a>> {
        let mut pide = Pide::default();
        self.mirar(cond, &mut pide);
        if let Some(puerta) = (self.puerta)(lugar) {
            self.mirar(puerta, &mut pide);
        }
        if pide.imposible {
            return None;
        }
        // Si algo de lo que falta ya no se puede traer, por aquí no es.
        let mut antes = Vec::new();
        for f in pide.faltas {
            antes.push(self.traer(f)?);
        }
        // De lo que falta, lo que se pueda hacer antes.
        antes
            .into_iter()
            .min_by_key(Paso::espera)
            .or(Some(Paso::Hacer {
                id,
                lugar,
                espera: pide.espera,
            }))
    }

    /// El primer paso hacia algo que falta. Si varias cosas del guion lo
    /// traen, la que se pueda hacer antes.
    fn traer(&mut self, falta: Falta<'a>) -> Option<Paso<'a>> {
        if let Some(ya) = self.hallado.get(&falta) {
            return ya.clone();
        }
        if self.abiertas.contains(&falta) {
            return None;
        }
        self.abiertas.push(falta);
        let partida = self.partida;
        let guion = &partida.guion;
        let por_dar = |id: &str| !partida.mundo.hechos.contains(id);
        let mut caminos: Vec<Paso<'a>> = Vec::new();
        for e in &guion.escenas {
            if !por_dar(&e.id) || !falta.la_trae(&e.id, &e.efectos, None) {
                continue;
            }
            // Quien llega a una cita la vive, sin más condiciones.
            for ev in &guion.eventos {
                if ev.si_atiendes.as_deref() != Some(e.id.as_str()) {
                    continue;
                }
                if partida.eventos_abiertos().any(|(a, _)| a.id == ev.id) {
                    caminos.push(Paso::Hacer {
                        id: &e.id,
                        lugar: &ev.lugar,
                        espera: 0,
                    });
                } else if por_dar(&ev.id) {
                    caminos.extend(self.hacia(&ev.id, &ev.lugar, &ev.disparador));
                }
            }
            caminos.extend(self.hacia(&e.id, &e.lugar, &e.cuando));
        }
        for d in &guion.descubrimientos {
            if por_dar(&d.id) && falta.la_trae(&d.id, &d.efectos, d.da_ficha.as_deref()) {
                let mut paso = self.hacia(&d.id, &d.zona, &d.requiere);
                if let Some(Paso::Hacer { id, espera, .. }) = &mut paso
                    && *id == d.id
                    && es_de_mercado(&d.que)
                {
                    *espera = (*espera).max(self.hasta_que_haya_mercado());
                }
                caminos.extend(paso);
            }
        }
        if let Falta::Hecho(h) = falta {
            // Un aviso llega solo: no hay más que hacer que esperarlo.
            for ev in guion.eventos.iter().filter(|ev| ev.id == h) {
                caminos.extend(self.hacia(&ev.id, "cualquiera", &ev.disparador));
            }
            for r in guion.relecturas.iter().filter(|r| r.id == h) {
                if partida.mundo.fichas.contains(&r.ficha) {
                    caminos.extend(self.a_releer(r));
                } else {
                    caminos.extend(self.traer(Falta::Ficha(&r.ficha)));
                }
            }
        }
        self.abiertas.pop();
        let mejor = caminos.into_iter().min_by_key(Paso::espera);
        self.hallado.insert(falta, mejor.clone());
        mejor
    }

    fn hasta_que_haya_mercado(&self) -> u64 {
        let del_dia = self.ahora % DIA;
        let (abre, cierra) = (
            HORAS_DE_MERCADO.start as u64 * 60,
            HORAS_DE_MERCADO.end as u64 * 60,
        );
        if del_dia >= cierra {
            abre + DIA - del_dia
        } else {
            abre.saturating_sub(del_dia)
        }
    }

    /// Llevar una ficha a quien la entienda, o antes lo que haga falta para
    /// llegar hasta esa persona.
    fn a_releer(&mut self, r: &'a Relectura) -> Option<Paso<'a>> {
        let lugar = r.cuando.zona_pedida().unwrap_or("cualquiera");
        Some(match self.hacia(&r.id, lugar, &r.cuando)? {
            Paso::Hacer { id, .. } if id == r.id => Paso::Releer(r),
            antes => antes,
        })
    }

    /// Lo que le falta a una ficha de la llave: tenerla, que alguien la
    /// relea si está a lápiz, y atarla.
    fn hacia_la_ficha(&mut self, ficha: &'a str) -> Option<Paso<'a>> {
        let (guion, mundo) = (&self.partida.guion, &self.partida.mundo);
        if !mundo.fichas.contains(ficha) {
            return self.traer(Falta::Ficha(ficha));
        }
        if mundo.a_lapiz.contains(ficha) {
            let r = guion
                .relecturas
                .iter()
                .find(|r| r.ficha == ficha && !mundo.hechos.contains(&r.id))?;
            return self.a_releer(r);
        }
        let parejas: Vec<&'a str> = guion
            .fichas
            .iter()
            .map(|f| f.id.as_str())
            .filter(|o| *o != ficha && guion.se_pueden_atar(ficha, o))
            .collect();
        if parejas.iter().any(|o| mundo.fichas.contains(*o)) {
            return Some(Paso::Atar(ficha));
        }
        parejas
            .into_iter()
            .filter_map(|o| self.traer(Falta::Ficha(o)))
            .min_by_key(Paso::espera)
    }
}

impl Partida {
    /// El siguiente paso hacia que ocurra un hecho del guion.
    pub fn siguiente_hacia<'a>(&'a self, hecho: &str, puerta: Puerta<'_, 'a>) -> Option<Paso<'a>> {
        if self.mundo.hechos.contains(hecho) {
            return None;
        }
        // El nombre que vive en el guion, no el que trae quien pregunta.
        let propio = self
            .guion
            .escenas
            .iter()
            .flat_map(|e| std::iter::once(e.id.as_str()).chain(marcas(&e.efectos)))
            .chain(
                self.guion
                    .descubrimientos
                    .iter()
                    .flat_map(|d| std::iter::once(d.id.as_str()).chain(marcas(&d.efectos))),
            )
            .chain(self.guion.eventos.iter().map(|e| e.id.as_str()))
            .find(|id| *id == hecho)?;
        Busca::nueva(self, puerta).traer(Falta::Hecho(propio))
    }

    /// El siguiente paso del círculo: hacia su llave y, con ella lista,
    /// hacia lo que lo cierra.
    pub fn siguiente<'a>(&'a self, puerta: Puerta<'_, 'a>) -> Option<Paso<'a>> {
        let mut busca = Busca::nueva(self, puerta);
        let llave = &self.guion.llave;
        let hacia_la_llave = (llave.fichas_valle.iter())
            .chain(&llave.fichas_sala)
            .filter(|f| {
                !(self.mundo.fichas.contains(*f)
                    && self.mundo.atada(f)
                    && !self.mundo.a_lapiz.contains(*f))
            })
            .filter_map(|f| busca.hacia_la_ficha(f))
            // Atar primero: ya está en la mano y no hay que ir a ningún lado.
            .min_by_key(|p| (!matches!(p, Paso::Atar(_)), p.espera()));
        if hacia_la_llave.is_some() {
            return hacia_la_llave;
        }
        let cierra = |e: &&'a crate::guion::Escena| {
            e.efectos.iter().any(|x| match x {
                Efecto::AbrirCirculo(n) => *n > self.guion.circulo,
                _ => false,
            })
        };
        let termina = |e: &&'a crate::guion::Escena| marcas(&e.efectos).any(es_final);
        let mut hacia = |si: &dyn Fn(&&'a crate::guion::Escena) -> bool| {
            self.guion
                .escenas
                .iter()
                .filter(si)
                .filter(|e| !self.mundo.hechos.contains(&e.id))
                .filter_map(|e| busca.hacia(&e.id, &e.lugar, &e.cuando))
                .min_by_key(Paso::espera)
        };
        // A un final se va cuando ya no hay círculo que abrir.
        hacia(&cierra).or_else(|| hacia(&termina))
    }
}

fn es_final(marca: &str) -> bool {
    marca.starts_with("final_")
}

fn marcas(efectos: &[Efecto]) -> impl Iterator<Item = &str> {
    efectos.iter().filter_map(|e| match e {
        Efecto::Marcar(m) => Some(m.as_str()),
        _ => None,
    })
}

// --- las palabras -----------------------------------------------------------

/// Para qué se está en un círculo.
#[derive(Debug, Clone, Deserialize)]
pub struct Meta {
    pub circulo: u8,
    /// Lo que se busca, en una línea: empieza por un verbo.
    pub meta: String,
    /// Por qué le importa al narrador, en su voz.
    pub porque: String,
    /// Con qué se juega aquí, en una línea y con sus teclas.
    pub como: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Objetivos {
    pub metas: Vec<Meta>,
    /// Lo que se lee cuando toca cada cosa del guion, por su id.
    pub pasos: BTreeMap<String, String>,
    /// Lo que se lee mientras no llega su día. Sin él, vale el de `pasos`.
    pub esperas: BTreeMap<String, String>,
    /// Avisos que nadie sabe cuándo llegan: no se dice el día.
    pub sin_fecha: Vec<String>,
    /// Lo que conviene hacer antes de algo que cierra el paso.
    pub antes: BTreeMap<String, String>,
}

impl Objetivos {
    pub fn leer(texto: &str) -> Result<Objetivos, ron::error::SpannedError> {
        ron::from_str(texto)
    }

    pub fn meta(&self, circulo: u8) -> Option<&Meta> {
        self.metas.iter().find(|m| m.circulo == circulo)
    }

    /// El siguiente paso del círculo, con lo que conviene no dejarse atrás.
    pub fn siguiente<'a>(&self, partida: &'a Partida, puerta: Puerta<'_, 'a>) -> Option<Paso<'a>> {
        let paso = partida.siguiente(puerta)?;
        if let Paso::Hacer { id, .. } = &paso
            && let Some(otro) = self.antes.get(*id)
            && let Some(antes) = partida.siguiente_hacia(otro, puerta)
            && antes.espera() == 0
        {
            return Some(antes);
        }
        Some(paso)
    }

    /// Lo que se lee para un paso del guion, según si ya toca.
    pub fn dice(&self, id: &str, espera: u64) -> Option<&str> {
        (espera > 0)
            .then(|| self.esperas.get(id))
            .flatten()
            .or_else(|| self.pasos.get(id))
            .map(String::as_str)
    }
}

fn nombre_del_dia(dia: Dia) -> &'static str {
    crate::agenda::nombre_del_dia(dia)
}

/// Cuándo cae lo que pasa dentro de tantos minutos, dicho sin cifras: «hoy,
/// por la tarde», «el sábado, por la mañana», «el jueves de dentro de cinco
/// semanas, por la mañana».
pub fn cuando(ahora: Instante, espera: u64) -> String {
    let desde = minutos_de(ahora);
    let llega = desde + espera;
    let i = Instante::desde_segundos(llega as f64 * 60.0);
    let rato = match i.hora.0 {
        0..=5 => "de madrugada",
        6..=11 => "por la mañana",
        12..=14 => "a mediodía",
        15..=19 => "por la tarde",
        _ => "por la noche",
    };
    let dia = nombre_del_dia(i.dia);
    let dias = llega / DIA - desde / DIA;
    let cual = match (dias, i.semana.saturating_sub(ahora.semana)) {
        (0, _) => "hoy".to_owned(),
        (1, _) => "mañana".to_owned(),
        (_, 0) => format!("el {dia}"),
        (2..=6, _) => format!("el {dia} que viene"),
        (_, 1) => format!("el {dia} de la semana que viene"),
        (_, n) => {
            let n = ["dos", "tres", "cuatro", "cinco", "seis", "siete"]
                .get(n as usize - 2)
                .unwrap_or(&"muchas");
            format!("el {dia}, dentro de {n} semanas")
        }
    };
    format!("{cual}, {rato}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::guion::Mundo;

    fn circulo(n: u8) -> crate::guion::Guion {
        let ruta = format!(
            "{}/../../assets/guion/circulo_{n}.ron",
            env!("CARGO_MANIFEST_DIR")
        );
        crate::guion::leer(&std::fs::read_to_string(ruta).unwrap()).unwrap()
    }

    fn los_objetivos() -> Objetivos {
        let ruta = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/progresion/objetivos.ron"
        );
        Objetivos::leer(&std::fs::read_to_string(ruta).unwrap()).unwrap()
    }

    #[test]
    fn cada_circulo_dice_para_que_se_esta_en_el() {
        let o = los_objetivos();
        for n in 0..=6 {
            let m = o.meta(n).unwrap_or_else(|| panic!("círculo {n} sin meta"));
            assert!(m.meta.chars().count() <= 48, "{}", m.meta);
            assert!(!m.porque.is_empty() && !m.como.is_empty());
        }
    }

    /// El brote se compra con el mercado abierto; de madrugada, se dice
    /// cuándo lo habrá.
    #[test]
    fn el_brote_no_se_compra_de_madrugada() {
        let mut mundo = Mundo {
            circulo_abierto: 6,
            ..Default::default()
        };
        mundo.hechos.insert("la_casa_torcida".into());
        let mut p = Partida::nueva(circulo(6), mundo, 3);
        p.mover_a(Some("mercado_sur"));
        let espera = |p: &Partida| match p.siguiente_hacia("compro_un_brote", &sin_puertas) {
            Some(Paso::Hacer {
                id: "compro_un_brote",
                espera,
                ..
            }) => espera,
            otro => panic!("{otro:?}"),
        };
        assert!(!p.al_alcance().contains(&"compro_un_brote"));
        assert_eq!(espera(&p), 4 * 60);
        p.avanzar(4.0 * 3600.0);
        assert!(p.al_alcance().contains(&"compro_un_brote"));
        assert_eq!(espera(&p), 0);
        p.avanzar(13.0 * 3600.0);
        assert!(!p.al_alcance().contains(&"compro_un_brote"));
        assert_eq!(espera(&p), 11 * 60);
    }

    #[test]
    fn las_frases_son_de_cosas_del_guion_y_no_llevan_cifras() {
        let o = los_objetivos();
        let mut ids = std::collections::BTreeSet::new();
        for n in 0..=6 {
            let g = circulo(n);
            ids.extend(g.escenas.iter().map(|e| e.id.clone()));
            ids.extend(g.descubrimientos.iter().map(|d| d.id.clone()));
            ids.extend(g.eventos.iter().map(|e| e.id.clone()));
            ids.extend(g.relecturas.iter().map(|r| r.id.clone()));
            for e in &g.escenas {
                ids.extend(marcas(&e.efectos).map(str::to_owned));
            }
        }
        for (id, frase) in o.pasos.iter().chain(&o.esperas) {
            assert!(ids.contains(id), "«{id}» no está en ningún guion");
            assert!(
                !frase.contains(|c: char| c.is_ascii_digit() || c == '_'),
                "{frase}"
            );
            assert!(frase.chars().count() <= 90, "{frase}");
        }
        for id in o
            .sin_fecha
            .iter()
            .chain(o.antes.keys())
            .chain(o.antes.values())
        {
            assert!(o.pasos.contains_key(id), "«{id}» no tiene frase");
        }
    }

    fn sin_puertas<'a>(_: &str) -> Option<&'a Cond> {
        None
    }

    #[test]
    fn el_dia_se_dice_sin_cifras() {
        let lunes = Instante {
            semana: 0,
            dia: Dia::Lunes,
            hora: (7, 0),
        };
        assert_eq!(cuando(lunes, 9 * 60), "hoy, por la tarde");
        assert_eq!(cuando(lunes, DIA), "mañana, por la mañana");
        assert_eq!(cuando(lunes, 5 * DIA + 60), "el sábado, por la mañana");
        assert_eq!(
            cuando(lunes, SEMANA + 14 * 60),
            "el lunes de la semana que viene, por la noche"
        );
        assert_eq!(
            cuando(lunes, 5 * SEMANA + 3 * DIA),
            "el jueves, dentro de cinco semanas, por la mañana"
        );
        let sabado = Instante {
            semana: 0,
            dia: Dia::Sabado,
            hora: (20, 0),
        };
        assert_eq!(
            cuando(sabado, 6 * DIA),
            "el viernes que viene, por la noche"
        );
    }

    #[test]
    fn lo_que_tiene_fecha_no_se_manda_antes() {
        // El fallo que encontró la prueba: el poniente, semanas antes de
        // que allí pase nada.
        let mut p = Partida::nueva(circulo(1), Mundo::default(), 7);
        for h in ["ev_alarma", "ocho_por_ciento"] {
            p.mundo.hechos.insert(h.into());
        }
        for f in ["ocho_por_ciento", "la_mano_que_seca"] {
            p.mundo.fichas.insert(f.into());
            p.mundo.ataduras.insert((f.into(), "otra".into()));
        }
        let Some(Paso::Hacer { id, espera, .. }) = p.siguiente(&sin_puertas) else {
            panic!("{:?}", p.siguiente(&sin_puertas));
        };
        assert_eq!(id, "tala_gesto");
        assert_eq!(espera, 7 * SEMANA + 3 * DIA);
        // Llegado el día, ya toca.
        p.avanzar(espera as f64 * 60.0);
        assert_eq!(p.siguiente(&sin_puertas).unwrap().espera(), 0);
        // Y pasado, no se manda a nadie a un sitio vacío.
        p.avanzar(DIA as f64 * 60.0);
        assert!(!matches!(
            p.siguiente(&sin_puertas),
            Some(Paso::Hacer {
                id: "tala_gesto",
                ..
            })
        ));
    }

    #[test]
    fn una_puerta_cerrada_es_lo_primero_que_se_abre() {
        let p = Partida::nueva(circulo(0), Mundo::default(), 7);
        let pide = Cond::Hizo("ev_emil_se_acerca".into());
        let puerta = |z: &str| (z == "mirador").then_some(&pide);
        let paso = p.siguiente_hacia("mirador_ciento_trece", &puerta).unwrap();
        assert!(
            matches!(paso, Paso::Hacer { id: "ev_emil_se_acerca", espera, .. } if espera > SEMANA),
            "{paso:?}"
        );
    }

    #[test]
    fn hay_un_paso_al_empezar_cada_circulo_y_se_puede_dar() {
        for n in 0..=6 {
            let mundo = Mundo {
                circulo_abierto: n,
                ..Mundo::default()
            };
            let p = Partida::nueva(circulo(n), mundo, 7);
            // Al ensayo del círculo 2 se sube con las firmas hechas.
            let firma = Cond::Hizo("firma_de_mara".into());
            let paso = p.siguiente(&|z| (z == "meseta" && n == 2).then_some(&firma));
            assert!(
                paso.as_ref().is_some_and(|p| p.espera() == 0),
                "círculo {n}: {paso:?}"
            );
        }
    }
}
