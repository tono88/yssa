//! El Valle en 2D cenital: el narrador camina por el mapa mientras el reloj corre.
//!
//! Es un juego de exploración: no hay menús de respuesta. Lo que ocurre depende
//! de dónde está el narrador y a qué hora. Los avisos llegan al margen, las
//! escenas pasan a su alrededor y, al cerrar la semana, el balance cuenta lo
//! que ocurrió sin él.

use bevy::prelude::*;
use yssa_core::guion::{self, Dia};
use yssa_core::partida::{Balance, Mundo, Partida, Suceso};

use crate::camara::Transicion;
use crate::reloj::Reloj;

pub struct VallePlugin;

impl Plugin for VallePlugin {
    fn build(&self, app: &mut App) {
        let guion = guion::leer(GUION_CIRCULO_0).expect("assets/guion/circulo_0.ron debe cargar");
        app.insert_resource(Juego {
            // El círculo empieza un lunes a las siete, en casa.
            partida: Partida::nueva(guion, Mundo::default(), 7),
        })
        .init_resource::<Vista>()
        .init_resource::<Bitacora>()
        .init_resource::<Dialogo>()
        .init_resource::<Paneles>()
        .add_systems(Startup, (crear_mapa, crear_interfaz))
        .add_systems(
            Update,
            (
                cambiar_de_vista,
                caminar,
                correr_el_reloj,
                explorar,
                pasar_dialogo,
                teclas_de_paneles,
                seguir_al_narrador,
                correr_la_franja_de_luz,
                pintar_interfaz,
                mostrar_segun_vista,
            )
                .chain()
                .before(crate::camara::colocar_camara),
        );
    }
}

/// El guion va dentro del ejecutable para que la versión web no dependa de
/// leer archivos.
const GUION_CIRCULO_0: &str = include_str!("../../../assets/guion/circulo_0.ron");

/// Minutos del Valle que pasan por cada segundo de juego en el mapa.
const MINUTOS_POR_SEGUNDO: f64 = 4.0;
/// Con un globo de diálogo abierto el reloj se frena para dejar leer.
const FRENO_CON_DIALOGO: f64 = 0.15;
const VELOCIDAD_NARRADOR: f32 = 300.0;
/// Margen alrededor de una zona en el que ya cuenta como estar en ella.
const RADIO_GENEROSO: f32 = 26.0;
const SEGUNDOS_POR_LINEA: f32 = 4.5;

const PAPEL_MAPA: Color = Color::srgb(0.90, 0.83, 0.70);
const TINTA: Color = Color::srgb(0.22, 0.16, 0.12);
const FONDO: Color = Color::srgba(0.96, 0.91, 0.81, 0.90);

/// Qué se está mirando: el mapa del Valle o, acoplado, el salón de los árboles.
#[derive(Resource, Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Vista {
    #[default]
    Valle,
    Acoplado,
}

#[derive(Resource)]
pub struct Juego {
    pub partida: Partida,
}

/// Las notas al margen del mapa, de la más nueva a la más vieja.
#[derive(Resource, Default)]
struct Bitacora(Vec<String>);

impl Bitacora {
    fn anotar(&mut self, texto: String) {
        self.0.insert(0, texto);
        self.0.truncate(40);
    }
}

/// Líneas de diálogo ambiental pendientes de mostrarse.
#[derive(Resource, Default)]
struct Dialogo {
    cola: Vec<(String, String)>,
    restante: f32,
}

#[derive(Resource, Default)]
struct Paneles {
    cuaderno: bool,
    balance: Option<Balance>,
}

// --- el mapa ---------------------------------------------------------------

#[derive(Clone, Copy)]
enum Tipo {
    Casa,
    Oficio,
    Instituto,
    Campo,
    Grieta,
    Barrio,
}

impl Tipo {
    fn color(self) -> Color {
        match self {
            Tipo::Casa => Color::srgb(0.78, 0.52, 0.38),
            Tipo::Oficio => Color::srgb(0.80, 0.66, 0.40),
            Tipo::Instituto => Color::srgb(0.62, 0.66, 0.66),
            Tipo::Campo => Color::srgb(0.60, 0.66, 0.42),
            Tipo::Grieta => Color::srgb(0.52, 0.40, 0.30),
            Tipo::Barrio => Color::srgb(0.86, 0.74, 0.50),
        }
    }
}

struct Zona {
    id: &'static str,
    nombre: &'static str,
    centro: Vec2,
    tamano: Vec2,
    tipo: Tipo,
}

const fn zona(
    id: &'static str,
    nombre: &'static str,
    (x, y): (f32, f32),
    (w, h): (f32, f32),
    tipo: Tipo,
) -> Zona {
    Zona {
        id,
        nombre,
        centro: Vec2::new(x, y),
        tamano: Vec2::new(w, h),
        tipo,
    }
}

/// El Valle visto desde arriba. Norte arriba: las grietas; poniente a la
/// izquierda: el lindero y el terreno, al pie de los grandes árboles.
const ZONAS: &[Zona] = &[
    // Norte: las juntas del suelo.
    zona(
        "grietas_norte",
        "Grietas del norte",
        (-150.0, 760.0),
        (520.0, 150.0),
        Tipo::Grieta,
    ),
    zona(
        "grieta_bomba",
        "La bomba vieja",
        (250.0, 760.0),
        (200.0, 150.0),
        Tipo::Grieta,
    ),
    zona(
        "estacion_bombeo",
        "Estación de bombeo",
        (520.0, 740.0),
        (240.0, 150.0),
        Tipo::Oficio,
    ),
    // Centro: el pueblo.
    zona(
        "casa_narrador",
        "Casa",
        (0.0, 0.0),
        (220.0, 160.0),
        Tipo::Casa,
    ),
    zona(
        "escuela",
        "Escuela",
        (330.0, 60.0),
        (220.0, 150.0),
        Tipo::Barrio,
    ),
    zona(
        "taller",
        "Taller",
        (-320.0, 40.0),
        (220.0, 150.0),
        Tipo::Oficio,
    ),
    zona(
        "barrio_luz",
        "Barrio de la Luz",
        (40.0, 300.0),
        (360.0, 170.0),
        Tipo::Barrio,
    ),
    zona(
        "galerias_viejas",
        "Galerías viejas",
        (-380.0, 330.0),
        (300.0, 190.0),
        Tipo::Barrio,
    ),
    zona(
        "carpinteria",
        "Carpintería de Aron",
        (420.0, 330.0),
        (220.0, 150.0),
        Tipo::Oficio,
    ),
    zona(
        "carpinteria_sala",
        "Sala de Aron",
        (620.0, 330.0),
        (150.0, 150.0),
        Tipo::Oficio,
    ),
    // Oriente: el Instituto.
    zona(
        "salon",
        "El salón",
        (860.0, -40.0),
        (300.0, 200.0),
        Tipo::Instituto,
    ),
    zona(
        "mirador",
        "Mirador",
        (860.0, 190.0),
        (200.0, 130.0),
        Tipo::Instituto,
    ),
    zona(
        "archivo",
        "Archivo",
        (860.0, -280.0),
        (220.0, 140.0),
        Tipo::Instituto,
    ),
    zona(
        "archivo_tercer_sotano",
        "Tercer sótano",
        (860.0, -440.0),
        (220.0, 120.0),
        Tipo::Instituto,
    ),
    zona(
        "instituto_estacionamiento",
        "Estacionamiento",
        (600.0, -280.0),
        (200.0, 140.0),
        Tipo::Instituto,
    ),
    // Sur: la familia.
    zona(
        "casa_edda",
        "Casa de Edda",
        (-60.0, -380.0),
        (260.0, 170.0),
        Tipo::Casa,
    ),
    zona(
        "casa_edda_corredor",
        "Corredor",
        (-60.0, -530.0),
        (260.0, 90.0),
        Tipo::Casa,
    ),
    zona(
        "casa_edda_fondo",
        "Cuarto del fondo",
        (-60.0, -650.0),
        (260.0, 110.0),
        Tipo::Casa,
    ),
    zona(
        "casa_orla",
        "Casa de Orla",
        (310.0, -500.0),
        (230.0, 160.0),
        Tipo::Casa,
    ),
    zona(
        "comedor_viejo_camino",
        "Comedor del camino viejo",
        (-470.0, -520.0),
        (280.0, 150.0),
        Tipo::Oficio,
    ),
    // Poniente: el campo, al pie de los árboles.
    zona(
        "terreno",
        "El terreno",
        (-800.0, -40.0),
        (320.0, 260.0),
        Tipo::Campo,
    ),
    zona(
        "terreno_base_arbol",
        "Al pie del árbol",
        (-1010.0, -40.0),
        (140.0, 180.0),
        Tipo::Campo,
    ),
    zona(
        "lindero",
        "El lindero",
        (-800.0, 330.0),
        (320.0, 200.0),
        Tipo::Campo,
    ),
];

/// Los grandes árboles: copas enormes que asoman en el borde del mapa.
const ARBOLES: &[(f32, f32, f32)] = &[
    (-1230.0, -60.0, 190.0),
    (-1180.0, 430.0, 170.0),
    (1230.0, -120.0, 200.0),
    (1260.0, 330.0, 180.0),
    (1180.0, -560.0, 170.0),
    (-1200.0, -560.0, 180.0),
    (700.0, 1010.0, 190.0),
    (-600.0, 1030.0, 200.0),
];

fn zona_en(p: Vec2) -> Option<&'static Zona> {
    ZONAS
        .iter()
        .filter(|z| {
            let d = (p - z.centro).abs() - z.tamano / 2.0;
            d.x <= RADIO_GENEROSO && d.y <= RADIO_GENEROSO
        })
        // Si hay varias, gana la más pequeña: un cuarto dentro de una casa.
        .min_by(|a, b| {
            (a.tamano.x * a.tamano.y)
                .partial_cmp(&(b.tamano.x * b.tamano.y))
                .unwrap()
        })
}

fn nombre_de_zona(id: &str) -> &str {
    ZONAS
        .iter()
        .find(|z| z.id == id)
        .map(|z| z.nombre)
        .unwrap_or(id)
}

#[derive(Component)]
struct CamaraValle;

#[derive(Component)]
struct Narrador;

#[derive(Component)]
struct FranjaDeLuz;

/// Todo lo que pertenece al mapa 2D, para ocultarlo al acoplarse.
#[derive(Component)]
struct DelMapa;

fn crear_mapa(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut colores: ResMut<Assets<ColorMaterial>>,
    assets: Res<AssetServer>,
) {
    let cursiva: Handle<Font> = assets.load("fuentes/LiberationSerif-Italic.ttf");

    commands.spawn((
        Camera2d,
        Camera {
            order: 1,
            clear_color: ClearColorConfig::Custom(PAPEL_MAPA),
            ..default()
        },
        CamaraValle,
    ));

    // El suelo: la «llanura de vetas paralelas».
    for i in -40..=40 {
        commands.spawn((
            Sprite::from_color(Color::srgba(0.55, 0.42, 0.28, 0.16), Vec2::new(3200.0, 2.0)),
            Transform::from_xyz(0.0, i as f32 * 34.0, -5.0),
            DelMapa,
        ));
    }

    for z in ZONAS {
        // Borde de tinta y lavado de color.
        commands.spawn((
            Sprite::from_color(TINTA.with_alpha(0.55), z.tamano + Vec2::splat(4.0)),
            Transform::from_translation(z.centro.extend(0.0)),
            DelMapa,
        ));
        commands.spawn((
            Sprite::from_color(z.tipo.color(), z.tamano),
            Transform::from_translation(z.centro.extend(0.1)),
            DelMapa,
        ));
        commands.spawn((
            Text2d::new(z.nombre),
            TextFont {
                font: cursiva.clone().into(),
                font_size: FontSize::Px(19.0),
                ..default()
            },
            TextColor(TINTA),
            Transform::from_translation(
                (z.centro + Vec2::new(0.0, z.tamano.y / 2.0 - 16.0)).extend(0.3),
            ),
            DelMapa,
        ));
    }

    // Los grandes árboles: copas oscuras, inmóviles, símbolos de mapa.
    let copa = meshes.add(Circle::new(1.0));
    let verdes = [
        colores.add(Color::srgb(0.27, 0.36, 0.24)),
        colores.add(Color::srgb(0.33, 0.41, 0.25)),
        colores.add(Color::srgb(0.24, 0.32, 0.25)),
    ];
    let sombra = colores.add(Color::srgba(0.20, 0.15, 0.10, 0.18));
    for (i, (x, y, r)) in ARBOLES.iter().enumerate() {
        commands.spawn((
            Mesh2d(copa.clone()),
            MeshMaterial2d(sombra.clone()),
            Transform::from_xyz(x + 60.0, y - 50.0, 0.5).with_scale(Vec3::splat(*r)),
            DelMapa,
        ));
        commands.spawn((
            Mesh2d(copa.clone()),
            MeshMaterial2d(verdes[i % verdes.len()].clone()),
            Transform::from_xyz(*x, *y, 0.6).with_scale(Vec3::splat(*r)),
            DelMapa,
        ));
    }

    // La luz que se corre: una franja dorada que cruza el Valle con el día.
    commands.spawn((
        Sprite::from_color(
            Color::srgba(1.0, 0.86, 0.45, 0.20),
            Vec2::new(520.0, 4200.0),
        ),
        Transform::from_xyz(0.0, 0.0, 0.8).with_rotation(Quat::from_rotation_z(-0.35)),
        FranjaDeLuz,
        DelMapa,
    ));

    // El narrador.
    let tinta = colores.add(TINTA);
    let saco = colores.add(Color::srgb(0.30, 0.42, 0.52));
    commands
        .spawn((
            Transform::from_xyz(0.0, 0.0, 2.0),
            Visibility::default(),
            Narrador,
            DelMapa,
        ))
        .with_children(|n| {
            n.spawn((
                Mesh2d(copa.clone()),
                MeshMaterial2d(tinta),
                Transform::from_scale(Vec3::splat(13.0)),
            ));
            n.spawn((
                Mesh2d(copa.clone()),
                MeshMaterial2d(saco),
                Transform::from_xyz(0.0, 0.0, 0.1).with_scale(Vec3::splat(10.0)),
            ));
        });
}

// --- sistemas --------------------------------------------------------------

fn cambiar_de_vista(
    teclado: Res<ButtonInput<KeyCode>>,
    juego: Res<Juego>,
    mut vista: ResMut<Vista>,
    mut t: ResMut<Transicion>,
    mut bitacora: ResMut<Bitacora>,
    paneles: Res<Paneles>,
) {
    if paneles.balance.is_some() {
        return;
    }
    match *vista {
        Vista::Valle if teclado.just_pressed(KeyCode::KeyQ) => {
            // Solo se mira a los árboles desde donde hay instrumentos.
            let zona = juego.partida.mundo.zona.as_deref();
            if matches!(zona, Some("mirador" | "salon")) {
                *vista = Vista::Acoplado;
                t.actual = 0.0;
                t.objetivo = 1.0;
                bitacora.anotar("Te asomas. Abajo, el Valle sigue corriendo.".into());
            } else {
                bitacora.anotar("Para acoplarte hay que estar en el mirador o en el salón.".into());
            }
        }
        Vista::Acoplado
            if teclado.just_pressed(KeyCode::KeyQ) || teclado.just_pressed(KeyCode::Escape) =>
        {
            *vista = Vista::Valle;
            t.objetivo = 0.0;
            t.actual = 0.0;
            bitacora.anotar("Vuelves. La cámara cae a plomo sobre el mapa.".into());
        }
        _ => {}
    }
}

fn caminar(
    teclado: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    vista: Res<Vista>,
    paneles: Res<Paneles>,
    mut juego: ResMut<Juego>,
    mut bitacora: ResMut<Bitacora>,
    mut dialogo: ResMut<Dialogo>,
    mut narrador: Query<&mut Transform, With<Narrador>>,
) {
    if *vista != Vista::Valle || paneles.balance.is_some() {
        return;
    }
    let Ok(mut tr) = narrador.single_mut() else {
        return;
    };
    let mut d = Vec2::ZERO;
    if teclado.any_pressed([KeyCode::KeyW, KeyCode::ArrowUp]) {
        d.y += 1.0;
    }
    if teclado.any_pressed([KeyCode::KeyS, KeyCode::ArrowDown]) {
        d.y -= 1.0;
    }
    if teclado.any_pressed([KeyCode::KeyA, KeyCode::ArrowLeft]) {
        d.x -= 1.0;
    }
    if teclado.any_pressed([KeyCode::KeyD, KeyCode::ArrowRight]) {
        d.x += 1.0;
    }
    let quieto = d == Vec2::ZERO;
    if !quieto {
        let paso = d.normalize() * VELOCIDAD_NARRADOR * time.delta_secs();
        tr.translation.x = (tr.translation.x + paso.x).clamp(-1150.0, 1150.0);
        tr.translation.y = (tr.translation.y + paso.y).clamp(-760.0, 880.0);
    }
    // Esperar también es actuar: el guion puede pedir quedarse quieto.
    let mundo = &mut juego.partida.mundo;
    mundo.quieto_segundos = if quieto {
        mundo.quieto_segundos + time.delta_secs()
    } else {
        0.0
    };

    let zona = zona_en(tr.translation.truncate()).map(|z| z.id);
    if zona != juego.partida.mundo.zona.as_deref() {
        let sucesos = juego.partida.mover_a(zona);
        contar(&juego.partida, sucesos, &mut bitacora, &mut dialogo, None);
    }
}

fn correr_el_reloj(
    time: Res<Time>,
    vista: Res<Vista>,
    t: Res<Transicion>,
    reloj: Res<Reloj>,
    mut juego: ResMut<Juego>,
    mut bitacora: ResMut<Bitacora>,
    mut dialogo: ResMut<Dialogo>,
    mut paneles: ResMut<Paneles>,
) {
    // El balance detiene el mundo hasta que el jugador lo lee.
    if reloj.en_pausa || paneles.balance.is_some() || juego.partida.terminada() {
        return;
    }
    let ritmo = MINUTOS_POR_SEGUNDO * 60.0;
    let por_segundo = match *vista {
        // Con un globo abierto el reloj se frena para dejar leer.
        Vista::Valle if !dialogo.cola.is_empty() => ritmo * FRENO_CON_DIALOGO,
        Vista::Valle => ritmo,
        // Acoplado, mirar cuesta: el Valle corre al menos al factor del círculo.
        Vista::Acoplado => ritmo.max(t.parametros().factor_acoplamiento),
    };
    let sucesos = juego.partida.avanzar(time.delta_secs_f64() * por_segundo);
    if juego.partida.terminada() {
        bitacora.anotar("Se acabaron las semanas de este círculo.".into());
    }
    contar(
        &juego.partida,
        sucesos,
        &mut bitacora,
        &mut dialogo,
        Some(&mut paneles),
    );
}

fn explorar(
    teclado: Res<ButtonInput<KeyCode>>,
    vista: Res<Vista>,
    mut juego: ResMut<Juego>,
    mut bitacora: ResMut<Bitacora>,
    mut dialogo: ResMut<Dialogo>,
    mut paneles: ResMut<Paneles>,
) {
    if *vista != Vista::Valle || paneles.balance.is_some() || !teclado.just_pressed(KeyCode::KeyE) {
        return;
    }
    let Some(id) = juego.partida.al_alcance().first().map(|s| s.to_string()) else {
        return;
    };
    let que = juego
        .partida
        .guion
        .descubrimientos
        .iter()
        .find(|d| d.id == id)
        .map(|d| d.que.clone())
        .unwrap_or_default();
    let sucesos = juego.partida.explorar(&id);
    dialogo.cola.push((String::new(), que));
    contar(
        &juego.partida,
        sucesos,
        &mut bitacora,
        &mut dialogo,
        Some(&mut paneles),
    );
}

/// Convierte sucesos en notas al margen y en diálogo ambiental.
fn contar(
    partida: &Partida,
    sucesos: Vec<Suceso>,
    bitacora: &mut Bitacora,
    dialogo: &mut Dialogo,
    paneles: Option<&mut Paneles>,
) {
    anotar_sucesos(partida, &sucesos, bitacora);
    encolar_dialogos(partida, &sucesos, dialogo);
    if let Some(paneles) = paneles {
        for s in sucesos {
            if let Suceso::SemanaCerrada(b) = s {
                paneles.balance = Some(b);
            }
        }
    }
}

fn nombre(quien: &str) -> String {
    let mut c = quien.chars();
    match c.next() {
        Some(p) => p.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

fn anotar_sucesos(partida: &Partida, sucesos: &[Suceso], bitacora: &mut Bitacora) {
    let evento = |id: &str| partida.guion.eventos.iter().find(|e| e.id == id);
    for s in sucesos {
        match s {
            Suceso::Aviso { evento: id } => {
                if let Some(e) = evento(id) {
                    let lugar = nombre_de_zona(&e.lugar);
                    let plazo = texto_plazo(e.ventana_min);
                    match &e.aviso {
                        Some(l) => bitacora.anotar(format!(
                            "{}: «{}» ({lugar}, {plazo})",
                            nombre(&l.quien),
                            l.texto
                        )),
                        None => bitacora.anotar(format!("Te esperan en {lugar} ({plazo}).")),
                    }
                }
            }
            Suceso::Atendido { evento: id, .. } => {
                if let Some(e) = evento(id) {
                    bitacora.anotar(format!("Llegaste a tiempo: {}.", nombre_de_zona(&e.lugar)));
                }
            }
            Suceso::Perdido { evento: id } => {
                if let Some(e) = evento(id) {
                    bitacora.anotar(format!("Pasó sin ti: {}.", nombre_de_zona(&e.lugar)));
                }
            }
            Suceso::FichaNueva { ficha } => {
                if let Some(f) = partida.guion.fichas.iter().find(|f| &f.id == ficha) {
                    bitacora.anotar(format!(
                        "Ficha para el cuaderno: «{}»",
                        recortar(&f.texto, 90)
                    ));
                }
            }
            Suceso::TiempoPasado { minutos } => {
                bitacora.anotar(format!(
                    "Te sentaste. Pasaron {}.",
                    texto_plazo(*minutos as u32)
                ));
            }
            Suceso::LlaveLista => {
                bitacora.anotar("Las piezas encajan: algo se puede abrir.".into());
            }
            Suceso::Escena { .. } | Suceso::Descubrimiento { .. } | Suceso::SemanaCerrada(_) => {}
        }
    }
}

fn encolar_dialogos(partida: &Partida, sucesos: &[Suceso], dialogo: &mut Dialogo) {
    for s in sucesos {
        let escena = match s {
            Suceso::Escena { escena } => Some(escena),
            Suceso::Atendido { escena, .. } => escena.as_ref(),
            _ => None,
        };
        let Some(e) = escena.and_then(|id| partida.guion.escenas.iter().find(|e| &e.id == id))
        else {
            continue;
        };
        for l in &e.lineas {
            if let Some(a) = &l.acotacion {
                dialogo.cola.push((String::new(), a.clone()));
            }
            dialogo.cola.push((nombre(&l.quien), l.texto.clone()));
        }
    }
}

fn pasar_dialogo(
    time: Res<Time>,
    teclado: Res<ButtonInput<KeyCode>>,
    mut dialogo: ResMut<Dialogo>,
) {
    if dialogo.cola.is_empty() {
        dialogo.restante = SEGUNDOS_POR_LINEA;
        return;
    }
    dialogo.restante -= time.delta_secs();
    if dialogo.restante <= 0.0 || teclado.just_pressed(KeyCode::Enter) {
        dialogo.cola.remove(0);
        dialogo.restante = SEGUNDOS_POR_LINEA;
    }
}

fn teclas_de_paneles(teclado: Res<ButtonInput<KeyCode>>, mut paneles: ResMut<Paneles>) {
    if paneles.balance.is_some() {
        if teclado.just_pressed(KeyCode::Enter) {
            paneles.balance = None;
        }
        return;
    }
    if teclado.just_pressed(KeyCode::Tab) {
        paneles.cuaderno = !paneles.cuaderno;
    }
}

fn seguir_al_narrador(
    narrador: Query<&Transform, (With<Narrador>, Without<CamaraValle>)>,
    mut camara: Query<&mut Transform, With<CamaraValle>>,
) {
    let (Ok(n), Ok(mut c)) = (narrador.single(), camara.single_mut()) else {
        return;
    };
    c.translation.x = n.translation.x;
    c.translation.y = n.translation.y;
}

fn correr_la_franja_de_luz(
    juego: Res<Juego>,
    mut franja: Query<&mut Transform, With<FranjaDeLuz>>,
) {
    let Ok(mut tr) = franja.single_mut() else {
        return;
    };
    // De oriente a poniente entre las 6 y las 20; de noche, fuera del mapa.
    let (h, m) = juego.partida.instante().hora;
    let hora = h as f32 + m as f32 / 60.0;
    let avance = ((hora - 6.0) / 14.0).clamp(-0.2, 1.2);
    tr.translation.x = 1500.0 - avance * 3000.0;
}

// --- interfaz --------------------------------------------------------------

#[derive(Component)]
struct TextoReloj;
#[derive(Component)]
struct TextoMargen;
#[derive(Component)]
struct TextoDialogo;
#[derive(Component)]
struct TextoAyuda;
#[derive(Component)]
struct PanelCentral;
/// Interfaz que solo se ve en el mapa.
#[derive(Component)]
struct SoloValle;
/// Interfaz que solo se ve acoplado (los rótulos del prototipo de cámara).
#[derive(Component)]
pub struct SoloAcoplado;

fn crear_interfaz(mut commands: Commands, assets: Res<AssetServer>) {
    let cursiva: Handle<Font> = assets.load("fuentes/LiberationSerif-Italic.ttf");
    let normal: Handle<Font> = assets.load("fuentes/LiberationSerif-Regular.ttf");
    let caja = |nodo: Node| {
        (
            Node {
                position_type: PositionType::Absolute,
                padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
                border_radius: BorderRadius::all(Val::Px(6.0)),
                ..nodo
            },
            BackgroundColor(FONDO),
            Text::new(""),
            TextColor(TINTA),
        )
    };
    let fuente = |f: &Handle<Font>, px: f32| TextFont {
        font: f.clone().into(),
        font_size: FontSize::Px(px),
        ..default()
    };

    commands.spawn((
        caja(Node {
            left: Val::Px(20.0),
            top: Val::Px(16.0),
            ..default()
        }),
        fuente(&normal, 18.0),
        TextoReloj,
        SoloValle,
    ));
    commands.spawn((
        caja(Node {
            right: Val::Px(20.0),
            top: Val::Px(16.0),
            width: Val::Px(360.0),
            ..default()
        }),
        fuente(&cursiva, 16.0),
        TextoMargen,
    ));
    commands.spawn((
        caja(Node {
            left: Val::Percent(18.0),
            right: Val::Percent(18.0),
            bottom: Val::Px(64.0),
            ..default()
        }),
        fuente(&normal, 21.0),
        TextoDialogo,
    ));
    commands.spawn((
        caja(Node {
            left: Val::Px(20.0),
            bottom: Val::Px(14.0),
            ..default()
        }),
        fuente(&cursiva, 16.0),
        TextoAyuda,
        SoloValle,
    ));
    commands.spawn((
        caja(Node {
            left: Val::Percent(22.0),
            right: Val::Percent(22.0),
            top: Val::Percent(12.0),
            ..default()
        }),
        fuente(&normal, 18.0),
        PanelCentral,
    ));
}

fn texto_plazo(minutos: u32) -> String {
    match minutos {
        0..=89 => format!("{minutos} min"),
        90..=2879 => format!("{} h", (minutos as f32 / 60.0).round() as u32),
        _ => format!("{} días", (minutos as f32 / 1440.0).round() as u32),
    }
}

fn recortar(texto: &str, max: usize) -> String {
    if texto.chars().count() <= max {
        texto.to_owned()
    } else {
        texto.chars().take(max).collect::<String>() + "…"
    }
}

fn nombre_dia(d: Dia) -> &'static str {
    match d {
        Dia::Lunes => "lunes",
        Dia::Martes => "martes",
        Dia::Miercoles => "miércoles",
        Dia::Jueves => "jueves",
        Dia::Viernes => "viernes",
        Dia::Sabado => "sábado",
        Dia::Domingo => "domingo",
    }
}

fn texto_balance(b: &Balance, partida: &Partida) -> String {
    let lugar = |id: &String| {
        partida
            .guion
            .eventos
            .iter()
            .find(|e| &e.id == id)
            .map(|e| nombre_de_zona(&e.lugar).to_owned())
            .unwrap_or_else(|| id.clone())
    };
    let lista = |v: &[String]| {
        if v.is_empty() {
            "nada".to_owned()
        } else {
            v.iter().map(lugar).collect::<Vec<_>>().join(", ")
        }
    };
    let mut t = format!("Se cierra la semana {}\n\n", b.semana + 1);
    t += &format!("Llegaste a: {}\n", lista(&b.atendidos));
    t += &format!("Pasó sin ti: {}\n", lista(&b.perdidos));
    for n in &b.notas {
        if !n.texto.is_empty() {
            t += &format!(
                "   {} {:02}:{:02} · «{}»\n",
                nombre_dia(n.cuando.dia),
                n.cuando.hora.0,
                n.cuando.hora.1,
                recortar(&n.texto, 70)
            );
        }
    }
    t += &format!("Fichas nuevas: {}\n", b.fichas_nuevas.len());
    if !b.cambios.is_empty() {
        let c: Vec<String> = b
            .cambios
            .iter()
            .map(|(k, v)| format!("{} {v:+}", k.replace('_', " ")))
            .collect();
        t += &format!("Lo que cambió: {}\n", c.join(", "));
    }
    if !b.vinculos.is_empty() {
        let c: Vec<String> = b
            .vinculos
            .iter()
            .map(|(k, v)| format!("{} {v:+}", nombre(k)))
            .collect();
        t += &format!("Vínculos: {}\n", c.join(", "));
    }
    if !b.promesas_pendientes.is_empty() {
        t += &format!("Promesas sin cumplir: {}\n", b.promesas_pendientes.len());
    }
    t + "\nEnter para seguir"
}

fn pintar_interfaz(
    juego: Res<Juego>,
    bitacora: Res<Bitacora>,
    dialogo: Res<Dialogo>,
    paneles: Res<Paneles>,
    vista: Res<Vista>,
    mut textos: ParamSet<(
        Query<&mut Text, With<TextoReloj>>,
        Query<&mut Text, With<TextoMargen>>,
        Query<(&mut Text, &mut Node), With<TextoDialogo>>,
        Query<&mut Text, With<TextoAyuda>>,
        Query<(&mut Text, &mut Node), With<PanelCentral>>,
    )>,
) {
    let p = &juego.partida;
    let i = p.instante();
    if let Ok(mut t) = textos.p0().single_mut() {
        let zona = p
            .mundo
            .zona
            .as_deref()
            .map(nombre_de_zona)
            .unwrap_or("En el camino");
        let nudos = p.mundo.claves.get("nudos_ari").copied().unwrap_or(0);
        let mut s = format!(
            "Semana {} de {} · {} {:02}:{:02}\n{zona}\nNudos del cordel de Ari: {nudos}",
            i.semana + 1,
            p.guion.semanas,
            nombre_dia(i.dia),
            i.hora.0,
            i.hora.1,
        );
        for (e, quedan) in p.eventos_abiertos() {
            s += &format!(
                "\n→ {} ({})",
                nombre_de_zona(&e.lugar),
                texto_plazo(quedan as u32)
            );
        }
        t.0 = s;
    }
    if let Ok(mut t) = textos.p1().single_mut() {
        let notas: Vec<&str> = bitacora.0.iter().take(6).map(String::as_str).collect();
        t.0 = if notas.is_empty() {
            "Notas al margen".into()
        } else {
            notas.join("\n\n")
        };
    }
    if let Ok((mut t, mut nodo)) = textos.p2().single_mut() {
        match dialogo.cola.first() {
            Some((quien, texto)) => {
                nodo.display = Display::Flex;
                t.0 = if quien.is_empty() {
                    texto.clone()
                } else {
                    format!("{quien}: {texto}")
                };
            }
            None => nodo.display = Display::None,
        }
    }
    if let Ok(mut t) = textos.p3().single_mut() {
        let mut s = String::from(
            "WASD o flechas  caminar     Tab  cuaderno     Q  acoplarse (mirador o salón)",
        );
        if let Some(d) = p
            .al_alcance()
            .first()
            .and_then(|id| p.guion.descubrimientos.iter().find(|d| d.id == *id))
        {
            s = format!("E  {}\n{s}", recortar(&d.que, 80));
        }
        t.0 = s;
    }
    if let Ok((mut t, mut nodo)) = textos.p4().single_mut() {
        if let Some(b) = &paneles.balance {
            nodo.display = Display::Flex;
            t.0 = texto_balance(b, p);
        } else if paneles.cuaderno && *vista == Vista::Valle {
            nodo.display = Display::Flex;
            let mut s = format!("El cuaderno · {} fichas\n", p.mundo.fichas.len());
            for f in p
                .guion
                .fichas
                .iter()
                .filter(|f| p.mundo.fichas.contains(&f.id))
            {
                s += &format!("\n· {} — {}", recortar(&f.texto, 110), f.observador);
            }
            if p.mundo.fichas.is_empty() {
                s += "\nTodavía está en blanco. Las fichas llegan al explorar.";
            }
            t.0 = s;
        } else {
            nodo.display = Display::None;
        }
    }
}

fn mostrar_segun_vista(
    mut commands: Commands,
    vista: Res<Vista>,
    mut camara_valle: Query<
        (Entity, &mut Camera),
        (With<CamaraValle>, Without<crate::camara::CamaraNarrador>),
    >,
    mut camara_3d: Query<(Entity, &mut Camera), With<crate::camara::CamaraNarrador>>,
    mut solo_valle: Query<&mut Node, (With<SoloValle>, Without<SoloAcoplado>)>,
    mut solo_acoplado: Query<&mut Node, (With<SoloAcoplado>, Without<SoloValle>)>,
) {
    let en_valle = *vista == Vista::Valle;
    let (Ok((valle, mut c2)), Ok((sala, mut c3))) =
        (camara_valle.single_mut(), camara_3d.single_mut())
    else {
        return;
    };
    if c2.is_active != en_valle || c3.is_active == en_valle {
        c2.is_active = en_valle;
        c3.is_active = !en_valle;
        // La interfaz se dibuja sobre la cámara que esté activa.
        let (activa, otra) = if en_valle {
            (valle, sala)
        } else {
            (sala, valle)
        };
        commands.entity(activa).insert(IsDefaultUiCamera);
        commands.entity(otra).remove::<IsDefaultUiCamera>();
    }
    let mostrar = |si: bool| if si { Display::Flex } else { Display::None };
    for mut n in &mut solo_valle {
        n.display = mostrar(en_valle);
    }
    for mut n in &mut solo_acoplado {
        n.display = mostrar(!en_valle);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_guion_del_circulo_0_carga() {
        let g = guion::leer(GUION_CIRCULO_0).unwrap();
        assert_eq!(g.circulo, 0);
    }

    /// Toda zona que nombra el guion tiene que existir en el mapa, o el jugador
    /// no podría llegar nunca.
    #[test]
    fn el_mapa_tiene_todas_las_zonas_del_guion() {
        let g = guion::leer(GUION_CIRCULO_0).unwrap();
        let en_mapa = |z: &str| ZONAS.iter().any(|m| m.id == z);
        let libres = ["mapa", "cualquiera", "sala"];
        let mut faltan = Vec::new();
        for e in &g.escenas {
            if !libres.contains(&e.lugar.as_str()) && !en_mapa(&e.lugar) {
                faltan.push(e.lugar.clone());
            }
        }
        for e in &g.eventos {
            if !en_mapa(&e.lugar) {
                faltan.push(e.lugar.clone());
            }
        }
        for d in &g.descubrimientos {
            if !en_mapa(&d.zona) {
                faltan.push(d.zona.clone());
            }
        }
        faltan.sort();
        faltan.dedup();
        assert!(faltan.is_empty(), "zonas sin sitio en el mapa: {faltan:?}");
    }

    #[test]
    fn un_cuarto_gana_a_la_casa_que_lo_rodea() {
        // Justo en el borde entre la casa de Edda y su corredor.
        let z = zona_en(Vec2::new(-60.0, -500.0)).unwrap();
        assert_eq!(z.id, "casa_edda_corredor");
        assert!(zona_en(Vec2::new(-60.0, -170.0)).is_none());
        assert_eq!(zona_en(Vec2::ZERO).unwrap().id, "casa_narrador");
    }

    #[test]
    fn el_radio_de_interaccion_es_generoso() {
        // Un poco fuera del borde de la escuela todavía cuenta.
        let borde = 330.0 - 110.0;
        assert_eq!(
            zona_en(Vec2::new(borde - 20.0, 60.0)).unwrap().id,
            "escuela"
        );
        assert!(zona_en(Vec2::new(borde - 40.0, 60.0)).is_none());
    }
}
