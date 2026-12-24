//! La matriz de luces de la cápsula: el círculo de la mesa jugado como
//! desciframiento.
//!
//! Las reglas están en `yssa_core::matriz`. Aquí la matriz se abre con la
//! tecla de hacer, dentro de la cápsula, como una hoja más del cuaderno: a
//! la izquierda las luces del narrador, el objeto plano donde ellas
//! contestan y lo que han enseñado con sus signos; a la derecha, qué hacer.
//! Dibujar y mirar lo dibujado no cuesta. Mandarlo, sí: días abajo.

use std::collections::HashMap;
use std::sync::LazyLock;

use bevy::prelude::*;
use yssa_core::matriz::{
    Accion, Cuadro, Hecho, LADO, Lectura, MUESTRAS_A_LA_VISTA, Matriz, Mesa,
    RENGLON_DE_LO_ENSENIADO, Vuelve, abajo,
};
use yssa_core::partida::Partida;

use crate::interfaz::{Letra, Piezas};
use crate::valle::{Bitacora, Cuaderno, Dialogo, Juego, MapaDelValle, Paneles};

const MATRIZ_RON: &str = include_str!("../../../assets/progresion/matriz.ron");

/// La hoja de la matriz: va detrás de la del banco de medir y, como a ella,
/// no se llega pasando hojas, solo poniéndose delante.
pub(crate) const HOJA: usize = crate::banco::HOJA + 1;

/// La tecla de volver atrás dentro de la hoja.
const TECLAS_DE_VOLVER: [KeyCode; 2] = [KeyCode::KeyX, KeyCode::Backspace];

static MATRIZ: LazyLock<Matriz> =
    LazyLock::new(|| Matriz::leer(MATRIZ_RON).expect("matriz.ron debe cargar"));

pub(crate) fn matriz() -> &'static Matriz {
    &MATRIZ
}

impl Luces {
    /// Con un dibujo, los sellos o el cuadro de signos delante: de ahí se
    /// vuelve a la lista, no se deja la matriz.
    pub(crate) fn en_un_papel(&self) -> bool {
        self.modo != Modo::Menu
    }
}

/// En qué se está, delante de la matriz.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Modo {
    #[default]
    Menu,
    Dibujar,
    Sellos,
    Anotar,
}

/// Lo que la matriz recuerda de un momento a otro y no hace falta guardar.
#[derive(Resource, Default)]
pub struct Luces {
    mesa: Mesa,
    modo: Modo,
    /// El renglón elegido en la lista de la derecha.
    cursor: usize,
    /// La luz sobre la que está el cursor al dibujar: (renglón, columna).
    celda: (usize, usize),
    /// Lo que deja el pincel mientras la tecla sigue apretada.
    pincel: bool,
    /// El signo que se está apuntando (su puesto en lo que falta por saber).
    signo: usize,
    /// Lo último que pasó, para leerlo en la propia hoja.
    aviso: String,
    /// Lo último que enseñó su objeto plano.
    vuelve: Vec<Vuelve>,
    /// Si la hoja ya estaba abierta en el cuadro anterior.
    abierta: bool,
}

/// Si se está delante de la matriz.
pub(crate) fn a_mano(partida: &Partida) -> bool {
    matriz().a_mano(partida)
}

/// Si esa acción del guion se hace en la matriz y no con la tecla de mirar.
pub(crate) fn es_de_la_matriz(accion: &str) -> bool {
    matriz().es_de_la_matriz(accion)
}

/// El signo que se está apuntando, si queda alguno por saber.
fn signo_elegido(partida: &Partida, luces: &Luces) -> Option<usize> {
    let faltan = matriz().por_anotar(partida);
    faltan
        .get(luces.signo.min(faltan.len().saturating_sub(1)))
        .copied()
}

/// Las dos páginas de la hoja.
pub(crate) fn paginas(partida: &Partida, luces: &Luces) -> (String, String) {
    let m = matriz();
    let izquierda = m.pagina_izquierda(partida, &luces.mesa);
    let derecha = match luces.modo {
        Modo::Menu => m.pagina_del_menu(partida, &luces.mesa, luces.cursor, &luces.aviso),
        Modo::Dibujar => m.pagina_de_dibujar(),
        Modo::Sellos => m.pagina_de_sellos(partida, luces.cursor),
        Modo::Anotar => match signo_elegido(partida, luces) {
            Some(signo) => m.pagina_de_anotar(partida, signo, luces.cursor),
            None => m.pagina_del_menu(partida, &luces.mesa, 0, &luces.aviso),
        },
    };
    (izquierda, derecha)
}

/// La barra de ayuda, según en qué se esté.
pub(crate) fn ayuda(luces: &Luces) -> String {
    match luces.modo {
        Modo::Menu => "W S  elegir     F  hacerlo     Tab  dejar la matriz",
        Modo::Dibujar => "W A S D  mover     F  encender o apagar     X  volver",
        Modo::Sellos => "W S  elegir     F  ponerlo en la matriz     X  volver",
        Modo::Anotar => "A D  otro signo     W S  palabra     F  apuntarla     X  volver",
    }
    .to_owned()
}

/// Con la matriz abierta, las teclas son suyas.
#[allow(clippy::too_many_arguments)]
fn hacer_en_la_matriz(
    pulsadas: Res<crate::teclas::Pulsadas>,
    teclado: Res<ButtonInput<KeyCode>>,
    mapa: Res<MapaDelValle>,
    mut juego: ResMut<Juego>,
    mut bitacora: ResMut<Bitacora>,
    mut dialogo: ResMut<Dialogo>,
    mut paneles: ResMut<Paneles>,
    mut luces: ResMut<Luces>,
) {
    let abierta = paneles.cuaderno && paneles.hoja() == HOJA;
    // La pulsación que abre la matriz no hace además lo primero de la lista.
    let recien_abierta = abierta && !luces.abierta;
    if luces.abierta != abierta {
        luces.abierta = abierta;
        luces.modo = Modo::Menu;
        luces.cursor = 0;
        // Lo que se leyó la vez anterior ya pasó: al volver se lee lo que toca.
        luces.aviso.clear();
    }
    if !abierta || recien_abierta {
        return;
    }
    let m = matriz();
    // La matriz no se lleva puesta: fuera de la cápsula, la hoja se cierra.
    if !m.a_mano(&juego.partida) {
        paneles.cuaderno = false;
        return;
    }
    if !dialogo.vacio() {
        return;
    }
    let luces = &mut *luces;
    let arriba = pulsadas.alguna(&[KeyCode::KeyW, KeyCode::ArrowUp]);
    let abajo_ = pulsadas.alguna(&[KeyCode::KeyS, KeyCode::ArrowDown]);
    let izquierda = pulsadas.alguna(&[KeyCode::KeyA, KeyCode::ArrowLeft]);
    let derecha = pulsadas.alguna(&[KeyCode::KeyD, KeyCode::ArrowRight]);
    let hacer = pulsadas.una(crate::valle::TECLA_DE_HACER);
    let volver = pulsadas.alguna(&TECLAS_DE_VOLVER);
    // Sube y baja por una lista de `n` renglones, dando la vuelta.
    let mover = |cursor: &mut usize, n: usize| {
        let n = n.max(1);
        *cursor = (*cursor).min(n - 1);
        if abajo_ {
            *cursor = (*cursor + 1) % n;
        }
        if arriba {
            *cursor = (*cursor + n - 1) % n;
        }
    };
    match luces.modo {
        Modo::Menu => {
            let acciones = m.acciones(&juego.partida, &luces.mesa);
            if arriba || abajo_ {
                luces.aviso.clear();
            }
            mover(&mut luces.cursor, acciones.len());
            if !hacer {
                return;
            }
            let Some(accion) = acciones.get(luces.cursor).copied() else {
                return;
            };
            match accion {
                Accion::Dibujar => {
                    luces.modo = Modo::Dibujar;
                    luces.aviso.clear();
                }
                Accion::Sello => {
                    luces.modo = Modo::Sellos;
                    luces.cursor = 0;
                    luces.aviso.clear();
                }
                Accion::Anotar => {
                    luces.modo = Modo::Anotar;
                    luces.signo = 0;
                    luces.cursor = 0;
                    luces.aviso.clear();
                }
                Accion::Dejar => paneles.cuaderno = false,
                Accion::OtroDestello | Accion::Borrar => {
                    m.hacer(accion, &mut juego.partida, &mut luces.mesa);
                    luces.aviso.clear();
                    luces.cursor = 0;
                }
                Accion::Mandar | Accion::DeVuelta | Accion::OtroEjemplo => {
                    let hecho = m.hacer(accion, &mut juego.partida, &mut luces.mesa);
                    luces.cursor = 0;
                    contar_lo_hecho(
                        hecho,
                        &juego.partida,
                        &mapa,
                        &mut bitacora,
                        &mut dialogo,
                        &mut paneles,
                        luces,
                    );
                }
            }
        }
        Modo::Dibujar => {
            if volver {
                luces.modo = Modo::Menu;
                luces.cursor = 0;
                return;
            }
            let (mut f, mut c) = luces.celda;
            if arriba {
                f = f.saturating_sub(1);
            }
            if abajo_ {
                f = (f + 1).min(LADO - 1);
            }
            if izquierda {
                c = c.saturating_sub(1);
            }
            if derecha {
                c = (c + 1).min(LADO - 1);
            }
            let movido = (f, c) != luces.celda;
            luces.celda = (f, c);
            if hacer {
                luces.pincel = luces.mesa.lienzo.cambiar(f, c);
            } else if movido && teclado.pressed(crate::valle::TECLA_DE_HACER) {
                // Con la tecla apretada se pinta (o se borra) al pasar.
                luces.mesa.lienzo.poner(f, c, luces.pincel);
            }
        }
        Modo::Sellos => {
            let sellos = m.sellos(&juego.partida);
            mover(&mut luces.cursor, sellos.len());
            if hacer && let Some(sello) = sellos.get(luces.cursor) {
                m.sellar(&mut luces.mesa, *sello);
            }
            if hacer || volver {
                luces.modo = Modo::Menu;
                luces.cursor = 0;
            }
        }
        Modo::Anotar => {
            let faltan = m.por_anotar(&juego.partida);
            let Some(signo) = signo_elegido(&juego.partida, luces) else {
                luces.modo = Modo::Menu;
                luces.cursor = 0;
                return;
            };
            if volver {
                luces.modo = Modo::Menu;
                luces.cursor = 0;
                return;
            }
            let palabras = m.palabras(signo).len();
            if izquierda || derecha {
                let n = faltan.len();
                luces.signo = luces.signo.min(n - 1);
                luces.signo = (luces.signo + usize::from(derecha) + n - usize::from(izquierda)) % n;
                luces.cursor = 0;
                return;
            }
            mover(&mut luces.cursor, palabras + 1);
            if hacer {
                let palabra = (luces.cursor < palabras).then_some(luces.cursor);
                m.anotar(&mut juego.partida, signo, palabra);
                // Y al siguiente, para apuntarlos de corrido.
                luces.signo = (luces.signo + 1) % faltan.len();
                luces.cursor = 0;
            }
        }
    }
}

/// Lo que pasó al mandar algo: lo que se lee en la hoja, lo que enseña su
/// objeto plano y lo que el guion contesta.
fn contar_lo_hecho(
    hecho: Hecho,
    partida: &Partida,
    mapa: &MapaDelValle,
    bitacora: &mut Bitacora,
    dialogo: &mut Dialogo,
    paneles: &mut Paneles,
    luces: &mut Luces,
) {
    let mut texto = hecho.texto;
    if hecho.dias > 0 {
        texto += &format!(" Abajo pasaron {}.", abajo(hecho.dias));
    }
    for nota in hecho.notas {
        bitacora.anotar(nota);
    }
    luces.vuelve = hecho.vuelve;
    crate::valle::contar(
        partida,
        &mapa.0,
        hecho.sucesos,
        bitacora,
        dialogo,
        Some(paneles),
    );
    if dialogo.vacio() {
        luces.aviso = texto;
    } else {
        // El guion contesta: se lee fuera del cuaderno, y antes lo que pasó
        // en la matriz.
        if !texto.is_empty() {
            dialogo.cola.insert(0, (String::new(), texto));
        }
        luces.aviso.clear();
        paneles.cuaderno = false;
    }
}

// --- el dibujo ---------------------------------------------------------------

/// Todo lo dibujado de la matriz, sobre la página izquierda del cuaderno.
#[derive(Component)]
struct DibujoDeLaMatriz;
/// Las luces del narrador: el destello que se está dibujando.
#[derive(Component)]
struct Lienzo;
/// El cursor de dibujar, sobre una luz.
#[derive(Component)]
struct CursorDeLuz;
/// Uno de los destellos ya puestos delante del que se dibuja.
#[derive(Component)]
struct Puesto(usize);
/// Uno de los cuadros de su objeto plano.
#[derive(Component)]
struct LoQueVuelve(usize);
/// Un signo de una muestra: (muestra, puesto en ella).
#[derive(Component)]
struct SignoDeMuestra(usize, usize);
/// Lo que el narrador tiene apuntado junto a ese signo.
#[derive(Component)]
struct NotaDeMuestra(usize, usize);
/// La marca del signo que se está apuntando.
#[derive(Component)]
struct MarcaDeMuestra(usize, usize);

/// Quienes miran desde el otro lado, casi árboles todavía. En la página
/// izquierda mientras no han enseñado nada; en la derecha, al dibujar.
#[derive(Component)]
struct QuienesMiran {
    al_dibujar: bool,
}

/// Cómo se pinta un cuadro de luces.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Estilo {
    /// Las luces de la cápsula: encendidas y, apenas, las apagadas.
    Luz,
    /// Puntos de tinta, que se cuentan.
    Tinta,
    /// Un signo de ellas: las luces vecinas se juntan en un trazo.
    Trazo,
}

/// Los cuadros ya pintados, para no pintarlos dos veces.
#[derive(Resource, Default)]
struct Pintados(HashMap<(Vec<bool>, Estilo), Handle<Image>>);

/// Puntos de imagen por luz.
const PX_POR_LUZ: usize = 14;

/// Pinta un cuadro de `lado` por `lado` luces.
fn pintar(lado: usize, luces: &[bool], estilo: Estilo) -> Image {
    use bevy::asset::RenderAssetUsages;
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    let px = lado * PX_POR_LUZ;
    let mut datos = vec![0u8; px * px * 4];
    for y in 0..px {
        for x in 0..px {
            let (f, c) = (y / PX_POR_LUZ, x / PX_POR_LUZ);
            let encendida = luces.get(f * lado + c).copied().unwrap_or(false);
            // Distancia al centro de la luz, de 0 (centro) a 1 (borde).
            let medio = PX_POR_LUZ as f32 / 2.0;
            let dx = (x % PX_POR_LUZ) as f32 + 0.5 - medio;
            let dy = (y % PX_POR_LUZ) as f32 + 0.5 - medio;
            let d = (dx * dx + dy * dy).sqrt() / medio;
            let (color, alfa) = match (estilo, encendida) {
                // Una luz cálida con su halo.
                (Estilo::Luz, true) => (
                    [255, 226, 150],
                    if d < 0.62 {
                        1.0
                    } else {
                        (1.0 - (d - 0.62) / 0.5).clamp(0.0, 1.0) * 0.8
                    },
                ),
                (Estilo::Luz, false) => ([210, 220, 230], if d < 0.28 { 0.22 } else { 0.0 }),
                // Tinta que llena casi toda la casilla, de borde blando.
                (Estilo::Tinta, true) => (
                    [72, 50, 40],
                    (1.0 - (d - 0.78) / 0.3).clamp(0.0, 1.0) * 0.92,
                ),
                (Estilo::Trazo, true) => ([72, 50, 40], 0.92),
                (Estilo::Tinta | Estilo::Trazo, false) => ([0, 0, 0], 0.0),
            };
            let i = (y * px + x) * 4;
            datos[i..i + 3].copy_from_slice(&color);
            datos[i + 3] = (alfa * 255.0) as u8;
        }
    }
    let mut imagen = Image::new(
        Extent3d {
            width: px as u32,
            height: px as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        datos,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    imagen.sampler = bevy::image::ImageSampler::linear();
    imagen
}

/// Las luces de un destello, renglón a renglón.
fn luces_de(c: &Cuadro) -> Vec<bool> {
    (0..LADO * LADO)
        .map(|i| c.luz(i / LADO, i % LADO))
        .collect()
}

/// Lo que enseña su objeto plano: el lado del cuadro y sus luces.
fn luces_de_lo_que_vuelve(v: &Vuelve) -> (usize, Vec<bool>) {
    match v {
        Vuelve::Cuadro(c) => (LADO, luces_de(c)),
        // Tantas luces, en renglones llenos.
        Vuelve::Luces(n) => (LADO, (0..LADO * LADO).map(|i| i < *n as usize).collect()),
        // Tres aros, uno dentro de otro, en un cuadro mayor.
        Vuelve::TresAros => {
            const L: usize = 11;
            let aro = |f: usize, c: usize| {
                let borde = f.min(c).min(L - 1 - f).min(L - 1 - c);
                borde.is_multiple_of(2) && borde < 5
            };
            (L, (0..L * L).map(|i| aro(i / L, i % L)).collect())
        }
    }
}

impl Pintados {
    fn imagen(
        &mut self,
        imagenes: &mut Assets<Image>,
        lado: usize,
        luces: Vec<bool>,
        estilo: Estilo,
    ) -> Handle<Image> {
        self.0
            .entry((luces, estilo))
            .or_insert_with_key(|(luces, estilo)| imagenes.add(pintar(lado, luces, *estilo)))
            .clone()
    }
}

/// A qué altura de la línea cae la base de la letra a mano: la misma del
/// cuaderno (`valle::LINEA_BASE`).
const LINEA_BASE: f32 = 0.76;
/// Lado de la matriz y de su objeto plano en pantalla.
const PANEL_PX: f32 = 168.0;
/// Lo que ocupa el dibujo de quienes miran.
const MIRAN_PX: Vec2 = Vec2::new(360.0, 180.0);
/// Lado de un signo dibujado en su renglón.
const SIGNO_PX: f32 = 28.0;
/// Signos que caben en el renglón de una muestra.
const SIGNOS_POR_MUESTRA: usize = 4;
/// Destellos ya puestos que se enseñan entre la matriz y su objeto plano.
const PUESTOS: usize = yssa_core::matriz::DESTELLOS - 1;
/// Cuadros que caben en su objeto plano.
const CUADROS_QUE_VUELVEN: usize = 6;

fn nodo(izquierda: f32, arriba: f32, ancho: f32, alto: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(izquierda),
        top: Val::Px(arriba),
        width: Val::Px(ancho),
        height: Val::Px(alto),
        ..default()
    }
}

/// Pone el dibujo sobre el cuaderno, la primera vez que hay cuaderno.
fn montar_el_dibujo(
    mut commands: Commands,
    assets: Res<AssetServer>,
    piezas: Res<Piezas>,
    cuaderno: Query<Entity, With<Cuaderno>>,
    ya: Query<(), With<DibujoDeLaMatriz>>,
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
    let ancho = ancho as f32 * q;
    // El mismo origen que la letra de la página: un renglón cada `paso`.
    let arriba = pieza.medidas["renglon_y0"] * q - paso * LINEA_BASE;
    let dibujo = commands
        .spawn((
            nodo(x as f32 * q, arriba, ancho, paso * 17.0),
            Visibility::Hidden,
            DibujoDeLaMatriz,
        ))
        .with_children(|c| {
            let panel_y = paso + (paso * 6.0 - PANEL_PX) / 2.0;
            // La matriz de la cápsula, a oscuras.
            c.spawn((
                Node {
                    border_radius: BorderRadius::all(Val::Px(10.0)),
                    ..nodo(0.0, panel_y, PANEL_PX, PANEL_PX)
                },
                BackgroundColor(Color::srgb(0.16, 0.19, 0.24)),
            ))
            .with_children(|m| {
                m.spawn((
                    nodo(7.0, 7.0, PANEL_PX - 14.0, PANEL_PX - 14.0),
                    ImageNode::default(),
                    Lienzo,
                ));
                let luz = (PANEL_PX - 14.0) / LADO as f32;
                m.spawn((
                    Node {
                        border_radius: BorderRadius::all(Val::Px(6.0)),
                        ..nodo(7.0, 7.0, luz, luz)
                    },
                    BackgroundColor(Color::srgba(1.0, 0.55, 0.30, 0.45)),
                    Visibility::Hidden,
                    CursorDeLuz,
                ));
            });
            // Entre una y otro, los destellos ya puestos.
            let hueco = ancho - 2.0 * PANEL_PX;
            let puesto = 30.0;
            for i in 0..PUESTOS {
                let (columna, fila) = (i % 2, i / 2);
                let x0 = PANEL_PX + (hueco - 2.0 * puesto - 4.0) / 2.0;
                c.spawn((
                    Node {
                        border_radius: BorderRadius::all(Val::Px(4.0)),
                        ..nodo(
                            x0 + columna as f32 * (puesto + 4.0),
                            panel_y + fila as f32 * (puesto + 4.0),
                            puesto,
                            puesto,
                        )
                    },
                    BackgroundColor(Color::srgb(0.16, 0.19, 0.24)),
                    ImageNode::default(),
                    Visibility::Hidden,
                    Puesto(i),
                ));
            }
            // Su objeto plano: claro, con tinta.
            c.spawn((
                Node {
                    border_radius: BorderRadius::all(Val::Px(6.0)),
                    ..nodo(ancho - PANEL_PX, panel_y, PANEL_PX, PANEL_PX)
                },
                BackgroundColor(Color::srgb(0.90, 0.92, 0.90)),
            ))
            .with_children(|o| {
                for i in 0..CUADROS_QUE_VUELVEN {
                    o.spawn((
                        nodo(0.0, 0.0, 0.0, 0.0),
                        ImageNode::default(),
                        Visibility::Hidden,
                        LoQueVuelve(i),
                    ));
                }
            });
            // Quienes miran, al pie de la página.
            let miran = |izquierda: f32, arriba: f32, al_dibujar: bool| {
                (
                    nodo(izquierda, arriba, MIRAN_PX.x, MIRAN_PX.y),
                    ImageNode::new(assets.load("arte/valle/piezas/miran.png")),
                    Visibility::Hidden,
                    QuienesMiran { al_dibujar },
                )
            };
            c.spawn(miran((ancho - MIRAN_PX.x) / 2.0, paso * 7.4, false));
            let (derecha, _, ancho_derecha, _) = pieza.areas["notas"];
            c.spawn(miran(
                (derecha as f32 - x as f32) * q + (ancho_derecha as f32 * q - MIRAN_PX.x) / 2.0,
                paso * 10.6,
                true,
            ));
            // Lo enseñado: bajo el renglón de cada muestra, sus signos y,
            // junto a cada uno, lo que el narrador tiene apuntado.
            let casilla = ancho / SIGNOS_POR_MUESTRA as f32;
            for muestra in 0..MUESTRAS_A_LA_VISTA {
                let y = paso * (RENGLON_DE_LO_ENSENIADO + 2 + 2 * muestra) as f32
                    + (paso - SIGNO_PX) / 2.0;
                for puesto in 0..SIGNOS_POR_MUESTRA {
                    let x = casilla * puesto as f32;
                    c.spawn((
                        Node {
                            border_radius: BorderRadius::all(Val::Px(5.0)),
                            ..nodo(x - 3.0, y - 2.0, casilla - 4.0, SIGNO_PX + 4.0)
                        },
                        BackgroundColor(Color::srgba(1.0, 0.55, 0.30, 0.30)),
                        Visibility::Hidden,
                        MarcaDeMuestra(muestra, puesto),
                    ));
                    c.spawn((
                        nodo(x, y, SIGNO_PX, SIGNO_PX),
                        ImageNode::default(),
                        Visibility::Hidden,
                        SignoDeMuestra(muestra, puesto),
                    ));
                    c.spawn((
                        nodo(x + SIGNO_PX + 5.0, y - 3.0, casilla - SIGNO_PX - 8.0, paso),
                        Text::new(""),
                        piezas.letra(&assets, Letra::Mano, paso * 0.66),
                        TextColor(piezas.mano()),
                        NotaDeMuestra(muestra, puesto),
                    ));
                }
            }
        })
        .id();
    commands.entity(cuaderno).add_child(dibujo);
}

/// Quienes miran, cuando hay sitio para ellas en la página.
fn asomar_a_quienes_miran(
    juego: Res<Juego>,
    paneles: Res<Paneles>,
    luces: Res<Luces>,
    mut miran: Query<(&mut Visibility, &QuienesMiran)>,
) {
    if !paneles.cuaderno || paneles.hoja() != HOJA {
        return;
    }
    let ensenan = matriz().lo_enseniado(&juego.partida).is_some();
    let dibuja = luces.modo == Modo::Dibujar;
    for (mut visible, cual) in &mut miran {
        let asoman = if cual.al_dibujar {
            ensenan && dibuja
        } else {
            !ensenan
        };
        ver(&mut visible, asoman);
    }
}

fn ver(visible: &mut Visibility, si: bool) {
    let queda = if si {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    if *visible != queda {
        *visible = queda;
    }
}

fn poner_imagen(nodo: &mut ImageNode, imagen: Handle<Image>) {
    if nodo.image != imagen {
        nodo.image = imagen;
    }
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn pintar_el_dibujo(
    juego: Res<Juego>,
    paneles: Res<Paneles>,
    luces: Res<Luces>,
    piezas: Res<Piezas>,
    mut pintados: ResMut<Pintados>,
    mut imagenes: ResMut<Assets<Image>>,
    mut dibujo: Query<&mut Visibility, With<DibujoDeLaMatriz>>,
    mut lienzo: Query<&mut ImageNode, With<Lienzo>>,
    mut cursor: Query<(&mut Node, &mut Visibility), (With<CursorDeLuz>, Without<DibujoDeLaMatriz>)>,
    mut puestos: Query<
        (&mut ImageNode, &mut Visibility, &Puesto),
        (
            Without<Lienzo>,
            Without<DibujoDeLaMatriz>,
            Without<CursorDeLuz>,
        ),
    >,
    mut vuelve: Query<
        (&mut ImageNode, &mut Node, &mut Visibility, &LoQueVuelve),
        (
            Without<Lienzo>,
            Without<Puesto>,
            Without<DibujoDeLaMatriz>,
            Without<CursorDeLuz>,
        ),
    >,
    mut signos: Query<
        (&mut ImageNode, &mut Visibility, &SignoDeMuestra),
        (
            Without<Lienzo>,
            Without<Puesto>,
            Without<LoQueVuelve>,
            Without<DibujoDeLaMatriz>,
            Without<CursorDeLuz>,
        ),
    >,
    mut notas: Query<(&mut Text, &mut TextColor, &NotaDeMuestra)>,
    mut marcas: Query<
        (&mut Visibility, &MarcaDeMuestra),
        (
            Without<DibujoDeLaMatriz>,
            Without<CursorDeLuz>,
            Without<Puesto>,
            Without<LoQueVuelve>,
            Without<SignoDeMuestra>,
        ),
    >,
) {
    let Ok(mut visible) = dibujo.single_mut() else {
        return;
    };
    let abierta = paneles.cuaderno && paneles.hoja() == HOJA;
    ver(&mut visible, abierta);
    if !abierta {
        return;
    }
    let m = matriz();
    let partida = &juego.partida;
    let mut imagen = |lado: usize, luces: Vec<bool>, estilo: Estilo| {
        pintados.imagen(&mut imagenes, lado, luces, estilo)
    };

    // Las luces del narrador y el cursor de dibujar.
    if let Ok(mut nodo) = lienzo.single_mut() {
        poner_imagen(
            &mut nodo,
            imagen(LADO, luces_de(&luces.mesa.lienzo), Estilo::Luz),
        );
    }
    if let Ok((mut nodo, mut visible)) = cursor.single_mut() {
        ver(&mut visible, luces.modo == Modo::Dibujar);
        let luz = (PANEL_PX - 14.0) / LADO as f32;
        let (izquierda, arriba) = (
            Val::Px(7.0 + luces.celda.1 as f32 * luz),
            Val::Px(7.0 + luces.celda.0 as f32 * luz),
        );
        if nodo.left != izquierda || nodo.top != arriba {
            nodo.left = izquierda;
            nodo.top = arriba;
        }
    }
    for (mut nodo, mut visible, puesto) in &mut puestos {
        let cuadro = luces.mesa.mensaje.get(puesto.0);
        ver(&mut visible, cuadro.is_some());
        if let Some(c) = cuadro {
            poner_imagen(&mut nodo, imagen(LADO, luces_de(c), Estilo::Luz));
        }
    }

    // Su objeto plano: un cuadro grande o varios en rejilla.
    let cuantos = luces.vuelve.len().min(CUADROS_QUE_VUELVEN);
    let columnas = match cuantos {
        0 | 1 => 1,
        2..=4 => 2,
        _ => 3,
    };
    let lado_px = (PANEL_PX - 12.0) / columnas as f32 - 6.0;
    let filas = cuantos.div_ceil(columnas).max(1);
    let alto = filas as f32 * (lado_px + 6.0);
    for (mut nodo, mut sitio, mut visible, cual) in &mut vuelve {
        let v = luces.vuelve.get(cual.0).filter(|_| cual.0 < cuantos);
        ver(&mut visible, v.is_some());
        let Some(v) = v else { continue };
        let (lado, luces_) = luces_de_lo_que_vuelve(v);
        let estilo = match v {
            Vuelve::Cuadro(c) if matches!(m.leer_cuadro(c), Lectura::Signo(_)) => Estilo::Trazo,
            _ => Estilo::Tinta,
        };
        poner_imagen(&mut nodo, imagen(lado, luces_, estilo));
        let (columna, fila) = (cual.0 % columnas, cual.0 / columnas);
        let izquierda = Val::Px(9.0 + columna as f32 * (lado_px + 6.0));
        let arriba = Val::Px((PANEL_PX - alto) / 2.0 + 3.0 + fila as f32 * (lado_px + 6.0));
        let lado_px = Val::Px(lado_px);
        if sitio.left != izquierda || sitio.top != arriba || sitio.width != lado_px {
            sitio.left = izquierda;
            sitio.top = arriba;
            sitio.width = lado_px;
            sitio.height = lado_px;
        }
    }

    // Lo enseñado: los signos de cada muestra y lo apuntado junto a ellos.
    let muestras = m.lo_enseniado(partida).map(|(_, muestras)| muestras);
    let signo_en = |muestra: usize, puesto: usize| -> Option<usize> {
        let id = muestras?.get(muestra)?.signos.get(puesto)?;
        m.signos.iter().position(|s| &s.id == id)
    };
    let elegido = (luces.modo == Modo::Anotar)
        .then(|| signo_elegido(partida, &luces))
        .flatten();
    for (mut nodo, mut visible, sitio) in &mut signos {
        let signo = signo_en(sitio.0, sitio.1);
        ver(&mut visible, signo.is_some());
        if let Some(s) = signo {
            poner_imagen(
                &mut nodo,
                imagen(LADO, luces_de(&m.trazo(s)), Estilo::Trazo),
            );
        }
    }
    for (mut texto, mut color, sitio) in &mut notas {
        let (nota, tinta) = match signo_en(sitio.0, sitio.1) {
            // Lo sabido, en tinta; lo supuesto, a lápiz y entre interrogantes.
            Some(s) if m.fijo(partida, s) => (m.signos[s].palabra.clone(), piezas.mano()),
            Some(s) => (
                m.nota(partida, s)
                    .map_or("?".to_owned(), |palabra| format!("¿{palabra}?")),
                piezas.mano().with_alpha(0.55),
            ),
            None => (String::new(), piezas.mano()),
        };
        if texto.0 != nota {
            texto.0 = nota;
        }
        if color.0 != tinta {
            color.0 = tinta;
        }
    }
    for (mut visible, sitio) in &mut marcas {
        let signo = signo_en(sitio.0, sitio.1);
        ver(&mut visible, signo.is_some() && signo == elegido);
    }
}

/// Lo que ve quien prueba desde fuera: en la web, `window.yssa_matriz`.
#[cfg(target_arch = "wasm32")]
fn publicar_estado(
    juego: Res<Juego>,
    paneles: Res<Paneles>,
    luces: Res<Luces>,
    mut ultimo: Local<String>,
) {
    let m = matriz();
    let p = &juego.partida;
    let abierta = paneles.cuaderno && paneles.hoja() == HOJA;
    let limpio = |s: &str| s.replace('\\', " ").replace('"', "'").replace('\n', " ");
    let lienzo: Vec<String> = (0..LADO)
        .map(|f| {
            (0..LADO)
                .map(|c| {
                    if luces.mesa.lienzo.luz(f, c) {
                        '#'
                    } else {
                        '.'
                    }
                })
                .collect()
        })
        .collect();
    let (_, derecha) = paginas(p, &luces);
    let estado = format!(
        r#"{{"a_mano":{},"abierta":{},"modo":"{:?}","cursor":{},"celda":[{},{}],"lienzo":"{}","puestos":{},"se_lee":"{}","aviso":"{}","vuelve":{},"derecha":"{}","dias_abajo":{},"por_anotar":{},"alcance":"{}"}}"#,
        m.a_mano(p),
        abierta,
        luces.modo,
        luces.cursor,
        luces.celda.0,
        luces.celda.1,
        lienzo.join("/"),
        luces.mesa.mensaje.len(),
        limpio(&m.se_lee(p, &luces.mesa)),
        limpio(&luces.aviso),
        luces.vuelve.len(),
        limpio(&derecha),
        p.mundo.claves.get("dias_abajo").copied().unwrap_or(0),
        m.por_anotar(p).len(),
        p.al_alcance().join(","),
    );
    if estado == *ultimo {
        return;
    }
    if let Some(w) = web_sys::window() {
        let _ = js_sys::Reflect::set(&w, &"yssa_matriz".into(), &estado.as_str().into());
    }
    *ultimo = estado;
}

pub struct MatrizPlugin;

impl Plugin for MatrizPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Luces>()
            .init_resource::<Pintados>()
            .add_systems(
                Update,
                (
                    hacer_en_la_matriz
                        .after(crate::valle::hacer_lo_de_cada_dia)
                        .before(crate::valle::InterfazEscrita),
                    montar_el_dibujo,
                    (pintar_el_dibujo, asomar_a_quienes_miran).after(crate::valle::InterfazEscrita),
                ),
            );
        #[cfg(target_arch = "wasm32")]
        app.add_systems(Update, publicar_estado);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_hoja_de_la_matriz_no_es_ninguna_otra() {
        assert_eq!(HOJA, crate::vida::HOJAS.len() + 1);
        assert_ne!(HOJA, crate::banco::HOJA);
        assert_ne!(HOJA, crate::oficio::HOJA);
        assert_ne!(HOJA, crate::interiores::HOJA);
        // Y la matriz carga.
        assert!(es_de_la_matriz("numeros_y_formas"));
        assert!(es_de_la_matriz("propuesta_estudiar_primero"));
        assert!(!es_de_la_matriz("el_trapo"));
        // Lo del banco de medir no es de la matriz, ni al revés.
        assert!(!crate::banco::es_del_banco("numeros_y_formas"));
        assert!(!es_de_la_matriz("reviso_cable"));
    }

    #[test]
    fn dentro_de_la_capsula_la_matriz_esta_a_mano_y_dice_que_toca() {
        let mut juego = crate::valle::juego_de_circulo(4);
        let p = &mut juego.partida;
        assert!(!a_mano(p));
        p.mover_a(Some("capsula"));
        assert!(a_mano(p));
        let luces = Luces::default();
        let (izquierda, derecha) = paginas(p, &luces);
        assert!(izquierda.starts_with("La matriz de luces\n"));
        assert!(izquierda.ends_with("La matriz está a oscuras."));
        assert!(derecha.starts_with("Qué hacer\n» Dibujar con luces\n"));
        assert!(derecha.contains("los primos"), "{derecha}");
        // En el círculo de los relojes no hay matriz.
        let mut otro = crate::valle::juego_de_circulo(1);
        otro.partida.mover_a(Some("capsula"));
        assert!(!a_mano(&otro.partida));
    }

    #[test]
    fn cada_modo_tiene_su_ayuda_y_su_pagina() {
        let mut juego = crate::valle::juego_de_circulo(4);
        juego.partida.mover_a(Some("capsula"));
        let mut luces = Luces::default();
        for (modo, se_lee) in [
            (Modo::Menu, "Qué hacer"),
            (Modo::Dibujar, "Dibujar con luces"),
            (Modo::Sellos, "Del cuaderno"),
            // Sin nada que apuntar, se queda en el menú.
            (Modo::Anotar, "Qué hacer"),
        ] {
            luces.modo = modo;
            let (_, derecha) = paginas(&juego.partida, &luces);
            assert!(derecha.starts_with(se_lee), "{modo:?}: {derecha}");
            assert!(ayuda(&luces).contains("F  "));
        }
    }

    #[test]
    fn lo_que_vuelve_se_pinta_con_las_luces_que_dice() {
        let (lado, luces) = luces_de_lo_que_vuelve(&Vuelve::Luces(11));
        assert_eq!((lado, luces.iter().filter(|l| **l).count()), (LADO, 11));
        // Tres aros: el de fuera, el de en medio y el de dentro, con el
        // centro a oscuras.
        let (lado, luces) = luces_de_lo_que_vuelve(&Vuelve::TresAros);
        assert_eq!(lado, 11);
        let luz = |f: usize, c: usize| luces[f * lado + c];
        assert!(luz(0, 0) && luz(0, 5) && luz(10, 10));
        assert!(!luz(1, 1) && !luz(1, 5));
        assert!(luz(2, 2) && luz(2, 5));
        assert!(!luz(3, 3));
        assert!(luz(4, 4) && luz(4, 5) && luz(6, 6));
        assert!(!luz(5, 5));
        let imagen = pintar(lado, &luces, Estilo::Tinta);
        assert_eq!(imagen.width() as usize, lado * PX_POR_LUZ);
    }
}
