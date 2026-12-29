//! Lo que se ve antes de jugar: quién lo hizo, a quién se dedica, la pantalla
//! de título y la llegada al Valle.
//!
//! La llegada es una sola toma. La cámara entra entre los planos pintados de
//! `assets/arte/portada/` (los hace `tools/arte/portada/portada.py`), pasa
//! junto al narrador y Ari, cruza el vapor y baja sobre el mapa de verdad
//! hasta quedarse a la distancia de paseo: de ahí se sigue jugando sin corte.
//! Lo que se lee son las primeras líneas del cuaderno del lindero (Tomo I),
//! tal como están en el libro.
//!
//! Nada de esto dice qué son los grandes árboles.
//!
//! Se ve cada vez que se abre el juego. Quien sigue una partida entra por la
//! misma toma, pero el vapor se abre ya donde la dejó, que puede ser una casa
//! o la cápsula. Al volver desde la pausa solo pasa el vapor.
//!
//! Mientras dura no se pinta la interfaz del juego y los días no pasan. Quien
//! prueba se la salta con `?portada=0`; los parámetros de arranque que ya no
//! guardaban tampoco la enseñan. `?portada=titulo` y `?portada=llegada`
//! empiezan ahí.

use std::time::Duration;

use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;

use crate::guardado::Guardado;
use crate::interfaz::{Letra, Movimiento, Opcion, Pausa, Piezas};
use crate::menu::Menu;
use crate::sonido::{Efecto, QueSuene};
use crate::teclas::Pulsadas;
use crate::valle::{PAPEL_MAPA, parametro};

pub struct PortadaPlugin;

impl Plugin for PortadaPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Portada {
            con_cine: crate::cinematicas::hay(),
            ..default()
        })
        .add_systems(Startup, crear_la_camara)
        .add_systems(
            Startup,
            montar
                .after(crear_la_camara)
                .after(crate::guardado::buscar_lo_guardado),
        )
        .add_systems(
            PreUpdate,
            avanzar
                .after(crate::teclas::leer)
                .before(crate::interfaz::atender_pausa),
        )
        .add_systems(
            Update,
            (
                encender_la_camara,
                mover_los_planos,
                mover_lo_suelto,
                pintar_los_letreros,
                recoger,
            ),
        );
    }
}

/// La capa de la portada, el menú y el brillo: ninguna otra cámara la ve.
pub const CAPA: usize = 14;

/// La cámara que pinta delante del juego: la portada y los papeles del menú.
#[derive(Component)]
pub struct CamaraDeFrente;

/// Se queda con la interfaz del juego mientras no se tiene que ver.
#[derive(Component)]
struct Limbo;

// --- el tiempo ---------------------------------------------------------------

/// Los tres letreros del principio: cuándo empieza cada uno y cuánto se lee.
const LETREROS: [(f32, f32); 3] = [(0.5, 3.6), (4.6, 3.4), (8.5, 4.4)];
const FUNDIDO: f32 = 0.8;
const FIN_DE_LOS_CREDITOS: f32 = 13.2;

/// La llegada, en segundos desde que se elige empezar.
const EL_VAPOR_CUBRE: f32 = 19.5;
const FIN_DE_LA_LLEGADA: f32 = 30.0;
/// Lo que el vapor tarda en cerrarse, y lo mismo en abrirse.
const VAPOR: f32 = 2.4;
/// Al volver de la pausa, o al saltarse la toma, solo pasa el vapor.
const PASO_CORTO: f32 = 2.6;

/// Lo que se lee al llegar: desde cuándo, hasta cuándo y qué. Citas del
/// Tomo I: el cuaderno del lindero y el primer capítulo.
const CITAS: [(f32, f32, &str); 4] = [
    (
        1.6,
        6.6,
        "Año 391 de la Luz.\nHay un árbol grande nuevo junto a la piedra del lindero.",
    ),
    (7.4, 11.6, "Los viejos dicen que los árboles no llegan."),
    (12.4, 16.8, "Yo no digo nada. Anoto que está."),
    (22.2, 27.6, "Los domingos el Valle amanecía despacio."),
];

/// Lo más que se adelanta de una vez: un tirón de carga no se come una toma.
const PASO_MAXIMO: f32 = 0.1;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
enum Fase {
    #[default]
    Nada,
    Creditos,
    Titulo,
    /// La toma: entera en una partida nueva; hasta el vapor en una que sigue.
    Llegada,
    /// Se cruza el vapor y ya.
    Vuelta,
}

#[derive(Resource, Default)]
pub struct Portada {
    fase: Fase,
    /// Segundos en esta fase.
    t: f32,
    /// Segundos desde que se ven los planos, para lo que se mece.
    pub(crate) vida: f32,
    /// El mapa y los planos ya están: puede empezar.
    pub lista: bool,
    /// Hasta dónde se había entrado al saltarse la llegada.
    quedo: f32,
    /// La ranura elegida ya se puso en marcha.
    en_marcha: bool,
    /// Se vino desde la pausa, con el juego ya abierto: la llegada ya se vio.
    vuelve: bool,
    /// La partida elegida estaba empezada: no se baja sobre la calle.
    sigue: bool,
    /// La cinemática que se está viendo (`cinematicas.rs`).
    pub(crate) cine: Option<crate::cinematicas::Rodaje>,
    /// Acaba de terminar una: este cuadro se quitan sus láminas.
    pub(crate) recogiendo: bool,
    /// En esta partida se ven las cinemáticas.
    pub(crate) con_cine: bool,
}

/// Si el juego empieza por la portada con estos parámetros de arranque.
pub fn toca() -> bool {
    parametro("portada").as_deref() != Some("0")
        && parametro("tramo").is_none()
        && !cfg!(test)
        && std::env::var_os("YSSA_CAPTURAS").is_none()
}

pub(crate) fn suave(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Aparece, se queda y se va.
pub(crate) fn asoma(t: f32, desde: f32, hasta: f32, fundido: f32) -> f32 {
    suave((t - desde) / fundido).min(suave((hasta - t) / fundido))
}

impl Portada {
    pub fn empezar(&mut self) {
        self.fase = Fase::Creditos;
        self.vuelve = viene_de_jugar();
        let sin_creditos = matches!(parametro("portada").as_deref(), Some("titulo" | "llegada"));
        if self.vuelve || sin_creditos {
            self.t = FIN_DE_LOS_CREDITOS;
        }
    }

    /// Ya hay partida elegida: por dónde se entra en ella.
    fn entrar(&mut self, toca: Opcion) {
        self.sigue = toca == Opcion::Retomar;
        self.ir(if self.sigue && self.vuelve {
            Fase::Vuelta
        } else {
            Fase::Llegada
        });
    }

    /// Con el vapor cerrado del todo, quien sigue pasa a la mitad del paso
    /// corto: se abre sobre el sitio donde estaba.
    fn abrir_donde_estaba(&mut self) {
        if self.fase == Fase::Llegada && self.sigue && self.t >= EL_VAPOR_CUBRE {
            self.quedo = self.avance();
            self.ir(Fase::Vuelta);
            self.t = PASO_CORTO / 2.0;
        }
    }

    pub fn activa(&self) -> bool {
        self.fase != Fase::Nada || self.cine.is_some()
    }

    /// Los créditos, el título o la llegada: aún no se juega.
    pub(crate) fn antes_de_jugar(&self) -> bool {
        self.fase != Fase::Nada
    }

    /// La interfaz del juego no se tiene que ver. En una cinemática sí se ve
    /// mientras el vapor se cierra y mientras se abre.
    pub(crate) fn sin_interfaz(&self) -> bool {
        self.antes_de_jugar() || self.cine.is_some_and(|c| !c.se_ve_el_juego())
    }

    fn ir(&mut self, fase: Fase) {
        self.fase = fase;
        self.t = 0.0;
    }

    /// El vapor ya se abrió sobre el mapa de verdad.
    fn se_ve_el_mapa(&self) -> bool {
        if let Some(cine) = &self.cine {
            return cine.se_ve_el_juego();
        }
        match self.fase {
            Fase::Nada => true,
            Fase::Llegada => self.t >= EL_VAPOR_CUBRE,
            Fase::Vuelta => self.t >= PASO_CORTO / 2.0,
            Fase::Creditos | Fase::Titulo => false,
        }
    }

    /// No hace falta pintar el mapa: lo de delante lo tapa entero. Al
    /// principio y un poco antes de abrirse el vapor sí se pinta, para que el
    /// tirón de la primera vez no se vea.
    pub fn tapa_el_mapa(&self) -> bool {
        if let Some(cine) = &self.cine {
            return cine.tapa_el_juego();
        }
        let falta = match self.fase {
            Fase::Nada => return false,
            Fase::Creditos | Fase::Titulo => f32::MAX,
            Fase::Llegada => EL_VAPOR_CUBRE - self.t,
            Fase::Vuelta => PASO_CORTO / 2.0 - self.t,
        };
        self.vida > 0.4 && falta > 0.5
    }

    /// Por cuánto se multiplica la cercanía de la cámara del mapa: al llegar
    /// se ve el Valle entero y se baja hasta la calle.
    pub fn acercamiento(&self) -> f32 {
        if self.fase != Fase::Llegada || !self.se_ve_el_mapa() {
            return 1.0;
        }
        let k = suave((self.t - EL_VAPOR_CUBRE) / (FIN_DE_LA_LLEGADA - EL_VAPOR_CUBRE - 0.6));
        // En proporciones iguales: así se baja al mismo ritmo todo el rato.
        DESDE_LO_ALTO.powf(1.0 - k)
    }

    /// Cuántas pistas de la música suenan, si las manda la portada.
    pub fn pistas(&self) -> Option<usize> {
        if let Some(cine) = &self.cine {
            return cine.pistas();
        }
        match self.fase {
            Fase::Nada | Fase::Vuelta => None,
            Fase::Creditos => Some(1),
            Fase::Titulo => Some(3),
            Fase::Llegada if self.t < EL_VAPOR_CUBRE + 4.0 => Some(5),
            Fase::Llegada => None,
        }
    }

    /// Cuánto se ha metido la cámara entre los planos.
    fn avance(&self) -> f32 {
        match self.fase {
            Fase::Llegada => HASTA_DENTRO * suave(self.t / (EL_VAPOR_CUBRE + 1.5)),
            Fase::Vuelta => self.quedo,
            _ => 0.0,
        }
    }

    /// Cuánto tapa el vapor, de 0 a 1.
    fn vapor(&self) -> f32 {
        if let Some(cine) = &self.cine {
            return cine.vapor();
        }
        let en = |centro: f32, ancho: f32| 1.0 - suave((self.t - centro).abs() / ancho);
        match self.fase {
            Fase::Llegada => en(EL_VAPOR_CUBRE, VAPOR),
            Fase::Vuelta => en(PASO_CORTO / 2.0, PASO_CORTO / 2.0),
            _ => 0.0,
        }
    }
}

/// La cercanía del mapa al abrirse el vapor, respecto a la de paseo.
const DESDE_LO_ALTO: f32 = 0.24;
/// Hasta dónde llega la cámara. El plano del Valle está a 5,2.
const HASTA_DENTRO: f32 = 4.0;

// --- volver aquí desde la partida ---------------------------------------------

/// ¿Hay forma de volver a la pantalla de título?
pub fn se_puede_volver() -> bool {
    cfg!(not(target_os = "horizon"))
}

/// Vuelve a empezar el juego por el título: la página se recarga, o el
/// programa se abre otra vez. Lo guardado sigue en su ranura.
pub fn volver_al_inicio(salir: &mut MessageWriter<AppExit>) {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = &salir;
        if let Some(ventana) = web_sys::window() {
            if let Ok(Some(s)) = ventana.session_storage() {
                let _ = s.set_item(AL_TITULO, "1");
            }
            let _ = ventana.location().reload();
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let otra = std::env::current_exe().and_then(|juego| {
            std::process::Command::new(juego)
                .args(std::env::args_os().skip(1))
                .env(AL_TITULO, "1")
                .spawn()
        });
        match otra {
            Ok(_) => {
                salir.write(AppExit::Success);
            }
            Err(e) => warn!("no se pudo volver al inicio: {e}"),
        }
    }
}

const AL_TITULO: &str = "YSSA_AL_TITULO";

/// Los créditos se leen al abrir el juego, no cada vez que se vuelve.
fn viene_de_jugar() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        let guardado = web_sys::window().and_then(|v| v.session_storage().ok().flatten());
        let viene = guardado
            .as_ref()
            .and_then(|s| s.get_item(AL_TITULO).ok().flatten())
            .is_some();
        if let Some(s) = guardado.filter(|_| viene) {
            let _ = s.remove_item(AL_TITULO);
        }
        viene
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::env::var_os(AL_TITULO).is_some()
    }
}

// --- las piezas --------------------------------------------------------------

/// Un plano pintado: a qué hondura está. Todos miden 1920 × 1200 y se
/// pintaron para verse enteros desde fuera.
#[derive(Component)]
struct Plano {
    hondura: f32,
    /// Lo que se mece, en px de la lámina.
    mece: f32,
}

const PLANOS: [(&str, f32, f32); 9] = [
    ("cielo", 60.0, 0.0),
    ("lejos", 14.0, 0.0),
    ("medio", 7.5, 0.0),
    ("valle", 5.2, 0.0),
    ("ventanas", 5.2, 0.0),
    ("rayos", 4.2, 14.0),
    ("loma", 2.1, 0.0),
    ("cerca", 1.55, 0.0),
    ("hojas", 1.3, 7.0),
];
const LAMINA: Vec2 = Vec2::new(1920.0, 1200.0);
/// Hacia dónde se avanza, en px de la lámina, y a qué altura de la pantalla
/// queda ese punto (0 arriba, 1 abajo).
const HACIA: Vec2 = Vec2::new(960.0, 660.0);
const ALTURA_DEL_PUNTO: f32 = 0.55;
/// Un plano se deshace cuando la cámara lo va a tocar.
const SE_DESHACE_A: f32 = 0.5;

#[derive(Component)]
struct DeLaPortada;
/// Lo que se va en cuanto se ve el mapa.
#[derive(Component)]
struct DeLosPlanos;
#[derive(Component)]
struct Mota(f32);
#[derive(Component)]
struct Ave(f32);
#[derive(Component)]
struct Vapor(usize);
/// El papel que hay detrás del vapor, para que tape del todo.
#[derive(Component)]
struct PapelDelVapor;
#[derive(Resource)]
struct PosesDelAve([Handle<Image>; 2]);

/// Un letrero de los créditos; todo lo que cuelga de él aparece a la vez.
#[derive(Component)]
struct Letrero(usize);
#[derive(Component)]
struct PapelDeCreditos;
#[derive(Component)]
struct Logotipo;
#[derive(Component)]
struct Cita;
#[derive(Component)]
struct Saltar;

const SUELTOS: [&str; 7] = [
    "bruma",
    "mota",
    "ave_1",
    "ave_2",
    "tecnodyne",
    "logotipo",
    "brotes",
];

fn ruta(archivo: &str) -> String {
    format!("arte/portada/{archivo}.png")
}

/// Lo que tiene que estar cargado antes de empezar.
pub fn imagenes(assets: &AssetServer) -> impl Iterator<Item = Handle<Image>> {
    PLANOS
        .iter()
        .map(|p| p.0)
        .chain(SUELTOS)
        .map(|a| assets.load(ruta(a)))
}

/// Un número entre 0 y 1, siempre el mismo para el mismo `n`.
fn azar(n: usize) -> f32 {
    ((n as u32).wrapping_mul(2_654_435_761) >> 8) as f32 / 16_777_216.0
}

pub fn crear_la_camara(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        Camera {
            order: 90,
            is_active: false,
            clear_color: ClearColorConfig::None,
            ..default()
        },
        RenderLayers::layer(CAPA),
        CamaraDeFrente,
    ));
}

/// El vapor y el papel que lleva detrás, delante de todo lo pintado.
pub(crate) fn echar_el_vapor(commands: &mut Commands, assets: &AssetServer) {
    let capa = || RenderLayers::layer(CAPA);
    commands.spawn((
        Sprite::from_color(PAPEL_MAPA.with_alpha(0.0), Vec2::ONE),
        Transform::from_xyz(0.0, 0.0, 30.0),
        capa(),
        PapelDelVapor,
        DeLaPortada,
    ));
    for i in 0..4 {
        commands.spawn((
            Sprite {
                image: assets.load(ruta("bruma")),
                color: Color::NONE,
                ..default()
            },
            Transform::from_xyz(0.0, 0.0, 31.0 + i as f32),
            capa(),
            Vapor(i),
            DeLaPortada,
        ));
    }
}

fn montar(
    mut commands: Commands,
    portada: Res<Portada>,
    assets: Res<AssetServer>,
    piezas: Res<Piezas>,
    camara: Query<Entity, With<CamaraDeFrente>>,
) {
    let Ok(camara) = camara.single() else { return };
    if !portada.activa() {
        return;
    }
    let capa = || RenderLayers::layer(CAPA);
    commands.spawn((
        Camera2d,
        Camera {
            order: -90,
            is_active: false,
            ..default()
        },
        capa(),
        IsDefaultUiCamera,
        Limbo,
    ));
    for (i, (archivo, hondura, mece)) in PLANOS.iter().enumerate() {
        commands.spawn((
            Sprite {
                image: assets.load(ruta(archivo)),
                custom_size: Some(LAMINA),
                ..default()
            },
            Transform::from_xyz(0.0, 0.0, i as f32),
            capa(),
            Plano {
                hondura: *hondura,
                mece: *mece,
            },
            DeLosPlanos,
            DeLaPortada,
        ));
    }
    for i in 0..44 {
        commands.spawn((
            Sprite {
                image: assets.load(ruta("mota")),
                color: Color::NONE,
                ..default()
            },
            // Unas pasan por delante de los troncos y otras por detrás.
            Transform::from_xyz(0.0, 0.0, if i % 3 == 0 { 8.5 } else { 5.5 }),
            capa(),
            Mota(i as f32),
            DeLosPlanos,
            DeLaPortada,
        ));
    }
    let poses = [assets.load(ruta("ave_1")), assets.load(ruta("ave_2"))];
    for i in 0..6 {
        commands.spawn((
            Sprite::from_image(poses[0].clone()),
            Transform::from_xyz(0.0, 0.0, 2.5),
            capa(),
            Ave(i as f32),
            DeLosPlanos,
            DeLaPortada,
        ));
    }
    commands.insert_resource(PosesDelAve(poses));
    echar_el_vapor(&mut commands, &assets);

    let entera = || Node {
        position_type: PositionType::Absolute,
        width: Val::Percent(100.0),
        height: Val::Percent(100.0),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        row_gap: Val::Px(18.0),
        ..default()
    };
    let transparente = Color::srgba(0.0, 0.0, 0.0, 0.0);
    let escribe = |t: &str, letra: Letra, px: f32, color: Color| {
        (
            Text::new(t),
            piezas.letra(&assets, letra, px),
            TextLayout::justify(Justify::Center),
            TextColor(color.with_alpha(0.0)),
        )
    };
    let dibujo = |archivo: &str, ancho: f32, alto: f32| {
        (
            Node {
                width: Val::Px(ancho),
                height: Val::Px(alto),
                ..default()
            },
            ImageNode::new(assets.load(ruta(archivo))).with_color(Color::WHITE.with_alpha(0.0)),
        )
    };
    // El papel tapa el juego desde el primer cuadro, mientras carga.
    commands.spawn((
        entera(),
        BackgroundColor(PAPEL_DE_CREDITOS),
        UiTargetCamera(camara),
        GlobalZIndex(41),
        PapelDeCreditos,
        DeLaPortada,
    ));
    let letrero = |i: usize| {
        (
            entera(),
            UiTargetCamera(camara),
            GlobalZIndex(42),
            Letrero(i),
            DeLaPortada,
        )
    };
    let (tinta, mano) = (piezas.tinta(), piezas.mano());
    commands.spawn(letrero(0)).with_children(|l| {
        l.spawn(escribe("Producido por", Letra::Cursiva, 26.0, mano));
        l.spawn(dibujo("tecnodyne", 560.0, 137.0));
    });
    commands.spawn(letrero(1)).with_children(|l| {
        l.spawn(escribe("Director y escritor", Letra::Cursiva, 26.0, mano));
        l.spawn(escribe("Estuardo Sandoval", Letra::Normal, 54.0, tinta));
    });
    commands.spawn(letrero(2)).with_children(|l| {
        l.spawn(dibujo("brotes", 330.0, 138.0));
        l.spawn(escribe("Dedicado a", Letra::Cursiva, 26.0, mano));
        l.spawn(escribe(
            "Santiago, Diego y Elena",
            Letra::Normal,
            44.0,
            tinta,
        ));
    });
    commands
        .spawn((
            Node {
                justify_content: JustifyContent::FlexStart,
                padding: UiRect::top(Val::Percent(3.0)),
                ..entera()
            },
            UiTargetCamera(camara),
            GlobalZIndex(43),
            DeLaPortada,
        ))
        .with_children(|l| {
            l.spawn((dibujo("logotipo", 596.0, 250.0), Logotipo));
        });
    commands
        .spawn((
            Node {
                justify_content: JustifyContent::FlexStart,
                padding: UiRect::top(Val::Percent(9.0)),
                ..entera()
            },
            UiTargetCamera(camara),
            GlobalZIndex(44),
            DeLaPortada,
        ))
        .with_children(|l| {
            l.spawn((
                escribe("", Letra::Mano, 40.0, mano),
                // Un halo de papel, para leerse también sobre el mapa.
                BoxShadow::new(
                    transparente,
                    Val::ZERO,
                    Val::ZERO,
                    Val::Px(16.0),
                    Val::Px(26.0),
                ),
                Cita,
            ));
        });
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(26.0),
            bottom: Val::Px(18.0),
            ..default()
        },
        escribe("Enter  saltar", Letra::Cursiva, 16.0, mano),
        UiTargetCamera(camara),
        GlobalZIndex(45),
        Saltar,
        DeLaPortada,
    ));
}

const PAPEL_DE_CREDITOS: Color = Color::srgb(0.984, 0.965, 0.925);

// --- lo que pasa -------------------------------------------------------------

pub(crate) fn avanzar(
    time: Res<Time<Real>>,
    mut portada: ResMut<Portada>,
    mut menu: ResMut<Menu>,
    mut guardado: ResMut<Guardado>,
    mut pausa: ResMut<Pausa>,
    mut tiempo: ResMut<Time<Virtual>>,
    mut pulsadas: ResMut<Pulsadas>,
    mut teclado: ResMut<ButtonInput<KeyCode>>,
    raton: Res<ButtonInput<MouseButton>>,
    movimiento: Res<Movimiento>,
    mut suene: ResMut<QueSuene>,
) {
    // Las cinemáticas llevan su propio paso.
    if !portada.antes_de_jugar() {
        return;
    }
    let salta = pulsadas.alguna(&[
        KeyCode::Enter,
        KeyCode::Space,
        KeyCode::Escape,
        KeyCode::KeyE,
    ]) || raton.just_pressed(MouseButton::Left);
    // Ninguna tecla llega al juego que espera debajo.
    pulsadas.vaciar();
    teclado.reset_all();
    if !portada.lista {
        return;
    }
    let dt = time.delta().min(Duration::from_secs_f32(PASO_MAXIMO));
    portada.t += dt.as_secs_f32();
    portada.vida += dt.as_secs_f32();
    match portada.fase {
        Fase::Nada => {}
        Fase::Creditos => {
            if salta {
                // Al siguiente letrero; tras el último, al título.
                let siguiente = LETREROS.iter().map(|l| l.0).find(|d| *d > portada.t);
                portada.t = siguiente.unwrap_or(FIN_DE_LOS_CREDITOS);
            }
            if portada.t >= FIN_DE_LOS_CREDITOS {
                portada.ir(Fase::Titulo);
                if parametro("portada").as_deref() == Some("llegada") {
                    portada.ir(Fase::Llegada);
                    portada.en_marcha = true;
                } else {
                    menu.abrir_titulo();
                }
            }
        }
        Fase::Titulo => {
            let Some(ranura) = menu.elegida.take() else {
                return;
            };
            menu.cerrar();
            suene.0.push(Efecto::Apertura);
            let toca = guardado.jugar_en(ranura);
            portada.entrar(toca);
            // La abre `guardado::atender_la_portada`, como siempre.
            pausa.abrir_portada();
            pausa.elegida = Some(toca);
            portada.en_marcha = true;
        }
        Fase::Llegada => {
            // Sin tomas en movimiento para quien no las quiere: del título se
            // pasa al mapa por el vapor.
            if movimiento.reducido && portada.t < EL_VAPOR_CUBRE - VAPOR {
                portada.t = EL_VAPOR_CUBRE - VAPOR;
            }
            // Quien aporrea Enter en el menú no se la salta sin querer.
            if salta && portada.t > 1.2 {
                if portada.t < EL_VAPOR_CUBRE - VAPOR {
                    portada.quedo = portada.avance();
                    portada.ir(Fase::Vuelta);
                } else if portada.t >= EL_VAPOR_CUBRE + VAPOR {
                    portada.ir(Fase::Nada);
                }
            }
            if portada.t >= FIN_DE_LA_LLEGADA {
                portada.ir(Fase::Nada);
            }
            portada.abrir_donde_estaba();
        }
        Fase::Vuelta => {
            if portada.t >= PASO_CORTO {
                portada.ir(Fase::Nada);
            }
        }
    }
    // Mientras se ven los planos, el juego de debajo está quieto; al abrirse
    // el vapor ya tiene que haber viento y gente andando.
    let quieto = portada.activa() && !portada.se_ve_el_mapa();
    if quieto && !tiempo.is_paused() {
        tiempo.pause();
    } else if !quieto && tiempo.is_paused() && portada.en_marcha {
        tiempo.unpause();
    }
}

/// La cámara de delante solo pinta cuando hay algo delante.
fn encender_la_camara(
    portada: Res<Portada>,
    menu: Res<Menu>,
    mut camara: Query<&mut Camera, With<CamaraDeFrente>>,
) {
    let Ok(mut c) = camara.single_mut() else {
        return;
    };
    let hace_falta = portada.activa() || menu.abierto();
    if c.is_active != hace_falta {
        c.is_active = hace_falta;
    }
    let tapa = !portada.se_ve_el_mapa();
    if tapa != matches!(c.clear_color, ClearColorConfig::Custom(_)) {
        c.clear_color = if tapa {
            ClearColorConfig::Custom(PAPEL_DE_CREDITOS)
        } else {
            ClearColorConfig::None
        };
    }
}

pub(crate) fn ventana_de(ventana: &Query<&Window>) -> Vec2 {
    ventana
        .single()
        .map(|v| Vec2::new(v.width(), v.height()))
        .unwrap_or(Vec2::new(1280.0, 720.0))
}

/// Px de pantalla por px de lámina, vista desde fuera: lo justo para que
/// cubra la ventana, y un poco más para poder mecerse.
fn cubrir(ventana: Vec2) -> f32 {
    (ventana.x / LAMINA.x).max(ventana.y / LAMINA.y) * 1.03
}

/// Dónde y a qué tamaño se ve un plano con la cámara así de dentro.
/// Devuelve el centro, la escala y lo opaco que está.
fn encuadrar(hondura: f32, avance: f32, lado: f32, ventana: Vec2) -> (Vec2, f32, f32) {
    let falta = hondura - avance;
    if falta <= 0.02 {
        return (Vec2::ZERO, 0.0, 0.0);
    }
    let k = cubrir(ventana);
    let s = k * hondura / falta;
    // Al entrar, la cámara sube: el suelo se abre hacia abajo y se ve entre
    // las casas en vez de por encima.
    let sube = 4.1 * (avance / HASTA_DENTRO).powi(2) * 300.0 * k / falta;
    let corre = lado * 300.0 * k / falta;
    let punto = (0.5 - ALTURA_DEL_PUNTO) * ventana.y;
    let centro = Vec2::new(
        (LAMINA.x / 2.0 - HACIA.x) * s - corre,
        punto + (HACIA.y - LAMINA.y / 2.0) * s + sube,
    );
    (centro, s, (falta / SE_DESHACE_A).min(1.0))
}

fn mover_los_planos(
    portada: Res<Portada>,
    movimiento: Res<Movimiento>,
    ventana: Query<&Window>,
    mut planos: Query<(&Plano, &mut Transform, &mut Sprite)>,
    mut a_la_vista: Query<&mut Visibility, With<DeLosPlanos>>,
) {
    if !portada.activa() || planos.is_empty() {
        return;
    }
    // Debajo del papel de los créditos no hay por qué pintarlos, salvo al
    // principio, para que estén a punto.
    let tapados = portada.fase == Fase::Creditos && portada.vida > 0.4;
    for mut ve in &mut a_la_vista {
        ve.set_if_neq(if tapados {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
    let ventana = ventana_de(&ventana);
    let v = if movimiento.reducido {
        0.0
    } else {
        portada.vida
    };
    // En el título la cámara se mece apenas: los planos se separan.
    let lado = 0.035 * (v * 0.23).sin();
    let avance = portada.avance();
    for (p, mut tr, mut sprite) in &mut planos {
        let (centro, s, alfa) = encuadrar(p.hondura, avance, lado, ventana);
        let mece = Vec2::new((v * 0.7).sin(), (v * 0.9).cos() * 0.5) * p.mece * s;
        tr.translation.x = centro.x + mece.x;
        tr.translation.y = centro.y + mece.y;
        tr.scale = Vec3::new(s.max(0.001), s.max(0.001), 1.0);
        // La luz de las ventanas y la de los rayos respiran.
        let vive = if p.hondura == 5.2 && tr.translation.z == 4.0 {
            0.82 + 0.10 * (v * 1.3).sin() + 0.08 * (v * 3.1).sin()
        } else if p.mece > 10.0 {
            0.62 + 0.16 * (v * 0.31).sin()
        } else {
            1.0
        };
        sprite.color = Color::WHITE.with_alpha(alfa * vive);
    }
}

fn mover_lo_suelto(
    portada: Res<Portada>,
    movimiento: Res<Movimiento>,
    ventana: Query<&Window>,
    poses: Option<Res<PosesDelAve>>,
    mut motas: Query<(&Mota, &mut Transform, &mut Sprite), (Without<Ave>, Without<Vapor>)>,
    mut aves: Query<(&Ave, &mut Transform, &mut Sprite), (Without<Mota>, Without<Vapor>)>,
    mut vapores: Query<(&Vapor, &mut Transform, &mut Sprite), (Without<Mota>, Without<Ave>)>,
    mut papel: Query<
        (&mut Transform, &mut Sprite),
        (
            With<PapelDelVapor>,
            Without<Mota>,
            Without<Ave>,
            Without<Vapor>,
        ),
    >,
) {
    if !portada.activa() {
        return;
    }
    let ventana = ventana_de(&ventana);
    let v = if movimiento.reducido {
        0.0
    } else {
        portada.vida
    };
    let k = cubrir(ventana);
    let avance = portada.avance();
    // Polvo en la luz: sube despacio y se aparta al avanzar.
    for (m, mut tr, mut sprite) in &mut motas {
        let i = m.0 as usize;
        let (a, b, c) = (azar(i + 1), azar(i + 101), azar(i + 211));
        let hondura = 1.6 + 3.0 * c;
        let falta = hondura - avance * 0.8;
        if falta < 0.2 {
            sprite.color = Color::NONE;
            continue;
        }
        let alto = (b + v * (0.006 + 0.010 * a)).fract();
        let x = (a - 0.5) * 1.1 + 0.02 * (v * (0.3 + 0.4 * b) + 6.0 * c).sin();
        let s = hondura / falta;
        tr.translation.x = x * ventana.x * s;
        tr.translation.y = (alto - 0.5) * ventana.y * s;
        tr.scale = Vec3::splat(k * s * (0.18 + 0.30 * c));
        let nace_y_muere = (alto * std::f32::consts::PI).sin();
        let late = 0.55 + 0.45 * (v * (0.7 + b) + 9.0 * a).sin();
        sprite.color = Color::WHITE.with_alpha(0.85 * nace_y_muere * late * falta.min(1.0));
    }
    // Una bandada pequeña que cruza por delante de los árboles de lejos.
    for (ave, mut tr, mut sprite) in &mut aves {
        let i = ave.0;
        let cruza = (v * 0.034 + 0.12).fract() * 1.7 - 0.85;
        let s = 9.0 / (9.0 - avance);
        let x = cruza - 0.035 * i;
        let y = 0.13 + 0.028 * ((i * 1.9).sin()) + 0.012 * (v * 0.8 + i).sin() - 0.05 * cruza;
        tr.translation.x = x * ventana.x * s;
        tr.translation.y = y * ventana.y * s;
        tr.scale = Vec3::splat(k * s * (0.52 + 0.05 * (i * 2.3).cos()));
        let bate = (v * 2.6 + i * 0.37).fract() < 0.5;
        if let Some(p) = &poses {
            let pose = &p.0[usize::from(bate)];
            if sprite.image != *pose {
                sprite.image = pose.clone();
            }
        }
        sprite.color = Color::WHITE.with_alpha(if movimiento.reducido { 0.0 } else { 0.62 });
    }
    let tapa = portada.vapor();
    if let Ok((mut tr, mut sprite)) = papel.single_mut() {
        tr.scale = ventana.extend(1.0) * 1.1;
        // El papel tapa solo en lo más cerrado: antes y después, jirones.
        let del_todo = suave((tapa - 0.45) / 0.45);
        sprite.color = PAPEL_MAPA.with_alpha(del_todo);
    }
    for (n, mut tr, mut sprite) in &mut vapores {
        let i = n.0 as f32;
        let lado = if n.0 % 2 == 0 { 1.0 } else { -1.0 };
        // Se cierra desde los lados y se abre hacia fuera, creciendo.
        let abre = 1.0 - tapa;
        tr.translation.x = lado * (0.12 + 0.42 * abre) * ventana.x + 40.0 * (v * 0.3 + i).sin();
        tr.translation.y = (i - 1.5) * 0.24 * ventana.y * (1.0 + 0.4 * abre);
        // La lámina de la bruma mide 960 × 600.
        tr.scale = Vec3::splat(k * (2.0 + 0.8 * abre + 0.12 * i));
        sprite.color = Color::WHITE.with_alpha(suave(tapa * 1.5));
    }
}

fn pintar_los_letreros(
    portada: Res<Portada>,
    menu: Res<Menu>,
    mut papel: Query<&mut BackgroundColor, With<PapelDeCreditos>>,
    letreros: Query<(&Letrero, &Children)>,
    mut logotipo: Query<&mut ImageNode, With<Logotipo>>,
    mut dibujos: Query<&mut ImageNode, Without<Logotipo>>,
    mut cita: Query<(&mut Text, &mut TextColor, &mut BoxShadow), With<Cita>>,
    mut textos: Query<&mut TextColor, (Without<Cita>, Without<Saltar>)>,
    mut saltar: Query<&mut TextColor, (With<Saltar>, Without<Cita>)>,
) {
    if !portada.activa() {
        return;
    }
    let t = portada.t;
    let en_creditos = portada.fase == Fase::Creditos;
    if let Ok(mut p) = papel.single_mut() {
        let alfa = match portada.fase {
            Fase::Creditos => 1.0,
            Fase::Titulo => 1.0 - suave(t / 1.8),
            _ => 0.0,
        };
        p.0 = PAPEL_DE_CREDITOS.with_alpha(alfa);
    }
    for (l, hijos) in &letreros {
        let (desde, dura) = LETREROS[l.0];
        let alfa = if en_creditos {
            asoma(t, desde, desde + dura, FUNDIDO)
        } else {
            0.0
        };
        for h in hijos.iter() {
            if let Ok(mut c) = textos.get_mut(h) {
                c.0.set_alpha(alfa);
            }
            if let Ok(mut i) = dibujos.get_mut(h) {
                i.color.set_alpha(alfa);
            }
        }
    }
    if let Ok(mut l) = logotipo.single_mut() {
        // Con un papel del menú delante, el título se aparta.
        let quiere = match portada.fase {
            Fase::Titulo if menu.en_el_titulo() => suave((t - 0.9) / 1.4),
            Fase::Llegada | Fase::Vuelta => l.color.alpha().min(1.0 - suave(t / 1.1)),
            _ => 0.0,
        };
        l.color.set_alpha(quiere);
    }
    if let Ok((mut texto, mut color, mut halo)) = cita.single_mut() {
        let ahora = (portada.fase == Fase::Llegada)
            .then(|| CITAS.iter().find(|c| (c.0..c.1).contains(&t)))
            .flatten();
        let alfa = ahora.map_or(0.0, |c| asoma(t, c.0, c.1, 0.9));
        if let Some(c) = ahora
            && texto.0 != c.2
        {
            texto.0 = c.2.into();
        }
        color.0.set_alpha(alfa);
        let hace_falta = if portada.se_ve_el_mapa() { 0.92 } else { 0.0 };
        for h in &mut halo.0 {
            h.color = PAPEL_DE_CREDITOS.with_alpha(alfa * hace_falta);
        }
    }
    if let Ok(mut color) = saltar.single_mut() {
        let se_puede = match portada.fase {
            Fase::Llegada => {
                t < EL_VAPOR_CUBRE - VAPOR
                    || (EL_VAPOR_CUBRE + VAPOR..FIN_DE_LA_LLEGADA).contains(&t)
            }
            Fase::Creditos => portada.lista,
            _ => false,
        };
        // Sobre el papel, en sepia; sobre los troncos y el mapa, en claro.
        if portada.fase == Fase::Llegada {
            color.0 = PAPEL_DE_CREDITOS;
        }
        color.0.set_alpha(if se_puede { 0.75 } else { 0.0 });
    }
}

/// Al llegar se quita todo: los planos pesan y ya no vuelven.
fn recoger(
    mut commands: Commands,
    portada: Res<Portada>,
    planos: Query<Entity, With<DeLosPlanos>>,
    todo: Query<Entity, Or<(With<DeLaPortada>, With<Limbo>)>>,
) {
    if !portada.activa() {
        for e in &todo {
            commands.entity(e).despawn();
        }
        if !todo.is_empty() {
            commands.remove_resource::<PosesDelAve>();
        }
    } else if portada.se_ve_el_mapa() {
        for e in &planos {
            commands.entity(e).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn los_sistemas_no_se_pisan() {
        let mut mundo = World::new();
        IntoSystem::into_system(crear_la_camara).initialize(&mut mundo);
        IntoSystem::into_system(montar).initialize(&mut mundo);
        IntoSystem::into_system(avanzar).initialize(&mut mundo);
        IntoSystem::into_system(encender_la_camara).initialize(&mut mundo);
        IntoSystem::into_system(mover_los_planos).initialize(&mut mundo);
        IntoSystem::into_system(mover_lo_suelto).initialize(&mut mundo);
        IntoSystem::into_system(pintar_los_letreros).initialize(&mut mundo);
        IntoSystem::into_system(recoger).initialize(&mut mundo);
    }

    fn en(fase: Fase, t: f32) -> Portada {
        Portada {
            fase,
            t,
            ..default()
        }
    }

    #[test]
    fn cada_letrero_acaba_antes_de_que_empiece_el_siguiente() {
        for par in LETREROS.windows(2) {
            assert!(par[0].0 + par[0].1 <= par[1].0, "{par:?}");
        }
        let (desde, dura) = LETREROS[2];
        assert!(desde + dura <= FIN_DE_LOS_CREDITOS);
        // Da tiempo a leer: al menos dos segundos a la vista del todo.
        for (_, dura) in LETREROS {
            assert!(dura - 2.0 * FUNDIDO >= 1.7);
        }
        for par in CITAS.windows(2) {
            assert!(par[0].1 < par[1].0);
        }
    }

    #[test]
    fn la_llegada_acaba_justo_donde_se_juega() {
        // De lejos al abrirse el vapor, y a la distancia de paseo al final.
        assert!((en(Fase::Llegada, EL_VAPOR_CUBRE).acercamiento() - DESDE_LO_ALTO).abs() < 1e-4);
        assert!((en(Fase::Llegada, FIN_DE_LA_LLEGADA).acercamiento() - 1.0).abs() < 1e-4);
        assert_eq!(en(Fase::Nada, 0.0).acercamiento(), 1.0);
        // Y siempre bajando.
        let pasos: Vec<f32> = (0..50)
            .map(|i| en(Fase::Llegada, EL_VAPOR_CUBRE + i as f32 * 0.21).acercamiento())
            .collect();
        assert!(pasos.windows(2).all(|p| p[0] <= p[1]));
    }

    #[test]
    fn la_llegada_se_ve_tambien_al_seguir_una_partida() {
        for (toca, vuelve, fase) in [
            (Opcion::Empezar, false, Fase::Llegada),
            (Opcion::Empezar, true, Fase::Llegada),
            (Opcion::Retomar, false, Fase::Llegada),
            // De la pausa al título y otra vez dentro: ya se vio.
            (Opcion::Retomar, true, Fase::Vuelta),
        ] {
            let mut p = Portada {
                vuelve,
                ..default()
            };
            p.entrar(toca);
            assert_eq!(p.fase, fase, "{toca:?}, vuelve: {vuelve}");
        }
    }

    #[test]
    fn quien_sigue_sale_del_vapor_donde_estaba() {
        let mut p = en(Fase::Llegada, EL_VAPOR_CUBRE - 0.1);
        p.sigue = true;
        p.abrir_donde_estaba();
        assert_eq!(p.fase, Fase::Llegada);
        p.t = EL_VAPOR_CUBRE;
        p.abrir_donde_estaba();
        assert_eq!(p.fase, Fase::Vuelta);
        // El vapor sigue cerrado y la cámara, a su distancia.
        assert!(p.vapor() > 0.99 && p.se_ve_el_mapa());
        assert_eq!(p.acercamiento(), 1.0);
        // En una nueva se baja sobre el Valle.
        let mut p = en(Fase::Llegada, EL_VAPOR_CUBRE);
        p.abrir_donde_estaba();
        assert_eq!(p.fase, Fase::Llegada);
    }

    #[test]
    fn el_cambio_de_los_planos_al_mapa_no_se_ve() {
        // En ese cuadro el vapor tapa del todo.
        for (fase, t) in [
            (Fase::Llegada, EL_VAPOR_CUBRE),
            (Fase::Vuelta, PASO_CORTO / 2.0),
        ] {
            let p = en(fase, t);
            assert!(p.vapor() > 0.99 && p.se_ve_el_mapa());
            assert!(!en(fase, t - 0.05).se_ve_el_mapa());
            assert!(en(fase, t - 0.05).vapor() > 0.95);
        }
        assert!(en(Fase::Llegada, FIN_DE_LA_LLEGADA).vapor() < 0.01);
    }

    #[test]
    fn el_valle_cubre_la_ventana_toda_la_toma() {
        for ventana in [
            Vec2::new(1280.0, 720.0),
            Vec2::new(2560.0, 1080.0),
            Vec2::new(1024.0, 768.0),
        ] {
            for i in 0..=40 {
                let avance = HASTA_DENTRO * i as f32 / 40.0;
                // El cielo tapa todo lo alto y el suelo todo lo bajo.
                let (c, s, _) = encuadrar(60.0, avance, 0.035, ventana);
                assert!(c.y + 600.0 * s >= ventana.y / 2.0, "{ventana} {avance}");
                assert!(
                    c.x.abs() + ventana.x / 2.0 <= 960.0 * s,
                    "{ventana} {avance}"
                );
                let (c, s, _) = encuadrar(5.2, avance, 0.035, ventana);
                assert!(c.y - 600.0 * s <= -ventana.y / 2.0, "{ventana} {avance}");
                assert!(
                    c.x.abs() + ventana.x / 2.0 <= 960.0 * s,
                    "{ventana} {avance}"
                );
            }
        }
    }

    #[test]
    fn todas_las_laminas_estan() {
        let carpeta = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/");
        for a in PLANOS.iter().map(|p| p.0).chain(SUELTOS) {
            assert!(
                std::path::Path::new(&format!("{carpeta}{}", ruta(a))).exists(),
                "{a}"
            );
        }
    }
}
