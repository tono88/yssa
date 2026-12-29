//! Alcance real: un jugador incansable recorre el círculo 0 usando solo lo
//! que el juego ofrece (moverse, mirar de cerca, acercarse, llevar una ficha,
//! atar y esperar) y tiene que abrir el círculo 1. Nada de meter fichas en
//! la mano ni de marcar acciones por fuera (issue #61).

use std::collections::{BTreeSet, HashSet};

use yssa_core::guion::{self, Cond, Efecto, Guion, Mundo};
use yssa_core::objetivo::{Objetivos, Paso};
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
fn jugar(p: Partida, atar: bool) -> Partida {
    jugar_sin(p, atar, &[])
}

/// Lo mismo, sin hacer nunca lo que se le dice que evite y actuando antes
/// de quedarse quieto: así sigue el camino largo y no los finales tempranos.
fn jugar_sin(mut p: Partida, atar: bool, evita: &[&str]) -> Partida {
    let actua_antes = !evita.is_empty();
    let zonas = zonas(&p.guion);
    let horas = p.guion.semanas as u64 * 7 * 24;
    for _ in 0..horas {
        if p.mundo.circulo_abierto > p.guion.circulo {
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
                // Al mirador no se sube hasta que Emil abre la pasarela.
                if zona == "mirador"
                    && p.guion.circulo == 0
                    && !p.mundo.hechos.contains("ev_emil_se_acerca")
                {
                    continue;
                }
                p.mover_a(Some(zona));
                let cerca = cerca_en(&p, zona);
                if actua_antes {
                    p.acercarse(cerca.clone());
                    hacer_lo_que_haya(&mut p, evita);
                }
                // Esperar también es actuar.
                p.mundo.quieto_segundos = 120.0;
                p.acercarse(cerca);
                hacer_lo_que_haya(&mut p, evita);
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

/// Hace todo lo que la zona ofrece, hasta que no quede nada nuevo.
fn hacer_lo_que_haya(p: &mut Partida, evita: &[&str]) {
    loop {
        // En cada asiento se sienta una sola vez: después el
        // recorrido ya espera por su cuenta, hora a hora.
        let a_mano: Vec<String> = p
            .al_alcance()
            .iter()
            .filter(|id| !(es_asiento(&p.guion, id) && p.mundo.hechos.contains(**id)))
            .filter(|id| !evita.contains(*id))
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

/// La tala del círculo 1 pasa un solo jueves y da una ficha de la llave:
/// quien no estuvo la ve el jueves siguiente, y no se queda sin círculo 2.
#[test]
fn quien_se_pierde_la_tala_la_ve_otro_jueves() {
    let jueves = |semana: u64| ((semana * 7 + 3) * 24 + 9 - 7) as f64 * 3600.0;
    let mut p = Partida::nueva(circulo(1), Mundo::default(), 7);
    p.avanzar(jueves(7) + 24.0 * 3600.0);
    assert!(!p.mundo.hechos.contains("tala_gesto"));
    // También si se guardó y se retomó entre medias.
    let mut p = Partida::retomar(circulo(1), p.guardar()).unwrap();
    p.avanzar(6.0 * 24.0 * 3600.0);
    p.mover_a(Some("borde_poniente"));
    assert!(p.mundo.fichas.contains("un_gesto"), "{:?}", p.instante());
}

/// Fichas que un solo recorrido no puede reunir porque su camino excluye a
/// otro (ramas con `NoHizo`). Cada una lleva su razón; la lista debe ser corta.
const FICHAS_DE_RAMA: &[&str] = &[
    // Solo sale diciendo la verdad en la camioneta; el recorrido se queda quieto y miente.
    "tengo_una_hermana",
    // Solo sale llegando tarde a la escuela; el recorrido llega a todo.
    "no_reclama",
];

/// Al final del círculo 2 se elige entre girar el seguro y no tocar nada.
/// Haber estado quieto antes, leyendo, no elige por nadie.
#[test]
fn el_indicador_deja_tiempo_para_elegir() {
    let mut mundo = Mundo {
        circulo_abierto: 2,
        ..Default::default()
    };
    for f in ["bajo_y_subio", "algo_en_la_mesa"] {
        mundo.fichas.insert(f.into());
    }
    let mut p = Partida::nueva(circulo(2), mundo, 7);
    p.mover_a(Some("capsula"));
    p.mundo.quieto_segundos = 40.0;
    p.atar("bajo_y_subio", "algo_en_la_mesa");
    let hizo = |p: &Partida, h: &str| p.mundo.hechos.contains(h);
    assert!(hizo(&p, "indicador_cambio"));
    assert!(!hizo(&p, "final_cuatro_nudos"));
    assert!(p.al_alcance().contains(&"giro_el_seguro"));
    // Quince segundos se van en pensarlo; a los cuarenta y seis ya se ha elegido.
    let esperar = |p: &mut Partida, s: u32| {
        for _ in 0..s {
            p.quedarse_quieto(1.0);
            p.mover_a(Some("capsula"));
        }
    };
    let mut otra = p.clone();
    esperar(&mut p, 20);
    assert!(!hizo(&p, "final_cuatro_nudos"));
    esperar(&mut p, 26);
    assert!(hizo(&p, "final_cuatro_nudos"));
    // Y quien gira el seguro sigue adelante aunque se quede quieto.
    esperar(&mut otra, 20);
    otra.explorar("giro_el_seguro");
    esperar(&mut otra, 60);
    assert_eq!(otra.mundo.circulo_abierto, 3);
    assert!(!hizo(&otra, "final_cuatro_nudos"));
}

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

fn circulo(n: u8) -> Guion {
    let ruta = format!(
        "{}/../../assets/guion/circulo_{n}.ron",
        env!("CARGO_MANIFEST_DIR")
    );
    guion::leer(&std::fs::read_to_string(ruta).unwrap()).unwrap()
}

/// Lo que acaba la historia antes de tiempo: quien quiere llegar al final
/// del último círculo no lo hace.
const CAMINO_LARGO: &[&str] = &[
    "volvio_en_el_proximo_paquete",
    "propuesta_estudiar_primero",
    "volvio_a_los_veinte_minutos",
    "volvio_antes_del_limite",
];

/// El juego entero, de la primera mañana en el Valle al patio del final:
/// cada círculo se abre jugando y el último acaba en su final.
#[test]
fn el_juego_entero_se_juega_hasta_el_final() {
    let mut p = Partida::nueva(circulo(0), Mundo::default(), 7);
    for n in 0..=6u8 {
        if n > 0 {
            p = p.pasar_a(circulo(n));
            // De círculo en círculo sin salir de la cápsula: hay que volver
            // a llegar a ella para que empiece lo que la espera.
            assert_eq!(p.mundo.zona, None);
            let primera = match n {
                4 => Some("lenta_y_rapida"),
                5 => Some("me_dieron_la_espalda"),
                _ => None,
            };
            if let Some(escena) = primera {
                let mut q = p.clone();
                q.mover_a(Some("capsula"));
                assert!(q.mundo.hechos.contains(escena), "no empieza {escena}");
            }
        }
        p = jugar_sin(p, true, CAMINO_LARGO);
        if n < 6 {
            assert!(
                p.abrio_el_siguiente(),
                "el círculo {n} no abre el siguiente (semana {})",
                p.instante().semana
            );
        }
    }
    assert!(p.mundo.hechos.contains("final_el_silencio_de_las_cosas"));
    // El cuaderno llega entero: lo ganado en cada círculo sigue en él.
    assert!(p.guion.fichas.len() > 150);
    assert!(p.fichas_por_recientes().len() > 100);
}

/// En los siete guiones, lo que de las acotaciones llega a la pantalla no
/// le habla a quien hace el juego: ni del jugador, ni de la cámara que se
/// mueve, ni de la interfaz. Y la acotación que cuenta el mundo no se pierde.
#[test]
fn las_acotaciones_que_se_leen_no_dirigen_el_juego() {
    let mut leidas = 0;
    let mut calladas = 0;
    for n in 0..=6 {
        let texto = std::fs::read_to_string(format!(
            "{}/../../assets/guion/circulo_{n}.ron",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap();
        let g = guion::leer(&texto).unwrap();
        let lineas = g
            .escenas
            .iter()
            .flat_map(|e| &e.lineas)
            .chain(g.relecturas.iter().flat_map(|r| &r.lineas))
            .chain(g.no_es_para_mi.iter());
        for l in lineas.filter(|l| l.acotacion.is_some()) {
            let Some(a) = l.ambiente() else {
                calladas += 1;
                continue;
            };
            leidas += 1;
            let f = a.to_lowercase();
            for no in ["jugador", "vista 3d", " 2d", "interfaz", "el juego", "`"] {
                assert!(!f.contains(no), "círculo {n}: «{a}»");
            }
        }
    }
    // Casi todas cuentan el mundo: las que se callan enteras son pocas.
    assert!(leidas > 200, "{leidas}");
    assert!((1..=25).contains(&calladas), "{calladas}");
}

fn objetivos() -> Objetivos {
    let ruta = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/progresion/objetivos.ron"
    );
    Objetivos::leer(&std::fs::read_to_string(ruta).unwrap()).unwrap()
}

/// Lo que cierra cada sitio, como en `puertas.rs`.
fn puerta(circulo: u8, zona: &str) -> Option<Cond> {
    let hizo = |h: &str| Cond::Hizo(h.into());
    match (zona, circulo) {
        ("mirador", 0) => Some(hizo("ev_emil_se_acerca")),
        ("borde_poniente", 0..=2) => Some(Cond::Tiene("madera_y_espera".into())),
        ("meseta" | "capsula", 0..=2) => Some(Cond::Todas(vec![
            hizo("firma_de_mara"),
            hizo("tres_condiciones"),
        ])),
        _ => None,
    }
}

/// Juega haciendo solo lo que dice el objetivo en pantalla, y nada más.
/// Devuelve los pasos que se leyeron, con lo que se esperó en cada uno.
fn jugar_con_el_objetivo(p: &mut Partida, objetivos: &Objetivos) -> Vec<(String, u64)> {
    let mut leidos: Vec<(String, u64)> = Vec::new();
    let circulo = p.guion.circulo;
    let (mirador, puente, montacargas) = (
        puerta(circulo, "mirador"),
        puerta(circulo, "borde_poniente"),
        puerta(circulo, "meseta"),
    );
    for _ in 0..400 {
        let acabo = p.mundo.hechos.iter().any(|h| h.starts_with("final_"));
        if p.abrio_el_siguiente() || acabo {
            return leidos;
        }
        let paso = objetivos.siguiente(p, &|z| match z {
            "mirador" => mirador.as_ref(),
            "borde_poniente" => puente.as_ref(),
            "meseta" | "capsula" => montacargas.as_ref(),
            _ => None,
        });
        match paso {
            None => panic!("círculo {circulo}: sin objetivo tras {leidos:#?}"),
            Some(Paso::Atar(f)) => {
                let f = f.to_owned();
                leidos.push((format!("atar {f}"), 0));
                let pareja = (p.mundo.fichas.iter())
                    .find(|o| p.guion.se_pueden_atar(&f, o))
                    .cloned()
                    .expect("dice que se puede atar y no hay con quién");
                p.atar(&f, &pareja);
            }
            Some(Paso::Releer(r)) => {
                let (id, ficha) = (r.id.clone(), r.ficha.clone());
                let zona = r.cuando.zona_pedida().map(str::to_owned);
                assert!(objetivos.dice(&id, 0).is_some(), "«{id}» no tiene frase");
                leidos.push((id, 0));
                p.llevar(Some(&ficha));
                p.mover_a(zona.as_deref());
                let cerca = cerca_en(p, zona.as_deref().unwrap_or(""));
                p.acercarse(cerca);
            }
            Some(Paso::Hacer { id, lugar, espera }) => {
                let (id, lugar) = (id.to_owned(), lugar.to_owned());
                assert!(
                    leidos.last() != Some(&(id.clone(), espera)),
                    "círculo {circulo}: «{id}» en {lugar} no se cumple haciéndolo"
                );
                assert!(
                    objetivos.dice(&id, espera).is_some(),
                    "«{id}» no tiene frase"
                );
                leidos.push((id.clone(), espera));
                if espera > 0 {
                    p.mover_a(None);
                    p.avanzar(espera as f64 * 60.0);
                    continue;
                }
                p.mover_a(Some(&lugar));
                // Con quien haga falta delante: el juego los pone ahí.
                let mut cerca = cerca_en(p, &lugar);
                cerca.extend(
                    [
                        "ari", "clara", "edda", "emil", "ilse", "ivo", "joel", "mara", "niko",
                        "vera",
                    ]
                    .map(String::from),
                );
                p.acercarse(cerca);
                p.explorar(&id);
                p.avanzar(60.0);
                // Quedarse quieto, solo si con hacerlo no bastó: en la
                // cápsula también decide.
                if !p.mundo.hechos.contains(&id) {
                    p.mundo.quieto_segundos = 120.0;
                    p.avanzar(60.0);
                    p.explorar(&id);
                    p.mundo.quieto_segundos = 0.0;
                }
            }
        }
    }
    panic!("círculo {circulo}: el objetivo da vueltas: {leidos:#?}");
}

/// Quien solo sigue el objetivo llega de la primera mañana al final.
#[test]
fn siguiendo_el_objetivo_se_llega_al_final() {
    let objetivos = objetivos();
    let mut p = Partida::nueva(circulo(0), Mundo::default(), 7);
    for n in 0..=6u8 {
        if n > 0 {
            p = p.pasar_a(circulo(n));
        }
        let leidos = jugar_con_el_objetivo(&mut p, &objetivos);
        assert!(n == 6 || p.abrio_el_siguiente(), "círculo {n}: {leidos:#?}");
    }
    assert!(p.mundo.hechos.contains("final_el_silencio_de_las_cosas"));
}

/// También quien va a su aire tiene siempre un objetivo con palabras: se
/// juega sin orden, visitando sitios al azar, y se mira qué se leería.
#[test]
fn quien_va_a_su_aire_tambien_tiene_objetivo() {
    let objetivos = objetivos();
    let mut mudos = BTreeSet::new();
    let mut sin_nada = BTreeSet::new();
    for semilla in 0..12u64 {
        let mut azar = semilla * 7919 + 1;
        let mut al = |n: usize| {
            azar = azar
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (azar >> 33) as usize % n
        };
        for n in 0..=6u8 {
            let mundo = Mundo {
                circulo_abierto: n,
                ..Mundo::default()
            };
            let mut p = Partida::nueva(circulo(n), mundo, 7);
            let zonas: Vec<String> = (p.guion.escenas.iter().map(|e| e.lugar.clone()))
                .chain(p.guion.descubrimientos.iter().map(|d| d.zona.clone()))
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect();
            for _ in 0..60 {
                if p.abrio_el_siguiente() || p.terminada() || p.guion.semanas == 0 {
                    break;
                }
                let zona = zonas[al(zonas.len())].clone();
                p.mover_a(Some(&zona));
                p.acercarse(cerca_en(&p, &zona));
                p.avanzar((1 + al(9)) as f64 * 3600.0);
                let a_mano: Vec<String> = p.al_alcance().iter().map(|s| s.to_string()).collect();
                if !a_mano.is_empty() {
                    p.explorar(&a_mano[al(a_mano.len())]);
                }
                if p.mundo.hechos.iter().any(|h| h.starts_with("final_")) {
                    break;
                }
                let puertas = ["mirador", "borde_poniente", "meseta"].map(|z| (z, puerta(n, z)));
                match objetivos.siguiente(&p, &|z| {
                    let z = if z == "capsula" { "meseta" } else { z };
                    puertas.iter().find(|(q, _)| *q == z)?.1.as_ref()
                }) {
                    Some(Paso::Hacer { id, espera, .. })
                        if objetivos.dice(id, espera).is_none() =>
                    {
                        mudos.insert(format!("{n} {id}"));
                    }
                    Some(Paso::Releer(r)) if objetivos.dice(&r.id, 0).is_none() => {
                        mudos.insert(format!("{n} {}", r.id));
                    }
                    None => {
                        sin_nada.insert(format!("{n} s{semilla} sem{}", p.instante().semana));
                    }
                    _ => {}
                }
            }
        }
    }
    assert!(
        mudos.is_empty() && sin_nada.is_empty(),
        "{mudos:#?} {sin_nada:#?}"
    );
}
