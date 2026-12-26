//! Lo que se oye.
//!
//! Cada sonido tiene un trabajo, escrito en `Efecto::ficha`. Lo que avisa de
//! algo que se puede perder (te esperan, pasó sin ti) manda sobre lo demás.
//! Los diálogos no dicen palabras: se leen, y una voz inventada diría
//! cosas que el libro no dice. Quien habla murmura (`murmurar`), cada uno
//! en su tono, para que se note que es una persona la que habla. Nada
//! depende de oír: todo lo que suena también se ve o se lee.
//!
//! Los archivos salen de `tools/sonido.py`; ahí se retocan.

use bevy::audio::Volume;
use bevy::prelude::*;

use crate::boveda::MirarLaLuz;
use crate::galerias::Galerias;
use crate::grieta::{GALERIAS, Perfil, Pisadas};
use crate::interfaz::Pausa;
use crate::terraza::Terraza;
use crate::valle::{Bitacora, Dialogo, Figura, Juego, Narrador, Paneles, Vista};

pub struct SonidoPlugin;

impl Plugin for SonidoPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Volumen>()
            .init_resource::<Mesa>()
            .init_resource::<QueSuene>()
            .add_systems(Startup, cargar)
            // Después de todo lo que decide el cuadro.
            .add_systems(PostUpdate, (escuchar, tocar, murmurar, ambientar).chain());
    }
}

// --- el volumen --------------------------------------------------------------

/// Lo fuerte que suena el juego: todo junto y, aparte, la música y lo demás
/// (los pasos, los murmullos, el aire de cada sitio). De 0 a 10.
#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Volumen {
    pub general: u8,
    pub musica: u8,
    pub efectos: u8,
}

pub const VOLUMEN_MAS_ALTO: u8 = 10;

impl Default for Volumen {
    fn default() -> Self {
        Volumen {
            general: VOLUMEN_MAS_ALTO,
            musica: VOLUMEN_MAS_ALTO,
            efectos: VOLUMEN_MAS_ALTO,
        }
    }
}

/// El oído no oye en línea recta: a mitad de camino tiene que sonar a la
/// mitad.
fn paso_a_nivel(paso: u8) -> f32 {
    (f32::from(paso.min(VOLUMEN_MAS_ALTO)) / f32::from(VOLUMEN_MAS_ALTO)).powf(1.6)
}

impl Volumen {
    /// Lo que se eligió otra vez. Antes había un solo volumen, de 0 a 3.
    fn guardado(o: &crate::guardado::Opciones) -> Volumen {
        if let Some((general, musica, efectos)) = o.sonido {
            return Volumen {
                general: general.min(VOLUMEN_MAS_ALTO),
                musica: musica.min(VOLUMEN_MAS_ALTO),
                efectos: efectos.min(VOLUMEN_MAS_ALTO),
            };
        }
        let general = match o.volumen {
            Some(0) => 0,
            Some(1) => 5,
            Some(2) => 7,
            _ => VOLUMEN_MAS_ALTO,
        };
        Volumen {
            general,
            ..Volumen::default()
        }
    }

    /// Para todo lo que no es música.
    pub(crate) fn cuanto(self) -> f32 {
        paso_a_nivel(self.general) * paso_a_nivel(self.efectos)
    }

    pub(crate) fn de_la_musica(self) -> f32 {
        paso_a_nivel(self.general) * paso_a_nivel(self.musica)
    }
}

// --- los efectos -------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Efecto {
    Paso,
    PasoEnRoca,
    Cuerda,
    Salto,
    Caida,
    Aguada,
    Cruce,
    Nota,
    Ficha,
    Aviso,
    Perdido,
    Pagina,
    Nudo,
    NoEncaja,
    Apertura,
    Boton,
    Bomba,
    Chapuzon,
    Balsa,
    Alarma,
    SeApoya,
    Tapa,
    VuelveLaLuz,
    Trino,
    Aleteo,
    Croar,
    Puerta,
    Latido,
}

/// Cómo se toca un efecto.
struct Toque {
    archivos: &'static [&'static str],
    /// Nivel, en decibelios sobre el archivo ya normalizado.
    db: f32,
    /// Cuánto puede cambiar el tono de una vez a otra (0,05 es un 5 %).
    vaiven: f32,
    /// Lo mínimo entre dos veces, en segundos.
    descanso: f32,
    /// De los que piden sonar a la vez desde el cuaderno, gana el mayor.
    manda: u8,
}

const fn toque(archivos: &'static [&'static str], db: f32, vaiven: f32, descanso: f32) -> Toque {
    Toque {
        archivos,
        db,
        vaiven,
        descanso,
        manda: 0,
    }
}

impl Efecto {
    #[cfg(test)]
    const TODOS: [Efecto; 28] = [
        Efecto::Paso,
        Efecto::PasoEnRoca,
        Efecto::Cuerda,
        Efecto::Salto,
        Efecto::Caida,
        Efecto::Aguada,
        Efecto::Cruce,
        Efecto::Nota,
        Efecto::Ficha,
        Efecto::Aviso,
        Efecto::Perdido,
        Efecto::Pagina,
        Efecto::Nudo,
        Efecto::NoEncaja,
        Efecto::Apertura,
        Efecto::Boton,
        Efecto::Bomba,
        Efecto::Chapuzon,
        Efecto::Balsa,
        Efecto::Alarma,
        Efecto::SeApoya,
        Efecto::Tapa,
        Efecto::VuelveLaLuz,
        Efecto::Trino,
        Efecto::Aleteo,
        Efecto::Croar,
        Efecto::Puerta,
        Efecto::Latido,
    ];

    /// El trabajo de cada sonido y cómo se toca.
    fn ficha(self) -> Toque {
        match self {
            // El cuerpo del narrador: cerca y bajito.
            Efecto::Paso => toque(&["paso_1", "paso_2", "paso_3"], -12.0, 0.06, 0.12),
            Efecto::PasoEnRoca => toque(&["roca_1", "roca_2", "roca_3"], -10.0, 0.06, 0.12),
            Efecto::Cuerda => toque(&["cuerda_1", "cuerda_2"], -9.0, 0.06, 0.2),
            Efecto::Salto => toque(&["salto"], -11.0, 0.05, 0.1),
            Efecto::Caida => toque(&["caida"], -7.0, 0.05, 0.15),
            // Cambiar de vista: el papel se moja y se seca.
            Efecto::Aguada => toque(&["aguada"], -6.0, 0.03, 0.5),
            Efecto::Cruce => toque(&["cruce"], -3.0, 0.0, 1.0),
            // El cuaderno.
            Efecto::Nota => toque(&["nota_1", "nota_2"], -13.0, 0.05, 1.2),
            Efecto::Ficha => Toque {
                manda: 1,
                ..toque(&["ficha"], -6.0, 0.0, 0.8)
            },
            Efecto::Pagina => toque(&["pagina"], -8.0, 0.04, 0.1),
            Efecto::Nudo => toque(&["nudo"], -4.0, 0.0, 0.2),
            Efecto::NoEncaja => toque(&["no_encaja"], -8.0, 0.03, 0.2),
            Efecto::Apertura => toque(&["apertura"], -1.0, 0.0, 2.0),
            // Lo que se puede perder: tiene que oírse por encima de todo.
            Efecto::Aviso => Toque {
                manda: 3,
                ..toque(&["aviso"], -2.0, 0.0, 1.5)
            },
            Efecto::Perdido => Toque {
                manda: 2,
                ..toque(&["perdido"], -6.0, 0.0, 1.5)
            },
            Efecto::Boton => toque(&["boton"], -13.0, 0.03, 0.03),
            // Las galerías viejas.
            Efecto::Bomba => toque(&["bomba"], -4.0, 0.04, 0.2),
            Efecto::Chapuzon => toque(&["chapuzon"], -3.0, 0.03, 0.5),
            Efecto::Balsa => toque(&["balsa"], -6.0, 0.03, 1.0),
            // Las cámaras.
            Efecto::Alarma => toque(&["alarma"], -7.0, 0.0, 0.2),
            Efecto::SeApoya => toque(&["se_apoya"], -1.0, 0.0, 1.0),
            Efecto::Tapa => toque(&["tapa"], -7.0, 0.04, 0.2),
            // El picaporte de una casa, sin despertar a nadie.
            Efecto::Puerta => toque(&["puerta"], -14.0, 0.05, 0.3),
            // Lo que no lo reconoce, cerca: se nota antes de verse.
            Efecto::Latido => toque(&["latido"], -9.0, 0.02, 0.3),
            Efecto::VuelveLaLuz => toque(&["vuelve_la_luz"], -2.0, 0.0, 1.0),
            // Los animales: que se note que hay alguien más, y de lejos.
            Efecto::Trino => toque(&["trino_1", "trino_2", "trino_3"], -21.0, 0.07, 2.5),
            Efecto::Aleteo => toque(&["aleteo"], -16.0, 0.06, 0.7),
            Efecto::Croar => toque(&["croar"], -20.0, 0.10, 1.6),
        }
    }
}

// --- los ambientes -----------------------------------------------------------

/// El sitio que suena de fondo.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
enum Lugar {
    Valle,
    Grieta,
    Galerias,
    /// Al otro lado de una cámara, en el tiempo de ellos.
    Ellos,
}

impl Lugar {
    fn archivo(self) -> &'static str {
        match self {
            Lugar::Valle => "ambiente_valle",
            Lugar::Grieta => "ambiente_grieta",
            Lugar::Galerias => "ambiente_galerias",
            Lugar::Ellos => "ambiente_ellos",
        }
    }

    fn donde(acoplado: bool, en_camara: bool, abajo: Option<usize>) -> Lugar {
        match abajo {
            _ if acoplado || en_camara => Lugar::Ellos,
            Some(GALERIAS) => Lugar::Galerias,
            Some(_) => Lugar::Grieta,
            None => Lugar::Valle,
        }
    }
}

const DB_DE_FONDO: f32 = -9.0;
/// Lo que tarda un fondo en dar paso a otro, en segundos.
const RELEVO: f32 = 2.5;

/// La música del Valle: cinco pistas del mismo largo que suenan a la vez.
/// La primera (la lámina sola) está siempre; las demás entran según se
/// llena el cuaderno, y ya no se van.
const MUSICA: [&str; 5] = ["musica_1", "musica_2", "musica_3", "musica_4", "musica_5"];
/// Cuánto hay que llevar descubierto para que entre cada pista.
const ENTRA_CON: [usize; 5] = [0, 2, 5, 9, 14];
/// El nivel de cada pista: la melodía delante, lo demás la arropa.
const DB_DE_MUSICA: [f32; 5] = [-10.0, -17.0, -14.0, -18.0, -15.0];
/// Lo que tarda en entrar una pista nueva, para que se note sin asustar.
const ENTRADA_DE_PISTA: f32 = 5.0;
/// La música espera un momento al empezar.
const PRIMERA_MUSICA: f32 = 4.0;

/// Lo que el narrador lleva descubierto: lo apuntado, lo atado y los
/// círculos abiertos.
fn descubierto(mundo: &yssa_core::guion::Mundo) -> usize {
    mundo.fichas.len() + mundo.ataduras.len() + 3 * mundo.circulo_abierto as usize
}

/// Cuántas pistas suenan con eso.
fn pistas_con(descubierto: usize) -> usize {
    ENTRA_CON.iter().filter(|n| **n <= descubierto).count()
}

/// Cuánto de la música se oye en cada sitio: entera arriba, a medias en
/// las grietas y nada al otro lado, donde el tiempo es de ellos.
fn musica_en(lugar: Lugar) -> f32 {
    match lugar {
        Lugar::Valle => 1.0,
        Lugar::Grieta | Lugar::Galerias => 0.45,
        Lugar::Ellos => 0.0,
    }
}
/// En pausa, el fondo se queda lejos.
const EN_PAUSA: f32 = 0.35;

pub(crate) fn ruta(archivo: &str) -> String {
    format!("sonido/{archivo}.ogg")
}

pub(crate) fn lineal(db: f32) -> f32 {
    10f32.powf(db / 20.0)
}

/// La subida y la bajada de un relevo: con seno la suma de los dos fondos
/// se mantiene igual de fuerte a mitad de camino.
fn potencia_igual(t: f32) -> f32 {
    (t.clamp(0.0, 1.0) * std::f32::consts::FRAC_PI_2).sin()
}

// --- la mesa -----------------------------------------------------------------

/// Lo que se oyó en el cuadro anterior: lo que suena es lo que cambia.
#[derive(Default, Clone, PartialEq)]
struct Oido {
    andando: Option<u32>,
    abajo: Option<Pisadas>,
    dentro: Option<u32>,
    en_camara: bool,
    cuaderno: bool,
    fallos: u32,
    nudos: usize,
    apertura: bool,
    menu: (bool, usize),
    bomba: bool,
    a_bordo: bool,
    empapado: bool,
    alarmas: usize,
    apoyada: bool,
    lumbrera: Option<usize>,
    volvio: bool,
}

#[derive(Resource, Default)]
struct Mesa {
    antes: Option<Oido>,
    /// Segundos que el narrador lleva en el aire.
    en_el_aire: f32,
    cola: Vec<Efecto>,
    /// Cuándo sonó cada uno por última vez.
    ultima: std::collections::HashMap<Efecto, f32>,
    veces: u32,
    /// Para no soltar los archivos entre dos toques.
    cargados: Vec<Handle<AudioSource>>,
}

/// Lo que piden que suene otras partes del juego, para el próximo cuadro.
#[derive(Resource, Default)]
pub(crate) struct QueSuene(pub(crate) Vec<Efecto>);

fn cargar(mut commands: Commands, assets: Res<AssetServer>, mut mesa: ResMut<Mesa>) {
    commands.insert_resource(Volumen::guardado(&crate::guardado::opciones()));
    let efectos = EFECTOS_DE_ARRANQUE
        .iter()
        .flat_map(|e| e.ficha().archivos.iter());
    for a in efectos.chain(MUSICA.iter()) {
        mesa.cargados.push(assets.load(ruta(a)));
    }
}

/// Los que pueden hacer falta en los primeros segundos.
const EFECTOS_DE_ARRANQUE: [Efecto; 8] = [
    Efecto::Paso,
    Efecto::PasoEnRoca,
    Efecto::Nota,
    Efecto::Ficha,
    Efecto::Aviso,
    Efecto::Pagina,
    Efecto::Boton,
    Efecto::Aguada,
];

/// Lo que hay que tocar al pasar de un cuadro al siguiente.
fn lo_que_cambia(antes: &Oido, ahora: &Oido, en_el_aire: f32) -> Vec<Efecto> {
    let mut s = Vec::new();
    let mut si = |cond: bool, e: Efecto| {
        if cond {
            s.push(e);
        }
    };
    si(
        ahora.andando.is_some_and(|p| p > 0) && antes.andando != ahora.andando,
        Efecto::Paso,
    );
    si(
        ahora.dentro.is_some_and(|p| p > 0) && antes.dentro != ahora.dentro,
        Efecto::PasoEnRoca,
    );
    if let (Some(a), Some(b)) = (antes.abajo, ahora.abajo) {
        let otro_paso = b.paso != a.paso && b.paso > 0;
        si(otro_paso && b.en_suelo && a.en_suelo, Efecto::PasoEnRoca);
        si(otro_paso && b.en_cuerda && a.en_cuerda, Efecto::Cuerda);
        si(a.en_suelo && !b.en_suelo && b.sube, Efecto::Salto);
        // Un reborde no es una caída.
        si(
            !a.en_suelo && b.en_suelo && en_el_aire > 0.18,
            Efecto::Caida,
        );
    }
    let aguada = |o: &Oido| o.abajo.is_some_and(|p| p.aguada);
    si(!aguada(antes) && aguada(ahora), Efecto::Aguada);
    si(antes.en_camara != ahora.en_camara, Efecto::Cruce);
    si(antes.cuaderno != ahora.cuaderno, Efecto::Pagina);
    si(ahora.nudos > antes.nudos && !ahora.apertura, Efecto::Nudo);
    si(ahora.fallos > antes.fallos, Efecto::NoEncaja);
    si(!antes.apertura && ahora.apertura, Efecto::Apertura);
    si(antes.menu != ahora.menu, Efecto::Boton);
    si(!antes.bomba && ahora.bomba, Efecto::Bomba);
    si(!antes.a_bordo && ahora.a_bordo, Efecto::Balsa);
    si(!antes.empapado && ahora.empapado, Efecto::Chapuzon);
    si(antes.alarmas != ahora.alarmas, Efecto::Alarma);
    si(!antes.apoyada && ahora.apoyada, Efecto::SeApoya);
    si(antes.lumbrera != ahora.lumbrera, Efecto::Tapa);
    si(!antes.volvio && ahora.volvio, Efecto::VuelveLaLuz);
    s
}

/// De lo que pide el cuaderno en un mismo cuadro, solo lo más importante.
fn el_que_manda(pedidos: &[Efecto]) -> Option<Efecto> {
    pedidos.iter().copied().max_by_key(|e| e.ficha().manda)
}

fn escuchar(
    time: Res<Time<Real>>,
    juego: Res<Juego>,
    perfil: Res<Perfil>,
    paneles: Res<Paneles>,
    pausa: Res<Pausa>,
    terraza: Res<Terraza>,
    galerias: Res<Galerias>,
    boveda: Res<MirarLaLuz>,
    guardado: Res<crate::guardado::Guardado>,
    figura: Query<&Figura, With<Narrador>>,
    mut bitacora: ResMut<Bitacora>,
    mut mesa: ResMut<Mesa>,
    mut retomada: Local<bool>,
) {
    let (cuaderno, fallos, apertura) = paneles.oido();
    let (bomba, a_bordo) = galerias.oido();
    let (lumbrera, volvio) = boveda.oido();
    let ahora = Oido {
        andando: figura
            .single()
            .ok()
            .filter(|_| !perfil.ocupado())
            .and_then(Figura::paso),
        // También con el mapa delante: la aguada empieza antes de bajar.
        abajo: Some(perfil.oido()),
        dentro: terraza.paso().or(boveda.paso()),
        en_camara: perfil.en_camara,
        cuaderno,
        fallos,
        nudos: juego.partida.mundo.ataduras.len(),
        apertura,
        menu: pausa.oido(),
        bomba,
        a_bordo,
        empapado: perfil.hasta_soltar,
        alarmas: terraza.trapo.alarmas.iter().flatten().count(),
        apoyada: terraza.trapo.resultado.is_some(),
        lumbrera,
        volvio,
    };
    let pedidos = if bitacora.is_changed() {
        bitacora.oido()
    } else {
        Vec::new()
    };
    // Al retomar una partida cambia todo de golpe, pero no ha pasado nada.
    let salto = std::mem::replace(&mut *retomada, guardado.retomada) != guardado.retomada;
    let abajo = perfil.oido();
    if let Some(antes) = mesa.antes.replace(ahora.clone())
        && !salto
    {
        let en_el_aire = mesa.en_el_aire;
        mesa.cola.extend(lo_que_cambia(&antes, &ahora, en_el_aire));
        mesa.cola.extend(el_que_manda(&pedidos));
    }
    mesa.en_el_aire = if perfil.activo && !abajo.en_suelo && !abajo.en_cuerda {
        mesa.en_el_aire + time.delta_secs()
    } else {
        0.0
    };
}

fn tocar(
    mut commands: Commands,
    time: Res<Time<Real>>,
    assets: Res<AssetServer>,
    volumen: Res<Volumen>,
    mut mesa: ResMut<Mesa>,
    mut piden: ResMut<QueSuene>,
) {
    let ahora = time.elapsed_secs();
    mesa.cola.append(&mut piden.0);
    for efecto in std::mem::take(&mut mesa.cola) {
        let t = efecto.ficha();
        if volumen.cuanto() == 0.0
            || mesa
                .ultima
                .get(&efecto)
                .is_some_and(|antes| ahora - antes < t.descanso)
        {
            continue;
        }
        mesa.ultima.insert(efecto, ahora);
        mesa.veces = mesa.veces.wrapping_add(1);
        // Un vaivén que parece azar sin serlo: nunca dos iguales seguidos.
        let n = mesa.veces;
        let azar = (n.wrapping_mul(2_654_435_761) >> 16) as f32 / 65_535.0 * 2.0 - 1.0;
        let archivo = t.archivos[n as usize % t.archivos.len()];
        commands.spawn((
            AudioPlayer::<AudioSource>(assets.load(ruta(archivo))),
            PlaybackSettings::DESPAWN
                .with_volume(Volume::Linear(lineal(t.db) * volumen.cuanto()))
                .with_speed(1.0 + azar * t.vaiven),
        ));
    }
}

// --- el murmullo de quien habla ------------------------------------------------

/// Las frases sin palabras: se alternan para que nadie repita la misma.
pub(crate) const MURMULLOS: [&str; 4] = ["murmullo_1", "murmullo_2", "murmullo_3", "murmullo_4"];
/// La flauta y el tambor de la plaza en el último círculo: los pone
/// `gente_de_despues.rs`, según lo cerca que se esté.
pub(crate) const TOCAN_EN_LA_PLAZA: &str = "musica_de_la_plaza";
/// Más bajo que los pasos: acompaña a la lectura, no la tapa.
const MURMULLO_DB: f32 = -11.0;

/// El tono de cada cual: los niños arriba, los viejos abajo, y los demás
/// repartidos para que dos que hablan seguidos no suenen igual.
fn tono_de(quien: &str) -> f32 {
    match quien {
        "noa" => 1.62,
        "ari" | "kai" | "elin" | "rufo" => 1.38,
        "runa" | "frida" => 1.28,
        "clara" | "ilse" | "vera" | "leira" | "nils" => 1.16,
        "orla" | "mara" | "signe" | "alma" | "marit" => 1.06,
        "edda" | "tilda" | "dagna" => 0.98,
        "narrador" => 0.9,
        "emil" | "niko" | "erik" | "ciro" => 0.86,
        "bruno" | "aron" | "ivo" | "hugo" => 0.8,
        "joel" | "arno" | "otto" | "lasse" | "anselmo" => 0.74,
        otro => {
            // Quien no está en la lista tiene también su tono, siempre el mismo.
            let suma: u32 = otro.bytes().map(u32::from).sum();
            0.84 + (suma % 9) as f32 * 0.04
        }
    }
}

/// Cuando alguien empieza a decir algo, murmura. Lo que el narrador cuenta
/// de otros (sin que nadie hable) no suena.
fn murmurar(
    mut commands: Commands,
    assets: Res<AssetServer>,
    volumen: Res<Volumen>,
    dialogo: Res<Dialogo>,
    paneles: Res<Paneles>,
    vista: Res<Vista>,
    mut dicho: Local<Option<(String, String)>>,
    mut veces: Local<u32>,
) {
    let ahora = dialogo
        .cola
        .first()
        .filter(|_| *vista == Vista::Valle && !paneles.a_pantalla_limpia())
        .cloned();
    if *dicho == ahora {
        return;
    }
    *dicho = ahora;
    let Some((quien, _)) = dicho.as_ref() else {
        return;
    };
    if quien.starts_with('~') || quien.is_empty() || volumen.cuanto() == 0.0 {
        return;
    }
    *veces = veces.wrapping_add(1);
    let archivo = MURMULLOS[*veces as usize % MURMULLOS.len()];
    commands.spawn((
        AudioPlayer::<AudioSource>(assets.load(ruta(archivo))),
        PlaybackSettings::DESPAWN
            .with_volume(Volume::Linear(lineal(MURMULLO_DB) * volumen.cuanto()))
            .with_speed(tono_de(&quien.to_lowercase())),
    ));
}

/// Un fondo sonando: cuál y cuánto, de 0 a 1.
#[derive(Component)]
struct Fondo(Lugar, f32);
/// Una pista de la música: cuál y cuánto se oye, de 0 a 1.
#[derive(Component)]
struct Pista(usize, f32);

/// El fondo del sitio donde se está y la música del Valle, por capas.
fn ambientar(
    mut commands: Commands,
    time: Res<Time<Real>>,
    assets: Res<AssetServer>,
    volumen: Res<Volumen>,
    vista: Res<Vista>,
    perfil: Res<Perfil>,
    (pausa, portada): (Res<Pausa>, Res<crate::portada::Portada>),
    juego: Res<Juego>,
    mut fondos: Query<(Entity, &mut Fondo, Option<&mut AudioSink>), Without<Pista>>,
    mut pistas: Query<(&mut Pista, Option<&mut AudioSink>)>,
) {
    let dt = time.delta_secs().min(0.25);
    let ahora = time.elapsed_secs();
    let aqui = Lugar::donde(
        *vista == Vista::Acoplado,
        perfil.en_camara || perfil.en_capsula,
        perfil.activo.then(|| perfil.cual()),
    );
    let lejos = if pausa.abierta { EN_PAUSA } else { 1.0 };
    let (general, de_musica) = (volumen.cuanto() * lejos, volumen.de_la_musica() * lejos);
    let mut suena = false;
    for (e, mut fondo, sink) in &mut fondos {
        let toca = fondo.0 == aqui;
        suena |= toca;
        // Hasta que el archivo no está, no empieza a subir.
        let Some(mut sink) = sink else {
            continue;
        };
        let hacia = if toca { dt } else { -dt } / RELEVO;
        fondo.1 = (fondo.1 + hacia).clamp(0.0, 1.0);
        if !toca && fondo.1 == 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        sink.set_volume(Volume::Linear(
            potencia_igual(fondo.1) * lineal(DB_DE_FONDO) * general,
        ));
    }
    if !suena {
        commands.spawn((
            AudioPlayer::<AudioSource>(assets.load(ruta(aqui.archivo()))),
            PlaybackSettings::LOOP.with_volume(Volume::SILENT),
            Fondo(aqui, 0.0),
        ));
    }
    // La música: todas las pistas echan a andar a la vez, calladas, y
    // cada una sube cuando le toca.
    if pistas.is_empty() {
        let listas = MUSICA
            .iter()
            .all(|m| assets.is_loaded_with_dependencies(&assets.load::<AudioSource>(ruta(m))));
        if listas && ahora >= PRIMERA_MUSICA {
            for (i, m) in MUSICA.iter().enumerate() {
                commands.spawn((
                    AudioPlayer::<AudioSource>(assets.load(ruta(m))),
                    PlaybackSettings::LOOP.with_volume(Volume::SILENT),
                    Pista(i, 0.0),
                ));
            }
        }
        return;
    }
    // La portada y la llegada llevan la suya, más llena que la primera semana.
    let suenan = portada
        .pistas()
        .unwrap_or_else(|| pistas_con(descubierto(&juego.partida.mundo)));
    let aqui_se_oye = musica_en(aqui);
    for (mut pista, sink) in &mut pistas {
        let Some(mut sink) = sink else {
            continue;
        };
        let quiere = if pista.0 < suenan { aqui_se_oye } else { 0.0 };
        let paso = dt / ENTRADA_DE_PISTA;
        pista.1 = if pista.1 < quiere {
            (pista.1 + paso).min(quiere)
        } else {
            (pista.1 - paso).max(quiere)
        };
        sink.set_volume(Volume::Linear(
            potencia_igual(pista.1) * lineal(DB_DE_MUSICA[pista.0]) * de_musica,
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    const LUGARES: [Lugar; 4] = [Lugar::Valle, Lugar::Grieta, Lugar::Galerias, Lugar::Ellos];

    #[test]
    fn cada_sonido_tiene_su_archivo_y_cada_archivo_su_sonido() {
        let carpeta = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/sonido");
        let hay: BTreeSet<String> = std::fs::read_dir(carpeta)
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|x| x == "ogg"))
            .map(|p| p.file_stem().unwrap().to_string_lossy().into_owned())
            .collect();
        let piden: BTreeSet<String> = Efecto::TODOS
            .iter()
            .flat_map(|e| e.ficha().archivos.iter().copied())
            .chain(LUGARES.iter().map(|l| l.archivo()))
            .chain(MUSICA)
            .chain(MURMULLOS)
            .chain([TOCAN_EN_LA_PLAZA])
            .map(str::to_owned)
            .collect();
        assert_eq!(hay, piden);
    }

    #[test]
    fn la_musica_suma_pistas_segun_se_descubre() {
        let mut mundo = yssa_core::guion::Mundo::default();
        assert_eq!(pistas_con(descubierto(&mundo)), 1, "la lámina sola");
        let mut antes = 1;
        for n in 0..16 {
            mundo.fichas.insert(format!("ficha_{n}"));
            let ahora = pistas_con(descubierto(&mundo));
            assert!(ahora >= antes, "ninguna pista se va");
            antes = ahora;
        }
        assert_eq!(antes, MUSICA.len(), "con el cuaderno lleno suenan todas");
        // Abrir un círculo también cuenta.
        let otro = yssa_core::guion::Mundo {
            circulo_abierto: 1,
            ..Default::default()
        };
        assert!(pistas_con(descubierto(&otro)) > 1);
        // Al otro lado no se oye; en las grietas, menos que arriba.
        assert_eq!(musica_en(Lugar::Ellos), 0.0);
        assert!(musica_en(Lugar::Grieta) < musica_en(Lugar::Valle));
    }

    #[test]
    fn cada_cual_murmura_en_su_tono() {
        assert!(tono_de("noa") > tono_de("clara"));
        assert!(tono_de("clara") > tono_de("narrador"));
        assert!(tono_de("narrador") > tono_de("joel"));
        // Quien no está en la lista suena siempre igual, y como una persona.
        let alguien = tono_de("la_vecina");
        assert_eq!(alguien, tono_de("la_vecina"));
        assert!((0.7..1.3).contains(&alguien));
    }

    #[test]
    fn lo_que_se_puede_perder_manda_sobre_la_nota_que_lo_cuenta() {
        assert_eq!(
            el_que_manda(&[Efecto::Aviso, Efecto::Nota, Efecto::Ficha]),
            Some(Efecto::Aviso)
        );
        assert_eq!(
            el_que_manda(&[Efecto::Nota, Efecto::Ficha]),
            Some(Efecto::Ficha)
        );
        assert_eq!(el_que_manda(&[]), None);
        // Y suena más fuerte que cualquier paso o nota.
        for e in [
            Efecto::Paso,
            Efecto::PasoEnRoca,
            Efecto::Nota,
            Efecto::Boton,
        ] {
            assert!(Efecto::Aviso.ficha().db >= e.ficha().db + 6.0, "{e:?}");
        }
    }

    #[test]
    fn solo_suena_lo_que_cambia() {
        let quieto = Oido {
            abajo: Some(Pisadas {
                en_suelo: true,
                ..Pisadas::default()
            }),
            ..Oido::default()
        };
        assert!(lo_que_cambia(&quieto, &quieto, 0.0).is_empty());
        let mut salta = quieto.clone();
        salta.abajo = Some(Pisadas {
            sube: true,
            ..Pisadas::default()
        });
        assert_eq!(lo_que_cambia(&quieto, &salta, 0.0), [Efecto::Salto]);
        assert_eq!(lo_que_cambia(&salta, &quieto, 0.7), [Efecto::Caida]);
        // Bajar un reborde no es caerse.
        assert!(lo_que_cambia(&salta, &quieto, 0.05).is_empty());
        // El último nudo abre el círculo: suena la apertura, no los dos.
        let abre = Oido {
            nudos: 1,
            apertura: true,
            ..quieto.clone()
        };
        assert_eq!(lo_que_cambia(&quieto, &abre, 0.0), [Efecto::Apertura]);
    }

    #[test]
    fn el_primer_paso_no_suena_antes_de_apoyar_el_pie() {
        let de_pie = Oido::default();
        let echa_a_andar = Oido {
            andando: Some(0),
            ..Oido::default()
        };
        let apoya = Oido {
            andando: Some(1),
            ..Oido::default()
        };
        assert!(lo_que_cambia(&de_pie, &echa_a_andar, 0.0).is_empty());
        assert_eq!(lo_que_cambia(&echa_a_andar, &apoya, 0.0), [Efecto::Paso]);
        assert!(lo_que_cambia(&apoya, &de_pie, 0.0).is_empty());
    }

    #[test]
    fn cada_sitio_tiene_su_fondo_y_el_relevo_no_da_un_bajon() {
        assert_eq!(Lugar::donde(false, false, None), Lugar::Valle);
        assert_eq!(Lugar::donde(false, false, Some(0)), Lugar::Grieta);
        assert_eq!(Lugar::donde(false, false, Some(GALERIAS)), Lugar::Galerias);
        assert_eq!(Lugar::donde(false, true, Some(GALERIAS)), Lugar::Ellos);
        assert_eq!(Lugar::donde(true, false, None), Lugar::Ellos);
        for i in 0..=10 {
            let t = i as f32 / 10.0;
            let suma = potencia_igual(t).powi(2) + potencia_igual(1.0 - t).powi(2);
            assert!((suma - 1.0).abs() < 1e-4);
        }
    }

    #[test]
    fn la_musica_y_los_efectos_se_callan_por_separado() {
        let v = Volumen::default();
        assert_eq!((v.cuanto(), v.de_la_musica()), (1.0, 1.0));
        let v = Volumen { musica: 0, ..v };
        assert_eq!((v.cuanto(), v.de_la_musica()), (1.0, 0.0));
        let v = Volumen { general: 0, ..v };
        assert_eq!((v.cuanto(), v.de_la_musica()), (0.0, 0.0));
    }

    #[test]
    fn el_volumen_de_antes_se_respeta() {
        let viejas = |v| crate::guardado::Opciones {
            volumen: v,
            ..Default::default()
        };
        assert_eq!(Volumen::guardado(&viejas(None)), Volumen::default());
        assert_eq!(Volumen::guardado(&viejas(Some(0))).cuanto(), 0.0);
        assert_eq!(Volumen::guardado(&viejas(Some(3))).cuanto(), 1.0);
    }
}
