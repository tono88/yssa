//! La partida se guarda sola y se sigue donde se dejó.
//!
//! No hay tecla de guardar. Cada pocos segundos, y en cuanto pasa algo que
//! importa, se escribe la partida entera: el guion en marcha, dónde está el
//! narrador, el agua de las galerías, las velas y las alarmas. Solo se
//! escribe en un momento a salvo: nunca a mitad de una aguada, en la balsa,
//! dentro de una cámara o con líneas por leer. Quien cierra ahí vuelve al
//! último momento a salvo, y no se pierde nada que no haya leído.
//!
//! En la web va al almacén del navegador; en el escritorio, a la carpeta de
//! datos del usuario.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use yssa_core::partida::{Partida, PartidaGuardada};
use yssa_core::reloj::RelojDoble;

use crate::boveda::{BovedaGuardada, MirarLaLuz};
use crate::camara::Altura;
use crate::galerias::{Galerias, GaleriasGuardadas};
use crate::grieta::Perfil;
use crate::interfaz::{Movimiento, Opcion, Pausa};
use crate::reloj::Reloj;
use crate::sonido::Volumen;
use crate::terraza::{Terraza, TerrazaGuardada};
use crate::valle::{
    Bitacora, Depurar, Dialogo, Juego, MapaDelValle, Narrador, Paneles, Vista, a_mundo, a_px,
    leyendo_balance, parametro,
};

pub struct GuardadoPlugin;

impl Plugin for GuardadoPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Guardado>()
            .add_systems(
                Startup,
                buscar_lo_guardado.after(crate::interfaz::crear_pausa),
            )
            .add_systems(PostUpdate, (atender_la_portada, guardar_sola).chain())
            .add_systems(PostUpdate, guardar_las_opciones);
    }
}

/// Sube cuando una partida vieja ya no se puede leer con el código nuevo. Un
/// campo que se añade con valor de fábrica no lo necesita.
const VERSION: u32 = 1;
/// Cada cuánto se guarda aunque no pase nada, en segundos.
const CADA: f32 = 12.0;
/// Lo mínimo entre dos veces cuando sí pasan cosas.
const COMO_MUCHO_CADA: f32 = 1.5;

/// Todo lo que hace falta para seguir.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Foto {
    version: u32,
    partida: PartidaGuardada,
    reloj: RelojDoble,
    /// Dónde está el narrador en el mapa, en px.
    narrador: (f32, f32),
    /// Si está abajo, en qué región de perfil y dónde pisa.
    #[serde(default)]
    abajo: Option<(String, (f32, f32))>,
    #[serde(default)]
    terraza: TerrazaGuardada,
    #[serde(default)]
    galerias: GaleriasGuardadas,
    #[serde(default)]
    boveda: BovedaGuardada,
    #[serde(default)]
    notas: Vec<String>,
}

fn leer(texto: &str) -> Result<Foto, String> {
    // Primero solo la versión: si es otra, el resto puede no encajar.
    #[derive(Deserialize)]
    struct Cabecera {
        version: u32,
    }
    let c: Cabecera = ron::from_str(texto).map_err(|e| e.to_string())?;
    if c.version != VERSION {
        return Err(format!("es de la versión {}", c.version));
    }
    ron::from_str(texto).map_err(|e| e.to_string())
}

#[derive(Resource, Default)]
pub struct Guardado {
    /// Dónde se guarda esta partida; `None` cuando se está probando.
    ranura: Option<String>,
    /// Lo que había al arrancar, a la espera de que el jugador decida.
    pendiente: Option<Box<Foto>>,
    /// Esta partida viene de otra sesión.
    pub retomada: bool,
    ultima: Option<(f32, u64)>,
}

/// La ranura que toca con estos parámetros de arranque. Quien prueba pide
/// empezar en otro sitio u otro día: esas partidas ni se leen ni se guardan.
/// Los tramos sueltos llevan cada uno la suya.
fn ranura(pedido: impl Fn(&str) -> Option<String>) -> Option<String> {
    if es_de_prueba(&pedido) {
        return None;
    }
    Some(match pedido("tramo").as_deref() {
        Some(t @ ("terraza" | "mano_ocre")) => format!("partida_{t}"),
        _ => "partida".into(),
    })
}

/// Si se empieza en un sitio pedido, y no en una partida de verdad.
pub(crate) fn de_prueba() -> bool {
    es_de_prueba(&crate::valle::parametro)
}

fn es_de_prueba(pedido: &impl Fn(&str) -> Option<String>) -> bool {
    [
        "dia",
        "hora",
        "inicio",
        "perfil",
        "gente",
        "circulo",
        "llevo",
        "hechos",
        "fichas",
        "encuentro",
        "rato",
    ]
    .iter()
    .any(|p| pedido(p).is_some())
        || pedido("guardar").as_deref() == Some("0")
}

/// Los tres sitios donde guardar. El primero es el único que había: quien ya
/// jugaba encuentra ahí su partida.
pub const RANURAS: [&str; 3] = ["partida", "partida_2", "partida_3"];

/// Lo que se enseña de una ranura para reconocer la partida.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EnLaRanura {
    Vacia,
    Guardada {
        titulo: String,
        detalle: String,
    },
    /// De otra versión, o rota: se aparta al empezar otra encima.
    Ilegible,
}

fn contar_la_foto(foto: &Foto) -> EnLaRanura {
    let n = foto.partida.circulo;
    let nombre = yssa_core::Circulo::desde_indice(n.into()).map_or("El regreso", |c| c.nombre());
    let fichas = match foto.partida.mundo().fichas.len() {
        0 => "sin fichas todavía".to_owned(),
        1 => "una ficha".to_owned(),
        n => format!("{n} fichas"),
    };
    EnLaRanura::Guardada {
        titulo: format!("Círculo {n} · {nombre}"),
        detalle: format!("Semana {} · {fichas}", foto.partida.semana_en_curso()),
    }
}

pub fn que_hay_en(ranura: usize) -> EnLaRanura {
    match almacen::leer(RANURAS[ranura]).map(|t| leer(&t)) {
        None => EnLaRanura::Vacia,
        Some(Ok(foto)) => contar_la_foto(&foto),
        Some(Err(_)) => EnLaRanura::Ilegible,
    }
}

pub fn borrar_la_ranura(ranura: usize) {
    if let Err(e) = almacen::borrar(RANURAS[ranura]) {
        warn!("no se pudo borrar la partida: {e}");
    }
}

/// Lo que cambia de las opciones guardadas, sin tocar lo demás.
fn cambiar_las_opciones(cambio: impl FnOnce(&mut Opciones)) {
    let mut o = opciones();
    cambio(&mut o);
    if let Ok(texto) = ron::to_string(&o) {
        let _ = almacen::escribir(RANURA_DE_OPCIONES, &texto);
    }
}

impl Guardado {
    /// Que se guarde en este mismo cuadro: se va a cerrar la partida.
    pub fn cuanto_antes(&mut self) {
        self.ultima = None;
    }

    /// Desde la portada se juega en esta ranura. Dice qué toca hacer: seguir
    /// lo que hay o empezar.
    pub fn jugar_en(&mut self, ranura: usize) -> Opcion {
        let nombre = RANURAS[ranura];
        self.ranura = Some(nombre.into());
        self.ultima = None;
        cambiar_las_opciones(|o| o.ultima_ranura = Some(ranura as u8));
        let Some(texto) = almacen::leer(nombre) else {
            return Opcion::Empezar;
        };
        match leer(&texto) {
            Ok(foto) => {
                self.pendiente = Some(Box::new(foto));
                Opcion::Retomar
            }
            Err(e) => {
                warn!("no se pudo leer la partida guardada: {e}");
                let _ = almacen::escribir(&format!("{nombre}_ilegible"), &texto);
                Opcion::Empezar
            }
        }
    }
}

pub(crate) fn buscar_lo_guardado(
    mut guardado: ResMut<Guardado>,
    mut portada: ResMut<crate::portada::Portada>,
    mut pausa: ResMut<Pausa>,
    mut tiempo: ResMut<Time<Virtual>>,
    mut bitacora: ResMut<Bitacora>,
) {
    guardado.ranura = ranura(parametro);
    // La partida de verdad empieza por la portada, y allí se elige ranura.
    if guardado.ranura.as_deref() == Some(RANURAS[0]) && crate::portada::toca() {
        guardado.ranura = None;
        portada.empezar();
        tiempo.pause();
        return;
    }
    let Some(ranura) = guardado.ranura.clone() else {
        return;
    };
    let Some(texto) = almacen::leer(&ranura) else {
        return;
    };
    match leer(&texto) {
        Ok(foto) => {
            guardado.pendiente = Some(Box::new(foto));
            pausa.abrir_portada();
            tiempo.pause();
        }
        Err(e) => {
            // No se borra: se aparta, por si se puede rescatar.
            warn!("no se pudo leer la partida guardada: {e}");
            let _ = almacen::escribir(&format!("{ranura}_ilegible"), &texto);
            bitacora.anotar(
                "Había una partida guardada, pero no pude leerla. La dejé aparte y empiezo otra."
                    .into(),
            );
        }
    }
}

/// Lo que se eligió en la portada: seguir lo guardado o empezar otra vez.
fn atender_la_portada(
    mut pausa: ResMut<Pausa>,
    mut tiempo: ResMut<Time<Virtual>>,
    mut guardado: ResMut<Guardado>,
    (mut mapa, mut hojas): (ResMut<MapaDelValle>, ResMut<crate::hojas::Hojas>),
    mut juego: ResMut<Juego>,
    mut reloj: ResMut<Reloj>,
    mut perfil: ResMut<Perfil>,
    mut terraza: ResMut<Terraza>,
    mut galerias: ResMut<Galerias>,
    mut boveda: ResMut<MirarLaLuz>,
    mut bitacora: ResMut<Bitacora>,
    mut dialogo: ResMut<Dialogo>,
    mut narrador: Query<&mut Transform, With<Narrador>>,
) {
    if !pausa.en_portada() {
        return;
    }
    match pausa.elegida.take() {
        Some(Opcion::Retomar) => {
            let Some(foto) = guardado.pendiente.take() else {
                return;
            };
            let guion = crate::circulos::guion_de(foto.partida.circulo, foto.partida.mundo());
            match Partida::retomar(guion, foto.partida) {
                Ok(p) => {
                    juego.partida = p;
                    reloj.tiempo = foto.reloj;
                    if let Ok(mut n) = narrador.single_mut() {
                        let (x, y) = foto.narrador;
                        // Si se guardó en otra hoja, se sigue en ella.
                        hojas.situar(&mut mapa, (x, y));
                        let (x, y) = mapa.0.caminable_cerca(x, y);
                        let donde = a_mundo(&mapa.0, (x, y));
                        n.translation.x = donde.x;
                        n.translation.y = donde.y;
                    }
                    terraza.retomar(foto.terraza);
                    galerias.retomar(foto.galerias);
                    boveda.retomar(foto.boveda);
                    if let Some((region, sitio)) = foto.abajo {
                        perfil.retomar(&region, sitio);
                    }
                    bitacora.retomar(foto.notas);
                    dialogo.callar();
                    guardado.retomada = true;
                }
                Err(e) => {
                    warn!("la partida guardada no se puede seguir: {e}");
                    if let Some(r) = &guardado.ranura
                        && let Some(texto) = almacen::leer(r)
                    {
                        let _ = almacen::escribir(&format!("{r}_ilegible"), &texto);
                    }
                    bitacora.anotar(
                        "La partida guardada no se puede seguir. La dejé aparte y empiezo otra."
                            .into(),
                    );
                }
            }
        }
        // El mundo recién puesto ya es una partida nueva.
        Some(Opcion::Empezar) => guardado.pendiente = None,
        _ => return,
    }
    pausa.cerrar();
    tiempo.unpause();
}

/// Lo que, si cambia, merece guardarse enseguida.
fn huella(p: &Partida, abajo: bool, visitas: u32) -> u64 {
    let m = &p.mundo;
    let mut h = DefaultHasher::new();
    (
        m.hechos.len(),
        m.fichas.len(),
        m.habilidades.len(),
        m.ataduras.len(),
        m.releidas.len(),
        m.promesas_cumplidas.len(),
        &m.zona,
        &m.en_la_mano,
        abajo,
        visitas,
    )
        .hash(&mut h);
    h.finish()
}

/// ¿Toca guardar? Enseguida si algo cambió; si no, de vez en cuando.
fn toca(ultima: Option<(f32, u64)>, ahora: f32, huella: u64) -> bool {
    match ultima {
        None => true,
        Some((cuando, antes)) => {
            let hace = ahora - cuando;
            hace >= CADA || (antes != huella && hace >= COMO_MUCHO_CADA)
        }
    }
}

fn guardar_sola(
    time: Res<Time<Real>>,
    (pausa, portada): (Res<Pausa>, Res<crate::portada::Portada>),
    depurar: Res<Depurar>,
    (vista, altura, paneles, dialogo): (Res<Vista>, Res<Altura>, Res<Paneles>, Res<Dialogo>),
    mapa: Res<MapaDelValle>,
    juego: Res<Juego>,
    reloj: Res<Reloj>,
    perfil: Res<Perfil>,
    (terraza, galerias, boveda): (Res<Terraza>, Res<Galerias>, Res<MirarLaLuz>),
    bitacora: Res<Bitacora>,
    narrador: Query<&Transform, With<Narrador>>,
    mut guardado: ResMut<Guardado>,
) {
    if depurar.0 && guardado.ranura.is_some() {
        // Con el modo de pruebas se salta por la historia: lo que venga
        // después no es una partida de verdad.
        guardado.ranura = None;
    }
    let Some(ranura) = guardado.ranura.clone() else {
        return;
    };
    let ahora = time.elapsed_secs();
    let huella = huella(&juego.partida, perfil.activo, galerias.visitas);
    if pausa.en_portada() || portada.activa() || !toca(guardado.ultima, ahora, huella) {
        return;
    }
    // Un momento a salvo: nada a medias y nada por leer.
    if *vista != Vista::Valle
        || altura.s > 0.0
        || leyendo_balance(&vista, &paneles)
        || !dialogo.vacio()
        || !perfil.a_salvo()
    {
        return;
    }
    let (Some(terraza), Some(galerias), Some(boveda), Ok(n)) = (
        terraza.guardar(),
        galerias.guardar(),
        boveda.guardar(),
        narrador.single(),
    ) else {
        return;
    };
    let foto = Foto {
        version: VERSION,
        partida: juego.partida.guardar(),
        reloj: reloj.tiempo,
        narrador: a_px(&mapa.0, n.translation.truncate()),
        abajo: perfil.guardar(),
        terraza,
        galerias,
        boveda,
        notas: bitacora.notas().to_vec(),
    };
    let escrito = ron::to_string(&foto)
        .map_err(|e| e.to_string())
        .and_then(|texto| almacen::escribir(&ranura, &texto));
    if let Err(e) = escrito
        && guardado.ultima.is_none_or(|(_, h)| h != huella)
    {
        // Un almacén lleno o prohibido no para el juego.
        warn!("no se pudo guardar la partida: {e}");
    }
    guardado.ultima = Some((ahora, huella));
}

// --- las opciones ----------------------------------------------------------

const RANURA_DE_OPCIONES: &str = "opciones";

/// Lo que el jugador eligió en la pausa. Vale para todas las partidas.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Opciones {
    pub reducir_movimiento: Option<bool>,
    /// El volumen de antes, de 0 a 3: solo se lee.
    pub volumen: Option<u8>,
    /// General, música y efectos, de 0 a 10.
    pub sonido: Option<(u8, u8, u8)>,
    pub brillo: Option<u8>,
    /// Las teclas cambiadas de sitio (ver `controles.rs`).
    pub teclas: Option<String>,
    pub ultima_ranura: Option<u8>,
    pub amenazas: Option<u8>,
}

pub fn opciones() -> Opciones {
    almacen::leer(RANURA_DE_OPCIONES)
        .and_then(|t| ron::from_str(&t).ok())
        .unwrap_or_default()
}

/// Solo se escribe lo que el jugador toca: lo que pide su sistema se vuelve
/// a mirar cada vez.
fn guardar_las_opciones(
    movimiento: Res<Movimiento>,
    volumen: Res<Volumen>,
    tension: Res<crate::inercia::Tension>,
    brillo: Res<crate::brillo::Brillo>,
    controles: Res<crate::controles::Controles>,
    mut antes: Local<Option<Elegido>>,
) {
    let ahora = Elegido {
        reducido: movimiento.reducido,
        sonido: (volumen.general, volumen.musica, volumen.efectos),
        amenazas: *tension as u8,
        brillo: brillo.paso(),
        teclas: controles.escribir(),
    };
    let Some(previo) = antes.replace(ahora.clone()) else {
        return;
    };
    if previo == ahora {
        return;
    }
    cambiar_las_opciones(|o| {
        if previo.reducido != ahora.reducido {
            o.reducir_movimiento = Some(ahora.reducido);
        }
        if previo.sonido != ahora.sonido {
            o.sonido = Some(ahora.sonido);
        }
        if previo.amenazas != ahora.amenazas {
            o.amenazas = Some(ahora.amenazas);
        }
        if previo.brillo != ahora.brillo {
            o.brillo = Some(ahora.brillo);
        }
        if previo.teclas != ahora.teclas {
            o.teclas = Some(ahora.teclas);
        }
    });
}

#[derive(Clone, PartialEq)]
struct Elegido {
    reducido: bool,
    sonido: (u8, u8, u8),
    amenazas: u8,
    brillo: u8,
    teclas: String,
}

// --- dónde se escribe ------------------------------------------------------

#[cfg(target_arch = "wasm32")]
mod almacen {
    fn navegador() -> Option<web_sys::Storage> {
        // Incrustado en otra página, el navegador puede negarlo.
        web_sys::window()?.local_storage().ok()?
    }

    pub fn leer(ranura: &str) -> Option<String> {
        navegador()?.get_item(&format!("yssa_{ranura}")).ok()?
    }

    pub fn escribir(ranura: &str, texto: &str) -> Result<(), String> {
        navegador()
            .ok_or("el navegador no deja guardar aquí")?
            .set_item(&format!("yssa_{ranura}"), texto)
            .map_err(|e| format!("{e:?}"))
    }

    pub fn borrar(ranura: &str) -> Result<(), String> {
        navegador()
            .ok_or("el navegador no deja guardar aquí")?
            .remove_item(&format!("yssa_{ranura}"))
            .map_err(|e| format!("{e:?}"))
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod almacen {
    use std::path::{Path, PathBuf};

    /// La carpeta de datos del usuario. `YSSA_CARPETA` la cambia.
    fn carpeta() -> Option<PathBuf> {
        let de = |v: &str| {
            std::env::var_os(v)
                .filter(|v| !v.is_empty())
                .map(PathBuf::from)
        };
        if let Some(c) = de("YSSA_CARPETA") {
            return Some(c);
        }
        let base = if cfg!(windows) {
            de("APPDATA")?
        } else if cfg!(target_os = "macos") {
            de("HOME")?.join("Library/Application Support")
        } else {
            de("XDG_DATA_HOME").or_else(|| Some(de("HOME")?.join(".local/share")))?
        };
        Some(base.join("yssa"))
    }

    pub fn leer(ranura: &str) -> Option<String> {
        let carpeta = carpeta()?;
        let de = |fin: &str| std::fs::read_to_string(carpeta.join(format!("{ranura}.{fin}"))).ok();
        // Si se apagó entre quitar la vieja y poner la nueva (ver abajo).
        de("ron").or_else(|| de("nuevo"))
    }

    pub fn escribir(ranura: &str, texto: &str) -> Result<(), String> {
        let carpeta = carpeta().ok_or("no hay carpeta de datos del usuario")?;
        escribir_en(&carpeta, ranura, texto).map_err(|e| e.to_string())
    }

    pub fn borrar(ranura: &str) -> Result<(), String> {
        let carpeta = carpeta().ok_or("no hay carpeta de datos del usuario")?;
        // También la que quedó a medio cambiar de nombre: `leer` la daría.
        let _ = std::fs::remove_file(carpeta.join(format!("{ranura}.nuevo")));
        std::fs::remove_file(carpeta.join(format!("{ranura}.ron"))).map_err(|e| e.to_string())
    }

    /// Primero a un archivo aparte y luego se cambia de nombre: si el equipo
    /// se apaga a media escritura, la partida anterior sigue entera.
    pub fn escribir_en(carpeta: &Path, ranura: &str, texto: &str) -> std::io::Result<()> {
        std::fs::create_dir_all(carpeta)?;
        let nuevo = carpeta.join(format!("{ranura}.nuevo"));
        std::fs::write(&nuevo, texto)?;
        let bueno = carpeta.join(format!("{ranura}.ron"));
        // La consola no cambia el nombre encima de otro archivo.
        if cfg!(target_os = "horizon") && bueno.exists() {
            std::fs::remove_file(&bueno)?;
        }
        std::fs::rename(nuevo, bueno)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use yssa_core::guion::{self, Mundo};

    fn guion() -> guion::Guion {
        guion::leer(include_str!("../../../assets/guion/circulo_0.ron")).unwrap()
    }

    fn foto() -> Foto {
        let mut partida = Partida::nueva(guion(), Mundo::default(), 7);
        partida.mover_a(Some("terreno"));
        partida.avanzar(9.0 * 86_400.0);
        let mut galerias = Galerias::default();
        galerias.volver_de_la_boveda();
        Foto {
            version: VERSION,
            partida: partida.guardar(),
            reloj: RelojDoble::nuevo(),
            narrador: (820.0, 760.0),
            abajo: Some(("galerias_viejas".into(), (640.0, 46.0))),
            terraza: Terraza::default().guardar().unwrap(),
            galerias: galerias.guardar().unwrap(),
            boveda: MirarLaLuz::default().guardar().unwrap(),
            notas: vec!["Una nota con «comillas» y\nsalto.".into()],
        }
    }

    #[test]
    fn la_foto_va_y_vuelve_por_el_texto() {
        let f = foto();
        let texto = ron::to_string(&f).unwrap();
        assert_eq!(leer(&texto).unwrap(), f);
        // Cabe de sobra en el almacén del navegador (5 MB).
        assert!(texto.len() < 200_000, "{} bytes", texto.len());
        assert!(Partida::retomar(guion(), f.partida).is_ok());
    }

    #[test]
    fn la_ranura_dice_por_donde_va_la_partida() {
        assert_eq!(
            contar_la_foto(&foto()),
            EnLaRanura::Guardada {
                titulo: "Círculo 0 · El Valle".into(),
                detalle: format!("Semana 2 · {} fichas", foto().partida.mundo().fichas.len()),
            }
        );
    }

    #[test]
    fn lo_que_no_se_entiende_da_error_y_no_una_partida_rara() {
        assert!(leer("").is_err());
        assert!(leer("(version: 1)").is_err());
        let otra = ron::to_string(&Foto {
            version: 99,
            ..foto()
        })
        .unwrap();
        assert!(leer(&otra).unwrap_err().contains("99"));
        // Cortada a la mitad, como si se hubiera ido la luz.
        let entera = ron::to_string(&foto()).unwrap();
        let mitad: String = entera.chars().take(entera.chars().count() / 2).collect();
        assert!(leer(&mitad).is_err());
    }

    #[test]
    fn quien_prueba_no_pisa_la_partida_de_nadie() {
        let con = |pares: &'static [(&str, &str)]| {
            ranura(|n| {
                pares
                    .iter()
                    .find(|(k, _)| *k == n)
                    .map(|(_, v)| (*v).to_owned())
            })
        };
        assert_eq!(con(&[]).as_deref(), Some("partida"));
        assert_eq!(
            con(&[("tramo", "terraza")]).as_deref(),
            Some("partida_terraza")
        );
        assert_eq!(con(&[("dia", "6")]), None);
        assert_eq!(con(&[("tramo", "mano_ocre"), ("perfil", "camara")]), None);
        assert_eq!(con(&[("guardar", "0")]), None);
    }

    #[test]
    fn se_guarda_enseguida_si_pasa_algo_y_si_no_de_vez_en_cuando() {
        assert!(toca(None, 0.0, 1));
        assert!(!toca(Some((10.0, 1)), 11.0, 2), "acaba de guardar");
        assert!(toca(Some((10.0, 1)), 12.0, 2), "algo cambió");
        assert!(!toca(Some((10.0, 1)), 15.0, 1), "no pasó nada");
        assert!(toca(Some((10.0, 1)), 10.0 + CADA, 1));
    }

    #[test]
    fn guardar_cambia_el_archivo_de_una_vez() {
        let carpeta = std::env::temp_dir().join(format!("yssa_prueba_{}", std::process::id()));
        for texto in ["una", "dos"] {
            almacen::escribir_en(&carpeta, "partida", texto).unwrap();
            assert_eq!(
                std::fs::read_to_string(carpeta.join("partida.ron")).unwrap(),
                texto
            );
            assert!(!carpeta.join("partida.nuevo").exists());
        }
        std::fs::remove_dir_all(carpeta).unwrap();
    }
}
