//! Por dónde seguir: el sitio del primer paso que todavía falta hacia una
//! ficha de la llave. No resuelve nada ni dice qué va a pasar: solo señala
//! un lugar, como lo haría una nota al margen del cuaderno. Es lo que el
//! juego enseña para que nadie se quede sin saber adónde ir.

use crate::guion::{Cond, Efecto, Guion, Mundo};
use crate::partida::Partida;

/// Lo siguiente que hay a mano.
#[derive(Debug, Clone, PartialEq)]
pub enum Pista<'a> {
    /// Hay algo que hacer en esta zona del mapa.
    Lugar(&'a str),
    /// Una ficha a lápiz espera a quien la relea: lo que el narrador anotó
    /// al pie, y la zona que pide la relectura, si pide alguna.
    Releer(&'a str, Option<&'a str>),
    /// Están todas las fichas: falta atarlas en el cuaderno.
    Atar,
}

/// Un paso del guion: dónde se da y qué pide.
struct Paso<'a> {
    lugar: &'a str,
    pide: &'a Cond,
}

/// Lo que a un paso le falta y se puede ir a buscar.
enum Falta<'a> {
    Hecho(&'a str),
    Ficha(&'a str),
    Saber(&'a str),
}

fn faltas<'a>(c: &'a Cond, mundo: &Mundo, a: &mut Vec<Falta<'a>>) {
    match c {
        Cond::Hizo(id) if !mundo.hechos.contains(id) => a.push(Falta::Hecho(id)),
        Cond::TieneFicha(id) if !mundo.fichas.contains(id) => a.push(Falta::Ficha(id)),
        Cond::Tiene(id) if !mundo.habilidades.contains(id) => a.push(Falta::Saber(id)),
        Cond::Cuando(c) => faltas(c, mundo, a),
        Cond::Todas(cs) => cs.iter().for_each(|c| faltas(c, mundo, a)),
        _ => {}
    }
}

/// El paso del guion que trae lo que falta, si alguno lo trae y sigue por dar.
fn quien_trae<'a>(guion: &'a Guion, mundo: &Mundo, falta: &Falta) -> Option<Paso<'a>> {
    let trae = |id: &str, efectos: &[Efecto], da_ficha: Option<&str>| match falta {
        Falta::Hecho(h) => {
            id == *h
                || efectos
                    .iter()
                    .any(|e| matches!(e, Efecto::Marcar(m) if m == h))
        }
        Falta::Ficha(f) => {
            da_ficha == Some(*f)
                || efectos
                    .iter()
                    .any(|e| matches!(e, Efecto::DarFicha(d) if d == f))
        }
        Falta::Saber(s) => efectos
            .iter()
            .any(|e| matches!(e, Efecto::DarHabilidad(d) if d == s)),
    };
    let por_dar = |id: &String| !mundo.hechos.contains(id);
    guion
        .escenas
        .iter()
        .filter(|e| por_dar(&e.id) && trae(&e.id, &e.efectos, None))
        .map(|e| Paso {
            lugar: &e.lugar,
            pide: &e.cuando,
        })
        .chain(
            guion
                .descubrimientos
                .iter()
                .filter(|d| por_dar(&d.id) && trae(&d.id, &d.efectos, d.da_ficha.as_deref()))
                .map(|d| Paso {
                    lugar: &d.zona,
                    pide: &d.requiere,
                }),
        )
        .next()
}

/// Baja por lo que pide cada paso hasta dar con uno al que ya no le falta
/// nada que traer: ese es el que se puede ir a dar ahora.
fn primer_paso<'a>(guion: &'a Guion, mundo: &Mundo, falta: &Falta) -> Option<&'a str> {
    let mut paso = quien_trae(guion, mundo, falta)?;
    // Las cadenas del guion son cortas; el tope solo evita dar vueltas.
    for _ in 0..16 {
        let mut pendientes = Vec::new();
        faltas(paso.pide, mundo, &mut pendientes);
        let Some(anterior) = pendientes.iter().find_map(|f| quien_trae(guion, mundo, f)) else {
            break;
        };
        paso = anterior;
    }
    Some(paso.lugar)
}

impl Partida {
    /// El sitio del primer paso que falta para que ocurra un hecho del
    /// guion. `None` si ya ocurrió o si nada a mano lo trae.
    pub fn paso_hacia(&self, hecho: &str) -> Option<&str> {
        if self.mundo.hechos.contains(hecho) {
            return None;
        }
        primer_paso(&self.guion, &self.mundo, &Falta::Hecho(hecho))
    }

    /// Por dónde seguir hacia la llave del círculo. `None` si la llave está
    /// lista o si el guion no deja ver ningún paso.
    pub fn pista(&self) -> Option<Pista<'_>> {
        let (guion, mundo) = (&self.guion, &self.mundo);
        let llave = &guion.llave;
        let de_la_llave = || llave.fichas_valle.iter().chain(&llave.fichas_sala);
        // Primero, las fichas que aún no se tienen.
        for f in de_la_llave().filter(|f| !mundo.fichas.contains(*f)) {
            if let Some(lugar) = primer_paso(guion, mundo, &Falta::Ficha(f)) {
                return Some(Pista::Lugar(lugar));
            }
        }
        // Después, las que siguen a lápiz: alguien tiene que releerlas.
        for f in de_la_llave().filter(|f| mundo.a_lapiz.contains(*f)) {
            if let Some(r) = guion
                .relecturas
                .iter()
                .find(|r| &r.ficha == f && !mundo.hechos.contains(&r.id))
            {
                return Some(Pista::Releer(&r.pista, r.cuando.zona_pedida()));
            }
        }
        // Y al final, atarlas.
        de_la_llave()
            .any(|f| mundo.fichas.contains(f) && !mundo.atada(f))
            .then_some(Pista::Atar)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn circulo_0() -> Partida {
        let texto = include_str!("../../../assets/guion/circulo_0.ron");
        Partida::nueva(crate::guion::leer(texto).unwrap(), Mundo::default(), 7)
    }

    #[test]
    fn al_empezar_la_pista_lleva_a_un_sitio_del_guion() {
        let p = circulo_0();
        let Some(Pista::Lugar(lugar)) = p.pista() else {
            panic!("sin pista al empezar: {:?}", p.pista());
        };
        // El sitio es el de un paso que ya se puede dar: no le falta nada
        // que otro paso tenga que traer antes.
        let paso = p
            .guion
            .escenas
            .iter()
            .map(|e| (&e.lugar, &e.cuando))
            .chain(
                p.guion
                    .descubrimientos
                    .iter()
                    .map(|d| (&d.zona, &d.requiere)),
            )
            .filter(|(l, _)| l.as_str() == lugar)
            .any(|(_, pide)| {
                let mut f = Vec::new();
                faltas(pide, &p.mundo, &mut f);
                f.iter()
                    .all(|f| quien_trae(&p.guion, &p.mundo, f).is_none())
            });
        assert!(paso, "{lugar}");
    }

    #[test]
    fn cada_circulo_empieza_con_una_pista() {
        let mundo = Mundo::default();
        for n in 0..=6 {
            let ruta = format!(
                "{}/../../assets/guion/circulo_{n}.ron",
                env!("CARGO_MANIFEST_DIR")
            );
            let guion = crate::guion::leer(&std::fs::read_to_string(ruta).unwrap()).unwrap();
            let p = Partida::nueva(guion, mundo.clone(), 7);
            println!("círculo {n}: {:?}", p.pista());
            assert!(p.pista().is_some(), "círculo {n}");
        }
    }

    #[test]
    fn la_pista_baja_por_lo_que_pide_cada_paso() {
        let mut p = circulo_0();
        // «algo_muy_largo» lo da una escena que pide haber sembrado antes:
        // la pista lleva primero al terreno, no al pie del árbol.
        let falta = Falta::Ficha("algo_muy_largo");
        assert_eq!(primer_paso(&p.guion, &p.mundo, &falta), Some("terreno"));
        p.mundo.hechos.insert("terreno_sembrar".into());
        assert_eq!(
            primer_paso(&p.guion, &p.mundo, &falta),
            Some("terreno_base_arbol")
        );
    }

    #[test]
    fn con_todas_las_fichas_falta_releer_y_luego_atar() {
        let mut p = circulo_0();
        let llave = p.guion.llave.clone();
        for f in llave.fichas_valle.iter().chain(&llave.fichas_sala) {
            p.mundo.fichas.insert(f.clone());
        }
        p.mundo.a_lapiz.insert("algo_muy_largo".into());
        assert!(matches!(p.pista(), Some(Pista::Releer(texto, _)) if !texto.is_empty()));
        p.mundo.a_lapiz.clear();
        assert_eq!(p.pista(), Some(Pista::Atar));
    }
}
