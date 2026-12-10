//! La bóveda de la mano ocre: la cámara de las galerías viejas.
//!
//! Se cruza igual que en la terraza: quieto junto a la cámara, el papel se
//! queda en blanco y, al volver el color, se está en la sala baja vista en
//! el tiempo de ellos. Cinco lumbreras en la bóveda, solo una abierta a la
//! vez; una luz que cruza la sala en lo que dura una vela. Dentro, el
//! tiempo solo pasa mientras el narrador anda o espera a propósito.
//!
//! La sala es la de arte (assets/arte/3d/camaras/mano_ocre/, un .glb por
//! pieza), vestida aquí con el sombreado pastel, sin contornos. Las reglas
//! de la luz están en `yssa_core::luz`.

use bevy::camera::visibility::RenderLayers;
use bevy::gltf::{GltfAssetLabel, GltfMaterialName};
use bevy::pbr::ExtendedMaterial;
use bevy::prelude::*;
use yssa_core::luz::{Boveda, LUMBRERAS, Suceso};
use yssa_core::partida::Balance;

use crate::camara::Altura;
use crate::cel::{MaterialPastel, Pastel};
use crate::galerias::Galerias;
use crate::grieta::{GALERIAS, Perfil};
use crate::terraza::{
    ALTO_NARRADOR, CAMINAR, CUADROS_DE_CALENTAR, PAPEL, PAPEL_S, QUIETO_S, REPOSO, VELO_DE_ESPERA,
    sigue_recien_vuelto, uv_del_cuadro, velo,
};
use crate::valle::{
    Bitacora, Depurar, Dialogo, Juego, MapaDelValle, Paneles, ProgresionDelValle, Vista,
};

pub struct BovedaPlugin;

impl Plugin for BovedaPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MirarLaLuz>()
            .add_systems(Startup, crear)
            .add_systems(
                Update,
                (cruzar, actuar, vestir, dibujar)
                    .chain()
                    .after(crate::valle::seguir_al_narrador),
            );
    }
}

/// Andando por la sala, metros por segundo.
const PASO: f32 = 3.4;
/// Un día del Valle por cada tantos segundos andando o esperando.
const SEGUNDOS_POR_DIA: f32 = 10.0;
/// Hasta dónde se puede andar (x y z de la sala).
const SALA_MIN: Vec2 = Vec2::new(-11.6, -3.4);
const SALA_MAX: Vec2 = Vec2::new(11.6, 6.0);
const ENTRADA: Vec2 = Vec2::new(-8.4, 4.7);
const SALIDA: Vec2 = Vec2::new(-10.0, 4.0);
/// Los postes con la perilla de cada lumbrera están un paso por delante.
const Z_DE_LOS_POSTES: f32 = 1.6;
const CERCA_DE_UN_POSTE: f32 = 1.4;
const CERCA_DE_LA_SALIDA: f32 = 1.3;
/// Lo que se corre una tapa al abrirse (dato de arte).
const TAPA_ABIERTA: f32 = 2.45;
const CAPA: usize = 6;
const PENUMBRA: Color = Color::srgb(0.15, 0.12, 0.10);
const PLACA_APAGADA: Color = Color::srgb(0.56, 0.52, 0.47);
const PLACA_CON_LUZ: Color = Color::srgb(1.0, 0.95, 0.66);
const NOMBRES: [&str; 5] = ["primera", "segunda", "tercera", "cuarta", "última"];

/// El estado del cruce y de lo que pasa dentro.
#[derive(Resource, Default)]
pub struct MirarLaLuz {
    pub dentro: bool,
    quieto: f32,
    recien_vuelto: bool,
    avisada: bool,
    cambio: Option<(f32, bool)>,
    velo: f32,
    luz: Boveda,
    /// Dónde pisa el narrador: x y z de la sala.
    pos: Vec2,
    a_la_izquierda: bool,
    andando: bool,
    reloj: f32,
    rotulo: String,
    /// Semanas del Valle que se cerraron estando dentro: esperan a la vuelta.
    pendientes: Vec<Balance>,
    vista: bool,
    /// El momento del Valle en que se salió, para saber cuánto se vivió fuera.
    fuera_desde: Option<f64>,
    calentando: u8,
    /// Un papel en blanco pedido desde la galería (el rato de secarse).
    pub velo_de_fuera: f32,
    /// Vio volver la luz esperando dentro: lo dice la nota de la vuelta.
    velada: bool,
}

impl MirarLaLuz {
    fn cuadro(&self) -> usize {
        if self.andando {
            CAMINAR + (self.reloj * 8.0) as usize % 4
        } else {
            REPOSO
        }
    }

    /// Lo que queda de la vela de Orla, de 1 a 0; `None` antes de
    /// encenderla por primera vez.
    pub fn vela(&self) -> Option<f32> {
        self.vista.then(|| self.luz.vela())
    }

    /// Para las pruebas: lo que pasa dentro, como JSON.
    pub fn estado(&self) -> Option<String> {
        if !self.dentro {
            return None;
        }
        let l = &self.luz;
        let registro = l
            .registro
            .iter()
            .map(|r| format!("{r:.2}"))
            .collect::<Vec<_>>()
            .join(",");
        Some(format!(
            r#"{{"id":"mano_ocre","x":{:.2},"z":{:.2},"dia":{:.3},"luz":{},"abierta":{},"registro":[{}],"se_fue":{},"resuelto":{},"vela":{:.2}}}"#,
            self.pos.x,
            self.pos.y,
            l.dia,
            l.luz().map_or("null".into(), |x| format!("{x:.2}")),
            l.abierta.map_or("null".into(), |i| i.to_string()),
            registro,
            l.se_fue(),
            l.resuelto,
            l.vela(),
        ))
    }
}

fn poste_a_mano(pos: Vec2) -> Option<usize> {
    LUMBRERAS
        .iter()
        .position(|x| pos.distance(Vec2::new(*x, Z_DE_LOS_POSTES)) <= CERCA_DE_UN_POSTE)
}

fn en_la_salida(pos: Vec2) -> bool {
    pos.distance(SALIDA) <= CERCA_DE_LA_SALIDA
}

fn paso(pos: Vec2, hacia: Vec2, dt: f32) -> Vec2 {
    (pos + hacia.normalize_or_zero() * PASO * dt).clamp(SALA_MIN, SALA_MAX)
}

/// Desde dónde y hacia dónde mira la cámara: de frente a la pared del
/// fondo, siguiendo al narrador a lo largo de la sala.
fn encuadre(pos: Vec2) -> (Vec3, Vec3) {
    let x = pos.x.clamp(-9.0, 9.0) * 0.85;
    (
        Vec3::new(x - 1.0, 4.6, 12.0 + pos.y * 0.3),
        Vec3::new(x + 0.2, 2.5, 0.0),
    )
}

/// Lo que se lee abajo según dónde está el narrador.
fn pista(b: &MirarLaLuz) -> String {
    let que = if en_la_salida(b.pos) {
        "E  volver a la galería".to_string()
    } else if b.luz.vela_gastada() {
        "Sin vela no queda nada que ver. La salida está junto al plato.".to_string()
    } else if let Some(i) = poste_a_mano(b.pos) {
        if b.luz.abierta == Some(i) {
            format!("E  cerrar la {} lumbrera", NOMBRES[i])
        } else {
            format!("E  abrir la {} lumbrera", NOMBRES[i])
        }
    } else {
        "WASD  andar     Espacio  esperar     Quieto, aquí no pasa el tiempo".to_string()
    };
    if b.rotulo.is_empty() {
        que
    } else {
        format!("{}\n{que}", b.rotulo)
    }
}

/// Lo que el narrador anota al volver. Sin cifras: lo que sabe ahora.
fn nota_de_vuelta(l: &Boveda, primera_vuelta: bool, velada: bool) -> String {
    let mut nota = String::from(if velada {
        "Velé la oscuridad entera. Afuera pasó el domingo: en casa de Edda sirvieron sin mí."
    } else if l.resuelto {
        "Vuelvo. La vi irse por la última y la vi volver por la primera."
    } else if l.se_fue() {
        "Vuelvo. La luz se fue. Falta saber si regresa, y por dónde."
    } else {
        "Vuelvo. Todavía no sé por dónde se va la luz."
    });
    if l.vela_gastada() {
        nota += "\nDe la vela de Orla no queda nada.";
    }
    if primera_vuelta {
        nota += "\nEmpezó la condensación: el agua subió hasta la mancha. La balsa está en esta orilla.";
    }
    nota
}

/// Lo que se dice cuando pasa algo con la luz.
fn rotulo_de(suceso: Suceso) -> &'static str {
    match suceso {
        Suceso::Registrada(_) => "La placa todavía guarda la luz de esta lumbrera.",
        Suceso::VelaAMedias => "La vela de Orla va por la mitad.",
        Suceso::SeApago => "Se apagó. No entra por ninguna.",
        Suceso::Volvio => "Volvió. Por la primera, como si nada.",
        Suceso::VelaGastada => "Queda un dedo de vela.",
    }
}

// --- el cruce --------------------------------------------------------------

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
    mut boveda: ResMut<MirarLaLuz>,
    mut galerias: ResMut<Galerias>,
    mut bitacora: ResMut<Bitacora>,
    mut dialogo: ResMut<Dialogo>,
    mut paneles: ResMut<Paneles>,
) {
    if perfil.cual() != GALERIAS {
        return;
    }
    let dt = time.delta_secs().min(0.1);
    let camara = perfil
        .escenario
        .camara_id
        .as_deref()
        .and_then(|id| progresion.0.camaras.iter().find(|c| c.id == id));
    let b = &mut *boveda;
    if let Some((antes, destino)) = b.cambio {
        let t = antes + dt;
        // Con el papel en blanco del todo se cambia de sitio.
        if antes < PAPEL_S / 2.0 && t >= PAPEL_S / 2.0 {
            b.dentro = destino;
            perfil.en_camara = destino;
            if destino {
                b.pos = ENTRADA;
                b.a_la_izquierda = false;
                b.andando = false;
                // Lo que se vivió fuera: la luz cruzó sin testigos y andar
                // la galería con la vela encendida gastó cera.
                if let Some(desde) = b.fuera_desde.take() {
                    let dias = ((juego.partida.segundos - desde) / 86_400.0) as f32;
                    b.luz.salir_y_volver(dias);
                }
                b.rotulo = if b.luz.vela_gastada() {
                    "A oscuras.".into()
                } else if b.vista {
                    "Salí y volví. La vela es más corta que cuando la dejé.".into()
                } else {
                    "El mismo sitio. Otro tiempo.".into()
                };
                if !b.vista {
                    b.vista = true;
                    bitacora.anotar(
                        "Cruzo. Enciendo la vela de Orla. Lo que dure es lo que tengo.".to_string(),
                    );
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
                b.recien_vuelto = true;
                b.fuera_desde = Some(juego.partida.segundos);
                paneles.entregar(std::mem::take(&mut b.pendientes));
                let primera = galerias.volver_de_la_boveda();
                let velada = std::mem::take(&mut b.velada);
                bitacora.anotar(nota_de_vuelta(&b.luz, primera, velada));
            }
        }
        b.cambio = (t < PAPEL_S).then_some((t, destino));
        b.velo = velo(0.0, b.cambio);
        return;
    }
    if b.dentro {
        b.velo = 0.0;
        return;
    }
    let junto = perfil.junto_a_la_camara()
        && *vista == Vista::Valle
        && altura.s <= 0.0
        && !paneles.cuaderno
        && !crate::valle::leyendo_balance(&vista, &paneles);
    b.recien_vuelto = sigue_recien_vuelto(
        b.recien_vuelto,
        perfil.en_el_zocalo(),
        time.delta_secs() == 0.0,
    );
    let quieto = teclado.get_pressed().next().is_none();
    if !junto || !quieto {
        b.quieto = 0.0;
        b.velo = 0.0;
        b.avisada &= junto;
        return;
    }
    if b.recien_vuelto {
        return;
    }
    let abierta =
        depurar.0 || camara.is_some_and(|c| crate::valle::camara_abierta(c, &juego.partida));
    b.quieto += dt;
    if abierta {
        b.velo = velo(b.quieto, None);
    }
    if b.quieto >= QUIETO_S {
        b.quieto = 0.0;
        if abierta {
            b.cambio = Some((PAPEL_S / 2.0 * VELO_DE_ESPERA, true));
        } else if !b.avisada {
            b.avisada = true;
            bitacora.anotar(format!(
                "{}: te quedas quieto, pero todavía no sabes mirar por ella.",
                camara.map(|c| c.nombre()).unwrap_or_default()
            ));
        }
    }
}

/// Dentro: andar, abrir y cerrar lumbreras, esperar. Solo eso mueve el
/// tiempo.
fn actuar(
    time: Res<Time>,
    teclado: Res<ButtonInput<KeyCode>>,
    pulsadas: Res<crate::teclas::Pulsadas>,
    mapa: Res<MapaDelValle>,
    mut juego: ResMut<Juego>,
    mut boveda: ResMut<MirarLaLuz>,
    mut bitacora: ResMut<Bitacora>,
    mut dialogo: ResMut<Dialogo>,
    paneles: Res<Paneles>,
) {
    if !boveda.dentro || boveda.cambio.is_some() || paneles.cuaderno {
        return;
    }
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
    let b = &mut *boveda;
    b.andando = hacia != Vec2::ZERO;
    if b.andando {
        b.pos = paso(b.pos, hacia, dt);
        if hacia.x != 0.0 {
            b.a_la_izquierda = hacia.x < 0.0;
        }
        b.reloj += dt;
    } else {
        b.reloj = 0.0;
    }
    if pulsadas.una(KeyCode::KeyE) {
        if en_la_salida(b.pos) {
            b.cambio = Some((0.0, false));
            return;
        }
        if let Some(i) = poste_a_mano(b.pos)
            && !b.luz.vela_gastada()
        {
            b.rotulo = if b.luz.alternar(i) {
                format!("Corro la tapa de la {} lumbrera.", NOMBRES[i])
            } else {
                format!("Cierro la {} lumbrera.", NOMBRES[i])
            };
        }
    }
    // Esperar a propósito (velar) también es dejar pasar el tiempo.
    let espera = teclado.pressed(KeyCode::Space);
    if !(b.andando || espera) || b.luz.vela_gastada() {
        return;
    }
    let dias = dt / SEGUNDOS_POR_DIA;
    let antes = b.luz.dia;
    for suceso in b.luz.pasar(dias) {
        b.rotulo = rotulo_de(suceso).into();
        match suceso {
            Suceso::VelaAMedias => bitacora.anotar("La vela de Orla va por la mitad.".into()),
            Suceso::Volvio => {
                // El premio de la cámara: la prueba, apuntada. (La ficha
                // la_luz_cruza es del círculo 1; cuando su guion esté
                // cargado, entra en el cuaderno.)
                juego.partida.mundo.hechos.insert("mano_ocre".into());
                b.velada = true;
                bitacora.anotar(
                    "La luz entró por la primera lumbrera y se fue por la última. Se apagó. Cuando volví a mirar, estaba otra vez en la primera."
                        .into(),
                );
            }
            Suceso::VelaGastada => {
                bitacora
                    .anotar("Se acabó la vela de Orla. Salgo a tientas, tocando la pared.".into());
                b.cambio = Some((0.0, false));
            }
            _ => {}
        }
    }
    let pasaron = b.luz.dia - antes;
    if pasaron <= 0.0 || juego.partida.terminada() {
        return;
    }
    let sucesos = juego.partida.avanzar(f64::from(pasaron) * 86_400.0);
    // Dentro no se abre ningún balance: esperan a la vuelta.
    b.pendientes.extend(sucesos.iter().filter_map(|s| match s {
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
struct Sala;
#[derive(Component)]
struct CamaraDeLaBoveda;
#[derive(Component)]
struct Velo;
#[derive(Component)]
struct Rotulo;
#[derive(Component)]
struct CajaDelRotulo;
#[derive(Component)]
struct NarradorDentro;
/// Una malla de arte que ya lleva su material y su capa.
#[derive(Component)]
struct Vestida;

/// Lo que cambia con la luz y con la vela.
#[derive(Component, Clone, Copy)]
enum Pieza {
    Tapa(usize),
    Haz(usize),
    /// La cara de una placa: gris hasta que guarda la luz.
    Placa(usize),
    /// Una mano del suelo (la de la primera o la de la última lumbrera) y
    /// su color de reposo.
    Mano(usize, Color),
    Cera,
    Llama,
}

/// Qué pieza es un nodo de arte, por su nombre.
fn pieza_del_nodo(nombre: &str) -> Option<Pieza> {
    let numero = |prefijo: &str| -> Option<usize> {
        nombre
            .strip_prefix(prefijo)?
            .chars()
            .next()?
            .to_digit(10)
            .map(|n| n as usize)
            .filter(|n| *n < 5)
    };
    if let Some(i) = numero("tapa_") {
        Some(Pieza::Tapa(i))
    } else if let Some(i) = numero("haz_") {
        Some(Pieza::Haz(i))
    } else if nombre == "cera" {
        Some(Pieza::Cera)
    } else if nombre == "llama" {
        Some(Pieza::Llama)
    } else {
        None
    }
}

const PIEZAS_DE_ARTE: [&str; 9] = [
    "sala",
    "lumbreras",
    "tapas",
    "haces",
    "placas",
    "manos_ocre",
    "escritura",
    "vela",
    "salida",
];

fn crear(
    mut commands: Commands,
    assets: Res<AssetServer>,
    piezas: Res<crate::interfaz::Piezas>,
    mut mallas: ResMut<Assets<Mesh>>,
    mut planos: ResMut<Assets<StandardMaterial>>,
) {
    let capa = RenderLayers::layer(CAPA);
    commands.spawn((
        Camera3d::default(),
        Camera {
            // Debajo de todo: la interfaz se pinta encima.
            order: -1,
            is_active: false,
            clear_color: ClearColorConfig::Custom(PENUMBRA),
            ..default()
        },
        Projection::from(PerspectiveProjection {
            fov: 46f32.to_radians(),
            near: 0.1,
            far: 120.0,
            ..default()
        }),
        // Sin curva de tono: los pasteles salen tal cual.
        bevy::core_pipeline::tonemapping::Tonemapping::None,
        capa.clone(),
        CamaraDeLaBoveda,
    ));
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
    commands
        .spawn((Transform::default(), Visibility::Hidden, Sala))
        .with_children(|sala| {
            for pieza in PIEZAS_DE_ARTE {
                sala.spawn(WorldAssetRoot(
                    assets
                        .load(GltfAssetLabel::Scene(0).from_asset(format!(
                            "arte/3d/camaras/mano_ocre/mano_ocre_{pieza}.glb"
                        ))),
                ));
            }
            // El narrador: el mismo dibujo que en la galería.
            let alto = ALTO_NARRADOR * 300.0 / 224.0;
            sala.spawn((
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
    // Una sola línea de texto abajo, sobre el papel del diseñador.
    let texto = commands
        .spawn((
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

/// Viste las mallas de arte según llegan: capa de la bóveda, sombreado
/// pastel para lo que no emite y color liso para lo que es luz o pintura.
fn vestir(
    mut commands: Commands,
    sala: Query<Entity, With<Sala>>,
    padres: Query<&ChildOf>,
    nombres: Query<&Name>,
    nuevas: Query<
        (
            Entity,
            &GltfMaterialName,
            &MeshMaterial3d<StandardMaterial>,
            &ChildOf,
        ),
        Without<Vestida>,
    >,
    mut planos: ResMut<Assets<StandardMaterial>>,
    mut pasteles: ResMut<Assets<MaterialPastel>>,
) {
    let Ok(sala) = sala.single() else {
        return;
    };
    let capa = RenderLayers::layer(CAPA);
    // La luz viene de arriba y un poco de la derecha, como en la galería.
    let luz = Vec4::new(0.45, 0.8, -0.15, 1.0);
    for (malla, material, viejo, padre) in &nuevas {
        if !padres.iter_ancestors(malla).any(|e| e == sala) {
            continue;
        }
        let Some((color, emite)) = planos
            .get(&viejo.0)
            .map(|m| (m.base_color, m.emissive != LinearRgba::BLACK))
        else {
            continue;
        };
        let nodo = nombres.get(padre.parent()).map_or("", |n| n.as_str());
        let mut e = commands.entity(malla);
        e.remove::<MeshMaterial3d<StandardMaterial>>()
            .insert((capa.clone(), Vestida));
        let liso = |color: Color, mezcla: bool| StandardMaterial {
            base_color: color,
            unlit: true,
            alpha_mode: if mezcla {
                AlphaMode::Blend
            } else {
                AlphaMode::Opaque
            },
            cull_mode: None,
            double_sided: mezcla,
            ..default()
        };
        if material.0.starts_with("gl_c_haz") {
            e.insert(MeshMaterial3d(
                planos.add(liso(color.with_alpha(0.32), true)),
            ));
        } else if material.0 == "gl_c_placa_luz" {
            let i = nodo
                .strip_prefix("placa_")
                .and_then(|n| n.parse::<usize>().ok())
                .unwrap_or(0)
                .min(4);
            e.insert((
                MeshMaterial3d(planos.add(liso(PLACA_APAGADA, false))),
                Pieza::Placa(i),
            ));
        } else if let Some(resto) = nodo.strip_prefix("mano_suelo_") {
            let i = if resto.starts_with('0') { 0 } else { 4 };
            e.insert((
                MeshMaterial3d(planos.add(liso(color, false))),
                Pieza::Mano(i, color),
            ));
        } else if emite {
            e.insert(MeshMaterial3d(planos.add(liso(color, false))));
        } else {
            e.insert(MeshMaterial3d(pasteles.add(ExtendedMaterial {
                base: StandardMaterial {
                    base_color: color,
                    perceptual_roughness: 1.0,
                    ..default()
                },
                extension: Pastel { luz, ..default() },
            })));
        }
        if let Some(pieza) = pieza_del_nodo(nodo) {
            commands.entity(padre.parent()).insert(pieza);
        }
    }
}

fn dibujar(
    time: Res<Time<Real>>,
    mut boveda: ResMut<MirarLaLuz>,
    perfil: Res<Perfil>,
    movimiento: Res<crate::interfaz::Movimiento>,
    mut planos: ResMut<Assets<StandardMaterial>>,
    mut sala: Query<&mut Visibility, (With<Sala>, Without<Pieza>, Without<NarradorDentro>)>,
    mut camara: Query<
        (&mut Camera, &mut Transform),
        (
            With<CamaraDeLaBoveda>,
            Without<Pieza>,
            Without<NarradorDentro>,
        ),
    >,
    mut narrador: Query<
        (&mut Transform, &MeshMaterial3d<StandardMaterial>),
        (With<NarradorDentro>, Without<Pieza>),
    >,
    mut nodos: Query<
        (&Pieza, &mut Transform, &mut Visibility),
        (Without<NarradorDentro>, Without<Sala>),
    >,
    caras: Query<(&Pieza, &MeshMaterial3d<StandardMaterial>), Without<NarradorDentro>>,
    mut velo: Query<&mut BackgroundColor, With<Velo>>,
    mut rotulo: Query<&mut Text, With<Rotulo>>,
    mut caja: Query<&mut Node, With<CajaDelRotulo>>,
    mut cuadro_puesto: Local<usize>,
) {
    let en_las_galerias = perfil.cual() == GALERIAS;
    if let Ok(mut color) = velo.single_mut() {
        let quiere = PAPEL.with_alpha(if en_las_galerias {
            boveda.velo.max(boveda.velo_de_fuera)
        } else {
            0.0
        });
        if color.0 != quiere {
            color.0 = quiere;
        }
    }
    // Al entrar en las galerías la sala se pinta unos cuadros a escondidas,
    // para que el primer cruce no dé un parón.
    if perfil.activo && en_las_galerias && boveda.calentando == 0 {
        boveda.calentando = CUADROS_DE_CALENTAR + 1;
    } else if boveda.calentando > 1 {
        boveda.calentando -= 1;
    }
    let dentro = boveda.dentro;
    let pintar = dentro || boveda.calentando > 1;
    if let Ok(mut v) = sala.single_mut() {
        let quiere = if pintar {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if *v != quiere {
            *v = quiere;
        }
    }
    if let Ok(mut n) = caja.single_mut() {
        let quiere = if dentro { Display::Flex } else { Display::None };
        if n.display != quiere {
            n.display = quiere;
        }
    }
    if dentro && let Ok(mut texto) = rotulo.single_mut() {
        let pista = pista(&boveda);
        if texto.0 != pista {
            texto.0 = pista;
        }
    }
    let Ok((mut cam, mut donde)) = camara.single_mut() else {
        return;
    };
    if cam.is_active != pintar {
        cam.is_active = pintar;
    }
    if !pintar {
        return;
    }
    let (ojo, mira) = encuadre(boveda.pos);
    *donde = Transform::from_translation(ojo).looking_at(mira, Vec3::Y);
    if let Ok((mut tr, material)) = narrador.single_mut() {
        let alto = ALTO_NARRADOR * 300.0 / 224.0;
        // Los pies del dibujo caen 126 px por debajo del centro del cuadro.
        tr.translation = Vec3::new(boveda.pos.x, alto * 126.0 / 300.0, boveda.pos.y);
        tr.rotation = donde.rotation;
        tr.scale.x = if boveda.a_la_izquierda { -1.0 } else { 1.0 };
        let cuadro = boveda.cuadro();
        if *cuadro_puesto != cuadro
            && let Some(mut m) = planos.get_mut(&material.0)
        {
            m.uv_transform = uv_del_cuadro(cuadro);
            *cuadro_puesto = cuadro;
        }
    }
    // Todo lo demás depende solo de la luz y de la vela.
    let l = &boveda.luz;
    let vela = l.vela();
    for (pieza, mut tr, mut visible) in &mut nodos {
        match *pieza {
            Pieza::Tapa(i) => {
                // Arte dejó la primera ya corrida en el modelo.
                let abierta = if l.abierta == Some(i) {
                    TAPA_ABIERTA
                } else {
                    0.0
                };
                let de_arte = if i == 0 { TAPA_ABIERTA } else { 0.0 };
                tr.translation.x = abierta - de_arte;
            }
            Pieza::Haz(i) => {
                let quiere = if l.abierta == Some(i) && l.entra_luz() {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
                if *visible != quiere {
                    *visible = quiere;
                }
            }
            Pieza::Cera => {
                tr.scale.y = vela.max(0.04);
                tr.translation.y = 0.05 + 0.5 * vela.max(0.04);
            }
            Pieza::Llama => {
                tr.translation.y = 0.05 + vela.max(0.04) + 0.13;
                let quiere = if l.vela_gastada() {
                    Visibility::Hidden
                } else {
                    Visibility::Inherited
                };
                if *visible != quiere {
                    *visible = quiere;
                }
            }
            Pieza::Placa(_) | Pieza::Mano(..) => {}
        }
    }
    // La mano que late es la señal: con «reducir movimiento» solo se aviva.
    let late = l.mano_que_late();
    let pulso = if movimiento.reducido {
        0.6
    } else {
        0.5 + 0.5 * (time.elapsed_secs() * 3.0).sin()
    };
    for (pieza, material) in &caras {
        let quiere = match *pieza {
            Pieza::Placa(i) => PLACA_APAGADA.mix(&PLACA_CON_LUZ, l.registro[i].clamp(0.0, 1.0)),
            Pieza::Mano(i, base) if late == Some(i) => base.mix(&PLACA_CON_LUZ, pulso * 0.7),
            Pieza::Mano(_, base) => base,
            _ => continue,
        };
        if planos
            .get(&material.0)
            .is_some_and(|m| m.base_color != quiere)
            && let Some(mut m) = planos.get_mut(&material.0)
        {
            m.base_color = quiere;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cada_lumbrera_tiene_su_poste_a_mano() {
        for (i, x) in LUMBRERAS.iter().enumerate() {
            assert_eq!(poste_a_mano(Vec2::new(*x, Z_DE_LOS_POSTES + 0.8)), Some(i));
        }
        assert_eq!(poste_a_mano(Vec2::new(-6.0, 1.6)), None);
        // Se entra a un paso del aro de salida, pero fuera de él.
        assert!(!en_la_salida(ENTRADA));
        assert!(en_la_salida(SALIDA));
        assert!(ENTRADA.distance(SALIDA) < 2.5);
    }

    #[test]
    fn no_se_sale_de_la_sala() {
        let mut pos = ENTRADA;
        for _ in 0..600 {
            pos = paso(pos, Vec2::new(1.0, -1.0), 0.05);
        }
        assert_eq!(pos, Vec2::new(SALA_MAX.x, SALA_MIN.y));
    }

    #[test]
    fn las_piezas_de_arte_se_reconocen_por_nombre() {
        assert!(matches!(pieza_del_nodo("tapa_3"), Some(Pieza::Tapa(3))));
        assert!(matches!(pieza_del_nodo("haz_0"), Some(Pieza::Haz(0))));
        assert!(matches!(pieza_del_nodo("cera"), Some(Pieza::Cera)));
        assert!(matches!(pieza_del_nodo("llama"), Some(Pieza::Llama)));
        assert!(pieza_del_nodo("poste_2").is_none());
        assert!(pieza_del_nodo("tapa_9").is_none());
        for pieza in PIEZAS_DE_ARTE {
            let ruta = format!(
                "{}/../../assets/arte/3d/camaras/mano_ocre/mano_ocre_{pieza}.glb",
                env!("CARGO_MANIFEST_DIR")
            );
            assert!(std::path::Path::new(&ruta).exists(), "{ruta}");
        }
    }

    #[test]
    fn la_pista_dice_que_hace_e_y_la_nota_de_vuelta_no_lleva_cifras() {
        let mut b = MirarLaLuz {
            pos: Vec2::new(0.0, 1.6),
            ..default()
        };
        assert!(pista(&b).contains("abrir la tercera lumbrera"));
        b.luz.alternar(2);
        assert!(pista(&b).contains("cerrar la tercera lumbrera"));
        b.pos = SALIDA;
        assert!(pista(&b).contains("volver a la galería"));
        b.pos = Vec2::new(-6.0, 4.0);
        assert!(pista(&b).contains("Espacio  esperar"));
        for primera in [false, true] {
            let nota = nota_de_vuelta(&b.luz, primera, false);
            assert!(!nota.chars().any(|c| c.is_ascii_digit()), "{nota}");
            assert_eq!(nota.contains("condensación"), primera);
        }
    }
}
