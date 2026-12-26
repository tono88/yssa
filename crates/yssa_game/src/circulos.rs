//! El hilo entero del juego: de un círculo al siguiente y hasta un final.
//!
//! Cada círculo tiene su guion (`assets/guion/circulo_<n>.ron`). Cuando el
//! narrador abre el siguiente, la partida pasa a él con todo lo que lleva:
//! el cuaderno, los saberes, los vínculos y lo hecho. Cuando la historia
//! llega a uno de sus finales, se lee a pantalla limpia y se ofrece otro
//! ciclo.

use bevy::prelude::*;
use yssa_core::guion::{self, Guion, Mundo};
use yssa_core::partida::Partida;

use crate::cinematicas::Cuando;
use crate::portada::Portada;
use crate::valle::{Bitacora, Dialogo, Juego, Paneles, Vista};

/// Los guiones van dentro del ejecutable, como el mapa.
const GUIONES: [&str; 7] = [
    include_str!("../../../assets/guion/circulo_0.ron"),
    include_str!("../../../assets/guion/circulo_1.ron"),
    include_str!("../../../assets/guion/circulo_2.ron"),
    include_str!("../../../assets/guion/circulo_3.ron"),
    include_str!("../../../assets/guion/circulo_4.ron"),
    include_str!("../../../assets/guion/circulo_5.ron"),
    include_str!("../../../assets/guion/circulo_6.ron"),
];

/// El último círculo: el regreso.
pub(crate) const ULTIMO: u8 = GUIONES.len() as u8 - 1;

/// Los finales del guion, con el nombre que se lee al llegar. Ninguno es
/// una derrota.
const FINALES: [(&str, &str); 7] = [
    ("final_cuatro_nudos", "Cuatro nudos"),
    ("final_un_semestre", "Un semestre"),
    ("final_sobre_nosotros", "Sobre nosotros"),
    ("final_veinte_minutos", "Veinte minutos"),
    ("final_veinte_minutos_tardio", "Veinte minutos"),
    ("final_el_silencio_de_las_cosas", "El silencio de las cosas"),
    ("final_sin_pulsos", "El silencio de las cosas"),
];

fn leer(circulo: u8) -> Guion {
    let n = circulo.min(ULTIMO) as usize;
    guion::leer(GUIONES[n]).unwrap_or_else(|e| panic!("assets/guion/circulo_{n}.ron: {e}"))
}

/// El guion de un círculo tal como lo lleva quien llegó a él con este
/// mundo: con las fichas de los círculos de antes que ya tiene.
pub(crate) fn guion_de(circulo: u8, mundo: &Mundo) -> Guion {
    let mut g = leer(0);
    for n in 1..=circulo.min(ULTIMO) {
        let mut siguiente = leer(n);
        siguiente.heredar(&g, mundo);
        g = siguiente;
    }
    g
}

/// En los círculos de la cápsula el calendario del Valle no corre con el
/// reloj de quien está dentro: lo que pasa abajo lo cuenta cada acción.
pub(crate) fn dentro_de_la_capsula(partida: &Partida) -> bool {
    (3..=5).contains(&partida.guion.circulo)
}

/// El final al que llegó la historia, si llegó a alguno.
pub(crate) fn final_alcanzado(mundo: &Mundo) -> Option<&'static str> {
    FINALES
        .iter()
        .find(|(marca, _)| mundo.hechos.contains(*marca))
        .map(|(_, nombre)| *nombre)
}

/// La portada de un círculo que empieza: para qué se está en él y con qué
/// se juega, antes de dar el primer paso.
pub(crate) fn portada(g: &Guion) -> String {
    let mut s = format!("{}\n\n{}\n\n", g.titulo, g.pregunta);
    if let Some(m) = crate::objetivo::objetivos().meta(g.circulo) {
        s += &format!(
            "{}\n\nTu meta: {}.\n{}\n\n",
            m.porque,
            en_minuscula(&m.meta),
            m.como
        );
    }
    if g.circulo > 0 {
        s += "Lo que llevas en el cuaderno viene contigo.\n\n";
    }
    s + "Enter  seguir"
}

/// La primera letra, en minúscula: para seguir una frase.
fn en_minuscula(texto: &str) -> String {
    let mut letras = texto.chars();
    letras
        .next()
        .map(|c| c.to_lowercase().chain(letras).collect())
        .unwrap_or_default()
}

/// Lo que se lee al llegar a un final.
fn pagina_del_final(nombre: &str, p: &Partida, se_puede_volver: bool) -> String {
    let fichas = p.mundo.fichas.len();
    let atadas = p.mundo.ataduras.len();
    let mut s = format!("Final\n«{nombre}»\n");
    // Al final del libro no se ha quedado nada a medias.
    if p.guion.circulo < ULTIMO {
        s += "\nNo es una derrota. Es hasta donde llegó esta vez.\n";
    }
    s += &match (fichas, atadas) {
        (0, _) => String::new(),
        (_, 0) => "\nEl cuaderno se queda con todo lo que anotaste.\n".to_string(),
        _ => "\nEl cuaderno se queda con todo lo que anotaste y con lo que ataste.\n".to_string(),
    };
    s += "\n¿Y si fuéramos árboles?\n\nEnter  otro ciclo";
    if se_puede_volver {
        s += VOLVER;
    }
    s
}

/// La otra salida de un final temprano, junto a la de empezar otro ciclo.
const VOLVER: &str = "     R  volver al momento de decidir";

/// La portada del ciclo que empieza después de un final.
const OTRO_CICLO: &str = "Otro ciclo\n\n«Vuelve todo. Pero no tú.»\n\nEl Valle empieza de nuevo, un lunes, en casa.\n\nEnter  seguir";

/// En qué punto del cierre está la partida.
#[derive(Resource, Default)]
pub(crate) struct Trama {
    /// El final ya está en pantalla: al cerrarlo empieza otro ciclo.
    en_el_final: bool,
    /// La partida tal como estaba antes de lo último que pasó en la
    /// cápsula: si eso fue un final temprano, se puede volver a ella.
    antes: Option<Box<Partida>>,
    /// Lo que hay que hacer con el narrador en el mapa tras un cambio.
    pub(crate) colocar: Option<Colocar>,
}

/// Dónde debe aparecer el narrador cuando empieza un círculo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Colocar {
    /// En su casa del Valle, como el primer día.
    EnCasa,
    /// Dentro de la cápsula, arriba, en la meseta.
    EnLaCapsula,
}

/// El mundo de quien pide empezar en un círculo para probarlo: lo abierto
/// hasta ahí, los saberes del Valle y, de la cápsula en adelante, ya dentro.
pub(crate) fn mundo_de_prueba(circulo: u8) -> Mundo {
    let mut mundo = Mundo::default();
    let circulo = circulo.min(ULTIMO);
    mundo.circulo_abierto = circulo;
    if circulo >= 1 {
        for saber in [
            "rutas_y_cuerdas",
            "madera_y_espera",
            "lampara",
            "leer_legajos",
        ] {
            mundo.habilidades.insert(saber.into());
        }
    }
    if circulo >= 3 {
        for hecho in ["firma_de_mara", "tres_condiciones", "entro_en_la_capsula"] {
            mundo.hechos.insert(hecho.into());
        }
    }
    mundo
}

/// Un mundo recién empezado que recuerda cuántos ciclos lleva.
fn mundo_de_otro_ciclo(anterior: &Mundo) -> Mundo {
    let mut mundo = Mundo::default();
    let ciclos = anterior.claves.get("ciclos").copied().unwrap_or(0) + 1;
    mundo.claves.insert("ciclos".into(), ciclos);
    mundo
}

/// Si a la partida le ha pasado algo desde que se apartó la copia.
fn paso_algo(antes: &Partida, ahora: &Partida) -> bool {
    let cuanto = |p: &Partida| {
        let m = &p.mundo;
        (
            p.guion.circulo,
            m.hechos.len(),
            m.fichas.len(),
            m.ataduras.len(),
            m.releidas.len(),
        )
    };
    cuanto(antes) != cuanto(ahora) || !aprendio_lo_mismo(antes, ahora)
}

/// Si las dos partidas saben lo mismo de la matriz de luces (las palabras,
/// los ejemplos vistos y lo apuntado) y las reconoce lo mismo de la inercia:
/// no son hechos ni fichas y también cuestan días.
fn aprendio_lo_mismo(una: &Partida, otra: &Partida) -> bool {
    let de_lo_aprendido = |p: &'_ Partida| {
        p.mundo
            .claves
            .iter()
            .filter(|(k, _)| k.starts_with("mat_") || k.starts_with("in_"))
            .count()
    };
    de_lo_aprendido(una) == de_lo_aprendido(otra)
        && otra
            .mundo
            .claves
            .iter()
            .filter(|(k, _)| k.starts_with("mat_") || k.starts_with("in_"))
            .all(|(k, v)| una.mundo.claves.get(k) == Some(v))
}

/// Aparta una copia de la partida mientras aún se puede acabar antes de
/// tiempo: en la cápsula cerrada, desde el círculo 2 hasta que se vuelve.
fn apartar_lo_de_antes(juego: Res<Juego>, paneles: Res<Paneles>, mut trama: ResMut<Trama>) {
    let p = &juego.partida;
    if trama.en_el_final || paneles.a_pantalla_limpia() || final_alcanzado(&p.mundo).is_some() {
        return;
    }
    if !crate::hojas::encerrado(p) {
        if trama.antes.is_some() {
            trama.antes = None;
        }
        return;
    }
    if trama.antes.as_ref().is_none_or(|a| paso_algo(a, p)) {
        trama.antes = Some(Box::new(p.clone()));
    }
}

fn seguir_la_trama(
    pulsadas: Res<crate::teclas::Pulsadas>,
    vista: Res<Vista>,
    mut dialogo: ResMut<Dialogo>,
    perfil: Res<crate::grieta::Perfil>,
    mut trama: ResMut<Trama>,
    mut juego: ResMut<Juego>,
    mut paneles: ResMut<Paneles>,
    mut bitacora: ResMut<Bitacora>,
    mut cine: ResMut<Portada>,
) {
    // Quien pasa el final de largo a fuerza de Enter aún puede volver
    // mientras lee la portada del otro ciclo.
    let recien_empezado = trama
        .antes
        .as_ref()
        .is_some_and(|a| a.guion.circulo > juego.partida.guion.circulo);
    if (trama.en_el_final || recien_empezado)
        && paneles.a_pantalla_limpia()
        && pulsadas.una(KeyCode::KeyR)
        && let Some(antes) = trama.antes.take()
    {
        // De vuelta a justo antes de decidir, con la decisión por tomar.
        juego.partida = *antes;
        juego.partida.mundo.quieto_segundos = 0.0;
        if recien_empezado {
            // Lo que ya decía el ciclo nuevo no se llega a oír.
            dialogo.callar();
            trama.colocar = Some(Colocar::EnLaCapsula);
        }
        trama.en_el_final = false;
        paneles.pasar_pagina();
        return;
    }
    if *vista != Vista::Valle || perfil.ocupado() || paneles.a_pantalla_limpia() {
        return;
    }
    if trama.en_el_final {
        // Se leyó el final: todo vuelve a empezar.
        trama.en_el_final = false;
        let mundo = mundo_de_otro_ciclo(&juego.partida.mundo);
        juego.partida = Partida::nueva(guion_de(0, &mundo), mundo, 7);
        crate::objetivo::dar_por_vista(&mut juego.partida);
        trama.colocar = Some(Colocar::EnCasa);
        bitacora.retomar(Vec::new());
        let volver = trama.antes.as_ref().map_or("", |_| VOLVER);
        paneles.leer_a_pantalla_limpia(format!("{OTRO_CICLO}{volver}"));
        return;
    }
    // Las últimas líneas se leen antes de pasar página.
    if !dialogo.vacio() {
        return;
    }
    if let Some(nombre) = final_alcanzado(&juego.partida.mundo) {
        // El final del libro se ve antes de leerse.
        if juego.partida.guion.circulo == ULTIMO && !cine.ya_tapa(Cuando::AlFinal) {
            return;
        }
        trama.en_el_final = true;
        let se_puede_volver = trama.antes.is_some();
        paneles.leer_a_pantalla_limpia(pagina_del_final(nombre, &juego.partida, se_puede_volver));
        return;
    }
    let p = &juego.partida;
    if p.abrio_el_siguiente() && p.guion.circulo < ULTIMO {
        let siguiente = p.guion.circulo + 1;
        // El cambio ocurre debajo del vapor de su cinemática.
        if !cine.ya_tapa(Cuando::AlPasarA(siguiente)) {
            return;
        }
        let mut nueva = p.clone().pasar_a(leer(siguiente));
        crate::objetivo::dar_por_vista(&mut nueva);
        paneles.leer_a_pantalla_limpia(portada(&nueva.guion));
        juego.partida = nueva;
        trama.colocar = match siguiente {
            1 | 2 => Some(Colocar::EnCasa),
            // La cápsula vuelve a la meseta, y de ella se sale.
            _ => Some(Colocar::EnLaCapsula),
        };
    }
}

pub struct CirculosPlugin;

impl Plugin for CirculosPlugin {
    fn build(&self, app: &mut App) {
        // Quien pide el último círculo para probarlo empieza donde empieza:
        // en la cápsula, recién vuelta; salvo que pida además un sitio.
        let pedido: Option<u8> = crate::valle::parametro("circulo")
            .filter(|_| crate::valle::inicio_pedido().is_none())
            .and_then(|c| c.parse().ok());
        app.insert_resource(Trama {
            en_el_final: false,
            antes: None,
            colocar: pedido
                .filter(|c| *c >= ULTIMO)
                .map(|_| Colocar::EnLaCapsula),
        })
        .add_systems(Update, (apartar_lo_de_antes, seguir_la_trama).chain());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cada_circulo_tiene_su_guion_y_hereda_el_cuaderno() {
        let mut mundo = Mundo::default();
        let primero = guion_de(0, &mundo);
        assert_eq!(primero.circulo, 0);
        // Con una ficha del primer círculo en el cuaderno, el segundo la trae.
        let ficha = primero.fichas[0].id.clone();
        mundo.fichas.insert(ficha.clone());
        for n in 1..=ULTIMO {
            let g = guion_de(n, &mundo);
            assert_eq!(g.circulo, n);
            assert!(g.fichas.iter().any(|f| f.id == ficha), "círculo {n}");
            assert!(!g.titulo.is_empty() && !g.pregunta.is_empty());
        }
        // Las que no se ganaron no viajan.
        let otra = &primero.fichas[1].id;
        assert!(guion_de(1, &mundo).fichas.iter().all(|f| &f.id != otra));
    }

    /// El juego con lo justo para seguir la trama, en el círculo dado.
    fn juego_en(circulo: u8) -> App {
        let mundo = mundo_de_prueba(circulo);
        let mut app = App::new();
        app.insert_resource(Vista::Valle)
            .insert_resource(Dialogo::default())
            .insert_resource(crate::grieta::Perfil::nuevo())
            .insert_resource(Trama::default())
            .insert_resource(Paneles::default())
            .insert_resource(Bitacora::default())
            .insert_resource(Juego {
                partida: Partida::nueva(guion_de(circulo, &mundo), mundo, 7),
            })
            .init_resource::<crate::teclas::Pulsadas>()
            .init_resource::<Portada>()
            .add_systems(Update, (apartar_lo_de_antes, seguir_la_trama).chain());
        app
    }

    fn pagina(app: &mut App) -> Option<String> {
        app.world_mut().resource_mut::<Paneles>().pasar_pagina()
    }

    #[test]
    fn al_abrirse_el_siguiente_se_pasa_a_el_con_el_cuaderno() {
        let mut app = juego_en(0);
        app.update();
        assert!(pagina(&mut app).is_none(), "sin abrir nada no pasa nada");
        let ficha = {
            let mut juego = app.world_mut().resource_mut::<Juego>();
            let ficha = juego.partida.guion.fichas[0].id.clone();
            juego.partida.mundo.fichas.insert(ficha.clone());
            juego.partida.mundo.circulo_abierto = 1;
            ficha
        };
        // Con algo por decir todavía, espera a que se lea.
        app.world_mut()
            .resource_mut::<Dialogo>()
            .cola
            .push(("Edda".into(), "Ven.".into()));
        app.update();
        assert_eq!(app.world().resource::<Juego>().partida.guion.circulo, 0);
        app.world_mut().resource_mut::<Dialogo>().callar();
        app.update();
        let juego = app.world().resource::<Juego>();
        assert_eq!(juego.partida.guion.circulo, 1);
        assert!(juego.partida.mundo.fichas.contains(&ficha));
        assert!(juego.partida.guion.fichas.iter().any(|f| f.id == ficha));
        let titulo = juego.partida.guion.titulo.clone();
        assert_eq!(
            app.world().resource::<Trama>().colocar,
            Some(Colocar::EnCasa)
        );
        let portada = pagina(&mut app).expect("la portada del círculo");
        assert!(portada.starts_with(&titulo), "{portada}");
        // Y no vuelve a pasar de círculo él solo.
        app.update();
        assert_eq!(app.world().resource::<Juego>().partida.guion.circulo, 1);
        assert!(pagina(&mut app).is_none());
    }

    #[test]
    fn de_la_capsula_en_adelante_se_empieza_dentro_de_ella() {
        for circulo in 2..ULTIMO {
            let mut app = juego_en(circulo);
            app.world_mut()
                .resource_mut::<Juego>()
                .partida
                .mundo
                .circulo_abierto = circulo + 1;
            app.update();
            assert_eq!(
                app.world().resource::<Juego>().partida.guion.circulo,
                circulo + 1
            );
            assert_eq!(
                app.world().resource::<Trama>().colocar,
                Some(Colocar::EnLaCapsula),
                "círculo {circulo}"
            );
        }
    }

    #[test]
    fn un_final_se_lee_y_despues_empieza_otro_ciclo() {
        let mut app = juego_en(ULTIMO);
        {
            let mut juego = app.world_mut().resource_mut::<Juego>();
            juego
                .partida
                .mundo
                .hechos
                .insert("final_el_silencio_de_las_cosas".into());
        }
        app.update();
        let final_ = pagina(&mut app).expect("la página del final");
        assert!(final_.contains("El silencio de las cosas"), "{final_}");
        // Mientras se lee no pasa nada más; al cerrarla, otro ciclo.
        app.update();
        let otro = pagina(&mut app).expect("la portada del otro ciclo");
        assert!(otro.starts_with("Otro ciclo"), "{otro}");
        let juego = app.world().resource::<Juego>();
        assert_eq!(juego.partida.guion.circulo, 0);
        assert_eq!(juego.partida.mundo.circulo_abierto, 0);
        assert!(juego.partida.mundo.hechos.is_empty());
        assert_eq!(juego.partida.mundo.claves.get("ciclos"), Some(&1));
        assert_eq!(
            app.world().resource::<Trama>().colocar,
            Some(Colocar::EnCasa)
        );
        app.update();
        assert!(
            pagina(&mut app).is_none(),
            "el ciclo nuevo no se cierra solo"
        );
    }

    /// Los finales tempranos dejan volver a justo antes de tomarlos, sin
    /// perder la partida; el del libro, no.
    #[test]
    fn de_un_final_temprano_se_puede_volver_a_decidir() {
        for (circulo, accion) in [
            (3, "volvio_en_el_proximo_paquete"),
            (4, "propuesta_estudiar_primero"),
            (4, "volvio_a_los_veinte_minutos"),
            (5, "volvio_antes_del_limite"),
        ] {
            let mut app = juego_en(circulo);
            app.world_mut()
                .resource_mut::<Juego>()
                .partida
                .mover_a(Some("capsula"));
            let hechos = |app: &App| app.world().resource::<Juego>().partida.mundo.hechos.clone();
            app.update();
            pagina(&mut app);
            let antes = hechos(&app);
            // Lo último que se aprende en la matriz, sin ningún hecho nuevo:
            // la palabra confirmada y lo que se corrige en lo apuntado.
            for (clave, valor) in [("mat_nota_no", 1), ("mat_nota_no", 2), ("mat_fijo_no", 1)] {
                app.world_mut()
                    .resource_mut::<Juego>()
                    .partida
                    .mundo
                    .claves
                    .insert(clave.into(), valor);
                app.update();
            }
            let aprendido = |app: &App| {
                let claves = &app.world().resource::<Juego>().partida.mundo.claves;
                (
                    claves.get("mat_fijo_no").copied(),
                    claves.get("mat_nota_no").copied(),
                )
            };
            app.world_mut()
                .resource_mut::<Juego>()
                .partida
                .hacer(accion);
            app.update();
            let texto = pagina(&mut app).unwrap_or_else(|| panic!("{accion}: sin final"));
            assert!(texto.contains("R  volver"), "{texto}");
            app.world_mut()
                .resource_mut::<Paneles>()
                .leer_a_pantalla_limpia(texto);
            app.world_mut()
                .resource_mut::<crate::teclas::Pulsadas>()
                .pulsar(KeyCode::KeyR);
            app.update();
            assert_eq!(hechos(&app), antes, "{accion}");
            assert_eq!(aprendido(&app), (Some(1), Some(2)), "{accion}");
            // Y también desde la portada del otro ciclo, si se pasó de largo.
            app.world_mut()
                .resource_mut::<crate::teclas::Pulsadas>()
                .vaciar();
            app.update();
            app.world_mut()
                .resource_mut::<Juego>()
                .partida
                .hacer(accion);
            app.update();
            pagina(&mut app).expect("el final");
            app.update();
            assert_eq!(app.world().resource::<Juego>().partida.guion.circulo, 0);
            app.world_mut()
                .resource_mut::<crate::teclas::Pulsadas>()
                .pulsar(KeyCode::KeyR);
            app.update();
            assert_eq!(hechos(&app), antes, "{accion}");
            assert_eq!(aprendido(&app), (Some(1), Some(2)), "{accion}");
            assert!(!app.world().resource::<Paneles>().a_pantalla_limpia());
            assert_eq!(
                app.world().resource::<Juego>().partida.guion.circulo,
                circulo
            );
        }
    }

    #[test]
    fn los_finales_del_guion_se_reconocen() {
        // Todo final que marca el guion está en la lista, y al revés.
        let mut marcados: Vec<String> = Vec::new();
        for texto in GUIONES {
            let mut resto = texto;
            while let Some(i) = resto.find("Marcar(\"final_") {
                let desde = &resto[i + 8..];
                let fin = desde.find('"').unwrap();
                marcados.push(desde[..fin].to_string());
                resto = &desde[fin..];
            }
        }
        marcados.sort();
        marcados.dedup();
        let mut conocidos: Vec<String> = FINALES.iter().map(|(m, _)| m.to_string()).collect();
        conocidos.sort();
        assert_eq!(marcados, conocidos);
        let mut mundo = Mundo::default();
        assert_eq!(final_alcanzado(&mundo), None);
        mundo.hechos.insert("final_cuatro_nudos".into());
        assert_eq!(final_alcanzado(&mundo), Some("Cuatro nudos"));
    }

    #[test]
    fn otro_ciclo_empieza_de_cero_y_lleva_la_cuenta() {
        let mut mundo = Mundo::default();
        mundo.fichas.insert("algo".into());
        mundo.circulo_abierto = 6;
        let nuevo = mundo_de_otro_ciclo(&mundo);
        assert!(nuevo.fichas.is_empty());
        assert_eq!(nuevo.circulo_abierto, 0);
        assert_eq!(nuevo.claves.get("ciclos"), Some(&1));
        assert_eq!(mundo_de_otro_ciclo(&nuevo).claves.get("ciclos"), Some(&2));
    }

    #[test]
    fn las_portadas_no_llevan_cifras_de_tiempo() {
        let mundo = Mundo::default();
        for n in 0..=ULTIMO {
            let texto = portada(&guion_de(n, &mundo));
            assert!(texto.ends_with("Enter  seguir"));
        }
        assert!(dentro_de_la_capsula(&Partida::nueva(
            guion_de(4, &mundo),
            Mundo::default(),
            7
        )));
        assert!(!dentro_de_la_capsula(&Partida::nueva(
            guion_de(6, &mundo),
            Mundo::default(),
            7
        )));
    }
}
