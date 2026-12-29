//! El Valle en 2D cenital: el narrador camina por el mapa mientras el reloj corre.
//!
//! Es un juego de exploración: no hay menús de respuesta. Lo que ocurre depende
//! de dónde está el narrador y a qué hora. Los avisos llegan al margen, las
//! escenas pasan a su alrededor y, al cerrar la semana, el balance cuenta lo
//! que ocurrió sin él.

use bevy::image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor};
use bevy::math::Affine2;
use bevy::prelude::*;
#[cfg(test)]
use yssa_core::guion::Mundo;
use yssa_core::guion::{self, Dia};
use yssa_core::mapa::{self, Mapa};
use yssa_core::partida::{Balance, Partida, Suceso};
use yssa_core::progresion::{self, Camara, Progresion};
use yssa_core::relieve::alza_en;

use crate::auditorio::{MESA_CENTRO, MESA_TAMANO};
use crate::camara::{Altura, POSICION_MAXIMA, Transicion};
use crate::reloj::Reloj;
use crate::sonido::Efecto;

pub struct VallePlugin;

/// Cuando los papeles de la interfaz ya dicen lo de este cuadro.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct InterfazEscrita;

impl Plugin for VallePlugin {
    fn build(&self, app: &mut App) {
        // Quien prueba puede pedir un círculo (`?circulo=<n>`): llega a él
        // con lo puesto, sin el cuaderno de los anteriores.
        let mundo = crate::circulos::mundo_de_prueba(
            parametro("circulo")
                .and_then(|c| c.parse().ok())
                .unwrap_or(0),
        );
        let guion = crate::circulos::guion_de(mundo.circulo_abierto, &mundo);
        // El círculo empieza un lunes a las siete, en casa.
        let mut partida = Partida::nueva(guion, mundo, 7);
        // Quien prueba puede pedir otro día: lo de antes pasa sin él.
        partida.avanzar(segundos_hasta_el_dia(
            parametro("dia").as_deref(),
            parametro("hora").as_deref(),
        ));
        // Y llevar ya algo encima (`?llevo=fruto:3,cordel:2`), para probar
        // encargos y trueques sin tener que juntarlo antes.
        // Con `!` delante es una clave tal cual (`!e_pabilo_para_orla:1`, un
        // encargo ya pedido), para probar estados que cuesta montar a mano.
        for (materia, cuanto) in materias_pedidas(parametro("llevo").as_deref()) {
            let clave = match materia.strip_prefix('!') {
                Some(clave) => clave.to_owned(),
                None => format!("m_{materia}"),
            };
            partida.mundo.claves.insert(clave, cuanto);
        }
        // O dar por ocurridos hechos del guion (`?hechos=un_nudo_nuevo`), para
        // empezar en mitad de un círculo.
        for hecho in parametro("hechos").iter().flat_map(|h| h.split(',')) {
            partida.mundo.hechos.insert(hecho.trim().to_owned());
        }
        // `?fichas=una-otra,…`: fichas ya ganadas y atadas de dos en dos.
        for par in parametro("fichas").iter().flat_map(|f| f.split(',')) {
            if let Some((a, b)) = par.split_once('-') {
                partida.mundo.fichas.extend([a.to_owned(), b.to_owned()]);
                partida.mundo.ataduras.insert((a.to_owned(), b.to_owned()));
            }
        }
        crate::promesas::amanecer(&mut partida);
        app.insert_resource(Juego { partida })
            .insert_resource(MapaDelValle(cargar_mapa()))
            .insert_resource(ProgresionDelValle(
                progresion::leer(PROGRESION_RON).expect("assets/progresion/valle.ron debe cargar"),
            ))
            .init_resource::<Vista>()
            .init_resource::<Depurar>()
            .init_resource::<Mirada>()
            .init_resource::<Bitacora>()
            .insert_resource(Cercania(CERCANIA_DE_PASEO))
            .init_resource::<Dialogo>()
            .init_resource::<Paneles>()
            .add_systems(
                Startup,
                (crear_mapa, crear_interfaz, poner_gente_de_relleno),
            )
            .init_resource::<AyudaALaVista>()
            .add_systems(Update, avisar_de_que_esta_listo)
            .add_systems(
                Update,
                (
                    mover_el_reloj,
                    montar_la_ayuda,
                    recoger_la_ayuda,
                    ajustar_la_interfaz,
                    aviso_junto_al_narrador,
                ),
            )
            .add_systems(
                Update,
                (
                    cambiar_de_vista,
                    crate::camara::mover_altura,
                    caminar,
                    animar_narrador,
                    acercarse_a_la_gente,
                    envejecer_las_notas,
                    correr_el_reloj,
                    (explorar, hacer_lo_de_cada_dia).chain(),
                    (
                        crate::vecindario::hacer_vida,
                        crate::vecindario::traer_las_hojas,
                        crate::vecindario::dibujar_a_la_gente,
                    )
                        .chain(),
                    recompensa_de_mirar,
                    pasar_dialogo,
                    teclas_de_paneles,
                    seguir_al_narrador,
                    correr_la_franja_de_luz,
                    asomar_bajo_las_copas,
                    desvanecer_al_subir,
                    disolver_la_llanura,
                    pintar_interfaz.in_set(InterfazEscrita),
                    mostrar_segun_vista.after(crate::promesas::VisitaPintada),
                    publicar_estado,
                )
                    .chain()
                    .before(crate::camara::teclas),
            );
    }
}

/// El guion y el mapa van dentro del ejecutable para que la versión web no
/// dependa de leer archivos. Las capas pintadas sí se cargan como imágenes.
#[cfg(test)]
const GUION_CIRCULO_0: &str = include_str!("../../../assets/guion/circulo_0.ron");
const ZONAS_RON: &str = include_str!("../../../assets/mapas/valle_c0/zonas.ron");
/// El Valle por regiones: puertas, claves y cámaras (provisional hasta que
/// el motor lea assets/progresion/valle.ron del guion).
pub(crate) const PROGRESION_RON: &str = include_str!("../../../assets/progresion/valle.ron");
const RINCONES_RON: &str = include_str!("../../../assets/mapas/valle_c0/rincones.ron");
/// Rejilla de zonas y colisión que genera tools/mapa_a_juego.py.
const REJILLA: &[u8] = include_bytes!("../../../assets/mapas/valle_c0/rejilla.bin");
const CELDA_PX: u32 = 8;

/// Minutos del Valle que pasan por cada segundo de juego en el mapa.
const MINUTOS_POR_SEGUNDO: f64 = 4.0;
/// Con un globo de diálogo abierto el reloj se frena para dejar leer.
const FRENO_CON_DIALOGO: f64 = 0.15;
/// En px del mapa por segundo.
const VELOCIDAD_NARRADOR: f32 = 230.0;
const SEGUNDOS_POR_LINEA: f32 = 4.5;
/// Lo más que puede durar un paso del narrador, por lento que vaya el render.
const PASO_MAXIMO_S: f32 = 0.5;

pub(crate) const PAPEL_MAPA: Color = Color::srgb(0.96, 0.94, 0.90);

#[cfg(test)]
pub(crate) fn guion_del_circulo() -> guion::Guion {
    guion::leer(GUION_CIRCULO_0).expect("assets/guion/circulo_0.ron debe cargar")
}

#[cfg(test)]
pub(crate) fn juego_de_prueba() -> Juego {
    Juego {
        partida: Partida::nueva(guion::leer(GUION_CIRCULO_0).unwrap(), Mundo::default(), 7),
    }
}

/// Lo mismo, llegando de nuevas a otro círculo.
#[cfg(test)]
pub(crate) fn juego_de_circulo(circulo: u8) -> Juego {
    let mundo = crate::circulos::mundo_de_prueba(circulo);
    let guion = crate::circulos::guion_de(mundo.circulo_abierto, &mundo);
    Juego {
        partida: Partida::nueva(guion, mundo, 7),
    }
}

pub(crate) fn cargar_mapa() -> Mapa {
    let datos = mapa::leer_zonas(ZONAS_RON).expect("zonas.ron debe cargar");
    let rincones = mapa::leer_rincones(RINCONES_RON).expect("rincones.ron debe cargar");
    Mapa::nuevo(datos, rincones, CELDA_PX, REJILLA.to_vec()).expect("rejilla.bin debe encajar")
}

#[derive(Resource)]
pub struct MapaDelValle(pub Mapa);

/// Las regiones del Valle, lo que abre cada puerta y dónde están las
/// cámaras: solo desde una cámara se pasa al círculo de los árboles.
#[derive(Resource)]
pub struct ProgresionDelValle(pub Progresion);

/// La cámara que hay en la zona donde está el narrador, si hay alguna.
fn camara_aqui<'a>(progresion: &'a Progresion, zona: Option<&str>) -> Option<&'a Camara> {
    progresion.camara_en(zona?)
}

/// ¿Sabe ya el narrador mirar por esta cámara? Lo dice su `se_gana`.
pub(crate) fn camara_abierta(camara: &Camara, partida: &Partida) -> bool {
    camara
        .se_gana
        .se_cumple(&partida.mundo, &partida.guion.llave)
}

/// Modo de pruebas (F1): deja saltar de círculo con las teclas y muestra los
/// números de la cámara. Un jugador nunca lo ve.
#[derive(Resource, Default)]
pub struct Depurar(pub bool);

/// ¿Se puede entrar al modo de pruebas? En el escritorio, siempre. En la web
/// solo con `?depurar=1` en la dirección, para que nadie vea los rostros en
/// la primera semana por tocar F1 sin querer. En la demo, nunca.
fn pruebas_permitidas() -> bool {
    !crate::demo::es()
        && (cfg!(not(target_arch = "wasm32")) || parametro("depurar").as_deref() == Some("1"))
}

/// Un parámetro de arranque: `?nombre=valor` en la web, `YSSA_NOMBRE` en
/// escritorio. Sirven a quien prueba: `inicio` (zona), `dia` (día del
/// círculo, desde 1) y `depurar`.
pub fn parametro(nombre: &str) -> Option<String> {
    if !crate::demo::se_atiende(nombre, crate::demo::es()) {
        return None;
    }
    #[cfg(target_arch = "wasm32")]
    {
        let ventana = web_sys::window()?;
        let buscar = |consulta: &str| {
            consulta
                .trim_start_matches('?')
                .split('&')
                .find_map(|par| par.strip_prefix(nombre)?.strip_prefix('='))
                .map(str::to_owned)
        };
        // Donde la dirección no llega a la página (el juego incrustado), la
        // página puede dejar los parámetros en `window.yssa_parametros`.
        buscar(&ventana.location().search().ok()?).or_else(|| {
            js_sys::Reflect::get(&ventana, &"yssa_parametros".into())
                .ok()?
                .as_string()
                .and_then(|p| buscar(&p))
        })
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::env::var(format!("YSSA_{}", nombre.to_uppercase())).ok()
    }
}

/// Segundos del Valle que hay que dejar correr para empezar el día pedido
/// (1 es el lunes de la semana 1) a las siete de la mañana, o a la hora
/// pedida de ese día (de las 7 a las 23).
fn segundos_hasta_el_dia(pedido: Option<&str>, hora: Option<&str>) -> f64 {
    let dia = pedido.and_then(|d| d.parse::<u32>().ok()).unwrap_or(1);
    let hora = hora.and_then(|h| h.parse::<f64>().ok()).unwrap_or(7.0);
    (dia.clamp(1, 400) - 1) as f64 * 86_400.0 + (hora.clamp(7.0, 23.9) - 7.0) * 3600.0
}

/// Lo que ve quien prueba desde fuera: en la web, `window.yssa_estado`
/// (JSON con posición en px del mapa, zona, semana, día, hora, fichas y
/// círculo abierto).
fn texto_estado(p: &Partida, (x, y): (f32, f32), vista: Vista) -> String {
    let i = p.instante_visible();
    let pares = |m: &std::collections::HashMap<String, i32>| {
        let mut v: Vec<_> = m.iter().collect();
        v.sort();
        v.iter()
            .map(|(k, n)| format!(r#""{k}":{n}"#))
            .collect::<Vec<_>>()
            .join(",")
    };
    format!(
        r#"{{"x":{:.0},"y":{:.0},"zona":"{}","semana":{},"dia":"{}","hora":"{:02}:{:02}","fichas":{},"faltan":{},"circulo_abierto":{},"vista":"{:?}","vinculos":{{{}}},"claves":{{{}}}}}"#,
        x,
        y,
        p.mundo.zona.as_deref().unwrap_or(""),
        i.semana + 1,
        nombre_dia(i.dia),
        i.hora.0,
        i.hora.1,
        p.mundo.fichas.len(),
        p.cabos_que_faltan(),
        p.mundo.circulo_abierto,
        vista,
        pares(&p.mundo.vinculos),
        pares(&p.mundo.claves),
    )
}

/// Añade al estado lo que piden las pruebas del replanteo: la región, su
/// vista, lo que el narrador lleva y, si está abajo, dónde pisa de perfil.
fn con_el_mundo(
    estado: String,
    p: &Partida,
    progresion: &Progresion,
    de_perfil: Option<(f32, f32)>,
    camara: Option<String>,
) -> String {
    let region = p
        .mundo
        .zona
        .as_deref()
        .and_then(|z| progresion.region_de_zona(z));
    let lleva = p
        .mundo
        .habilidades
        .iter()
        .map(|h| format!(r#""{h}""#))
        .collect::<Vec<_>>()
        .join(",");
    let perfil = match de_perfil {
        Some((x, y)) => format!(r#"{{"x":{x:.0},"y":{y:.0}}}"#),
        None => "null".into(),
    };
    format!(
        r#"{},"region":"{}","vista_region":"{:?}","habilidades":[{}],"perfil":{},"camara":{}}}"#,
        estado.strip_suffix('}').unwrap_or(&estado),
        region.map_or("", |r| r.id.as_str()),
        region.map_or(progresion::Vista::Cenital, |r| r.vista),
        lleva,
        perfil,
        camara.as_deref().unwrap_or("null"),
    )
}

/// Le dice a la página que ya puede quitar el papel de la carga: el mapa y
/// la letra están puestos (o se sabe que no van a llegar).
fn avisar_de_que_esta_listo(
    assets: Res<AssetServer>,
    piezas: Res<crate::interfaz::Piezas>,
    mut portada: ResMut<crate::portada::Portada>,
    mut esperando: Local<Option<Vec<UntypedHandle>>>,
    mut hecho: Local<bool>,
) {
    if *hecho {
        return;
    }
    let esperando = esperando.get_or_insert_with(|| {
        let mut v: Vec<UntypedHandle> = ["fondo_borde", "luz", "copas"]
            .iter()
            .chain(&crate::relieve::IMAGENES)
            .map(|a| {
                assets
                    .load::<Image>(format!("mapas/valle_c0/{a}.png"))
                    .untyped()
            })
            .collect();
        v.push(piezas.imagen(&assets, "panel_pausa").untyped());
        if portada.activa() {
            v.extend(crate::portada::imagenes(&assets).map(Handle::untyped));
        }
        v
    });
    let pendiente = esperando.iter().any(|h| {
        let estado = assets.load_state(h.id());
        !estado.is_loaded() && !estado.is_failed()
    });
    if pendiente {
        return;
    }
    *hecho = true;
    portada.lista = true;
    #[cfg(target_arch = "wasm32")]
    if let Some(w) = web_sys::window() {
        let _ = js_sys::Reflect::set(&w, &"yssa_listo".into(), &true.into());
    }
}

fn publicar_estado(
    juego: Res<Juego>,
    mapa: Res<MapaDelValle>,
    vista: Res<Vista>,
    mundo: Res<ProgresionDelValle>,
    perfil: Res<crate::grieta::Perfil>,
    terraza: Res<crate::terraza::Terraza>,
    galerias: Res<crate::galerias::Galerias>,
    boveda: Res<crate::boveda::MirarLaLuz>,
    narrador: Query<&Transform, With<Narrador>>,
    mut ultimo: Local<String>,
) {
    let Ok(n) = narrador.single() else {
        return;
    };
    let estado = texto_estado(
        &juego.partida,
        a_px(&mapa.0, n.translation.truncate()),
        *vista,
    );
    let estado = con_el_mundo(
        estado,
        &juego.partida,
        &mundo.0,
        perfil.activo.then_some((perfil.cuerpo.x, perfil.cuerpo.y)),
        terraza.estado().or_else(|| boveda.estado()),
    );
    let estado = format!(
        r#"{},"galerias":{},"region_de_perfil":{}}}"#,
        estado.strip_suffix('}').unwrap_or(&estado),
        galerias.estado(),
        perfil.cual()
    );
    if estado == *ultimo {
        return;
    }
    #[cfg(target_arch = "wasm32")]
    if let Some(w) = web_sys::window() {
        let _ = js_sys::Reflect::set(&w, &"yssa_estado".into(), &estado.as_str().into());
    }
    *ultimo = estado;
}

/// Lo que cuesta mirar: desde cuándo se está mirando y el último mensaje
/// que trajo la baliza sobre algo que pasó abajo sin el narrador.
#[derive(Resource, Default)]
pub struct Mirada {
    /// Segundos del Valle en el momento de subir.
    pub desde: f64,
    /// Mensaje y segundos que le quedan en pantalla.
    pub baliza: Option<(String, f32)>,
    /// Lo que se ve por el visor en esta mirada, y cuánto le queda.
    pub visor: Option<(String, f32)>,
    /// Punto de la sala donde algo cambió entre las dos placas.
    senalado: Option<Vec3>,
    /// Esta mirada ya dio lo suyo.
    dada: bool,
    /// La cámara por la que se mira (ninguna en modo de pruebas).
    pub camara: Option<String>,
}

/// Hacia dónde está, en la segunda hilera, la copa que tiembla.
const SITIO_QUE_TIEMBLA: Vec3 = Vec3::new(
    0.45,
    0.0,
    crate::auditorio::PRIMERA_FILA_Z + crate::auditorio::SEPARACION_FILAS,
);

/// El aro que resalta en la sala lo que cambió entre las dos placas.
#[derive(Component)]
struct Aro;

/// El árbol de la segunda hilera que «tiembla» entre la placa vieja y la de
/// hoy mientras dura el visor de la primera mirada.
#[derive(Component)]
struct Tiembla {
    base: Vec3,
}

/// Sábados que han empezado entre dos momentos del Valle (en segundos desde
/// el lunes a medianoche de la primera semana).
pub fn sabados_pasados(desde: f64, ahora: f64) -> u64 {
    let hasta_el_sabado = |s: f64| ((s / 86_400.0 + 2.0) / 7.0).floor().max(0.0) as u64;
    hasta_el_sabado(ahora).saturating_sub(hasta_el_sabado(desde))
}

/// Hasta qué círculo puede levantarse la mirada: solo los que la deducción
/// ya abrió. En modo de pruebas, todos.
pub fn circulo_maximo(juego: &Juego, depurar: &Depurar) -> f32 {
    if depurar.0 {
        POSICION_MAXIMA
    } else {
        (juego.partida.mundo.circulo_abierto as f32).min(POSICION_MAXIMA)
    }
}

/// De px de las capas (origen arriba a la izquierda) a mundo de Bevy.
pub fn a_mundo(mapa: &Mapa, (x, y): (f32, f32)) -> Vec2 {
    let (w, h) = mapa.datos.tamano;
    Vec2::new(x - w as f32 / 2.0, h as f32 / 2.0 - y)
}

pub fn a_px(mapa: &Mapa, p: Vec2) -> (f32, f32) {
    let (w, h) = mapa.datos.tamano;
    (p.x + w as f32 / 2.0, h as f32 / 2.0 - p.y)
}

/// El mapa está pintado sobre la mesa de la sala: de mundo 2D (px, norte
/// arriba) a metros de la sala. Visto a plomo desde el lado de la mesa, la
/// derecha de la pantalla es -X y arriba es +Z, hacia el público.
pub fn a_sala(mapa: &Mapa, p: Vec2) -> Vec3 {
    let m = mapa.datos.mm_por_px / 1000.0;
    Vec3::new(
        MESA_CENTRO.x - p.x * m,
        MESA_CENTRO.y + MESA_TAMANO.y / 2.0 + 0.004,
        MESA_CENTRO.z + p.y * m,
    )
}

fn de_sala(mapa: &Mapa, p: Vec3) -> Vec2 {
    let m = mapa.datos.mm_por_px / 1000.0;
    Vec2::new((MESA_CENTRO.x - p.x) / m, (p.z - MESA_CENTRO.z) / m)
}

/// Un sitio cómodo para aparecer cerca de un punto: suelo pisable con
/// sitio alrededor para echar a andar en cualquier dirección, y unido al
/// resto del mapa (no un hueco entre dos casas).
fn sitio_despejado(mapa: &Mapa, (x, y): (f32, f32), unido_a: Option<(f32, f32)>) -> (f32, f32) {
    let holgura = 3.0 * CELDA_PX as f32;
    let despejado = |px: f32, py: f32| {
        (0..8).all(|k| {
            let a = k as f32 * std::f32::consts::FRAC_PI_4;
            mapa.caminable(px + a.cos() * holgura, py + a.sin() * holgura)
        }) && mapa.caminable(px, py)
            && unido_a.is_none_or(|u| mapa.conectados(u, (px, py)))
    };
    for radio in 0..80 {
        let r = radio as f32 * CELDA_PX as f32;
        let puntos = (8 * radio).max(1);
        for k in 0..puntos {
            let a = k as f32 / puntos as f32 * std::f32::consts::TAU;
            let (px, py) = (x + a.cos() * r, y + a.sin() * r);
            if despejado(px, py) {
                return (px, py);
            }
        }
    }
    mapa.caminable_cerca(x, y)
}

pub(crate) fn centro_de(mapa: &Mapa, zona: &str) -> Option<(f32, f32)> {
    mapa.datos
        .zonas
        .iter()
        .find(|z| z.id == zona)
        .and_then(|z| z.forma.centro())
}

/// Donde empieza el narrador: delante de su casa, con sitio para echar a
/// andar y unido al mirador.
pub(crate) fn salida(mapa: &Mapa) -> (f32, f32) {
    // A la puerta: por detrás de la casa no se le vería al empezar.
    let casa = mapa
        .puerta_de("casa_narrador")
        .map(|p| (p.x, p.y))
        .unwrap_or((519.0, 1141.0));
    let mirador = centro_de(mapa, "mirador").map(|(x, y)| mapa.caminable_cerca(x, y));
    sitio_despejado(mapa, casa, mirador)
}

/// Para pruebas: empezar en otra zona. En la web, `?inicio=mirador`; en el
/// escritorio, la variable `YSSA_INICIO=mirador`.
pub(crate) fn inicio_pedido() -> Option<String> {
    parametro("inicio")
}

/// El punto de aparición: el pedido para pruebas, si existe, o la casa.
pub(crate) fn aparicion(mapa: &Mapa, pedido: Option<&str>) -> (f32, f32) {
    match pedido.and_then(|z| centro_de(mapa, z)) {
        Some(centro) => sitio_despejado(mapa, centro, Some(salida(mapa))),
        None => salida(mapa),
    }
}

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

/// Cómo apunta el narrador una ficha nueva (fórmulas del guion): un dato
/// se anota sin más; lo que no es un dato, también, pero lo dice.
fn nota_de_ficha(f: &guion::Ficha, otras: usize) -> String {
    let mut nota = match f.marca {
        guion::Marca::Prueba => format!("Anoto: {}", entre_comillas(&f.texto)),
        guion::Marca::Literatura => format!(
            "No es un dato. Lo anoto igual: {}",
            entre_comillas(&f.texto)
        ),
    };
    match otras {
        0 => {}
        1 => nota += "\nY otra más, en el cuaderno.",
        _ => nota += "\nY algunas más, en el cuaderno.",
    }
    nota
}

/// Las notas al margen del mapa, de la más nueva a la más vieja.
#[derive(Resource, Default)]
pub(crate) struct Bitacora {
    notas: Vec<String>,
    /// Segundos desde la última nota: pasado un rato, se retira sola.
    edad: f32,
    /// La que se deja leer antes de enseñar la más nueva, si van seguidas.
    antes: Option<String>,
    /// La nota de la última ficha apuntada, para sustituirla por la nueva.
    de_ficha: Option<String>,
    /// Lo que todo esto debe hacer oír en este cuadro.
    suena: Vec<Efecto>,
}

/// Lo que una nota se queda a la vista: un mínimo y un poco más por letra.
fn dura_la_nota(texto: &str) -> f32 {
    7.0 + texto.chars().count() as f32 * 0.07
}

impl Bitacora {
    pub(crate) fn anotar(&mut self, texto: String) {
        self.notas.insert(0, texto);
        self.notas.truncate(40);
        if self.antes.is_none() {
            self.edad = 0.0;
        }
        self.suena.push(Efecto::Nota);
    }

    /// Dos notas que se leen una detrás de otra: la segunda no tapa a la
    /// primera, espera a que haya dado tiempo a leerla.
    pub(crate) fn anotar_seguidas(&mut self, primera: String, segunda: String) {
        self.antes = None;
        self.anotar(primera.clone());
        self.antes = Some(primera);
        self.anotar(segunda);
    }

    /// Pasa el rato, y con él lo que está a la vista.
    fn envejecer(&mut self, dt: f32) {
        self.edad += dt;
        if let Some(n) = &self.antes
            && self.edad >= dura_la_nota(n) * 0.7
        {
            self.antes = None;
            self.edad = 0.0;
            self.suena.push(Efecto::Nota);
        }
    }

    /// Las notas, de la más nueva a la más vieja.
    pub(crate) fn notas(&self) -> &[String] {
        &self.notas
    }

    /// Vuelve a poner las notas de una partida guardada, sin ruido. La
    /// última se deja ver otra vez: sirve para recordar por dónde se iba.
    pub(crate) fn retomar(&mut self, notas: Vec<String>) {
        *self = Bitacora {
            notas,
            ..Bitacora::default()
        };
    }

    /// Suena el picaporte de una casa.
    pub(crate) fn suena_la_puerta(&mut self) {
        self.suena.push(Efecto::Puerta);
    }

    /// Lo que hay que hacer oír desde la última vez.
    pub(crate) fn oido(&mut self) -> Vec<Efecto> {
        std::mem::take(&mut self.suena)
    }

    /// La nota que sigue a la vista, si todavía no se ha retirado.
    fn a_la_vista(&self) -> Option<&str> {
        if let Some(n) = &self.antes {
            return Some(n);
        }
        self.notas
            .first()
            .map(String::as_str)
            .filter(|n| self.edad < dura_la_nota(n))
    }

    /// Las fichas no se apilan al margen: la nueva sustituye a la anterior.
    fn anotar_ficha(&mut self, texto: String) {
        if let Some(anterior) = self.de_ficha.replace(texto.clone()) {
            self.notas.retain(|n| *n != anterior);
        }
        self.anotar(texto);
        self.suena.push(Efecto::Ficha);
    }
}

/// Líneas de diálogo ambiental pendientes de mostrarse.
#[derive(Resource, Default)]
pub(crate) struct Dialogo {
    pub(crate) cola: Vec<(String, String)>,
    restante: f32,
    /// Cuántas de esas líneas se empezaron a oír al otro lado de una puerta:
    /// se siguen leyendo, pero quien las dice se quedó allí.
    de_lejos: usize,
}

impl Paneles {
    pub(crate) fn hoja(&self) -> usize {
        self.hoja
    }

    pub(crate) fn cursor(&self) -> usize {
        self.cursor
    }

    pub(crate) fn poner_cursor(&mut self, cursor: usize) {
        self.cursor = cursor;
    }

    /// Abre el cuaderno por una hoja a la que no se llega pasando hojas
    /// (el banco de medir).
    pub(crate) fn abrir_por(&mut self, hoja: usize) {
        self.cuaderno = true;
        self.hoja = hoja;
        self.cursor = 0;
        self.cabo = None;
        self.aviso.clear();
    }

    #[cfg(test)]
    pub(crate) fn en_la_hoja(hoja: usize) -> Paneles {
        Paneles {
            hoja,
            ..Default::default()
        }
    }

    /// Algo que se lee con el mundo detenido, hasta pulsar Enter: un
    /// círculo que empieza, un final.
    pub(crate) fn leer_a_pantalla_limpia(&mut self, texto: String) {
        self.apertura = Some(texto);
        self.cuaderno = false;
    }

    /// Lo que hay a pantalla limpia, y lo da por leído.
    pub(crate) fn pasar_pagina(&mut self) -> Option<String> {
        self.apertura.take()
    }

    /// Si hay algo a pantalla limpia esperando a que se lea.
    pub(crate) fn a_pantalla_limpia(&self) -> bool {
        self.apertura.is_some() || !self.balances.is_empty()
    }

    /// Lo que se oye del cuaderno: abierto, fallos y si se abre un círculo.
    pub(crate) fn oido(&self) -> (bool, u32, bool) {
        (self.cuaderno, self.fallos, self.apertura.is_some())
    }

    /// Semanas que se cerraron mientras el narrador estaba en una cámara:
    /// se leen juntas, en un solo cierre, al volver.
    pub(crate) fn entregar(&mut self, balances: Vec<Balance>) {
        self.balances.extend(balances);
    }
}

impl Dialogo {
    /// No queda ninguna línea por leer.
    pub(crate) fn vacio(&self) -> bool {
        self.cola.is_empty()
    }

    /// Quita lo que estuviera por decir: al retomar, la apertura ya se leyó.
    pub(crate) fn callar(&mut self) {
        self.cola.clear();
        self.de_lejos = 0;
    }

    /// Pasa a la línea siguiente.
    fn pasar(&mut self) {
        self.cola.remove(0);
        self.restante = SEGUNDOS_POR_LINEA;
        self.de_lejos = self.de_lejos.saturating_sub(1);
    }

    /// Se cruza una puerta: lo que quede por leer ya se dijo del otro lado.
    pub(crate) fn queda_atras(&mut self) {
        self.de_lejos = self.cola.len();
    }

    /// Quiénes hablan aquí, en lo que se lee y en lo que viene.
    pub(crate) fn presentes(&self) -> impl Iterator<Item = String> {
        let aqui = self.cola.iter().skip(self.de_lejos);
        aqui.map(|(quien, _)| quien.trim_start_matches('~').to_lowercase())
    }

    /// Con quién se está a media conversación. Una frase suelta no cuenta:
    /// se puede uno marchar mientras la lee.
    pub(crate) fn a_medias_con(&self) -> Option<&str> {
        if self.cola.len() < 2 {
            return None;
        }
        self.cola
            .iter()
            .skip(self.de_lejos)
            .map(|(quien, _)| quien.as_str())
            .find(|q| {
                !q.is_empty()
                    && !q.starts_with('~')
                    && !["narrador", "cuaderno"].contains(&q.to_lowercase().as_str())
            })
    }

    /// La línea que se lee se queda hasta que la pasen.
    pub(crate) fn esperar(&mut self) {
        self.restante = SEGUNDOS_POR_LINEA;
    }

    /// Una línea que no viene del guion (alguien habla en una grieta).
    pub(crate) fn decir(&mut self, quien: &str, texto: &str) {
        self.cola.push((quien.to_owned(), texto.to_owned()));
    }

    /// Algo que se cuenta de alguien sin que sea él quien habla: el cuadro
    /// lleva su cara, pero no su nombre.
    pub(crate) fn contar_de(&mut self, quien: &str, texto: &str) {
        let de = if quien.is_empty() {
            String::new()
        } else {
            format!("~{quien}")
        };
        self.cola.push((de, texto.to_owned()));
    }

    /// De quién es la cara del cuadro que se lee ahora y con qué nombre
    /// firma (vacío si solo se habla de él, o si es el narrador quien cuenta).
    pub(crate) fn voz(&self) -> Option<(String, &str)> {
        let (quien, _) = self.cola.first()?;
        Some(match quien.strip_prefix('~') {
            Some(de) => (de.to_lowercase(), ""),
            None => (quien.to_lowercase(), quien.as_str()),
        })
    }

    /// Una línea que no puede esperar a que acaben las demás.
    pub(crate) fn decir_primero(&mut self, quien: &str, texto: &str) {
        self.cola.insert(0, (quien.to_owned(), texto.to_owned()));
    }
}

#[derive(Resource, Default)]
pub(crate) struct Paneles {
    pub(crate) cuaderno: bool,
    /// La hoja abierta: fichas, gente o costumbres (`vida::HOJAS`).
    hoja: usize,
    /// Ficha (o persona) sobre la que está el cursor del cuaderno.
    cursor: usize,
    /// El cabo en la mano: la ficha que se va a atar con la siguiente.
    cabo: Option<String>,
    /// Lo último que pasó al atar, para leerlo en el propio cuaderno.
    aviso: String,
    /// Cuántos nudos no han encajado.
    fallos: u32,
    /// El momento en que la deducción abre un círculo: se lee a pantalla
    /// limpia, con el mundo detenido, hasta pulsar Enter.
    apertura: Option<String>,
    /// Semanas cerradas que faltan por leer. Solo se muestran en el Valle:
    /// lo que pasó mientras mirabas te espera a la vuelta.
    balances: Vec<Balance>,
}

// --- el mapa ---------------------------------------------------------------

#[derive(Component)]
pub struct CamaraValle;

#[derive(Component)]
pub struct Narrador;

#[derive(Component)]
struct FranjaDeLuz;

/// Hacia dónde mira el narrador y si camina: elige la fila de su hoja de sprites.
#[derive(Component, Default)]
pub struct Figura {
    /// Hacia dónde mira: de frente, de espaldas, de lado o en diagonal.
    mirada: crate::andar::Mirada,
    andando: bool,
    reloj: f32,
    /// Hacia dónde va, aunque ya haya soltado las teclas: frena andando.
    rumbo: Vec2,
    /// Cuánto paso lleva, de 0 (parado) a 1.
    brio: f32,
    /// Lo que lleva andado, en px del mapa: de ahí sale el cuadro del paso.
    andado: f32,
    /// Si en este cuadro ha avanzado algo (contra un muro, no).
    avanza: bool,
}

/// Lo que avanza el narrador en un paso entero por el mapa, en px.
const CICLO_DEL_PASO: f32 = 92.0;
/// Lo que tiene que durar un rumbo nuevo para que el narrador gire: lo
/// justo para que soltar dos teclas a destiempo no le dé la vuelta.
const GIRA_EN_S: f32 = 0.05;
use crate::andar::TIEMPOS_DEL_PASO;

impl Figura {
    /// Se vuelve hacia allí, sin moverse del sitio.
    pub(crate) fn mirar_hacia(&mut self, rumbo: Vec2) {
        self.mirada.girar((rumbo.x, rumbo.y), 0.0, 0.0);
    }

    /// La dirección en la que mira: 0 abajo, 1 arriba, 2 izquierda, 3 derecha.
    pub(crate) fn direccion(&self) -> usize {
        self.mirada.de_reposo()
    }

    /// Se queda mirando de frente, como al empezar (al acostarse).
    pub(crate) fn mirar_de_frente(&mut self) {
        self.mirada = crate::andar::Mirada::default();
    }

    /// Segundos que lleva de pie sin moverse (0 si anda).
    pub fn lleva_quieto(&self) -> f32 {
        if self.andando { 0.0 } else { self.reloj }
    }

    /// Hacia dónde anda (o hacia dónde anduvo por última vez), en la pantalla.
    pub(crate) fn rumbo(&self) -> Vec2 {
        self.rumbo
    }

    /// Si lleva las teclas de andar apretadas, aunque un muro no le deje
    /// avanzar.
    pub(crate) fn quiere_andar(&self) -> bool {
        self.andando
    }

    /// Cuántas veces ha apoyado un pie desde que echó a andar.
    pub fn paso(&self) -> Option<u32> {
        self.avanza
            .then_some(crate::andar::pisadas(self.andado, CICLO_DEL_PASO))
    }

    /// El cuadro de su hoja de perfil: el primero es de pie y los
    /// siguientes, el paso, que va con lo que avanza.
    fn cuadro(&self) -> usize {
        if self.avanza {
            1 + crate::andar::cuadro_del_paso(self.andado, CICLO_DEL_PASO, TIEMPOS_DEL_PASO)
        } else {
            0
        }
    }
}

#[derive(Component)]
pub struct DibujoNarrador;

/// El narrador de perfil en el mapa: de pie y andando.
#[derive(Component)]
pub struct NarradorAndando;

const HOJA_DE_PERFIL: UVec2 = UVec2::new(200, 300);
/// La misma talla que el elenco cuando anda.
const ESCALA_DEL_PERFIL: f32 = 47.5 / 229.0;
/// Dónde pisa el dibujo dentro de su cuadro.
const PIES_DEL_PERFIL: f32 = 279.0;

/// El narrador quieto en el mapa, respirando: uno por dirección (el orden
/// de `Mirada::de_reposo`).
#[derive(Component)]
pub struct NarradorQuieto(usize);
/// Segundos de pie antes de pasar de la pose de la hoja a reposar.
const TARDA_EN_REPOSAR: f32 = 0.6;

/// Cuánto se acerca la cámara del mapa (1 = nada): se acerca un poco cuando
/// el narrador se queda quieto junto a alguien, para que se lean los gestos.
#[derive(Resource)]
pub struct Cercania(pub f32);
/// Lo cerca que va la cámara del mapa al andar: se ve la calle, no el plano.
pub(crate) const CERCANIA_DE_PASEO: f32 = 2.2;
/// La cercanía se mide en una ventana de este alto: en una más grande o
/// más pequeña la cámara se ajusta para enseñar el mismo trozo de calle.
const ALTO_DE_REFERENCIA: f32 = 720.0;

/// Cuánto hay que acercar o alejar por el tamaño de la ventana.
fn encuadre(alto_de_ventana: f32) -> f32 {
    (alto_de_ventana / ALTO_DE_REFERENCIA).clamp(0.35, 3.0)
}

/// Lo que pide `?llevo=`: pares `materia:cuánto` separados por comas. Lo
/// que no se entiende se deja pasar.
fn materias_pedidas(valor: Option<&str>) -> Vec<(String, i32)> {
    valor
        .unwrap_or_default()
        .split(',')
        .filter_map(|par| {
            let (materia, cuanto) = par.split_once(':')?;
            let cuanto = cuanto.trim().parse::<i32>().ok().filter(|n| *n > 0)?;
            let materia = materia.trim();
            (!materia.is_empty()).then(|| (materia.to_owned(), cuanto.min(99)))
        })
        .collect()
}

/// La ventana para la que está dibujada la interfaz, y lo más que se encoge.
const VENTANA_DE_LA_INTERFAZ: Vec2 = Vec2::new(1280.0, ALTO_DE_REFERENCIA);
const INTERFAZ_MAS_PEQUENA: f32 = 0.45;

/// Cuánto se encoge la interfaz en una ventana más pequeña que aquella para
/// la que está dibujada: lo justo para que quepa igual. Nunca se agranda.
pub(crate) fn escala_de_interfaz(ventana: Vec2) -> f32 {
    let cabe = ventana / VENTANA_DE_LA_INTERFAZ;
    cabe.x.min(cabe.y).clamp(INTERFAZ_MAS_PEQUENA, 1.0)
}

/// En una ventana pequeña (el juego incrustado en otra página, un portátil)
/// los textos no se comen la pantalla.
fn ajustar_la_interfaz(ventana: Query<&Window>, mut escala: ResMut<UiScale>) {
    let Ok(v) = ventana.single() else { return };
    let quiere = escala_de_interfaz(Vec2::new(v.width(), v.height()));
    if (escala.0 - quiere).abs() > 0.005 {
        escala.0 = quiere;
    }
}

/// Mirar es la E; hacer, la F.
pub(crate) const TECLA_DE_HACER: KeyCode = KeyCode::KeyF;
const CERCANIA_JUNTO_A_ALGUIEN: f32 = 2.9;
const JUNTO_A_ALGUIEN_PX: f32 = 120.0;
/// Segundos sin teclas antes de acercarse; `?acercar=<s>` lo cambia para
/// ajustarlo viendo el juego a su ritmo real.
const QUIETO_PARA_ACERCAR: f32 = 2.0;

fn quieto_para_acercar() -> f32 {
    parametro("acercar")
        .and_then(|s| s.parse::<f32>().ok())
        .filter(|s| (0.0..=60.0).contains(s))
        .unwrap_or(QUIETO_PARA_ACERCAR)
}

/// Quiénes tienen dibujo en la hoja de arte y en qué cuadro empieza su
/// reposo. El gesto de cada uno va en la fila siguiente (cuatro cuadros más).
const ELENCO: &[(&str, usize)] = &[
    ("clara", 36),
    ("ari", 44),
    ("edda", 52),
    ("ilse", 60),
    ("emil", 68),
    ("mara", 76),
    ("joel", 84),
    ("bruno", 92),
];

pub fn cuadro_de(quien: &str) -> Option<usize> {
    ELENCO.iter().find(|(q, _)| *q == quien).map(|(_, c)| *c)
}

/// Los que se pueden ver a pie en el mapa.
pub(crate) fn anda_por_el_valle(quien: &str) -> bool {
    ELENCO_CON_REPOSO.contains(&quien) || ELENCO_SOLO_DE_PERFIL.contains(&quien)
}

/// Emil sube al mirador todas las tardes: de 12 a 24 se le encuentra ahí.
pub(crate) fn emil_en_el_mirador(partida: &Partida) -> bool {
    partida.instante_visible().hora.0 >= 12
}

/// A quién hay que ver en el mapa ahora mismo y dónde (en px del mapa):
/// quien dio un aviso espera en el lugar de la cita; quien habla, junto al
/// narrador. El primero que pide a alguien decide dónde está.
pub(crate) fn elenco_en_escena(
    partida: &Partida,
    mapa: &Mapa,
    hablan: &[String],
    narrador: (f32, f32),
) -> Vec<(String, (f32, f32))> {
    let mut escena: Vec<(String, (f32, f32))> = Vec::new();
    // En la cápsula cerrada no cabe nadie más: a quien se oye, se le oye.
    if crate::hojas::encerrado(partida) {
        return escena;
    }
    // Quien habla va primero: se acerca al narrador, aunque estuviera
    // esperando en otra parte. Las escenas se oyen de cerca.
    // En el regreso solo están los de ahora: a los de antes se los lee.
    let anda_por_el_valle =
        |quien: &str| anda_por_el_valle(quien) && crate::regreso::vive(partida, quien);
    for quien in hablan {
        if !anda_por_el_valle(quien) || escena.iter().any(|(q, _)| q == quien) {
            continue;
        }
        let lado = 56.0 + 44.0 * escena.len() as f32;
        escena.push((
            quien.clone(),
            mapa.caminable_cerca(narrador.0 + lado, narrador.1),
        ));
    }
    for (quien, hoja, local) in crate::regreso::donde_estan(partida) {
        let aqui = crate::hojas::a_px_del_juego(hoja, local);
        if mapa.contiene(aqui.0, aqui.1) && !escena.iter().any(|(q, _)| q == quien) {
            escena.push((quien.to_owned(), aqui));
        }
    }
    for (e, _) in partida.eventos_abiertos() {
        let Some(quien) = e.aviso.as_ref().map(|l| l.quien.as_str()) else {
            continue;
        };
        if !anda_por_el_valle(quien) || escena.iter().any(|(q, _)| q == quien) {
            continue;
        }
        let Some((cx, cy)) = centro_de(mapa, &e.lugar) else {
            continue;
        };
        // Cada cual en su sitio: los que esperan juntos no se pisan.
        let hueco = escena.len() as f32 * 44.0;
        escena.push((quien.to_owned(), mapa.caminable_cerca(cx + hueco, cy)));
    }
    // A quien solo falta para que empiece una escena de aquí se le ve venir,
    // aunque su rutina lo tenga en otra parte.
    for quien in crate::hojas::solo_falta_que_venga(partida) {
        if !anda_por_el_valle(quien) || escena.iter().any(|(q, _)| q == quien) {
            continue;
        }
        let zona = partida.mundo.zona.as_deref();
        if let Some((cx, cy)) = zona.and_then(|z| centro_de(mapa, z)) {
            let hueco = 40.0 + escena.len() as f32 * 44.0;
            escena.push((quien.to_owned(), mapa.caminable_cerca(cx + hueco, cy)));
        }
    }
    // Quien no lleva rutina está donde el guion lo pide: en la zona en la
    // que anda el narrador, a un par de pasos de su centro.
    for quien in crate::hojas::presentes_sin_dibujo(partida, &ELENCO_CON_REPOSO) {
        if !ELENCO_SOLO_DE_PERFIL.contains(&quien.as_str())
            || !anda_por_el_valle(&quien)
            || escena.iter().any(|(q, _)| *q == quien)
        {
            continue;
        }
        let zona = partida.mundo.zona.as_deref();
        if let Some((cx, cy)) = zona.and_then(|z| centro_de(mapa, z)) {
            let hueco = 40.0 + escena.len() as f32 * 44.0;
            escena.push((quien, mapa.caminable_cerca(cx + hueco, cy)));
        }
    }
    // Quien puede releer la ficha que el narrador lleva a la vista espera
    // en el sitio que pide su relectura.
    if let Some(ficha) = &partida.mundo.en_la_mano {
        for r in &partida.guion.relecturas {
            if &r.ficha != ficha
                || partida.mundo.hechos.contains(&r.id)
                || !anda_por_el_valle(&r.con)
                || escena.iter().any(|(q, _)| *q == r.con)
            {
                continue;
            }
            // Si la relectura no pide sitio, la persona está donde suele.
            let zona = r.cuando.zona_pedida().or_else(|| donde_suele_estar(&r.con));
            let Some((cx, cy)) = zona.and_then(|z| centro_de(mapa, z)) else {
                continue;
            };
            let hueco = escena.len() as f32 * 44.0;
            escena.push((r.con.clone(), mapa.caminable_cerca(cx + hueco, cy)));
        }
    }
    // Emil sube al mirador todas las tardes: de 12 a 24 se le encuentra ahí,
    // si nadie lo espera en otra parte.
    if emil_en_el_mirador(partida)
        && anda_por_el_valle("emil")
        && !escena.iter().any(|(q, _)| q == "emil")
        && let Some((cx, cy)) = centro_de(mapa, "mirador")
    {
        escena.push(("emil".into(), mapa.caminable_cerca(cx + 52.0, cy)));
    }
    escena
}

/// Dónde está ahora mismo cada cual de los que tienen dibujo, en px del
/// mapa: donde lo pone el guion o, si no lo pide nadie, donde lo tiene su
/// rutina.
/// Es la gente que el narrador ve, transformada, cuando mira.
pub fn gente_del_valle(
    partida: &Partida,
    rutinas: &yssa_core::rutina::Rutinas,
    mapa: &Mapa,
    narrador: (f32, f32),
) -> Vec<(&'static str, (f32, f32))> {
    let escena = elenco_en_escena(partida, mapa, &[], narrador);
    ELENCO
        .iter()
        .filter(|(quien, _)| crate::regreso::vive(partida, quien))
        .filter_map(|(quien, _)| {
            escena
                .iter()
                .find(|(q, _)| q == quien)
                .map(|(_, donde)| *donde)
                .or_else(|| {
                    let llave = &partida.guion.llave;
                    crate::vecindario::donde_anda(rutinas, &partida.mundo, llave, mapa, quien)
                })
                .map(|donde| (*quien, donde))
        })
        .collect()
}

/// Dónde se encuentra a cada cual cuando el guion no dice otra cosa.
pub(crate) fn donde_suele_estar(quien: &str) -> Option<&'static str> {
    Some(match quien {
        "emil" => "mirador",
        "ilse" => "archivo",
        "edda" => "casa_edda",
        "ari" => "terreno",
        "clara" => "casa_narrador",
        "joel" => "grieta_bomba",
        "mara" => "escuela",
        "bruno" => "taller",
        "orla" => "casa_orla",
        _ => return None,
    })
}

/// Distancia, en px, a la que alguien cuenta como «cerca» para el guion.
pub(crate) const CERCA_PX: f32 = 170.0;

/// Hoja de personajes de arte (assets/arte/sprites3d/personajes_64.png, con
/// los índices de assets/arte/sprites/personajes_64.ron).
const CUADRO_PX: u32 = 64;
const FILAS_HOJA: u32 = 25;
/// Del centro del cuadro a los pies del dibujo, que están en (32, 58).
pub(crate) const PIES_DE_LA_HOJA: f32 = CUADRO_PX as f32 / 2.0 - 6.0;

/// La mesa vista como la ve el Valle: una llanura sin borde.
#[derive(Component)]
pub struct Llanura;
const LLANURA_METROS: f32 = 60.0;

/// Cuánto tapa la llanura según lo que el Valle ignora (1 = no sabe nada).
/// Entera en los círculos 0 y 1; se abre de camino al 2.
fn opacidad_llanura(abstraccion: f32) -> f32 {
    let k = ((abstraccion - 0.15) / 0.45).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// Lo que solo se lee de cerca (rótulos, la franja de luz) y se va
/// desvaneciendo al subir. Guarda su opacidad a ras de mapa.
#[derive(Component)]
pub(crate) struct SeDesvanece(pub f32);

/// Los rótulos pintados del mapa: se van mientras la cámara se acerca, y
/// a la distancia de paseo ya no están.
#[derive(Component)]
pub(crate) struct Etiquetas;

/// Opacidad de los rótulos según cuánto se ha acercado la cámara.
fn rotulos_al_acercarse(cercania: f32) -> f32 {
    // De paseo no se ven: el nombre del sitio lo dice el papel de arriba, y
    // a esa distancia las letras del mapa son enormes y cruzan la calle
    // como un aviso de pruebas. Vuelven al alejarse la cámara.
    let k = ((cercania - 1.0) / (CERCANIA_DE_PASEO - 1.0)).clamp(0.0, 1.0);
    1.0 - k
}

/// La capa de copas, que se aclara cuando el narrador camina debajo.
#[derive(Component)]
pub(crate) struct Copas;

/// Todo lo que pertenece al mapa 2D, para ocultarlo al acoplarse.
#[derive(Component)]
pub(crate) struct DelMapa;

fn crear_mapa(
    mut commands: Commands,
    mut atlas: ResMut<Assets<TextureAtlasLayout>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materiales: ResMut<Assets<StandardMaterial>>,
    mut colores: ResMut<Assets<ColorMaterial>>,
    assets: Res<AssetServer>,
    mapa: Res<MapaDelValle>,
    mut reposos: ResMut<crate::reposo::Reposos>,
    mancha: Res<crate::relieve::Mancha>,
) {
    let mapa = &mapa.0;
    commands.spawn((
        Camera2d,
        Camera {
            order: 1,
            clear_color: ClearColorConfig::Custom(PAPEL_MAPA),
            ..default()
        },
        CamaraValle,
    ));

    // Las capas pintadas por arte, a media resolución y estiradas al tamaño
    // del mapa. El narrador camina entre la luz y las copas.
    let tamano = Vec2::new(mapa.datos.tamano.0 as f32, mapa.datos.tamano.1 as f32);
    let capa = |archivo: &str| Sprite {
        image: assets.load(format!("mapas/valle_c0/{archivo}.png")),
        custom_size: Some(tamano),
        ..default()
    };
    // El fondo lleva la orilla en alfa: a ras de mapa asoma el papel y, al
    // subir, las vetas de la mesa.
    commands.spawn((
        capa("fondo_borde"),
        Transform::from_xyz(0.0, 0.0, 0.0),
        crate::relieve::HojaPintada,
        DelMapa,
    ));
    commands.spawn((
        capa("luz"),
        Transform::from_xyz(0.0, 0.0, crate::relieve::Z_LUZ),
        crate::relieve::DeSol,
        DelMapa,
    ));
    commands.spawn((
        capa("copas"),
        Transform::from_xyz(0.0, 0.0, 3.0),
        Copas,
        DelMapa,
    ));
    commands.spawn((
        capa("etiquetas"),
        Transform::from_xyz(0.0, 0.0, 4.0),
        SeDesvanece(1.0),
        Etiquetas,
        DelMapa,
    ));

    // El mirador se tiene que encontrar: una marca sobre la piedra. El nombre
    // lo dicen la señal del objetivo y el papel del reloj.
    if let Some(centro) = centro_de(mapa, "mirador") {
        let sitio = a_mundo(mapa, centro);
        commands.spawn((
            Mesh2d(meshes.add(Annulus::new(20.0, 24.0))),
            MeshMaterial2d(colores.add(Color::srgba(0.80, 0.36, 0.20, 0.85))),
            // Arriba de la piedra, donde pisan los pies de quien sube.
            Transform::from_xyz(sitio.x, sitio.y + alza_en(centro), 1.6),
            DelMapa,
        ));
    }

    // El mismo mapa, en la sala: una hoja de 82 × 51 cm pintada sobre la mesa.
    // Es lo que queda a la vista cuando la mirada termina de subir.
    let m = mapa.datos.mm_por_px / 1000.0;
    let hoja = meshes.add(Plane3d::new(Vec3::Y, tamano * m / 2.0));
    for (archivo, alto, mezcla) in [
        // El fondo con la orilla en alfa: la hoja se funde con las vetas.
        ("fondo_borde", 0.0, AlphaMode::Blend),
        ("copas", 0.001, AlphaMode::Blend),
    ] {
        commands.spawn((
            Mesh3d(hoja.clone()),
            MeshMaterial3d(materiales.add(StandardMaterial {
                base_color_texture: Some(assets.load(format!("mapas/valle_c0/{archivo}.png"))),
                unlit: true,
                alpha_mode: mezcla,
                ..default()
            })),
            // Media vuelta: el norte del mapa mira al público.
            Transform::from_translation(a_sala(mapa, Vec2::ZERO) + Vec3::Y * alto)
                .with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
        ));
    }

    // La llanura de vetas: mientras el Valle no sabe qué es la mesa, el
    // tablero no tiene borde. Es una llanura que sigue hasta el pie de los
    // grandes árboles y tapa el suelo de la sala; se disuelve con la
    // incertidumbre, entre el círculo 1 y el 2.
    let vetas: Handle<Image> = assets
        .load_builder()
        .with_settings(|a: &mut ImageLoaderSettings| {
            a.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
                address_mode_u: ImageAddressMode::Repeat,
                address_mode_v: ImageAddressMode::Repeat,
                ..ImageSamplerDescriptor::linear()
            });
        })
        .load("arte/texturas/madera_mesa_1024.png");
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::new(Vec3::Y, Vec2::splat(LLANURA_METROS / 2.0)))),
        MeshMaterial3d(materiales.add(StandardMaterial {
            base_color_texture: Some(vetas),
            // Un tablón de textura cada 1,2 m.
            uv_transform: Affine2::from_scale(Vec2::splat(LLANURA_METROS / 1.2)),
            perceptual_roughness: 1.0,
            alpha_mode: AlphaMode::Blend,
            ..default()
        })),
        Transform::from_translation(a_sala(mapa, Vec2::ZERO) - Vec3::Y * 0.002),
        Llanura,
    ));

    // El aro del visor: resalta en la sala lo que cambió entre dos placas.
    commands.spawn((
        Mesh3d(meshes.add(Extrusion::new(Annulus::new(0.40, 0.47), 0.01))),
        MeshMaterial3d(materiales.add(StandardMaterial {
            base_color: Color::srgba(0.86, 0.33, 0.16, 0.95),
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            ..default()
        })),
        Transform::from_xyz(0.0, 1.9, 0.0)
            .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
        Visibility::Hidden,
        Aro,
    ));

    // La luz que se corre: una franja dorada que cruza el Valle con el día.
    commands.spawn((
        Sprite::from_color(
            Color::srgba(1.0, 0.86, 0.45, 0.16),
            Vec2::new(620.0, 5200.0),
        ),
        Transform::from_xyz(0.0, 0.0, crate::relieve::Z_FRANJA)
            .with_rotation(Quat::from_rotation_z(-0.35)),
        FranjaDeLuz,
        SeDesvanece(0.16),
        DelMapa,
    ));

    let (hoja_de_andar, columnas, filas) = crate::andar::hoja_de("narrador");
    // El narrador, con la hoja de sprites de arte: una animación por fila.
    let rejilla = atlas.add(TextureAtlasLayout::from_grid(
        UVec2::splat(CUADRO_PX),
        4,
        FILAS_HOJA,
        None,
        None,
    ));
    commands
        .spawn((
            Transform::from_translation(
                a_mundo(mapa, aparicion(mapa, inicio_pedido().as_deref())).extend(2.0),
            ),
            Visibility::default(),
            Narrador,
            Figura::default(),
            crate::tercera::DePie,
            DelMapa,
        ))
        .with_children(|n| {
            n.spawn(mancha.sombra());
            n.spawn((
                Sprite::from_atlas_image(
                    assets.load("arte/sprites3d/personajes_64.png"),
                    TextureAtlas {
                        layout: rejilla,
                        index: 0,
                    },
                ),
                // Los pies del dibujo, en (32, 58) del cuadro, van en el punto
                // que pisa el narrador.
                Transform::from_xyz(0.0, PIES_DE_LA_HOJA, 0.0),
                Visibility::Hidden,
                DibujoNarrador,
            ));
            // De pie y al andar, su dibujo de perfil: el mismo de las
            // grietas, que aguanta la vista de cerca.
            n.spawn((
                Sprite::from_atlas_image(
                    assets.load(hoja_de_andar),
                    TextureAtlas {
                        layout: atlas.add(TextureAtlasLayout::from_grid(
                            HOJA_DE_PERFIL,
                            columnas,
                            filas,
                            None,
                            None,
                        )),
                        index: 0,
                    },
                ),
                bevy::sprite::Anchor(Vec2::new(
                    0.0,
                    0.5 - PIES_DEL_PERFIL / HOJA_DE_PERFIL.y as f32,
                )),
                Transform::from_scale(Vec3::splat(ESCALA_DEL_PERFIL)),
                NarradorAndando,
            ));
            // Quieto, respira y hace sus gestos mire adonde mire.
            for (direccion, vista) in crate::reposo::Vista::DEL_MAPA.into_iter().enumerate() {
                if let Some(dibujo) = reposos.dibujo(&assets, "narrador", vista) {
                    n.spawn((
                        dibujo,
                        Transform::from_scale(Vec3::splat(crate::reposo::ESCALA_CENITAL)),
                        Visibility::Hidden,
                        NarradorQuieto(direccion),
                    ));
                }
            }
        });
}

/// Los que tienen tiras de reposo de arte, además del narrador.
pub(crate) const ELENCO_CON_REPOSO: [&str; 9] = [
    "clara", "ari", "joel", "edda", "orla", "mara", "ilse", "emil", "bruno",
];

/// Los que ya tienen hoja de perfil pero todavía no tiras de reposo: de pie
/// se ven con la primera celda de su hoja. Están donde el guion los pide
/// y, los que tienen rutina (Kai, Aron), donde ella diga. Noa tiene hoja,
/// pero va en brazos de Clara: no se la pone a andar sola. Desde Tilda, los
/// vecinos de los barrios: tienen hoja con todas las vistas y no reposo.
pub(crate) const ELENCO_SOLO_DE_PERFIL: [&str; 23] = [
    "niko", "ivo", "arno", "elin", "leira", "kai", "aron", "erik", "vera", "tilda", "nils",
    "signe", "ciro", "otto", "alma", "lasse", "rufo", "dagna", "runa", "hugo", "marit", "anselmo",
    "frida",
];

/// El sitio de cada uno en el corro de `?inicio=reunion`: un arco por
/// encima y a los lados del narrador, a un par de pasos, sin taparlo.
fn sitio_en_el_corro(i: usize, cuantos: usize) -> Vec2 {
    let paso = std::f32::consts::PI * 1.4 / (cuantos.max(2) - 1) as f32;
    let angulo = -std::f32::consts::PI * 0.2 + paso * i as f32;
    Vec2::from_angle(angulo) * 95.0
}

/// `?gente=<n>`: n personas de más, quietas alrededor de donde empieza el
/// narrador, respirando y haciendo sus gestos. No son del guion: sirven
/// para medir cuánto cuesta un Valle lleno.
fn poner_gente_de_relleno(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mapa: Res<MapaDelValle>,
    mut reposos: ResMut<crate::reposo::Reposos>,
) {
    let centro = a_mundo(&mapa.0, salida(&mapa.0));
    // `?inicio=reunion`: todo el elenco en corro alrededor de donde empieza
    // el narrador, a cualquier hora, para ver sus gestos de cerca.
    if inicio_pedido().as_deref() == Some("reunion") {
        for (i, quien) in ELENCO_CON_REPOSO.into_iter().enumerate() {
            let Some(dibujo) = reposos.dibujo(&assets, quien, crate::reposo::Vista::Cenital) else {
                continue;
            };
            let pies = centro + sitio_en_el_corro(i, ELENCO_CON_REPOSO.len());
            commands.spawn((
                dibujo,
                Transform::from_translation(
                    pies.extend(crate::relieve::z_de_pie(a_px(&mapa.0, pies).1)),
                )
                .with_scale(Vec3::splat(crate::reposo::ESCALA_CENITAL)),
                crate::reposo::DeRelleno,
                DelMapa,
            ));
        }
    }
    for i in 0..crate::reposo::gente_pedida() {
        let quien = ELENCO_CON_REPOSO[i % ELENCO_CON_REPOSO.len()];
        let Some(dibujo) = reposos.dibujo(&assets, quien, crate::reposo::Vista::Cenital) else {
            continue;
        };
        let pies = centro + crate::reposo::sitio_de_relleno(i, 30.0);
        commands.spawn((
            dibujo,
            // Los de más abajo tapan a los de más arriba.
            Transform::from_translation(
                pies.extend(crate::relieve::z_de_pie(a_px(&mapa.0, pies).1)),
            )
            .with_scale(Vec3::splat(crate::reposo::ESCALA_CENITAL)),
            crate::reposo::DeRelleno,
            DelMapa,
        ));
    }
}

// --- sistemas --------------------------------------------------------------

/// ¿Hay un balance de semana a la vista? Solo en el Valle.
pub(crate) fn leyendo_balance(vista: &Vista, paneles: &Paneles) -> bool {
    *vista == Vista::Valle && (!paneles.balances.is_empty() || paneles.apertura.is_some())
}

fn cambiar_de_vista(
    pulsadas: Res<crate::teclas::Pulsadas>,
    juego: Res<Juego>,
    mut depurar: ResMut<Depurar>,
    mut vista: ResMut<Vista>,
    mut t: ResMut<Transicion>,
    mut altura: ResMut<Altura>,
    mut mirada: ResMut<Mirada>,
    mut bitacora: ResMut<Bitacora>,
    mut paneles: ResMut<Paneles>,
    mundo: Res<ProgresionDelValle>,
    perfil: Res<crate::grieta::Perfil>,
    hojas: Res<crate::hojas::Hojas>,
) {
    if pulsadas.una(KeyCode::F1) && pruebas_permitidas() {
        depurar.0 = !depurar.0;
    }
    if leyendo_balance(&vista, &paneles) {
        return;
    }
    // Las cámaras por las que se sube la mirada están en el Valle; en las
    // hojas aparte la Q es de la cápsula (`hojas::mirar_afuera`).
    if *vista == Vista::Valle && !hojas.en_el_valle() {
        return;
    }
    match *vista {
        Vista::Valle if pulsadas.una(KeyCode::KeyQ) => {
            // En una grieta no hay tecla para pasar: se cruza quedándose
            // quieto junto a la cámara (ver `terraza`).
            if perfil.activo {
                if !perfil.en_camara {
                    bitacora.anotar(
                        if perfil.junto_a_la_camara() {
                            "No hay nada que pulsar. Quédate quieto junto a ella."
                        } else {
                            "Desde aquí no se ve nada. La cámara está más adentro."
                        }
                        .into(),
                    );
                }
                return;
            }
            // Solo se pasa al círculo de los árboles desde una cámara que
            // el narrador ya sepa usar. Las de las grietas están abajo.
            let camara = camara_aqui(&mundo.0, juego.partida.mundo.zona.as_deref()).filter(|c| {
                mundo
                    .0
                    .region_de_zona(&c.zona)
                    .is_none_or(|r| r.vista != progresion::Vista::Perfil)
            });
            let abierta = camara.filter(|c| camara_abierta(c, &juego.partida));
            if let Some(cerrada) = camara.filter(|_| abierta.is_none() && !depurar.0) {
                bitacora.anotar(format!(
                    "{}: todavía no sabes mirar por ella.",
                    cerrada.nombre()
                ));
            } else if abierta.is_some() || depurar.0 {
                *vista = Vista::Acoplado;
                paneles.cuaderno = false;
                // La mirada sube sin corte: el mapa se encoge hasta ser una hoja
                // sobre la mesa y solo entonces la cámara se inclina, hasta
                // donde la deducción ya abrió.
                t.actual = 0.0;
                t.objetivo = 0.0;
                altura.s = 0.0;
                altura.subiendo = true;
                // También en modo de pruebas: los saltos de círculo se piden
                // con las teclas, no llegan solos.
                // Cada cámara deja mirar hasta su círculo.
                let tope = abierta.map_or(2.0, |c| f32::from(c.circulo));
                altura.meta = circulo_maximo(&juego, &Depurar(false)).min(tope).min(2.0);
                mirada.desde = juego.partida.segundos;
                mirada.baliza = None;
                mirada.visor = None;
                mirada.senalado = None;
                mirada.dada = false;
                // En pruebas se mira por la cámara que haya, abierta o no.
                mirada.camara = camara.map(|c| c.id.clone());
                bitacora.anotar("Te asomas. Mirar cuesta; pensar, no.".into());
            } else {
                bitacora
                    .anotar("Desde aquí no se pasa al otro lado. Hace falta una cámara.".into());
            }
        }
        Vista::Acoplado
            if altura.subiendo
                && (pulsadas.una(KeyCode::KeyQ) || pulsadas.una(KeyCode::Escape)) =>
        {
            // La vuelta también es continua: la cámara se endereza y baja.
            // Se está otra vez en el Valle cuando toca el mapa.
            altura.subiendo = false;
            bitacora.anotar("Vuelves. La cámara cae a plomo sobre el mapa.".into());
        }
        _ => {}
    }
}

pub(crate) fn caminar(
    teclado: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    vista: Res<Vista>,
    paneles: Res<Paneles>,
    mapa: Res<MapaDelValle>,
    mut juego: ResMut<Juego>,
    mut bitacora: ResMut<Bitacora>,
    mut dialogo: ResMut<Dialogo>,
    perfil: Res<crate::grieta::Perfil>,
    mut hojas: ResMut<crate::hojas::Hojas>,
    (tercera, mut ademan, cuerpos): (
        Res<crate::tercera::Tercera>,
        ResMut<crate::ademanes::Ademan>,
        Res<crate::vecindario::Cuerpos>,
    ),
    mut estorbo: Local<f32>,
    mut narrador: Query<(&mut Transform, &mut Figura), With<Narrador>>,
) {
    // Con el cuaderno abierto, las teclas de andar recorren las fichas; y
    // quien está abajo, en una grieta, no se mueve de la boca en el mapa.
    if *vista != Vista::Valle
        || leyendo_balance(&vista, &paneles)
        || paneles.cuaderno
        || perfil.ocupado()
        || hojas.cambiando()
        || perfil.en_capsula
    {
        // Quien anda en el cuaderno no está esperando: eso empieza después.
        if *vista == Vista::Valle && paneles.cuaderno && juego.partida.mundo.quieto_segundos > 0.0 {
            juego.partida.mundo.quieto_segundos = 0.0;
        }
        return;
    }
    let mapa = &mapa.0;
    let Ok((mut tr, mut figura)) = narrador.single_mut() else {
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
    if hojas.sin_soltar() {
        if d == Vec2::ZERO {
            hojas.solto();
        }
        d = Vec2::ZERO;
    }
    // Con la mano en una puerta no se anda; y camino de un tablero, anda
    // solo, por la ruta que ya se ha buscado.
    if ademan.sujeta() {
        d = Vec2::ZERO;
    }
    let guia = ademan.guia().filter(|_| d == Vec2::ZERO);
    if let Some(falta) = guia {
        d = falta;
    }
    let quieto = d == Vec2::ZERO;
    figura.reloj += time.delta_secs();
    if figura.andando == quieto {
        figura.andando = !quieto;
        figura.reloj = 0.0;
        if !quieto {
            // Cada vez que echa a andar empieza el paso por el principio.
            figura.andado = 0.0;
        }
    }
    if !quieto {
        // Con la cámara girada, arriba es lo que ella tiene delante.
        figura.rumbo = match guia {
            Some(falta) => falta.normalize_or_zero(),
            None => tercera.rumbo(d.normalize()),
        };
        figura
            .mirada
            .girar((d.x, d.y), GIRA_EN_S, time.delta_secs());
    }
    // Coge el paso al arrancar y lo suelta al parar: no sale ni se queda
    // clavado de golpe.
    let dt = time.delta_secs().min(PASO_MAXIMO_S);
    figura.brio = crate::andar::brio(figura.brio, !quieto, dt);
    figura.avanza = false;
    if figura.brio > 0.0 {
        // Un eje cada vez, para resbalar a lo largo de los muros en vez de
        // quedarse pegado a ellos.
        // El paso depende del tiempo, no de los cuadros: con render lento el
        // narrador anda igual de rápido, y `andar` lo trocea para no
        // atravesar nada. El tope solo evita un salto tras una pausa larga.
        let mut paso = figura.rumbo * VELOCIDAD_NARRADOR * figura.brio * dt;
        if let Some(falta) = guia {
            // Hasta el punto justo, sin pasarse.
            paso = paso.clamp_length_max(falta.length());
        }
        let origen = tr.translation.truncate();
        // A la gente no se la atraviesa: se la rodea. Donde no hay por dónde
        // (un pasillo, entre dos muebles), al insistir deja pasar.
        let gente: Vec<Vec2> = if *estorbo < DEJA_PASAR_S {
            cuerpos
                .todos()
                .filter(|c| !en_una_puerta(mapa, *c))
                .map(|c| a_mundo(mapa, c))
                .collect()
        } else {
            Vec::new()
        };
        let mut destino = andar_entre(mapa, &gente, origen, paso);
        // Con la cápsula cerrada no se sale de ella.
        if crate::hojas::encerrado(&juego.partida)
            && hojas.dentro_de_la_capsula(a_px(mapa, origen))
            && !hojas.dentro_de_la_capsula(a_px(mapa, destino))
        {
            destino = origen;
        }
        let avance = destino.distance(origen);
        // Contra un muro no se patalea.
        figura.avanza = avance > paso.length() * 0.2;
        let junto_a_alguien = cuerpos
            .todos()
            .any(|c| a_mundo(mapa, c).distance(destino) < ENTRE_DOS + 8.0);
        if !junto_a_alguien {
            *estorbo = 0.0;
        } else if !figura.avanza && !quieto {
            *estorbo += dt;
        }
        figura.andado += avance;
        tr.translation.x = destino.x;
        tr.translation.y = destino.y;
    }
    // Esperar también es actuar: el guion puede pedir quedarse quieto.
    // Leer lo que se dice todavía no es quedarse callado.
    if !quieto {
        juego.partida.mundo.quieto_segundos = 0.0;
    } else if dialogo.cola.is_empty() {
        juego.partida.quedarse_quieto(time.delta_secs());
    }

    // Quien echa a andar deja de mirar por la cubierta.
    if !quieto && hojas.mira_afuera() {
        hojas.volver_adentro();
    }
    let (x, y) = a_px(mapa, tr.translation.truncate());
    // Mirando lo de fuera desde la cápsula, lo que cuenta es lo de fuera.
    let zona = if hojas.mira_afuera() {
        Some("sala")
    } else {
        crate::regreso::zona_en(&juego.partida, mapa, (x, y))
    };
    // Un sitio cerrado no cuenta como estar en él: solo se lee por qué.
    let cerrada = zona.and_then(|z| crate::puertas::no_se_entra(&juego.partida, z));
    let zona = zona.filter(|_| cerrada.is_none());
    if zona != juego.partida.mundo.zona.as_deref() {
        if let Some(dice) = cerrada {
            bitacora.anotar(dice.to_owned());
            ademan.cuando_se_pare("nuca", None);
        }
        let sucesos = juego.partida.mover_a(zona);
        contar(
            &juego.partida,
            mapa,
            sucesos,
            &mut bitacora,
            &mut dialogo,
            None,
        );
    }
}

/// Las teclas con las que se mueve la mirada dentro de una cámara.
const TECLAS_DE_MIRAR: [KeyCode; 6] = [
    KeyCode::ArrowLeft,
    KeyCode::ArrowRight,
    KeyCode::Digit0,
    KeyCode::Digit1,
    KeyCode::Digit2,
    KeyCode::Digit3,
];

/// La regla de las cámaras: el tiempo del Valle solo corre mientras se
/// mira o se actúa (la mirada sube, baja o cambia de círculo). Quieto,
/// pensando, no pasa nada abajo.
fn cuesta_mirar(altura: f32, circulo: f32, hacia: f32, actua: bool) -> bool {
    altura < 1.0 || (circulo - hacia).abs() > 0.005 || actua
}

fn correr_el_reloj(
    time: Res<Time>,
    vista: Res<Vista>,
    t: Res<Transicion>,
    altura: Res<Altura>,
    teclado: Res<ButtonInput<KeyCode>>,
    reloj: Res<Reloj>,
    mapa: Res<MapaDelValle>,
    mut juego: ResMut<Juego>,
    mut mirada: ResMut<Mirada>,
    mut bitacora: ResMut<Bitacora>,
    mut dialogo: ResMut<Dialogo>,
    mut paneles: ResMut<Paneles>,
    (perfil, espera, portada): (
        Res<crate::grieta::Perfil>,
        Res<crate::esperar::Espera>,
        Res<crate::portada::Portada>,
    ),
) {
    // Mientras se llega al Valle, el aire se mueve pero los días no pasan.
    if portada.activa() {
        return;
    }
    // Dentro de una cámara de grieta el tiempo lo lleva ella (`terraza`).
    if perfil.en_camara {
        return;
    }
    // El balance detiene el mundo hasta que el jugador lo lee.
    if reloj.en_pausa || leyendo_balance(&vista, &paneles) || juego.partida.terminada() {
        return;
    }
    // Dentro de la cápsula el calendario del Valle no va con este reloj.
    if crate::circulos::dentro_de_la_capsula(&juego.partida) {
        return;
    }
    // Con la agenda abierta, o eligiendo a quién buscar, el Valle espera:
    // pensar el día no lo gasta.
    if paneles.cuaderno && [crate::agenda::HOJA, crate::buscar::HOJA].contains(&paneles.hoja) {
        return;
    }
    let ritmo = MINUTOS_POR_SEGUNDO * 60.0;
    let por_segundo = match *vista {
        // Con un globo abierto el reloj se frena para dejar leer.
        Vista::Valle if !dialogo.cola.is_empty() => ritmo * FRENO_CON_DIALOGO,
        // Quien deja pasar el rato lo ve correr.
        Vista::Valle => ritmo * espera.factor(),
        // Acoplado, mirar cuesta: el Valle corre al menos al factor del
        // círculo, pero solo mientras se mueve la mirada. Pensar no cuesta.
        Vista::Acoplado
            if cuesta_mirar(
                altura.s,
                t.actual,
                t.objetivo,
                teclado.any_pressed(TECLAS_DE_MIRAR),
            ) =>
        {
            ritmo.max(t.parametros().factor_acoplamiento)
        }
        Vista::Acoplado => 0.0,
    };
    let sucesos = juego.partida.avanzar(time.delta_secs_f64() * por_segundo);
    if *vista == Vista::Acoplado {
        // Mirando no hay paneles, pero la baliza avisa de lo que se pierde.
        let perdido = sucesos.iter().rev().find_map(|s| match s {
            Suceso::Perdido { evento } => Some(evento),
            _ => None,
        });
        if let Some(n) = perdido.and_then(|id| {
            let notas = juego.partida.notas.iter().rev();
            notas
                .take(40)
                .find(|n| &n.evento == id && !n.texto.is_empty())
        }) {
            let quien = if n.quien.is_empty() {
                String::new()
            } else {
                format!("{}: ", nombre(&n.quien))
            };
            mirada.baliza = Some((format!("{quien}{}", entre_comillas(&n.texto)), 7.0));
        }
    }
    if juego.partida.terminada() {
        bitacora.anotar("Se acabaron las semanas de este círculo.".into());
    }
    contar(
        &juego.partida,
        &mapa.0,
        sucesos,
        &mut bitacora,
        &mut dialogo,
        Some(&mut paneles),
    );
}

/// Lo más que se arrima el narrador a alguien, en px.
const ENTRE_DOS: f32 = 20.0;
/// Lo que hay que insistir contra quien cierra el único paso, en segundos.
const DEJA_PASAR_S: f32 = 0.7;

/// Si alguien está en el paso de una puerta. Ahí no estorba: quien la
/// rodeara acabaría contra la fachada, sin poder entrar.
fn en_una_puerta(mapa: &Mapa, quien: (f32, f32)) -> bool {
    mapa.datos.puertas.iter().any(|p| {
        [(p.x, p.y), p.umbral]
            .iter()
            .any(|(x, y)| (x - quien.0).hypot(y - quien.1) < ENTRE_DOS + 4.0)
    })
}

#[cfg(test)]
fn andar(mapa: &Mapa, desde: Vec2, paso: Vec2) -> Vec2 {
    andar_entre(mapa, &[], desde, paso)
}

/// Da un paso por el mapa sin atravesar nada: avanza en tramos más cortos
/// que media celda y, en cada uno, un eje cada vez, para resbalar a lo largo
/// de los muros en vez de quedarse pegado a ellos.
///
/// Tampoco pisa a la gente (`cuerpos`, en px del mundo): quien da con alguien
/// le da la vuelta. Si ya están encimados, solo se puede ir hacia fuera.
fn andar_entre(mapa: &Mapa, cuerpos: &[Vec2], desde: Vec2, paso: Vec2) -> Vec2 {
    let se_pisa = |p: Vec2| {
        let (x, y) = a_px(mapa, p);
        mapa.caminable(x, y)
    };
    let hay_sitio = |de: Vec2, a: Vec2| {
        cuerpos.iter().all(|c| {
            let queda = c.distance(a);
            queda >= ENTRE_DOS || queda > c.distance(de)
        })
    };
    let tramos = (paso.length() / (CELDA_PX as f32 / 2.0)).ceil().max(1.0) as usize;
    let tramo = paso / tramos as f32;
    let mut p = desde;
    for _ in 0..tramos {
        let de = p;
        let libre = |a: Vec2| se_pisa(a) && hay_sitio(de, a);
        // Con alguien delante, el tramo entero se gira hacia su costado.
        if !hay_sitio(p, p + tramo)
            && let Some(c) = cuerpos
                .iter()
                .min_by(|a, b| a.distance(p).total_cmp(&b.distance(p)))
        {
            let hacia = (*c - p).normalize_or_zero();
            let costado = hacia.perp();
            let lado = if costado.dot(tramo) < 0.0 { -1.0 } else { 1.0 };
            // Un poco hacia fuera: la vuelta es redonda.
            let vuelta = (costado * lado - hacia * 0.2) * tramo.length();
            if libre(p + vuelta) {
                p += vuelta;
            }
            continue;
        }
        for eje in [Vec2::X, Vec2::Y] {
            let avance = tramo * eje;
            if avance == Vec2::ZERO {
                continue;
            }
            if libre(p + avance) {
                p += avance;
            } else if let Some(lado) = rodeo(&libre, p, avance) {
                // Una esquina: en vez de clavarse, se escurre hacia el hueco.
                p += lado;
            }
        }
    }
    p
}

/// Si el paso choca con una esquina y a menos de celda y media de lado el
/// camino está libre, devuelve el pasito lateral que lleva hacia el hueco.
fn rodeo(libre: &impl Fn(Vec2) -> bool, p: Vec2, avance: Vec2) -> Option<Vec2> {
    let lateral = avance.perp().normalize_or_zero();
    let largo = avance.length();
    let adelante = avance.normalize_or_zero() * CELDA_PX as f32;
    for lejos in [
        CELDA_PX as f32 * 0.5,
        CELDA_PX as f32,
        CELDA_PX as f32 * 1.5,
    ] {
        for signo in [1.0, -1.0] {
            let lado = lateral * signo;
            // Hay hueco si, corrido de lado, se puede avanzar una celda, y
            // el pasito lateral también se pisa.
            if libre(p + lado * lejos + adelante)
                && libre(p + lado * lejos)
                && libre(p + lado * largo)
            {
                return Some(lado * largo);
            }
        }
    }
    None
}

/// Lo que el guion apunta en una zona pero solo ocurre dentro de su cámara.
const LO_MARCA_LA_CAMARA: [&str; 1] = ["se_acabo_la_vela"];

/// Lo que el narrador puede mirar ahora mismo. Un rincón del mapa pide,
/// además de estar en su zona, acercarse a él.
/// `dentro` son las casas cuando se está bajo techo: lo que en la zona de
/// una casa se hace en la calle (su portón) no se ofrece en la cocina.
pub(crate) fn a_mano<'a>(
    partida: &'a Partida,
    mapa: &Mapa,
    (x, y): (f32, f32),
    dentro: Option<&yssa_core::casas::Casas>,
) -> Option<&'a str> {
    let zona = partida.mundo.zona.as_deref().unwrap_or_default();
    partida
        .al_alcance()
        .into_iter()
        .filter(|id| !dentro.is_some_and(|casas| casas.es_de_la_calle(zona, id)))
        // Lo que se mide en el banco del laboratorio no se hace de una tecla.
        .filter(|id| !crate::banco::es_del_banco(id))
        // Lo que no tiene vuelta lleva su propia tecla y se pregunta antes.
        .filter(|id| !crate::desvios::es_desvio(partida, id))
        // Ni lo que se dice con la matriz de luces de la cápsula.
        .filter(|id| !crate::matriz::es_de_la_matriz(id))
        // Ni lo que la agenda del ensayo cuenta por horas.
        .filter(|id| !crate::agenda::es_tarea(id))
        // Ni lo que se mira por la cubierta de la cápsula.
        .filter(|id| !crate::contemplar::es_de_la_cubierta(partida, id))
        // Ni lo que solo puede pasar dentro de una cámara: lo marca ella.
        .filter(|id| !LO_MARCA_LA_CAMARA.contains(id))
        .find(|id| mapa.rincon(id).is_none() || mapa.alcanza_rincon(id, x, y))
}

fn explorar(
    pulsadas: Res<crate::teclas::Pulsadas>,
    vista: Res<Vista>,
    mapa: Res<MapaDelValle>,
    narrador: Query<&Transform, With<Narrador>>,
    mut juego: ResMut<Juego>,
    mut bitacora: ResMut<Bitacora>,
    mut dialogo: ResMut<Dialogo>,
    mut paneles: ResMut<Paneles>,
    perfil: Res<crate::grieta::Perfil>,
    (hojas, interiores): (Res<crate::hojas::Hojas>, Res<crate::interiores::Interiores>),
    mut avisado: Local<Option<String>>,
) {
    // Con alguien hablando, E no hace lo siguiente de la lista sin querer.
    if *vista != Vista::Valle
        || leyendo_balance(&vista, &paneles)
        || paneles.cuaderno
        || perfil.ocupado()
        || perfil.en_capsula
        || !dialogo.vacio()
        || !pulsadas.una(KeyCode::KeyE)
    {
        return;
    }
    let Ok(tr) = narrador.single() else {
        return;
    };
    let aqui = a_px(&mapa.0, tr.translation.truncate());
    // Junto a una boca, la acción es bajar por ella.
    if perfil.boca_cerca(aqui) {
        return;
    }
    let dentro = hojas.bajo_techo().then_some(&interiores.casas);
    let Some(id) = a_mano(&juego.partida, &mapa.0, aqui, dentro).map(str::to_owned) else {
        return;
    };
    let que = juego
        .partida
        .guion
        .descubrimientos
        .iter()
        .find(|d| d.id == id)
        .map(|d| a_la_vista(&d.que))
        .unwrap_or_default();
    // Lo que acaba la historia se pide dos veces.
    if juego.partida.es_un_final(&id) && avisado.as_deref() != Some(id.as_str()) {
        dialogo.cola.push((
            String::new(),
            format!("{que} De esto no se vuelve. Si es lo que quieres, otra vez E."),
        ));
        *avisado = Some(id);
        return;
    }
    *avisado = None;
    let sucesos = juego.partida.explorar(&id);
    dialogo.cola.push((String::new(), que));
    contar(
        &juego.partida,
        &mapa.0,
        sucesos,
        &mut bitacora,
        &mut dialogo,
        Some(&mut paneles),
    );
}

/// La tecla de hacer: lo de cada día. Un quehacer del narrador, un rato con
/// quien tenga al lado o el momento que toca de la historia de alguien.
/// Cuesta su rato, como todo.
pub(crate) fn hacer_lo_de_cada_dia(
    pulsadas: Res<crate::teclas::Pulsadas>,
    vista: Res<Vista>,
    mapa: Res<MapaDelValle>,
    mut juego: ResMut<Juego>,
    mut bitacora: ResMut<Bitacora>,
    mut dialogo: ResMut<Dialogo>,
    mut paneles: ResMut<Paneles>,
    perfil: Res<crate::grieta::Perfil>,
    vida: Res<crate::vida::VidaDelValle>,
    rutinas: Res<crate::vecindario::RutinasDelValle>,
    oficio: Res<crate::oficio::OficioDelValle>,
    interiores: Res<crate::interiores::Interiores>,
    narrador: Query<&Transform, With<Narrador>>,
) {
    if *vista != Vista::Valle
        || leyendo_balance(&vista, &paneles)
        || paneles.cuaderno
        || perfil.ocupado()
        || perfil.en_capsula
        || !dialogo.vacio()
        || juego.partida.terminada()
        || !pulsadas.una(TECLA_DE_HACER)
    {
        return;
    }
    // Lo que hay justo delante (una mata, un bancal) va antes que lo del
    // sitio entero.
    let aqui = narrador
        .single()
        .map(|t| a_px(&mapa.0, t.translation.truncate()))
        .unwrap_or_default();
    // En el regreso no queda nada de lo de cada día de antes: lo que se
    // cuida es el brote, y lo hace él (`brote::cuidar`).
    if crate::regreso::es(&juego.partida) {
        return;
    }
    // Lo prometido va antes que todo lo demás: lo abre `promesas.rs`.
    if crate::promesas::a_mano(&juego.partida).is_some() {
        return;
    }
    // En el laboratorio, el banco de medir: se abre como una hoja más.
    if crate::banco::a_mano(&juego.partida) {
        paneles.abrir_por(crate::banco::HOJA);
        return;
    }
    // En la cápsula, la matriz de luces: otra hoja más.
    if crate::matriz::a_mano(&juego.partida) {
        paneles.abrir_por(crate::matriz::HOJA);
        return;
    }
    // Delante del banco de una casa, lo que en él se hace: quien se ha
    // acercado al banco viene a eso, haya quien haya en la casa.
    if let Some(receta) =
        crate::interiores::en_el_banco(&juego.partida, &interiores, &oficio.0, &vida.0, aqui)
    {
        let id = receta.id.clone();
        if let Ok(sucesos) = crate::oficio::fabricar(
            &id,
            &oficio.0,
            &vida.0,
            &mut juego.partida,
            &mut bitacora,
            &mut dialogo,
        ) {
            contar(
                &juego.partida,
                &mapa.0,
                sucesos,
                &mut bitacora,
                &mut dialogo,
                Some(&mut paneles),
            );
        }
        return;
    }
    // Si no, en una casa o en un puesto, lo que se trata con su gente.
    if let Some(trato) = crate::interiores::a_mano(&juego.partida, &interiores, aqui) {
        let sucesos = crate::interiores::hacer(
            &trato,
            &interiores,
            &mut juego.partida,
            &mut bitacora,
            &mut dialogo,
        );
        contar(
            &juego.partida,
            &mapa.0,
            sucesos,
            &mut bitacora,
            &mut dialogo,
            Some(&mut paneles),
        );
        return;
    }
    if let Some(faena) = crate::oficio::a_mano(&juego.partida, &oficio.0, aqui) {
        let sucesos = crate::oficio::hacer(
            &faena,
            &oficio.0,
            &vida.0,
            &mut juego.partida,
            &mut bitacora,
            &mut dialogo,
        );
        contar(
            &juego.partida,
            &mapa.0,
            sucesos,
            &mut bitacora,
            &mut dialogo,
            Some(&mut paneles),
        );
        return;
    }
    let Some(oferta) = crate::vida::a_mano(&juego.partida, &vida.0, &rutinas.0) else {
        return;
    };
    let sucesos = crate::vida::hacer(
        &oferta,
        &vida.0,
        &rutinas.0,
        &mut juego.partida,
        &mut bitacora,
        &mut dialogo,
    );
    contar(
        &juego.partida,
        &mapa.0,
        sucesos,
        &mut bitacora,
        &mut dialogo,
        Some(&mut paneles),
    );
}

/// Lo que da mirar por una cámara: el descubrimiento del guion que lleva
/// su mismo id, si ya está al alcance. Marca la cámara como hecha, entrega
/// su ficha y cobra lo que el guion diga.
fn dar_lo_de_la_camara(partida: &mut Partida, camara: &str) -> Vec<Suceso> {
    partida.explorar(camara)
}

/// Mirar da algo: al terminar de subir, el visor enseña lo que cambió entre
/// la placa vieja y la de hoy, y deja una ficha. Una vez por mirada.
fn recompensa_de_mirar(
    time: Res<Time>,
    vista: Res<Vista>,
    altura: Res<Altura>,
    mapa: Res<MapaDelValle>,
    mut commands: Commands,
    mut juego: ResMut<Juego>,
    mut mirada: ResMut<Mirada>,
    mut bitacora: ResMut<Bitacora>,
    mut dialogo: ResMut<Dialogo>,
    mut paneles: ResMut<Paneles>,
    progresion: Res<ProgresionDelValle>,
    personas: Query<
        (Entity, &Transform),
        (
            With<crate::persona::Persona>,
            Without<Tiembla>,
            Without<Aro>,
        ),
    >,
    mut tiembla: Query<(&mut Transform, &Tiembla), Without<Aro>>,
    mut aro: Query<(&mut Transform, &mut Visibility), With<Aro>>,
) {
    let mirando = *vista == Vista::Acoplado && altura.subiendo && altura.s >= 1.0;
    if let Some((_, resta)) = &mut mirada.visor {
        *resta -= time.delta_secs();
        if *resta <= 0.0 || !mirando {
            mirada.visor = None;
        }
    }
    // La copa que tiembla: salta el ancho de un dedo entre las dos placas.
    if tiembla.is_empty() {
        let sitio = SITIO_QUE_TIEMBLA;
        if let Some((e, tr)) = personas.iter().min_by(|a, b| {
            let d = |t: &Transform| t.translation.distance_squared(sitio);
            d(a.1).total_cmp(&d(b.1))
        }) {
            commands.entity(e).insert(Tiembla {
                base: tr.translation,
            });
        }
    }
    let salto = mirada.visor.is_some()
        && mirada.senalado.is_some()
        && (time.elapsed_secs() * 1.1) as u32 % 2 == 1;
    for (mut tr, t) in &mut tiembla {
        let x = t.base.x + if salto { 0.05 } else { 0.0 };
        if tr.translation.x != x {
            tr.translation.x = x;
        }
    }
    // El aro: se ve mientras dura el visor, sobre lo que cambió, y late.
    if let Ok((mut tr, mut v)) = aro.single_mut() {
        match mirada.senalado.filter(|_| mirada.visor.is_some()) {
            Some(sitio) => {
                // Sobre la persona más cercana a ese sitio.
                let centro = personas
                    .iter()
                    .map(|(_, t)| t.translation)
                    .chain(tiembla.iter().map(|(_, t)| t.base))
                    .min_by(|a, b| {
                        a.distance_squared(sitio)
                            .total_cmp(&b.distance_squared(sitio))
                    })
                    .unwrap_or(sitio);
                let late = 1.0 + 0.12 * (time.elapsed_secs() * 3.0).sin();
                tr.translation = Vec3::new(centro.x, 1.9, centro.z);
                tr.scale = Vec3::splat(late);
                *v = Visibility::Inherited;
            }
            None => *v = Visibility::Hidden,
        }
    }
    if !mirando || mirada.dada {
        return;
    }
    // Mirar también es quedarse quieto (la tercera mirada lo pide).
    juego.partida.mundo.quieto_segundos += time.delta_secs();
    let Some(camara) = mirada
        .camara
        .as_deref()
        .and_then(|id| progresion.0.camaras.iter().find(|c| c.id == id))
    else {
        return;
    };
    // Al terminar de subir, el visor dice lo que se ve desde esta cámara.
    mirada.dada = true;
    mirada.visor = Some((camara.se_ve.clone(), 14.0));
    mirada.senalado = None;
    let sucesos = dar_lo_de_la_camara(&mut juego.partida, &camara.id);
    contar(
        &juego.partida,
        &mapa.0,
        sucesos,
        &mut bitacora,
        &mut dialogo,
        Some(&mut paneles),
    );
}

/// Si la llave de este círculo abre otro.
fn abre_algo(partida: &Partida) -> bool {
    partida.guion.llave.abre > partida.guion.circulo
}

/// Convierte sucesos en notas al margen y en diálogo ambiental.
pub(crate) fn contar(
    partida: &Partida,
    mapa: &Mapa,
    sucesos: Vec<Suceso>,
    bitacora: &mut Bitacora,
    dialogo: &mut Dialogo,
    paneles: Option<&mut Paneles>,
) {
    anotar_sucesos(partida, mapa, &sucesos, bitacora);
    encolar_dialogos(partida, &sucesos, dialogo);
    if let Some(paneles) = paneles {
        if sucesos.iter().any(|s| matches!(s, Suceso::LlaveLista)) {
            paneles.cuaderno = false;
            // En el último círculo no se abre nada: si nadie dice nada, no hay
            // página que leer, solo quedarse.
            if abre_algo(partida) || sucesos.iter().any(|s| matches!(s, Suceso::Escena { .. })) {
                // Las líneas de la escena se leen en la pantalla de apertura, no en globos.
                paneles.apertura = Some(texto_apertura(partida, &sucesos));
                dialogo.cola.clear();
            }
        }
        for s in sucesos {
            if let Suceso::SemanaCerrada(b) = s {
                paneles.balances.push(b);
            }
        }
    }
}

pub(crate) fn nombre(quien: &str) -> String {
    let mut c = quien.chars();
    match c.next() {
        Some(p) => p.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

fn anotar_sucesos(partida: &Partida, mapa: &Mapa, sucesos: &[Suceso], bitacora: &mut Bitacora) {
    let evento = |id: &str| partida.guion.eventos.iter().find(|e| e.id == id);
    let mut fichas: Vec<&str> = Vec::new();
    for s in sucesos {
        match s {
            Suceso::Aviso { evento: id } => {
                if let Some(e) = evento(id) {
                    bitacora.suena.push(Efecto::Aviso);
                    let lugar = mapa.nombre_de_zona(&e.lugar);
                    let plazo = texto_plazo(e.ventana_min);
                    match &e.aviso {
                        Some(l) => bitacora.anotar(format!(
                            "{}: {} ({lugar}, {plazo})",
                            nombre(&l.quien),
                            entre_comillas(&l.texto)
                        )),
                        None => bitacora.anotar(format!("Te esperan en {lugar} ({plazo}).")),
                    }
                }
            }
            Suceso::Atendido { evento: id, .. } => {
                if let Some(e) = evento(id) {
                    bitacora.anotar(format!(
                        "Llegaste a tiempo: {}.",
                        mapa.nombre_de_zona(&e.lugar)
                    ));
                }
            }
            Suceso::Perdido { evento: id } => {
                if let Some(e) = evento(id) {
                    bitacora.suena.push(Efecto::Perdido);
                    bitacora.anotar(format!("Pasó sin ti: {}.", mapa.nombre_de_zona(&e.lugar)));
                }
            }
            Suceso::FichaNueva { ficha } => fichas.push(ficha),
            Suceso::TiempoPasado { minutos } => {
                bitacora.anotar(format!("Te sentaste. {}", texto_pasado(*minutos as u32)));
            }
            Suceso::LlaveLista => {
                bitacora.anotar(
                    if abre_algo(partida) {
                        "Las piezas encajan: algo se puede abrir."
                    } else {
                        "Las piezas encajan."
                    }
                    .into(),
                );
            }
            Suceso::Releida { relectura } => {
                if let Some(r) = partida.guion.relecturas.iter().find(|r| r.id == *relectura) {
                    bitacora.anotar(format!(
                        "{} la releyó. Ya no está a lápiz: es prueba.\nAl pie, con su letra: {}",
                        nombre(&r.con),
                        entre_comillas(&r.anotacion)
                    ));
                }
            }
            Suceso::NoEsParaMi { .. }
            | Suceso::Atadas { .. }
            | Suceso::NoEncajan { .. }
            | Suceso::Escena { .. }
            | Suceso::Descubrimiento { .. }
            | Suceso::SemanaCerrada(_) => {}
        }
    }
    // Las fichas se anuncian de una en una: solo la última; el resto espera
    // en el cuaderno.
    if let Some(f) = fichas
        .last()
        .and_then(|id| partida.guion.fichas.iter().find(|f| f.id == *id))
    {
        let nota = nota_de_ficha(f, fichas.len() - 1);
        bitacora.anotar_ficha(nota);
    }
}

fn encolar_dialogos(partida: &Partida, sucesos: &[Suceso], dialogo: &mut Dialogo) {
    let g = &partida.guion;
    for s in sucesos {
        let lineas: &[guion::Linea] = match s {
            Suceso::Escena { escena }
            | Suceso::Atendido {
                escena: Some(escena),
                ..
            } => g
                .escenas
                .iter()
                .find(|e| e.id == *escena)
                .map(|e| e.lineas.as_slice())
                .unwrap_or_default(),
            Suceso::Releida { relectura } => g
                .relecturas
                .iter()
                .find(|r| r.id == *relectura)
                .map(|r| r.lineas.as_slice())
                .unwrap_or_default(),
            Suceso::NoEsParaMi { quien } => g
                .no_es_para_mi
                .iter()
                .find(|l| l.quien == *quien)
                .map(std::slice::from_ref)
                .unwrap_or_default(),
            _ => &[],
        };
        for l in lineas {
            // De la acotación se lee lo que se ve; lo que dirige la cámara
            // o al jugador es para quien hace el juego.
            if let Some(a) = l.ambiente() {
                dialogo.cola.push((String::new(), a));
            }
            dialogo.cola.push((nombre(&l.quien), l.texto.clone()));
        }
    }
}

fn pasar_dialogo(
    time: Res<Time>,
    pulsadas: Res<crate::teclas::Pulsadas>,
    vista: Res<Vista>,
    paneles: Res<Paneles>,
    perfil: Res<crate::grieta::Perfil>,
    portada: Res<crate::portada::Portada>,
    mut dialogo: ResMut<Dialogo>,
) {
    // Acoplado no se ven globos: lo que se dijo espera a la vuelta. En la
    // portada, tampoco.
    if *vista != Vista::Valle || portada.activa() {
        return;
    }
    // Con la apertura o un balance delante nadie lee globos: lo que se
    // diga espera a que el jugador vuelva a tener el mando.
    if dialogo.cola.is_empty() || leyendo_balance(&vista, &paneles) {
        dialogo.restante = SEGUNDOS_POR_LINEA;
        return;
    }
    dialogo.restante -= time.delta_secs();
    // En el cuaderno, Enter ata fichas: no salta líneas.
    // Abajo, de perfil, la barra espaciadora es saltar: allí solo pasa Enter.
    let pasa = pulsadas.una(KeyCode::Enter) || (!perfil.activo && pulsadas.una(KeyCode::Space));
    if dialogo.restante <= 0.0 || (pasa && !paneles.cuaderno) {
        dialogo.pasar();
    }
}

/// Las fichas del cuaderno: la más nueva arriba.
fn fichas_del_cuaderno(p: &Partida) -> Vec<&guion::Ficha> {
    p.fichas_por_recientes()
}

/// Cada intento de atar es un rato de mesa: cuesta una hora del Valle.
const SEGUNDOS_POR_ATAR: f64 = 3600.0;

fn teclas_de_paneles(
    pulsadas: Res<crate::teclas::Pulsadas>,
    vista: Res<Vista>,
    mapa: Res<MapaDelValle>,
    mut juego: ResMut<Juego>,
    mut bitacora: ResMut<Bitacora>,
    mut dialogo: ResMut<Dialogo>,
    mut paneles: ResMut<Paneles>,
    (vida, rutinas, oficio): (
        Res<crate::vida::VidaDelValle>,
        Res<crate::vecindario::RutinasDelValle>,
        Res<crate::oficio::OficioDelValle>,
    ),
) {
    if *vista != Vista::Valle {
        return;
    }
    if paneles.apertura.is_some() {
        if pulsadas.una(KeyCode::Enter) {
            paneles.apertura = None;
        }
        return;
    }
    if !paneles.balances.is_empty() {
        if pulsadas.una(KeyCode::Enter) {
            // Si volviste tras varias semanas, se leen todas de una vez.
            paneles.balances.clear();
        }
        return;
    }
    if juego.partida.terminada() {
        // Fin del tramo: no hay derrota. La temporada sigue, y cuesta.
        if pulsadas.una(KeyCode::Enter) {
            juego.partida.seguir_otra_semana();
            paneles.cuaderno = false;
            bitacora.anotar("La temporada sigue. Cada semana de más se nota en casa.".into());
        }
        return;
    }
    if pulsadas.una(KeyCode::Tab) {
        paneles.cuaderno = !paneles.cuaderno;
        paneles.cabo = None;
        paneles.aviso.clear();
        // Se abre por la ficha más nueva.
        paneles.cursor = 0;
        // Al banco de medir no se llega con Tab: hay que estar delante.
        if [
            crate::banco::HOJA,
            crate::matriz::HOJA,
            crate::agenda::HOJA,
            crate::capsula::HOJA,
            crate::buscar::HOJA,
        ]
        .contains(&paneles.hoja)
        {
            paneles.hoja = 0;
        }
        // Si lo que toca se hace aquí, se abre por esa ficha.
        if paneles.cuaderno
            && let Some(toca) = crate::objetivo::ficha_que_toca(&juego.partida)
            && let Some(i) = fichas_del_cuaderno(&juego.partida)
                .iter()
                .position(|f| f.id == toca)
        {
            paneles.hoja = 0;
            paneles.cursor = i;
        }
    }
    if !paneles.cuaderno {
        return;
    }
    if paneles.hoja == crate::matriz::HOJA {
        // En la matriz de luces las teclas las lleva ella.
        return;
    }
    if paneles.hoja == crate::banco::HOJA {
        // En el banco no se pasa de hoja: arriba y abajo, lo que hacer.
        let cuantas = crate::banco::cuantas(&juego.partida).max(1);
        paneles.cursor = paneles.cursor.min(cuantas - 1);
        if pulsadas.alguna(&[KeyCode::ArrowDown, KeyCode::KeyS]) {
            paneles.cursor = (paneles.cursor + 1) % cuantas;
        }
        if pulsadas.alguna(&[KeyCode::ArrowUp, KeyCode::KeyW]) {
            paneles.cursor = (paneles.cursor + cuantas - 1) % cuantas;
        }
        return;
    }
    if paneles.hoja == crate::capsula::HOJA {
        // Los mensajes de la baliza: arriba y abajo, cuál se ata.
        let cuantos = crate::capsula::cuantos(&juego.partida).max(1);
        paneles.cursor = paneles.cursor.min(cuantos - 1);
        if pulsadas.alguna(&[KeyCode::ArrowDown, KeyCode::KeyS]) {
            paneles.cursor = (paneles.cursor + 1) % cuantos;
        }
        if pulsadas.alguna(&[KeyCode::ArrowUp, KeyCode::KeyW]) {
            paneles.cursor = (paneles.cursor + cuantos - 1) % cuantos;
        }
        return;
    }
    if paneles.hoja == crate::agenda::HOJA {
        // En la agenda, a los lados se pasa de día (lo lleva ella); arriba
        // y abajo, lo que hay por hacer hoy.
        let cuantas = crate::agenda::cuantas(&juego.partida).max(1);
        paneles.cursor = paneles.cursor.min(cuantas - 1);
        if pulsadas.alguna(&[KeyCode::ArrowDown, KeyCode::KeyS]) {
            paneles.cursor = (paneles.cursor + 1) % cuantas;
        }
        if pulsadas.alguna(&[KeyCode::ArrowUp, KeyCode::KeyW]) {
            paneles.cursor = (paneles.cursor + cuantas - 1) % cuantas;
        }
        return;
    }
    if paneles.hoja == crate::buscar::HOJA {
        // A quién buscar: arriba y abajo. Lo demás lo lleva ella.
        let cuantos = crate::buscar::gente(&juego.partida, &vida.0, &rutinas.0)
            .len()
            .max(1);
        paneles.cursor = paneles.cursor.min(cuantos - 1);
        if pulsadas.alguna(&[KeyCode::ArrowDown, KeyCode::KeyS]) {
            paneles.cursor = (paneles.cursor + 1) % cuantos;
        }
        if pulsadas.alguna(&[KeyCode::ArrowUp, KeyCode::KeyW]) {
            paneles.cursor = (paneles.cursor + cuantos - 1) % cuantos;
        }
        return;
    }
    // A los lados se pasa de hoja: fichas, gente, costumbres.
    let hojas = crate::vida::HOJAS.len();
    let pasa = usize::from(pulsadas.alguna(&[KeyCode::ArrowRight, KeyCode::KeyD])) + hojas
        - usize::from(pulsadas.alguna(&[KeyCode::ArrowLeft, KeyCode::KeyA]));
    if pasa != hojas {
        paneles.hoja = (paneles.hoja + pasa) % hojas;
        paneles.cursor = 0;
        paneles.cabo = None;
        paneles.aviso.clear();
    }
    if paneles.hoja != 0 {
        let cuantos = if paneles.hoja == crate::oficio::HOJA {
            oficio.0.recetas.len()
        } else {
            crate::vida::cuantos_conocidos(&juego.partida, &vida.0, &rutinas.0)
        };
        if (paneles.hoja == 1 || paneles.hoja == crate::oficio::HOJA) && cuantos > 0 {
            paneles.cursor = paneles.cursor.min(cuantos - 1);
            if pulsadas.alguna(&[KeyCode::ArrowDown, KeyCode::KeyS]) {
                paneles.cursor = (paneles.cursor + 1) % cuantos;
            }
            if pulsadas.alguna(&[KeyCode::ArrowUp, KeyCode::KeyW]) {
                paneles.cursor = (paneles.cursor + cuantos - 1) % cuantos;
            }
        }
        return;
    }
    // Con el cuaderno abierto, las teclas de andar recorren las fichas.
    let cuantas = fichas_del_cuaderno(&juego.partida).len();
    if cuantas == 0 {
        return;
    }
    paneles.cursor = paneles.cursor.min(cuantas - 1);
    if pulsadas.alguna(&[KeyCode::ArrowDown, KeyCode::KeyS]) {
        paneles.cursor = (paneles.cursor + 1) % cuantas;
    }
    if pulsadas.alguna(&[KeyCode::ArrowUp, KeyCode::KeyW]) {
        paneles.cursor = (paneles.cursor + cuantas - 1) % cuantas;
    }
    let elegida = fichas_del_cuaderno(&juego.partida)[paneles.cursor]
        .id
        .clone();
    if pulsadas.una(KeyCode::KeyL) {
        // Sacar la ficha del cuaderno para enseñársela a alguien (o guardarla).
        let ya = juego.partida.mundo.en_la_mano.as_deref() == Some(elegida.as_str());
        let sucesos = juego.partida.llevar((!ya).then_some(elegida.as_str()));
        paneles.aviso = if ya {
            "La guardas otra vez en el cuaderno.".into()
        } else {
            pista_de_relectura(&juego.partida, &mapa.0, &elegida)
        };
        contar(
            &juego.partida,
            &mapa.0,
            sucesos,
            &mut bitacora,
            &mut dialogo,
            None,
        );
        return;
    }
    if !pulsadas.alguna(&[KeyCode::Enter, KeyCode::KeyE]) {
        return;
    }
    let Some(cabo) = paneles.cabo.take() else {
        // Primer cabo: se toma la ficha y se busca con cuál atarla.
        paneles.cabo = Some(elegida);
        paneles.aviso.clear();
        return;
    };
    if cabo == elegida {
        // Soltar el cabo.
        paneles.aviso.clear();
        return;
    }
    // Pensar cuesta: el Valle sigue mientras el narrador prueba un nudo.
    let mut sucesos = juego.partida.avanzar(SEGUNDOS_POR_ATAR);
    let del_nudo = juego.partida.atar(&cabo, &elegida);
    if del_nudo
        .iter()
        .any(|s| matches!(s, Suceso::NoEncajan { .. }))
    {
        paneles.fallos += 1;
    }
    paneles.aviso = aviso_de_atar(&del_nudo);
    sucesos.extend(del_nudo);
    contar(
        &juego.partida,
        &mapa.0,
        sucesos,
        &mut bitacora,
        &mut dialogo,
        Some(&mut paneles),
    );
}

/// Lo que dice el cuaderno después de intentar atar dos fichas: la frase
/// del narrador si encajan, o una respuesta que orienta si no.
fn aviso_de_atar(sucesos: &[Suceso]) -> String {
    let llave = sucesos.iter().any(|s| matches!(s, Suceso::LlaveLista));
    let mut aviso = String::new();
    for s in sucesos {
        match s {
            Suceso::Atadas { deduce, .. } => {
                aviso = format!(
                    "Atadas. {}",
                    deduce
                        .as_deref()
                        .unwrap_or("Una idea más, sostenida por dos datos.")
                );
            }
            Suceso::NoEncajan { linea, .. } => {
                aviso = match linea {
                    Some(l) if l.quien == "narrador" => l.texto.clone(),
                    Some(l) => format!("{}: {}", nombre(&l.quien), entre_comillas(&l.texto)),
                    None => "No encajan. Primero los datos; después las ideas.".into(),
                };
            }
            _ => {}
        }
    }
    if llave {
        aviso += "\nCon este nudo, las piezas encajan: algo se puede abrir.";
    }
    if !aviso.is_empty() {
        aviso += "\n(Pasó una hora.)";
    }
    aviso
}

/// A dónde llevar una ficha para que alguien la relea: el sitio, no el
/// nombre. Si nadie puede releerla todavía, lo dice.
fn pista_de_relectura(p: &Partida, mapa: &Mapa, ficha: &str) -> String {
    let pendiente = p
        .guion
        .relecturas
        .iter()
        .find(|r| r.ficha == ficha && !p.mundo.hechos.contains(&r.id));
    if let Some(r) = pendiente.filter(|r| !r.pista.is_empty()) {
        // Con la ficha a la vista esa persona espera en su sitio a cualquier
        // hora (`elenco_en_escena`): no hay hora que decir.
        return format!("La llevas a la vista. {}", r.pista);
    }
    match pendiente.map(|r| r.cuando.zona_pedida().or_else(|| donde_suele_estar(&r.con))) {
        Some(Some(zona)) => format!(
            "La llevas a la vista. Hay quien sabría leerla: pregunta en {}.",
            mapa.nombre_de_zona(zona)
        ),
        Some(None) => {
            "La llevas a la vista. Hay quien sabría leerla; habrá que dar con esa persona.".into()
        }
        None if p.mundo.a_lapiz.contains(ficha) => {
            "La llevas a la vista. Todavía no conoces a nadie que pueda releerla.".into()
        }
        None => "La llevas a la vista. Ya es prueba: nadie tiene que releerla.".into(),
    }
}

/// La pantalla de fin de tramo: qué se llevó el narrador de estas semanas
/// y qué dejó pasar. Después, otro ciclo.
fn texto_fin(p: &Partida) -> String {
    let mut s = format!(
        "Fin del tramo\nSe acabaron las {} semanas de «{}».\n",
        p.guion.semanas, p.guion.titulo
    );
    // Si el círculo siguiente no se abrió, el guion cierra la temporada.
    if p.mundo.circulo_abierto <= p.guion.circulo {
        for l in &p.guion.fin_de_tramo {
            s += &match l.quien.as_str() {
                "narrador" => format!("\n{}", l.texto),
                quien => format!("\n{}: {}", nombre(quien), entre_comillas(&l.texto)),
            };
        }
        s += "\n";
    } else if let Some(objetivo) = p.objetivo() {
        s += &format!("\n{objetivo}\n");
    }
    let total = p.guion.fichas.len();
    let tiene = p
        .guion
        .fichas
        .iter()
        .filter(|f| p.mundo.fichas.contains(&f.id))
        .count();
    s += &format!(
        "\nEn el cuaderno: {tiene} de {total} fichas, {} nudos",
        p.mundo.ataduras.len()
    );
    match p
        .mundo
        .a_lapiz
        .iter()
        .filter(|f| p.mundo.fichas.contains(*f))
        .count()
    {
        0 => s += ".",
        1 => s += ", 1 ficha todavía a lápiz.",
        n => s += &format!(", {n} fichas todavía a lápiz."),
    }
    let sin_ti: Vec<_> = p.notas.iter().filter(|n| !n.texto.is_empty()).collect();
    s += &format!(
        "\nNudos del cordel de Ari: {}.",
        p.mundo.claves.get("nudos_ari").copied().unwrap_or(0)
    );
    let mut vinculos: Vec<_> = p.mundo.vinculos.iter().filter(|(_, v)| **v != 0).collect();
    vinculos.sort();
    if !vinculos.is_empty() {
        s += "\nCon los tuyos: ";
        s += &vinculos
            .iter()
            .map(|(q, v)| format!("{} {v:+}", nombre(q)))
            .collect::<Vec<_>>()
            .join(", ");
        s += ".";
    }
    if !sin_ti.is_empty() {
        s += &format!(
            "\n\nPasaron sin ti {} cosas. Las que más pesan:",
            sin_ti.len()
        );
        let mut pesadas = sin_ti.clone();
        pesadas.sort_by_key(|n| std::cmp::Reverse(peso(&n.quien)));
        for n in pesadas.iter().take(3) {
            s += &format!("\n· {}", texto_nota(n));
        }
    }
    s += "\n\nEnter  seguir otra semana. Las citas de cada semana vuelven; lo anotado se queda. Cada semana de más desgasta los vínculos.";
    s
}

/// La pantalla del momento en que las piezas encajan y se abre un círculo.
fn texto_apertura(p: &Partida, sucesos: &[Suceso]) -> String {
    let mut s = String::from("Las piezas encajan\n");
    if let Some(objetivo) = p.guion.objetivo(0) {
        s += &format!("\n{objetivo}\n");
    }
    for suceso in sucesos {
        let Suceso::Escena { escena } = suceso else {
            continue;
        };
        let Some(e) = p.guion.escenas.iter().find(|e| e.id == *escena) else {
            continue;
        };
        for l in &e.lineas {
            if let Some(a) = l.ambiente() {
                s += &format!("\n({a})");
            }
            s += &match l.quien.as_str() {
                "narrador" => format!("\n{}", l.texto),
                quien => format!("\n{}: {}", nombre(quien), entre_comillas(&l.texto)),
            };
        }
    }
    if p.mundo.circulo_abierto > p.guion.circulo {
        s += &format!(
            "\n\nSe abre el círculo {}. Ahora, desde una cámara, la mirada llega más cerca.",
            p.mundo.circulo_abierto
        );
    }
    s += "\n\nEnter  seguir";
    s
}

/// Cuántas fichas enteras caben a la vez en el cuaderno.
const FICHAS_A_LA_VISTA: usize = 4;

/// Una ficha con todo su texto, quién la dio y en qué estado está.
/// Renglones que caben en una página del cuaderno y letras que entran, por
/// lo bajo, en cada uno (la letra a mano no es de ancho fijo).
const RENGLONES_DE_PAGINA: usize = 17;
const LETRAS_POR_RENGLON: usize = 41;
/// Lo que se enseña del cabo que se tiene en la mano: tres renglones bastan
/// para saber cuál es, y dejan sitio a la ficha con la que se quiere atar.
const LETRAS_DEL_CABO: usize = 3 * LETRAS_POR_RENGLON - 12;

/// Cuántos renglones ocupa un texto en la página, partiendo las líneas largas.
fn renglones(texto: &str) -> usize {
    texto
        .trim_start_matches('\n')
        .lines()
        .map(|l| l.chars().count().div_ceil(LETRAS_POR_RENGLON).max(1))
        .sum()
}

/// Qué fichas se enseñan (`desde..hasta`) para que quepan en `libres`
/// renglones: la del cursor siempre, la anterior si cabe, y las siguientes
/// mientras quepan. Se guardan dos renglones para «hay más».
fn ventana_de_fichas(altos: &[usize], cursor: usize, libres: usize) -> (usize, usize) {
    let libres = libres.saturating_sub(2);
    let mut desde = cursor.saturating_sub(1);
    if desde < cursor && altos[desde] + altos[cursor] > libres {
        desde = cursor;
    }
    let mut hasta = desde;
    let mut usados = 0;
    while hasta < altos.len()
        && hasta - desde < FICHAS_A_LA_VISTA
        && (hasta <= cursor || usados + altos[hasta] <= libres)
    {
        usados += altos[hasta];
        hasta += 1;
    }
    (desde, hasta)
}

fn ficha_entera(p: &Partida, f: &guion::Ficha) -> String {
    let anio = f.anio.map(|a| format!(", año {a}")).unwrap_or_default();
    let mut s = format!("{} ({}{anio})", f.texto, f.observador);
    if p.mundo.a_lapiz.contains(&f.id) {
        s += "\n      a lápiz: es un decir, falta que alguien la relea (L para llevarla)";
        let pista = p
            .guion
            .relecturas
            .iter()
            .find(|r| r.ficha == f.id && !p.mundo.hechos.contains(&r.id))
            .map(|r| r.pista.as_str())
            .filter(|p| !p.is_empty());
        if let Some(pista) = pista {
            s += &format!("\n      al pie, a lápiz: {pista}");
        }
    }
    if let Some(nota) = p.mundo.releidas.get(&f.id) {
        s += &format!("\n      al pie, con otra letra: {}", entre_comillas(nota));
    }
    if p.mundo.en_la_mano.as_deref() == Some(f.id.as_str()) {
        s += "\n      la llevas a la vista";
    }
    s
}

/// El cuaderno abierto, en una sola tira de texto (para las pruebas).
#[cfg(test)]
fn texto_cuaderno(p: &Partida, paneles: &Paneles, bitacora: &Bitacora) -> String {
    let (izquierda, derecha) = paginas_del_cuaderno(p, paneles, bitacora);
    format!("{izquierda}\n\n{derecha}")
}

/// El cuaderno abierto. Página izquierda: el objetivo arriba, el cabo que se
/// tiene en la mano siempre a la vista y una ventana de fichas alrededor del
/// cursor. Página derecha: lo que pasó sin ti y las notas. Sin cifras: nadie
/// cuenta fichas ni semanas en su propio cuaderno.
fn paginas_del_cuaderno(p: &Partida, paneles: &Paneles, bitacora: &Bitacora) -> (String, String) {
    let fichas = fichas_del_cuaderno(p);
    let mut s = crate::vida::pestanas(0) + "\n";
    // Arriba de todo, para qué se está aquí; y en la otra página, qué hacer
    // ahora, paso a paso.
    s += &crate::objetivo::cabecera(p);
    let toca = crate::objetivo::ficha_que_toca(p);
    let mut d = crate::objetivo::en_el_cuaderno(p, paneles.cabo.as_deref());
    if fichas.is_empty() {
        s += "\nTodavía está en blanco.\nLas fichas llegan al explorar.";
    } else {
        let ficha = |id: &str| p.guion.fichas.iter().find(|f| f.id == id);
        let cursor = paneles.cursor.min(fichas.len() - 1);
        // Cada ficha con lo suyo, y solo las que quepan en la página: el
        // texto no puede salirse por abajo.
        let mut bloques: Vec<String> = fichas
            .iter()
            .enumerate()
            .map(|(i, f)| {
                let cabo = paneles.cabo.as_deref() == Some(f.id.as_str());
                let marca = match (i == cursor, cabo) {
                    (true, _) => "»",
                    (false, true) => "~",
                    _ => "·",
                };
                if cabo {
                    // Ya está arriba: aquí basta con señalarla.
                    return format!(
                        "\n{marca} (el cabo que tienes en la mano; Enter para soltarlo)"
                    );
                }
                let mut b = format!("\n{marca} {}", ficha_entera(p, f));
                if toca == Some(f.id.as_str()) {
                    b += "\n      (es la que toca ahora)";
                }
                for otra in p.mundo.atadas_a(&f.id) {
                    if let Some(o) = ficha(otra) {
                        b += &format!(
                            "\n      atada con {}",
                            entre_comillas(&recortar(&o.texto, 70))
                        );
                    }
                }
                b
            })
            .collect();
        if let Some(cabo) = paneles.cabo.as_deref().and_then(ficha) {
            let mut entero = ficha_entera(p, cabo);
            let titulo =
                "\nCabo en la mano (Enter sobre otra ficha para atarlas; lleva su rato):\n~ ";
            // La ficha con la que se quiere atar va antes: si no caben las
            // dos enteras, del cabo se deja lo justo para saber cuál es.
            let atar = renglones(titulo) + renglones(&bloques[cursor]) + 2;
            if renglones(&s) + atar + renglones(&entero) > RENGLONES_DE_PAGINA {
                // Antes que cortar nada, se aparta el objetivo: quien tiene
                // un cabo en la mano ya sabe a qué va.
                s = crate::vida::pestanas(0) + "\n";
            }
            if renglones(&s) + atar + renglones(&entero) > RENGLONES_DE_PAGINA {
                entero = recortar(&entero, LETRAS_DEL_CABO);
            }
            s += &format!("{titulo}{entero}\n");
        }
        let libres = RENGLONES_DE_PAGINA.saturating_sub(renglones(&s));
        // Si ni la del cursor sola cabe, se corta: mejor eso que salirse.
        let caben = libres.saturating_sub(2).max(2);
        if renglones(&bloques[cursor]) > caben {
            let corta = recortar(
                bloques[cursor].trim_start(),
                caben * LETRAS_POR_RENGLON - 12,
            );
            bloques[cursor] = format!("\n{corta}");
        }
        let altos: Vec<usize> = bloques.iter().map(|b| renglones(b)).collect();
        let (desde, hasta) = ventana_de_fichas(&altos, cursor, libres);
        if desde > 0 {
            s += "\n      (hay más arriba)";
        }
        for b in &bloques[desde..hasta] {
            s += b;
        }
        if hasta < fichas.len() {
            s += "\n      (hay más abajo)";
        }
        if !paneles.aviso.is_empty() {
            d += &format!("{}\n\n", paneles.aviso);
        }
    }
    let sin_ti: Vec<_> = p.notas.iter().filter(|n| !n.texto.is_empty()).collect();
    if !sin_ti.is_empty() {
        d += "Lo que pasó sin ti";
        for n in sin_ti.iter().rev().take(2).rev() {
            d += &format!("\n· {}", texto_nota(n));
        }
        d += "\n\n";
    }
    // Las notas al margen: con el cuaderno abierto el margen se aparta, así
    // que aquí va también la más nueva (si no, la última se perdía).
    if !bitacora.notas.is_empty() {
        d += "Notas";
        // Enteras: una nota cortada con puntos suspensivos no se entiende.
        for (i, n) in bitacora.notas.iter().take(3).enumerate() {
            let nota = format!("\n· {}", n.replace('\n', " "));
            if i > 0 && renglones(&d) + renglones(&nota) > RENGLONES_DE_PAGINA {
                break;
            }
            d += &nota;
        }
        d += "\n\n";
    }
    (s, d.trim_end().to_owned())
}

pub fn seguir_al_narrador(
    mapa: Res<MapaDelValle>,
    ventana: Query<&Window>,
    t: Res<Transicion>,
    (cercania, portada): (Res<Cercania>, Res<crate::portada::Portada>),
    (hojas, interiores): (Res<crate::hojas::Hojas>, Res<crate::interiores::Interiores>),
    mut altura: ResMut<Altura>,
    narrador: Query<&Transform, (With<Narrador>, Without<CamaraValle>)>,
    mut camara: Query<(&mut Transform, &mut Projection), With<CamaraValle>>,
) {
    let (Ok(n), Ok((mut c, mut proyeccion))) = (narrador.single(), camara.single_mut()) else {
        return;
    };
    let mapa = &mapa.0;
    let vista = ventana
        .single()
        .map(|v| Vec2::new(v.width(), v.height()))
        .unwrap_or(Vec2::new(1280.0, 800.0));
    let metros_por_px = mapa.datos.mm_por_px / 1000.0;
    let escala = if altura.s <= 0.0 {
        // A ras de mapa la cámara sigue al narrador, sin enseñar más allá
        // del borde del papel, y deja dicho a la de la sala dónde está.
        let (w, h) = mapa.datos.tamano;
        let cerca = cercania.0 * encuadre(vista.y) * portada.acercamiento();
        let vista = vista / cerca;
        // Cada hoja tiene su sitio en el mundo: la cámara no sale de la suya.
        // Bajo techo, el papel es el cuarto: si cabe a lo ancho no se corre a
        // los lados, y de arriba abajo cede un poco, para que los rótulos de
        // las esquinas no tapen a quien se arrima a la pared.
        let aqui = a_px(mapa, n.translation.truncate());
        let (centro, papel) = match interiores.encuadre_del_cuarto(aqui) {
            Some((centro, papel)) => (a_mundo(mapa, centro), papel),
            None => (a_mundo(mapa, mapa.centro()), Vec2::new(w as f32, h as f32)),
        };
        let cede = if hojas.bajo_techo() { 45.0 } else { 0.0 };
        let margen = (papel - vista).max(Vec2::ZERO) / 2.0 + Vec2::Y * cede;
        c.translation.x = n
            .translation
            .x
            .clamp(centro.x - margen.x, centro.x + margen.x);
        c.translation.y = n
            .translation
            .y
            .clamp(centro.y - margen.y, centro.y + margen.y);
        altura.ancla = a_sala(mapa, c.translation.truncate());
        altura.encuadre_mapa = vista.y * metros_por_px;
        1.0 / cerca
    } else {
        // Subiendo, las dos cámaras enseñan lo mismo: la del mapa copia el
        // encuadre de la de la sala para que el dibujo no se despegue de la mesa.
        let (mira, alto) = crate::camara::encuadre(&altura, &t.parametros());
        let centro = de_sala(mapa, mira);
        c.translation.x = centro.x;
        c.translation.y = centro.y;
        alto / (vista.y * metros_por_px)
    };
    if let Projection::Orthographic(o) = proyeccion.as_mut() {
        o.scale = escala;
    }
}

fn correr_la_franja_de_luz(
    juego: Res<Juego>,
    mapa: Res<MapaDelValle>,
    mut franja: Query<&mut Transform, With<FranjaDeLuz>>,
) {
    let Ok(mut tr) = franja.single_mut() else {
        return;
    };
    // De oriente a poniente entre las 6 y las 20; de noche, fuera del mapa.
    let (h, m) = juego.partida.instante_visible().hora;
    let hora = h as f32 + m as f32 / 60.0;
    let avance = ((hora - 6.0) / 14.0).clamp(-0.2, 1.2);
    let ancho = mapa.0.datos.tamano.0 as f32 + 1400.0;
    tr.translation.x = ancho / 2.0 - avance * ancho;
}

pub fn animar_narrador(
    reposos: Res<crate::reposo::Reposos>,
    ademan: Res<crate::ademanes::Ademan>,
    narrador: Query<&Figura, With<Narrador>>,
    dibujo: Query<&Sprite, (With<DibujoNarrador>, Without<NarradorQuieto>)>,
    mut andando: Query<
        (&mut Sprite, &mut Visibility),
        (
            With<NarradorAndando>,
            Without<DibujoNarrador>,
            Without<NarradorQuieto>,
        ),
    >,
    mut quietos: Query<
        (&NarradorQuieto, &mut Sprite, &mut Visibility),
        (Without<DibujoNarrador>, Without<NarradorAndando>),
    >,
) {
    let (Ok(figura), Ok(hoja), Ok((mut sprite, mut visible))) =
        (narrador.single(), dibujo.single(), andando.single_mut())
    else {
        return;
    };
    // Con la hoja de todas las vistas se le ve como va; con la de perfil,
    // mirando hacia donde anduvo por última vez de lado.
    let cuadro = crate::andar::celda("narrador", figura.mirada.vista, figura.cuadro());
    let en_espejo = figura.mirada.en_espejo("narrador");
    if sprite.flip_x != en_espejo {
        sprite.flip_x = en_espejo;
    }
    if let Some(atlas) = &mut sprite.texture_atlas
        && atlas.index != cuadro
    {
        atlas.index = cuadro;
    }
    // Tras un momento quieto pasa a sus tiras de reposo, las de la dirección
    // en que mira. Todos sus dibujos llevan la transparencia de la hoja de
    // siempre (al mirar por una cámara se desvanece).
    let mira = figura.mirada.de_reposo();
    let en_gesto = ademan.a_la_vista().is_some() && !figura.avanza;
    let reposa = (figura.lleva_quieto() >= TARDA_EN_REPOSAR || en_gesto)
        && !reposos.parado()
        && quietos.iter().any(|(q, ..)| q.0 == mira);
    let ver = |si: bool| {
        if si {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        }
    };
    visible.set_if_neq(ver(!reposa));
    let alfa = hoja.color.alpha();
    if sprite.color.alpha() != alfa {
        sprite.color.set_alpha(alfa);
    }
    for (q, mut s, mut v) in &mut quietos {
        v.set_if_neq(ver(reposa && q.0 == mira));
        if s.color.alpha() != alfa {
            s.color.set_alpha(alfa);
        }
    }
}

/// Quieto junto a alguien, la cámara del mapa se acerca despacio; al echar
/// a andar, vuelve.
fn acercarse_a_la_gente(
    time: Res<Time>,
    mut cercania: ResMut<Cercania>,
    narrador: Query<(&Figura, &Transform), With<Narrador>>,
    gente: Query<
        (&GlobalTransform, &InheritedVisibility),
        (With<crate::reposo::EnReposo>, Without<NarradorQuieto>),
    >,
    movimiento: Res<crate::interfaz::Movimiento>,
    mut espera: Local<Option<f32>>,
) {
    let espera = *espera.get_or_insert_with(quieto_para_acercar);
    let Ok((figura, n)) = narrador.single() else {
        return;
    };
    let aqui = n.translation.truncate();
    let junto = figura.lleva_quieto() >= espera
        && gente.iter().any(|(g, visible)| {
            visible.get() && g.translation().truncate().distance(aqui) <= JUNTO_A_ALGUIEN_PX
        });
    // Con «reducir movimiento» la cámara no se acerca sola (y si estaba
    // cerca, vuelve de golpe, sin viaje).
    let meta = meta_de_cercania(junto, movimiento.reducido);
    let k = if movimiento.reducido {
        1.0
    } else {
        (2.5 * time.delta_secs()).min(1.0)
    };
    let nueva = cercania.0 + (meta - cercania.0) * k;
    if (nueva - cercania.0).abs() > 1e-4 {
        cercania.0 = nueva;
    }
}

fn meta_de_cercania(junto_a_alguien: bool, movimiento_reducido: bool) -> f32 {
    if junto_a_alguien && !movimiento_reducido {
        CERCANIA_JUNTO_A_ALGUIEN
    } else {
        CERCANIA_DE_PASEO
    }
}

/// Las notas al margen se retiran solas al cabo de un rato.
fn envejecer_las_notas(
    time: Res<Time>,
    portada: Res<crate::portada::Portada>,
    mut bitacora: ResMut<Bitacora>,
) {
    if portada.activa() {
        return;
    }
    bitacora.envejecer(time.delta_secs());
}

/// Lo que mide el narrador de pie en el mapa, en px.
const ALTO_EN_EL_MAPA: f32 = 46.0;

/// Al pie del gran árbol, y en cualquier sitio donde una rama le tape la
/// cabeza, la copa se aclara para no perder de vista al narrador.
fn asomar_bajo_las_copas(
    time: Res<Time>,
    juego: Res<Juego>,
    imagenes: Res<Assets<Image>>,
    narrador: Query<&Transform, (With<Narrador>, Without<Copas>)>,
    mut copas: Query<(&mut Sprite, &Transform), With<Copas>>,
) {
    let Ok((mut copa, sitio)) = copas.single_mut() else {
        return;
    };
    let tapa = || {
        let (Ok(n), Some(dibujo), Some(tamano)) = (
            narrador.single(),
            imagenes.get(&copa.image),
            copa.custom_size,
        ) else {
            return false;
        };
        // Las copas se corren y crecen un poco con la cámara.
        let crece = sitio.scale.x;
        let pies = (n.translation - sitio.translation).truncate() / crece + tamano / 2.0;
        let detalle = dibujo.width() as f32 / tamano.x;
        crate::relieve::queda_detras(pies, ALTO_EN_EL_MAPA / crece, tamano, |x, y| {
            dibujo
                .get_color_at((x as f32 * detalle) as u32, (y as f32 * detalle) as u32)
                .map_or(0.0, |c| c.alpha())
        })
    };
    let debajo = juego.partida.mundo.zona.as_deref() == Some("terreno_base_arbol") || tapa();
    let meta = if debajo { 0.3 } else { 1.0 };
    let alfa = copa.color.alpha();
    let k = (4.0 * time.delta_secs()).min(1.0);
    copa.color.set_alpha(alfa + (meta - alfa) * k);
}

fn disolver_la_llanura(
    t: Res<Transicion>,
    llanura: Query<(&MeshMaterial3d<StandardMaterial>, &mut Visibility), With<Llanura>>,
    mut materiales: ResMut<Assets<StandardMaterial>>,
) {
    let alfa = opacidad_llanura(t.parametros().abstraccion);
    for (m, mut v) in llanura {
        let quiero = if alfa > 0.0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *v != quiero {
            *v = quiero;
        }
        if let Some(mat) = materiales.get(&m.0)
            && (mat.base_color.alpha() - alfa).abs() > 1e-3
            && let Some(mut mat) = materiales.get_mut(&m.0)
        {
            mat.base_color.set_alpha(alfa);
        }
    }
}

pub(crate) fn desvanecer_al_subir(
    altura: Res<Altura>,
    cercania: Res<Cercania>,
    mut cosas: Query<(&mut Sprite, &SeDesvanece, Has<Etiquetas>)>,
) {
    let cerca = (1.0 - altura.s * 4.0).clamp(0.0, 1.0);
    for (mut sprite, base, rotulos) in &mut cosas {
        let junto = if rotulos {
            rotulos_al_acercarse(cercania.0)
        } else {
            1.0
        };
        let alfa = base.0 * cerca * junto;
        if sprite.color.alpha() != alfa {
            sprite.color.set_alpha(alfa);
        }
    }
}

// --- interfaz --------------------------------------------------------------

#[derive(Component)]
struct TextoReloj;
/// La columna junto al reloj: el papel del sitio y, debajo, el del objetivo.
#[derive(Component)]
pub(crate) struct ColumnaDelSitio;
#[derive(Component)]
struct TextoMargen;
#[derive(Component)]
struct TextoDialogo;
#[derive(Component)]
struct TextoAyuda;
#[derive(Component)]
struct PanelCentral;
/// El papel apunta a la letra que lleva dentro.
#[derive(Component)]
struct Escrito(Entity);
#[derive(Component)]
struct RelojDelValle;
#[derive(Component)]
struct LuzDelReloj;
/// El centro del reloj: una tira de ocho cuadros por círculo.
#[derive(Component)]
struct CentroDelReloj {
    sombra: Handle<Image>,
    banda: Handle<Image>,
}
/// La marca del día presente sobre el anillo.
#[derive(Component)]
struct HoyDelReloj;
/// Lado de la marca de hoy y radio de los puntos del anillo, a escala 1
/// (anillo de 256 px).
const HOY_PX: f32 = 48.0;
const RADIO_DE_LOS_DIAS: f32 = 92.0;

/// Qué cuadro de la tira del centro toca: de 0 a 7 según avanza el día.
fn cuadro_del_centro(hora: u32, minuto: u32) -> usize {
    let avance = (hora * 60 + minuto) as f32 / 1440.0;
    (avance.clamp(0.0, 1.0) * 7.0).round() as usize
}
/// El cuaderno abierto, con sus dos páginas (0 izquierda, 1 derecha).
#[derive(Component)]
pub(crate) struct Cuaderno;
#[derive(Component)]
struct Pagina(usize);
/// La letra con el nombre de quien habla, encima del globo.
#[derive(Component)]
struct NombreDelGlobo(Entity);
/// Lo que la barra de ayuda tiene que decir, en una tira: teclas y acciones
/// separadas por dos espacios, y pares separados por cinco.
#[derive(Component)]
struct AyudaPedida(String);
#[derive(Component)]
struct FilasDeAyuda;
/// Lo que hace E aquí, escrito junto al narrador: no depende de que la
/// barra de ayuda esté desplegada.
#[derive(Component)]
struct AvisoDeAccion {
    /// La letra de cada renglón y el renglón entero, uno por tecla.
    renglones: [(Entity, Entity); TECLAS_DEL_AVISO.len()],
}

/// Las teclas cuyo efecto se lee al pie, por orden: mirar, hacer y, en la
/// cápsula, asomarse afuera y lo que no tiene vuelta.
const TECLAS_DEL_AVISO: [&str; 4] = ["E", "F", "Q", "X"];
/// Lo que esas teclas hacen siempre: eso lo dice la barra de ayuda.
const LO_DE_SIEMPRE: [&str; 2] = ["mirar de cerca", "mirar por la cámara"];

/// Lo que suele ocupar el aviso del pie, para centrarlo al pie.
const ANCHO_DEL_AVISO: f32 = 260.0;
/// Lo más ancho que se escribe lo que hace una tecla antes de partirlo.
const ANCHO_DEL_TEXTO_DEL_AVISO: f32 = 520.0;

/// Lo que hay que avisar junto al narrador: lo que hace aquí cada tecla del
/// aviso, si en el mapa no es lo de siempre.
fn acciones_a_mano(tira: &str, de_perfil: bool) -> [Option<&str>; TECLAS_DEL_AVISO.len()] {
    let pares: Vec<_> = pares_de_ayuda(tira).into_iter().flatten().collect();
    let de = |letra: &str| {
        pares.iter().find_map(|(tecla, accion)| {
            let es = tecla.is_some_and(|t| t == letra || t.starts_with(&format!("{letra} ")));
            (es && (de_perfil || !LO_DE_SIEMPRE.contains(accion))).then_some(*accion)
        })
    };
    TECLAS_DEL_AVISO.map(de)
}

#[cfg(test)]
fn accion_de_e(tira: &str, de_perfil: bool) -> Option<&str> {
    acciones_a_mano(tira, de_perfil)[0]
}

fn aviso_junto_al_narrador(
    pedida: Query<&AyudaPedida>,
    perfil: Res<crate::grieta::Perfil>,
    paneles: Res<Paneles>,
    dialogo: Res<Dialogo>,
    vista: Res<Vista>,
    ventana: Query<&Window>,
    mut aviso: Query<(&mut Node, &mut Visibility, &AvisoDeAccion)>,
    mut renglones: Query<&mut Node, Without<AvisoDeAccion>>,
    mut letras: Query<&mut Text>,
) {
    let Ok((mut nodo, mut visible, aviso)) = aviso.single_mut() else {
        return;
    };
    let se_puede = *vista == Vista::Valle
        && !perfil.en_camara
        && !paneles.cuaderno
        && paneles.balances.is_empty()
        && paneles.apertura.is_none()
        && dialogo.cola.is_empty();
    let acciones = pedida
        .single()
        .ok()
        .filter(|_| se_puede)
        .map(|p| acciones_a_mano(&p.0, perfil.activo))
        .unwrap_or_default();
    // Siempre en el mismo sitio: donde se leen los diálogos, al pie.
    if acciones.iter().all(Option::is_none) {
        visible.set_if_neq(Visibility::Hidden);
        return;
    }
    // En px de la interfaz, que en ventanas pequeñas se encoge.
    let ancho = ventana
        .single()
        .map(|v| v.width() / escala_de_interfaz(Vec2::new(v.width(), v.height())))
        .unwrap_or(1280.0);
    for (accion, (letra, renglon)) in acciones.iter().zip(aviso.renglones) {
        let quiere = if accion.is_some() {
            Display::Flex
        } else {
            Display::None
        };
        if let Ok(mut r) = renglones.get_mut(renglon)
            && r.display != quiere
        {
            r.display = quiere;
        }
        if let (Some(accion), Ok(mut t)) = (accion, letras.get_mut(letra))
            && t.0 != *accion
        {
            t.0 = (*accion).to_owned();
        }
    }
    let (izquierda, abajo) = (
        Val::Px((ancho / 2.0 - ANCHO_DEL_AVISO / 2.0).max(16.0)),
        Val::Px(PIE_DEL_GLOBO),
    );
    if nodo.left != izquierda || nodo.bottom != abajo {
        nodo.left = izquierda;
        nodo.bottom = abajo;
    }
    visible.set_if_neq(Visibility::Inherited);
}

/// La esquina con «?» que queda cuando la barra de ayuda se recoge.
#[derive(Component)]
struct AyudaRecogida;
/// Segundos que le quedan a la barra de ayuda a la vista.
#[derive(Resource, Default)]
struct AyudaALaVista(f32);
const DURA_LA_AYUDA: f32 = 5.0;

/// Cuánto le queda a la barra tras este cuadro: «?» la saca o la recoge,
/// una acción nueva la saca, y si no, se va gastando.
fn ayuda_tras(resta: f32, dt: f32, accion_nueva: bool, pedida: bool) -> f32 {
    if pedida {
        if resta > 0.0 { 0.0 } else { DURA_LA_AYUDA }
    } else if accion_nueva {
        DURA_LA_AYUDA
    } else {
        (resta - dt).max(0.0)
    }
}

fn recoger_la_ayuda(
    time: Res<Time<Real>>,
    mut teclas: MessageReader<bevy::input::keyboard::KeyboardInput>,
    paneles: Res<Paneles>,
    mut resta: ResMut<AyudaALaVista>,
    pedida: Query<Ref<AyudaPedida>>,
    mut barra: Query<&mut Visibility, (With<TextoAyuda>, Without<AyudaRecogida>)>,
    mut esquina: Query<&mut Visibility, (With<AyudaRecogida>, Without<TextoAyuda>)>,
) {
    use bevy::input::keyboard::Key;
    let con_tecla = teclas.read().any(|e| {
        e.state.is_pressed()
            && !e.repeat
            && matches!(&e.logical_key, Key::Character(c) if c.as_str() == "?")
    });
    let nueva = pedida.single().is_ok_and(|p| p.is_changed());
    let queda = ayuda_tras(resta.0, time.delta_secs().min(0.25), nueva, con_tecla);
    if queda != resta.0 {
        resta.0 = queda;
    }
    // Con el cuaderno abierto sus teclas se quedan a la vista.
    let abierta = queda > 0.0 || paneles.cuaderno;
    let ver = |si: bool| {
        if si {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        }
    };
    if let Ok(mut v) = barra.single_mut()
        && *v != ver(abierta)
    {
        *v = ver(abierta);
    }
    if let Ok(mut v) = esquina.single_mut()
        && *v != ver(!abierta)
    {
        *v = ver(!abierta);
    }
}

/// Parte la tira de ayuda en filas de pares (tecla, acción). Lo que no
/// lleva tecla es solo una frase.
fn pares_de_ayuda(tira: &str) -> Vec<Vec<(Option<&str>, &str)>> {
    tira.lines()
        .map(|linea| {
            linea
                .split("     ")
                .map(str::trim)
                .filter(|par| !par.is_empty())
                .map(|par| match par.split_once("  ") {
                    Some((tecla, accion)) => (Some(tecla.trim()), accion.trim()),
                    None => (None, par),
                })
                .collect::<Vec<_>>()
        })
        .filter(|fila| !fila.is_empty())
        .collect()
}

fn montar_la_ayuda(
    mut commands: Commands,
    assets: Res<AssetServer>,
    piezas: Res<crate::interfaz::Piezas>,
    pedida: Query<&AyudaPedida, Changed<AyudaPedida>>,
    filas: Query<Entity, With<FilasDeAyuda>>,
    (perfil, paneles): (Res<crate::grieta::Perfil>, Res<Paneles>),
) {
    use crate::interfaz::Letra;
    let (Ok(pedida), Ok(filas)) = (pedida.single(), filas.single()) else {
        return;
    };
    commands.entity(filas).despawn_children();
    // Lo que esas teclas hacen aquí ya se lee en el aviso del pie: no se repite.
    let ya_dicho = if paneles.cuaderno {
        [None; TECLAS_DEL_AVISO.len()]
    } else {
        acciones_a_mano(&pedida.0, perfil.activo)
    };
    let repetido = |(tecla, accion): &(Option<&str>, &str)| {
        tecla.is_some_and(|t| TECLAS_DEL_AVISO.contains(&t)) && ya_dicho.contains(&Some(*accion))
    };
    let filas_de_pares = pares_de_ayuda(&pedida.0)
        .into_iter()
        .map(|fila| {
            fila.into_iter()
                .filter(|par| !repetido(par))
                .collect::<Vec<_>>()
        })
        .filter(|fila| !fila.is_empty());
    for fila in filas_de_pares {
        let fila_nodo = commands
            .spawn(Node {
                align_items: AlignItems::Center,
                column_gap: Val::Px(7.0),
                ..default()
            })
            .id();
        commands.entity(filas).add_child(fila_nodo);
        for (i, (tecla, accion)) in fila.into_iter().enumerate() {
            if let Some(tecla) = tecla {
                let letra = commands
                    .spawn((
                        Text::new(crate::mando::rotulo(tecla, accion)),
                        crate::mando::Pastilla,
                        piezas.letra(&assets, Letra::Normal, 14.0),
                        TextColor(piezas.tinta()),
                    ))
                    .id();
                let pastilla = commands
                    .spawn(Node {
                        padding: UiRect::axes(Val::Px(9.0), Val::Px(3.0)),
                        margin: UiRect::left(Val::Px(if i == 0 { 0.0 } else { 12.0 })),
                        ..default()
                    })
                    .with_child(piezas.fondo(&assets, "pastilla_tecla"))
                    .add_child(letra)
                    .id();
                commands.entity(fila_nodo).add_child(pastilla);
            }
            let accion = commands
                .spawn((
                    Text::new(accion),
                    piezas.letra(&assets, Letra::Cursiva, 15.0),
                    TextColor(piezas.tinta()),
                ))
                .id();
            commands.entity(fila_nodo).add_child(accion);
        }
    }
}
/// Interfaz que solo se ve en el mapa.
#[derive(Component)]
pub(crate) struct SoloValle;
/// Interfaz que solo se ve acoplado.
#[derive(Component)]
pub struct SoloAcoplado;

fn crear_interfaz(
    mut commands: Commands,
    assets: Res<AssetServer>,
    piezas: Res<crate::interfaz::Piezas>,
) {
    use crate::interfaz::Letra;
    // Un papel del diseñador con su texto dentro. El papel lleva la marca
    // (para moverlo y esconderlo) y apunta a su letra con `Escrito`.
    let papel = |commands: &mut Commands,
                 pieza: &str,
                 nodo: Node,
                 letra: Letra,
                 px: f32,
                 relleno: (f32, f32)|
     -> Entity {
        let color = if letra == Letra::Mano {
            piezas.mano()
        } else {
            piezas.tinta()
        };
        let texto = commands
            .spawn((
                Text::new(""),
                piezas.letra(&assets, letra, px),
                TextColor(color),
            ))
            .id();
        commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    padding: UiRect::axes(Val::Px(relleno.0), Val::Px(relleno.1)),
                    ..nodo
                },
                Escrito(texto),
                // Acoplado no hay paneles: toda esta interfaz es del Valle.
                SoloValle,
            ))
            .with_child(piezas.fondo(&assets, pieza))
            .add_child(texto)
            .id()
    };

    // El reloj del Valle, por partes: el anillo de los siete días, la luz
    // que señala el día, el sábado teñido, la marca de hoy y, en el centro,
    // el avance del día.
    let lado = RELOJ_PX;
    let parte = |pieza: &str, centro: Vec2, tam: Vec2| {
        (
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(centro.x - tam.x / 2.0),
                top: Val::Px(centro.y - tam.y / 2.0),
                width: Val::Px(tam.x),
                height: Val::Px(tam.y),
                ..default()
            },
            ImageNode::new(piezas.imagen(&assets, pieza)),
        )
    };
    let k = lado / 256.0;
    let centro = Vec2::splat(lado / 2.0);
    let sabado = centro + sitio_del_dia(Dia::Sabado) * RADIO_DE_LOS_DIAS * k;
    let esfera = Vec2::splat(160.0 * 0.9 * k);
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(18.0),
                top: Val::Px(14.0),
                width: Val::Px(lado),
                height: Val::Px(lado),
                ..default()
            },
            RelojDelValle,
            SoloValle,
        ))
        .with_children(|reloj| {
            // Debajo, un redondel de papel: el anillo es translúcido y
            // sobre el mapa de colores perdía contraste.
            reloj.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(lado * 0.03),
                    top: Val::Px(lado * 0.03),
                    width: Val::Px(lado * 0.94),
                    height: Val::Px(lado * 0.94),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(Color::srgba(0.965, 0.937, 0.875, 0.9)),
            ));
            reloj.spawn(parte("valle_anillo", centro, Vec2::splat(lado)));
            reloj.spawn((
                parte("valle_luz", centro, Vec2::splat(lado)),
                UiTransform::IDENTITY,
                LuzDelReloj,
            ));
            reloj.spawn(parte("valle_dia_marcado", sabado, Vec2::splat(32.0 * k)));
            // En el centro, lo que se ve moverse en un día del Valle: la
            // sombra de una copa (círculo 0) o una banda que sube por la
            // corteza (después). Nada que parezca un reloj de ellos.
            let sombra = piezas.imagen(&assets, "centro_c0_sombra");
            let banda = piezas.imagen(&assets, "centro_c1_banda");
            reloj.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(centro.x - esfera.x / 2.0),
                    top: Val::Px(centro.y - esfera.y / 2.0),
                    width: Val::Px(esfera.x),
                    height: Val::Px(esfera.y),
                    ..default()
                },
                ImageNode::new(sombra.clone()).with_rect(Rect::new(0.0, 0.0, 160.0, 160.0)),
                CentroDelReloj { sombra, banda },
            ));
            reloj.spawn(parte("centro_marco", centro, esfera));
            // El día de hoy, marcado sobre su punto del anillo.
            reloj.spawn((
                parte("valle_hoy", centro, Vec2::splat(HOY_PX * k)),
                HoyDelReloj,
            ));
        });

    let ancho_del_sitio = Node {
        max_width: Val::Px(330.0),
        ..default()
    };
    let reloj = papel(
        &mut commands,
        "rotulo_zona",
        ancho_del_sitio.clone(),
        Letra::Mano,
        21.0,
        (16.0, 8.0),
    );
    // En columna: lo que haya debajo baja cuando este crece.
    commands.entity(reloj).insert((
        TextoReloj,
        Node {
            padding: UiRect::axes(Val::Px(16.0), Val::Px(8.0)),
            ..ancho_del_sitio
        },
    ));
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(18.0 + lado + 6.0),
                top: Val::Px(20.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexStart,
                row_gap: Val::Px(6.0),
                ..default()
            },
            ColumnaDelSitio,
        ))
        .add_child(reloj);
    let margen = papel(
        &mut commands,
        "nota_margen",
        Node {
            right: Val::Px(20.0),
            top: Val::Px(16.0),
            width: Val::Px(380.0),
            ..default()
        },
        Letra::Mano,
        22.0,
        (26.0, 22.0),
    );
    commands.entity(margen).insert(TextoMargen);
    // El globo: al costado, la cara de quien habla; al lado, su nombre
    // (con la letra a mano) y lo que dice.
    let dicho = commands
        .spawn((
            Text::new(""),
            piezas.letra(&assets, Letra::Normal, 20.0),
            TextColor(piezas.tinta()),
        ))
        .id();
    let nombre = commands
        .spawn((
            Text::new(""),
            piezas.letra(&assets, Letra::Mano, 21.0),
            TextColor(piezas.mano()),
        ))
        .id();
    let retrato = commands.spawn(crate::rostros::hueco()).id();
    let columna = commands
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            flex_shrink: 1.0,
            min_width: Val::Px(0.0),
            ..default()
        })
        .add_children(&[nombre, dicho])
        .id();
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                padding: UiRect::axes(Val::Px(28.0), Val::Px(16.0)),
                left: Val::Percent(18.0),
                right: Val::Percent(18.0),
                bottom: Val::Px(84.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(16.0),
                ..default()
            },
            Escrito(dicho),
            SoloValle,
            TextoDialogo,
            NombreDelGlobo(nombre),
        ))
        .with_child(piezas.fondo(&assets, "globo_dialogo"))
        .add_children(&[retrato, columna]);
    // La barra de ayuda: cada tecla en su pastilla y la acción en cursiva.
    // Se monta sola cuando cambia lo que hay que decir (`montar_la_ayuda`).
    let filas = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(4.0),
                ..default()
            },
            FilasDeAyuda,
        ))
        .id();
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(20.0),
                bottom: Val::Px(12.0),
                padding: UiRect::axes(Val::Px(14.0), Val::Px(7.0)),
                ..default()
            },
            TextoAyuda,
            AyudaPedida(String::new()),
            SoloValle,
            // Por encima del cuaderno, que si no la tapa.
            GlobalZIndex(12),
        ))
        .with_child(piezas.fondo(&assets, "barra_ayuda"))
        .add_child(filas);
    // Recogida, la ayuda es solo una esquina con «?»: la barra sale unos
    // segundos cuando hay una acción nueva o al pulsar «?».
    let esquina = piezas.tam("ayuda_recogida");
    let interrogacion = commands
        .spawn((
            Text::new(crate::mando::rotulo("?", "")),
            crate::mando::Pastilla,
            TextLayout::no_wrap(),
            piezas.letra(&assets, Letra::Normal, 14.0),
            TextColor(piezas.tinta()),
        ))
        .id();
    let pastilla = commands
        .spawn(Node {
            padding: UiRect::axes(Val::Px(9.0), Val::Px(3.0)),
            ..default()
        })
        .with_child(piezas.fondo(&assets, "pastilla_tecla"))
        .add_child(interrogacion)
        .id();
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(20.0),
                bottom: Val::Px(12.0),
                width: Val::Px(esquina.x),
                height: Val::Px(esquina.y),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            AyudaRecogida,
            SoloValle,
        ))
        .with_child(piezas.fondo(&assets, "ayuda_recogida"))
        .add_child(pastilla);
    // El aviso junto al narrador: en cada renglón, la tecla en su pastilla
    // y lo que hace (E mira, F hace).
    let renglones = TECLAS_DEL_AVISO.map(|tecla| {
        let accion = commands
            .spawn((
                Text::new(""),
                piezas.letra(&assets, Letra::Cursiva, 15.0),
                TextColor(piezas.tinta()),
                // Lo largo se parte en renglones: no se sale de la pantalla.
                Node {
                    max_width: Val::Px(ANCHO_DEL_TEXTO_DEL_AVISO),
                    ..default()
                },
            ))
            .id();
        let letra = commands
            .spawn((
                Text::new(crate::mando::rotulo(tecla, "")),
                crate::mando::Pastilla,
                piezas.letra(&assets, Letra::Normal, 14.0),
                TextColor(piezas.tinta()),
            ))
            .id();
        let pastilla = commands
            .spawn(Node {
                padding: UiRect::axes(Val::Px(9.0), Val::Px(3.0)),
                ..default()
            })
            .with_child(piezas.fondo(&assets, "pastilla_tecla"))
            .add_child(letra)
            .id();
        let renglon = commands
            .spawn(Node {
                column_gap: Val::Px(7.0),
                align_items: AlignItems::Center,
                display: Display::None,
                ..default()
            })
            .add_children(&[pastilla, accion])
            .id();
        (accion, renglon)
    });
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                padding: UiRect::axes(Val::Px(12.0), Val::Px(6.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(4.0),
                ..default()
            },
            Visibility::Hidden,
            AvisoDeAccion { renglones },
            SoloValle,
        ))
        .with_child(piezas.fondo(&assets, "barra_ayuda"))
        .add_children(&renglones.map(|(_, renglon)| renglon));
    let central = papel(
        &mut commands,
        "panel_pausa",
        Node {
            left: Val::Percent(16.0),
            right: Val::Percent(16.0),
            top: Val::Px(110.0),
            ..default()
        },
        Letra::Normal,
        17.0,
        (52.0, 44.0),
    );
    // El balance va encima de todo lo demás.
    commands
        .entity(central)
        .insert((GlobalZIndex(10), PanelCentral));

    // El cuaderno: dos páginas. A la izquierda las fichas; a la derecha, lo
    // que pasó sin ti y las notas. Todo con la letra del narrador.
    let cuaderno = piezas.pieza("cuaderno_doble");
    let q = CUADERNO_PX / cuaderno.tam.0 as f32;
    let alto = cuaderno.tam.1 as f32 * q;
    // La letra cae sobre los renglones pintados: un renglón por línea.
    let paso = cuaderno.medidas["renglon_paso"] * q;
    let primer_renglon = cuaderno.medidas["renglon_y0"] * q;
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(50.0),
                margin: UiRect::left(Val::Px(-CUADERNO_PX / 2.0)),
                top: Val::Px(84.0),
                width: Val::Px(CUADERNO_PX),
                height: Val::Px(alto),
                ..default()
            },
            ImageNode::new(piezas.imagen(&assets, "cuaderno_doble")),
            GlobalZIndex(10),
            Visibility::Hidden,
            Cuaderno,
            SoloValle,
        ))
        .with_children(|hojas| {
            for (pagina, area) in ["fichas", "notas"].into_iter().enumerate() {
                let (x, y, ancho, alto) = cuaderno.areas[area];
                let arriba = primer_renglon - paso * LINEA_BASE;
                hojas.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(x as f32 * q),
                        top: Val::Px(arriba),
                        width: Val::Px(ancho as f32 * q),
                        height: Val::Px((y + alto) as f32 * q - arriba),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    Text::new(""),
                    piezas.letra(&assets, Letra::Mano, paso * 0.82),
                    bevy::text::LineHeight::Px(paso),
                    TextColor(piezas.mano()),
                    Pagina(pagina),
                ));
            }
        });
}

/// Lado del reloj del Valle en pantalla: a 1080 px de alto mide unos 220.
const RELOJ_PX: f32 = 162.0;
/// A qué altura de la línea cae la base de la letra a mano (Caveat).
const LINEA_BASE: f32 = 0.76;
/// Ancho del cuaderno abierto en pantalla.
pub(crate) const CUADERNO_PX: f32 = 1060.0;

/// Dónde cae cada día en el anillo del reloj: el lunes arriba y los demás
/// en el sentido de las agujas (vector unitario, y hacia abajo).
fn sitio_del_dia(dia: Dia) -> Vec2 {
    let a = -std::f32::consts::FRAC_PI_2 + dia as u32 as f32 * std::f32::consts::TAU / 7.0;
    Vec2::new(a.cos(), a.sin())
}

/// El reloj por partes: la luz y la marca de hoy señalan el día de la
/// semana; el centro enseña cuánto lleva el día.
fn mover_el_reloj(
    juego: Res<Juego>,
    mut luz: Query<&mut UiTransform, With<LuzDelReloj>>,
    mut hoy: Query<&mut Node, With<HoyDelReloj>>,
    mut centro: Query<(&mut ImageNode, &CentroDelReloj)>,
) {
    let i = juego.partida.instante_visible();
    if let Ok(mut t) = luz.single_mut() {
        let giro = Rot2::radians(i.dia as u32 as f32 * std::f32::consts::TAU / 7.0);
        if t.rotation != giro {
            t.rotation = giro;
        }
    }
    let k = RELOJ_PX / 256.0;
    if let Ok(mut n) = hoy.single_mut() {
        let sitio = Vec2::splat(RELOJ_PX / 2.0) + sitio_del_dia(i.dia) * RADIO_DE_LOS_DIAS * k
            - Vec2::splat(HOY_PX * k / 2.0);
        let (izquierda, arriba) = (Val::Px(sitio.x), Val::Px(sitio.y));
        if n.left != izquierda || n.top != arriba {
            n.left = izquierda;
            n.top = arriba;
        }
    }
    if let Ok((mut imagen, tiras)) = centro.single_mut() {
        let tira = if juego.partida.mundo.circulo_abierto == 0 {
            &tiras.sombra
        } else {
            &tiras.banda
        };
        if imagen.image != *tira {
            imagen.image = tira.clone();
        }
        let x = cuadro_del_centro(i.hora.0.into(), i.hora.1.into()) as f32 * 160.0;
        let recorte = Some(Rect::new(x, 0.0, x + 160.0, 160.0));
        if imagen.rect != recorte {
            imagen.rect = recorte;
        }
    }
}

/// Cuánto falta, en palabras: en el Valle nadie lleva la cuenta en cifras.
fn texto_plazo(minutos: u32) -> &'static str {
    match minutos {
        0..=89 => "enseguida",
        90..=719 => "hoy",
        720..=2879 => "de aquí a mañana",
        _ => "estos días",
    }
}

/// Cuánto pasó, en palabras.
fn texto_pasado(minutos: u32) -> &'static str {
    match minutos {
        0..=89 => "Pasó un rato.",
        90..=719 => "Pasaron unas horas.",
        720..=2879 => "Pasó el día.",
        _ => "Pasaron varios días.",
    }
}

/// Un texto entre comillas. Si él ya trae las suyas, no se ponen dobles: el
/// que es todo una cita se queda como está, y el que cita algo dentro lo
/// lleva entre comillas altas.
pub(crate) fn entre_comillas(texto: &str) -> String {
    let texto = texto.trim();
    let toda = texto.starts_with('«') && texto.find('»') == Some(texto.len() - '»'.len_utf8());
    if toda {
        return texto.to_owned();
    }
    let mut dentro = texto.replace('«', "“").replace('»', "”");
    // Una cita cortada a la mitad se cierra.
    if dentro.matches('“').count() > dentro.matches('”').count() {
        dentro.push('”');
    }
    format!("«{dentro}»")
}

pub(crate) fn recortar(texto: &str, max: usize) -> String {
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

/// Hacia dónde queda una zona desde donde está el narrador, en palabras del
/// Valle. Norte arriba; el poniente es por donde se va la luz.
fn rumbo(mapa: &Mapa, desde: (f32, f32), zona: &str) -> Option<&'static str> {
    let hasta = mapa
        .datos
        .zonas
        .iter()
        .find(|z| z.id == zona)?
        .forma
        .centro()?;
    Some(rumbo_a(desde, hasta))
}

/// Hacia dónde queda una zona de esta hoja o, si es de otra, el paso por el
/// que se sale hacia ella.
fn hacia_donde(
    p: &Partida,
    mapa: &Mapa,
    hojas: Option<&crate::hojas::Hojas>,
    aqui: (f32, f32),
    zona: &str,
) -> Option<&'static str> {
    // De la cápsula se sale por donde entran los cables: la meseta la rodea y,
    // sin decirlo, quien despierta dentro no ve por dónde.
    if zona == "meseta" && hojas.is_some_and(|h| h.dentro_de_la_capsula(aqui)) {
        return Some("al poniente");
    }
    rumbo(mapa, aqui, zona).or_else(|| {
        let paso = hojas?.paso_hacia(p.guion.circulo, zona)?;
        Some(rumbo_a(aqui, paso))
    })
}

/// Hacia dónde queda un punto del mapa, dicho como lo diría alguien del Valle.
pub(crate) fn rumbo_a(desde: (f32, f32), (x, y): (f32, f32)) -> &'static str {
    let (dx, dy) = (x - desde.0, y - desde.1);
    if dx.hypot(dy) < 220.0 {
        "aquí cerca"
    } else if dx.abs() > dy.abs() {
        if dx > 0.0 {
            "al oriente"
        } else {
            "al poniente"
        }
    } else if dy < 0.0 {
        "al norte"
    } else {
        "al sur"
    }
}

/// Cómo se llama, para el narrador, cada sitio al que se baja.
fn nombre_de_lo_de_abajo(region: &str) -> &'static str {
    match region {
        "galerias_viejas" => "las galerías",
        _ => "la grieta",
    }
}

/// Mientras quede un sitio de abajo sin pisar, el reloj dice dónde está su
/// boca: la parte de trepar y saltar no se encuentra sola.
pub(crate) fn texto_de_lo_de_abajo(
    p: &Partida,
    perfil: &crate::grieta::Perfil,
    aqui: (f32, f32),
) -> Option<String> {
    let (region, boca) = perfil
        .bocas()
        .filter(|(region, _)| !p.mundo.claves.contains_key(&format!("bajo_{region}")))
        .min_by(|a, b| {
            let d = |(_, (x, y)): &(&str, (f32, f32))| (x - aqui.0).hypot(y - aqui.1);
            d(a).total_cmp(&d(b))
        })?;
    // En los primeros círculos la brigada tiene marcado el camino.
    let marcado = if p.guion.circulo <= 2 {
        ", por las banderas"
    } else {
        ""
    };
    Some(format!(
        "bajar a {}, {}{marcado}",
        nombre_de_lo_de_abajo(region),
        rumbo_a(aqui, boca)
    ))
}

/// Lo que el guion dice de una cosa, sin sus notas para quien lo escribe:
/// los huecos reservados van entre paréntesis y no son para leerse aquí.
fn a_la_vista(que: &str) -> String {
    match que.split_once(" (Hueco reservado") {
        Some((antes, _)) => antes.to_owned(),
        None => que.to_owned(),
    }
}

/// El cierre de la semana, contado como lo contaría alguien de la casa: sin
/// contadores ni nombres de variables.
fn texto_balance(b: &Balance, partida: &Partida, mapa: &Mapa) -> String {
    let lugar = |id: &String| {
        partida
            .guion
            .eventos
            .iter()
            .find(|e| &e.id == id)
            .map(|e| mapa.nombre_de_zona(&e.lugar).to_owned())
    };
    let mut t = String::from("Se cierra la semana.\n");
    let mut estuviste: Vec<String> = b.atendidos.iter().filter_map(lugar).collect();
    estuviste.dedup();
    if !estuviste.is_empty() {
        t += &format!("\nEstuviste en: {}.\n", estuviste.join(", "));
    }
    if !b.perdidos.is_empty() {
        t += "\nLo que pasó sin ti:\n";
        for id in &b.perdidos {
            match b
                .notas
                .iter()
                .find(|n| &n.evento == id && !n.texto.is_empty())
            {
                Some(n) if n.quien.is_empty() => t += &format!("{}\n", entre_comillas(&n.texto)),
                Some(n) => t += &format!("{}: {}\n", nombre(&n.quien), entre_comillas(&n.texto)),
                None => {
                    if let Some(l) = lugar(id) {
                        t += &format!("Te esperaron en {l}.\n");
                    }
                }
            }
        }
    }
    if estuviste.is_empty() && b.perdidos.is_empty() {
        t += "\nFue una semana quieta.\n";
    }
    let mut cierre = Vec::new();
    match b.fichas_nuevas.len() {
        0 => {}
        1 => cierre.push("Hay una ficha nueva en el cuaderno.".to_owned()),
        _ => cierre.push("Hay fichas nuevas en el cuaderno.".to_owned()),
    }
    for (quien, v) in &b.vinculos {
        if *v > 0 {
            cierre.push(format!("Estás más cerca de {}.", nombre(quien)));
        } else if *v < 0 {
            cierre.push(format!("{} quedó un poco más lejos.", nombre(quien)));
        }
    }
    match b.promesas_pendientes.len() {
        0 => {}
        1 => cierre.push("Dejaste una promesa sin cumplir.".to_owned()),
        _ => cierre.push("Dejaste promesas sin cumplir.".to_owned()),
    }
    if !cierre.is_empty() {
        t += &format!("\n{}\n", cierre.join("\n"));
    }
    t + "\nEnter para seguir"
}

/// El ancho del cuadro de diálogo, con el sitio de la cara dentro: no
/// cambia según quién hable.
const ANCHO_GLOBO: f32 = 700.0;
/// Lo que separa el cuadro de diálogo del pie de la pantalla.
const PIE_DEL_GLOBO: f32 = 84.0;

/// Dónde va el cuadro de diálogo: siempre en el mismo sitio, centrado al
/// pie de la pantalla, hable quien hable y se mire desde donde se mire.
/// Devuelve la izquierda, el ancho y lo que lo separa del pie.
fn lugar_del_globo(pantalla: Vec2) -> (Val, Val, Val) {
    let ancho = ANCHO_GLOBO.min((pantalla.x - 32.0).max(240.0));
    (
        Val::Px(((pantalla.x - ancho) / 2.0).max(16.0)),
        Val::Px(ancho),
        Val::Px(PIE_DEL_GLOBO),
    )
}

fn texto_nota(n: &yssa_core::partida::Nota) -> String {
    // Sin cifras: el día basta. La semana se nota en lo que dicen.
    let dia = nombre_dia(n.cuando.dia);
    let cuando = format!("Un {dia}");
    if n.quien.is_empty() {
        format!("{cuando}. {}", entre_comillas(&n.texto))
    } else {
        format!(
            "{cuando}. {}: {}",
            nombre(&n.quien),
            entre_comillas(&n.texto)
        )
    }
}

/// Cuánto pesa una nota de lo que pasó sin ti: la casa primero.
fn peso(quien: &str) -> u8 {
    match quien {
        "ari" | "noa" | "clara" => 3,
        "edda" | "vera" | "orla" => 2,
        _ => 1,
    }
}

/// La vuelta tras mirar varias semanas: un solo cierre, con las tres notas
/// que más duelen. Lo demás espera en el cuaderno.
fn texto_regreso(balances: &[Balance]) -> String {
    let mut notas: Vec<_> = balances
        .iter()
        .flat_map(|b| b.notas.iter())
        .filter(|n| !n.texto.is_empty())
        .collect();
    let total = notas.len();
    // Las que más pesan; a igual peso, las más antiguas. Luego, en su orden.
    let mut orden: Vec<usize> = (0..total).collect();
    orden.sort_by_key(|&i| std::cmp::Reverse(peso(&notas[i].quien)));
    orden.truncate(3);
    orden.sort_unstable();
    notas = orden.into_iter().map(|i| notas[i]).collect();
    let mut t = String::from("Volviste semanas después.\n");
    if notas.is_empty() {
        t += "\nNadie dejó dicho nada.\n";
    }
    for n in &notas {
        t += &format!("\n{}\n", texto_nota(n));
    }
    if total > notas.len() {
        t += "\nLo demás está en el cuaderno.\n";
    }
    t + "\nEnter para seguir"
}

fn pintar_interfaz(
    juego: Res<Juego>,
    mapa: Res<MapaDelValle>,
    bitacora: Res<Bitacora>,
    dialogo: Res<Dialogo>,
    paneles: Res<Paneles>,
    depurar: Res<Depurar>,
    perfil: Res<crate::grieta::Perfil>,
    terraza: Res<crate::terraza::Terraza>,
    progresion: Res<ProgresionDelValle>,
    narrador: Query<&Transform, With<Narrador>>,
    (
        vida,
        rutinas,
        oficio,
        cielo,
        espera,
        hojas,
        interiores,
        banco,
        luces,
        tablero,
        cabina,
        tercera,
    ): (
        Res<crate::vida::VidaDelValle>,
        Res<crate::vecindario::RutinasDelValle>,
        Res<crate::oficio::OficioDelValle>,
        Res<crate::clima::ClimaDelValle>,
        Res<crate::esperar::Espera>,
        Res<crate::hojas::Hojas>,
        Res<crate::interiores::Interiores>,
        Res<crate::banco::Banco>,
        Res<crate::matriz::Luces>,
        Res<crate::agenda::Tablero>,
        Res<crate::capsula::Cabina>,
        Res<crate::tercera::Tercera>,
    ),
    ventana: Query<&Window>,
    mut textos: ParamSet<(
        Query<(&Escrito, &mut Visibility), With<TextoReloj>>,
        Query<(&Escrito, &mut Visibility), With<TextoMargen>>,
        Query<(&Escrito, &NombreDelGlobo, &mut Visibility, &mut Node), With<TextoDialogo>>,
        Query<&mut AyudaPedida, With<TextoAyuda>>,
        Query<(&Escrito, &mut Visibility), With<PanelCentral>>,
        Query<&mut Visibility, With<Cuaderno>>,
    )>,
    mut letras: Query<&mut Text, Without<Pagina>>,
    mut paginas: Query<(&mut Text, &Pagina)>,
    mut escritos: Local<[String; 3]>,
) {
    let p = &juego.partida;
    let mapa = &mapa.0;
    let aqui = narrador
        .single()
        .map(|t| a_px(mapa, t.translation.truncate()))
        .unwrap_or_default();
    let ver = |si: bool| {
        if si {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        }
    };
    if let Ok((escrito, mut v)) = textos.p0().single_mut()
        && let Ok(mut t) = letras.get_mut(escrito.0)
    {
        // Junto al reloj, qué día es, dónde estás y quién te espera. Sin
        // cifras: la semana se dice en letra y la hora la da el anillo.
        let mut s = yssa_core::agenda::dia_en_letras(p.instante_visible());
        s.push('\n');
        s += p
            .mundo
            .zona
            .as_deref()
            .map(|z| mapa.nombre_de_zona(z))
            .or_else(|| {
                // Al pie de un sitio cerrado se lee qué lo cierra.
                let z = mapa.zona_en(aqui.0, aqui.1)?;
                crate::puertas::no_se_entra(p, &z.id)
            })
            .unwrap_or("En el camino");
        // El tiempo que hace, si hay algo que contar; abajo no se sabe.
        let tiempo = cielo.tiempo().nombre();
        if !tiempo.is_empty() && !perfil.activo && hojas.a_la_intemperie(p) {
            s += &format!(" · {tiempo}");
        }
        // Dentro de una casa no se sabe hacia dónde queda nada.
        let con_rumbo = !hojas.bajo_techo();
        if let Some(pasa) = espera.rotulo() {
            s += &format!("\n{pasa}…");
        }
        for (e, quedan) in p.eventos_abiertos() {
            let hacia = hacia_donde(p, mapa, Some(&hojas), aqui, &e.lugar)
                .filter(|_| con_rumbo)
                .map(|r| format!(", {r}"))
                .unwrap_or_default();
            s += &format!(
                "\nTe esperan: {}{hacia}, {}",
                mapa.nombre_de_zona(&e.lugar),
                texto_plazo(quedan as u32)
            );
        }
        // A la puerta de una casa: se entra pisando el felpudo.
        if hojas.en_el_valle()
            && !perfil.activo
            && !crate::regreso::es(p)
            && let Some((_, nombre, _, _)) =
                crate::interiores::puerta_a_mano(&interiores, mapa, aqui)
        {
            s += &format!("\nSe entra: {nombre}");
        }
        v.set_if_neq(ver(!paneles.cuaderno));
        // Se compara con lo último escrito y no con lo que hay: otros lo
        // traducen a las teclas o los botones de cada cual.
        if escritos[0] != s {
            t.0.clone_from(&s);
            escritos[0] = s;
        }
    }
    if let Ok((escrito, mut v)) = textos.p1().single_mut()
        && let Ok(mut t) = letras.get_mut(escrito.0)
    {
        // Con el cuaderno o el balance abiertos, las notas al margen se apartan.
        // Una sola nota a la vista, y solo un rato; las anteriores se leen
        // en el cuaderno.
        let nota = bitacora.a_la_vista();
        let en_la_mano = p.mundo.en_la_mano.is_some();
        v.set_if_neq(ver(paneles.balances.is_empty()
            && !paneles.cuaderno
            && (nota.is_some() || en_la_mano)));
        let mut s = nota.unwrap_or_default().to_owned();
        if let Some(f) = p
            .mundo
            .en_la_mano
            .as_ref()
            .and_then(|id| p.guion.fichas.iter().find(|f| f.id == *id))
        {
            if !s.is_empty() {
                s += "\n\n";
            }
            s += &format!(
                "Llevas a la vista: {}",
                entre_comillas(&recortar(&f.texto, 90))
            );
        }
        if escritos[1] != s {
            t.0.clone_from(&s);
            escritos[1] = s;
        }
    }
    // En px de la interfaz, que en ventanas pequeñas se encoge.
    let pantalla = ventana
        .single()
        .map(|v| Vec2::new(v.width(), v.height()))
        .map(|v| v / escala_de_interfaz(v))
        .unwrap_or(Vec2::new(1280.0, 800.0));
    if let Ok((escrito, nombre_del_globo, mut v, mut nodo)) = textos.p2().single_mut() {
        // Los globos no se montan sobre el balance ni sobre el cuaderno.
        v.set_if_neq(ver(!dialogo.cola.is_empty()
            && !paneles.a_pantalla_limpia()
            && !paneles.cuaderno));
        let (izquierda, ancho, abajo) = lugar_del_globo(pantalla);
        if nodo.left != izquierda || nodo.width != ancho || nodo.bottom != abajo {
            nodo.left = izquierda;
            nodo.right = Val::Auto;
            nodo.width = ancho;
            nodo.bottom = abajo;
        }
        if let Some((quien, texto)) = dialogo.cola.first() {
            if let Ok(mut t) = letras.get_mut(escrito.0)
                && t.0 != *texto
            {
                t.0 = texto.clone();
            }
            let firma = quien.strip_prefix('~').map_or(quien.as_str(), |_| "");
            if let Ok(mut t) = letras.get_mut(nombre_del_globo.0)
                && t.0 != firma
            {
                t.0 = firma.to_owned();
            }
        }
    }
    if let Ok(mut pedida) = textos.p3().single_mut() {
        let mut s =
            String::from("WASD o flechas  caminar     E  mirar de cerca     Tab  cuaderno     ");
        if camara_aqui(&progresion.0, p.mundo.zona.as_deref())
            .is_some_and(|c| !perfil.activo && camara_abierta(c, p))
        {
            s += "Q  mirar por la cámara";
        }
        if depurar.0 {
            s += "     Pruebas (F1): Q desde cualquier sitio";
        }
        if perfil.activo {
            s = String::from("A D  andar     W S  cuerdas     Espacio  saltar     ");
            s += if let Some(pista) = perfil.pista_de_atajo {
                pista
            } else if let Some(pista) = perfil.pista_de_region {
                pista
            } else if perfil.secreto_a_mano().is_some() {
                "E  mirar de cerca"
            } else if perfil.junto_al_maestro(terraza.visitada()) {
                "E  hablar con Joel"
            } else if perfil.junto_a_la_camara() && terraza.recien_vuelto() {
                "Para volver a mirar, apártate y regresa"
            } else if perfil.junto_a_la_camara() {
                "Quédate quieto junto a la cámara"
            } else if perfil.en_la_boca() {
                "E o seguir subiendo  salir por la boca"
            } else if perfil.escenario.cerca_de_la_camara(&perfil.cuerpo) {
                "Ponte delante del hueco de la cámara"
            } else if perfil.cual() == crate::grieta::GALERIAS {
                "La cámara está al fondo, pasada el agua"
            } else {
                "La cámara está al otro lado, abajo"
            };
        } else if let Some((_, _, que)) = crate::atajos::porton_a_mano(&perfil, &juego, aqui) {
            s = format!("E  {que}\n{}", s.replace("E  mirar de cerca     ", ""));
        } else if let Some(region) = perfil.region_de_la_boca(aqui) {
            // Un solo aviso de E: junto a la boca, E es bajar. Se llama
            // igual que en la seña del reloj, para que sea el mismo sitio.
            s = format!(
                "E  Bajar por la boca de {}\n{}",
                nombre_de_lo_de_abajo(region),
                s.replace("E  mirar de cerca     ", "")
            );
        } else if let Some(id) = a_mano(
            p,
            mapa,
            aqui,
            hojas.bajo_techo().then_some(&interiores.casas),
        ) {
            let que = match mapa.rincon(id) {
                Some(r) => r.nombre.clone(),
                None => p
                    .guion
                    .descubrimientos
                    .iter()
                    .find(|d| d.id == id)
                    .map(|d| recortar(&a_la_vista(&d.que), 150))
                    .unwrap_or_default(),
            };
            s = format!("E  {que}\n{s}");
        }
        // Hay cosas que solo pasan al otro lado del cristal.
        if let Some(que) = crate::desvios::lo_de_afuera(p, hojas.mira_afuera()) {
            s = format!("Q  {que}\n{s}");
        }
        if !perfil.activo
            && let Some(d) = crate::desvios::a_mano(p)
        {
            s = format!("X  {}\n{s}", recortar(&d.que, 150));
        }
        // Lo de cada día: lo que hay delante (una mata, un bancal) y, si
        // no, un quehacer, un rato con alguien, su historia.
        if !perfil.activo && dialogo.vacio() {
            if crate::regreso::es(p) {
                if let Some(que) = crate::brote::en_la_barra(p, mapa, aqui) {
                    s = format!("{que}\n{s}");
                }
            } else if let Some(o) = crate::promesas::a_mano(p) {
                s = format!("F  {}\n{s}", crate::promesas::accion(&o));
            } else if crate::banco::a_mano(p) {
                s = format!("F  Ponerte al banco de medir\n{s}");
            } else if crate::contemplar::a_mano(p) {
                s = format!("F  Mirar por la cubierta\n{s}");
            } else if crate::matriz::a_mano(p) {
                s = format!("F  Ponerte a la matriz de luces\n{s}");
            } else if let Some(receta) =
                crate::interiores::en_el_banco(p, &interiores, &oficio.0, &vida.0, aqui)
            {
                s = format!("F  Hacer {} aquí\n{s}", receta.nombre.to_lowercase());
            } else if let Some(trato) = crate::interiores::a_mano(p, &interiores, aqui) {
                s = format!("F  {}\n{s}", interiores.casas.accion(&trato));
            } else if let Some(faena) = crate::oficio::a_mano(p, &oficio.0, aqui) {
                s = format!("F  {}\n{s}", oficio.0.accion(&faena));
            } else if let Some(oferta) = crate::vida::a_mano(p, &vida.0, &rutinas.0) {
                s = format!("F  {}\n{s}", vida.0.accion(&oferta, &p.mundo));
            }
        }
        // Quedarse quieto también es hacer algo: que pase el rato.
        if !perfil.activo && dialogo.vacio() {
            s = format!("{}     T  {}", s.trim_end(), crate::esperar::lo_del_rato(p));
            if let Some(que) = crate::esperar::lo_de_la_luz(p) {
                s += &format!("     G  {que}");
            }
        }
        if perfil.activo
            && (p.mundo.habilidades.contains("zancada") || parametro("saberes").is_some())
        {
            s = s.replacen(
                "Espacio  saltar     ",
                "Espacio  saltar     Mayús  zancada     ",
                1,
            );
        }
        // Con el cuaderno abierto, la barra dice cómo se usa.
        if paneles.cuaderno {
            s = match paneles.hoja {
                0 if fichas_del_cuaderno(p).is_empty() => {
                    String::from("A D  pasar hoja     Tab  cerrar")
                }
                0 => String::from(
                    "W S  elegir     Enter  tomar un cabo y atarlo     L  llevar a la vista     A D  pasar hoja     Tab  cerrar",
                ),
                1 if crate::esperar::su_hora(p, &vida.0, &rutinas.0, paneles.cursor())
                    .is_some() =>
                {
                    String::from(
                        "W S  elegir     T  esperar a su hora     A D  pasar hoja     Tab  cerrar",
                    )
                }
                1 => String::from("W S  elegir     A D  pasar hoja     Tab  cerrar"),
                crate::oficio::HOJA => {
                    String::from("W S  elegir     F  hacerlo     A D  pasar hoja     Tab  cerrar")
                }
                crate::banco::HOJA => {
                    String::from("W S  elegir     F  hacerlo     Tab  dejar el banco")
                }
                crate::matriz::HOJA => crate::matriz::ayuda(&luces),
                crate::agenda::HOJA => {
                    String::from("A D  otro día     W S  elegir     F  ir     C  cerrar")
                }
                crate::capsula::HOJA => {
                    String::from("W S  elegir     F  atarlo aquí     Tab  dejar la consola")
                }
                crate::buscar::HOJA => {
                    String::from("W S  elegir     Enter  ir en su busca     Tab  cerrar")
                }
                _ => String::from("A D  pasar hoja     Tab  cerrar"),
            };
        } else if perfil.en_capsula {
            s = crate::capsula::ayuda(&cabina, !dialogo.vacio()).into();
        } else if !perfil.en_camara {
            s = s.trim_end().to_owned();
            if crate::agenda::se_lleva(p) {
                s += "     C  agenda";
            }
            if !perfil.activo && !crate::hojas::encerrado(p) {
                s += "     B  buscar a alguien";
            }
            s += "     Esc  pausa     ?  recoger";
            let (arriba, siempre) = s.rsplit_once('\n').unwrap_or(("", &s));
            let mut barra = en_renglones(siempre, pantalla.x);
            // En su renglón, si la barra ya va llena.
            if tercera.se_gira() {
                barra += if barra.contains('\n') { "     " } else { "\n" };
                barra += crate::tercera::AYUDA;
            }
            s = if arriba.is_empty() {
                barra
            } else {
                format!("{arriba}\n{barra}")
            };
        }
        if pedida.0 != s {
            pedida.0 = s;
        }
    }
    if let Ok((escrito, mut v)) = textos.p4().single_mut()
        && let Ok(mut t) = letras.get_mut(escrito.0)
    {
        let quiere = if let Some(apertura) = &paneles.apertura {
            Some(apertura.clone())
        } else if let [b] = paneles.balances.as_slice() {
            Some(texto_balance(b, p, mapa))
        } else if !paneles.balances.is_empty() {
            Some(texto_regreso(&paneles.balances))
        } else if p.terminada() {
            Some(texto_fin(p))
        } else {
            None
        };
        v.set_if_neq(ver(quiere.is_some()));
        if let Some(s) = quiere.filter(|s| *s != escritos[2]) {
            t.0.clone_from(&s);
            escritos[2] = s;
        }
    }
    // El cuaderno se abre con sus dos páginas, si no hay nada que leer antes.
    let abierto = paneles.cuaderno
        && paneles.apertura.is_none()
        && paneles.balances.is_empty()
        && !p.terminada();
    if let Ok(mut v) = textos.p5().single_mut() {
        v.set_if_neq(ver(abierto));
    }
    if abierto {
        let (izquierda, derecha) = if paneles.hoja == 0 {
            paginas_del_cuaderno(p, &paneles, &bitacora)
        } else if paneles.hoja == crate::oficio::HOJA {
            crate::oficio::paginas(p, &oficio.0, &vida.0, mapa, &paneles)
        } else if paneles.hoja == crate::interiores::HOJA {
            crate::interiores::paginas(p, &interiores, &oficio.0)
        } else if paneles.hoja == crate::banco::HOJA {
            crate::banco::paginas(p, &paneles, &banco)
        } else if paneles.hoja == crate::capsula::HOJA {
            crate::capsula::paginas(p, &paneles, &cabina)
        } else if paneles.hoja == crate::matriz::HOJA {
            crate::matriz::paginas(p, &luces)
        } else if paneles.hoja == crate::agenda::HOJA {
            crate::agenda::paginas(p, &paneles, &tablero, &hojas, &interiores, aqui)
        } else if paneles.hoja == crate::buscar::HOJA {
            crate::buscar::paginas(p, &vida.0, &rutinas.0, &hojas, &paneles, aqui)
        } else {
            crate::vida::paginas(p, &vida.0, &rutinas.0, mapa, &paneles)
        };
        for (mut t, pagina) in &mut paginas {
            let texto = if pagina.0 == 0 { &izquierda } else { &derecha };
            if t.0 != *texto {
                t.0 = texto.clone();
            }
        }
    }
}

/// La barra de teclas en los renglones que haga falta para que quepa en una
/// pantalla de `ancho` px de la interfaz. Lo que ocupa cada tecla con su
/// acción es a ojo, tirando a largo.
fn en_renglones(barra: &str, ancho: f32) -> String {
    let mut s = String::new();
    let mut va = 0.0;
    for pieza in barra.split("     ").filter(|p| !p.is_empty()) {
        let mide = pieza.chars().count() as f32 * 6.5 + 40.0;
        if va > 0.0 {
            let cabe = va + mide <= ancho - 60.0;
            s += if cabe { "     " } else { "\n" };
            va = if cabe { va } else { 0.0 };
        }
        s += pieza;
        va += mide;
    }
    s
}

fn mostrar_segun_vista(
    mut commands: Commands,
    vista: Res<Vista>,
    altura: Res<Altura>,
    mut camara_valle: Query<
        (Entity, &mut Camera, Has<IsDefaultUiCamera>),
        (With<CamaraValle>, Without<crate::camara::CamaraNarrador>),
    >,
    mut camara_3d: Query<(Entity, &mut Camera), With<crate::camara::CamaraNarrador>>,
    (perfil, portada, visita, lamina, pausa): (
        Res<crate::grieta::Perfil>,
        Res<crate::portada::Portada>,
        Res<crate::promesas::Visita>,
        Res<crate::promesas::LaminaPuesta>,
        Res<crate::interfaz::Pausa>,
    ),
    mut solo_valle: Query<
        (
            &mut Node,
            Has<PanelCentral>,
            Has<Cuaderno>,
            Has<RelojDelValle>,
            Has<TextoReloj>,
        ),
        (With<SoloValle>, Without<SoloAcoplado>),
    >,
    mut solo_acoplado: Query<&mut Node, (With<SoloAcoplado>, Without<SoloValle>)>,
) {
    let (Ok((valle, mut c2, interfaz_en_valle)), Ok((sala, mut c3))) =
        (camara_valle.single_mut(), camara_3d.single_mut())
    else {
        return;
    };
    // A ras de mapa solo pinta la cámara del mapa; arriba del todo, solo la de
    // la sala. Entre medias pintan las dos: la sala debajo y el mapa encima,
    // sin borrar, encogiéndose sobre la mesa.
    let (mapa_activo, sala_activa) = (altura.s < 1.0, altura.s > 0.0);
    let de_visita = lamina.0 && visita.en_curso() && !pausa.abierta;
    let pinta = mapa_activo && !portada.tapa_el_mapa() && !de_visita;
    if c2.is_active != pinta {
        c2.is_active = pinta;
    }
    if c3.is_active != sala_activa {
        c3.is_active = sala_activa;
    }
    // Dentro de una cámara de grieta, debajo pinta la cámara de la terraza.
    let fondo = if sala_activa || perfil.en_camara || perfil.en_capsula {
        ClearColorConfig::None
    } else {
        ClearColorConfig::Custom(PAPEL_MAPA)
    };
    if !matches!(
        (&c2.clear_color, &fondo),
        (ClearColorConfig::None, ClearColorConfig::None)
            | (ClearColorConfig::Custom(_), ClearColorConfig::Custom(_))
    ) {
        c2.clear_color = fondo;
    }
    // La interfaz se dibuja sobre la cámara que pinta encima. En la portada no
    // se dibuja: se la queda una cámara apagada (`portada::Limbo`).
    if portada.sin_interfaz() {
        if interfaz_en_valle {
            commands.entity(valle).remove::<IsDefaultUiCamera>();
        }
        commands.entity(sala).remove::<IsDefaultUiCamera>();
    } else if interfaz_en_valle != mapa_activo {
        let (activa, otra) = if mapa_activo {
            (valle, sala)
        } else {
            (sala, valle)
        };
        commands.entity(activa).insert(IsDefaultUiCamera);
        commands.entity(otra).remove::<IsDefaultUiCamera>();
    }
    let en_valle = *vista == Vista::Valle;
    let mostrar = |si: bool| if si { Display::Flex } else { Display::None };
    for (mut n, central, cuaderno, reloj, hora) in &mut solo_valle {
        let central = central || cuaderno;
        // Dentro de una cámara no hay reloj ni notas: solo el cuaderno.
        // Fuera, el reloj del Valle (sin cifras) se ve siempre, también en
        // la grieta: quien entra a la cámara sabe qué día deja atrás.
        // En la cápsula el calendario del Valle no va con este reloj.
        let parado = perfil.en_capsula && (reloj || hora);
        let quiere = mostrar(en_valle && !parado && (central || !perfil.en_camara));
        // Tocar un nodo obliga a medir otra vez toda la interfaz.
        if n.display != quiere {
            n.display = quiere;
        }
    }
    for mut n in &mut solo_acoplado {
        let quiere = mostrar(!en_valle);
        if n.display != quiere {
            n.display = quiere;
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn el_estado_para_pruebas_sigue_siendo_json_con_el_mundo() {
        let guion = guion::leer(GUION_CIRCULO_0).unwrap();
        let mut p = Partida::nueva(guion, Mundo::default(), 7);
        p.mundo.zona = Some("grietas_norte".into());
        p.mundo.habilidades.insert("lampara".into());
        let mundo = progresion::leer(PROGRESION_RON).unwrap();
        let base = texto_estado(&p, (1.0, 2.0), Vista::Valle);
        let s = con_el_mundo(base, &p, &mundo, Some((930.0, 616.0)), None);
        assert!(
            s.contains(r#""claves":{},"region":"grietas_del_norte","vista_region":"Perfil""#),
            "{s}"
        );
        assert!(
            s.ends_with(r#""habilidades":["lampara"],"perfil":{"x":930,"y":616},"camara":null}"#),
            "{s}"
        );
        assert_eq!(s.matches('{').count(), s.matches('}').count());
        let dentro = con_el_mundo(s, &p, &mundo, None, Some(r#"{"id":"terraza_alta"}"#.into()));
        assert!(dentro.ends_with(r#""perfil":null,"camara":{"id":"terraza_alta"}}"#));
    }

    use super::*;

    #[test]
    fn lo_que_se_pide_llevar_se_lee_por_pares() {
        assert_eq!(
            materias_pedidas(Some("fruto:3, cordel:2")),
            vec![("fruto".to_owned(), 3), ("cordel".to_owned(), 2)]
        );
        assert!(materias_pedidas(Some("fruto, :2, vela:-1, x:y")).is_empty());
        assert!(materias_pedidas(None).is_empty());
    }

    #[test]
    fn la_interfaz_se_encoge_en_ventanas_pequenas_y_no_se_agranda() {
        assert_eq!(escala_de_interfaz(Vec2::new(1280.0, 800.0)), 1.0);
        assert_eq!(escala_de_interfaz(Vec2::new(2560.0, 1440.0)), 1.0);
        assert!((escala_de_interfaz(Vec2::new(640.0, 400.0)) - 0.5).abs() < 1e-6);
        // Una ventana ancha y baja manda por el alto.
        assert!((escala_de_interfaz(Vec2::new(1280.0, 540.0)) - 0.75).abs() < 1e-6);
        assert_eq!(
            escala_de_interfaz(Vec2::new(200.0, 100.0)),
            INTERFAZ_MAS_PEQUENA
        );
    }
    use yssa_core::partida::Nota;

    #[test]
    fn la_barra_de_noche_no_se_sale_de_la_pantalla() {
        let de_dia = "WASD o flechas  caminar     E  mirar de cerca     Tab  cuaderno     T  dejar pasar el rato     B  buscar a alguien     Esc  pausa     ?  recoger";
        assert_eq!(en_renglones(de_dia, 1280.0), de_dia);
        let de_noche = de_dia.replace("     B", "     G  dormir hasta que vuelva la luz     B");
        let dos = en_renglones(&de_noche, 1280.0);
        assert_eq!(dos.lines().count(), 2, "{dos}");
        assert_eq!(dos.replace('\n', "     "), de_noche);
        assert_eq!(en_renglones(&de_noche, 1700.0), de_noche);
    }

    #[test]
    fn la_barra_de_ayuda_separa_teclas_y_acciones() {
        let filas =
            pares_de_ayuda("E  Bajar por la boca\nWASD o flechas  caminar     Tab  cuaderno     ");
        assert_eq!(filas.len(), 2);
        assert_eq!(filas[0], vec![(Some("E"), "Bajar por la boca")]);
        assert_eq!(
            filas[1],
            vec![
                (Some("WASD o flechas"), "caminar"),
                (Some("Tab"), "cuaderno")
            ]
        );
        // Una frase sin tecla va sola.
        let filas = pares_de_ayuda("A D  andar     Quédate quieto junto a la cámara");
        assert_eq!(filas[0][1], (None, "Quédate quieto junto a la cámara"));
    }

    #[test]
    fn los_rotulos_del_mapa_se_atenuan_al_acercarse() {
        assert_eq!(rotulos_al_acercarse(1.0), 1.0);
        assert!(rotulos_al_acercarse(CERCANIA_JUNTO_A_ALGUIEN) < 0.25);
        // De paseo ya no se ven: desde que la cámara va cerca, eran letras
        // enormes a media tinta cruzando la calle.
        assert_eq!(rotulos_al_acercarse(CERCANIA_DE_PASEO), 0.0);
        assert!(rotulos_al_acercarse(1.5) < 1.0);
    }

    #[test]
    fn el_plazo_se_dice_en_palabras() {
        for minutos in [0, 30, 180, 240, 1000, 5000, 20000] {
            assert!(!texto_plazo(minutos).chars().any(|c| c.is_ascii_digit()));
            assert!(!texto_pasado(minutos).chars().any(|c| c.is_ascii_digit()));
        }
        assert_eq!(texto_plazo(180), "hoy");
        // El lunes cae arriba del anillo y el sábado, a la izquierda.
        assert!(sitio_del_dia(Dia::Lunes).y < -0.99);
        // La ayuda: sale con una acción nueva, se gasta y «?» la alterna.
        assert_eq!(ayuda_tras(0.0, 0.1, true, false), DURA_LA_AYUDA);
        assert!((ayuda_tras(5.0, 0.5, false, false) - 4.5).abs() < 1e-6);
        assert_eq!(ayuda_tras(0.2, 0.5, false, false), 0.0);
        assert_eq!(ayuda_tras(0.0, 0.1, false, true), DURA_LA_AYUDA);
        assert_eq!(ayuda_tras(3.0, 0.1, true, true), 0.0);
        // El aviso de E junto al narrador.
        let mapa = "WASD o flechas  caminar     E  mirar de cerca     Tab  cuaderno";
        assert_eq!(accion_de_e(mapa, false), None);
        assert_eq!(
            accion_de_e("A D  andar     E  hablar con Mara     Esc  pausa", true),
            Some("hablar con Mara")
        );
        assert_eq!(
            accion_de_e("A D  andar     E  mirar de cerca", true),
            Some("mirar de cerca")
        );
        assert_eq!(
            accion_de_e("E  Bajar por la boca de la grieta\nWASD  caminar", false),
            Some("Bajar por la boca de la grieta")
        );
        assert_eq!(accion_de_e("A D  andar     Esc  pausa", true), None);
        assert_eq!(cuadro_del_centro(0, 0), 0);
        // El cuaderno no se desborda: con poco sitio enseña menos fichas,
        // pero siempre la del cursor.
        assert_eq!(renglones("\n» corta"), 1);
        assert_eq!(renglones(&"x".repeat(LETRAS_POR_RENGLON + 1)), 2);
        assert_eq!(ventana_de_fichas(&[2, 2, 2, 2, 2], 0, 15), (0, 4));
        assert_eq!(ventana_de_fichas(&[3, 3, 3, 3, 3], 2, 9), (1, 3));
        assert_eq!(ventana_de_fichas(&[5, 5, 5], 1, 7), (1, 2));
        assert_eq!(ventana_de_fichas(&[9, 9], 1, 3), (1, 2));
        assert_eq!(cuadro_del_centro(12, 0), 4);
        assert_eq!(cuadro_del_centro(23, 59), 7);
        let s = sitio_del_dia(Dia::Sabado);
        assert!(s.x < -0.9 && s.y > 0.0, "{s}");
    }

    #[test]
    fn el_aviso_del_pie_dice_lo_de_afuera_y_lo_que_no_tiene_vuelta() {
        let capsula = "X  Activarlo.\nQ  Volver a la cápsula\nF  Ponerte a la matriz\nE  mirar de cerca     Q  mirar por la cámara";
        assert_eq!(
            acciones_a_mano(capsula, false),
            [
                None,
                Some("Ponerte a la matriz"),
                Some("Volver a la cápsula"),
                Some("Activarlo.")
            ]
        );
        // Lo de siempre se queda en la barra de ayuda.
        assert_eq!(
            acciones_a_mano("E  mirar de cerca     Q  mirar por la cámara", false),
            [None; TECLAS_DEL_AVISO.len()]
        );
    }

    fn partida() -> Partida {
        Partida::nueva(guion::leer(GUION_CIRCULO_0).unwrap(), Mundo::default(), 7)
    }

    /// Toda zona que nombra el guion tiene que existir en el mapa, o el jugador
    /// no podría llegar nunca.
    #[test]
    fn el_mapa_tiene_todas_las_zonas_del_guion() {
        let g = guion::leer(GUION_CIRCULO_0).unwrap();
        let mapa = cargar_mapa();
        let en_mapa = |z: &str| mapa.datos.zonas.iter().any(|m| m.id == z);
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

    /// A toda zona con forma se puede llegar andando: hay suelo pisable desde
    /// el que el juego reconoce la zona.
    #[test]
    fn se_puede_pisar_cada_zona() {
        let mapa = cargar_mapa();
        let mut sin_suelo = Vec::new();
        for z in &mapa.datos.zonas {
            let Some((cx, cy)) = z.forma.centro() else {
                continue;
            };
            let (x, y) = mapa.caminable_cerca(cx, cy);
            if mapa.zona_en(x, y).map(|m| m.id.as_str()) != Some(z.id.as_str())
                // Un cuarto dentro de otra zona puede ganarle al centro.
                && !(0..400).any(|k| {
                    let a = k as f32 * 0.37;
                    let r = (k / 20) as f32 * 8.0;
                    let (px, py) = (cx + a.cos() * r, cy + a.sin() * r);
                    mapa.caminable(px, py)
                        && mapa.zona_en(px, py).map(|m| m.id.as_str()) == Some(z.id.as_str())
                })
            {
                sin_suelo.push(z.id.clone());
            }
        }
        assert!(sin_suelo.is_empty(), "zonas sin suelo: {sin_suelo:?}");
    }

    /// Cada rincón con descubrimiento en el guion se alcanza de verdad: hay
    /// suelo pisable, en la zona que pide el guion, a distancia de mirarlo.
    #[test]
    fn los_rincones_del_guion_se_alcanzan() {
        let p = partida();
        let mapa = cargar_mapa();
        let mut lejos = Vec::new();
        for r in &mapa.rincones {
            let Some(d) = p.guion.descubrimientos.iter().find(|d| d.id == r.id) else {
                continue;
            };
            let hay = (0..600).any(|k| {
                let a = k as f32 * 0.37;
                let radio = (k / 20) as f32 * 3.5;
                let (x, y) = (r.pos.0 + a.cos() * radio, r.pos.1 + a.sin() * radio);
                mapa.caminable(x, y)
                    && mapa.alcanza_rincon(&r.id, x, y)
                    && mapa.zona_en(x, y).map(|z| z.id.as_str()) == Some(d.zona.as_str())
            });
            if !hay {
                lejos.push(r.id.clone());
            }
        }
        assert!(lejos.is_empty(), "rincones inalcanzables: {lejos:?}");
    }

    #[test]
    fn el_mapa_cabe_en_la_mesa_y_va_y_vuelve() {
        let mapa = cargar_mapa();
        let esquina = Vec2::new(
            mapa.datos.tamano.0 as f32 / 2.0,
            mapa.datos.tamano.1 as f32 / 2.0,
        );
        for p in [esquina, -esquina, Vec2::new(esquina.x, -esquina.y)] {
            let sala = a_sala(&mapa, p);
            assert!((sala.x - MESA_CENTRO.x).abs() < MESA_TAMANO.x / 2.0);
            assert!((sala.z - MESA_CENTRO.z).abs() < MESA_TAMANO.z / 2.0);
            assert!(de_sala(&mapa, sala).distance(p) < 0.5);
        }
        // El norte del mapa queda hacia el público (+Z).
        assert!(a_sala(&mapa, Vec2::Y * 100.0).z > a_sala(&mapa, Vec2::ZERO).z);
    }

    /// En los círculos 0 y 1 la mesa no tiene borde: la llanura la tapa
    /// entera. En el 2, cuando ya son personas, ha desaparecido.
    #[test]
    fn la_llanura_tapa_la_mesa_hasta_el_circulo_1() {
        use yssa_core::Circulo;
        assert_eq!(
            opacidad_llanura(Circulo::Valle.parametros().abstraccion),
            1.0
        );
        assert_eq!(
            opacidad_llanura(Circulo::Relojes.parametros().abstraccion),
            1.0
        );
        assert_eq!(
            opacidad_llanura(Circulo::Aplauso.parametros().abstraccion),
            0.0
        );
    }

    /// Con la colisión estricta (#60) lo esencial sigue unido andando: la
    /// casa, el mirador, el puente azul y el norte de la grieta.
    #[test]
    fn lo_esencial_sigue_unido_andando() {
        let mapa = cargar_mapa();
        let casa = salida(&mapa);
        let cerca = |x: f32, y: f32| mapa.caminable_cerca(x, y);
        let mirador = mapa
            .datos
            .zonas
            .iter()
            .find(|z| z.id == "mirador")
            .and_then(|z| z.forma.centro())
            .unwrap();
        let puente = mapa.rincon("hilo").unwrap().pos;
        for (nombre, (x, y)) in [
            ("mirador", mirador),
            ("puente azul", puente),
            ("norte de la grieta", (puente.0, puente.1 - 180.0)),
            ("sur de la grieta", (puente.0, puente.1 + 160.0)),
        ] {
            assert!(mapa.conectados(casa, cerca(x, y)), "{nombre} quedó aislado");
        }
    }

    /// Las grietas no se cruzan a pie por cualquier punto: de frente contra
    /// la grieta del norte, lejos de sus pasos, el narrador no llega al otro lado.
    #[test]
    fn la_grieta_no_se_cruza_por_cualquier_punto() {
        let mapa = cargar_mapa();
        let mut cruces = 0;
        for x in (1500..4000).step_by(50) {
            let (sx, sy) = mapa.caminable_cerca(x as f32, 800.0);
            if sy < 740.0 {
                continue;
            }
            // Un segundo largo andando hacia el norte, a pasos de fotograma lento.
            let mut p = a_mundo(&mapa, (sx, sy));
            for _ in 0..40 {
                p = andar(&mapa, p, Vec2::new(0.0, VELOCIDAD_NARRADOR * 0.05));
            }
            if a_px(&mapa, p).1 < 560.0 {
                cruces += 1;
            }
        }
        // Hay pasos (el puente azul, la junta de cabeza), pero son pocos.
        assert!(cruces <= 6, "se cruza por {cruces} de 50 puntos");
    }

    /// Desde donde aparece, el narrador puede echar a andar en las cuatro
    /// direcciones: tiene holgura alrededor.
    #[test]
    fn el_narrador_no_aparece_encajonado() {
        let mapa = cargar_mapa();
        let desde = a_mundo(&mapa, salida(&mapa));
        for d in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] {
            let p = andar(&mapa, desde, d * 22.0);
            assert!(p.distance(desde) > 21.0, "hacia {d:?} no puede dar un paso");
        }
    }

    /// El narrador anda igual de rápido a 60 cuadros por segundo que a 3:
    /// el paso depende del tiempo y se trocea para no atravesar nada.
    #[test]
    fn andar_no_depende_de_los_cuadros_por_segundo() {
        let mapa = cargar_mapa();
        let desde = a_mundo(&mapa, salida(&mapa));
        for d in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] {
            let tras_un_segundo = |cuadros: usize| {
                let dt = (1.0 / cuadros as f32).min(PASO_MAXIMO_S);
                (0..cuadros).fold(desde, |p, _| andar(&mapa, p, d * VELOCIDAD_NARRADOR * dt))
            };
            let (rapido, lento) = (tras_un_segundo(60), tras_un_segundo(3));
            assert!(
                rapido.distance(lento) < CELDA_PX as f32 * 1.5,
                "hacia {d:?}: {rapido:?} a 60 cps y {lento:?} a 3 cps"
            );
        }
        // Sin nada delante, un segundo son los px de su velocidad.
        let libre = [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y]
            .into_iter()
            .map(|d| andar(&mapa, desde, d * VELOCIDAD_NARRADOR).distance(desde))
            .fold(0.0, f32::max);
        assert!(libre > VELOCIDAD_NARRADOR * 0.25);
    }

    /// Desde la aparición se llega andando al camino, al mirador y a toda
    /// zona en la que el guion cita o enseña algo.
    #[test]
    fn desde_la_aparicion_se_llega_a_todo_lo_del_guion() {
        let g = guion::leer(GUION_CIRCULO_0).unwrap();
        let mapa = cargar_mapa();
        let casa = salida(&mapa);
        let camino = mapa
            .datos
            .rutas
            .iter()
            .find(|r| r.id == "camino_del_lindero")
            .map(|r| r.puntos[2])
            .unwrap();
        assert!(mapa.conectados(casa, mapa.caminable_cerca(camino.0, camino.1)));
        let mut zonas: Vec<&str> = g
            .eventos
            .iter()
            .map(|e| e.lugar.as_str())
            .chain(g.descubrimientos.iter().map(|d| d.zona.as_str()))
            .chain(g.escenas.iter().map(|e| e.lugar.as_str()))
            .chain(["mirador"])
            .collect();
        zonas.sort_unstable();
        zonas.dedup();
        let mut aisladas = Vec::new();
        for zona in zonas {
            let Some((cx, cy)) = centro_de(&mapa, zona) else {
                continue;
            };
            // Algún punto pisable, unido a la casa, desde el que el juego
            // reconoce la zona (dentro o a su radio generoso).
            let llega = (0..1200).any(|k| {
                let a = k as f32 * 0.37;
                let r = (k / 20) as f32 * 6.0;
                let (px, py) = (cx + a.cos() * r, cy + a.sin() * r);
                mapa.caminable(px, py)
                    && mapa.zona_en(px, py).map(|z| z.id.as_str()) == Some(zona)
                    && mapa.conectados(casa, (px, py))
            });
            if !llega {
                aisladas.push(zona);
            }
        }
        assert!(
            aisladas.is_empty(),
            "zonas a las que no se llega: {aisladas:?}"
        );
    }

    #[test]
    fn se_puede_empezar_en_otra_zona_para_pruebas() {
        let mapa = cargar_mapa();
        let (x, y) = aparicion(&mapa, Some("mirador"));
        assert_eq!(mapa.zona_en(x, y).unwrap().id, "mirador");
        assert!(mapa.conectados(salida(&mapa), (x, y)));
        // Una zona que no existe no rompe nada: se empieza en casa.
        assert_eq!(aparicion(&mapa, Some("no_existe")), salida(&mapa));
        assert_eq!(aparicion(&mapa, None), salida(&mapa));
    }

    #[test]
    fn el_narrador_empieza_en_la_puerta_de_su_casa() {
        let mapa = cargar_mapa();
        let (x, y) = salida(&mapa);
        assert!(mapa.caminable(x, y));
        assert_eq!(mapa.zona_en(x, y).unwrap().id, "casa_narrador");
        // Ida y vuelta entre px del mapa y mundo de Bevy.
        let (x2, y2) = a_px(&mapa, a_mundo(&mapa, (x, y)));
        assert!((x - x2).abs() < 1e-3 && (y - y2).abs() < 1e-3);
    }

    #[test]
    fn en_el_corro_nadie_pisa_a_nadie_ni_al_narrador() {
        let sitios: Vec<Vec2> = (0..9).map(|i| sitio_en_el_corro(i, 9)).collect();
        for (i, a) in sitios.iter().enumerate() {
            assert!(a.length() > 80.0 && a.length() < JUNTO_A_ALGUIEN_PX);
            for b in &sitios[i + 1..] {
                assert!(a.distance(*b) > 40.0, "{a} {b}");
            }
        }
    }

    #[test]
    fn las_notas_se_retiran_solas_y_las_largas_duran_mas() {
        let mut b = Bitacora::default();
        assert_eq!(b.a_la_vista(), None);
        b.anotar("Corta.".into());
        b.edad = 6.0;
        assert_eq!(b.a_la_vista(), Some("Corta."));
        b.edad = 8.0;
        assert_eq!(b.a_la_vista(), None);
        assert!(dura_la_nota(&"x".repeat(200)) > 20.0);
        // Una nota nueva vuelve a salir.
        b.anotar("Otra.".into());
        assert_eq!(b.a_la_vista(), Some("Otra."));
    }

    #[test]
    fn la_figura_elige_su_cuadro_de_la_hoja() {
        // De pie, el primer cuadro; andando, los cuatro del paso.
        let mut f = Figura::default();
        assert_eq!(f.cuadro(), 0);
        f.reloj = 0.6;
        assert_eq!(f.cuadro(), 0);
        f.reloj = 0.0;
        assert_eq!(meta_de_cercania(true, false), CERCANIA_JUNTO_A_ALGUIEN);
        assert_eq!(meta_de_cercania(true, true), CERCANIA_DE_PASEO);
        assert_eq!(meta_de_cercania(false, false), CERCANIA_DE_PASEO);
        // Andando, el cuadro va con lo que avanza, no con el reloj.
        f.andando = true;
        f.avanza = true;
        assert_eq!(f.cuadro(), 1);
        f.andado = CICLO_DEL_PASO * 0.55;
        assert_eq!(f.cuadro(), 5);
        f.andado = CICLO_DEL_PASO * 1.1;
        assert_eq!(f.cuadro(), 1);
        assert_eq!(f.paso(), Some(2));
        // Contra un muro no patalea: se queda de pie y no suena.
        f.avanza = false;
        assert_eq!(f.cuadro(), 0);
        assert_eq!(f.paso(), None);
    }

    #[test]
    fn un_rincon_pide_acercarse() {
        let mut p = partida();
        let mapa = cargar_mapa();
        p.mover_a(Some("salon"));
        let clavo = mapa.rincon("clavo").unwrap().pos;
        assert!(p.al_alcance().contains(&"clavo"));
        // Desde la otra punta del salón no se ofrece ningún rincón.
        let lejos = a_mano(&p, &mapa, (clavo.0 + 900.0, clavo.1), None);
        assert!(lejos.is_none_or(|id| mapa.rincon(id).is_none()));
        // Al lado, sí.
        let cerca = (clavo.0 + 40.0, clavo.1);
        assert!(mapa.alcanza_rincon("clavo", cerca.0, cerca.1));
    }

    #[test]
    fn el_balance_habla_con_voz_humana() {
        let mut p = partida();
        let mapa = cargar_mapa();
        // Una semana entera sin moverse de casa.
        let mut balances = Vec::new();
        for _ in 0..(7 * 24) {
            for s in p.avanzar(3600.0) {
                if let Suceso::SemanaCerrada(b) = s {
                    balances.push(b);
                }
            }
        }
        let b = balances.first().expect("la semana se cierra");
        let t = texto_balance(b, &p, &mapa);
        assert!(t.contains('«'), "{t}");
        assert!(!t.contains('+') && !t.contains('_'), "{t}");
        assert!(!t.contains("Fichas nuevas:"), "{t}");
    }

    #[test]
    fn el_balance_usa_la_nota_de_quien_espero() {
        let p = partida();
        let mapa = cargar_mapa();
        let e = &p.guion.eventos[0];
        let b = Balance {
            perdidos: vec![e.id.clone()],
            notas: vec![Nota {
                cuando: p.instante(),
                evento: e.id.clone(),
                quien: "clara".into(),
                texto: "Te guardé el plato.".into(),
            }],
            ..Default::default()
        };
        let t = texto_balance(&b, &p, &mapa);
        assert!(t.contains("Clara: «Te guardé el plato.»"), "{t}");
    }

    #[test]
    fn al_volver_hay_un_solo_cierre_con_tres_notas() {
        let mut p = partida();
        let mut balances = Vec::new();
        for _ in 0..(4 * 7 * 24) {
            for s in p.avanzar(3600.0) {
                if let Suceso::SemanaCerrada(b) = s {
                    balances.push(b);
                }
            }
        }
        assert_eq!(balances.len(), 4);
        let t = texto_regreso(&balances);
        assert!(t.starts_with("Volviste semanas después."), "{t}");
        // Sin cifras: ni cuántas semanas ni de qué semana es cada nota.
        assert!(!t.chars().any(|c| c.is_ascii_digit()), "{t}");
        assert_eq!(t.matches('«').count(), 3, "{t}");
        assert!(t.contains("Lo demás está en el cuaderno."), "{t}");
    }

    #[test]
    fn los_sabados_se_cuentan_desde_que_subes() {
        let dia = 86_400.0;
        // Del lunes a las siete al viernes: ninguno. Al sábado: uno.
        assert_eq!(sabados_pasados(7.0 * 3600.0, 4.9 * dia), 0);
        assert_eq!(sabados_pasados(7.0 * 3600.0, 5.0 * dia), 1);
        assert_eq!(sabados_pasados(7.0 * 3600.0, 6.5 * dia), 1);
        // Tres semanas después del domingo: tres más.
        assert_eq!(sabados_pasados(6.5 * dia, 27.5 * dia), 3);
    }

    #[test]
    fn solo_queda_al_margen_la_ultima_ficha() {
        let mut b = Bitacora::default();
        b.anotar_ficha("Anoto: «una»".into());
        b.anotar("Otra cosa.".into());
        b.anotar_ficha("No es un dato. Lo anoto igual: «dos»".into());
        assert_eq!(b.notas.len(), 2);
        assert!(b.notas[0].contains("dos"));
    }

    #[test]
    fn quien_te_cita_te_espera_en_el_mapa() {
        let mut p = partida();
        let mapa = cargar_mapa();
        // Deja correr la semana hasta que alguien con dibujo dé un aviso.
        let mut visto = None;
        for _ in 0..(7 * 24 * 12) {
            p.avanzar(300.0);
            let escena = elenco_en_escena(&p, &mapa, &[], (430.0, 1150.0));
            // Emil sube solo por las tardes; aquí se busca a quien dio un aviso.
            let cita = escena.iter().find(|(q, _)| {
                p.eventos_abiertos()
                    .any(|(e, _)| e.aviso.as_ref().is_some_and(|l| l.quien == *q))
            });
            if let Some(alguien) = cita {
                visto = Some(alguien.clone());
                break;
            }
        }
        let (quien, (x, y)) = visto.expect("nadie con dibujo citó al narrador en una semana");
        assert!(cuadro_de(&quien).is_some());
        assert!(
            mapa.caminable(x, y),
            "{quien} espera en un sitio que no se pisa"
        );
        let evento = p
            .eventos_abiertos()
            .find(|(e, _)| e.aviso.as_ref().is_some_and(|l| l.quien == quien))
            .map(|(e, _)| e.lugar.clone())
            .unwrap();
        // Espera en el lugar de la cita o pegado a él.
        let centro = mapa
            .datos
            .zonas
            .iter()
            .find(|z| z.id == evento)
            .and_then(|z| z.forma.centro())
            .unwrap();
        assert!((centro.0 - x).hypot(centro.1 - y) < 400.0);
    }

    /// Cada escena de los círculos con el Valle vivo que pide a alguien
    /// cerca: cuando ya solo falta esa persona, está ahí. Mara no tiene el
    /// sótano en su rutina, ni Emil la plaza de noche.
    #[test]
    fn a_quien_espera_una_escena_se_le_encuentra_alli() {
        let hojas = crate::hojas::Hojas::nuevas(cargar_mapa());
        let mut vistas = Vec::new();
        for circulo in 0..=2 {
            let g = crate::circulos::guion_de(circulo, &Default::default());
            for e in &g.escenas {
                let pide = e.cuando.pide_cerca();
                if pide.is_empty() {
                    continue;
                }
                let mut p = Partida::nueva(g.clone(), Default::default(), 23);
                p.mundo.circulo_abierto = circulo;
                cumplir(&mut p.mundo, &e.cuando);
                let zona = e.cuando.zona_pedida().unwrap_or(&e.lugar).to_owned();
                p.mundo.zona = Some(zona.clone());
                let (hoja, centro) = hojas.sitio_de(&zona).unwrap();
                let mapa = &hojas.mapas()[hoja];
                let escena = elenco_en_escena(&p, mapa, &[], centro);
                for quien in pide {
                    if !anda_por_el_valle(quien) {
                        continue;
                    }
                    let (_, (x, y)) = escena
                        .iter()
                        .find(|(q, _)| q == quien)
                        .unwrap_or_else(|| panic!("{}: falta {quien}", e.id));
                    assert!(
                        (x - centro.0).hypot(y - centro.1) < CERCA_PX,
                        "{}: {quien} queda lejos",
                        e.id
                    );
                    vistas.push(e.id.clone());
                }
            }
        }
        for id in ["fracaso_de_escala", "fiesta_emil"] {
            assert!(vistas.iter().any(|v| v == id), "{id}");
        }
    }

    /// Da por cumplido todo lo que pide una condición, menos la compañía.
    fn cumplir(mundo: &mut yssa_core::guion::Mundo, cond: &yssa_core::guion::Cond) {
        use yssa_core::guion::Cond;
        match cond {
            Cond::Todas(v) => v.iter().for_each(|c| cumplir(mundo, c)),
            Cond::Cuando(c) => cumplir(mundo, c),
            Cond::Hizo(h) => {
                mundo.hechos.insert(h.clone());
            }
            Cond::TieneFicha(f) => {
                mundo.fichas.insert(f.clone());
            }
            Cond::Tiene(h) => {
                mundo.habilidades.insert(h.clone());
            }
            Cond::Momento {
                semana, dia, desde, ..
            } => {
                mundo.instante = Some(yssa_core::guion::Instante {
                    semana: *semana,
                    dia: *dia,
                    hora: *desde,
                });
            }
            _ => {}
        }
    }

    #[test]
    fn el_mirador_queda_al_oriente_de_la_salida() {
        let mapa = cargar_mapa();
        assert_eq!(rumbo(&mapa, salida(&mapa), "mirador"), Some("al oriente"));
    }

    #[test]
    fn quien_habla_se_acerca_y_no_se_duplica() {
        let p = partida();
        let mapa = cargar_mapa();
        let casa = salida(&mapa);
        let hablan = [
            "narrador".to_owned(),
            "ari".to_owned(),
            "ari".to_owned(),
            "clara".to_owned(),
        ];
        let escena = elenco_en_escena(&p, &mapa, &hablan, casa);
        let nombres: Vec<&str> = escena.iter().map(|(q, _)| q.as_str()).collect();
        assert_eq!(nombres, ["ari", "clara"]);
        for (_, (x, y)) in &escena {
            assert!((x - casa.0).hypot(y - casa.1) < CERCA_PX + 60.0);
        }
        // Dentro de la cápsula se oye a Ari, pero no está.
        let sola = juego_de_circulo(4).partida;
        assert!(elenco_en_escena(&sola, &mapa, &hablan, casa).is_empty());
    }

    #[test]
    fn quien_solo_tiene_hoja_de_perfil_la_tiene() {
        let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        for quien in ELENCO_SOLO_DE_PERFIL {
            let (ruta, columnas, filas) = crate::andar::hoja_de(quien);
            let bytes =
                std::fs::read(assets.join(&ruta)).unwrap_or_else(|_| panic!("falta {ruta}"));
            let ancho = u32::from_be_bytes(bytes[16..20].try_into().unwrap());
            let alto = u32::from_be_bytes(bytes[20..24].try_into().unwrap());
            let celda = crate::andar::medida_de_la_celda(quien);
            assert_eq!(
                (ancho, alto),
                (celda.x * columnas, celda.y * filas),
                "{ruta}"
            );
            assert!(!ELENCO_CON_REPOSO.contains(&quien));
        }
    }

    #[test]
    fn el_cuadro_de_dialogo_no_cambia_de_sitio() {
        let pantalla = Vec2::new(1280.0, 800.0);
        let (x, ancho, abajo) = lugar_del_globo(pantalla);
        assert_eq!(x, Val::Px((1280.0 - ANCHO_GLOBO) / 2.0));
        assert_eq!(ancho, Val::Px(ANCHO_GLOBO));
        assert_eq!(abajo, Val::Px(PIE_DEL_GLOBO));
        // En una pantalla estrecha se encoge, pero sigue dentro y al pie.
        let (x, ancho, abajo) = lugar_del_globo(Vec2::new(480.0, 800.0));
        assert_eq!((x, ancho), (Val::Px(16.0), Val::Px(448.0)));
        assert_eq!(abajo, Val::Px(PIE_DEL_GLOBO));
    }

    #[test]
    fn las_miradas_del_mirador_se_dan_con_el_visor_en_el_mapa() {
        // El mirador ya no es paso al 3D: es un punto de observación del
        // Valle, y sus miradas son cosas que se hacen allí, una cada vez.
        let mut p = partida();
        let progresion = progresion::leer(PROGRESION_RON).unwrap();
        assert!(camara_aqui(&progresion, Some("mirador")).is_none());
        p.mover_a(Some("mirador"));
        assert!(p.al_alcance().contains(&"primera_mirada"));
        let antes = p.mundo.fichas.len();
        let sucesos = p.explorar("primera_mirada");
        assert!(p.mundo.fichas.contains("uno_enfrente"));
        assert!(
            sucesos
                .iter()
                .any(|s| matches!(s, Suceso::FichaNueva { .. }))
        );
        assert_eq!(p.mundo.fichas.len(), antes + 1);
        assert!(!p.mundo.hechos.contains("segunda_mirada"));
    }

    #[test]
    fn mirar_por_una_camara_la_marca_y_da_su_ficha() {
        let mut p = partida();
        let progresion = progresion::leer(PROGRESION_RON).unwrap();
        let hueco = camara_aqui(&progresion, Some("terreno_base_arbol")).unwrap();
        assert_eq!(hueco.id, "hueco_del_grande");
        // Al principio no se sabe mirar por ella, y mirar no da nada.
        p.mover_a(Some("terreno_base_arbol"));
        assert!(!camara_abierta(hueco, &p));
        assert!(dar_lo_de_la_camara(&mut p, &hueco.id).is_empty());
        // Con lo que pide el guion, mirar marca la cámara y da la ficha.
        p.mundo.hechos.insert("terreno_sembrar".into());
        p.mundo.habilidades.insert("madera_y_espera".into());
        assert!(camara_abierta(hueco, &p));
        let sucesos = dar_lo_de_la_camara(&mut p, &hueco.id);
        assert!(p.mundo.hechos.contains("hueco_del_grande"));
        assert!(p.mundo.fichas.contains(hueco.da_ficha.as_deref().unwrap()));
        assert!(!sucesos.is_empty());
        // Y una segunda vez ya no da nada más.
        assert!(dar_lo_de_la_camara(&mut p, &hueco.id).is_empty());
    }

    #[test]
    fn dentro_de_la_camara_pensar_no_cuesta() {
        // Subiendo o bajando, cuesta.
        assert!(cuesta_mirar(0.4, 0.0, 0.0, false));
        // Arriba y quieto, no.
        assert!(!cuesta_mirar(1.0, 1.0, 1.0, false));
        // Cambiando de círculo o moviendo la mirada, sí.
        assert!(cuesta_mirar(1.0, 0.3, 1.0, false));
        assert!(cuesta_mirar(1.0, 1.0, 1.0, true));
    }

    /// La deducción la hace el jugador: con las fichas de la llave en el
    /// cuaderno no pasa nada hasta que las ata, y entonces se abre el círculo.
    #[test]
    fn atar_las_fichas_de_la_llave_abre_el_circulo() {
        let mut p = partida();
        let llave: Vec<String> = p
            .guion
            .llave
            .fichas_valle
            .iter()
            .chain(&p.guion.llave.fichas_sala)
            .cloned()
            .collect();
        // Todas las fichas del guion en la mano, como tras explorarlo todo.
        let todas: Vec<String> = p.guion.fichas.iter().map(|f| f.id.clone()).collect();
        p.mundo.fichas.extend(todas.iter().cloned());
        p.mover_a(Some("casa_narrador"));
        assert_eq!(p.mundo.circulo_abierto, 0);
        let consigo = aviso_de_atar(&p.atar(&llave[0], &llave[0]));
        assert!(!consigo.starts_with("Atadas."), "{consigo}");
        // La literatura de la llave no cuenta hasta que Emil la relee en el mirador.
        let a_lapiz: Vec<String> = llave
            .iter()
            .filter(|f| p.mundo.a_lapiz.contains(*f))
            .cloned()
            .collect();
        assert_eq!(a_lapiz, ["algo_muy_largo"]);
        p.llevar(Some("algo_muy_largo"));
        p.mover_a(Some("mirador"));
        let s = p.acercarse(["emil".to_owned()].into());
        assert!(
            s.iter().any(|s| matches!(s, Suceso::Releida { .. })),
            "{s:?}"
        );
        let mut dialogo = Dialogo::default();
        encolar_dialogos(&p, &s, &mut dialogo);
        assert!(dialogo.cola.iter().any(|(q, _)| q == "Emil"));
        assert!(p.mundo.a_lapiz.is_empty() || !p.mundo.a_lapiz.contains("algo_muy_largo"));
        let mut ultimo = String::new();
        for f in &llave {
            if p.mundo.atada(f) {
                continue;
            }
            let pareja = todas
                .iter()
                .find(|o| p.guion.se_pueden_atar(f, o))
                .expect("cada ficha de la llave tiene pareja");
            ultimo = aviso_de_atar(&p.atar(f, pareja));
            assert!(ultimo.starts_with("Atadas."), "{ultimo}");
        }
        assert!(ultimo.contains("algo se puede abrir"), "{ultimo}");
        assert_eq!(p.mundo.circulo_abierto, 1);
    }

    #[test]
    fn el_cuaderno_ensena_el_cabo_y_los_nudos() {
        let mut p = partida();
        let (a, b) = p
            .guion
            .fichas
            .iter()
            .find_map(|f| f.une_con.first().map(|o| (f.id.clone(), o.clone())))
            .unwrap();
        p.mundo.fichas.extend([a.clone(), b.clone()]);
        let mut paneles = Paneles {
            cuaderno: true,
            cabo: Some(a.clone()),
            ..Default::default()
        };
        let t = texto_cuaderno(&p, &paneles, &Bitacora::default());
        assert!(t.contains("Cabo en la mano"), "{t}");
        assert!(!t.contains('…'), "las fichas se leen enteras: {t}");
        assert!(!t.contains("atada con"), "{t}");
        paneles.aviso = aviso_de_atar(&p.atar(&a, &b));
        paneles.cabo = None;
        paneles.cursor = fichas_del_cuaderno(&p)
            .iter()
            .position(|f| f.id == a)
            .unwrap();
        let t = texto_cuaderno(&p, &paneles, &Bitacora::default());
        assert!(t.matches("atada con «").count() >= 1, "{t}");
        assert!(t.contains("(Pasó una hora.)"), "{t}");
        assert!(t.contains("Atadas."), "{t}");
        // Un cursor fuera de la lista no rompe nada.
        paneles.cursor = 99;
        assert!(texto_cuaderno(&p, &paneles, &Bitacora::default()).contains("» "));
    }

    #[test]
    fn quien_puede_releer_espera_mientras_llevas_la_ficha() {
        let mapa = cargar_mapa();
        let mut p = partida();
        p.mundo.fichas.insert("algo_muy_largo".into());
        p.avanzar(1800.0);
        let lejos = centro_de(&mapa, "casa_narrador").unwrap();
        // Por la mañana Emil no está; por la tarde sube al mirador.
        assert!(
            !elenco_en_escena(&p, &mapa, &[], lejos)
                .iter()
                .any(|(q, _)| q == "emil")
        );
        p.llevar(Some("algo_muy_largo"));
        let escena = elenco_en_escena(&p, &mapa, &[], lejos);
        let (_, donde) = escena
            .iter()
            .find(|(q, _)| q == "emil")
            .expect("Emil espera en el mirador");
        assert!(matches!(
            mapa.zona_en(donde.0, donde.1).map(|z| z.id.as_str()),
            Some("mirador" | "lindero")
        ));
        let pista = pista_de_relectura(&p, &mapa, "algo_muy_largo");
        assert!(pista.len() > "La llevas a la vista. ".len(), "{pista}");
        assert!(!pista.contains("Emil"), "{pista}");
        p.llevar(None);
        p.avanzar(6.0 * 3600.0);
        assert!(
            elenco_en_escena(&p, &mapa, &[], lejos)
                .iter()
                .any(|(q, _)| q == "emil"),
            "de 12 a 24 Emil está en el mirador"
        );
    }

    #[test]
    fn al_agotarse_las_semanas_hay_fin_de_tramo_y_otro_ciclo() {
        let mut p = partida();
        p.mover_a(Some("mirador"));
        p.avanzar(50.0 * 7.0 * 86_400.0);
        assert!(p.terminada());
        let t = texto_fin(&p);
        assert!(t.starts_with("Fin del tramo"), "{t}");
        assert!(t.contains("seguir otra semana"), "{t}");
        assert!(t.contains("Pasaron sin ti"), "{t}");
        // El guion cierra la temporada con sus propias líneas.
        assert!(t.contains(&p.guion.fin_de_tramo[0].texto), "{t}");
    }

    #[test]
    fn las_comillas_no_se_doblan() {
        assert_eq!(entre_comillas("Vino otro."), "«Vino otro.»");
        assert_eq!(entre_comillas("«Vino otro.»"), "«Vino otro.»");
        assert_eq!(entre_comillas("Dijo «no»."), "«Dijo “no”.»");
        assert_eq!(entre_comillas("«Uno.» «Dos…"), "«“Uno.” “Dos…”»");
    }

    #[test]
    fn a_la_gente_se_la_rodea_y_nadie_la_atraviesa() {
        let mapa = cargar_mapa();
        // En medio de la plaza, con sitio a los lados.
        let (x, y) = sitio_despejado(&mapa, centro_de(&mapa, "plaza_mayor").unwrap(), None);
        let alguien = a_mundo(&mapa, (x, y));
        for k in 0..16 {
            let rumbo = Vec2::from_angle(k as f32 * std::f32::consts::TAU / 16.0);
            for corrido in [-12.0, -3.0, 0.0, 3.0, 12.0] {
                let mut p = alguien - rumbo * 45.0 + rumbo.perp() * corrido;
                let (px, py) = a_px(&mapa, p);
                if !mapa.caminable(px, py) {
                    continue;
                }
                let mut quieto = 0;
                for _ in 0..60 {
                    let antes = p;
                    p = andar_entre(&mapa, &[alguien], p, rumbo * 3.8);
                    assert!(p.distance(alguien) >= ENTRE_DOS - 0.5, "{k} {corrido}: {p}");
                    quieto += usize::from(p.distance(antes) < 0.1);
                }
                // A cielo abierto no se queda nadie clavado.
                let abierto = (0..8).all(|j| {
                    let q = alguien + Vec2::from_angle(j as f32 * 0.785) * 60.0;
                    let (qx, qy) = a_px(&mapa, q);
                    mapa.caminable(qx, qy)
                });
                if abierto {
                    assert!(
                        quieto < 20 && (p - alguien).dot(rumbo) > 20.0,
                        "{k} {corrido}"
                    );
                }
            }
        }
        // Encimados, se sale.
        let p = andar_entre(&mapa, &[alguien], alguien + Vec2::X * 4.0, Vec2::X * 4.0);
        assert!(p.x > alguien.x + 6.0);
    }

    #[test]
    fn el_reloj_dice_el_dia_en_letra() {
        let mut p = partida();
        let dice = |p: &Partida| yssa_core::agenda::dia_en_letras(p.instante_visible());
        assert_eq!(dice(&p), "Lunes, primera semana");
        p.avanzar(9.0 * 86_400.0);
        assert_eq!(dice(&p), "Miércoles, segunda semana");
    }

    #[test]
    fn una_esquina_no_clava_al_narrador() {
        // Un muro a la derecha (x >= 10) con un hueco por encima de y = 6.
        let libre = |p: Vec2| p.x < 10.0 || p.y > 6.0;
        let p = Vec2::new(9.0, 2.0);
        let lado = rodeo(&libre, p, Vec2::new(4.0, 0.0)).expect("hay hueco a media celda");
        assert!(lado.y > 0.0 && lado.x == 0.0, "{lado}");
        // Contra un muro sin hueco cerca, se queda quieto.
        let muro = |p: Vec2| p.x < 10.0;
        assert!(rodeo(&muro, p, Vec2::new(4.0, 0.0)).is_none());
    }

    #[test]
    fn en_el_ultimo_circulo_no_sale_una_pagina_vacia() {
        let p = juego_de_circulo(6).partida;
        let (mut bitacora, mut dialogo, mut paneles) =
            (Bitacora::default(), Dialogo::default(), Paneles::default());
        paneles.cuaderno = true;
        contar(
            &p,
            &cargar_mapa(),
            vec![Suceso::LlaveLista],
            &mut bitacora,
            &mut dialogo,
            Some(&mut paneles),
        );
        assert!(paneles.apertura.is_none() && !paneles.cuaderno);
        assert_eq!(bitacora.notas, ["Las piezas encajan."]);
    }

    #[test]
    fn abrir_el_circulo_se_lee_a_pantalla_limpia() {
        let mut p = partida();
        let todas: Vec<String> = p.guion.fichas.iter().map(|f| f.id.clone()).collect();
        p.mundo.fichas.extend(todas.iter().cloned());
        p.mundo.a_lapiz.clear();
        p.mover_a(Some("casa_narrador"));
        let llave: Vec<String> = p
            .guion
            .llave
            .fichas_valle
            .iter()
            .chain(&p.guion.llave.fichas_sala)
            .cloned()
            .collect();
        let mut ultimo = Vec::new();
        for f in &llave {
            if p.mundo.atada(f) {
                continue;
            }
            let pareja = todas.iter().find(|o| p.guion.se_pueden_atar(f, o)).unwrap();
            ultimo = p.atar(f, pareja);
        }
        let (mut bitacora, mut dialogo, mut paneles) =
            (Bitacora::default(), Dialogo::default(), Paneles::default());
        let mapa = cargar_mapa();
        contar(
            &p,
            &mapa,
            ultimo,
            &mut bitacora,
            &mut dialogo,
            Some(&mut paneles),
        );
        let t = paneles.apertura.expect("la apertura detiene el mundo");
        assert!(t.contains("Se abre el círculo 1"), "{t}");
        assert!(dialogo.cola.is_empty());
        assert!(leyendo_balance(
            &Vista::Valle,
            &Paneles {
                apertura: Some(t),
                ..Default::default()
            }
        ));
    }

    #[test]
    fn solo_se_sube_hasta_donde_abrio_la_deduccion() {
        let mut juego = Juego { partida: partida() };
        assert_eq!(circulo_maximo(&juego, &Depurar(false)), 0.0);
        juego.partida.mundo.circulo_abierto = 1;
        assert_eq!(circulo_maximo(&juego, &Depurar(false)), 1.0);
        assert_eq!(circulo_maximo(&juego, &Depurar(true)), POSICION_MAXIMA);
    }

    #[test]
    fn el_cierre_de_una_historia_no_tapa_la_ultima_nota() {
        let mut b = Bitacora::default();
        b.anotar_seguidas("La nota.".into(), "El cierre.".into());
        assert_eq!(b.a_la_vista(), Some("La nota."));
        // En el cuaderno están las dos desde el primer momento.
        assert_eq!(b.notas, ["El cierre.", "La nota."]);
        b.envejecer(4.0);
        assert_eq!(b.a_la_vista(), Some("La nota."));
        b.envejecer(4.0);
        assert_eq!(b.a_la_vista(), Some("El cierre."));
        b.envejecer(9.0);
        assert_eq!(b.a_la_vista(), None);
    }

    #[test]
    fn las_fichas_se_anuncian_de_una_en_una() {
        let p = partida();
        let mapa = cargar_mapa();
        let ids: Vec<String> = p
            .guion
            .fichas
            .iter()
            .take(3)
            .map(|f| f.id.clone())
            .collect();
        let sucesos: Vec<Suceso> = ids
            .iter()
            .map(|f| Suceso::FichaNueva { ficha: f.clone() })
            .collect();
        let mut b = Bitacora::default();
        anotar_sucesos(&p, &mapa, &sucesos, &mut b);
        assert_eq!(b.notas.len(), 1);
        assert!(
            b.notas[0].starts_with("Anoto: «")
                && b.notas[0].ends_with("Y algunas más, en el cuaderno."),
            "{}",
            b.notas[0]
        );
    }
}
