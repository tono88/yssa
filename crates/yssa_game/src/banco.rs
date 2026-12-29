//! El banco de medir del laboratorio: el círculo de los relojes jugado como
//! juego de laboratorio.
//!
//! Las reglas están en `yssa_core::laboratorio`. Aquí el banco se abre con
//! la tecla de hacer, delante de él, como una hoja más del cuaderno (la de
//! las medidas): a la izquierda, los dos relojes gemelos y la regla de la
//! diferencia; a la derecha, lo que se puede hacer y lo ya medido. Mientras
//! está abierto el Valle sigue corriendo: los relojes andan.

use std::sync::LazyLock;

use bevy::prelude::*;
use yssa_core::clima::minutos_de;
use yssa_core::laboratorio::{Accion, Eleccion, HUECO_DEL_DIBUJO, Laboratorio};
use yssa_core::partida::Partida;

use crate::interfaz::Piezas;
use crate::valle::{Bitacora, Cuaderno, Dialogo, Juego, MapaDelValle, Paneles};

const LABORATORIO_RON: &str = include_str!("../../../assets/progresion/laboratorio.ron");

/// La hoja del banco: va detrás de las del cuaderno y no se llega a ella
/// pasando hojas, solo poniéndose al banco.
pub(crate) const HOJA: usize = crate::vida::HOJAS.len();

static LABORATORIO: LazyLock<Laboratorio> =
    LazyLock::new(|| Laboratorio::leer(LABORATORIO_RON).expect("laboratorio.ron debe cargar"));

pub(crate) fn laboratorio() -> &'static Laboratorio {
    &LABORATORIO
}

/// Lo que el banco recuerda de un momento a otro y no hace falta guardar.
#[derive(Resource, Default)]
pub struct Banco {
    eleccion: Eleccion,
    /// Lo último que pasó, para leerlo en la propia hoja.
    aviso: String,
    /// Si la hoja ya estaba abierta en el cuadro anterior.
    abierto: bool,
    /// La cuerda de la que ya se acordó el narrador lejos del banco.
    cuerda_avisada: i32,
}

/// Si se está delante del banco y ya se puede usar.
pub(crate) fn a_mano(partida: &Partida) -> bool {
    laboratorio().a_mano(partida)
}

/// Si esa acción del guion se hace en el banco y no con la tecla de mirar.
pub(crate) fn es_del_banco(accion: &str) -> bool {
    laboratorio().es_del_banco(accion)
}

/// Cuántas cosas se pueden hacer ahora en el banco.
pub(crate) fn cuantas(partida: &Partida) -> usize {
    laboratorio().acciones(partida).len()
}

/// Las dos páginas del banco. Lo último que pasó se lee a la derecha, en
/// el sitio de lo ya medido, hasta que se mueve el cursor.
pub(crate) fn paginas(partida: &Partida, paneles: &Paneles, banco: &Banco) -> (String, String) {
    let (izquierda, derecha) = laboratorio().hoja(partida, banco.eleccion, paneles.cursor());
    if banco.aviso.is_empty() {
        return (izquierda, derecha);
    }
    let que_hacer = derecha.split("\n\nLo medido").next().unwrap_or_default();
    (izquierda, format!("{que_hacer}\n\n{}", banco.aviso))
}

/// Con el banco abierto, F hace lo que señala el cursor.
#[allow(clippy::too_many_arguments)]
fn hacer_en_el_banco(
    pulsadas: Res<crate::teclas::Pulsadas>,
    mapa: Res<MapaDelValle>,
    mut juego: ResMut<Juego>,
    mut bitacora: ResMut<Bitacora>,
    mut dialogo: ResMut<Dialogo>,
    mut paneles: ResMut<Paneles>,
    mut banco: ResMut<Banco>,
    mut espera: ResMut<crate::esperar::Espera>,
) {
    let abierto = paneles.cuaderno && paneles.hoja() == HOJA;
    // La pulsación que abre el banco no hace además lo primero de la lista.
    let recien_abierto = abierto && !banco.abierto;
    if banco.abierto != abierto {
        banco.abierto = abierto;
        banco.aviso.clear();
    }
    if !abierto || recien_abierto {
        return;
    }
    let lab = laboratorio();
    // El banco no se lleva puesto: lejos de él, la hoja se cierra.
    if !lab.a_mano(&juego.partida) {
        paneles.cuaderno = false;
        return;
    }
    if pulsadas.alguna(&[
        KeyCode::KeyW,
        KeyCode::KeyS,
        KeyCode::ArrowUp,
        KeyCode::ArrowDown,
    ]) {
        banco.aviso.clear();
    }
    if !dialogo.vacio() || !pulsadas.una(crate::valle::TECLA_DE_HACER) {
        return;
    }
    let acciones = lab.acciones(&juego.partida);
    let Some(accion) = acciones
        .get(paneles.cursor().min(acciones.len().saturating_sub(1)))
        .copied()
    else {
        return;
    };
    if accion == Accion::Velar {
        // El tiempo corre a la vista, con el cuaderno cerrado.
        let con_cuerda = lab
            .marcha(&juego.partida)
            .is_some_and(|m| m.cuerda.is_some());
        match lab.velar_hasta(&juego.partida) {
            Some(fin) => {
                espera.velar(
                    fin,
                    juego.partida.eventos_abiertos().count(),
                    if con_cuerda {
                        "Es la hora de la cuerda."
                    } else {
                        "Ya cumplió otro día."
                    },
                );
                paneles.cuaderno = false;
            }
            None => banco.aviso = "Ya es la hora: toca darle cuerda.".into(),
        }
        return;
    }
    if accion == Accion::Seguir {
        if let Some(fin) = lab.seguir_hasta(&juego.partida) {
            espera.volver_cada_dia(
                fin,
                juego.partida.eventos_abiertos().count(),
                "La diferencia ya pasa de lo que el reloj se va solo.",
            );
            paneles.cuaderno = false;
        }
        return;
    }
    let hecho = lab.hacer(accion, &mut juego.partida, &mut banco.eleccion);
    for nota in hecho.notas {
        bitacora.anotar(nota);
    }
    crate::valle::contar(
        &juego.partida,
        &mapa.0,
        hecho.sucesos,
        &mut bitacora,
        &mut dialogo,
        Some(&mut paneles),
    );
    if matches!(accion, Accion::Cerrar | Accion::Sacar) {
        paneles.poner_cursor(0);
    }
    if dialogo.vacio() {
        banco.aviso = hecho.texto;
    } else {
        // El guion contesta: se lee fuera del cuaderno, y antes lo medido.
        if !hecho.texto.is_empty() {
            dialogo.cola.insert(0, (String::new(), hecho.texto));
        }
        paneles.cuaderno = false;
    }
}

/// Mientras se vuelve cada día al banco, la cuerda se da a su hora.
fn dar_la_cuerda_de_cada_dia(espera: Res<crate::esperar::Espera>, mut juego: ResMut<Juego>) {
    if espera.volviendo_cada_dia() {
        laboratorio().cuerda_de_cada_dia(&mut juego.partida);
    }
}

/// Lejos del banco, el narrador se acuerda del reloj cuando le va quedando
/// poca cuerda, y sabe cuándo ya se habrá parado.
fn acordarse_del_reloj(
    juego: Res<Juego>,
    mut banco: ResMut<Banco>,
    mut bitacora: ResMut<Bitacora>,
) {
    let lab = laboratorio();
    let partida = &juego.partida;
    let Some(m) = lab.marcha(partida) else {
        return;
    };
    let Some(queda) = m.cuerda else {
        return;
    };
    let cuerda = partida.mundo.claves.get("lab_cuerda").copied().unwrap_or(0);
    if m.parado {
        if banco.cuerda_avisada != -cuerda - 1 {
            banco.cuerda_avisada = -cuerda - 1;
            bitacora.anotar("A estas horas, el reloj del recinto ya se habrá parado.".into());
        }
    } else if queda < 6 * 60 && !lab.a_mano(partida) && banco.cuerda_avisada != cuerda + 1 {
        banco.cuerda_avisada = cuerda + 1;
        bitacora.anotar("Al reloj del recinto le queda poca cuerda.".into());
    }
}

// --- el dibujo ---------------------------------------------------------------

/// Todo lo dibujado del banco, sobre la página izquierda del cuaderno.
#[derive(Component)]
struct DibujoDelBanco;
/// El reloj de dentro, con su recinto: no se ve con el recinto vacío.
#[derive(Component)]
struct RelojDeDentro;
/// Una aguja: de qué reloj es y si es la de los minutos.
#[derive(Component)]
struct Aguja {
    dentro: bool,
    minutero: bool,
}
/// En la regla, lo que la pieza se va ella sola.
#[derive(Component)]
struct FranjaDeLoSuyo;
/// Y la raya de la diferencia.
#[derive(Component)]
struct RayaDeLaDiferencia;

const ESFERA_PX: f32 = 120.0;
const RECINTO_PX: f32 = 150.0;
const REGLA_PX: f32 = 370.0;
/// La regla entera mide esto de veces lo que la pieza se va sola.
const REGLA_DE_MAS: f32 = 1.6;

fn tinta() -> Color {
    Color::srgb(0.30, 0.20, 0.15)
}

/// Pone el dibujo sobre el cuaderno, la primera vez que hay cuaderno.
fn montar_el_dibujo(
    mut commands: Commands,
    assets: Res<AssetServer>,
    piezas: Res<Piezas>,
    cuaderno: Query<Entity, With<Cuaderno>>,
    ya: Query<(), With<DibujoDelBanco>>,
) {
    let Ok(cuaderno) = cuaderno.single() else {
        return;
    };
    if !ya.is_empty() {
        return;
    }
    let pieza = piezas.pieza("cuaderno_doble");
    let q = crate::valle::CUADERNO_PX / pieza.tam.0 as f32;
    let paso = pieza.medidas["renglon_paso"] * q;
    let (x, _, ancho, _) = pieza.areas["fichas"];
    // Debajo del título, en el hueco que la hoja deja en blanco.
    let arriba = pieza.medidas["renglon_y0"] * q + paso * 0.3;
    let alto = paso * HUECO_DEL_DIBUJO as f32;
    let reloj = |c: &mut ChildSpawnerCommands, izquierda: f32, dentro: bool| {
        let mut esfera = c.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(izquierda),
                top: Val::Px((RECINTO_PX - ESFERA_PX) / 2.0 + 4.0),
                width: Val::Px(ESFERA_PX),
                height: Val::Px(ESFERA_PX),
                ..default()
            },
            ImageNode::new(assets.load("arte/valle/piezas/esfera.png")),
        ));
        if dentro {
            esfera.insert(RelojDeDentro);
        }
        esfera.with_children(|agujas| {
            for (minutero, largo, grueso) in [(false, 30.0, 5.0), (true, 46.0, 3.0)] {
                agujas
                    .spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(0.0),
                            top: Val::Px(0.0),
                            width: Val::Px(ESFERA_PX),
                            height: Val::Px(ESFERA_PX),
                            ..default()
                        },
                        UiTransform::IDENTITY,
                        Aguja { dentro, minutero },
                    ))
                    .with_child((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px((ESFERA_PX - grueso) / 2.0),
                            top: Val::Px(ESFERA_PX / 2.0 - largo),
                            width: Val::Px(grueso),
                            height: Val::Px(largo),
                            border_radius: BorderRadius::MAX,
                            ..default()
                        },
                        BackgroundColor(tinta()),
                    ));
            }
        });
    };
    let dibujo = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(x as f32 * q),
                top: Val::Px(arriba),
                width: Val::Px(ancho as f32 * q),
                height: Val::Px(alto),
                ..default()
            },
            Visibility::Hidden,
            DibujoDelBanco,
        ))
        .with_children(|c| {
            // El recinto, con su ventana; detrás se ve el reloj de dentro.
            reloj(c, 20.0 + (RECINTO_PX - ESFERA_PX) / 2.0, true);
            c.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(20.0),
                    top: Val::Px(4.0),
                    width: Val::Px(RECINTO_PX),
                    height: Val::Px(RECINTO_PX),
                    ..default()
                },
                ImageNode::new(assets.load("arte/valle/piezas/recinto.png")),
            ));
            // Fuera, a la vista, su gemelo.
            reloj(c, 245.0, false);
            // La regla de la diferencia: la línea, lo que la pieza se va
            // sola y la raya de cuánto atrasa lo de dentro.
            let regla_y = RECINTO_PX + 26.0;
            c.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(20.0),
                    top: Val::Px(regla_y - 7.0),
                    width: Val::Px(0.0),
                    height: Val::Px(14.0),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.80, 0.62, 0.30, 0.45)),
                FranjaDeLoSuyo,
            ));
            c.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(20.0),
                    top: Val::Px(regla_y - 1.0),
                    width: Val::Px(REGLA_PX),
                    height: Val::Px(2.0),
                    ..default()
                },
                BackgroundColor(tinta()),
            ));
            // El cero: los dos relojes iguales.
            c.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(19.0),
                    top: Val::Px(regla_y - 9.0),
                    width: Val::Px(2.0),
                    height: Val::Px(18.0),
                    ..default()
                },
                BackgroundColor(tinta()),
            ));
            c.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(20.0),
                    top: Val::Px(regla_y - 13.0),
                    width: Val::Px(5.0),
                    height: Val::Px(26.0),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(Color::srgb(0.62, 0.22, 0.16)),
                RayaDeLaDiferencia,
            ));
        })
        .id();
    commands.entity(cuaderno).add_child(dibujo);
}

/// Dónde cae la raya de la diferencia en la regla, de 0 a 1.
fn sitio_en_la_regla(atraso: u32, se_va_solo: u32) -> f32 {
    (atraso as f32 / (se_va_solo.max(1) as f32 * REGLA_DE_MAS)).clamp(0.0, 1.0)
}

/// Los ángulos de la aguja de las horas y del minutero a un minuto dado,
/// con los segundos que ese reloj lleva de atraso.
fn agujas_a(minuto_del_circulo: u64, atraso: u32) -> (f32, f32) {
    let segundos = (minuto_del_circulo * 60).saturating_sub(atraso as u64) as f64;
    let vueltas = |cada: f64| ((segundos / cada).fract() * std::f64::consts::TAU) as f32;
    (vueltas(12.0 * 3600.0), vueltas(3600.0))
}

#[allow(clippy::type_complexity)]
fn pintar_el_dibujo(
    juego: Res<Juego>,
    paneles: Res<Paneles>,
    mut dibujo: Query<&mut Visibility, With<DibujoDelBanco>>,
    mut de_dentro: Query<&mut Visibility, (With<RelojDeDentro>, Without<DibujoDelBanco>)>,
    mut agujas: Query<(&mut UiTransform, &Aguja)>,
    mut regla: ParamSet<(
        Query<&mut Node, With<FranjaDeLoSuyo>>,
        Query<&mut Node, With<RayaDeLaDiferencia>>,
    )>,
) {
    let Ok(mut visible) = dibujo.single_mut() else {
        return;
    };
    let abierto = paneles.cuaderno && paneles.hoja() == HOJA;
    visible.set_if_neq(if abierto {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
    if !abierto {
        return;
    }
    let partida = &juego.partida;
    let marcha = laboratorio().marcha(partida);
    for mut v in &mut de_dentro {
        v.set_if_neq(if marcha.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    let ahora = minutos_de(partida.instante());
    // El de dentro, si se paró, se quedó en la hora en que se paró.
    let (hora_de_dentro, atraso) = match &marcha {
        Some(m) if m.parado => {
            let desde = partida
                .mundo
                .claves
                .get("lab_desde")
                .copied()
                .unwrap_or(0)
                .max(0) as u64;
            (desde + m.minutos, m.atraso)
        }
        Some(m) => (ahora, m.atraso),
        None => (ahora, 0),
    };
    for (mut t, aguja) in &mut agujas {
        let (horas, minutos) = if aguja.dentro {
            agujas_a(hora_de_dentro, atraso)
        } else {
            agujas_a(ahora, 0)
        };
        let giro = Rot2::radians(if aguja.minutero { minutos } else { horas });
        if t.rotation != giro {
            t.rotation = giro;
        }
    }
    let (franja, raya) = match &marcha {
        Some(m) => (
            REGLA_PX / REGLA_DE_MAS,
            sitio_en_la_regla(m.atraso, m.se_va_solo) * REGLA_PX,
        ),
        None => (0.0, 0.0),
    };
    if let Ok(mut n) = regla.p0().single_mut() {
        let ancho = Val::Px(franja);
        if n.width != ancho {
            n.width = ancho;
        }
    }
    if let Ok(mut n) = regla.p1().single_mut() {
        let izquierda = Val::Px(20.0 + raya - 2.5);
        if n.left != izquierda {
            n.left = izquierda;
        }
    }
}

pub struct BancoPlugin;

impl Plugin for BancoPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Banco>().add_systems(
            Update,
            (
                hacer_en_el_banco
                    .after(crate::valle::hacer_lo_de_cada_dia)
                    .before(crate::valle::InterfazEscrita),
                dar_la_cuerda_de_cada_dia,
                acordarse_del_reloj,
                montar_el_dibujo,
                pintar_el_dibujo.after(crate::valle::InterfazEscrita),
            ),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_hoja_del_banco_no_es_ninguna_de_las_del_cuaderno() {
        assert_eq!(HOJA, crate::vida::HOJAS.len());
        assert_ne!(HOJA, crate::oficio::HOJA);
        assert_ne!(HOJA, crate::interiores::HOJA);
        // Y el laboratorio carga.
        assert!(es_del_banco("dio_cuerda_diez_dias"));
        assert!(es_del_banco("reviso_cable"));
        assert!(!es_del_banco("pulidora"));
    }

    #[test]
    fn la_raya_pasa_de_la_franja_justo_cuando_la_lectura_es_clara() {
        let franja = 1.0 / REGLA_DE_MAS;
        assert!(sitio_en_la_regla(0, 530) == 0.0);
        assert!(sitio_en_la_regla(486, 530) < franja);
        assert!(sitio_en_la_regla(543, 530) > franja);
        assert_eq!(sitio_en_la_regla(5000, 530), 1.0);
    }

    #[test]
    fn nueve_minutos_se_ven_en_el_minutero_y_no_en_la_aguja_de_las_horas() {
        // A las tres en punto.
        let (horas, minutos) = agujas_a(3 * 60, 0);
        assert!((horas - std::f32::consts::FRAC_PI_2).abs() < 1e-3);
        assert!(minutos.abs() < 1e-3);
        let (horas_dentro, minutos_dentro) = agujas_a(3 * 60, 540);
        assert!(
            (horas - horas_dentro).abs() < 0.1,
            "de cerca no le pasa nada"
        );
        // Nueve minutos antes de en punto: el minutero, en el 51.
        let esperado = 51.0 / 60.0 * std::f32::consts::TAU;
        assert!((minutos_dentro - esperado).abs() < 1e-3);
    }

    #[test]
    fn lo_ultimo_que_paso_se_lee_en_el_sitio_de_lo_medido() {
        let mut juego = crate::valle::juego_de_circulo(1);
        let p = &mut juego.partida;
        p.mover_a(Some("laboratorio"));
        assert!(a_mano(p));
        let paneles = Paneles::en_la_hoja(HOJA);
        let mut banco = Banco::default();
        let (izquierda, derecha) = paginas(p, &paneles, &banco);
        assert!(izquierda.starts_with("El banco de medir\n"));
        assert!(derecha.contains("Lo medido"));
        banco.aviso = "Tiene la cuerda de hoy.".into();
        let (_, derecha) = paginas(p, &paneles, &banco);
        assert!(derecha.starts_with("Qué hacer\n"));
        assert!(derecha.ends_with("\n\nTiene la cuerda de hoy."));
        assert!(!derecha.contains("Lo medido"));
        assert_eq!(cuantas(p), 3);
    }
}
