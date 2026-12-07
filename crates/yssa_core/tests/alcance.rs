//! Alcance real: un jugador incansable recorre el círculo 0 usando solo lo
//! que el juego ofrece (moverse, mirar de cerca, acercarse, llevar una ficha,
//! atar y esperar) y tiene que abrir el círculo 1. Nada de meter fichas en
//! la mano ni de marcar acciones por fuera (issue #61).

use std::collections::{BTreeSet, HashSet};

use yssa_core::guion::{self, Efecto, Guion, Mundo};
use yssa_core::partida::Partida;

fn circulo_0() -> Guion {
    let texto = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/guion/circulo_0.ron"
    ))
    .unwrap();
    guion::leer(&texto).unwrap()
}

/// Todas las zonas que el guion nombra.
fn zonas(g: &Guion) -> Vec<String> {
    let mut z: BTreeSet<String> = BTreeSet::new();
    z.extend(g.descubrimientos.iter().map(|d| d.zona.clone()));
    z.extend(g.eventos.iter().map(|e| e.lugar.clone()));
    z.extend(g.escenas.iter().map(|e| e.lugar.clone()));
    let conds = g
        .escenas
        .iter()
        .map(|e| &e.cuando)
        .chain(g.relecturas.iter().map(|r| &r.cuando));
    z.extend(conds.filter_map(|c| c.zona_pedida().map(str::to_owned)));
    z.into_iter().collect()
}

/// Quién está cerca del narrador en una zona, como lo pone el juego en el
/// mapa: quien lo citó ahí y quien puede releer la ficha que lleva.
fn cerca_en(p: &Partida, zona: &str) -> HashSet<String> {
    let mut cerca: HashSet<String> = p
        .eventos_abiertos()
        .filter(|(e, _)| e.lugar == zona)
        .filter_map(|(e, _)| e.aviso.as_ref().map(|l| l.quien.clone()))
        .collect();
    if let Some(ficha) = &p.mundo.en_la_mano {
        cerca.extend(
            p.guion
                .relecturas
                .iter()
                .filter(|r| &r.ficha == ficha && r.cuando.zona_pedida().is_none_or(|z| z == zona))
                .map(|r| r.con.clone()),
        );
    }
    cerca
}

fn es_asiento(g: &Guion, id: &str) -> bool {
    g.descubrimientos.iter().any(|d| {
        d.id == id
            && d.efectos
                .iter()
                .any(|e| matches!(e, Efecto::Marcar(m) if m == "pasar_el_tiempo"))
    })
}

/// Juega el círculo entero, hora a hora, pasando por todas las zonas.
fn jugar(mut p: Partida, atar: bool) -> Partida {
    let zonas = zonas(&p.guion);
    let horas = p.guion.semanas as u64 * 7 * 24;
    for _ in 0..horas {
        if p.mundo.circulo_abierto > 0 {
            break;
        }
        // Las fichas a lápiz que alguien puede releer, de una en una.
        let mut por_llevar: Vec<Option<String>> = p
            .guion
            .relecturas
            .iter()
            .filter(|r| p.mundo.fichas.contains(&r.ficha) && p.mundo.a_lapiz.contains(&r.ficha))
            .map(|r| Some(r.ficha.clone()))
            .collect();
        por_llevar.push(None);
        for ficha in por_llevar {
            p.llevar(ficha.as_deref());
            for zona in &zonas {
                p.mover_a(Some(zona));
                // Esperar también es actuar.
                p.mundo.quieto_segundos = 120.0;
                let cerca = cerca_en(&p, zona);
                p.acercarse(cerca);
                loop {
                    // En cada asiento se sienta una sola vez: después el
                    // recorrido ya espera por su cuenta, hora a hora.
                    let a_mano: Vec<String> = p
                        .al_alcance()
                        .iter()
                        .filter(|id| !(es_asiento(&p.guion, id) && p.mundo.hechos.contains(**id)))
                        .map(|s| (*s).to_owned())
                        .collect();
                    let antes = p.mundo.hechos.len();
                    for id in a_mano {
                        p.explorar(&id);
                    }
                    if p.mundo.hechos.len() == antes {
                        break;
                    }
                }
                p.mundo.quieto_segundos = 0.0;
            }
        }
        // Atar cada ficha de la llave con alguna que encaje.
        let llave: Vec<String> = p
            .guion
            .llave
            .fichas_valle
            .iter()
            .chain(&p.guion.llave.fichas_sala)
            .cloned()
            .collect();
        for f in llave {
            if !atar {
                break;
            }
            if !p.mundo.fichas.contains(&f) || p.mundo.atada(&f) {
                continue;
            }
            let pareja = p
                .mundo
                .fichas
                .iter()
                .find(|o| p.guion.se_pueden_atar(&f, o))
                .cloned();
            if let Some(o) = pareja {
                p.atar(&f, &o);
            }
        }
        p.avanzar(3600.0);
    }
    p
}

#[test]
fn el_circulo_1_se_abre_jugando() {
    let p = jugar(Partida::nueva(circulo_0(), Mundo::default(), 7), true);
    let llave = &p.guion.llave;
    let faltan: Vec<&String> = llave
        .fichas_valle
        .iter()
        .chain(&llave.fichas_sala)
        .filter(|f| !p.mundo.fichas.contains(*f))
        .collect();
    assert!(
        faltan.is_empty(),
        "fichas de la llave que no se consiguen jugando: {faltan:?}"
    );
    assert_eq!(
        p.mundo.circulo_abierto, 1,
        "con la llave completa y atada debe abrirse el círculo 1 (a lápiz: {:?})",
        p.mundo.a_lapiz
    );
}

/// Fichas que un solo recorrido no puede reunir porque su camino excluye a
/// otro (ramas con `NoHizo`). Cada una lleva su razón; la lista debe ser corta.
const FICHAS_DE_RAMA: &[&str] = &[
    // Solo sale diciendo la verdad en la camioneta; el recorrido se queda quieto y miente.
    "tengo_una_hermana",
    // Solo sale llegando tarde a la escuela; el recorrido llega a todo.
    "no_reclama",
];

#[test]
fn todas_las_fichas_se_consiguen_jugando() {
    // Sin atar la llave, para recorrer las seis semanas enteras.
    let p = jugar(Partida::nueva(circulo_0(), Mundo::default(), 7), false);
    let faltan: Vec<&str> = p
        .guion
        .fichas
        .iter()
        .map(|f| f.id.as_str())
        .filter(|f| !p.mundo.fichas.contains(*f) && !FICHAS_DE_RAMA.contains(f))
        .collect();
    assert!(
        faltan.is_empty(),
        "fichas que no se consiguen jugando: {faltan:?}"
    );
}
