//! Lo que se busca y lo que toca hacer ahora, siempre a la vista.
//!
//! Qué paso es lo decide `yssa_core::objetivo` a partir del guion, y las
//! palabras están en `assets/progresion/objetivos.ron`. Aquí se pone en
//! pantalla: la portada de cada círculo, el papel junto al reloj, la
//! cabecera del cuaderno y una hoja encarnada que señala el sitio. Si a lo
//! que toca le falta un día, se dice cuál y se puede dejar que llegue.

use std::sync::LazyLock;

use bevy::prelude::*;
use yssa_core::clima::minutos_de;
use yssa_core::mapa::Mapa;
use yssa_core::objetivo::{Objetivos, Paso, cuando};
use yssa_core::partida::Partida;

use crate::hojas::Hojas;
use crate::interfaz::{Letra, Movimiento, Pausa, Piezas};
use crate::valle::{
    CamaraValle, ColumnaDelSitio, Dialogo, Juego, MapaDelValle, Narrador, Paneles, SoloValle,
    Vista, a_mundo, a_px, nombre, recortar, rumbo_a,
};

const OBJETIVOS_RON: &str = include_str!("../../../assets/progresion/objetivos.ron");

/// La tecla con la que se deja que llegue el día de lo que toca.
pub(crate) const TECLA_DE_ESPERAR: KeyCode = KeyCode::KeyO;
/// Cada cuánto se vuelve a mirar qué toca, en segundos.
const CADA: f32 = 0.25;
/// Cuántas letras de una ficha se citan para reconocerla.
const CITA: usize = 44;
/// Si falta menos que esto, en minutos, no hay «mientras tanto».
const UN_RATO: u64 = 12 * 60;

static OBJETIVOS: LazyLock<Objetivos> =
    LazyLock::new(|| Objetivos::leer(OBJETIVOS_RON).expect("objetivos.ron debe cargar"));

pub(crate) fn objetivos() -> &'static Objetivos {
    &OBJETIVOS
}

pub struct ObjetivoPlugin;

impl Plugin for ObjetivoPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Objetivo>()
            .add_systems(PostStartup, crear)
            .add_systems(
                Update,
                (plantear, mirar_que_toca, dejar_que_llegue, pintar, senalar).chain(),
            );
    }
}

/// El paso de ahora, ya en palabras.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Ahora {
    id: String,
    /// Qué hacer.
    pub(crate) que: String,
    /// Dónde, si es en algún sitio.
    donde: Option<String>,
    /// Cuándo, si todavía no toca.
    cuando: Option<String>,
    /// Los minutos que faltan para que toque.
    espera: u64,
    /// Hacia dónde se anda, en px, y cómo se llama.
    destino: Option<((f32, f32), String)>,
}

#[derive(Resource, Default)]
pub(crate) struct Objetivo {
    ahora: Option<Ahora>,
    /// Lo que se puede hacer mientras llega el día.
    mientras: Option<String>,
    /// Para no mirarlo en cada cuadro.
    falta: f32,
    circulo: Option<u8>,
}

/// El siguiente paso del círculo en que se está.
fn paso(p: &Partida) -> Option<Paso<'_>> {
    let paso = objetivos().siguiente(p, &|zona| crate::puertas::lo_que_abre(p, zona));
    match paso {
        Some(Paso::Releer(_)) | None if crate::regreso::es(p) => crate::regreso::hacia_el_final(p),
        // Lo que lleva horas, con la jornada ya hecha, espera a la siguiente.
        Some(Paso::Hacer {
            id,
            lugar,
            espera: 0,
        }) if se_trabaja(p, id) => Some(Paso::Hacer {
            id,
            lugar,
            espera: crate::agenda::agenda().hasta_poder_seguir(p, id),
        }),
        paso => paso,
    }
}

/// Si es trabajo por horas, de los que lleva la agenda.
fn se_trabaja(p: &Partida, id: &str) -> bool {
    crate::agenda::es_tarea(id) && crate::agenda::se_lleva(p)
}

fn cita(p: &Partida, ficha: &str) -> String {
    let texto = p
        .guion
        .fichas
        .iter()
        .find(|f| f.id == ficha)
        .map_or("", |f| f.texto.as_str());
    crate::valle::entre_comillas(&recortar(texto, CITA))
}

/// Qué hacer, sin decir dónde ni cuándo.
fn que_hacer(p: &Partida, paso: &Paso) -> String {
    // Dentro de la cápsula, lo que dice la cápsula: una sola voz.
    if let Some(ahora) = crate::capsula::ahora(p) {
        return ahora.to_owned();
    }
    match paso {
        Paso::Atar(ficha) => format!(
            "Abre el cuaderno (Tab) y une {} con otra ficha que hable de lo mismo",
            cita(p, ficha)
        ),
        Paso::Releer(r) if p.mundo.en_la_mano.as_deref() != Some(r.ficha.as_str()) => format!(
            "Abre el cuaderno (Tab) y lleva a la vista (L) la ficha {}",
            cita(p, &r.ficha)
        ),
        Paso::Releer(r) => match objetivos().dice(&r.id, 0) {
            Some(frase) => frase.to_owned(),
            None => format!("Enséñale la ficha que llevas a {}", nombre(&r.con)),
        },
        Paso::Hacer { id, espera, .. } => {
            let frase = objetivos()
                .dice(id, *espera)
                .unwrap_or("Ve y mira de cerca (E)");
            // Lo que lleva horas se hace desde la agenda.
            if crate::matriz::matriz().falta_aprender(p, id) {
                "Aprende antes las palabras que usan ellas: pide ejemplos, apunta y díselas"
                    .to_owned()
            } else if se_trabaja(p, id) && *espera == 0 {
                format!("{frase}. Lleva horas: hazlo desde la agenda (C)")
            } else if se_trabaja(p, id) {
                format!("Con sueño no se toca esto. Descansa, y luego: {frase}")
            } else {
                frase.to_owned()
            }
        }
    }
}

/// El sitio de un paso, si es alguno.
fn zona_del_paso<'a>(paso: &Paso<'a>) -> Option<&'a str> {
    match paso {
        Paso::Hacer { lugar, .. } => Some(*lugar),
        // Si no pide sitio, quien la lee espera donde suele estar.
        Paso::Releer(r) => r
            .cuando
            .zona_pedida()
            .or_else(|| crate::valle::donde_suele_estar(&r.con)),
        Paso::Atar(_) => None,
    }
    .filter(|z| !["cualquiera", "mapa"].contains(z))
}

/// Dónde se está, para decir hacia dónde se va.
struct Lugar<'a> {
    hojas: &'a Hojas,
    aqui: (f32, f32),
    /// Abajo, en una grieta o en las galerías.
    abajo: bool,
}

impl Lugar<'_> {
    /// El mapa de la hoja en que se está, que sabe cómo se llaman también
    /// los sitios de las otras.
    fn mapa(&self) -> &Mapa {
        &self.hojas.mapas()[self.hojas.actual()]
    }
}

/// En la cápsula, el aparato con el que se hace, si no basta con mirar.
fn aparato(p: &Partida, id: &str) -> Option<&'static str> {
    if crate::contemplar::es_de_la_cubierta(p, id) {
        Some("Por la cubierta: pulsa F")
    } else if crate::matriz::es_de_la_matriz(id) {
        Some("Con la matriz de luces: pulsa F")
    } else {
        None
    }
}

/// Dónde se hace, dicho desde donde se está.
fn donde(p: &Partida, l: &Lugar, zona: &str, ya: bool) -> Option<String> {
    if crate::hojas::encerrado(p) {
        return match (zona == "sala", l.hojas.mira_afuera()) {
            (true, false) => Some("Afuera: pulsa Q".to_owned()),
            (false, true) => Some("Dentro de la cápsula: pulsa Q".to_owned()),
            _ => None,
        };
    }
    if zona == "sala" {
        return Some("Mirando por una cámara (Q)".to_owned());
    }
    let sitio = l.mapa().nombre_de_zona(zona);
    if sitio == zona {
        return None;
    }
    if p.mundo.zona.as_deref() == Some(zona) {
        return Some("Aquí mismo".to_owned());
    }
    Some(if !ya {
        sitio.to_owned()
    } else if l.abajo {
        format!("Arriba: {sitio}")
    } else if l
        .hojas
        .en_esta_casa(p.mundo.zona.as_deref(), zona)
        .is_some()
    {
        format!("{sitio}, aquí dentro")
    } else if l.hojas.bajo_techo() {
        format!("Sal a la calle y ve a: {sitio}")
    } else {
        match l.hojas.camino_a(zona, p.guion.circulo) {
            Some((_, Some(por))) => format!("{sitio}, {por}"),
            Some((hasta, None)) => format!("{sitio}, {}", rumbo_a(l.aqui, hasta)),
            None => sitio.to_owned(),
        }
    })
}

fn describir(p: &Partida, l: &Lugar) -> Option<Ahora> {
    // La primera semana, antes que la historia, lo que se prometió.
    if let Some(toca) = crate::promesas::toca(p) {
        return Some(poner_sitio(
            p,
            l,
            toca.id,
            toca.que.to_owned(),
            Some(toca.zona),
            toca.espera,
        ));
    }
    let paso = paso(p)?;
    let id = match &paso {
        Paso::Hacer { id, .. } => (*id).to_owned(),
        Paso::Releer(r) => r.id.clone(),
        Paso::Atar(ficha) => format!("atar:{ficha}"),
    };
    let que = que_hacer(p, &paso);
    Some(poner_sitio(
        p,
        l,
        id,
        que,
        zona_del_paso(&paso),
        paso.espera(),
    ))
}

/// Lo que hay que hacer, con su sitio, su rumbo y su cuándo.
fn poner_sitio(
    p: &Partida,
    l: &Lugar,
    id: String,
    que: String,
    zona: Option<&str>,
    espera: u64,
) -> Ahora {
    let cuando = (espera > 0).then(|| {
        if objetivos().sin_fecha.contains(&id) {
            "Te enterarás cuando pase".to_owned()
        } else {
            en_mayuscula(&cuando(p.instante(), espera))
        }
    });
    let destino = zona
        .filter(|z| {
            espera == 0
                && !l.abajo
                && !crate::hojas::encerrado(p)
                && p.mundo.zona.as_deref() != Some(*z)
        })
        .and_then(|z| {
            let dentro = l.hojas.en_esta_casa(p.mundo.zona.as_deref(), z);
            let hasta = dentro.or_else(|| Some(l.hojas.camino_a(z, p.guion.circulo)?.0))?;
            Some((hasta, l.mapa().nombre_de_zona(z).to_owned()))
        });
    Ahora {
        que,
        donde: aparato(p, &id)
            .map(str::to_owned)
            .or_else(|| zona.and_then(|z| donde(p, l, z, espera == 0))),
        cuando,
        espera,
        destino,
        id,
    }
}

fn en_mayuscula(texto: &str) -> String {
    let mut letras = texto.chars();
    letras
        .next()
        .map(|c| c.to_uppercase().chain(letras).collect())
        .unwrap_or_default()
}

/// Lo que se lee arriba del todo en el cuaderno: para qué se está aquí y
/// cuánto falta.
pub(crate) fn cabecera(p: &Partida) -> String {
    let mut s = String::new();
    if let Some(m) = objetivos().meta(p.guion.circulo) {
        s += &format!("Tu meta: {}\n", m.meta);
    }
    if !crate::regreso::es(p) {
        let l = &p.guion.llave;
        let todas = l.fichas_valle.len() + l.fichas_sala.len();
        let seguras = todas - p.cabos_que_faltan().min(todas);
        s += &format!(
            "Pistas unidas para lograrla: {} de {}\n",
            en_letra(seguras),
            en_letra(todas)
        );
    }
    s
}

fn en_letra(n: usize) -> &'static str {
    ["ninguna", "una", "dos", "tres", "cuatro", "cinco"]
        .get(n)
        .copied()
        .unwrap_or("muchas")
}

/// La ficha con la que hay que hacer algo ahora en el cuaderno, si el paso
/// que toca se da en él.
pub(crate) fn ficha_que_toca(p: &Partida) -> Option<&str> {
    match paso(p)? {
        Paso::Atar(ficha) => Some(ficha),
        Paso::Releer(r) if p.mundo.en_la_mano.as_deref() != Some(r.ficha.as_str()) => {
            Some(&r.ficha)
        }
        _ => None,
    }
}

/// De quién es una ficha que encaja con esta y ya se tiene: la pista para
/// dar con ella sin decir cuál es.
fn quien_anoto_la_pareja(p: &Partida, ficha: &str) -> Option<String> {
    p.guion
        .fichas
        .iter()
        .find(|f| {
            f.id != ficha
                && p.mundo.fichas.contains(&f.id)
                && !p.mundo.estan_atadas(ficha, &f.id)
                && p.guion.se_pueden_atar(ficha, &f.id)
        })
        .map(|f| match f.anio {
            Some(anio) => format!("{}, año {anio}", f.observador),
            None => f.observador.clone(),
        })
}

/// Lo que se lee al abrir el cuaderno: qué hacer ahora, paso a paso, y si
/// se hace aquí o fuera. `cabo` es la ficha ya tomada.
pub(crate) fn en_el_cuaderno(p: &Partida, cabo: Option<&str>) -> String {
    if let Some(toca) = crate::promesas::toca(p) {
        let dia = if toca.espera > 0 {
            format!("\n{}.", en_mayuscula(&cuando(p.instante(), toca.espera)))
        } else {
            String::new()
        };
        return format!(
            "Qué hacer ahora\n{}.{dia}\nLos demás que quieren hablar contigo están en «Encargos».\n\n",
            toca.que
        );
    }
    let Some(paso) = paso(p) else {
        return String::new();
    };
    let pasos = match &paso {
        Paso::Atar(ficha) => {
            let pista = quien_anoto_la_pareja(p, ficha)
                .map(|q| format!("\nPista: la otra la firma «{q}»."))
                .unwrap_or_default();
            if cabo == Some(*ficha) {
                format!(
                    "Ya tienes la primera ficha. Ve con W S a otra que hable de lo mismo y pulsa Enter: quedarán unidas.{pista}"
                )
            } else if cabo.is_some() {
                format!(
                    "La ficha que has tomado no es la que toca. Suéltala (Enter sobre ella) y toma {}.",
                    cita(p, ficha)
                )
            } else {
                format!(
                    "Une dos fichas que hablen de lo mismo.\n1. Ponte en {} y pulsa Enter.\n2. Ve con W S a la otra y pulsa Enter.{pista}",
                    cita(p, ficha)
                )
            }
        }
        Paso::Releer(r) if p.mundo.en_la_mano.as_deref() != Some(r.ficha.as_str()) => format!(
            "Enséñale una ficha a {0}, que sabrá leerla.\n1. Ponte en {1} y pulsa L: la llevarás a la vista.\n2. Cierra el cuaderno (Tab) y ve con {0}.",
            nombre(&r.con),
            cita(p, &r.ficha)
        ),
        otro => {
            let dia = match otro {
                Paso::Hacer { id, espera, .. }
                    if *espera > 0 && !objetivos().sin_fecha.iter().any(|x| x == id) =>
                {
                    format!("\n{}.", en_mayuscula(&cuando(p.instante(), *espera)))
                }
                _ => String::new(),
            };
            format!(
                "{}.{dia}\nEsto se hace fuera: cierra el cuaderno (Tab).",
                que_hacer(p, otro)
            )
        }
    };
    format!("Qué hacer ahora\n{pasos}\n\n")
}

// --- el arranque -----------------------------------------------------------

fn clave_de_vista(circulo: u8) -> String {
    format!("meta_vista_{circulo}")
}

/// La portada de este círculo ya se leyó (o se está leyendo).
pub(crate) fn dar_por_vista(p: &mut Partida) {
    let clave = clave_de_vista(p.guion.circulo);
    p.mundo.claves.insert(clave, 1);
}

/// Al empezar un círculo, antes que nada, para qué se está en él. También
/// una vez al seguir una partida de antes de que esto existiera.
fn plantear(
    vista: Res<Vista>,
    pausa: Res<Pausa>,
    portada: Res<crate::portada::Portada>,
    perfil: Res<crate::grieta::Perfil>,
    mut juego: ResMut<Juego>,
    mut paneles: ResMut<Paneles>,
) {
    let p = &juego.partida;
    if *vista != Vista::Valle
        || pausa.abierta
        // Hasta que se entra al Valle no se sabe qué partida es.
        || portada.activa()
        || perfil.ocupado()
        || paneles.a_pantalla_limpia()
        || p.terminada()
        || p.abrio_el_siguiente()
        // La historia grande espera a que se conozca a su gente.
        || crate::promesas::antes_de_la_historia(p)
        || crate::circulos::final_alcanzado(&p.mundo).is_some()
        || p.mundo
            .claves
            .contains_key(&clave_de_vista(p.guion.circulo))
    {
        return;
    }
    let texto = crate::circulos::portada(&p.guion);
    dar_por_vista(&mut juego.partida);
    paneles.leer_a_pantalla_limpia(texto);
}

// --- qué toca --------------------------------------------------------------

fn mirar_que_toca(
    time: Res<Time<Real>>,
    juego: Res<Juego>,
    mapa: Res<MapaDelValle>,
    hojas: Res<Hojas>,
    perfil: Res<crate::grieta::Perfil>,
    narrador: Query<&Transform, With<Narrador>>,
    mut objetivo: ResMut<Objetivo>,
) {
    let p = &juego.partida;
    objetivo.falta -= time.delta_secs();
    if objetivo.falta > 0.0 && objetivo.circulo == Some(p.guion.circulo) {
        return;
    }
    objetivo.falta = CADA;
    objetivo.circulo = Some(p.guion.circulo);
    let aqui = narrador
        .single()
        .map(|t| a_px(&mapa.0, t.translation.truncate()))
        .unwrap_or_default();
    let lugar = Lugar {
        hojas: &hojas,
        aqui,
        abajo: perfil.activo,
    };
    let ahora = describir(p, &lugar);
    // Mientras no llega el día, lo que hay por explorar.
    objetivo.mientras = ahora
        .as_ref()
        .filter(|a| {
            a.espera > UN_RATO && hojas.en_el_valle() && !perfil.activo && !crate::regreso::es(p)
        })
        .map(
            |_| match crate::valle::texto_de_lo_de_abajo(p, &perfil, aqui) {
                Some(abajo) => format!("ver a los tuyos, o {abajo}"),
                None => "ver a los tuyos".to_owned(),
            },
        );
    if objetivo.ahora != ahora {
        publicar(p, ahora.as_ref());
        objetivo.ahora = ahora;
    }
}

/// Para quien prueba desde fuera: `window.yssa_objetivo`, en JSON.
fn publicar(p: &Partida, ahora: Option<&Ahora>) {
    let texto = |t: &str| format!("\"{}\"", t.replace('\\', "\\\\").replace('"', "\\\""));
    let quiza = |t: Option<&str>| t.map_or("null".to_owned(), texto);
    let vacio = Ahora::default();
    let a = ahora.unwrap_or(&vacio);
    let _estado = format!(
        r#"{{"circulo":{},"meta":{},"id":{},"que":{},"donde":{},"cuando":{},"espera":{},"destino":{}}}"#,
        p.guion.circulo,
        quiza(objetivos().meta(p.guion.circulo).map(|m| m.meta.as_str())),
        texto(&a.id),
        texto(&a.que),
        quiza(a.donde.as_deref()),
        quiza(a.cuando.as_deref()),
        a.espera,
        a.destino
            .as_ref()
            .map_or("null".to_owned(), |((x, y), _)| format!("[{x:.0},{y:.0}]")),
    );
    #[cfg(target_arch = "wasm32")]
    if let Some(w) = web_sys::window() {
        let _ = js_sys::Reflect::set(&w, &"yssa_objetivo".into(), &_estado.as_str().into());
    }
}

/// Si a lo que toca le falta un día, se puede dejar que llegue.
fn se_puede_esperar(p: &Partida, ahora: &Ahora) -> bool {
    ahora.espera > 0 && !crate::circulos::dentro_de_la_capsula(p) && !crate::hojas::encerrado(p)
}

fn dejar_que_llegue(
    pulsadas: Res<crate::teclas::Pulsadas>,
    vista: Res<Vista>,
    perfil: Res<crate::grieta::Perfil>,
    juego: Res<Juego>,
    dialogo: Res<Dialogo>,
    paneles: Res<Paneles>,
    objetivo: Res<Objetivo>,
    mut espera: ResMut<crate::esperar::Espera>,
) {
    if !pulsadas.una(TECLA_DE_ESPERAR)
        || *vista != Vista::Valle
        || perfil.activo
        || perfil.ocupado()
        || paneles.cuaderno
        || paneles.a_pantalla_limpia()
        || !dialogo.vacio()
    {
        return;
    }
    let p = &juego.partida;
    if let Some(ahora) = objetivo.ahora.as_ref().filter(|a| se_puede_esperar(p, a)) {
        espera.hasta_el_dia(
            minutos_de(p.instante()) + ahora.espera,
            p.eventos_abiertos().count(),
        );
    }
}

// --- el papel --------------------------------------------------------------

#[derive(Component)]
struct PapelDelObjetivo;

/// Los renglones del papel, de arriba abajo.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Renglon {
    Meta,
    Que,
    Donde,
    Mientras,
}

/// La hoja que señala el sitio, y su rótulo cuando queda fuera de la vista.
#[derive(Component)]
struct Senal;
#[derive(Component)]
struct RotuloDeSenal;
#[derive(Component)]
struct LetraDeSenal;

/// El redondel de papel de la señal, y la hoja que lleva dentro.
const LADO_DE_LA_SENAL: f32 = 54.0;
const LADO_DE_LA_HOJA: f32 = 84.0;

pub(crate) fn crear(
    mut commands: Commands,
    assets: Res<AssetServer>,
    piezas: Res<Piezas>,
    columna: Query<Entity, With<ColumnaDelSitio>>,
) {
    let Ok(columna) = columna.single() else {
        return;
    };
    let papel = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(2.0),
                max_width: Val::Px(360.0),
                padding: UiRect::axes(Val::Px(18.0), Val::Px(12.0)),
                ..default()
            },
            Visibility::Hidden,
            PapelDelObjetivo,
            SoloValle,
        ))
        .with_child(piezas.fondo(&assets, "rotulo_zona"))
        .with_children(|p| {
            for (renglon, letra, px) in [
                (Renglon::Meta, Letra::Cursiva, 15.0),
                (Renglon::Que, Letra::Mano, 24.0),
                (Renglon::Donde, Letra::Normal, 15.0),
                (Renglon::Mientras, Letra::Cursiva, 14.0),
            ] {
                let color = if letra == Letra::Mano {
                    piezas.mano()
                } else {
                    piezas.tinta()
                };
                p.spawn((
                    Text::new(""),
                    piezas.letra(&assets, letra, px),
                    TextColor(color),
                    renglon,
                ));
            }
        })
        .id();
    commands.entity(columna).add_child(papel);
    // La señal va por debajo de los papeles: nunca tapa lo que se lee.
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                left: Val::ZERO,
                top: Val::ZERO,
                width: Val::Px(ANCHO_DE_LA_SENAL),
                ..default()
            },
            GlobalZIndex(-1),
            Visibility::Hidden,
            Senal,
        ))
        .with_children(|s| {
            // Sobre papel: una hoja suelta se pierde entre las matas.
            s.spawn((
                Node {
                    width: Val::Px(LADO_DE_LA_SENAL),
                    height: Val::Px(LADO_DE_LA_SENAL),
                    border: UiRect::all(Val::Px(2.0)),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(Color::srgba(0.96, 0.80, 0.45, 0.95)),
                BorderColor::all(piezas.mano()),
            ))
            .with_child((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px((LADO_DE_LA_SENAL - LADO_DE_LA_HOJA) / 2.0 - 2.0),
                    top: Val::Px((LADO_DE_LA_SENAL - LADO_DE_LA_HOJA) / 2.0 + 4.0),
                    width: Val::Px(LADO_DE_LA_HOJA),
                    height: Val::Px(LADO_DE_LA_HOJA),
                    ..default()
                },
                ImageNode::new(piezas.imagen(&assets, "marcador_nota")),
            ));
            s.spawn((
                Node {
                    padding: UiRect::axes(Val::Px(12.0), Val::Px(4.0)),
                    ..default()
                },
                RotuloDeSenal,
            ))
            .with_child(piezas.fondo(&assets, "rotulo_zona"))
            .with_child((
                Text::new(""),
                TextLayout::justify(Justify::Center),
                piezas.letra(&assets, Letra::Mano, 19.0),
                TextColor(piezas.mano()),
                LetraDeSenal,
            ));
        });
}

fn renglon(r: Renglon, p: &Partida, o: &Objetivo) -> String {
    let ahora = o.ahora.as_ref();
    match r {
        Renglon::Meta if crate::promesas::antes_de_la_historia(p) => "Un día normal".into(),
        Renglon::Meta => objetivos()
            .meta(p.guion.circulo)
            .map(|m| format!("Tu meta: {}", m.meta))
            .unwrap_or_default(),
        Renglon::Que => ahora
            .map(|a| {
                if a.espera > 0 {
                    a.que.clone()
                } else {
                    format!("Ahora: {}", a.que)
                }
            })
            .unwrap_or_default(),
        Renglon::Donde => ahora
            .map(|a| {
                let partes: Vec<&str> = [a.cuando.as_deref(), a.donde.as_deref()]
                    .into_iter()
                    .flatten()
                    .collect();
                partes.join(" · ")
            })
            .unwrap_or_default(),
        Renglon::Mientras => {
            let espera = ahora
                .filter(|a| se_puede_esperar(p, a))
                .map(|_| "O  dejar que llegue".to_owned());
            [
                espera,
                o.mientras.as_ref().map(|m| format!("Mientras tanto: {m}")),
            ]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join("\n")
        }
    }
}

fn pintar(
    juego: Res<Juego>,
    paneles: Res<Paneles>,
    objetivo: Res<Objetivo>,
    perfil: Res<crate::grieta::Perfil>,
    mut papel: Query<&mut Visibility, With<PapelDelObjetivo>>,
    mut renglones: Query<(&mut Text, &mut Node, &Renglon)>,
) {
    let p = &juego.partida;
    if let Ok(mut v) = papel.single_mut() {
        v.set_if_neq(
            // Dentro de la cápsula, en primera persona, lo dice ella.
            if paneles.cuaderno || paneles.a_pantalla_limpia() || p.terminada() || perfil.en_capsula
            {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            },
        );
    }
    for (mut texto, mut nodo, r) in &mut renglones {
        let quiere = renglon(*r, p, &objetivo);
        let como = if quiere.is_empty() {
            Display::None
        } else {
            Display::Flex
        };
        if nodo.display != como {
            nodo.display = como;
        }
        if texto.0 != quiere {
            texto.0 = quiere;
        }
    }
}

// --- la señal --------------------------------------------------------------

const ANCHO_DE_LA_SENAL: f32 = 220.0;
/// Lo que se aparta del borde: a los lados, arriba y abajo.
const BORDES: (f32, f32, f32) = (70.0, 80.0, 100.0);
/// Lo que ocupan el reloj y sus papeles: ahí debajo no se vería.
const PAPELES: Vec2 = Vec2::new(540.0, 320.0);

/// Media anchura de lo que se lee al pie, en el centro, y hasta dónde sube.
const AVISOS: (f32, f32) = (340.0, 190.0);

/// Dónde se pone la señal, en px de la interfaz, y si el sitio queda fuera
/// de la vista. `sitio` es donde cae el sitio, `medio` desde donde se mira.
fn lugar_de_la_senal(sitio: Vec2, medio: Vec2, pantalla: Vec2) -> (Vec2, bool) {
    let (lado, arriba, abajo) = BORDES;
    let min = Vec2::new(lado, arriba);
    let max = (pantalla - Vec2::new(lado, abajo)).max(min + 1.0);
    let bajo_los_papeles = |p: Vec2| p.x < PAPELES.x && p.y < PAPELES.y;
    let dentro = sitio.cmpge(min).all() && sitio.cmple(max).all();
    if dentro && !bajo_los_papeles(sitio) {
        return (sitio, false);
    }
    let medio = medio.clamp(min, max);
    let hacia = sitio - medio;
    // Hasta dónde se llega por esa línea sin salirse.
    let tope = |d: f32, desde: f32, min: f32, max: f32| {
        if d > 0.0 {
            (max - desde) / d
        } else if d < 0.0 {
            (min - desde) / d
        } else {
            f32::INFINITY
        }
    };
    let k = tope(hacia.x, medio.x, min.x, max.x)
        .min(tope(hacia.y, medio.y, min.y, max.y))
        .clamp(0.0, 1.0);
    let mut p = medio + hacia * k;
    if bajo_los_papeles(p) {
        // Asoma por el borde de los papeles más cercano a su línea.
        if hacia.x.abs() > hacia.y.abs() {
            p.y = PAPELES.y;
        } else {
            p.x = PAPELES.x;
        }
    }
    let centro = pantalla.x / 2.0;
    if p.y > pantalla.y - AVISOS.1 && (p.x - centro).abs() < AVISOS.0 {
        // Al pie se leen los avisos: se pone a un lado.
        p.x = centro + AVISOS.0.copysign(hacia.x);
    }
    (p, true)
}

/// Lo que se corre un rótulo de `ancho` px centrado en `x` para que se lea
/// entero.
fn lo_que_se_corre(x: f32, ancho: f32, pantalla: f32) -> f32 {
    let medio = ancho / 2.0 + 12.0;
    x.min(pantalla - medio).max(medio) - x
}

#[allow(clippy::type_complexity)]
fn senalar(
    time: Res<Time>,
    movimiento: Res<Movimiento>,
    escala: Res<UiScale>,
    vista: Res<Vista>,
    (paneles, dialogo, hojas, mapa, objetivo): (
        Res<Paneles>,
        Res<Dialogo>,
        Res<Hojas>,
        Res<MapaDelValle>,
        Res<Objetivo>,
    ),
    perfil: Res<crate::grieta::Perfil>,
    ventana: Query<&Window>,
    camara: Query<(&Camera, &GlobalTransform), With<CamaraValle>>,
    narrador: Query<&GlobalTransform, With<Narrador>>,
    mut senal: Query<(&mut UiTransform, &mut Visibility), With<Senal>>,
    mut rotulo: Query<
        (&mut Node, &ComputedNode, &mut Visibility),
        (With<RotuloDeSenal>, Without<Senal>),
    >,
    mut letra: Query<&mut Text, With<LetraDeSenal>>,
) {
    let Ok((mut puesta, mut visible)) = senal.single_mut() else {
        return;
    };
    let destino = objetivo
        .ahora
        .as_ref()
        .and_then(|a| a.destino.as_ref())
        .filter(|_| {
            *vista == Vista::Valle
                && !perfil.en_capsula
                && !paneles.cuaderno
                && !paneles.a_pantalla_limpia()
                && dialogo.vacio()
                && !hojas.cambiando()
        });
    let (Some((sitio, nombre)), Ok(v), Ok((camara, donde)), Ok(yo)) = (
        destino,
        ventana.single(),
        camara.single(),
        narrador.single(),
    ) else {
        visible.set_if_neq(Visibility::Hidden);
        return;
    };
    let en_pantalla = |punto: Vec3| camara.world_to_viewport(donde, punto).ok();
    let sitio = a_mundo(&mapa.0, *sitio);
    let yo = yo.translation();
    let Some(medio) = en_pantalla(yo) else {
        visible.set_if_neq(Visibility::Hidden);
        return;
    };
    // Lo que queda detrás de una cámara inclinada no se proyecta: se
    // señala hacia dónde cae en el suelo.
    let cae = en_pantalla(sitio.extend(0.0)).unwrap_or_else(|| {
        let d = (sitio - yo.truncate()).normalize_or_zero();
        medio + Vec2::new(d.x, -d.y) * 4000.0
    });
    let pantalla = Vec2::new(v.width(), v.height()) / escala.0;
    let (p, fuera) = lugar_de_la_senal(cae / escala.0, medio / escala.0, pantalla);
    let late = if movimiento.reducido {
        0.0
    } else {
        (time.elapsed_secs() * 2.4).sin() * 5.0
    };
    // Encima del sitio, sin taparlo. Se corre ya colocada: mover su nodo
    // obligaría a medir toda la interfaz en cada cuadro.
    puesta.translation = Val2::px(
        p.x - ANCHO_DE_LA_SENAL / 2.0,
        p.y - LADO_DE_LA_SENAL - 8.0 + late,
    );
    visible.set_if_neq(Visibility::Inherited);
    if let Ok((mut nodo, medido, mut r)) = rotulo.single_mut() {
        let ancho = medido.size().x * medido.inverse_scale_factor();
        let corre = Val::Px(lo_que_se_corre(p.x, ancho, pantalla.x));
        if nodo.left != corre {
            nodo.left = corre;
        }
        r.set_if_neq(if fuera {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    if let Ok(mut t) = letra.single_mut()
        && t.0 != *nombre
    {
        t.0.clone_from(nombre);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::circulos::{guion_de, mundo_de_prueba};

    fn partida(circulo: u8) -> Partida {
        let mundo = mundo_de_prueba(circulo);
        Partida::nueva(guion_de(circulo, &mundo), mundo, 7)
    }

    fn describe(p: &Partida, hojas: &Hojas) -> Ahora {
        let mapa = &hojas.mapas()[hojas.actual()];
        let aqui = mapa.centro();
        describir(
            p,
            &Lugar {
                hojas,
                aqui,
                abajo: false,
            },
        )
        .expect("sin objetivo")
    }

    #[test]
    fn el_rotulo_de_la_senal_se_lee_entero_en_los_bordes() {
        for x in [70.0, 400.0, 1210.0] {
            for ancho in [60.0, 220.0] {
                let medio = x + lo_que_se_corre(x, ancho, 1280.0);
                assert!(medio - ancho / 2.0 >= 12.0 && medio + ancho / 2.0 <= 1268.0);
            }
        }
        // Donde cabe, debajo de su señal.
        assert_eq!(lo_que_se_corre(400.0, 220.0, 1280.0), 0.0);
    }

    #[test]
    fn la_hoja_del_circulo_espera_a_que_acabe_la_portada() {
        let mut portada = crate::portada::Portada::default();
        portada.empezar();
        let mut app = App::new();
        app.insert_resource(Vista::Valle)
            .init_resource::<Pausa>()
            .init_resource::<Paneles>()
            .insert_resource(portada)
            .insert_resource(crate::grieta::Perfil::nuevo())
            .insert_resource(crate::valle::juego_de_circulo(0))
            .add_systems(Update, plantear);
        app.world_mut()
            .resource_mut::<Juego>()
            .partida
            .mundo
            .claves
            .clear();
        app.update();
        assert!(!app.world().resource::<Paneles>().a_pantalla_limpia());
        // Ya dentro, la hoja es la de la partida que se eligió.
        app.insert_resource(crate::portada::Portada::default());
        app.update();
        let hoja = app.world_mut().resource_mut::<Paneles>().pasar_pagina();
        assert_eq!(
            hoja,
            Some(crate::circulos::portada(
                &app.world().resource::<Juego>().partida.guion
            ))
        );
    }

    #[test]
    fn al_empezar_cada_circulo_se_lee_la_meta_y_un_paso() {
        let hojas = Hojas::nuevas(crate::valle::cargar_mapa());
        for n in 0..=6 {
            let p = partida(n);
            let a = describe(&p, &hojas);
            assert!(!a.que.is_empty() && !a.que.contains('_'), "{n}: {a:?}");
            assert!(!a.que.starts_with("Ve y mira"), "{n}: {a:?}");
            assert!(
                a.donde.as_deref().is_none_or(|d| !d.contains('_')),
                "{n}: {a:?}"
            );
            let portada = crate::circulos::portada(&p.guion);
            assert!(portada.contains("Tu meta: "), "{portada}");
            assert!(cabecera(&p).contains("Tu meta: "));
        }
    }

    #[test]
    fn el_primer_paso_tiene_sitio_y_rumbo() {
        let hojas = Hojas::nuevas(crate::valle::cargar_mapa());
        let p = partida(0);
        let a = describe(&p, &hojas);
        assert!(a.destino.is_some(), "{a:?}");
        assert!(
            a.donde.as_deref().is_some_and(|d| d.contains(", ")),
            "{a:?}"
        );
        assert_eq!(a.cuando, None);
    }

    #[test]
    fn el_cuaderno_dice_paso_a_paso_que_hacer() {
        let mut p = partida(0);
        // Lo primero se hace fuera, y se dice.
        assert_eq!(ficha_que_toca(&p), None);
        let fuera = en_el_cuaderno(&p, None);
        assert!(fuera.contains("Esto se hace fuera"), "{fuera}");
        assert!(cabecera(&p).contains("ninguna de tres"));
        // Con dos fichas que encajan, se dice cuál tomar y de quién es la otra.
        for f in ["llegan_con_la_luz", "ciento_trece"] {
            p.mundo.fichas.insert(f.into());
        }
        let toca = ficha_que_toca(&p).expect("toca atar").to_owned();
        let antes = en_el_cuaderno(&p, None);
        assert!(antes.contains("1.") && antes.contains("2.") && antes.contains("Pista:"));
        assert!(en_el_cuaderno(&p, Some(&toca)).contains("Ya tienes la primera"));
        assert!(en_el_cuaderno(&p, Some("luz_437")).contains("Suéltala"));
    }

    #[test]
    fn con_la_ficha_a_lapiz_se_dice_como_llevarla() {
        let mut p = partida(0);
        let r = p.guion.relecturas[0].clone();
        let paso = Paso::Releer(&r);
        let antes = que_hacer(&p, &paso);
        assert!(antes.contains("(L)") && antes.contains("(Tab)"), "{antes}");
        p.mundo.en_la_mano = Some(r.ficha.clone());
        assert_ne!(que_hacer(&p, &paso), antes);
    }

    #[test]
    fn a_quien_relee_se_le_encuentra_donde_se_dice() {
        // Con la ficha en la mano, esa persona está en el sitio que se lee
        // en el objetivo, también a primera hora de la mañana.
        let hojas = Hojas::nuevas(crate::valle::cargar_mapa());
        let mapa = &hojas.mapas()[crate::hojas::VALLE];
        for (circulo, id) in [
            (0, "rel_algo_muy_largo"),
            (1, "rel_la_hora_de_quien"),
            (2, "rel_una_lampara_de_mas"),
        ] {
            let mut p = partida(circulo);
            let r = p
                .guion
                .relecturas
                .iter()
                .find(|r| r.id == id)
                .unwrap()
                .clone();
            let zona = zona_del_paso(&Paso::Releer(&r)).expect("sin sitio");
            p.mundo.fichas.insert(r.ficha.clone());
            p.llevar(Some(&r.ficha));
            let lejos = mapa.centro();
            for _ in 0..4 {
                let escena = crate::valle::elenco_en_escena(&p, mapa, &[], lejos);
                let (_, (x, y)) = escena.iter().find(|(q, _)| *q == r.con).expect("no está");
                let (_, (cx, cy)) = hojas.sitio_de(zona).unwrap();
                assert!((x - cx).hypot(y - cy) < crate::valle::CERCA_PX, "{id}");
                p.avanzar(5.0 * 3600.0);
            }
        }
    }

    #[test]
    fn lo_que_tiene_dia_lo_dice_y_no_se_senala() {
        let hojas = Hojas::nuevas(crate::valle::cargar_mapa());
        let mut p = partida(1);
        for h in ["ev_alarma", "ocho_por_ciento"] {
            p.mundo.hechos.insert(h.into());
        }
        for f in ["ocho_por_ciento", "la_mano_que_seca"] {
            p.mundo.fichas.insert(f.into());
            p.mundo.ataduras.insert((f.into(), "otra".into()));
        }
        let a = describe(&p, &hojas);
        assert_eq!(a.id, "tala_gesto");
        assert!(a.cuando.as_deref().is_some_and(|c| c.contains("semanas")));
        assert_eq!(a.donde.as_deref(), Some("Borde poniente"));
        assert_eq!(a.destino, None);
        assert!(se_puede_esperar(&p, &a));
    }

    #[test]
    fn con_la_jornada_hecha_se_manda_a_descansar() {
        let hojas = Hojas::nuevas(crate::valle::cargar_mapa());
        let mut p = partida(2);
        let a = describe(&p, &hojas);
        assert!(a.que.contains("(C)") && a.cuando.is_none(), "{a:?}");
        p.avanzar(15.0 * 3600.0);
        let a = describe(&p, &hojas);
        assert!(a.que.contains("Descansa"), "{a:?}");
        assert!(
            a.cuando.as_deref().is_some_and(|c| c.starts_with("Mañana")),
            "{a:?}"
        );
        assert!(a.destino.is_none() && se_puede_esperar(&p, &a));
    }

    #[test]
    fn la_senal_no_se_sale_ni_se_mete_bajo_los_papeles() {
        let pantalla = Vec2::new(1280.0, 720.0);
        let medio = pantalla / 2.0;
        // A la vista, encima del sitio.
        let (p, fuera) = lugar_de_la_senal(Vec2::new(900.0, 300.0), medio, pantalla);
        assert_eq!((p, fuera), (Vec2::new(900.0, 300.0), false));
        for grados in (0..360).step_by(5) {
            let a = (grados as f32).to_radians();
            let lejos = medio + Vec2::new(a.cos(), a.sin()) * 5000.0;
            let (p, fuera) = lugar_de_la_senal(lejos, medio, pantalla);
            assert!(fuera);
            assert!(p.x >= BORDES.0 - 1.0 && p.x <= pantalla.x - BORDES.0 + 1.0);
            assert!(p.y >= BORDES.1 - 1.0 && p.y <= pantalla.y - BORDES.2 + 1.0);
            assert!(!(p.x < PAPELES.x && p.y < PAPELES.y), "{grados}: {p}");
        }
    }

    #[test]
    fn la_portada_sale_una_vez_por_circulo() {
        let mut p = partida(2);
        assert!(!p.mundo.claves.contains_key(&clave_de_vista(2)));
        dar_por_vista(&mut p);
        assert!(p.mundo.claves.contains_key(&clave_de_vista(2)));
        assert!(!p.mundo.claves.contains_key(&clave_de_vista(3)));
    }
}
