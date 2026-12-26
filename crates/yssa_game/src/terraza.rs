//! El cruce a la cámara de la terraza alta, y lo que hay al otro lado.
//!
//! No hay tecla para cruzar. Quien se queda quieto junto a la cámara ve
//! cómo el papel se va quedando en blanco y, al volver el color, está en
//! el mismo sitio visto en el tiempo de ellos: el Valle es un dibujo sobre
//! una superficie enorme, los árboles son troncos con bandas y algo baja
//! muy despacio. Dentro vale la regla de todas las cámaras: mirar cuesta,
//! pensar no. El tiempo solo pasa mientras el narrador anda o toca algo.
//!
//! El narrador es el mismo dibujo de la grieta («el viajero no cambia»).
//! Lo demás va en mancha suelta, sin contornos, con el sombreado pastel.

use std::f32::consts::PI;

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::RenderLayers;
use bevy::math::Affine2;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::pbr::{DistanceFog, ExtendedMaterial, FogFalloff};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use yssa_core::trapo::{self, RUTAS, Trapo};

use crate::camara::Altura;
use crate::cel::{MaterialPastel, Pastel};
use crate::grieta::Perfil;
use crate::valle::{
    Bitacora, Depurar, Dialogo, Juego, MapaDelValle, Paneles, ProgresionDelValle, Vista,
};

pub struct TerrazaPlugin;

impl Plugin for TerrazaPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Terraza>()
            .add_systems(Startup, (crear, crear_el_rotulo))
            .add_systems(Update, mostrar_la_caja_del_rotulo)
            .add_systems(
                Update,
                (cruzar, actuar, dibujar)
                    .chain()
                    .after(crate::valle::seguir_al_narrador),
            );
    }
}

/// El papel del rótulo de dentro de la cámara.
#[derive(Component)]
struct CajaDelRotulo;

/// Una sola línea de texto abajo, sobre el papel del diseñador: ni reloj
/// ni contadores.
fn crear_el_rotulo(
    mut commands: Commands,
    assets: Res<AssetServer>,
    piezas: Res<crate::interfaz::Piezas>,
) {
    let texto = commands
        .spawn((
            Node {
                display: Display::None,
                ..default()
            },
            Text::new(""),
            TextColor(piezas.tinta()),
            piezas.letra(&assets, crate::interfaz::Letra::Cursiva, 20.0),
            Rotulo,
        ))
        .id();
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(20.0),
                right: Val::Percent(20.0),
                bottom: Val::Px(26.0),
                padding: UiRect::axes(Val::Px(34.0), Val::Px(18.0)),
                justify_content: JustifyContent::Center,
                display: Display::None,
                ..default()
            },
            CajaDelRotulo,
        ))
        .with_child(piezas.fondo(&assets, "rotulo_camara"))
        .add_child(texto);
}

fn mostrar_la_caja_del_rotulo(
    terraza: Res<Terraza>,
    mut caja: Query<&mut Node, With<CajaDelRotulo>>,
) {
    let quiere = if terraza.dentro {
        Display::Flex
    } else {
        Display::None
    };
    if let Ok(mut n) = caja.single_mut()
        && n.display != quiere
    {
        n.display = quiere;
    }
}

/// Segundos que hay que estar quieto junto a la cámara para cruzar.
pub(crate) const QUIETO_S: f32 = 1.4;
/// Lo que dura el papel en blanco.
pub(crate) const PAPEL_S: f32 = 1.2;
/// Hasta dónde se aclara el papel mientras uno espera quieto.
pub(crate) const VELO_DE_ESPERA: f32 = 0.45;
/// Andando por la mesa, unidades por segundo.
const PASO: f32 = 3.4;
/// Un día del Valle por cada tantos segundos andando.
const SEGUNDOS_POR_DIA: f32 = 9.0;
/// Hasta dónde se puede andar (medio ancho, medio fondo de la mesa).
const BORDE: Vec2 = Vec2::new(10.4, 6.0);
/// Por dónde se entra y dónde está el aro de vuelta.
const ENTRADA: Vec2 = Vec2::new(-7.6, -3.4);
const SALIDA: Vec2 = Vec2::new(-8.8, -4.2);
const CERCA_DE_UN_POSTE: f32 = 1.4;
const CERCA_DE_LA_SALIDA: f32 = 1.3;
/// Lo que se apartan de la tela los que oyen su alarma.
const HUIDA: f32 = 3.6;
const INSECTOS_POR_RUTA: usize = 18;
/// En qué punto de la bajada ya se levantó del todo y no queda qué mirar.
const FIN_DE_LA_VISITA: f32 = 1.5;
/// Cuadros que se pinta la escena a escondidas al entrar en la grieta.
pub(crate) const CUADROS_DE_CALENTAR: u8 = 4;

const CAPA: usize = 5;
/// Desde qué distancia se lee el letrero de un poste.
const LETRERO_A_LA_VISTA: f32 = 4.5;
pub(crate) const PAPEL: Color = Color::srgb(0.992, 0.933, 0.867);
const TINTA: Color = Color::srgb(0.22, 0.16, 0.12);
/// Un color por ruta, para su aro y su camino pintado.
const COLORES: [[u8; 3]; 5] = [
    [90, 167, 200],
    [143, 200, 106],
    [224, 90, 90],
    [240, 160, 74],
    [160, 122, 208],
];

/// Los cuadros de la hoja de perfil que se usan aquí.
const CUADROS: usize = 8;
pub(crate) const REPOSO: usize = 0;
pub(crate) const CAMINAR: usize = 1;
/// Alto del narrador sobre la mesa.
pub(crate) const ALTO_NARRADOR: f32 = 2.7;

/// El estado del cruce y de lo que pasa dentro.
#[derive(Resource, Default)]
pub struct Terraza {
    pub dentro: bool,
    /// Segundos que lleva quieto junto a la cámara.
    quieto: f32,
    /// Hay que haberse movido antes de poder cruzar otra vez.
    recien_vuelto: bool,
    /// Ya se dijo que esta cámara está cerrada.
    avisada: bool,
    /// El papel en blanco en curso: segundos que lleva y hacia dónde.
    cambio: Option<(f32, bool)>,
    /// Lo que tapa el papel ahora mismo, de 0 a 1.
    velo: f32,
    pub trapo: Trapo,
    pos: Vec2,
    a_la_izquierda: bool,
    andando: bool,
    reloj: f32,
    /// Cuánto se ha apartado ya la gente de cada ruta, de 0 a 1.
    huida: [f32; 5],
    rotulo: String,
    /// Semanas del Valle que se cerraron estando dentro: esperan a la vuelta.
    pendientes: Vec<yssa_core::partida::Balance>,
    /// Cuadros que faltan de pintar la escena a escondidas, para que el
    /// primer cruce no dé un parón (0: sin empezar; 1: hecho).
    calentando: u8,
    dias_al_entrar: f32,
    /// El momento del Valle en que se cruzó, para saber qué sábados
    /// empezaron mientras se miraba.
    segundos_al_entrar: f64,
    vista: bool,
}

/// Lo que se guarda de la terraza: lo que baja, las alarmas y la huida.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct TerrazaGuardada {
    visitada: bool,
    trapo: Trapo,
    huida: [f32; 5],
}

impl Terraza {
    /// `None` dentro de la cámara o cruzando: ahí no se guarda.
    pub fn guardar(&self) -> Option<TerrazaGuardada> {
        (!self.dentro && self.cambio.is_none()).then(|| TerrazaGuardada {
            visitada: self.vista,
            trapo: self.trapo.clone(),
            huida: self.huida,
        })
    }

    pub fn retomar(&mut self, g: TerrazaGuardada) {
        self.vista = g.visitada;
        self.trapo = g.trapo;
        self.huida = g.huida;
        // Quien aparece junto a la cámara no cruza sin haberse movido.
        self.recien_vuelto = true;
        self.quieto = 0.0;
    }

    /// Los pasos por la mesa.
    pub fn paso(&self) -> Option<u32> {
        (self.dentro && self.andando).then_some((self.reloj * 4.0) as u32)
    }

    /// El narrador ya cruzó alguna vez.
    pub fn visitada(&self) -> bool {
        self.vista
    }

    /// Acaba de volver y sigue en el zócalo: quieto ya no cruza.
    pub fn recien_vuelto(&self) -> bool {
        self.recien_vuelto
    }

    /// Para las pruebas: lo que pasa dentro, como JSON.
    pub fn estado(&self) -> Option<String> {
        if !self.dentro {
            return None;
        }
        let alarmas = self
            .trapo
            .alarmas
            .iter()
            .map(|a| a.is_some().to_string())
            .collect::<Vec<_>>()
            .join(",");
        let resultado = match self.trapo.resultado {
            Some(r) => format!(
                r#"{{"atrapados":{},"avisadas":{},"falsas":{}}}"#,
                r.atrapados, r.avisadas, r.falsas
            ),
            None => "null".into(),
        };
        Some(format!(
            r#"{{"id":"terraza_alta","x":{:.2},"z":{:.2},"dias":{:.3},"alarmas":[{}],"resultado":{}}}"#,
            self.pos.x, self.pos.y, self.trapo.dias, alarmas, resultado
        ))
    }

    fn cuadro(&self) -> usize {
        if self.andando {
            CAMINAR + (self.reloj * 8.0) as usize % 4
        } else {
            REPOSO
        }
    }
}

/// Lo que tapa el papel: crece mientras se espera y lo cubre todo a medio
/// cruce.
pub(crate) fn velo(quieto: f32, cambio: Option<(f32, bool)>) -> f32 {
    match cambio {
        Some((t, _)) => {
            let mitad = PAPEL_S / 2.0;
            (1.0 - (t - mitad).abs() / mitad).clamp(0.0, 1.0)
        }
        None => (quieto / QUIETO_S).clamp(0.0, 1.0).powi(2) * VELO_DE_ESPERA,
    }
}

/// Lo que el narrador anota al volver. Sin cifras del tiempo: lo que pasó
/// con las rutas, que es lo que se lleva.
fn nota_de_vuelta(t: &Trapo, dias_dentro: f32) -> String {
    let paso = if dias_dentro < 0.05 {
        "Vuelves. Aquí apenas ha pasado nada."
    } else {
        "Vuelves. Para ti fue un rato. Aquí no."
    };
    let rutas = match t.resultado {
        Some(r) => r.texto(),
        None => {
            let sonando: Vec<&str> = RUTAS
                .iter()
                .zip(t.alarmas)
                .filter(|(_, a)| a.is_some())
                .map(|(r, _)| r.nombre)
                .collect();
            match sonando.as_slice() {
                [] => "Aquello sigue bajando y no avisaste a nadie.".to_string(),
                [una] => format!("Aquello sigue bajando. Dejas sonando la alarma de la {una}."),
                varias => format!(
                    "Aquello sigue bajando. Dejas sonando las alarmas de la {}.",
                    varias.join(" y la ")
                ),
            }
        }
    };
    format!("{paso} {rutas}")
}

/// Sábados cuya medición (de 8 a 12) se acabó entre dos momentos del Valle.
/// Un sábado que solo ha empezado no cuenta: aún se llega.
fn mediciones_perdidas(desde: f64, ahora: f64) -> u64 {
    const MEDIODIA: f64 = 12.0 * 3600.0;
    crate::valle::sabados_pasados(desde - MEDIODIA, ahora - MEDIODIA)
}

/// Lo que se pagó en casa: los sábados de Ari que empezaron mientras se
/// miraba. Sin cifras. Líneas del guion (fuente Nuevo).
fn nota_del_sabado(sabados: u64) -> Option<&'static str> {
    match sabados {
        0 => None,
        1 => Some("Mientras mirabas pasó el sábado. Ari midió sin ti. El nudo se lo hizo Joel."),
        _ => Some("Mientras mirabas pasó más de un sábado. Ari ya no espera para medir."),
    }
}

/// ¿Tiene el narrador la tela encima? Entonces no se le ve a él: solo el
/// bulto que hace debajo.
fn lo_cubre(pos: Vec2, p: &trapo::Postura) -> bool {
    const ORILLA: f32 = 0.4;
    (pos.x - p.x).abs() < trapo::MEDIA_TELA.0 - ORILLA
        && (pos.y - p.z).abs() < trapo::MEDIA_TELA.1 - ORILLA
        && p.altura + 1.5 < ALTO_NARRADOR + 0.3
}

/// Un paso por la mesa, sin salirse de ella.
fn paso(pos: Vec2, hacia: Vec2, dt: f32) -> Vec2 {
    (pos + hacia.normalize_or_zero() * PASO * dt).clamp(-BORDE, BORDE)
}

/// El poste que queda a mano, si hay alguno.
fn poste_a_mano(pos: Vec2) -> Option<usize> {
    RUTAS
        .iter()
        .position(|r| pos.distance(Vec2::from(r.poste)) <= CERCA_DE_UN_POSTE)
}

fn en_la_salida(pos: Vec2) -> bool {
    pos.distance(SALIDA) <= CERCA_DE_LA_SALIDA
}

/// Desde dónde y hacia dónde mira la cámara según por dónde va el narrador.
fn encuadre(pos: Vec2) -> (Vec3, Vec3) {
    // De cerca: el narrador no se pierde entre los postes.
    let x = pos.x.clamp(-8.0, 8.0) * 0.8;
    let z = pos.y * 0.55;
    (
        Vec3::new(x - 2.0, 8.2, z + 13.0),
        Vec3::new(x + 0.3, 2.6, z - 1.5),
    )
}

/// Lo que se lee abajo según dónde está el narrador.
fn pista(t: &Terraza) -> String {
    let que = if en_la_salida(t.pos) {
        "E  volver a la grieta".to_string()
    } else if let Some(i) = poste_a_mano(t.pos) {
        if t.trapo.resultado.is_some() {
            "Ya no hay a quién avisar.".to_string()
        } else if t.trapo.alarmas[i].is_some() {
            format!("E  callar la alarma de la {}", RUTAS[i].nombre)
        } else {
            format!("E  avisar a la {}", RUTAS[i].nombre)
        }
    } else {
        "WASD  andar     Quieto, aquí no pasa el tiempo".to_string()
    };
    if t.rotulo.is_empty() {
        que
    } else {
        format!("{}\n{que}", t.rotulo)
    }
}

// --- el cruce --------------------------------------------------------------

/// ¿Sigue «recién vuelto»? Solo deja de estarlo al apartarse del zócalo.
/// Con el juego en pausa el tiempo no corre y la física no dice dónde pisa:
/// entonces no cambia nada (si no, Esc y Esc rearmaban el cruce).
pub(crate) fn sigue_recien_vuelto(
    recien_vuelto: bool,
    junto_a_la_camara: bool,
    en_pausa: bool,
) -> bool {
    recien_vuelto && (junto_a_la_camara || en_pausa)
}

fn cruzar(
    time: Res<Time>,
    teclado: Res<ButtonInput<KeyCode>>,
    vista: Res<Vista>,
    altura: Res<Altura>,
    depurar: Res<Depurar>,
    progresion: Res<ProgresionDelValle>,
    mapa: Res<MapaDelValle>,
    mut juego: ResMut<Juego>,
    mut perfil: ResMut<Perfil>,
    mut terraza: ResMut<Terraza>,
    mut bitacora: ResMut<Bitacora>,
    mut dialogo: ResMut<Dialogo>,
    mut paneles: ResMut<Paneles>,
) {
    let dt = time.delta_secs().min(0.1);
    let camara = perfil
        .escenario
        .camara_id
        .as_deref()
        .and_then(|id| progresion.0.camaras.iter().find(|c| c.id == id));
    if let Some((antes, destino)) = terraza.cambio {
        let t = antes + dt;
        // Con el papel en blanco del todo se cambia de sitio.
        if antes < PAPEL_S / 2.0 && t >= PAPEL_S / 2.0 {
            terraza.dentro = destino;
            perfil.en_camara = destino;
            if destino {
                terraza.pos = ENTRADA;
                terraza.a_la_izquierda = false;
                terraza.andando = false;
                terraza.dias_al_entrar = terraza.trapo.dias;
                terraza.segundos_al_entrar = juego.partida.segundos;
                // Sugerir sin describir: lo que baja, que lo vea.
                terraza.rotulo = if terraza.vista {
                    "Todo sigue donde lo dejaste.".into()
                } else {
                    "El mismo sitio. Otro tiempo.".into()
                };
                if !terraza.vista {
                    terraza.vista = true;
                    bitacora.anotar("Cruzas. Aquí nada se mueve si tú no te mueves.".to_string());
                    if let Some(c) = camara {
                        let sucesos = juego.partida.explorar(&c.id);
                        crate::valle::contar(
                            &juego.partida,
                            &mapa.0,
                            sucesos,
                            &mut bitacora,
                            &mut dialogo,
                            Some(&mut paneles),
                        );
                    }
                }
            } else {
                terraza.recien_vuelto = true;
                let pendientes = std::mem::take(&mut terraza.pendientes);
                paneles.entregar(pendientes);
                let nota =
                    nota_de_vuelta(&terraza.trapo, terraza.trapo.dias - terraza.dias_al_entrar);
                // Antes de la primera escena del terreno no hay medición que
                // perder (regla del guion). Si la hay, se lee con lo demás:
                // una línea tras otra, en la misma nota.
                let mide = juego.partida.mundo.promesas.contains_key("sabado_medir");
                let sabado = nota_del_sabado(mediciones_perdidas(
                    terraza.segundos_al_entrar,
                    juego.partida.segundos,
                ))
                .filter(|_| mide);
                bitacora.anotar(match sabado {
                    Some(sabado) => format!("{nota}\n{sabado}"),
                    None => nota,
                });
            }
        }
        terraza.cambio = (t < PAPEL_S).then_some((t, destino));
        terraza.velo = velo(0.0, terraza.cambio);
        return;
    }
    if terraza.dentro {
        terraza.velo = 0.0;
        return;
    }
    let junto = perfil.cual() == 0
        && perfil.junto_a_la_camara()
        && *vista == Vista::Valle
        && altura.s <= 0.0
        && !paneles.cuaderno
        && !crate::valle::leyendo_balance(&vista, &paneles);
    // Tras volver, el cruce solo se rearma al apartarse del zócalo: ni una
    // tecla sin moverse ni abrir el cuaderno o un balance vuelven a meter
    // al narrador.
    terraza.recien_vuelto = sigue_recien_vuelto(
        terraza.recien_vuelto,
        perfil.en_el_zocalo(),
        time.delta_secs() == 0.0,
    );
    let quieto = teclado.get_pressed().next().is_none();
    if !junto || !quieto {
        terraza.quieto = 0.0;
        terraza.velo = 0.0;
        terraza.avisada &= junto;
        return;
    }
    if terraza.recien_vuelto {
        return;
    }
    let abierta =
        depurar.0 || camara.is_some_and(|c| crate::valle::camara_abierta(c, &juego.partida));
    terraza.quieto += dt;
    if abierta {
        terraza.velo = velo(terraza.quieto, None);
    }
    if terraza.quieto >= QUIETO_S {
        terraza.quieto = 0.0;
        if abierta {
            terraza.cambio = Some((PAPEL_S / 2.0 * VELO_DE_ESPERA, true));
        } else if !terraza.avisada {
            terraza.avisada = true;
            bitacora.anotar(format!(
                "{}: te quedas quieto, pero todavía no sabes mirar por ella.",
                camara.map(|c| c.nombre()).unwrap_or_default()
            ));
        }
    }
}

/// Dentro: andar por la mesa y tocar los postes. Solo eso mueve el tiempo.
fn actuar(
    time: Res<Time>,
    teclado: Res<ButtonInput<KeyCode>>,
    pulsadas: Res<crate::teclas::Pulsadas>,
    mapa: Res<MapaDelValle>,
    mut juego: ResMut<Juego>,
    mut terraza: ResMut<Terraza>,
    mut bitacora: ResMut<Bitacora>,
    mut dialogo: ResMut<Dialogo>,
    paneles: Res<Paneles>,
) {
    if !terraza.dentro || terraza.cambio.is_some() || paneles.cuaderno {
        return;
    }
    // Cuando aquello ya se apoyó y se fue, aquí no queda nada que mover:
    // andar deja de costar. Así nadie gasta el círculo entero paseando.
    let acabado = terraza.trapo.avance() >= FIN_DE_LA_VISITA;
    let dt = time.delta_secs().min(0.1);
    let eje = |menos: [KeyCode; 2], mas: [KeyCode; 2]| {
        f32::from(u8::from(teclado.any_pressed(mas)))
            - f32::from(u8::from(teclado.any_pressed(menos)))
    };
    let hacia = Vec2::new(
        eje(
            [KeyCode::KeyA, KeyCode::ArrowLeft],
            [KeyCode::KeyD, KeyCode::ArrowRight],
        ),
        eje(
            [KeyCode::KeyW, KeyCode::ArrowUp],
            [KeyCode::KeyS, KeyCode::ArrowDown],
        ),
    );
    let t = &mut *terraza;
    let mut dias = 0.0;
    t.andando = hacia != Vec2::ZERO;
    if t.andando {
        t.pos = paso(t.pos, hacia, dt);
        if hacia.x != 0.0 {
            t.a_la_izquierda = hacia.x < 0.0;
        }
        t.reloj += dt;
        if !acabado {
            dias += dt / SEGUNDOS_POR_DIA;
        }
    } else {
        t.reloj = 0.0;
    }
    if pulsadas.una(KeyCode::KeyE) {
        if en_la_salida(t.pos) {
            t.cambio = Some((0.0, false));
            return;
        }
        if let Some(i) = poste_a_mano(t.pos)
            && let Some(encendida) = t.trapo.alternar(i)
        {
            dias += trapo::COSTE_DE_TOCAR;
            t.rotulo = if encendida {
                format!("Suena la alarma de la {}. Se apartan.", RUTAS[i].nombre)
            } else {
                format!("Callas la alarma de la {}. Vuelven.", RUTAS[i].nombre)
            };
        }
    }
    if dias <= 0.0 {
        return;
    }
    // La gente tarda medio día en apartarse, y otro medio en volver.
    for (huida, alarma) in t.huida.iter_mut().zip(t.trapo.alarmas) {
        let hacia = if alarma.is_some() { 1.0 } else { -1.0 };
        *huida = (*huida + hacia * dias * 2.0).clamp(0.0, 1.0);
    }
    if let Some(r) = t.trapo.pasar(dias) {
        t.rotulo = if trapo::bajo_la_tela(t.pos.into()) {
            // Sin describir qué es: solo lo que se siente debajo.
            format!("Se apoya, y tú debajo. No pesa. Tarda. {}", r.texto())
        } else {
            format!("Se apoya. {}", r.texto())
        };
    }
    if juego.partida.terminada() {
        return;
    }
    let sucesos = juego.partida.avanzar(f64::from(dias) * 86_400.0);
    // Dentro no se abre ningún balance: las semanas que se cierren esperan
    // a la vuelta, todas juntas.
    t.pendientes.extend(sucesos.iter().filter_map(|s| match s {
        yssa_core::partida::Suceso::SemanaCerrada(b) => Some(b.clone()),
        _ => None,
    }));
    crate::valle::contar(
        &juego.partida,
        &mapa.0,
        sucesos,
        &mut bitacora,
        &mut dialogo,
        None,
    );
}

// --- la escena -------------------------------------------------------------

#[derive(Component)]
struct Escena;
#[derive(Component)]
struct CamaraTerraza;
#[derive(Component)]
struct Velo;
#[derive(Component)]
struct Rotulo;
#[derive(Component)]
struct NarradorDentro;
/// El nombre de una ruta, escrito sobre su poste cuando el narrador anda
/// cerca: se lee sin tocar nada.
#[derive(Component)]
struct Letrero(usize);

/// Lo que se mueve cuando pasa el tiempo.
#[derive(Component)]
enum Pieza {
    Tela,
    Sombra,
    /// El bulto liso en que acaba la extremidad.
    Bulto,
    /// El narrador, cuando la tela lo cubre: solo se le adivina.
    BultoDelNarrador,
    Extremidad,
    /// Una banda de la extremidad: a qué altura de ella va.
    BandaDeLaExtremidad(f32),
    /// Una banda de un tronco: su altura de reposo y su desfase.
    Banda(f32, f32),
    /// Uno de la gente del Valle, visto de lejos: ruta, sitio y desfase.
    Insecto(usize, Vec2, f32),
    /// El resplandor de la alarma de una ruta.
    Halo(usize),
}

fn color([r, g, b]: [u8; 3]) -> Color {
    Color::srgb_u8(r, g, b)
}

/// Números al azar, siempre los mismos.
struct Azar(u32);

impl Azar {
    fn uno(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) as f32 / 16_777_216.0
    }
}

const MESA_PX: (usize, usize) = (1024, 600);
/// El color de la llanura, dentro y fuera de lo pintado.
const LLANURA: [u8; 3] = [240, 210, 166];
/// A cuántos px del borde de lo pintado empieza a fundirse con la llanura.
const FUNDIDO_PX: f32 = 70.0;

/// El Valle, pintado sobre la mesa: la grieta, las rutas y sus casas.
fn pintar_la_mesa() -> Vec<u8> {
    let (ancho, alto) = MESA_PX;
    let mut px = vec![0u8; ancho * alto * 4];
    for p in px.as_chunks_mut::<4>().0 {
        p.copy_from_slice(&[LLANURA[0], LLANURA[1], LLANURA[2], 255]);
    }
    let mut mancha = |cx: f32, cy: f32, rx: f32, ry: f32, c: [u8; 3], alfa: f32| {
        let (x0, x1) = (
            (cx - rx).max(0.0) as usize,
            (cx + rx).min(ancho as f32 - 1.0),
        );
        let (y0, y1) = (
            (cy - ry).max(0.0) as usize,
            (cy + ry).min(alto as f32 - 1.0),
        );
        for y in y0..=y1 as usize {
            for x in x0..=x1 as usize {
                let d = ((x as f32 - cx) / rx).powi(2) + ((y as f32 - cy) / ry).powi(2);
                if d > 1.0 {
                    continue;
                }
                // Borde blando, como una mancha de agua.
                let a = alfa * (1.0 - d).sqrt().min(1.0);
                let i = (y * ancho + x) * 4;
                for k in 0..3 {
                    px[i + k] = (f32::from(px[i + k]) * (1.0 - a) + f32::from(c[k]) * a) as u8;
                }
            }
        }
    };
    let a_px = |x: f32, z: f32| {
        (
            (x + 11.0) / 22.0 * ancho as f32,
            (z + 6.5) / 13.0 * alto as f32,
        )
    };
    let mut azar = Azar(41);
    // Vetas de la madera y aguadas pastel.
    for _ in 0..60 {
        let (y, alfa, grosor) = (
            azar.uno() * alto as f32,
            0.05 + azar.uno() * 0.08,
            1.0 + azar.uno() * 2.0,
        );
        let fase = azar.uno() * 6.0;
        for x in (0..ancho).step_by(3) {
            let yy = y + (x as f32 * 0.008 + fase).sin() * 9.0;
            mancha(x as f32, yy, 3.0, grosor, [164, 100, 58], alfa);
        }
    }
    for i in 0..40 {
        let c = COLORES[i % 5];
        mancha(
            azar.uno() * ancho as f32,
            azar.uno() * alto as f32,
            30.0 + azar.uno() * 70.0,
            20.0 + azar.uno() * 50.0,
            c,
            0.10,
        );
    }
    // La grieta, de arriba abajo.
    let grieta = |t: f32| (-0.4 + 1.6 * t + 0.7 * (t * 7.0).sin(), -6.5 + 13.0 * t);
    for i in 0..=400 {
        let (x, z) = grieta(i as f32 / 400.0);
        let (x, y) = a_px(x, z);
        mancha(x, y, 5.5, 5.5, [90, 52, 36], 0.9);
    }
    // Las rutas: un camino de trazos de cada poste a la grieta, y casas.
    for (ruta, c) in RUTAS.iter().zip(COLORES) {
        let (x0, y0) = a_px(ruta.poste.0, ruta.poste.1);
        let t = (ruta.poste.1 * 0.4 + 6.5) / 13.0;
        let (gx, gz) = grieta(t);
        let (x1, y1) = a_px(gx, gz);
        for i in 0..=120 {
            if (i / 6) % 2 == 1 {
                continue;
            }
            let t = i as f32 / 120.0;
            let comba = (t * PI).sin() * 22.0;
            mancha(
                x0 + (x1 - x0) * t,
                y0 + (y1 - y0) * t + comba,
                2.6,
                2.6,
                c,
                0.75,
            );
        }
        for i in 0..16 {
            let (angulo, lejos) = (azar.uno() * 7.0, 26.0 + azar.uno() * 52.0);
            let tono = [[255, 240, 216], c, [240, 184, 58]][i % 3];
            mancha(
                x0 + angulo.cos() * lejos,
                y0 + angulo.sin() * lejos * 0.9,
                4.0 + azar.uno() * 3.0,
                3.5 + azar.uno() * 3.0,
                tono,
                0.9,
            );
        }
    }
    // Hacia los bordes, lo pintado se funde con la llanura: no hay canto.
    for y in 0..alto {
        for x in 0..ancho {
            let al_borde = x.min(ancho - 1 - x).min(y).min(alto - 1 - y) as f32;
            let queda = (al_borde / FUNDIDO_PX).clamp(0.0, 1.0);
            let i = (y * ancho + x) * 4;
            for k in 0..3 {
                px[i + k] =
                    (f32::from(LLANURA[k]) * (1.0 - queda) + f32::from(px[i + k]) * queda) as u8;
            }
        }
    }
    px
}

/// La tela: un paño combado, con los bordes más bajos que el centro.
fn malla_de_la_tela() -> Mesh {
    let (nx, nz) = (16usize, 12usize);
    let (rw, rh) = trapo::MEDIA_TELA;
    let mut puntos = Vec::new();
    let mut uvs = Vec::new();
    for j in 0..=nz {
        for i in 0..=nx {
            let (u, v) = (i as f32 / nx as f32, j as f32 / nz as f32);
            let (x, z) = ((u * 2.0 - 1.0) * rw, (v * 2.0 - 1.0) * rh);
            let d = (x / rw).hypot(z / rh);
            let y = -1.5 * d.powf(1.6) + (x * 1.7).sin() * (z * 1.3).cos() * 0.16;
            puntos.push([x, y, z]);
            uvs.push([u, v]);
        }
    }
    let mut caras = Vec::new();
    for j in 0..nz {
        for i in 0..nx {
            let a = (j * (nx + 1) + i) as u32;
            let b = a + nx as u32 + 1;
            caras.extend([a, b, a + 1, a + 1, b, b + 1]);
        }
    }
    let mut malla = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, puntos)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_indices(Indices::U32(caras));
    malla.compute_smooth_normals();
    malla
}

fn crear(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut mallas: ResMut<Assets<Mesh>>,
    mut imagenes: ResMut<Assets<Image>>,
    mut pasteles: ResMut<Assets<MaterialPastel>>,
    mut planos: ResMut<Assets<StandardMaterial>>,
) {
    let capa = RenderLayers::layer(CAPA);
    // La luz viene de arriba y un poco de la derecha, como en la grieta.
    let luz = Vec4::new(0.45, 0.8, -0.15, 1.0);
    let mut pastel = |base: StandardMaterial| {
        pasteles.add(ExtendedMaterial {
            base: StandardMaterial {
                perceptual_roughness: 1.0,
                ..base
            },
            extension: Pastel { luz, ..default() },
        })
    };
    let mut plano = |c: Color, mezcla: bool| {
        planos.add(StandardMaterial {
            base_color: c,
            unlit: true,
            alpha_mode: if mezcla {
                AlphaMode::Blend
            } else {
                AlphaMode::Opaque
            },
            ..default()
        })
    };

    commands.spawn((
        Camera3d::default(),
        Camera {
            // Debajo de todo: el mapa y la interfaz se pintan encima.
            order: -1,
            is_active: false,
            clear_color: ClearColorConfig::Custom(PAPEL),
            ..default()
        },
        Projection::from(PerspectiveProjection {
            fov: 46f32.to_radians(),
            near: 0.1,
            far: 220.0,
            ..default()
        }),
        DistanceFog {
            color: PAPEL,
            falloff: FogFalloff::Linear {
                start: 40.0,
                end: 95.0,
            },
            ..default()
        },
        // Sin curva de tono: los pasteles salen tal cual, sin agrisarse.
        bevy::core_pipeline::tonemapping::Tonemapping::None,
        capa.clone(),
        CamaraTerraza,
    ));

    let mesa = imagenes.add(Image::new(
        Extent3d {
            width: MESA_PX.0 as u32,
            height: MESA_PX.1 as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pintar_la_mesa(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    ));
    let madera = pastel(Color::srgb_u8(LLANURA[0], LLANURA[1], LLANURA[2]).into());
    let pintada = pastel(StandardMaterial {
        base_color_texture: Some(mesa),
        ..default()
    });
    let corteza = pastel(Color::srgb_u8(201, 171, 140).into());
    let extremidad = pastel(Color::srgb_u8(184, 154, 124).into());
    let palo = pastel(Color::srgb_u8(138, 90, 58).into());
    let farol = pastel(Color::srgb_u8(216, 204, 186).into());
    let tela = pastel(StandardMaterial {
        base_color: Color::srgb_u8(191, 233, 226),
        cull_mode: None,
        double_sided: true,
        ..default()
    });
    let brote = pastel(Color::srgb_u8(143, 200, 106).into());
    let aro_de_vuelta = plano(Color::srgb_u8(164, 85, 58), false);
    let franja = plano(Color::srgba(1.0, 0.953, 0.659, 0.4), true);
    let sombra = plano(Color::srgba(0.416, 0.314, 0.533, 0.22), true);
    let resplandor = plano(Color::srgba(1.0, 0.824, 0.227, 0.4), true);
    let insecto = plano(Color::srgb_u8(106, 64, 48), false);
    let aros = COLORES.map(|c| plano(color(c), false));
    let narrador = planos.add(StandardMaterial {
        base_color_texture: Some(
            assets.load("arte/valle/narrador_perfil/narrador_perfil_hoja_200x300.png"),
        ),
        uv_transform: uv_del_cuadro(REPOSO),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        double_sided: true,
        ..default()
    });

    let cilindro = mallas.add(Cylinder::new(1.0, 1.0));
    let esfera = mallas.add(Sphere::new(1.0));
    let aro = mallas.add(Torus::new(0.93, 1.0));
    let (rw, rh) = trapo::MEDIA_TELA;

    commands
        .spawn((Transform::default(), Visibility::Hidden, Escena))
        .with_children(|n| {
            // La llanura: una superficie sin canto ni patas que se pierde
            // en el papel. En los primeros círculos nunca se enseña el borde
            // de nada: el Valle pintado se funde con ella.
            n.spawn((
                Mesh3d(mallas.add(Plane3d::new(Vec3::Y, Vec2::splat(400.0)))),
                MeshMaterial3d(madera.clone()),
                Transform::from_xyz(0.0, -0.02, 0.0),
                capa.clone(),
            ));
            n.spawn((
                Mesh3d(mallas.add(Plane3d::new(Vec3::Y, Vec2::new(11.0, 6.5)))),
                MeshMaterial3d(pintada),
                capa.clone(),
            ));
            // La luz que se corre: una franja sobre el borde.
            n.spawn((
                Mesh3d(mallas.add(Plane3d::new(Vec3::Y, Vec2::new(1.6, 6.5)))),
                MeshMaterial3d(franja),
                Transform::from_xyz(8.4, 0.02, 0.0),
                capa.clone(),
            ));
            // Un poste de alarma por ruta, con su aro pintado en el suelo.
            for (i, ruta) in RUTAS.iter().enumerate() {
                let (x, z) = ruta.poste;
                n.spawn((
                    Mesh3d(cilindro.clone()),
                    MeshMaterial3d(palo.clone()),
                    Transform::from_xyz(x, 0.75, z).with_scale(Vec3::new(0.09, 1.5, 0.09)),
                    capa.clone(),
                ));
                n.spawn((
                    Mesh3d(aro.clone()),
                    MeshMaterial3d(aros[i].clone()),
                    Transform::from_xyz(x, 0.04, z).with_scale(Vec3::new(1.15, 0.5, 1.15)),
                    capa.clone(),
                ));
                n.spawn((
                    Mesh3d(esfera.clone()),
                    MeshMaterial3d(farol.clone()),
                    Transform::from_xyz(x, 1.65, z).with_scale(Vec3::splat(0.3)),
                    capa.clone(),
                ));
                n.spawn((
                    Mesh3d(esfera.clone()),
                    MeshMaterial3d(resplandor.clone()),
                    Transform::from_xyz(x, 1.65, z).with_scale(Vec3::splat(0.62)),
                    Visibility::Hidden,
                    Pieza::Halo(i),
                    capa.clone(),
                ));
            }
            // El aro de vuelta y el brote de la cámara, que también está aquí.
            n.spawn((
                Mesh3d(aro.clone()),
                MeshMaterial3d(aro_de_vuelta),
                Transform::from_xyz(SALIDA.x, 0.05, SALIDA.y)
                    .with_scale(Vec3::new(0.85, 0.6, 0.85)),
                capa.clone(),
            ));
            let pie = Vec3::new(-10.0, 0.0, -5.2);
            n.spawn((
                Mesh3d(cilindro.clone()),
                MeshMaterial3d(palo.clone()),
                Transform::from_translation(pie + Vec3::Y * 0.45)
                    .with_scale(Vec3::new(0.06, 0.9, 0.06)),
                capa.clone(),
            ));
            for (d, r) in [
                (Vec3::new(0.0, 1.0, 0.0), 0.34),
                (Vec3::new(0.25, 0.75, 0.0), 0.24),
            ] {
                n.spawn((
                    Mesh3d(esfera.clone()),
                    MeshMaterial3d(brote.clone()),
                    Transform::from_translation(pie + d).with_scale(Vec3::splat(r)),
                    capa.clone(),
                ));
            }
            // La tela, su sombra y la extremidad que la sostiene.
            n.spawn((
                Mesh3d(mallas.add(malla_de_la_tela())),
                MeshMaterial3d(tela.clone()),
                Pieza::Tela,
                capa.clone(),
            ));
            // Lo que abulta la tela cuando se apoya sobre el narrador.
            n.spawn((
                Mesh3d(esfera.clone()),
                MeshMaterial3d(tela),
                Transform::from_scale(Vec3::new(1.0, ALTO_NARRADOR * 0.56, 1.0)),
                Visibility::Hidden,
                Pieza::BultoDelNarrador,
                capa.clone(),
            ));
            n.spawn((
                Mesh3d(mallas.add(Plane3d::new(Vec3::Y, Vec2::new(rw, rh)))),
                MeshMaterial3d(sombra),
                Pieza::Sombra,
                capa.clone(),
            ));
            n.spawn((
                Mesh3d(esfera.clone()),
                MeshMaterial3d(extremidad.clone()),
                Pieza::Bulto,
                capa.clone(),
            ));
            // Nada humano a la vista: la extremidad es un tronco más, de
            // corteza y con bandas, que acaba en un bulto liso.
            n.spawn((
                Mesh3d(cilindro.clone()),
                MeshMaterial3d(extremidad),
                Pieza::Extremidad,
                capa.clone(),
            ));
            for (a, c) in [(0.16, [201, 176, 238]), (0.27, [246, 176, 112])] {
                n.spawn((
                    Mesh3d(cilindro.clone()),
                    MeshMaterial3d(pastel(color(c).into())),
                    Pieza::BandaDeLaExtremidad(a),
                    capa.clone(),
                ));
            }
            // Los árboles: troncos con bandas, sin copa a la vista.
            let troncos: [(f32, f32, f32, [[u8; 3]; 3]); 3] = [
                (
                    4.5,
                    -14.5,
                    3.4,
                    [[224, 138, 160], [201, 176, 238], [224, 90, 90]],
                ),
                (
                    17.5,
                    -3.0,
                    2.7,
                    [[246, 176, 112], [140, 198, 230], [255, 240, 216]],
                ),
                (
                    -15.0,
                    -11.0,
                    3.0,
                    [[159, 224, 216], [255, 226, 122], [231, 160, 176]],
                ),
            ];
            for (k, (x, z, r, bandas)) in troncos.into_iter().enumerate() {
                n.spawn((
                    Mesh3d(cilindro.clone()),
                    MeshMaterial3d(corteza.clone()),
                    Transform::from_xyz(x, 24.0, z).with_scale(Vec3::new(r, 80.0, r)),
                    capa.clone(),
                ));
                for (i, c) in bandas.into_iter().enumerate() {
                    let y = 3.5 + i as f32 * 3.4;
                    n.spawn((
                        Mesh3d(cilindro.clone()),
                        MeshMaterial3d(pastel(color(c).into())),
                        Transform::from_xyz(x, y, z).with_scale(Vec3::new(r * 1.12, 1.5, r * 1.12)),
                        Pieza::Banda(y, k as f32 * 1.7 + i as f32 * 0.9),
                        capa.clone(),
                    ));
                }
            }
            // La gente del Valle, de lejos: motas que andan por su ruta.
            let mut azar = Azar(77);
            for i in 0..RUTAS.len() * INSECTOS_POR_RUTA {
                let (angulo, lejos) = (azar.uno() * 7.0, 0.3 + azar.uno() * 1.5);
                n.spawn((
                    Mesh3d(esfera.clone()),
                    MeshMaterial3d(insecto.clone()),
                    Transform::from_scale(Vec3::new(0.07, 0.03, 0.07)),
                    Pieza::Insecto(
                        i % RUTAS.len(),
                        Vec2::from_angle(angulo) * lejos,
                        azar.uno() * 6.0,
                    ),
                    capa.clone(),
                ));
            }
            // El narrador: el mismo dibujo que en la grieta.
            let alto = ALTO_NARRADOR * 300.0 / 224.0;
            n.spawn((
                Mesh3d(mallas.add(Rectangle::new(alto * 200.0 / 300.0, alto))),
                MeshMaterial3d(narrador),
                NarradorDentro,
                capa.clone(),
            ));
        });

    // El papel en blanco, por encima de todo.
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        BackgroundColor(PAPEL.with_alpha(0.0)),
        GlobalZIndex(60),
        Velo,
    ));
    for (i, ruta) in RUTAS.iter().enumerate() {
        commands.spawn((
            Node {
                position_type: PositionType::Absolute,
                display: Display::None,
                ..default()
            },
            Text::new(ruta.nombre),
            TextColor(TINTA),
            TextFont {
                font: assets
                    .load::<Font>("fuentes/Fraunces-Text-Italic.ttf")
                    .into(),
                font_size: FontSize::Px(16.0),
                ..default()
            },
            Letrero(i),
        ));
    }
}

/// Si el letrero de un poste se lee desde donde está el narrador.
fn se_lee_el_letrero(pos: Vec2, ruta: usize) -> bool {
    pos.distance(Vec2::from(RUTAS[ruta].poste)) <= LETRERO_A_LA_VISTA
}

/// La parte de la hoja que toca a un cuadro.
pub(crate) fn uv_del_cuadro(cuadro: usize) -> Affine2 {
    let ancho = 1.0 / CUADROS as f32;
    Affine2::from_scale_angle_translation(
        Vec2::new(ancho, 1.0),
        0.0,
        Vec2::new(cuadro as f32 * ancho, 0.0),
    )
}

fn dibujar(
    mut terraza: ResMut<Terraza>,
    perfil: Res<Perfil>,
    mut planos: ResMut<Assets<StandardMaterial>>,
    mut escena: Query<&mut Visibility, (With<Escena>, Without<Pieza>)>,
    mut camara: Query<
        (&mut Camera, &mut Transform),
        (With<CamaraTerraza>, Without<Pieza>, Without<NarradorDentro>),
    >,
    mut piezas: Query<(&Pieza, &mut Transform, &mut Visibility), Without<Escena>>,
    mut narrador: Query<
        (
            &mut Transform,
            &MeshMaterial3d<StandardMaterial>,
            &mut Visibility,
        ),
        (With<NarradorDentro>, Without<Pieza>, Without<Escena>),
    >,
    mut velo: Query<&mut BackgroundColor, With<Velo>>,
    mut rotulo: Query<(&mut Text, &mut Node), With<Rotulo>>,
    mut letreros: Query<(&Letrero, &mut Node), Without<Rotulo>>,
    mut cuadro_puesto: Local<usize>,
) {
    if let Ok(mut color) = velo.single_mut() {
        let quiere = PAPEL.with_alpha(terraza.velo);
        if color.0 != quiere {
            color.0 = quiere;
        }
    }
    // Al entrar en la grieta, con la aguada tapando, la escena se pinta unos
    // cuadros debajo del perfil: así sus mallas y sombreadores ya están
    // listos cuando se cruza.
    if perfil.activo && terraza.calentando == 0 {
        terraza.calentando = CUADROS_DE_CALENTAR + 1;
    } else if terraza.calentando > 1 {
        terraza.calentando -= 1;
    }
    let dentro = terraza.dentro;
    let pintar = dentro || terraza.calentando > 1;
    if let Ok(mut v) = escena.single_mut() {
        let quiere = if pintar {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if *v != quiere {
            *v = quiere;
        }
    }
    if let Ok((mut texto, mut nodo)) = rotulo.single_mut() {
        let quiere = if dentro { Display::Flex } else { Display::None };
        if nodo.display != quiere {
            nodo.display = quiere;
        }
        if dentro {
            let pista = pista(&terraza);
            if texto.0 != pista {
                texto.0 = pista;
            }
        }
    }
    let Ok((mut cam, mut donde)) = camara.single_mut() else {
        return;
    };
    if cam.is_active != pintar {
        cam.is_active = pintar;
    }
    if !pintar {
        for (_, mut nodo) in &mut letreros {
            if nodo.display != Display::None {
                nodo.display = Display::None;
            }
        }
        return;
    }
    let (ojo, mira) = encuadre(terraza.pos);
    *donde = Transform::from_translation(ojo).looking_at(mira, Vec3::Y);
    let desde = GlobalTransform::from(*donde);
    for (letrero, mut nodo) in &mut letreros {
        let (x, z) = RUTAS[letrero.0].poste;
        let sitio = (dentro && se_lee_el_letrero(terraza.pos, letrero.0))
            .then(|| cam.world_to_viewport(&desde, Vec3::new(x, 2.3, z)).ok())
            .flatten();
        match sitio {
            Some(s) => {
                nodo.display = Display::Flex;
                nodo.left = Val::Px(s.x - 60.0);
                nodo.top = Val::Px(s.y - 20.0);
            }
            None if nodo.display != Display::None => nodo.display = Display::None,
            None => {}
        }
    }

    let cubierto = lo_cubre(terraza.pos, &terraza.trapo.postura());
    if let Ok((mut tr, material, mut visible)) = narrador.single_mut() {
        let quiere = if cubierto {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        if *visible != quiere {
            *visible = quiere;
        }
        let alto = ALTO_NARRADOR * 300.0 / 224.0;
        // Los pies del dibujo caen 126 px por debajo del centro del cuadro.
        tr.translation = Vec3::new(terraza.pos.x, alto * 126.0 / 300.0, terraza.pos.y);
        tr.rotation = donde.rotation;
        tr.scale.x = if terraza.a_la_izquierda { -1.0 } else { 1.0 };
        let cuadro = terraza.cuadro();
        if *cuadro_puesto != cuadro
            && let Some(mut m) = planos.get_mut(&material.0)
        {
            m.uv_transform = uv_del_cuadro(cuadro);
            *cuadro_puesto = cuadro;
        }
    }

    // Todo lo demás depende solo de los días que han pasado: si el
    // narrador está quieto, nada se mueve.
    let dias = terraza.trapo.dias;
    let p = terraza.trapo.postura();
    let centro = Vec3::new(p.x, p.altura + 1.5, p.z);
    let apoyo = Vec2::from(trapo::APOYO);
    // La extremidad baja casi a plomo desde muy arriba, como un tronco.
    let pie = centro + Vec3::Y * 0.6;
    let largo = Vec3::new(-3.0, 46.0, -7.0);
    for (pieza, mut tr, mut visible) in &mut piezas {
        match *pieza {
            Pieza::Tela => tr.translation = centro,
            Pieza::Sombra => {
                // Cuanto más baja, más pequeña y más nítida.
                let lejos = (p.altura / 9.0).clamp(0.0, 1.2);
                tr.translation = Vec3::new(p.x, 0.03, p.z);
                tr.scale = Vec3::splat(1.0 + lejos * 0.25);
            }
            Pieza::BultoDelNarrador => {
                tr.translation = Vec3::new(terraza.pos.x, ALTO_NARRADOR * 0.5, terraza.pos.y);
                let quiere = if cubierto {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
                if *visible != quiere {
                    *visible = quiere;
                }
            }
            Pieza::Bulto => {
                tr.translation = centro + Vec3::Y * 0.5;
                tr.scale = Vec3::new(2.5, 1.0, 2.5);
            }
            Pieza::Extremidad => {
                tr.translation = pie + largo / 2.0;
                tr.scale = Vec3::new(1.8, largo.length(), 1.8);
                tr.rotation = Quat::from_rotation_arc(Vec3::Y, largo.normalize());
            }
            Pieza::BandaDeLaExtremidad(a) => {
                tr.translation = pie + largo * a;
                tr.scale = Vec3::new(2.0, 1.3, 2.0);
                tr.rotation = Quat::from_rotation_arc(Vec3::Y, largo.normalize());
            }
            Pieza::Banda(y, fase) => tr.translation.y = y + (dias * 1.3 + fase).sin() * 1.2,
            Pieza::Insecto(ruta, sitio, fase) => {
                let poste = Vec2::from(RUTAS[ruta].poste);
                let lejos = (poste - apoyo).normalize_or(Vec2::X);
                // Van y vienen alrededor de su poste, y se apartan con la
                // alarma.
                let vuelta = Vec2::from_angle(dias * 2.2 + fase) * 0.25;
                let s = poste + sitio + vuelta + lejos * terraza.huida[ruta] * HUIDA;
                tr.translation = Vec3::new(s.x, 0.05, s.y);
            }
            Pieza::Halo(ruta) => {
                let quiere = if terraza.trapo.alarmas[ruta].is_some() {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
                if *visible != quiere {
                    *visible = quiere;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pausa_y_reanudacion_en_el_zocalo_no_rearman_el_cruce() {
        // El caso que encontró el tester 1 en la web: recién vuelto, Esc y
        // Esc. En pausa la física deja «en el suelo» en falso, y el primer
        // cuadro al seguir (ya con dt > 0) el cruce puede mirar antes de
        // que la física lo reponga. El rearme mira dónde está, no si pisa.
        let mut p = Perfil::nuevo();
        p.activo = true;
        let (x, y) = p.escenario.camara.expect("la grieta tiene cámara");
        p.llevar_a(x, y);
        assert!(p.junto_a_la_camara());
        let mut recien = true;
        // Quieto, sin pausa.
        recien = sigue_recien_vuelto(recien, p.en_el_zocalo(), false);
        // Pausa: dt = 0 y sin suelo.
        p.cuerpo.en_suelo = false;
        assert!(!p.junto_a_la_camara());
        recien = sigue_recien_vuelto(recien, p.en_el_zocalo(), true);
        // Primer cuadro al seguir: dt > 0 y todavía sin suelo.
        recien = sigue_recien_vuelto(recien, p.en_el_zocalo(), false);
        // La física lo repone.
        p.cuerpo.en_suelo = true;
        recien = sigue_recien_vuelto(recien, p.en_el_zocalo(), false);
        assert!(recien, "pausar y seguir no cuenta como apartarse");
        // Apartarse del zócalo sí.
        p.llevar_a(x + 80.0, y);
        assert!(!sigue_recien_vuelto(recien, p.en_el_zocalo(), false));
    }

    #[test]
    fn pausar_junto_a_la_camara_no_rearma_el_cruce() {
        // Recién vuelto y quieto en el zócalo: sigue sin poder cruzar.
        assert!(sigue_recien_vuelto(true, true, false));
        // En pausa la física no corre y «junto a la cámara» sale falso:
        // no cuenta como haberse apartado.
        assert!(sigue_recien_vuelto(true, false, true));
        // Apartarse de verdad sí rearma.
        assert!(!sigue_recien_vuelto(true, false, false));
        // Y nada lo vuelve a poner salvo volver de dentro.
        assert!(!sigue_recien_vuelto(false, true, true));
    }

    #[test]
    fn un_sabado_solo_se_pierde_cuando_pasa_su_mediodia() {
        let dia = 86_400.0;
        // Se entra el lunes; el sábado empieza a los cinco días.
        assert_eq!(mediciones_perdidas(0.4 * dia, 5.02 * dia), 0);
        assert_eq!(mediciones_perdidas(0.4 * dia, 5.49 * dia), 0);
        assert_eq!(mediciones_perdidas(0.4 * dia, 5.51 * dia), 1);
        assert_eq!(mediciones_perdidas(5.6 * dia, 6.5 * dia), 0);
        assert_eq!(mediciones_perdidas(0.4 * dia, 12.6 * dia), 2);
    }

    #[test]
    fn la_tela_cubre_al_narrador_solo_cuando_baja_sobre_el() {
        let mut t = Trapo::default();
        let debajo = Vec2::from(trapo::APOYO);
        assert!(!lo_cubre(debajo, &t.postura()), "arriba no cubre");
        t.pasar(trapo::DIAS_DE_BAJADA);
        assert!(lo_cubre(debajo, &t.postura()));
        assert!(!lo_cubre(SALIDA, &t.postura()), "fuera de la tela no");
        // Cuando se levanta, vuelve a vérsele.
        t.pasar(trapo::DIAS_DE_BAJADA);
        assert!(!lo_cubre(debajo, &t.postura()));
    }

    #[test]
    fn el_sabado_de_ari_se_cuenta_sin_cifras() {
        assert_eq!(nota_del_sabado(0), None);
        for n in [1, 2, 5] {
            let nota = nota_del_sabado(n).unwrap();
            assert!(nota.contains("Ari"), "{nota}");
            assert!(!nota.chars().any(|c| c.is_ascii_digit()), "{nota}");
        }
    }

    #[test]
    fn el_letrero_se_lee_antes_de_tener_el_poste_a_mano() {
        let poste = Vec2::from(RUTAS[2].poste);
        let cerca = poste + Vec2::X * (CERCA_DE_UN_POSTE + 1.0);
        assert!(poste_a_mano(cerca).is_none());
        assert!(se_lee_el_letrero(cerca, 2));
        assert!(!se_lee_el_letrero(poste + Vec2::X * 6.0, 2));
    }

    #[test]
    fn el_papel_se_aclara_al_esperar_y_cubre_todo_al_cruzar() {
        assert_eq!(velo(0.0, None), 0.0);
        assert!(velo(QUIETO_S / 2.0, None) < velo(QUIETO_S, None));
        assert!((velo(QUIETO_S, None) - VELO_DE_ESPERA).abs() < 1e-5);
        assert!(velo(0.0, Some((PAPEL_S / 2.0, true))) > 0.99);
        assert!(velo(0.0, Some((PAPEL_S, true))) < 0.01);
        // El cruce empieza donde lo dejó la espera: sin salto.
        let empalme = velo(0.0, Some((PAPEL_S / 2.0 * VELO_DE_ESPERA, true)));
        assert!((empalme - VELO_DE_ESPERA).abs() < 1e-5);
    }

    #[test]
    fn no_se_sale_de_la_mesa_y_la_diagonal_no_corre_mas() {
        let p = paso(Vec2::new(10.3, 5.9), Vec2::new(1.0, 1.0), 1.0);
        assert_eq!(p, BORDE);
        let recto = paso(Vec2::ZERO, Vec2::X, 1.0).length();
        let diagonal = paso(Vec2::ZERO, Vec2::new(1.0, 1.0), 1.0).length();
        assert!((recto - diagonal).abs() < 1e-4);
        assert_eq!(paso(Vec2::ONE, Vec2::ZERO, 1.0), Vec2::ONE);
    }

    #[test]
    fn se_entra_junto_a_la_salida_pero_no_encima_de_un_poste() {
        assert!(en_la_salida(SALIDA));
        assert!(!en_la_salida(Vec2::ZERO));
        assert_eq!(poste_a_mano(ENTRADA), None);
        assert!(ENTRADA.abs().cmple(BORDE).all() && SALIDA.abs().cmple(BORDE).all());
        for (i, r) in RUTAS.iter().enumerate() {
            let poste = Vec2::from(r.poste);
            assert_eq!(poste_a_mano(poste + Vec2::X * 0.5), Some(i));
            assert!(poste.abs().cmple(BORDE).all(), "se llega al poste {i}");
            assert!(!en_la_salida(poste));
        }
    }

    #[test]
    fn andar_de_poste_en_poste_da_tiempo_a_avisar() {
        // De la entrada a los dos postes de debajo de la tela, andando.
        let debajo: Vec<Vec2> = RUTAS
            .iter()
            .filter(|r| trapo::bajo_la_tela(r.poste))
            .map(|r| Vec2::from(r.poste))
            .collect();
        let mut camino = 0.0;
        let mut desde = ENTRADA;
        for p in debajo {
            camino += desde.distance(p);
            desde = p;
        }
        let dias = camino / PASO / SEGUNDOS_POR_DIA;
        assert!(dias < trapo::DIAS_DE_BAJADA * 0.8, "{dias} días de camino");
    }

    #[test]
    fn la_pista_dice_que_se_puede_hacer_en_cada_sitio() {
        let mut t = Terraza {
            pos: SALIDA,
            ..default()
        };
        assert!(pista(&t).contains("volver a la grieta"));
        t.pos = Vec2::from(RUTAS[2].poste);
        assert!(pista(&t).contains("avisar a la ruta de la línea roja"));
        t.trapo.alternar(2);
        assert!(pista(&t).contains("callar"));
        t.pos = Vec2::ZERO;
        t.rotulo = "Se apoya.".into();
        assert!(pista(&t).starts_with("Se apoya.\n"));
    }

    #[test]
    fn la_vuelta_no_da_cifras_y_dice_que_paso_con_las_rutas() {
        let mut t = Trapo::default();
        let nada = nota_de_vuelta(&t, 0.0);
        assert!(nada.contains("apenas") && nada.contains("no avisaste a nadie"));
        t.alternar(2);
        t.pasar(1.5);
        let una = nota_de_vuelta(&t, 1.5);
        assert!(una.contains("alarma de la ruta de la línea roja"), "{una}");
        t.alternar(3);
        let dos = nota_de_vuelta(&t, 1.5);
        assert!(
            dos.contains("línea roja y la ruta de las terrazas bajas"),
            "{dos}"
        );
        t.pasar(trapo::DIAS_DE_BAJADA);
        let fin = nota_de_vuelta(&t, 5.0);
        assert!(fin.contains("No quedó nadie debajo"));
        for nota in [nada, una, dos, fin] {
            assert!(!nota.chars().any(|c| c.is_ascii_digit()), "{nota}");
        }
    }

    #[test]
    fn lo_pintado_se_funde_con_la_llanura_sin_canto() {
        let px = pintar_la_mesa();
        for (x, y) in [(0, 0), (MESA_PX.0 - 1, 300), (500, 0), (500, MESA_PX.1 - 1)] {
            let i = (y * MESA_PX.0 + x) * 4;
            assert_eq!(px[i..i + 3], LLANURA, "borde en ({x}, {y})");
        }
    }

    #[test]
    fn el_estado_de_dentro_es_json() {
        let mut t = Terraza::default();
        assert_eq!(t.estado(), None);
        t.dentro = true;
        t.trapo.alternar(1);
        let s = t.estado().unwrap();
        assert!(s.starts_with('{') && s.ends_with('}'));
        assert!(s.contains(r#""alarmas":[false,true,false,false,false]"#));
        assert!(s.contains(r#""resultado":null"#));
    }

    #[test]
    fn la_mesa_pintada_tiene_grieta_y_rutas_de_color() {
        let px = pintar_la_mesa();
        assert_eq!(px.len(), MESA_PX.0 * MESA_PX.1 * 4);
        let en = |x: f32, z: f32| {
            let (i, j) = (
                ((x + 11.0) / 22.0 * MESA_PX.0 as f32) as usize,
                ((z + 6.5) / 13.0 * MESA_PX.1 as f32) as usize,
            );
            let k = (j * MESA_PX.0 + i) * 4;
            [px[k], px[k + 1], px[k + 2]]
        };
        // La grieta es oscura; la madera, clara.
        let (gx, gz) = (-0.4 + 1.6 * 0.5 + 0.7 * (3.5f32).sin(), 0.0);
        assert!(en(gx, gz)[0] < 140, "{:?}", en(gx, gz));
        assert!(en(-8.0, 4.0)[0] > 190);
    }

    #[test]
    fn cada_cuadro_toma_su_octavo_de_la_hoja() {
        let uv = uv_del_cuadro(3);
        assert_eq!(uv.transform_point2(Vec2::ZERO), Vec2::new(3.0 / 8.0, 0.0));
        assert_eq!(uv.transform_point2(Vec2::ONE), Vec2::new(4.0 / 8.0, 1.0));
    }
}
