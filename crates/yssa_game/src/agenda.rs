//! La agenda del círculo 2: el círculo del ensayo jugado como juego de
//! gestión contra el calendario.
//!
//! Las reglas están en `yssa_core::agenda`. Aquí la agenda se abre con su
//! tecla, como una hoja más del cuaderno: a la izquierda el tablero de las
//! semanas, con lo apuntado en cada día; a la derecha, el día que se mira
//! y, si es hoy, lo que se puede ir a hacer. Con la agenda abierta el Valle
//! se para: pensar el día no lo gasta. Ir a un sitio cuesta el camino, y el
//! trabajo del sótano lleva horas que corren a la vista y que la casa
//! puede cortar.

use std::sync::LazyLock;

use bevy::prelude::*;
use yssa_core::agenda::{
    Agenda, Estado, HUECO_DEL_TABLERO, NO_CABE_HOY, Que, cuanto_trabajo, viaje_min,
};
use yssa_core::clima::minutos_de;
use yssa_core::guion::Dia;
use yssa_core::partida::Partida;

use crate::hojas::Hojas;
use crate::interfaz::{Letra, Piezas};
use crate::interiores::Interiores;
use crate::valle::{
    Bitacora, Cuaderno, Dialogo, Juego, MapaDelValle, Narrador, Paneles, Vista, a_px,
};

const AGENDA_RON: &str = include_str!("../../../assets/progresion/agenda.ron");

/// La hoja de la agenda: detrás de las del cuaderno, y solo con su tecla.
pub(crate) const HOJA: usize = crate::vida::HOJAS.len() + 2;
/// La tecla que la abre y la cierra.
pub(crate) const TECLA: KeyCode = KeyCode::KeyC;

static AGENDA: LazyLock<Agenda> =
    LazyLock::new(|| Agenda::leer(AGENDA_RON).expect("agenda.ron debe cargar"));

pub(crate) fn agenda() -> &'static Agenda {
    &AGENDA
}

/// Lo que se está haciendo por encargo de la agenda.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
enum Faena {
    #[default]
    Ninguna,
    /// De camino al sitio de una tarea.
    Yendo(usize),
    /// Trabajando en ella; el último minuto ya contado.
    En(usize, u64),
}

#[derive(Resource, Default)]
pub(crate) struct Tablero {
    /// El día que se mira, contado desde el primer lunes.
    dia: u32,
    abierto: bool,
    faena: Faena,
}

impl Tablero {
    fn mirado(&self) -> (u32, Dia) {
        (self.dia / 7, Dia::desde_indice(self.dia % 7))
    }
}

/// Si en este momento se lleva agenda.
pub(crate) fn se_lleva(partida: &Partida) -> bool {
    agenda().abierta(partida) && !crate::hojas::encerrado(partida)
}

/// Por dónde seguir, contando con lo que la agenda sabe de fechas.
pub(crate) fn cabo(partida: &Partida) -> Option<yssa_core::pista::Pista<'_>> {
    agenda().cabo(partida)
}

/// Si esa acción del guion lleva horas y no se hace de una tecla.
pub(crate) fn es_tarea(accion: &str) -> bool {
    agenda().es_tarea(accion)
}

/// Cuántas cosas hay por hacer hoy.
pub(crate) fn cuantas(partida: &Partida) -> usize {
    agenda().pendientes(partida).len()
}

fn dia_de_hoy(partida: &Partida) -> u32 {
    let (semana, dia) = agenda().hoy(partida);
    semana * 7 + dia.indice()
}

/// Adónde se va para estar en una zona: dentro de la casa, si tiene
/// interior, o a su centro. Con la hoja y el punto donde se aparece, y la
/// hoja y el punto al aire libre desde los que se mide el camino.
type Destino = ((usize, (f32, f32)), (usize, (f32, f32)));

fn destino(hojas: &Hojas, interiores: &Interiores, zona: &str) -> Option<Destino> {
    let fuera = hojas.sitio_de(zona)?;
    let llega = match interiores.cuarto(zona) {
        Some(cuarto) => (crate::hojas::INTERIORES, cuarto.llegada),
        None => hojas.llegada_a(zona).unwrap_or(fuera),
    };
    Some((llega, fuera))
}

/// Los minutos de camino hasta una zona; `None` si ya se está en ella o no
/// se sabe ir.
fn camino(
    partida: &Partida,
    hojas: &Hojas,
    interiores: &Interiores,
    aqui: (f32, f32),
    zona: &str,
) -> Option<u32> {
    let en = partida.mundo.zona.as_deref();
    if en == Some(zona) {
        return None;
    }
    let (_, (hoja, sitio)) = destino(hojas, interiores, zona)?;
    // Bajo techo se sale primero a la calle: se mide desde la casa.
    let (desde_hoja, desde) = if hojas.bajo_techo() {
        en.and_then(|z| hojas.sitio_de(z))
            .unwrap_or((crate::hojas::VALLE, aqui))
    } else {
        (hojas.actual(), aqui)
    };
    let lejos = (sitio.0 - desde.0).hypot(sitio.1 - desde.1);
    Some(if hoja == desde_hoja {
        viaje_min(lejos, false)
    } else {
        viaje_min(0.0, true)
    })
}

fn nombre_de(hojas: &Hojas, zona: &str) -> String {
    hojas
        .mapas()
        .iter()
        .find(|m| m.datos.zonas.iter().any(|z| z.id == zona))
        .map_or_else(|| zona.to_owned(), |m| m.nombre_de_zona(zona).to_owned())
}

/// Las dos páginas de la agenda.
pub(crate) fn paginas(
    partida: &Partida,
    paneles: &Paneles,
    tablero: &Tablero,
    hojas: &Hojas,
    interiores: &Interiores,
    aqui: (f32, f32),
) -> (String, String) {
    agenda().hoja(
        partida,
        tablero.mirado(),
        paneles.cursor(),
        &|zona| nombre_de(hojas, zona),
        &|zona| camino(partida, hojas, interiores, aqui, zona),
    )
}

/// La tecla de la agenda la abre por el día de hoy, y la cierra.
#[allow(clippy::too_many_arguments)]
fn abrir_la_agenda(
    pulsadas: Res<crate::teclas::Pulsadas>,
    vista: Res<Vista>,
    perfil: Res<crate::grieta::Perfil>,
    juego: Res<Juego>,
    dialogo: Res<Dialogo>,
    hojas: Res<Hojas>,
    mut paneles: ResMut<Paneles>,
    mut tablero: ResMut<Tablero>,
) {
    let abierto = paneles.cuaderno && paneles.hoja() == HOJA;
    if tablero.abierto != abierto {
        tablero.abierto = abierto;
    }
    if !pulsadas.una(TECLA) {
        return;
    }
    if abierto {
        paneles.cuaderno = false;
        return;
    }
    if *vista != Vista::Valle
        || perfil.ocupado()
        || !dialogo.vacio()
        || hojas.cambiando()
        || paneles.a_pantalla_limpia()
        || !se_lleva(&juego.partida)
    {
        return;
    }
    paneles.abrir_por(HOJA);
    tablero.dia = dia_de_hoy(&juego.partida);
}

/// Con la agenda abierta: a los lados se pasa de día y la tecla de hacer
/// lleva a lo que señala el cursor.
#[allow(clippy::too_many_arguments)]
fn usar_la_agenda(
    pulsadas: Res<crate::teclas::Pulsadas>,
    mapa: Res<MapaDelValle>,
    interiores: Res<Interiores>,
    mut juego: ResMut<Juego>,
    mut bitacora: ResMut<Bitacora>,
    mut dialogo: ResMut<Dialogo>,
    mut paneles: ResMut<Paneles>,
    mut tablero: ResMut<Tablero>,
    mut hojas: ResMut<Hojas>,
    mut espera: ResMut<crate::esperar::Espera>,
    narrador: Query<&Transform, With<Narrador>>,
) {
    if !(paneles.cuaderno && paneles.hoja() == HOJA) {
        return;
    }
    if !se_lleva(&juego.partida) {
        paneles.cuaderno = false;
        return;
    }
    let dias = agenda().semanas * 7;
    let hoy = dia_de_hoy(&juego.partida);
    if pulsadas.alguna(&[KeyCode::ArrowRight, KeyCode::KeyD]) && tablero.dia + 1 < dias {
        tablero.dia += 1;
        paneles.poner_cursor(0);
    }
    if pulsadas.alguna(&[KeyCode::ArrowLeft, KeyCode::KeyA]) && tablero.dia > 0 {
        tablero.dia -= 1;
        paneles.poner_cursor(0);
    }
    if tablero.dia < hoy || !dialogo.vacio() || !pulsadas.una(crate::valle::TECLA_DE_HACER) {
        return;
    }
    if tablero.dia > hoy {
        // Un día por venir: se deja que llegue, viviendo los que faltan.
        let fin = (tablero.dia as u64 * 24 + SE_LEVANTA) * 60;
        espera.hasta_el_dia(fin, juego.partida.eventos_abiertos().count());
        paneles.cuaderno = false;
        return;
    }
    let pendientes = agenda().pendientes(&juego.partida);
    let Some(p) = pendientes.get(paneles.cursor().min(pendientes.len().saturating_sub(1))) else {
        return;
    };
    let aqui = narrador
        .single()
        .map(|t| a_px(&mapa.0, t.translation.truncate()))
        .unwrap_or_default();
    let tarea = match p.que {
        Que::Tarea(i) => Some(i),
        _ => None,
    };
    let minutos = camino(&juego.partida, &hojas, &interiores, aqui, &p.lugar);
    // Ir para no poder tocar nada sería perder el camino.
    if tarea.is_some() && agenda().cabe_hoy(&juego.partida, minutos.unwrap_or(0) as u64) == 0 {
        bitacora.anotar(NO_CABE_HOY.into());
        return;
    }
    paneles.cuaderno = false;
    let Some(minutos) = minutos else {
        // Ya se está allí: el trabajo empieza sin más.
        if let Some(i) = tarea {
            tablero.faena = Faena::Yendo(i);
        }
        return;
    };
    let Some(((hoja, sitio), _)) = destino(&hojas, &interiores, &p.lugar) else {
        return;
    };
    // El camino se paga antes de llegar: lo que pase mientras, pasa.
    let sucesos = juego.partida.avanzar(minutos as f64 * 60.0);
    bitacora.anotar(format!(
        "El camino hasta {}: {}.",
        nombre_de(&hojas, &p.lugar),
        cuanto_trabajo(minutos as u64)
    ));
    crate::valle::contar(
        &juego.partida,
        &mapa.0,
        sucesos,
        &mut bitacora,
        &mut dialogo,
        Some(&mut paneles),
    );
    hojas.ir_a_px(hoja, sitio);
    if let Some(i) = tarea {
        tablero.faena = Faena::Yendo(i);
    }
}

/// El trabajo que lleva horas: se empieza al llegar, corre a la vista y
/// cuenta mientras se sigue en su sitio. Lo que se deja a medias, queda.
#[allow(clippy::too_many_arguments)]
fn faenar(
    mapa: Res<MapaDelValle>,
    hojas: Res<Hojas>,
    mut juego: ResMut<Juego>,
    mut bitacora: ResMut<Bitacora>,
    mut dialogo: ResMut<Dialogo>,
    mut paneles: ResMut<Paneles>,
    mut tablero: ResMut<Tablero>,
    mut espera: ResMut<crate::esperar::Espera>,
) {
    let ahora = minutos_de(juego.partida.instante());
    match tablero.faena {
        Faena::Ninguna => {}
        Faena::Yendo(i) => {
            // Hasta que no se llega y se acaba de leer, no se empieza.
            if hojas.cambiando() || !dialogo.vacio() || juego.partida.mundo.zona.is_none() {
                return;
            }
            if !agenda().a_mano(&juego.partida, i) {
                tablero.faena = Faena::Ninguna;
                bitacora.anotar("Desde aquí no se puede seguir con eso.".into());
                return;
            }
            let cabe = agenda().cabe_hoy(&juego.partida, 0);
            if cabe == 0 {
                tablero.faena = Faena::Ninguna;
                bitacora.anotar(NO_CABE_HOY.into());
                return;
            }
            let queda = agenda().queda(&juego.partida, i).min(cabe);
            espera.faenar(ahora + queda, juego.partida.eventos_abiertos().count());
            tablero.faena = Faena::En(i, ahora);
        }
        Faena::En(i, contado) => {
            let nombre = agenda().tareas[i].nombre.to_lowercase();
            if ahora > contado {
                let (hecho, sucesos) = agenda().trabajar(&mut juego.partida, i, ahora - contado);
                tablero.faena = Faena::En(i, ahora);
                if hecho {
                    espera.parar();
                    tablero.faena = Faena::Ninguna;
                    bitacora.anotar(format!("Hecho: {nombre}."));
                    crate::valle::contar(
                        &juego.partida,
                        &mapa.0,
                        sucesos,
                        &mut bitacora,
                        &mut dialogo,
                        Some(&mut paneles),
                    );
                    return;
                }
            }
            if !espera.faenando() {
                tablero.faena = Faena::Ninguna;
                let queda = agenda().queda(&juego.partida, i);
                let como = if agenda().cabe_hoy(&juego.partida, 0) == 0 {
                    "Por hoy ya está"
                } else {
                    "Lo dejas"
                };
                bitacora.anotar(format!(
                    "{como}: a {nombre} le queda {}.",
                    cuanto_trabajo(queda)
                ));
            }
        }
    }
}

// --- el tablero --------------------------------------------------------------

/// Todo lo pintado de la agenda, sobre la página izquierda del cuaderno.
#[derive(Component)]
struct DibujoDelTablero;
/// La casilla de un día, contado desde el primer lunes.
#[derive(Component)]
struct Casilla(u32);
/// Una de las marcas de una casilla.
#[derive(Component)]
struct Marca(u32, usize);

/// A qué hora se levanta uno cuando ha dejado que llegue un día.
const SE_LEVANTA: u64 = 7;
const CASILLA: (f32, f32) = (50.0, 38.0);
const HUECO: f32 = 5.0;
const CABECERA: f32 = 24.0;
const MARCAS: usize = 3;

fn tinta() -> Color {
    Color::srgb(0.30, 0.20, 0.15)
}

fn color_de(estado: Estado) -> Color {
    match estado {
        Estado::PorVenir => Color::srgb(0.80, 0.60, 0.26),
        Estado::Abierta => Color::srgb(0.86, 0.48, 0.16),
        Estado::Atendida => Color::srgb(0.42, 0.60, 0.40),
        Estado::Perdida => Color::srgb(0.72, 0.30, 0.24),
    }
}

/// Pone el tablero sobre el cuaderno, la primera vez que hay cuaderno.
fn montar_el_tablero(
    mut commands: Commands,
    assets: Res<AssetServer>,
    piezas: Res<Piezas>,
    cuaderno: Query<Entity, With<Cuaderno>>,
    ya: Query<(), With<DibujoDelTablero>>,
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
    let arriba = pieza.medidas["renglon_y0"] * q + paso * 0.3;
    let alto = paso * HUECO_DEL_TABLERO as f32;
    let semanas = agenda().semanas;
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
            DibujoDelTablero,
        ))
        .with_children(|c| {
            for (i, letra) in ["L", "M", "X", "J", "V", "S", "D"].into_iter().enumerate() {
                c.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(i as f32 * (CASILLA.0 + HUECO) + CASILLA.0 / 2.0 - 6.0),
                        top: Val::Px(-4.0),
                        ..default()
                    },
                    Text::new(letra),
                    piezas.letra(&assets, Letra::Mano, paso * 0.7),
                    TextColor(piezas.mano()),
                ));
            }
            for dia in 0..semanas * 7 {
                let (fila, columna) = ((dia / 7) as f32, (dia % 7) as f32);
                c.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(columna * (CASILLA.0 + HUECO)),
                        top: Val::Px(CABECERA + fila * (CASILLA.1 + HUECO)),
                        width: Val::Px(CASILLA.0),
                        height: Val::Px(CASILLA.1),
                        border: UiRect::all(Val::Px(1.0)),
                        border_radius: BorderRadius::all(Val::Px(5.0)),
                        column_gap: Val::Px(4.0),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BorderColor::all(tinta().with_alpha(0.55)),
                    BackgroundColor(Color::NONE),
                    Casilla(dia),
                ))
                .with_children(|marcas| {
                    for k in 0..MARCAS {
                        marcas.spawn((
                            Node {
                                width: Val::Px(10.0),
                                height: Val::Px(10.0),
                                border_radius: BorderRadius::MAX,
                                display: Display::None,
                                ..default()
                            },
                            BackgroundColor(Color::NONE),
                            Marca(dia, k),
                        ));
                    }
                });
            }
        })
        .id();
    commands.entity(cuaderno).add_child(dibujo);
}

/// Cómo se pinta una casilla: el fondo, el grosor del borde y su color.
fn aspecto(dia: u32, hoy: u32, mirado: u32) -> (Color, f32, Color) {
    let fondo = if dia == mirado {
        Color::srgba(0.86, 0.66, 0.30, 0.38)
    } else if dia < hoy {
        Color::srgba(0.30, 0.20, 0.15, 0.16)
    } else {
        Color::NONE
    };
    if dia == hoy {
        (fondo, 2.5, tinta())
    } else {
        (fondo, 1.0, tinta().with_alpha(0.55))
    }
}

#[allow(clippy::type_complexity)]
fn pintar_el_tablero(
    juego: Res<Juego>,
    paneles: Res<Paneles>,
    tablero: Res<Tablero>,
    mut dibujo: Query<&mut Visibility, With<DibujoDelTablero>>,
    mut casillas: Query<(&Casilla, &mut Node, &mut BackgroundColor, &mut BorderColor)>,
    mut marcas: Query<(&Marca, &mut Node, &mut BackgroundColor), Without<Casilla>>,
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
    let hoy = dia_de_hoy(partida);
    for (casilla, mut nodo, mut fondo, mut borde) in &mut casillas {
        let (color, grosor, de_borde) = aspecto(casilla.0, hoy, tablero.dia);
        if fondo.0 != color {
            fondo.0 = color;
        }
        let grosor = UiRect::all(Val::Px(grosor));
        if nodo.border != grosor {
            nodo.border = grosor;
        }
        let de_borde = BorderColor::all(de_borde);
        if *borde != de_borde {
            *borde = de_borde;
        }
    }
    for (marca, mut nodo, mut color) in &mut marcas {
        let apuntes = agenda().dia(partida, marca.0 / 7, Dia::desde_indice(marca.0 % 7));
        let (ver, de) = match apuntes.get(marca.1) {
            Some(a) => (Display::Flex, color_de(a.estado)),
            None => (Display::None, Color::NONE),
        };
        if nodo.display != ver {
            nodo.display = ver;
        }
        if color.0 != de {
            color.0 = de;
        }
    }
}

pub struct AgendaPlugin;

impl Plugin for AgendaPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Tablero>().add_systems(
            Update,
            (
                (abrir_la_agenda, usar_la_agenda)
                    .chain()
                    .after(crate::valle::hacer_lo_de_cada_dia)
                    .before(crate::valle::InterfazEscrita),
                faenar,
                montar_el_tablero,
                pintar_el_tablero.after(crate::valle::InterfazEscrita),
            ),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_hoja_de_la_agenda_no_es_ninguna_otra() {
        assert_ne!(HOJA, crate::banco::HOJA);
        assert_ne!(HOJA, crate::oficio::HOJA);
        assert_ne!(HOJA, crate::interiores::HOJA);
        assert!(HOJA >= crate::vida::HOJAS.len());
        // Y la agenda carga, con el trabajo del sótano.
        assert!(es_tarea("corrigio_falla_1"));
        assert!(!es_tarea("mostro_las_cronicas_a_emil"));
    }

    #[test]
    fn hoy_se_ve_distinto_de_ayer_y_de_lo_que_se_mira() {
        let (_, grosor_hoy, _) = aspecto(8, 8, 3);
        let (fondo_ayer, grosor_ayer, _) = aspecto(7, 8, 3);
        let (fondo_mirado, _, _) = aspecto(3, 8, 3);
        let (fondo_manana, _, _) = aspecto(9, 8, 3);
        assert!(grosor_hoy > grosor_ayer);
        assert_ne!(fondo_ayer, fondo_manana);
        assert_ne!(fondo_mirado, fondo_ayer);
        assert_eq!(fondo_manana, Color::NONE);
    }

    #[test]
    fn en_el_circulo_dos_se_lleva_agenda_y_el_tablero_cubre_el_ensayo() {
        let juego = crate::valle::juego_de_circulo(2);
        assert!(se_lleva(&juego.partida));
        assert!(!se_lleva(&crate::valle::juego_de_circulo(1).partida));
        // El ensayo cae dentro de las semanas pintadas.
        let mut p = juego.partida;
        p.mundo.hechos.insert(agenda().plazo_desde.clone());
        let faltan = agenda().dias_para_el_plazo(&p).expect("con fecha") as u32;
        assert!(dia_de_hoy(&p) + faltan < agenda().semanas * 7);
    }
}
