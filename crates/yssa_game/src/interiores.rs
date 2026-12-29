//! Las casas por dentro.
//!
//! En el Valle, andando contra la puerta de una casa se entra en ella: el
//! papel se lava y se pasa a su cuarto, que está con los demás en la hoja
//! de interiores (`hojas::INTERIORES`). Dentro, la zona se llama como la
//! casa, así que las escenas del guion, los quehaceres y las recetas de esa
//! casa valen igual que fuera. Además:
//!
//! - quien por su rutina está en esa casa a esa hora, está dentro, en su
//!   sitio (`vecindario` pregunta aquí dónde se pone cada cual);
//! - lo que hay en el cuarto se anota al mirarlo de cerca, una vez;
//! - con `F`, el dueño pide algo o recibe lo que pidió, y en los puestos se
//!   cambia una cosa por otra (`yssa_core::casas`).
//!
//! Se sale pisando el escalón de la puerta. Los cuartos los pinta
//! `tools/arte/interiores_pintados.py`, cada uno en su dibujo: solo está en
//! memoria aquel en el que se está (o a cuya puerta se está). Los muebles van
//! además sueltos y de pie, para que tapen a quien pasa por detrás.

use bevy::prelude::*;
use serde::Deserialize;
use yssa_core::casas::{Casas, Trato, Vecinos};
use yssa_core::mapa::Mapa;
use yssa_core::partida::{Partida, Suceso};

use crate::hojas::{Hojas, INTERIORES, VALLE};
use crate::valle::{
    Bitacora, DelMapa, Dialogo, Figura, Juego, MapaDelValle, Narrador, Paneles, Vista, a_px,
};

const CUARTOS_RON: &str = include_str!("../../../assets/mapas/interiores/cuartos.ron");
const CASAS_RON: &str = include_str!("../../../assets/progresion/casas.ron");
const VECINOS_RON: &str = include_str!("../../../assets/progresion/vecinos.ron");

/// Los muebles de las salas del Instituto, que se ven desde la calle.
const MUEBLES_RON: &str = include_str!("../../../assets/mapas/valle_c0/muebles.ron");

/// A qué distancia del escalón de una casa del Valle se puede entrar.
const JUNTO_A_LA_PUERTA: f32 = 38.0;
/// Lo ancha que es una puerta: empujar más al lado es empujar la pared.
const ANCHO_DE_LA_PUERTA: f32 = 36.0;
/// Lo que hay que empujar contra la puerta para entrar, en segundos.
const EMPUJE_S: f32 = 0.22;
/// A qué distancia del escalón de dentro se sale.
const EN_EL_ESCALON: f32 = 13.0;
/// A cuánto del felpudo de fuera se está ya encima.
const SOBRE_EL_FELPUDO: f32 = 13.0;
/// A cuánto de la puerta se deja al narrador al salir: fuera del felpudo.
const PASO_AL_SALIR: f32 = 18.0;
/// Lo que se arrima a la hoja, desde el escalón, quien espera para pasar.
const PASO_DE_ESPERA: f32 = 4.0;
/// Desde cuánto se mira una cosa de cerca.
const DE_CERCA: f32 = 30.0;
/// Lo que cuesta un trato, en minutos del Valle.
const MINUTOS_DE_UN_TRATO: f64 = 10.0;

/// Lo que tarda en abrir la puerta antes de pasar, y al salir.
const ABRE_S: f32 = 0.46;
const SALE_S: f32 = 0.3;
/// El paso que da hacia dentro cuando la hoja cede: lo que dura y sus px.
const PASO_ADENTRO_S: f32 = 0.18;
const PASO_ADENTRO: f32 = 12.0;
/// Lo que hay del escalón al umbral, y lo que se queda corto de él: pasado
/// el umbral, el narrador estaría detrás de la casa.
const DEL_ESCALON_AL_UMBRAL: f32 = 24.0;
const SIN_PASAR_DEL_UMBRAL: f32 = 9.0;
/// Lo que la hoja de la puerta tarda en abrirse o en cerrarse del todo.
const GIRA_LA_HOJA_S: f32 = 0.38;
/// La puerta que se abre: cuadros de su dibujo, lo que miden en px y a qué
/// escala van en el mapa (`tools/arte/puertas.py`).
const CUADROS_DE_PUERTA: usize = 5;
const CUADRO_DE_PUERTA: Vec2 = Vec2::new(48.0, 80.0);
const ESCALA_DE_PUERTA: f32 = 0.5;
/// En las casas con la puerta a un lado, lo que el muro sobresale del umbral.
const GRUESO_DEL_MURO: f32 = 7.0;
/// Cuánto se ve un felpudo: de lejos casi nada, y algo más al acercarse.
const FELPUDO_DE_LEJOS: f32 = 0.22;
const FELPUDO_DE_CERCA: f32 = 0.7;
/// A qué distancia empieza a notarse más y a cuál se ve del todo.
const SE_NOTA_DESDE: (f32, f32) = (150.0, 40.0);

/// Un cuarto de la hoja de interiores, en px del juego (ya con el origen
/// de la hoja).
#[derive(Debug, Clone, Deserialize)]
pub(crate) struct Cuarto {
    pub casa: String,
    /// Lo que ocupa su dibujo, con la pared y el escalón.
    dibujo: (f32, f32, f32, f32),
    suelo: (f32, f32, f32, f32),
    /// Donde se aparece al entrar: justo por dentro de la puerta.
    pub llegada: (f32, f32),
    /// El escalón: pisarlo es salir.
    salida: (f32, f32),
    sitios: Vec<(String, (f32, f32))>,
    cosas: Vec<(String, (f32, f32))>,
    /// Cada mueble: su recuadro y la y del suelo en la que se apoya.
    muebles: Vec<(f32, f32, f32, f32, f32)>,
    /// Un sitio del guion que está dentro de esta casa (la sala de la
    /// carpintería), y dónde se pone quien esté en él.
    #[serde(default)]
    anexo: Option<(String, (f32, f32))>,
}

impl Cuarto {
    /// Si estar en esa zona es estar en este cuarto.
    pub(crate) fn es_de(&self, zona: &str) -> bool {
        yssa_core::casas::casa_de(zona) == self.casa
    }

    /// Dónde se pone quien está en esa parte de la casa, si es una aparte.
    pub(crate) fn sitio_del_anexo(&self, zona: &str) -> Option<(f32, f32)> {
        let (anexo, sitio) = self.anexo.as_ref()?;
        (anexo == zona).then_some(*sitio)
    }

    /// Si un punto cae en este cuarto (con su pared y su escalón).
    pub(crate) fn tiene(&self, (x, y): (f32, f32)) -> bool {
        let (x0, y0, x1, y1) = self.suelo;
        x >= x0 - 12.0 && x <= x1 + 12.0 && y >= y0 - 70.0 && y <= y1 + 48.0
    }

    /// La cosa que se tiene delante, la más cercana, y dónde está.
    fn cosa_cerca(&self, px: (f32, f32)) -> Option<(&str, (f32, f32))> {
        self.cosas
            .iter()
            .map(|(cosa, p)| (cosa.as_str(), *p, (p.0 - px.0).hypot(p.1 - px.1)))
            .filter(|(_, _, lejos)| *lejos <= DE_CERCA)
            .min_by(|a, b| a.2.total_cmp(&b.2))
            .map(|(cosa, p, _)| (cosa, p))
    }

    /// Dónde se pone alguien: su sitio si lo tiene, y si no el primero de
    /// los de visita que quede libre.
    pub(crate) fn sitio_de(&self, quien: &str, ocupados: &[(f32, f32)]) -> (f32, f32) {
        let libre = |p: &(f32, f32)| ocupados.iter().all(|o| (o.0 - p.0).hypot(o.1 - p.1) > 30.0);
        self.sitios
            .iter()
            .find(|(q, _)| q == quien)
            .or_else(|| self.sitios.iter().find(|(q, p)| q.is_empty() && libre(p)))
            .or_else(|| self.sitios.iter().find(|(_, p)| libre(p)))
            .map_or(self.llegada, |(_, p)| *p)
    }
}

#[derive(Resource)]
pub(crate) struct Interiores {
    pub casas: Casas,
    cuartos: Vec<Cuarto>,
    /// Lo que lleva empujando contra una puerta.
    empuje: f32,
    /// Recién salido: hasta que no se suelta el paso, la puerta no vuelve a
    /// tragarse al narrador.
    recien_salido: bool,
    /// Si lo de arriba viene de haber salido por una puerta (y basta con
    /// dejar de andar hacia ella) o de empezar la partida junto a una (y
    /// entonces hay que apartarse).
    salio_por_la_puerta: bool,
    /// El paso con el que se acaba de salir, mientras no se suelte.
    de_salida: Option<DeSalida>,
    /// Ya se anotó que se espera a que alguien termine de hablar.
    espera_anotada: bool,
    /// La puerta por la que se está pasando.
    pasa: Option<Pasa>,
    /// La última puerta que se abrió: la casa y cuánto está abierta.
    puerta: Option<(String, f32)>,
}

/// Quien sale de una casa con la tecla apretada: hasta que la suelte o
/// tuerza no abre otra puerta (las hay enfrentadas, a dos pasos).
#[derive(Debug, Clone, Copy, PartialEq)]
struct DeSalida {
    rumbo: Vec2,
    /// Cuadros seguidos sin andar. Al llegar al otro lado hay alguno.
    quieto: u8,
}

impl DeSalida {
    fn sigue(self, anda: bool, rumbo: Vec2) -> Option<DeSalida> {
        let quieto = if anda { 0 } else { self.quieto + 1 };
        let mismo = !anda || rumbo.dot(self.rumbo) > 0.9;
        (mismo && quieto < 4).then_some(DeSalida { quieto, ..self })
    }
}

/// Si se puede pasar una puerta ahora. A media conversación, no: si no, quien
/// habla se queda en la calle y su voz entra en la casa de otro. Se anota una
/// vez por qué no se abre.
fn se_puede_cruzar(
    dialogo: &Dialogo,
    interiores: &mut Interiores,
    bitacora: &mut Bitacora,
) -> bool {
    let Some(quien) = dialogo.a_medias_con() else {
        interiores.espera_anotada = false;
        return true;
    };
    if !interiores.espera_anotada {
        interiores.espera_anotada = true;
        bitacora.anotar(format!("Antes de pasar, dejo que {quien} termine."));
    }
    false
}

/// La mano en la puerta: a dónde se va cuando se abra.
#[derive(Debug, Clone, Copy)]
struct Pasa {
    falta: f32,
    hoja: usize,
    llega: (f32, f32),
    /// El paso que da hacia la casa, en la pantalla; nada, si se sale.
    adentro: Vec2,
}

impl Interiores {
    /// Al lado de la cama del narrador, donde se pone de pie al levantarse.
    pub(crate) fn junto_a_su_cama(&self) -> Option<(f32, f32)> {
        let cuarto = self.cuarto(SU_CASA)?;
        let cama = cuarto.cosas.iter().find(|(id, _)| id == "cama")?;
        Some(cama.1)
    }

    /// Pone al narrador junto a su cama, sin que se vea el viaje.
    pub(crate) fn a_su_cama(&self, hojas: &mut Hojas) {
        if let Some(cama) = self.junto_a_su_cama() {
            let (ox, oy) = crate::hojas::ORIGEN_DE_INTERIORES;
            hojas.ir_ya(INTERIORES, (cama.0 - ox, cama.1 - oy));
        }
    }

    pub(crate) fn cargar() -> Interiores {
        let vecinos: Vecinos =
            ron::from_str(VECINOS_RON).expect("assets/progresion/vecinos.ron debe cargar");
        let casas = Casas::leer(CASAS_RON)
            .expect("assets/progresion/casas.ron debe cargar")
            .con_vecinos(vecinos);
        let mut cuartos: Vec<Cuarto> =
            ron::from_str(CUARTOS_RON).expect("assets/mapas/interiores/cuartos.ron debe cargar");
        let (ox, oy) = crate::hojas::ORIGEN_DE_INTERIORES;
        let mover = |p: &mut (f32, f32)| {
            p.0 += ox;
            p.1 += oy;
        };
        for c in &mut cuartos {
            for r in [&mut c.suelo, &mut c.dibujo] {
                *r = (r.0 + ox, r.1 + oy, r.2 + ox, r.3 + oy);
            }
            for m in &mut c.muebles {
                *m = (m.0 + ox, m.1 + oy, m.2 + ox, m.3 + oy, m.4 + oy);
            }
            mover(&mut c.llegada);
            mover(&mut c.salida);
            c.sitios.iter_mut().for_each(|(_, p)| mover(p));
            c.cosas.iter_mut().for_each(|(_, p)| mover(p));
            c.anexo.iter_mut().for_each(|(_, p)| mover(p));
        }
        Interiores {
            casas,
            cuartos,
            empuje: 0.0,
            // Al empezar se puede estar ya a la puerta de casa: no se entra
            // hasta haberse apartado de ella una vez.
            recien_salido: true,
            salio_por_la_puerta: false,
            de_salida: None,
            espera_anotada: false,
            pasa: None,
            puerta: None,
        }
    }

    pub(crate) fn cuarto(&self, casa: &str) -> Option<&Cuarto> {
        self.cuartos.iter().find(|c| c.casa == casa)
    }

    /// La cosa de una casa que se tiene delante, y dónde está.
    pub(crate) fn cosa_cerca(&self, px: (f32, f32)) -> Option<(&str, (f32, f32))> {
        self.cuarto_en(px)?.cosa_cerca(px)
    }

    /// El papel que enseña la cámara bajo techo: el centro del cuarto y lo
    /// que mide.
    pub(crate) fn encuadre_del_cuarto(&self, px: (f32, f32)) -> Option<((f32, f32), Vec2)> {
        let (x0, y0, x1, y1) = self.cuarto_en(px)?.dibujo;
        Some((
            ((x0 + x1) / 2.0, (y0 + y1) / 2.0),
            Vec2::new(x1 - x0, y1 - y0),
        ))
    }

    /// El cuarto en el que cae un punto de la hoja de interiores.
    pub(crate) fn cuarto_en(&self, px: (f32, f32)) -> Option<&Cuarto> {
        self.cuartos.iter().find(|c| c.tiene(px))
    }
}

/// Lo que se adentra al abrir, sin pasar del umbral. Sale negativo si ya lo
/// ha pasado: eso es lo que hay que devolverlo.
fn paso_adentro(hacia: Vec2, desde: Vec2) -> f32 {
    (DEL_ESCALON_AL_UMBRAL - SIN_PASAR_DEL_UMBRAL - desde.dot(hacia)).min(PASO_ADENTRO)
}

/// Si quien está dentro, en `aqui`, ha llegado al escalón de `salida`. El
/// vano es más ancho que el escalón: quien baja arrimado a un lado también
/// sale, en vez de quedarse contra el umbral.
fn en_el_escalon(salida: (f32, f32), aqui: (f32, f32)) -> bool {
    let (dx, dy) = (aqui.0 - salida.0, aqui.1 - salida.1);
    dx.hypot(dy) <= EN_EL_ESCALON || (dy >= 0.0 && dx.abs() <= ANCHO_DE_LA_PUERTA)
}

/// Cuánto se ha pasado del escalón quien tiene que esperar ante la puerta.
/// Junto a la casa, pero no delante de la hoja, no se le toca.
fn de_mas(hacia: Vec2, desde: Vec2) -> f32 {
    if desde.perp_dot(hacia).abs() > ANCHO_DE_LA_PUERTA / 2.0 {
        return 0.0;
    }
    (desde.dot(hacia) - PASO_DE_ESPERA).max(0.0)
}

/// Si quien sale andando con `rumbo` por una puerta que da hacia `angulo`
/// se metería otra vez con la misma tecla. De dentro se sale siempre hacia
/// abajo, y hay casas con la puerta al norte.
fn lo_vuelve_a_meter(angulo: f32, rumbo: Vec2) -> bool {
    rumbo.dot(-Vec2::from_angle(angulo)) > 0.25
}

/// Lo que hace quien anda con `rumbo` estando en `desde` (visto desde el
/// escalón) ante una puerta por la que se entra `hacia`: si la empuja y si
/// pisa el felpudo yendo a ella. Todo en px del mapa, con la y hacia abajo.
fn ante_la_puerta(hacia: Vec2, desde: Vec2, rumbo: Vec2) -> (bool, bool) {
    // Empujar es andar contra la hoja de la puerta, no contra la pared de
    // al lado: quien pasa junto a la casa sigue de largo.
    let al_lado = desde.perp_dot(hacia).abs();
    let enfrente = al_lado <= ANCHO_DE_LA_PUERTA / 2.0;
    let empuja = enfrente && rumbo.dot(hacia) > 0.6;
    // Pasar por encima del felpudo de largo no es entrar: hay que pisarlo
    // yendo hacia la casa.
    let encima = desde.length() <= SOBRE_EL_FELPUDO
        || (al_lado <= FELPUDO.x / 2.0 && desde.dot(hacia) >= -FELPUDO.y / 2.0);
    let pisa = encima && rumbo.dot(hacia) > 0.25;
    (empuja, pisa)
}

/// Si entre `aqui` y el escalón de una puerta hay algo que no se pisa. Hay
/// casas al borde de un ribazo: desde abajo se ven, pero no se entra. Rozar
/// una esquina no cuenta.
fn hay_un_desnivel(valle: &Mapa, aqui: (f32, f32), escalon: (f32, f32)) -> bool {
    let (dx, dy) = (escalon.0 - aqui.0, escalon.1 - aqui.1);
    let lejos = dx.hypot(dy);
    let cortado = (1..=lejos as u32)
        .map(|k| k as f32 / lejos)
        .filter(|t| !valle.caminable(aqui.0 + dx * t, aqui.1 + dy * t))
        .count();
    valle.caminable(escalon.0, escalon.1) && cortado >= 6
}

/// Dónde queda quien sale por una puerta: un paso por delante, o menos si
/// justo ahí se acaba el terreno.
fn ante_su_puerta(valle: &Mapa, puerta: &yssa_core::mapa::Puerta) -> (f32, f32) {
    let a = |d: f32| {
        (
            puerta.x + d * puerta.angulo.cos(),
            puerta.y + d * puerta.angulo.sin(),
        )
    };
    if !valle.caminable(puerta.x, puerta.y) {
        return a(PASO_AL_SALIR);
    }
    let pasos = (1..=PASO_AL_SALIR as u32).map(|d| d as f32);
    let hasta = pasos
        .take_while(|d| {
            let (x, y) = a(*d);
            valle.caminable(x, y)
        })
        .last();
    a(hasta.unwrap_or(0.0))
}

/// La puerta con cuarto más cercana de las que quedan a mano desde `aqui`: su cuarto, el nombre
/// de la casa, hacia dónde se entra y dónde se está visto desde el escalón.
pub(crate) fn puerta_a_mano<'a>(
    interiores: &'a Interiores,
    valle: &Mapa,
    aqui: (f32, f32),
) -> Option<(&'a Cuarto, &'a str, Vec2, Vec2)> {
    let lejos = |p: &yssa_core::mapa::Puerta| (p.x - aqui.0).hypot(p.y - aqui.1);
    let p = valle
        .datos
        .puertas
        .iter()
        .filter(|p| lejos(p) <= JUNTO_A_LA_PUERTA && interiores.cuarto(&p.zona).is_some())
        .filter(|p| !hay_un_desnivel(valle, aqui, (p.x, p.y)))
        .min_by(|a, b| lejos(a).total_cmp(&lejos(b)))?;
    let cuarto = interiores.cuarto(&p.zona)?;
    let casa = interiores.casas.casa(&p.zona)?;
    let hacia = Vec2::new(p.umbral.0 - p.x, p.umbral.1 - p.y).normalize_or_zero();
    let desde = Vec2::new(aqui.0 - p.x, aqui.1 - p.y);
    Some((cuarto, casa.nombre.as_str(), hacia, desde))
}

/// Lo que el felpudo mide en el suelo, en px del mapa.
const FELPUDO: Vec2 = Vec2::new(30.0, 18.0);

/// Un felpudo a la puerta de cada casa en la que se entra: así se sabe
/// cuáles son sin tener que ir probando.
fn tender_felpudos(
    mut commands: Commands,
    assets: Res<AssetServer>,
    interiores: Res<Interiores>,
    hojas: Option<Res<Hojas>>,
    mut rejillas: ResMut<Assets<TextureAtlasLayout>>,
    mut hecho: Local<bool>,
) {
    let Some(hojas) = hojas.filter(|_| !*hecho) else {
        return;
    };
    *hecho = true;
    let valle = &hojas.mapas()[crate::hojas::VALLE];
    for p in &valle.datos.puertas {
        if interiores.cuarto(&p.zona).is_none() {
            continue;
        }
        let donde = crate::valle::a_mundo(valle, (p.x, p.y));
        commands.spawn((
            Sprite {
                image: assets.load("arte/valle/piezas/felpudo.png"),
                custom_size: Some(FELPUDO),
                color: Color::WHITE.with_alpha(FELPUDO_DE_LEJOS),
                ..default()
            },
            Transform::from_xyz(donde.x, donde.y, 1.55),
            Felpudo,
            crate::relieve::SeTine,
        ));
    }
    // La hoja que se abre y la luz que sale: una para todas, que va a la
    // puerta por la que se pasa.
    let rejilla = rejillas.add(TextureAtlasLayout::from_grid(
        CUADRO_DE_PUERTA.as_uvec2(),
        CUADROS_DE_PUERTA as u32,
        2,
        None,
        None,
    ));
    commands.spawn((
        Sprite::from_atlas_image(
            assets.load("arte/valle/piezas/puerta.png"),
            TextureAtlas {
                layout: rejilla,
                index: 0,
            },
        ),
        bevy::sprite::Anchor::BOTTOM_CENTER,
        Transform::from_scale(Vec3::splat(ESCALA_DE_PUERTA)),
        Visibility::Hidden,
        crate::relieve::SeTine,
        crate::tercera::DePie,
        PuertaQueSeAbre,
    ));
    commands.spawn((
        Sprite {
            image: assets.load("arte/valle/piezas/luz_de_puerta.png"),
            custom_size: Some(Vec2::new(64.0, 46.0)),
            ..default()
        },
        Transform::default(),
        Visibility::Hidden,
        LuzDeLaPuerta,
    ));
}

#[derive(Component)]
struct Felpudo;

#[derive(Component)]
struct PuertaQueSeAbre;

#[derive(Component)]
struct LuzDeLaPuerta;

/// Cuánto se ve un felpudo a esa distancia del narrador.
fn se_nota(lejos: f32) -> f32 {
    let (desde, hasta) = SE_NOTA_DESDE;
    let cerca = ((desde - lejos) / (desde - hasta)).clamp(0.0, 1.0);
    FELPUDO_DE_LEJOS + (FELPUDO_DE_CERCA - FELPUDO_DE_LEJOS) * cerca
}

fn asomar_felpudos(
    narrador: Query<&Transform, With<Narrador>>,
    mut felpudos: Query<(&Transform, &mut Sprite), With<Felpudo>>,
) {
    let Ok(n) = narrador.single() else {
        return;
    };
    let aqui = n.translation.truncate();
    for (t, mut dibujo) in &mut felpudos {
        let alfa = se_nota(t.translation.truncate().distance(aqui));
        if (dibujo.color.alpha() - alfa).abs() > 0.004 {
            dibujo.color.set_alpha(alfa);
        }
    }
}

/// Abre la hoja mientras se pasa y la cierra cuando ya se ha salido.
fn mover_la_puerta(
    time: Res<Time>,
    hojas: Option<Res<Hojas>>,
    mut interiores: ResMut<Interiores>,
    mut hoja: Query<
        (&mut Sprite, &mut Transform, &mut Visibility),
        (With<PuertaQueSeAbre>, Without<LuzDeLaPuerta>),
    >,
    mut luz: Query<
        (&mut Sprite, &mut Transform, &mut Visibility),
        (With<LuzDeLaPuerta>, Without<PuertaQueSeAbre>),
    >,
) {
    let (Some(hojas), Ok(mut hoja), Ok(mut luz)) = (hojas, hoja.single_mut(), luz.single_mut())
    else {
        return;
    };
    // Dentro de la casa la puerta de la calle se queda como está: al salir se
    // la ve cerrarse detrás.
    let en_la_calle = hojas.actual() == VALLE;
    let abre = interiores.pasa.is_some() || hojas.cambiando() || !en_la_calle;
    let paso = time.delta_secs() / GIRA_LA_HOJA_S;
    if let Some((_, cuanto)) = &mut interiores.puerta {
        *cuanto = (*cuanto + if abre { paso } else { -paso }).clamp(0.0, 1.0);
    }
    if !abre && interiores.puerta.as_ref().is_some_and(|p| p.1 == 0.0) {
        interiores.puerta = None;
    }
    let valle = &hojas.mapas()[VALLE];
    let puesta = interiores.puerta.as_ref().and_then(|(casa, cuanto)| {
        let p = valle.datos.puertas.iter().find(|p| p.zona == *casa)?;
        Some((p, *cuanto))
    });
    let Some((p, cuanto)) = puesta else {
        hoja.2.set_if_neq(Visibility::Hidden);
        luz.2.set_if_neq(Visibility::Hidden);
        return;
    };
    let fuera = (p.x - p.umbral.0, p.y - p.umbral.1);
    let de_canto = fuera.0.abs() > fuera.1.abs();
    let cuadro = (cuanto * (CUADROS_DE_PUERTA - 1) as f32).round() as usize;
    if let Some(atlas) = &mut hoja.0.texture_atlas {
        atlas.index = cuadro + if de_canto { CUADROS_DE_PUERTA } else { 0 };
    }
    hoja.0.flip_x = de_canto && fuera.0 < 0.0;
    // De canto, la hoja nace en el muro y sale hacia la calle.
    let corre = if de_canto {
        fuera.0.signum() * (GRUESO_DEL_MURO + CUADRO_DE_PUERTA.x * ESCALA_DE_PUERTA / 2.0)
    } else {
        0.0
    };
    let umbral = crate::valle::a_mundo(valle, (p.umbral.0 + corre, p.umbral.1));
    hoja.1.translation = umbral.extend(crate::relieve::z_de_pie(p.umbral.1 + 3.0));
    let escalon = crate::valle::a_mundo(
        valle,
        (p.umbral.0 + fuera.0 * 0.7, p.umbral.1 + fuera.1 * 0.7),
    );
    luz.1.translation = escalon.extend(1.56);
    luz.0.color.set_alpha(cuanto * 0.55);
    // La puerta cerrada es la que ya está pintada en la casa.
    hoja.2.set_if_neq(if cuadro == 0 {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    });
    luz.2.set_if_neq(Visibility::Inherited);
}

/// Si se puede entrar en las casas: en el Valle, andando, sin nada abierto.
fn se_anda_por_el_valle(
    vista: &Vista,
    perfil: &crate::grieta::Perfil,
    paneles: &Paneles,
    hojas: &Hojas,
    partida: &Partida,
) -> bool {
    // Que alguien esté hablando no cierra las puertas: se entra y se sale
    // igual, y lo que se dice se sigue leyendo al otro lado.
    *vista == Vista::Valle
        && !perfil.ocupado()
        && !paneles.a_pantalla_limpia()
        && !hojas.cambiando()
        && !crate::hojas::encerrado(partida)
        && !partida.terminada()
}

/// Andando contra la puerta de una casa, se entra; pisando el escalón de
/// dentro, se sale por donde se entró.
fn cruzar_la_puerta(
    time: Res<Time>,
    (vista, perfil, paneles): (Res<Vista>, Res<crate::grieta::Perfil>, Res<Paneles>),
    juego: Res<Juego>,
    mapa: Res<MapaDelValle>,
    mut hojas: ResMut<Hojas>,
    mut interiores: ResMut<Interiores>,
    (mut ademan, mut bitacora, mut dialogo): (
        ResMut<crate::ademanes::Ademan>,
        ResMut<Bitacora>,
        ResMut<Dialogo>,
    ),
    (reposos, movimiento): (
        Res<crate::reposo::Reposos>,
        Res<crate::interfaz::Movimiento>,
    ),
    mut narrador: Query<(&mut Transform, &mut Figura), With<Narrador>>,
) {
    // Con la mano en la puerta: cuando se abre, se pasa.
    if let Some(mut pasa) = interiores.pasa.take() {
        let antes = pasa.falta.min(PASO_ADENTRO_S);
        pasa.falta -= time.delta_secs();
        if pasa.falta > 0.0 {
            // Al ceder la hoja, un paso hacia dentro.
            if pasa.falta <= PASO_ADENTRO_S
                && let Ok((mut n, _)) = narrador.single_mut()
            {
                let paso = pasa.adentro * ((antes - pasa.falta) / PASO_ADENTRO_S);
                n.translation.x += paso.x;
                n.translation.y += paso.y;
            }
            interiores.pasa = Some(pasa);
        } else {
            ademan.soltar();
            hojas.ir(pasa.hoja, pasa.llega);
        }
        return;
    }
    let sin_gesto = movimiento.reducido || reposos.parado();
    if !se_anda_por_el_valle(&vista, &perfil, &paneles, &hojas, &juego.partida) {
        interiores.empuje = 0.0;
        return;
    }
    let Ok((mut n, mut figura)) = narrador.single_mut() else {
        return;
    };
    let aqui = a_px(&mapa.0, n.translation.truncate());
    // Contra la hoja no se avanza, pero se empuja.
    let anda = figura.quiere_andar();
    // Quien sale sin soltar el paso no se mete en la casa de enfrente.
    if let Some(sale) = interiores.de_salida.take() {
        interiores.de_salida = sale.sigue(anda, figura.rumbo());
        if interiores.de_salida.is_none() {
            // Soltó la tecla o se dio la vuelta: si va a la puerta, quiere entrar.
            interiores.recien_salido = false;
        }
    }
    let mut abrir = None;
    // En el regreso son casas de otros: el narrador no entra.
    if hojas.actual() == VALLE && !crate::regreso::es(&juego.partida) {
        let entra = puerta_a_mano(&interiores, &mapa.0, aqui).map(|(cuarto, _, hacia, desde)| {
            // En la pantalla la y sube; en el mapa, baja.
            let rumbo = Vec2::new(figura.rumbo().x, -figura.rumbo().y);
            let (empuja, pisa) = ante_la_puerta(hacia, desde, rumbo);
            let va_a_ella = anda && rumbo.dot(hacia) > 0.25;
            let puerta = (cuarto.casa.clone(), cuarto.llegada, hacia, desde);
            (puerta, anda && empuja, anda && pisa, va_a_ella)
        });
        // Mientras alguien le habla, espera ante la hoja, sin colarse por ella.
        if dialogo.a_medias_con().is_some()
            && let Some(((_, _, hacia, desde), ..)) = &entra
        {
            let atras = Vec2::new(hacia.x, -hacia.y) * de_mas(*hacia, *desde);
            n.translation -= atras.extend(0.0);
        }
        let (ox, oy) = crate::hojas::ORIGEN_DE_INTERIORES;
        match entra {
            // Recién salido no se vuelve a entrar hasta apartarse de la puerta.
            None => {
                interiores.recien_salido = false;
                interiores.de_salida = None;
                interiores.empuje = 0.0;
            }
            Some(_) if interiores.de_salida.is_some() => interiores.empuje = 0.0,
            // Quien acaba de salir y suelta el paso, o tuerce, ya puede
            // volver a entrar sin tener que alejarse.
            Some((_, _, _, va_a_ella)) if interiores.recien_salido => {
                interiores.empuje = 0.0;
                if interiores.salio_por_la_puerta && !va_a_ella {
                    interiores.recien_salido = false;
                }
            }
            // Pisar el felpudo yendo hacia la puerta es entrar.
            Some((puerta, _, true, _)) => {
                interiores.empuje = 0.0;
                abrir = Some(puerta);
            }
            // Y andar contra la puerta, también.
            Some((puerta, true, _, _)) => {
                interiores.empuje += time.delta_secs();
                if interiores.empuje >= EMPUJE_S {
                    interiores.empuje = 0.0;
                    abrir = Some(puerta);
                }
            }
            _ => interiores.empuje = 0.0,
        }
        if abrir.is_some() && !se_puede_cruzar(&dialogo, &mut interiores, &mut bitacora) {
            return;
        }
        if let Some((casa, llegada, hacia, desde)) = abrir {
            dialogo.queda_atras();
            let llega = (llegada.0 - ox, llegada.1 - oy);
            if sin_gesto {
                hojas.ir(INTERIORES, llega);
                return;
            }
            let rumbo = Vec2::new(hacia.x, -hacia.y);
            figura.mirar_hacia(rumbo);
            let paso = paso_adentro(hacia, desde);
            let adentro = rumbo * paso.max(0.0);
            // Con pocos cuadros por segundo, de una zancada ya está dentro
            // del muro: se le deja ante la hoja.
            n.translation += (rumbo * paso.min(0.0)).extend(0.0);
            ademan.abrir_la_puerta(&reposos);
            bitacora.suena_la_puerta();
            interiores.puerta = Some((casa, 0.0));
            interiores.pasa = Some(Pasa {
                falta: ABRE_S,
                hoja: INTERIORES,
                llega,
                adentro,
            });
        }
    } else if hojas.actual() == INTERIORES
        && let Some(cuarto) = interiores.cuarto_en(aqui)
        && en_el_escalon(cuarto.salida, aqui)
    {
        let casa = cuarto.casa.clone();
        if !se_puede_cruzar(&dialogo, &mut interiores, &mut bitacora) {
            return;
        }
        dialogo.queda_atras();
        // De vuelta al Valle, un paso por delante de la puerta de la casa.
        let valle = &hojas.mapas()[VALLE];
        let fuera = valle
            .datos
            .puertas
            .iter()
            .find(|p| p.zona == casa)
            .map(|p| ante_su_puerta(valle, p))
            .unwrap_or_else(|| crate::valle::aparicion(valle, Some("casa_narrador")));
        let rumbo = Vec2::new(figura.rumbo().x, -figura.rumbo().y);
        let vuelve = valle
            .datos
            .puertas
            .iter()
            .any(|p| p.zona == casa && lo_vuelve_a_meter(p.angulo, rumbo));
        if vuelve {
            hojas.que_suelte_al_llegar();
        }
        interiores.recien_salido = true;
        interiores.salio_por_la_puerta = true;
        interiores.de_salida = Some(DeSalida {
            rumbo: figura.rumbo(),
            quieto: 0,
        });
        if sin_gesto {
            hojas.ir(VALLE, fuera);
            return;
        }
        ademan.abrir_la_puerta(&reposos);
        bitacora.suena_la_puerta();
        interiores.puerta = Some((casa, 1.0));
        interiores.pasa = Some(Pasa {
            falta: SALE_S,
            hoja: VALLE,
            llega: fuera,
            adentro: Vec2::ZERO,
        });
    }
}

/// Lo que hay en el cuarto se anota al mirarlo de cerca, una vez.
fn mirar_de_cerca(
    (vista, perfil, paneles): (Res<Vista>, Res<crate::grieta::Perfil>, Res<Paneles>),
    hojas: Res<Hojas>,
    interiores: Res<Interiores>,
    mapa: Res<MapaDelValle>,
    mut juego: ResMut<Juego>,
    mut bitacora: ResMut<Bitacora>,
    mut ademan: ResMut<crate::ademanes::Ademan>,
    narrador: Query<&Transform, With<Narrador>>,
) {
    if !hojas.bajo_techo()
        || !se_anda_por_el_valle(&vista, &perfil, &paneles, &hojas, &juego.partida)
    {
        return;
    }
    let Ok(n) = narrador.single() else {
        return;
    };
    let aqui = a_px(&mapa.0, n.translation.truncate());
    let Some(cuarto) = interiores.cuarto_en(aqui) else {
        return;
    };
    if let Some((cosa, donde)) = cuarto.cosa_cerca(aqui)
        && let Some(que) = interiores
            .casas
            .mirar(&cuarto.casa, cosa, &mut juego.partida.mundo)
    {
        bitacora.anotar(que.to_owned());
        ademan.ante(cosa, donde);
    }
}

/// La hoja del cuaderno que lleva los encargos (su puesto en `vida::HOJAS`).
pub(crate) const HOJA: usize = 4;

/// Los renglones que quedan en cada página para la lista.
const RENGLONES_PENDIENTES: usize = 13;
const RENGLONES_CUMPLIDOS: usize = 15;

/// Los apuntes que caben en una página, uno por punto; si sobran, se dice.
fn los_que_caben(apuntes: &[String], renglones: usize) -> String {
    let mut lista = String::new();
    let mut quedan = renglones;
    for e in apuntes {
        let punto = format!("\n· {e}");
        let ocupa = yssa_core::vida::renglones(punto.trim_start());
        if ocupa > quedan {
            lista += "\n· Y más…";
            break;
        }
        quedan -= ocupa;
        lista += &punto;
    }
    lista
}

/// La hoja «Encargos»: a la izquierda lo que alguien ha pedido y aún no se
/// le ha llevado; a la derecha lo ya cumplido. Tiene hoja propia porque en
/// la de «Oficio», con las manos llenas, se salía por abajo.
pub(crate) fn paginas(
    partida: &Partida,
    interiores: &Interiores,
    oficio: &yssa_core::oficio::Oficio,
) -> (String, String) {
    let materia = |m: &str| {
        oficio
            .materias
            .iter()
            .find(|x| x.id == m)
            .map_or_else(|| m.to_owned(), |x| x.nombre.clone())
    };
    let mut izquierda = format!("{}\n\nMe han pedido", crate::vida::pestanas(HOJA));
    let mundo = &partida.mundo;
    let pendientes: Vec<String> = crate::promesas::pendientes(partida)
        .into_iter()
        .chain(interiores.casas.historias_abiertas(mundo))
        .chain(interiores.casas.pendientes(mundo, materia))
        .collect();
    if pendientes.is_empty() {
        izquierda +=
            "\nNada por ahora. En las casas,\nquien necesita algo lo dice\nsi se le pregunta.";
    }
    izquierda += &los_que_caben(&pendientes, RENGLONES_PENDIENTES);
    let mut derecha = String::from("Ya llevé");
    let cumplidos: Vec<String> = interiores
        .casas
        .historias_cerradas(mundo)
        .into_iter()
        .chain(interiores.casas.cumplidos(mundo, materia))
        .collect();
    if cumplidos.is_empty() {
        derecha += "\nNada todavía.";
    }
    derecha += &los_que_caben(&cumplidos, RENGLONES_CUMPLIDOS);
    (izquierda, derecha)
}

/// Lo que `F` haría ahora en esta casa o en este puesto.
pub(crate) fn a_mano<'a>(
    partida: &Partida,
    interiores: &'a Interiores,
    aqui: (f32, f32),
) -> Option<Trato<'a>> {
    let cosa = interiores.cosa_cerca(aqui).map(|(cosa, _)| cosa);
    interiores
        .casas
        .a_mano(&partida.mundo, &partida.mundo.cerca, cosa)
}

/// La receta que sale ahora mismo en el banco que el narrador tiene
/// delante, dentro de una casa: con lo que lleva y con lo que sabe.
pub(crate) fn en_el_banco<'a>(
    partida: &Partida,
    interiores: &Interiores,
    oficio: &'a yssa_core::oficio::Oficio,
    vida: &yssa_core::vida::Vida,
    aqui: (f32, f32),
) -> Option<&'a yssa_core::oficio::Receta> {
    let cuarto = interiores.cuarto_en(aqui)?;
    let (cosa, _) = cuarto.cosa_cerca(aqui)?;
    let grado = |m: &yssa_core::guion::Mundo, c: &str| vida.grado(m, c);
    interiores
        .casas
        .se_hace_en(&cuarto.casa, cosa)
        .iter()
        .filter_map(|id| oficio.recetas.iter().find(|r| r.id == *id))
        .find(|r| oficio.falta_para(r, &partida.mundo, &grado).is_none())
}

/// Lo hace: quien pide o agradece lo dice con su voz, lo demás se anota, y
/// pasa un rato.
pub(crate) fn hacer(
    trato: &Trato,
    interiores: &Interiores,
    partida: &mut Partida,
    bitacora: &mut Bitacora,
    dialogo: &mut Dialogo,
) -> Vec<Suceso> {
    let hecho = interiores.casas.hacer(trato, &mut partida.mundo);
    if let Some((quien, texto)) = &hecho.dice {
        dialogo.decir(&crate::valle::nombre(quien), texto);
    }
    match (hecho.nota, hecho.luego) {
        (nota, Some(luego)) if !nota.is_empty() => bitacora.anotar_seguidas(nota, luego),
        (nota, None) if !nota.is_empty() => bitacora.anotar(nota),
        (_, Some(luego)) => bitacora.anotar(luego),
        _ => {}
    }
    partida.avanzar(MINUTOS_DE_UN_TRATO * 60.0)
}

/// La casa en la que se duerme.
const SU_CASA: &str = "casa_narrador";
/// Dónde quedan los pies de quien se acuesta y el centro de la manta,
/// contados desde el punto en que se mira la cama de cerca, en px.
const PIES_EN_LA_CAMA: (f32, f32) = (-45.0, 4.0);
const MANTA_EN_LA_CAMA: (f32, f32) = (-44.0, 0.0);
/// Lo que mide la manta sobre el mapa.
const MANTA: Vec2 = Vec2::new(52.0, 44.0);
/// La manta va por encima de quien duerme.
const Z_DE_LA_MANTA: f32 = 2.6;

/// La manta con la que se tapa el narrador mientras duerme.
#[derive(Component)]
struct Manta;

/// Dormir es acostarse: quien se echa a dormir a la puerta de casa o en
/// mitad del cuarto pasa a su cama y se tapa; al volver la luz (o al
/// cortar el sueño) se levanta por el lado de la cama.
fn acostarse(
    mut commands: Commands,
    assets: Res<AssetServer>,
    espera: Res<crate::esperar::Espera>,
    interiores: Res<Interiores>,
    mapa: Res<MapaDelValle>,
    mut hojas: ResMut<Hojas>,
    mut narrador: Query<(&mut Transform, &mut Figura), With<Narrador>>,
    mantas: Query<Entity, With<Manta>>,
    mut acostado: Local<bool>,
) {
    let Some(cama) = interiores.junto_a_su_cama() else {
        return;
    };
    let Ok((mut n, mut figura)) = narrador.single_mut() else {
        return;
    };
    if !espera.durmiendo() {
        if *acostado {
            *acostado = false;
            let pie = crate::valle::a_mundo(&mapa.0, cama);
            n.translation.x = pie.x;
            n.translation.y = pie.y;
        }
        for manta in &mantas {
            commands.entity(manta).despawn();
        }
        return;
    }
    if *acostado || hojas.cambiando() {
        return;
    }
    let aqui = a_px(&mapa.0, n.translation.truncate());
    let junto_a_la_cama = hojas.actual() == INTERIORES
        && interiores
            .cuarto_en(aqui)
            .is_some_and(|c| c.casa == SU_CASA)
        && (cama.0 - aqui.0).hypot(cama.1 - aqui.1) <= DE_CERCA * 1.5;
    if !junto_a_la_cama {
        // De la calle, o del otro lado del cuarto, a la cama, con su aguada.
        let (ox, oy) = crate::hojas::ORIGEN_DE_INTERIORES;
        hojas.ir(INTERIORES, (cama.0 - ox, cama.1 - oy));
        return;
    }
    *acostado = true;
    figura.mirar_de_frente();
    let pies = crate::valle::a_mundo(
        &mapa.0,
        (cama.0 + PIES_EN_LA_CAMA.0, cama.1 + PIES_EN_LA_CAMA.1),
    );
    n.translation.x = pies.x;
    n.translation.y = pies.y;
    let centro = crate::valle::a_mundo(
        &mapa.0,
        (cama.0 + MANTA_EN_LA_CAMA.0, cama.1 + MANTA_EN_LA_CAMA.1),
    );
    commands.spawn((
        Sprite {
            image: assets.load("arte/valle/piezas/manta.png"),
            custom_size: Some(MANTA),
            ..default()
        },
        Transform::from_xyz(centro.x, centro.y, Z_DE_LA_MANTA),
        Manta,
    ));
}

/// Lo de alrededor de un cuarto: la penumbra del resto de la casa, que es la
/// misma con la que están pintados los bordes de cada dibujo.
const FUERA_DEL_CUARTO: Color = Color::srgb_u8(52, 42, 38);
const PENUMBRA: f32 = 4000.0;

/// El cuarto que se ve ahora, con sus muebles de pie.
#[derive(Component)]
struct CuartoALaVista;

/// Los dos dibujos de un cuarto: entero, y sus muebles sueltos.
fn dibujos_de(assets: &AssetServer, casa: &str) -> [Handle<Image>; 2] {
    [
        assets.load(format!("mapas/interiores/cuartos/{casa}.png")),
        assets.load(format!("mapas/interiores/cuartos/{casa}_muebles.png")),
    ]
}

/// Pone el cuarto en el que está el narrador y quita el de antes. A la puerta
/// de una casa va trayendo el suyo, para que esté al abrir.
fn montar_el_cuarto(
    mut commands: Commands,
    assets: Res<AssetServer>,
    hojas: Option<Res<Hojas>>,
    interiores: Res<Interiores>,
    mapa: Res<MapaDelValle>,
    narrador: Query<&Transform, With<Narrador>>,
    puestos: Query<Entity, With<CuartoALaVista>>,
    mut a_la_vista: Local<Option<String>>,
    mut a_mano: Local<Option<(String, [Handle<Image>; 2])>>,
) {
    let (Some(hojas), Ok(n)) = (hojas, narrador.single()) else {
        return;
    };
    let aqui = a_px(&mapa.0, n.translation.truncate());
    let cuarto = if hojas.bajo_techo() {
        interiores.cuarto_en(aqui)
    } else {
        let puerta = (hojas.actual() == VALLE)
            .then(|| puerta_a_mano(&interiores, &mapa.0, aqui))
            .flatten();
        if let Some((c, ..)) = puerta
            && a_mano.as_ref().is_none_or(|(casa, _)| *casa != c.casa)
        {
            *a_mano = Some((c.casa.clone(), dibujos_de(&assets, &c.casa)));
        }
        None
    };
    if a_la_vista.as_deref() == cuarto.map(|c| c.casa.as_str()) {
        return;
    }
    *a_la_vista = cuarto.map(|c| c.casa.clone());
    for e in &puestos {
        commands.entity(e).despawn();
    }
    let Some(c) = cuarto else {
        return;
    };
    let [entero, muebles] = dibujos_de(&assets, &c.casa);
    let (x0, y0, x1, y1) = c.dibujo;
    let centro = crate::valle::a_mundo(&mapa.0, ((x0 + x1) / 2.0, (y0 + y1) / 2.0));
    commands.spawn((
        Sprite::from_color(FUERA_DEL_CUARTO, Vec2::splat(PENUMBRA)),
        Transform::from_translation(centro.extend(-0.5)),
        CuartoALaVista,
        DelMapa,
    ));
    commands.spawn((
        Sprite {
            image: entero,
            custom_size: Some(Vec2::new(x1 - x0, y1 - y0)),
            ..default()
        },
        Transform::from_translation(centro.extend(0.0)),
        CuartoALaVista,
        crate::relieve::SeTine,
        DelMapa,
    ));
    for &(mx0, my0, mx1, my1, base) in &c.muebles {
        // Lo que sube por encima de la pared no se ve: está fuera del dibujo.
        let my0 = my0.max(y0);
        let en_medio = crate::valle::a_mundo(&mapa.0, ((mx0 + mx1) / 2.0, (my0 + my1) / 2.0));
        commands.spawn((
            Sprite {
                image: muebles.clone(),
                rect: Some(Rect::new(mx0 - x0, my0 - y0, mx1 - x0, my1 - y0)),
                custom_size: Some(Vec2::new(mx1 - mx0, my1 - my0)),
                ..default()
            },
            Transform::from_translation(en_medio.extend(crate::relieve::z_de_pie(base))),
            CuartoALaVista,
            crate::relieve::SeTine,
            DelMapa,
        ));
    }
}

#[derive(Deserialize)]
struct MueblesDelInstituto {
    esquina: (f32, f32),
    muebles: Vec<(f32, f32, f32, f32, f32)>,
}

/// Las mesas de las salas del Instituto, de pie sobre el mapa.
fn amueblar_el_instituto(
    mut commands: Commands,
    assets: Res<AssetServer>,
    hojas: Option<Res<Hojas>>,
    mut hecho: Local<bool>,
) {
    let Some(hojas) = hojas.filter(|_| !*hecho) else {
        return;
    };
    *hecho = true;
    let instituto: MueblesDelInstituto =
        ron::from_str(MUEBLES_RON).expect("assets/mapas/valle_c0/muebles.ron debe cargar");
    let valle = &hojas.mapas()[VALLE];
    let dibujo = assets.load("arte/valle/piezas/muebles_instituto.png");
    let (ex, ey) = instituto.esquina;
    for (x0, y0, x1, y1, base) in instituto.muebles {
        let en_medio = crate::valle::a_mundo(valle, ((x0 + x1) / 2.0, (y0 + y1) / 2.0));
        commands.spawn((
            Sprite {
                image: dibujo.clone(),
                rect: Some(Rect::new(x0 - ex, y0 - ey, x1 - ex, y1 - ey)),
                ..default()
            },
            Transform::from_translation(en_medio.extend(crate::relieve::z_de_pie(base))),
            crate::valle::SeDesvanece(1.0),
            crate::relieve::SeTine,
            DelMapa,
        ));
    }
}

pub struct InterioresPlugin;

impl Plugin for InterioresPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Interiores::cargar()).add_systems(
            Update,
            (
                tender_felpudos,
                asomar_felpudos,
                amueblar_el_instituto,
                (cruzar_la_puerta, mover_la_puerta).chain(),
                montar_el_cuarto,
                mirar_de_cerca,
                acostarse,
            ),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hojas() -> Hojas {
        Hojas::nuevas(crate::valle::cargar_mapa())
    }

    #[test]
    fn al_abrir_se_acerca_sin_pasar_del_umbral() {
        let hacia = Vec2::new(0.0, -1.0);
        assert_eq!(paso_adentro(hacia, Vec2::new(0.0, 5.0)), PASO_ADENTRO);
        for y in -30..=30 {
            let desde = Vec2::new(0.0, y as f32);
            let queda = DEL_ESCALON_AL_UMBRAL - desde.dot(hacia) - paso_adentro(hacia, desde);
            assert!(queda >= SIN_PASAR_DEL_UMBRAL);
        }
    }

    #[test]
    fn cada_casa_tiene_su_cuarto_y_cada_cosa_su_sitio() {
        let i = Interiores::cargar();
        let hojas = hojas();
        let dentro = &hojas.mapas()[INTERIORES];
        for casa in &i.casas.casas {
            let cuarto = i
                .cuarto(&casa.id)
                .unwrap_or_else(|| panic!("{} no tiene cuarto", casa.id));
            // Todo lo que se mira en casas.ron está pintado en el cuarto, y al revés.
            let mut en_el_ron: Vec<&str> = casa.cosas.iter().map(|c| c.id.as_str()).collect();
            let mut pintadas: Vec<&str> = cuarto.cosas.iter().map(|(c, _)| c.as_str()).collect();
            en_el_ron.sort_unstable();
            pintadas.sort_unstable();
            assert_eq!(en_el_ron, pintadas, "{}", casa.id);
            // Dentro, la zona se llama como la casa, y todo se pisa.
            let puntos = [cuarto.llegada, cuarto.salida]
                .into_iter()
                .chain(cuarto.sitios.iter().map(|(_, p)| *p))
                .chain(cuarto.cosas.iter().map(|(_, p)| *p));
            for p in puntos {
                assert!(dentro.caminable(p.0, p.1), "{}: {p:?}", casa.id);
                assert_eq!(
                    dentro
                        .zona_en(p.0, p.1)
                        .map(|z| yssa_core::casas::casa_de(&z.id)),
                    Some(casa.id.as_str())
                );
                assert!(cuarto.tiene(p));
            }
            // Quien vive o trabaja aquí tiene dónde ponerse sin pisar a otro.
            let mut ocupados = Vec::new();
            for quien in &casa.de {
                let sitio = cuarto.sitio_de(quien, &ocupados);
                assert!(!ocupados.contains(&sitio), "{}: {quien} sin sitio", casa.id);
                ocupados.push(sitio);
            }
        }
        assert_eq!(i.cuartos.len(), i.casas.casas.len());
    }

    #[test]
    fn de_cada_cuarto_se_llega_andando_a_todo() {
        let i = Interiores::cargar();
        let hojas = hojas();
        let dentro = &hojas.mapas()[INTERIORES];
        for cuarto in &i.cuartos {
            let destinos = [cuarto.salida]
                .into_iter()
                .chain(cuarto.sitios.iter().map(|(_, p)| *p))
                .chain(cuarto.cosas.iter().map(|(_, p)| *p));
            for p in destinos {
                assert!(
                    dentro.camino(cuarto.llegada, p).is_some(),
                    "{}: no se llega a {p:?}",
                    cuarto.casa
                );
            }
        }
    }

    #[test]
    fn los_muebles_no_se_pisan_y_tienen_su_dibujo() {
        let i = Interiores::cargar();
        let hojas = hojas();
        let dentro = &hojas.mapas()[INTERIORES];
        let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        for c in &i.cuartos {
            assert!(!c.muebles.is_empty(), "{} está vacía", c.casa);
            for &(x0, y0, x1, y1, base) in &c.muebles {
                assert!(x0 < x1 && y0 < y1);
                // Donde el mueble toca el suelo no hay paso.
                let pie = ((x0 + x1) / 2.0, (y1 - 4.0).min(c.suelo.3));
                if y1 >= base && pie.1 > c.suelo.1 {
                    assert!(!dentro.caminable(pie.0, pie.1), "{}: {pie:?}", c.casa);
                }
            }
            let (x0, y0, x1, y1) = c.dibujo;
            for que in ["", "_muebles"] {
                let ruta = assets.join(format!("mapas/interiores/cuartos/{}{que}.png", c.casa));
                let bytes = std::fs::read(&ruta).unwrap_or_else(|_| panic!("falta {ruta:?}"));
                let lado = |i: usize| u32::from_be_bytes(bytes[i..i + 4].try_into().unwrap());
                assert_eq!((lado(16) as f32, lado(20) as f32), (x1 - x0, y1 - y0));
            }
        }
    }

    #[test]
    fn las_mesas_del_instituto_no_se_pisan() {
        let valle = crate::valle::cargar_mapa();
        let instituto: MueblesDelInstituto = ron::from_str(MUEBLES_RON).unwrap();
        assert!(!instituto.muebles.is_empty());
        for (x0, _, x1, _, base) in instituto.muebles {
            assert!(!valle.caminable((x0 + x1) / 2.0, base - 5.0));
        }
        // Y a cada sala se sigue llegando desde la calle.
        let puerta = valle.puerta_de("instituto_pasillo").unwrap();
        for sala in [
            "laboratorio_biologia",
            "direccion",
            "escuela_tecnica",
            "laboratorio",
        ] {
            let zona = valle.datos.zonas.iter().find(|z| z.id == sala).unwrap();
            let centro = zona.forma.centro().unwrap();
            let sitio = valle.caminable_cerca(centro.0, centro.1);
            assert!(
                valle.camino((puerta.x, puerta.y), sitio).is_some(),
                "{sala}"
            );
        }
        // Delante del banco de medir se puede estar.
        assert!(valle.caminable(718.0, 1868.0));
    }

    #[test]
    fn un_cuarto_no_se_confunde_con_otro() {
        let i = Interiores::cargar();
        for a in &i.cuartos {
            for b in &i.cuartos {
                if a.casa != b.casa {
                    assert!(!b.tiene(a.llegada) && !b.tiene(a.salida));
                }
            }
            assert_eq!(i.cuarto_en(a.llegada).map(|c| &c.casa), Some(&a.casa));
        }
    }

    #[test]
    fn a_la_puerta_de_una_casa_del_valle_se_puede_entrar() {
        let i = Interiores::cargar();
        let valle = crate::valle::cargar_mapa();
        for casa in &i.casas.casas {
            let p = valle
                .datos
                .puertas
                .iter()
                .find(|p| p.zona == casa.id)
                .unwrap();
            // Delante de la puerta se pisa, y desde ahí se ofrece entrar.
            assert!(
                valle.caminable(p.x, p.y),
                "{}: no se pisa su puerta",
                casa.id
            );
            let (cuarto, nombre, hacia, _) = puerta_a_mano(&i, &valle, (p.x, p.y)).unwrap();
            assert_eq!(cuarto.casa, casa.id);
            assert_eq!(nombre, casa.nombre);
            assert!(hacia.length() > 0.9);
        }
        // Lejos de toda puerta, nada.
        assert!(puerta_a_mano(&i, &valle, (3000.0, 2300.0)).is_none());
    }

    #[test]
    fn se_entra_de_frente_y_no_al_pasar_junto_a_la_casa() {
        // La puerta del comedor: se entra hacia el norte.
        let norte = Vec2::new(0.0, -1.0);
        // De frente, a un paso del escalón y andando hacia la casa: se pisa.
        assert_eq!(
            ante_la_puerta(norte, Vec2::new(3.0, 8.0), norte),
            (true, true)
        );
        // Empujando la hoja desde más atrás: se empuja, aún no se pisa.
        assert_eq!(
            ante_la_puerta(norte, Vec2::new(-6.0, 30.0), norte),
            (true, false)
        );
        // Subiendo junto a la casa, a un lado de la puerta: ni lo uno ni lo otro.
        assert_eq!(
            ante_la_puerta(norte, Vec2::new(36.0, 10.0), norte),
            (false, false)
        );
        // Cruzando el felpudo de lado o saliendo: tampoco.
        assert_eq!(
            ante_la_puerta(norte, Vec2::new(2.0, 4.0), Vec2::X),
            (false, false)
        );
        assert_eq!(
            ante_la_puerta(norte, Vec2::new(2.0, 4.0), -norte),
            (false, false)
        );
    }

    #[test]
    fn quien_sale_sin_soltar_no_abre_la_puerta_de_enfrente() {
        let abajo = Vec2::NEG_Y;
        let sale = DeSalida {
            rumbo: abajo,
            quieto: 0,
        };
        // Un cuadro suelto sin andar, al llegar, no cuenta como soltar.
        let sigue = sale.sigue(false, abajo).and_then(|s| s.sigue(true, abajo));
        assert_eq!(sigue, Some(sale));
        assert_eq!(sale.sigue(true, Vec2::X), None, "torcer sí");
        let mut parado = Some(sale);
        for _ in 0..4 {
            parado = parado.and_then(|s| s.sigue(false, abajo));
        }
        assert_eq!(parado, None, "soltar también");
    }

    /// El Valle con lo justo para andar y cruzar puertas, a sesenta cuadros
    /// por segundo y sin el gesto de abrir.
    struct Paseo(App);

    /// La tecla que lleva a una puerta que mira hacia `(dx, dy)`.
    fn hacia_la_puerta(dx: f32, dy: f32) -> KeyCode {
        match (dx.abs() > dy.abs(), dx > 0.0, dy > 0.0) {
            (true, true, _) => KeyCode::KeyA,
            (true, false, _) => KeyCode::KeyD,
            (false, _, true) => KeyCode::KeyW,
            (false, _, false) => KeyCode::KeyS,
        }
    }

    impl Paseo {
        fn nuevo() -> Paseo {
            use bevy::time::TimeUpdateStrategy::ManualDuration;
            let mapa = crate::valle::cargar_mapa();
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
                .insert_resource(ManualDuration(std::time::Duration::from_micros(16_667)))
                .insert_resource(Vista::Valle)
                .insert_resource(crate::grieta::Perfil::nuevo())
                .insert_resource(crate::valle::juego_de_circulo(0))
                .insert_resource(Hojas::nuevas(mapa.clone()))
                .insert_resource(MapaDelValle(mapa))
                .insert_resource(Interiores::cargar())
                .insert_resource(crate::interfaz::Movimiento { reducido: true })
                .init_resource::<ButtonInput<KeyCode>>()
                .init_resource::<Paneles>()
                .init_resource::<Bitacora>()
                .init_resource::<Dialogo>()
                .init_resource::<crate::tercera::Tercera>()
                .init_resource::<crate::ademanes::Ademan>()
                .init_resource::<crate::vecindario::Cuerpos>()
                .init_resource::<crate::reposo::Reposos>()
                .add_systems(
                    Update,
                    (
                        crate::valle::caminar,
                        cruzar_la_puerta,
                        crate::hojas::cambiar_de_hoja,
                    )
                        .chain(),
                );
            app.world_mut()
                .spawn((Narrador, Transform::default(), Figura::default()));
            Paseo(app)
        }

        fn poner(&mut self, px: (f32, f32)) {
            let en = crate::valle::a_mundo(&self.0.world().resource::<MapaDelValle>().0, px);
            let mut n = self
                .0
                .world_mut()
                .query_filtered::<&mut Transform, With<Narrador>>();
            n.single_mut(self.0.world_mut()).unwrap().translation = en.extend(0.0);
        }

        fn aqui(&mut self) -> (f32, f32) {
            let mut n = self
                .0
                .world_mut()
                .query_filtered::<&Transform, With<Narrador>>();
            let en = n.single(self.0.world()).unwrap().translation.truncate();
            a_px(&self.0.world().resource::<MapaDelValle>().0, en)
        }

        fn pulsar(&mut self, teclas: &[KeyCode], segundos: f32) {
            for t in teclas {
                self.0
                    .world_mut()
                    .resource_mut::<ButtonInput<KeyCode>>()
                    .press(*t);
            }
            for _ in 0..(segundos * 60.0) as u32 {
                self.0.update();
            }
        }

        fn soltar(&mut self) {
            self.0
                .world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .release_all();
            self.pulsar(&[], 0.5);
        }

        fn callar(&mut self) {
            self.0.world_mut().resource_mut::<Dialogo>().callar();
        }

        /// La casa en la que se está, si se está en una.
        fn casa(&mut self) -> Option<String> {
            let aqui = self.aqui();
            let mundo = self.0.world();
            if !mundo.resource::<Hojas>().bajo_techo() {
                return None;
            }
            let cuarto = mundo.resource::<Interiores>().cuarto_en(aqui)?;
            Some(cuarto.casa.clone())
        }
    }

    #[test]
    fn en_cada_casa_se_entra_y_se_sale_sin_acabar_en_otra() {
        let valle = crate::valle::cargar_mapa();
        let mut p = Paseo::nuevo();
        // Al empezar hay que apartarse una vez de cualquier puerta.
        p.poner((1040.0, 1500.0));
        p.pulsar(&[], 0.1);
        let (mut casas, mut al_borde) = (0, 0);
        for puerta in &valle.datos.puertas {
            if p.0
                .world()
                .resource::<Interiores>()
                .cuarto(&puerta.zona)
                .is_none()
            {
                continue;
            }
            casas += 1;
            let (dx, dy) = (puerta.angulo.cos(), puerta.angulo.sin());
            // Al borde del ribazo no hay veinte pasos: se llega desde el lado.
            let de_frente = (puerta.x + 20.0 * dx, puerta.y + 20.0 * dy);
            p.poner(
                if hay_un_desnivel(&valle, de_frente, (puerta.x, puerta.y)) {
                    al_borde += 1;
                    (puerta.x, puerta.y)
                } else {
                    de_frente
                },
            );
            let entra = hacia_la_puerta(dx, dy);
            let mut dentro = None;
            for _ in 0..30 {
                p.pulsar(&[entra], 0.1);
                p.callar();
                dentro = p.casa();
                if dentro.is_some() {
                    break;
                }
            }
            assert_eq!(dentro.as_ref(), Some(&puerta.zona), "al entrar");
            p.soltar();
            // Y fuera, con la tecla apretada mucho más de la cuenta.
            for _ in 0..60 {
                p.pulsar(&[KeyCode::KeyS], 0.1);
                p.callar();
                if p.casa().is_none() {
                    break;
                }
            }
            for _ in 0..10 {
                p.pulsar(&[KeyCode::KeyS], 0.1);
                p.callar();
            }
            assert_eq!(p.casa(), None, "al salir de {}", puerta.zona);
            p.soltar();
        }
        assert!(casas > 60, "{casas}");
        assert_eq!(al_borde, 4);
    }

    #[test]
    fn empujando_desde_un_lado_del_escalon_tambien_se_abre() {
        let valle = crate::valle::cargar_mapa();
        let interiores = Interiores::cargar();
        let mut p = Paseo::nuevo();
        let mut probadas = 0;
        for puerta in &valle.datos.puertas {
            let (dx, dy) = (puerta.angulo.cos(), puerta.angulo.sin());
            for lado in [-17.0_f32, -14.0, 14.0, 17.0] {
                let aqui = (puerta.x - lado * dy, puerta.y + lado * dx);
                // Junto a la casa hay sitios que no se pisan o que son de otra.
                let suya = puerta_a_mano(&interiores, &valle, aqui)
                    .is_some_and(|(cuarto, ..)| cuarto.casa == puerta.zona);
                if !suya || !valle.caminable(aqui.0, aqui.1) {
                    continue;
                }
                // Fuera del felpudo solo se abre si la pared no deja seguir.
                if lado.abs() > 15.0 && valle.caminable(aqui.0 - 10.0 * dx, aqui.1 - 10.0 * dy) {
                    continue;
                }
                p.poner((1040.0, 1500.0));
                p.pulsar(&[], 0.1);
                p.callar();
                p.poner(aqui);
                for _ in 0..10 {
                    p.pulsar(&[hacia_la_puerta(dx, dy)], 0.1);
                    p.callar();
                    if p.casa().is_some() {
                        break;
                    }
                }
                // Desde fuera del felpudo cabe resbalar por la esquina y seguir
                // de largo, pero no quedarse ahí empujando.
                let ahora = p.aqui();
                let sigue_de_largo = lado.abs() > 15.0
                    && p.casa().is_none()
                    && (ahora.0 - aqui.0).hypot(ahora.1 - aqui.1) > 30.0;
                assert!(
                    sigue_de_largo || p.casa().as_ref() == Some(&puerta.zona),
                    "{} desde {aqui:?}",
                    puerta.zona
                );
                probadas += 1;
                // De vuelta a la calle, sin pasar por la puerta.
                p.soltar();
                p.0.world_mut()
                    .resource_mut::<Hojas>()
                    .ir(VALLE, (1040.0, 1500.0));
                p.soltar();
                assert_eq!(p.casa(), None);
            }
        }
        assert!(probadas > 80, "{probadas}");
    }

    #[test]
    fn tras_salir_se_suelta_la_tecla_y_se_puede_volver_a_entrar() {
        let mut p = Paseo::nuevo();
        p.poner((1040.0, 1500.0));
        p.pulsar(&[], 0.1);
        p.poner((2526.0, 2191.0));
        p.pulsar(&[KeyCode::KeyW], 0.5);
        p.callar();
        assert_eq!(p.casa().as_deref(), Some("caseta_bomba_vieja"));
        p.soltar();
        // Fuera no hay sitio para alejarse: el ribazo está a un paso.
        p.pulsar(&[KeyCode::KeyS], 4.0);
        p.callar();
        assert_eq!(p.casa(), None);
        p.soltar();
        p.pulsar(&[KeyCode::KeyW], 1.0);
        assert_eq!(p.casa().as_deref(), Some("caseta_bomba_vieja"));
        // Y dándose la vuelta de golpe, sin pararse, también.
        p.soltar();
        p.pulsar(&[KeyCode::KeyS], 3.0);
        p.callar();
        assert_eq!(p.casa(), None);
        p.0.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .release_all();
        p.pulsar(&[KeyCode::KeyW], 1.0);
        assert_eq!(p.casa().as_deref(), Some("caseta_bomba_vieja"));
    }

    #[test]
    fn nadie_plantado_en_una_puerta_cierra_el_paso() {
        let valle = crate::valle::cargar_mapa();
        let interiores = Interiores::cargar();
        let mut p = Paseo::nuevo();
        let se_planta = |p: &mut Paseo, donde: Vec<(f32, f32)>| {
            p.0.world_mut()
                .resource_mut::<crate::vecindario::Cuerpos>()
                .de_despues = donde;
        };
        for puerta in &valle.datos.puertas {
            let Some(cuarto) = interiores.cuarto(&puerta.zona) else {
                continue;
            };
            p.poner((1040.0, 1500.0));
            p.pulsar(&[], 0.1);
            p.callar();
            // Alguien en el mismo escalón, y el narrador delante.
            let (dx, dy) = (puerta.angulo.cos(), puerta.angulo.sin());
            let escalon = (puerta.x, puerta.y);
            let delante = [30.0, 24.0, 12.0, 0.0]
                .map(|d| (puerta.x + d * dx, puerta.y + d * dy))
                .into_iter()
                .find(|a| valle.caminable(a.0, a.1) && !hay_un_desnivel(&valle, *a, escalon))
                .unwrap_or(escalon);
            se_planta(&mut p, vec![escalon]);
            p.poner(delante);
            for _ in 0..30 {
                p.pulsar(&[hacia_la_puerta(dx, dy)], 0.1);
                p.callar();
                if p.casa().is_some() {
                    break;
                }
            }
            assert_eq!(p.casa().as_ref(), Some(&puerta.zona), "al entrar");
            // Dentro, alguien entre el narrador y la salida.
            se_planta(&mut p, vec![(cuarto.salida.0, cuarto.salida.1 - 16.0)]);
            p.soltar();
            for _ in 0..40 {
                p.pulsar(&[KeyCode::KeyS], 0.1);
                p.callar();
                if p.casa().is_none() {
                    break;
                }
            }
            assert_eq!(p.casa(), None, "al salir de {}", puerta.zona);
            se_planta(&mut p, Vec::new());
            p.soltar();
        }
    }

    #[test]
    fn la_hora_del_silencio_se_pasa_dentro_junto_a_la_silla() {
        let mut p = Paseo::nuevo();
        p.poner((1040.0, 1500.0));
        p.pulsar(&[], 0.1);
        p.poner((1094.0, 2060.0));
        for _ in 0..30 {
            p.pulsar(&[KeyCode::KeyS], 0.1);
            p.callar();
            if p.casa().is_some() {
                break;
            }
        }
        assert_eq!(p.casa().as_deref(), Some("carpinteria"));
        let hizo = |p: &Paseo| {
            let mundo = &p.0.world().resource::<Juego>().partida.mundo;
            mundo.hechos.contains("hora_del_silencio")
        };
        // A la puerta, el objetivo ya no manda salir: es ahí dentro.
        let zona = |p: &Paseo| p.0.world().resource::<Juego>().partida.mundo.zona.clone();
        assert_eq!(zona(&p).as_deref(), Some("carpinteria"));
        let hojas = p.0.world().resource::<Hojas>();
        assert!(
            hojas
                .en_esta_casa(Some("carpinteria"), "carpinteria_sala")
                .is_some()
        );
        assert!(
            hojas
                .en_esta_casa(Some("carpinteria"), "archivo_tercer_sotano")
                .is_none()
        );
        p.soltar();
        for _ in 0..20 {
            p.pulsar(&[KeyCode::KeyA], 0.1);
            if zona(&p).as_deref() == Some("carpinteria_sala") {
                break;
            }
        }
        p.soltar();
        assert_eq!(zona(&p).as_deref(), Some("carpinteria_sala"));
        assert!(!hizo(&p));
        p.callar();
        p.pulsar(&[], 17.0);
        // El reloj del guion lo mira al pasar el tiempo.
        p.0.world_mut()
            .resource_mut::<Juego>()
            .partida
            .avanzar(60.0);
        assert!(hizo(&p));
    }

    #[test]
    fn quien_estaba_dentro_no_sale_tras_el_narrador() {
        use crate::vecindario::{Personaje, RutinasDelValle, cargar_rutinas, hacer_vida};
        let mut p = Paseo::nuevo();
        p.0.insert_resource(RutinasDelValle(cargar_rutinas()))
            .init_resource::<crate::relieve::Relieve>()
            .init_resource::<crate::camara::Altura>()
            .init_resource::<crate::esperar::Espera>()
            .add_systems(PostUpdate, hacer_vida);
        p.0.world_mut().spawn((
            crate::valle::CamaraValle,
            Transform::default(),
            Projection::Orthographic(OrthographicProjection::default_2d()),
        ));
        let lasse = p.0.world_mut().spawn(Personaje::de_prueba("lasse")).id();
        // Lunes, a las siete y media de la tarde: ya no está en la grieta.
        p.0.world_mut()
            .resource_mut::<Juego>()
            .partida
            .avanzar(12.5 * 3600.0);
        p.callar();
        let pisa = |p: &Paseo| p.0.world().get::<Personaje>(lasse).unwrap().donde_pisa();
        let calle = crate::valle::cargar_mapa();
        let puerta = calle.puerta_de("casa_lasse").unwrap().clone();
        let mirar = |p: &mut Paseo, px: (f32, f32)| {
            let en = crate::valle::a_mundo(&p.0.world().resource::<MapaDelValle>().0, px);
            let mut c =
                p.0.world_mut()
                    .query_filtered::<&mut Transform, With<crate::valle::CamaraValle>>();
            c.single_mut(p.0.world_mut()).unwrap().translation = en.extend(0.0);
        };
        // Antes de entrar se le ve a la puerta de su casa.
        mirar(&mut p, (puerta.x, puerta.y));
        p.poner((puerta.x, puerta.y + 40.0));
        p.pulsar(&[], 0.2);
        assert!(pisa(&p).is_some());
        // Dentro, con el narrador.
        let cuarto = |p: &Paseo| {
            let i = p.0.world().resource::<Interiores>();
            i.cuarto("casa_lasse").unwrap().llegada
        };
        let llegada = cuarto(&p);
        p.0.world_mut()
            .resource_mut::<Hojas>()
            .ir(INTERIORES, (llegada.0 - 40_000.0, llegada.1));
        p.pulsar(&[], 0.2);
        assert_eq!(p.casa().as_deref(), Some("casa_lasse"));
        assert!(pisa(&p).is_some_and(|(x, _)| x > 40_000.0));
        // Y al salir, se queda.
        p.0.world_mut()
            .resource_mut::<Hojas>()
            .ir(VALLE, (puerta.x, puerta.y + 20.0));
        for _ in 0..20 {
            p.pulsar(&[], 0.1);
            assert!(pisa(&p).is_none_or(|(x, _)| x > 40_000.0), "{:?}", pisa(&p));
        }
        assert_eq!((p.casa(), pisa(&p)), (None, None));
    }

    #[test]
    fn a_ninguna_escena_hay_que_ir_por_encima_de_un_tejado() {
        let hojas = Hojas::nuevas(crate::valle::cargar_mapa());
        let i = Interiores::cargar();
        let valle = &hojas.mapas()[VALLE];
        let dentro = &hojas.mapas()[INTERIORES];
        // Todo lo que se pisa desde la plaza sin meterse donde hay una casa
        // con cuarto, de ocho en ocho.
        let centro = |(c, f): (i32, i32)| (c as f32 * 8.0 + 4.0, f as f32 * 8.0 + 4.0);
        let en = |c: (i32, i32)| {
            let (x, y) = centro(c);
            valle.zona_en(x, y).map(|z| z.id.as_str())
        };
        let mut pisado = std::collections::HashSet::from([(130, 187)]);
        let mut por_ver = vec![(130, 187)];
        while let Some((c, f)) = por_ver.pop() {
            for a in [(c + 1, f), (c - 1, f), (c, f + 1), (c, f - 1)] {
                let (x, y) = centro(a);
                let calle = valle.caminable(x, y) && en(a).is_none_or(|z| i.cuarto(z).is_none());
                if calle && pisado.insert(a) {
                    por_ver.push(a);
                }
            }
        }
        let a_pie: std::collections::HashSet<_> = pisado.iter().filter_map(|c| en(*c)).collect();
        let mut mal = Vec::new();
        for circulo in 0..=2 {
            let p = crate::valle::juego_de_circulo(circulo).partida;
            let zonas = p.guion.escenas.iter().map(|e| &e.lugar);
            let zonas = zonas.chain(p.guion.descubrimientos.iter().map(|d| &d.zona));
            for zona in zonas {
                if i.cuarto(zona).is_some() || !valle.datos.zonas.iter().any(|z| z.id == *zona) {
                    continue;
                }
                // Dentro de una casa: a su parte se llega desde la puerta.
                let casa = yssa_core::casas::casa_de(zona);
                if casa != zona.as_str() {
                    let c = i.cuarto(casa).unwrap();
                    let sitio = c.sitio_del_anexo(zona).unwrap();
                    assert_eq!(dentro.zona_en(sitio.0, sitio.1).map(|z| &z.id), Some(zona),);
                    assert!(dentro.camino(c.llegada, sitio).is_some(), "{zona}");
                    continue;
                }
                if !a_pie.contains(zona.as_str()) && !mal.contains(zona) {
                    mal.push(zona.clone());
                }
            }
        }
        assert!(mal.is_empty(), "{mal:?}");
    }

    #[test]
    fn quien_sale_junto_al_ribazo_no_acaba_debajo() {
        let valle = crate::valle::cargar_mapa();
        for puerta in &valle.datos.puertas {
            let escalon = (puerta.x, puerta.y);
            let fuera = ante_su_puerta(&valle, puerta);
            assert!(
                !hay_un_desnivel(&valle, fuera, escalon),
                "{}: {fuera:?}",
                puerta.zona
            );
        }
        // Desde abajo, la puerta de arriba no queda a mano.
        let interiores = Interiores::cargar();
        assert!(puerta_a_mano(&interiores, &valle, (2534.0, 2209.0)).is_none());
        assert!(puerta_a_mano(&interiores, &valle, (2534.0, 2188.0)).is_some());
    }

    #[test]
    fn se_sale_tambien_arrimado_al_lado_del_vano() {
        let salida = (2992.0, 362.0);
        assert!(en_el_escalon(salida, (2992.0, 350.0)));
        assert!(en_el_escalon(salida, (2977.0, 366.0)));
        assert!(!en_el_escalon(salida, (2977.0, 350.0)));
    }

    #[test]
    fn al_lavadero_se_entra_andando_desde_la_calle() {
        for (x, y) in [(1030.0, 506.0), (1046.0, 513.0)] {
            let mut p = Paseo::nuevo();
            p.poner((1040.0, 700.0));
            p.pulsar(&[], 0.1);
            p.poner((x, y));
            p.pulsar(&[KeyCode::KeyA], 1.5);
            assert_eq!(p.casa().as_deref(), Some("casa_lavadero"), "desde {y}");
        }
    }

    #[test]
    fn con_erik_hablando_se_espera_a_la_puerta_y_luego_se_entra() {
        let mut p = Paseo::nuevo();
        p.poner((600.0, 1110.0));
        p.pulsar(&[], 0.2);
        p.callar();
        {
            let mut d = p.0.world_mut().resource_mut::<Dialogo>();
            d.decir("Erik", "Diles que...");
            d.decir("Narrador", "Tienes que hacerlo tú.");
        }
        p.pulsar(&[KeyCode::KeyW], 4.0);
        assert_eq!(p.casa(), None);
        let (_, y) = p.aqui();
        assert!((y - 1022.0).abs() < 6.0, "ante la hoja, y no en {y}");
        let notas = p.0.world().resource::<Bitacora>().notas().join("\n");
        assert!(notas.contains("dejo que Erik termine"), "{notas}");
        // Sin soltar la tecla: acaban de hablar y se abre.
        p.callar();
        p.pulsar(&[KeyCode::KeyW], 1.0);
        assert_eq!(p.casa().as_deref(), Some("comedor_viejo_camino"));
    }

    #[test]
    fn quien_espera_no_se_cuela_por_la_fachada() {
        let norte = Vec2::NEG_Y;
        assert_eq!(de_mas(norte, Vec2::new(3.0, 9.0)), 0.0, "aún no ha llegado");
        assert_eq!(de_mas(norte, Vec2::new(3.0, -24.0)), 20.0);
        assert_eq!(de_mas(norte, Vec2::new(30.0, -24.0)), 0.0, "va por un lado");
    }

    #[test]
    fn a_media_conversacion_no_se_cruza_una_puerta() {
        let mut i = Interiores::cargar();
        let (mut b, mut d) = (Bitacora::default(), Dialogo::default());
        assert!(se_puede_cruzar(&d, &mut i, &mut b));
        d.decir("Erik", "Diles que...");
        assert!(se_puede_cruzar(&d, &mut i, &mut b), "una frase suelta, sí");
        d.decir("Narrador", "Tienes que hacerlo tú.");
        assert!(!se_puede_cruzar(&d, &mut i, &mut b));
        assert!(!se_puede_cruzar(&d, &mut i, &mut b));
        assert_eq!(b.notas(), ["Antes de pasar, dejo que Erik termine."]);
        // Lo que se dice a solas no retiene a nadie.
        d.callar();
        d.decir("Narrador", "Uno.");
        d.contar_de("Aron", "Dos.");
        assert!(se_puede_cruzar(&d, &mut i, &mut b));
        // Quien se quedó al otro lado no aparece aquí.
        d.queda_atras();
        assert_eq!(d.presentes().count(), 0);
        d.decir("Ciro", "Tres.");
        assert_eq!(d.presentes().collect::<Vec<_>>(), ["ciro"]);
    }

    #[test]
    fn al_salir_por_una_puerta_al_norte_hay_que_soltar_la_tecla() {
        let valle = crate::valle::cargar_mapa();
        let angulo = |casa: &str| {
            let p = valle.datos.puertas.iter().find(|p| p.zona == casa);
            p.unwrap_or_else(|| panic!("{casa}")).angulo
        };
        let abajo = Vec2::Y;
        for casa in ["carpinteria", "casa_orla", "estacion_bombeo", "clinica_sur"] {
            assert!(lo_vuelve_a_meter(angulo(casa), abajo), "{casa}");
        }
        // Por las que dan al sur o de lado se sigue andando sin parar.
        for casa in ["comedor_viejo_camino", "casa_narrador", "casa_edda"] {
            assert!(!lo_vuelve_a_meter(angulo(casa), abajo), "{casa}");
        }
    }

    #[test]
    fn el_cuaderno_no_se_desborda_con_todo_empezado() {
        let i = Interiores::cargar();
        let oficio =
            yssa_core::oficio::Oficio::leer(include_str!("../../../assets/progresion/oficio.ron"))
                .unwrap();
        let mut p = crate::valle::juego_de_circulo(0).partida;
        for h in &i.casas.historias {
            p.mundo.claves.insert(format!("mv_{}", h.id), 1);
        }
        for e in &i.casas.encargos {
            p.mundo.claves.insert(format!("e_{}", e.id), 1);
        }
        let (izquierda, _) = paginas(&p, &i, &oficio);
        assert!(izquierda.contains("Y más…"), "{izquierda}");
        assert!(yssa_core::vida::renglones(&izquierda) <= 18, "{izquierda}");
        // Con una sola, se lee por dónde sigue.
        let mut p = crate::valle::juego_de_circulo(0).partida;
        let h = &i.casas.historias[0];
        p.mundo.claves.insert(format!("mv_{}", h.id), 1);
        let (izquierda, _) = paginas(&p, &i, &oficio);
        assert!(izquierda.contains(&h.pasos[0].pista), "{izquierda}");
    }

    #[test]
    fn los_encargos_y_los_trueques_se_hacen_donde_dicen() {
        let i = Interiores::cargar();
        let hojas = hojas();
        let nombres = hojas.mapas()[VALLE].clone();
        for e in &i.casas.encargos {
            assert!(i.cuarto(&e.casa).is_some(), "{}", e.id);
        }
        for t in &i.casas.trueques {
            assert!(
                i.cuarto(&t.casa).is_some() || nombres.datos.zonas.iter().any(|z| z.id == t.casa),
                "{}",
                t.id
            );
        }
    }
}
