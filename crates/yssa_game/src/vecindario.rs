//! La gente del Valle vive en el Valle: cada cual sigue su rutina y va a pie.
//!
//! Nadie aparece ni desaparece delante del narrador. Quien tiene que estar en
//! otra parte camina hasta allí; solo se adelanta camino mientras no se le
//! ve, y para irse de la vista entra por una puerta. El guion manda: quien
//! cita, relee o tiene la palabra deja su rutina y acude.

use bevy::prelude::*;
use yssa_core::casas::casa_de;
use yssa_core::guion;
use yssa_core::mapa::Mapa;
use yssa_core::relieve::{Volumenes, alza_en};
use yssa_core::rutina::{Paradero, Rutinas};

use crate::camara::Altura;
use crate::relieve::{FUERZA_SOMBRA, Mancha, Relieve, SOMBRA_Y, Sombra, z_de_pie};
use crate::reposo::{EnReposo, Reposos, Vista as Postura};
use crate::valle::{
    Bitacora, CERCA_PX, CamaraValle, DelMapa, Dialogo, ELENCO_CON_REPOSO, ELENCO_SOLO_DE_PERFIL,
    Juego, MapaDelValle, Narrador, Vista, a_mundo, a_px, centro_de, contar, elenco_en_escena,
};

const RUTINAS_RON: &str = include_str!("../../../assets/progresion/rutinas.ron");

/// En px del mapa por segundo: un paseo, y el paso de quien viene a hablar.
/// El narrador anda a 230.
const PASEO: f32 = 120.0;
const PRISA: f32 = 270.0;
/// Segundos que tarda alguien en cruzar una puerta.
const CRUZAR_LA_PUERTA: f32 = 0.7;
/// Lo que se queda quien habló antes de volver a lo suyo.
const TRAS_HABLAR: f32 = 3.0;
/// Lo que ocupa una figura fuera de su pie: con este margen, nadie que esté
/// «fuera de la vista» asoma por el borde.
const MARGEN_LADO: f32 = 60.0;
const MARGEN_ARRIBA: f32 = 40.0;
const MARGEN_ABAJO: f32 = 110.0;
/// Entre dos personas quietas.
const HUECO: f32 = 46.0;
/// A qué distancia de una casa se deja de recordar quién se quedó dentro:
/// más de lo que enseña la pantalla.
const SE_OLVIDA: f32 = 900.0;
/// Lo más que se arrima al narrador quien va de paso.
const NO_SE_PISAN: f32 = 22.0;
/// Lo que espera a que el narrador se aparte antes de pasar igual, en
/// segundos: nadie se queda encerrado porque él esté en la puerta.
const AGUANTA_S: f32 = 1.2;
/// Hoja de caminar de perfil: ocho cuadros; del 1 al 4, los pasos.
pub(crate) const HOJA_DE_ANDAR: UVec2 = UVec2::new(200, 300);
/// El narrador mide 229 px en su hoja de perfil y 47,5 en el mapa.
pub(crate) const ESCALA_DE_ANDAR: f32 = 47.5 / 229.0;
pub(crate) const PIES_DE_ANDAR: f32 = 281.0;
/// Px del mapa que avanza cada cuadro del paso.
pub(crate) const PX_POR_CUADRO: f32 = 15.0;
/// Lo que tiene que durar un quiebro del camino para que alguien gire:
/// los caminos van por una rejilla y tienen escalones de un paso.
const GIRA_EN_S: f32 = 0.22;

pub fn cargar_rutinas() -> Rutinas {
    Rutinas::leer(RUTINAS_RON).expect("assets/progresion/rutinas.ron debe cargar")
}

#[derive(Resource)]
pub struct RutinasDelValle(pub Rutinas);

/// Adónde tiene que ir alguien.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Meta {
    /// A estar de pie en un punto.
    Estar((f32, f32)),
    /// A entrar por la puerta que hay en un punto.
    Entrar((f32, f32)),
}

impl Meta {
    fn sitio(self) -> (f32, f32) {
        match self {
            Meta::Estar(p) | Meta::Entrar(p) => p,
        }
    }
}

/// Lo que la cámara enseña, en px del mapa.
#[derive(Debug, Clone, Copy)]
pub struct Ventana(pub Rect);

/// Hasta dónde se cuenta como visible, en px, con la cámara tumbada: más
/// allá del horizonte no hay borde que cortar.
const LEJANIA: f32 = 1500.0;

impl Ventana {
    /// El trozo de mapa que enseña la cámara. Tumbada detrás del narrador
    /// enseña mucho más por delante que por detrás.
    pub(crate) fn de_la_camara(
        camara: &Transform,
        proyeccion: &Projection,
        vista: Vec2,
        mapa: &Mapa,
    ) -> Ventana {
        let en_el_mapa = |p: Vec2| Vec2::from(a_px(mapa, p));
        let centro = camara.translation.truncate();
        let Projection::Perspective(lente) = proyeccion else {
            let escala = match proyeccion {
                Projection::Orthographic(o) => o.scale,
                _ => 1.0,
            };
            return Ventana(Rect::from_center_size(en_el_mapa(centro), vista * escala));
        };
        let alto = (lente.fov / 2.0).tan();
        let ancho = alto * vista.x / vista.y.max(1.0);
        let mut todo = Rect::from_center_size(en_el_mapa(centro), Vec2::ZERO);
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let rayo = camara.rotation * Vec3::new(x * ancho, y * alto, -1.0);
            let por_el_suelo = rayo.truncate().length().max(1e-4);
            let hasta = if rayo.z < 0.0 {
                (-camara.translation.z / rayo.z).min(LEJANIA / por_el_suelo)
            } else {
                LEJANIA / por_el_suelo
            };
            todo = todo.union_point(en_el_mapa(centro + rayo.truncate() * hasta));
        }
        Ventana(todo)
    }

    fn ve(&self, (x, y): (f32, f32)) -> bool {
        let r = self.0;
        x > r.min.x - MARGEN_LADO
            && x < r.max.x + MARGEN_LADO
            && y > r.min.y - MARGEN_ARRIBA
            && y < r.max.y + MARGEN_ABAJO
    }
}

/// Alguien que va y viene por el mapa.
#[derive(Debug, Clone, Default)]
pub struct Caminante {
    pub pos: (f32, f32),
    pub anda: bool,
    /// Hacia dónde mira mientras anda.
    pub mirada: crate::andar::Mirada,
    /// 1 a la vista; 0 dentro de una casa.
    pub presencia: f32,
    /// Lo que lleva andado, para elegir el cuadro del paso.
    pub andado: f32,
    /// Dónde está el narrador: no se le atraviesa.
    pub estorba: Option<(f32, f32)>,
    /// Lo que lleva esperando a que se aparte, en segundos.
    aguanta: f32,
    meta: Option<Meta>,
    /// Los puntos que le quedan, el próximo al final.
    camino: Vec<(f32, f32)>,
}

fn lejos(a: (f32, f32), b: (f32, f32)) -> f32 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

impl Caminante {
    /// Un instante de su vida. `ventana` es lo que se ve del mapa, si se ve.
    pub fn vivir(
        &mut self,
        mapa: &Mapa,
        meta: Meta,
        ventana: Option<Ventana>,
        rapidez: f32,
        dt: f32,
    ) {
        let ve = |p| ventana.is_some_and(|v| v.ve(p));
        let sitio = meta.sitio();
        let nueva = self.meta != Some(meta);
        // Sin testigos, o al empezar la partida, ya está donde toca.
        if self.meta.is_none() || (!ve(self.pos) && !ve(sitio)) {
            self.meta = Some(meta);
            self.pos = sitio;
            self.camino.clear();
            self.anda = false;
            self.presencia = if matches!(meta, Meta::Entrar(_)) {
                0.0
            } else {
                1.0
            };
            return;
        }
        if nueva {
            self.meta = Some(meta);
            let mut camino = mapa
                .camino(self.pos, sitio)
                .unwrap_or_else(|| vec![self.pos, sitio]);
            let asoma = !ve(self.pos);
            if asoma {
                // Viene de fuera del cuadro: lo que no se ve ya lo anduvo.
                camino = desde_donde_asoma(&camino, ve);
                self.pos = camino[0];
                self.presencia = 1.0;
            }
            camino.reverse();
            camino.pop();
            self.camino = camino;
            if asoma {
                self.anda = true;
                return;
            }
        }
        // Antes de echar a andar, sale del todo por la puerta.
        let sale = !matches!(meta, Meta::Entrar(p) if lejos(p, self.pos) < 1.0);
        if sale && self.presencia < 1.0 {
            self.anda = false;
            self.presencia = (self.presencia + dt / CRUZAR_LA_PUERTA).min(1.0);
            return;
        }
        let mut resta = rapidez * dt;
        self.anda = !self.camino.is_empty();
        if ve(self.pos) && self.sortear(mapa, resta, dt) {
            return;
        }
        while resta > 0.0
            && let Some(&p) = self.camino.last()
        {
            let d = lejos(self.pos, p);
            // En el mapa la y crece hacia abajo; en la pantalla, hacia arriba.
            self.mirada
                .girar((p.0 - self.pos.0, self.pos.1 - p.1), GIRA_EN_S, dt);
            if d <= resta {
                self.pos = p;
                self.camino.pop();
                resta -= d;
                self.andado += d;
            } else {
                let k = resta / d;
                self.pos.0 += (p.0 - self.pos.0) * k;
                self.pos.1 += (p.1 - self.pos.1) * k;
                self.andado += resta;
                resta = 0.0;
            }
        }
        if self.camino.is_empty() && matches!(meta, Meta::Entrar(_)) {
            self.presencia = (self.presencia - dt / CRUZAR_LA_PUERTA).max(0.0);
        }
    }

    /// Con el narrador en medio, le da la vuelta en vez de atravesarlo; si
    /// no hay por dónde, espera un poco a que se aparte. Dice si ya dio su paso.
    fn sortear(&mut self, mapa: &Mapa, avance: f32, dt: f32) -> bool {
        let (Some(n), Some(&p)) = (self.estorba, self.camino.last()) else {
            return false;
        };
        // El punto que el narrador pisa se salta, si no es el último.
        if lejos(p, n) < NO_SE_PISAN && self.camino.len() > 1 {
            self.camino.pop();
            return true;
        }
        let d = lejos(self.pos, p).max(1e-3);
        let paso = avance.min(d);
        let va = ((p.0 - self.pos.0) / d, (p.1 - self.pos.1) / d);
        let sigue = (self.pos.0 + va.0 * paso, self.pos.1 + va.1 * paso);
        let cerca = lejos(self.pos, n).max(1e-3);
        if lejos(sigue, n) >= NO_SE_PISAN || lejos(sigue, n) >= cerca {
            self.aguanta = 0.0;
            return false;
        }
        // El narrador está en el sitio al que iba: se queda a su lado, sin
        // darle vueltas, y lo ocupa cuando se aparte.
        let en_su_sitio = self.camino.len() == 1 && lejos(p, n) < NO_SE_PISAN;
        if en_su_sitio && matches!(self.meta, Some(Meta::Estar(_))) {
            self.anda = false;
            return true;
        }
        let hacia = ((n.0 - self.pos.0) / cerca, (n.1 - self.pos.1) / cerca);
        let lado = if hacia.0 * va.1 - hacia.1 * va.0 < 0.0 {
            -1.0
        } else {
            1.0
        };
        let q = (
            self.pos.0 + (-hacia.1 * lado - hacia.0 * 0.2) * paso,
            self.pos.1 + (hacia.0 * lado - hacia.1 * 0.2) * paso,
        );
        if !en_su_sitio && mapa.caminable(q.0, q.1) {
            self.mirada
                .girar((q.0 - self.pos.0, self.pos.1 - q.1), GIRA_EN_S, dt);
            self.andado += paso;
            self.pos = q;
            return true;
        }
        // Sin rodeo posible, o delante de su puerta: espera un momento y pasa.
        self.aguanta += dt;
        if self.aguanta < AGUANTA_S {
            self.anda = false;
            return true;
        }
        false
    }

    /// Llega por una puerta que se está viendo: aparece en ella y, al
    /// siguiente instante, sale andando hacia donde vaya.
    pub fn asomar_por(&mut self, puerta: (f32, f32)) {
        self.pos = puerta;
        self.presencia = 0.0;
        self.anda = false;
        self.camino.clear();
        self.meta = Some(Meta::Entrar(puerta));
    }

    /// ¿Se le puede hablar? Dentro de una casa, no.
    pub fn esta(&self) -> bool {
        self.presencia > 0.5
    }
}

/// El trozo final de un camino, desde el último punto que no se ve.
fn desde_donde_asoma(camino: &[(f32, f32)], ve: impl Fn((f32, f32)) -> bool) -> Vec<(f32, f32)> {
    let mut trozo = camino.to_vec();
    let mut hallado = (camino[0], 1);
    for (i, par) in camino.windows(2).enumerate() {
        let (a, b) = (par[0], par[1]);
        let pasos = (lejos(a, b) / 8.0).ceil().max(1.0) as usize;
        for k in 0..=pasos {
            let t = k as f32 / pasos as f32;
            let p = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
            if !ve(p) {
                hallado = (p, i + 1);
            }
        }
    }
    let (p, i) = hallado;
    trozo.drain(..i.min(camino.len()));
    trozo.insert(0, p);
    trozo
}

/// Qué lleva a alguien adonde va: mientras no cambie, no se mueve de sitio.
#[derive(Debug, Clone, PartialEq)]
enum Motivo {
    Rutina(String),
    Dentro(String),
    /// Dentro de su casa, con el narrador también dentro: se le ve.
    EnCasa(String),
    Guion((f32, f32)),
    Habla((f32, f32)),
}

/// Alguien del Valle, con los pies en el origen de su entidad.
#[derive(Component)]
pub struct Personaje {
    pub quien: &'static str,
    pub cuerpo: Caminante,
    motivo: Option<Motivo>,
    meta: Meta,
    /// Segundos que le quedan de compañía tras hablar.
    sobremesa: f32,
    /// La casa en la que se quedó cuando el narrador salió de ella: mientras
    /// su rutina lo tenga ahí y se esté cerca, no se le ve en la calle.
    sigue_en: Option<String>,
}

impl Personaje {
    #[cfg(test)]
    pub(crate) fn de_prueba(quien: &'static str) -> Personaje {
        Personaje {
            quien,
            cuerpo: Caminante::default(),
            motivo: None,
            meta: Meta::Estar((0.0, 0.0)),
            sobremesa: 0.0,
            sigue_en: None,
        }
    }

    /// Dónde pisa, si está en el mapa (en px del mapa).
    pub(crate) fn donde_pisa(&self) -> Option<(f32, f32)> {
        self.cuerpo.esta().then_some(self.cuerpo.pos)
    }

    /// Dónde se le encuentra en su hoja y si está a la vista: de quien se
    /// ha metido en una casa, la puerta.
    pub(crate) fn donde_para(&self) -> Option<((f32, f32), bool)> {
        self.motivo.as_ref()?;
        match (self.donde_pisa(), self.meta) {
            (Some(donde), _) => Some((donde, true)),
            (None, Meta::Entrar(puerta)) => Some((puerta, false)),
            (None, Meta::Estar(_)) => None,
        }
    }

    /// ¿Está ya, quieto y a la vista, donde su rutina lo tiene?
    pub(crate) fn en_lo_suyo(&self) -> bool {
        matches!(self.motivo, Some(Motivo::Rutina(_) | Motivo::EnCasa(_)))
            && !self.cuerpo.anda
            && self.cuerpo.presencia >= 1.0
    }
}

/// Los que ocupan sitio en el mapa, en px suyos: con ellos se choca.
#[derive(Resource, Default)]
pub(crate) struct Cuerpos {
    vecinos: Vec<(f32, f32)>,
    /// Los del Valle de después (`gente_de_despues`).
    pub(crate) de_despues: Vec<(f32, f32)>,
}

impl Cuerpos {
    pub(crate) fn todos(&self) -> impl Iterator<Item = (f32, f32)> + '_ {
        self.vecinos.iter().chain(&self.de_despues).copied()
    }
}

/// El dibujo de quien anda.
#[derive(Component)]
pub struct Andando;

/// Un sitio donde quedarse de pie cerca de `base`: se pisa, no lo tapa una
/// casa, nadie lo ocupa y, si se pide zona, cae en ella.
fn sitio_libre(
    mapa: &Mapa,
    volumenes: &Volumenes,
    base: (f32, f32),
    zona: Option<&str>,
    ocupados: &[(f32, f32)],
) -> (f32, f32) {
    let holgado = |x: f32, y: f32| {
        mapa.caminable(x, y)
            && [(12.0, 0.0), (-12.0, 0.0), (0.0, 10.0), (0.0, -10.0)]
                .iter()
                .all(|(dx, dy)| mapa.caminable(x + dx, y + dy))
    };
    // Primero lo mejor; si no lo hay, se cede en la zona y luego en lo que
    // tapa (dentro de una sala, el tejado siempre está delante).
    let interior = zona.is_some_and(|z| {
        mapa.datos
            .puertas
            .iter()
            .any(|p| p.interior.as_deref() == Some(z))
    });
    let exigencias = if interior {
        [(true, true), (true, false), (false, false)]
    } else {
        [(true, true), (false, true), (false, false)]
    };
    let llegada = mapa.caminable_cerca(base.0, base.1);
    for (en_zona, a_la_vista) in exigencias {
        for anillo in 0..16 {
            let r = anillo as f32 * 16.0;
            let puntos = (anillo * 6).max(1);
            for k in 0..puntos {
                let a = k as f32 / puntos as f32 * std::f32::consts::TAU;
                let p = (base.0 + a.cos() * r, base.1 + a.sin() * r);
                if holgado(p.0, p.1)
                    && ocupados.iter().all(|o| lejos(*o, p) >= HUECO)
                    && (!en_zona
                        || zona.is_none_or(|z| mapa.zona_en(p.0, p.1).is_some_and(|a| a.id == z)))
                    && (!a_la_vista || !volumenes.tapado(p))
                    && mapa.conectados(llegada, p)
                {
                    return p;
                }
            }
        }
    }
    llegada
}

/// La casa de una zona se ve de frente: su puerta es la del dibujo, al pie
/// de la fachada, esté donde esté la del plano.
const CASA_DE_LA_ZONA: f32 = 150.0;

fn fachada_de(mapa: &Mapa, volumenes: &Volumenes, zona: &str) -> Option<(f32, f32)> {
    let centro = centro_de(mapa, zona)?;
    volumenes
        .casa_cerca(centro)
        .filter(|pie| lejos(*pie, centro) <= CASA_DE_LA_ZONA)
}

/// Dónde se reúne la gente en una zona: delante de su casa; si no la tiene,
/// a la puerta del plano o en medio.
fn base_de(mapa: &Mapa, volumenes: &Volumenes, zona: &str) -> Option<(f32, f32)> {
    let sala = mapa
        .datos
        .puertas
        .iter()
        .any(|p| p.interior.as_deref() == Some(zona));
    if sala {
        return centro_de(mapa, zona);
    }
    fachada_de(mapa, volumenes, zona)
        .map(|(x, y)| (x, y + 26.0))
        .or_else(|| mapa.puerta_de(zona).map(|p| (p.x, p.y)))
        .or_else(|| centro_de(mapa, zona))
}

/// Por dónde se entra a la casa de una zona.
fn puerta_en(mapa: &Mapa, volumenes: &Volumenes, zona: &str) -> Option<(f32, f32)> {
    let (x, y) = fachada_de(mapa, volumenes, zona)
        .or_else(|| mapa.puerta_de(zona).map(|p| (p.x, p.y)))
        .or_else(|| volumenes.casa_cerca(centro_de(mapa, zona)?))?;
    Some(mapa.caminable_cerca(x, y))
}

/// La hoja de andar de alguien. Son muchas y grandes: solo está en memoria
/// mientras su dueño anda por aquí.
#[derive(Component)]
pub(crate) struct HojaDeAndar {
    ruta: String,
    puesta: Option<Handle<Image>>,
    lista: bool,
}

/// A qué distancia del narrador se trae la hoja de alguien y a cuál se
/// suelta: la pantalla enseña unos 300 px a cada lado.
const TRAE_LA_HOJA: f32 = 700.0;
const SUELTA_LA_HOJA: f32 = 1000.0;

/// Carga la hoja de quien anda cerca y suelta la de quien queda lejos.
pub(crate) fn traer_las_hojas(
    assets: Res<AssetServer>,
    mapa: Res<MapaDelValle>,
    narrador: Query<&Transform, With<Narrador>>,
    gente: Query<(&Personaje, &Children)>,
    mut hojas: Query<(&mut Sprite, &mut HojaDeAndar)>,
) {
    let Ok(n) = narrador.single() else {
        return;
    };
    let desde = a_px(&mapa.0, n.translation.truncate());
    for (p, hijos) in &gente {
        let distancia = lejos(p.cuerpo.pos, desde);
        for hijo in hijos.iter() {
            let Ok((mut sprite, mut hoja)) = hojas.get_mut(hijo) else {
                continue;
            };
            let hasta = if hoja.puesta.is_some() {
                SUELTA_LA_HOJA
            } else {
                TRAE_LA_HOJA
            };
            let aqui = p.cuerpo.presencia > 0.0 && distancia <= hasta;
            match (&hoja.puesta, aqui) {
                (None, true) => {
                    let imagen = assets.load(hoja.ruta.clone());
                    sprite.image = imagen.clone();
                    hoja.puesta = Some(imagen);
                }
                (Some(_), false) => {
                    sprite.image = Handle::default();
                    hoja.puesta = None;
                    hoja.lista = false;
                }
                (Some(imagen), true) if !hoja.lista && assets.is_loaded(imagen) => {
                    hoja.lista = true;
                }
                _ => {}
            }
        }
    }
}

fn poblar(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut atlas: ResMut<Assets<TextureAtlasLayout>>,
    mut reposos: ResMut<Reposos>,
    mancha: Res<Mancha>,
) {
    for quien in ELENCO_CON_REPOSO.into_iter().chain(ELENCO_SOLO_DE_PERFIL) {
        let (hoja, columnas, filas) = crate::andar::hoja_de(quien);
        let rejilla = atlas.add(TextureAtlasLayout::from_grid(
            crate::andar::medida_de_la_celda(quien),
            columnas,
            filas,
            None,
            None,
        ));
        let de_la_hoja = |celda: usize| {
            (
                Sprite {
                    // La hoja se carga cuando su dueño aparece.
                    texture_atlas: Some(TextureAtlas {
                        layout: rejilla.clone(),
                        index: celda,
                    }),
                    custom_size: Some(HOJA_DE_ANDAR.as_vec2()),
                    ..default()
                },
                HojaDeAndar {
                    ruta: hoja.clone(),
                    puesta: None,
                    lista: false,
                },
                bevy::sprite::Anchor(Vec2::new(0.0, 0.5 - PIES_DE_ANDAR / HOJA_DE_ANDAR.y as f32)),
                Transform::from_scale(Vec3::splat(ESCALA_DE_ANDAR)),
            )
        };
        let dibujo = reposos.dibujo(&assets, quien, Postura::Cenital);
        if dibujo.is_none() && !ELENCO_SOLO_DE_PERFIL.contains(&quien) {
            continue;
        }
        commands
            .spawn((
                Transform::from_xyz(0.0, 0.0, 2.0),
                Visibility::Hidden,
                Personaje {
                    quien,
                    cuerpo: Caminante::default(),
                    motivo: None,
                    meta: Meta::Estar((0.0, 0.0)),
                    sobremesa: 0.0,
                    sigue_en: None,
                },
                crate::tercera::DePie,
                DelMapa,
            ))
            .with_children(|p| {
                p.spawn(mancha.sombra());
                match dibujo {
                    Some(dibujo) => p.spawn((
                        dibujo,
                        Transform::from_scale(Vec3::splat(crate::reposo::ESCALA_CENITAL)),
                    )),
                    // Sin tiras de reposo: de pie, la primera celda de su hoja.
                    None => p.spawn(de_la_hoja(0)),
                };
                p.spawn((de_la_hoja(1), Visibility::Hidden, Andando));
            });
    }
}

/// Decide adónde va cada cual, los hace andar y le dice a la partida quién
/// está cerca del narrador.
pub fn hacer_vida(
    time: Res<Time>,
    (mapa, relieve, rutinas): (Res<MapaDelValle>, Res<Relieve>, Res<RutinasDelValle>),
    (hojas, interiores): (Res<crate::hojas::Hojas>, Res<crate::interiores::Interiores>),
    (vista, altura, perfil, espera): (
        Res<Vista>,
        Res<Altura>,
        Res<crate::grieta::Perfil>,
        Res<crate::esperar::Espera>,
    ),
    ventana: Query<&Window>,
    camara: Query<(&Transform, &Projection), With<CamaraValle>>,
    (mut dialogo, mut cuerpos): (ResMut<Dialogo>, ResMut<Cuerpos>),
    mut bitacora: ResMut<Bitacora>,
    mut juego: ResMut<Juego>,
    narrador: Query<&Transform, (With<Narrador>, Without<Personaje>)>,
    mut gente: Query<&mut Personaje>,
) {
    // Mientras la mirada sube o baja se ve el mapa entero: nadie se mueve.
    if altura.s > 0.0 && altura.s < 1.0 {
        return;
    }
    let mapa = &mapa.0;
    let (Ok(n), Ok((c, proyeccion))) = (narrador.single(), camara.single()) else {
        return;
    };
    let aqui = a_px(mapa, n.translation.truncate());
    // Bajo techo, el cuarto en el que está el narrador. Mientras el papel se
    // lava al cambiar de hoja no hay testigos: cada cual aparece en su sitio.
    let cuarto = hojas
        .bajo_techo()
        .then(|| interiores.cuarto_en(aqui))
        .flatten();
    let a_la_vista =
        *vista == Vista::Valle && altura.s <= 0.0 && !perfil.activo && !hojas.cambiando();
    let ventana = a_la_vista.then(|| {
        let vista = ventana
            .single()
            .map(|v| Vec2::new(v.width(), v.height()))
            .unwrap_or(Vec2::new(1280.0, 800.0));
        Ventana::de_la_camara(c, proyeccion, vista, mapa)
    });
    let hablan: Vec<String> = dialogo.presentes().collect();
    let escena = elenco_en_escena(&juego.partida, mapa, &hablan, aqui);
    // Si el narrador deja correr el día, la gente aprieta el paso.
    let dt = time.delta_secs().min(0.25) * espera.prisa();

    // Primero, qué quiere cada uno; los que ya tienen sitio lo guardan.
    let mut ocupados: Vec<(&'static str, (f32, f32))> = gente
        .iter()
        .filter(|p| p.motivo.is_some() && matches!(p.meta, Meta::Estar(_)))
        .map(|p| (p.quien, p.meta.sitio()))
        .collect();
    let mut cerca = std::collections::HashSet::new();
    for mut p in &mut gente {
        let p = &mut *p;
        // En el regreso, de los de antes no queda nadie; y quien vive ahora
        // y no hace falta aquí se va cuando no se le ve.
        let en_escena = escena.iter().any(|(q, _)| q == p.quien);
        if !crate::regreso::vive(&juego.partida, p.quien)
            || (crate::regreso::es(&juego.partida) && !en_escena && ventana.is_none())
        {
            p.cuerpo = Caminante::default();
            p.motivo = None;
            continue;
        }
        // Quien se quedó en una casa cuando el narrador salió a la calle
        // sigue dentro, o sale por su puerta: no vuelve andando de lejos.
        if !hojas.bajo_techo()
            && let Some(casa) = interiores.cuarto_en(p.cuerpo.pos)
            && let Some(puerta) = puerta_en(mapa, &relieve.0, &casa.casa)
        {
            p.cuerpo.asomar_por(puerta);
            p.motivo = None;
            p.sobremesa = 0.0;
            p.sigue_en = Some(casa.casa.clone());
        }
        let puerta_de_donde_sigue = p
            .sigue_en
            .as_ref()
            .and_then(|casa| puerta_en(mapa, &relieve.0, casa));
        if hojas.bajo_techo() || puerta_de_donde_sigue.is_none_or(|q| lejos(q, aqui) > SE_OLVIDA) {
            p.sigue_en = None;
        }
        let habla = hablan.iter().any(|h| h == p.quien);
        p.sobremesa = if habla {
            TRAS_HABLAR
        } else {
            (p.sobremesa - dt).max(0.0)
        };
        let de_escena = escena.iter().find(|(q, _)| q == p.quien).map(|(_, d)| *d);
        let motivo = if habla {
            Motivo::Habla(de_escena.unwrap_or(aqui))
        } else if p.sobremesa > 0.0 {
            // Un momento más junto al narrador antes de irse.
            p.motivo.clone().unwrap_or(Motivo::Guion(aqui))
        } else if let Some(donde) = de_escena {
            Motivo::Guion(donde)
        } else {
            let partida = &juego.partida;
            let llave = &partida.guion.llave;
            match rutinas.0.paradero(p.quien, &partida.mundo, llave) {
                // En la casa en la que está el narrador, se le ve dentro.
                Some(Paradero::Zona(z) | Paradero::Dentro(z))
                    if cuarto.is_some_and(|c| c.es_de(z)) =>
                {
                    Motivo::EnCasa(z.to_owned())
                }
                // Quien estaba dentro con el narrador no sale tras él.
                Some(Paradero::Zona(z)) if p.sigue_en.as_deref() == Some(z) => {
                    Motivo::Dentro(z.to_owned())
                }
                // Lo que queda dentro de una casa no se ve desde la calle.
                Some(Paradero::Zona(z)) if casa_de(z) != z => Motivo::Dentro(casa_de(z).to_owned()),
                Some(Paradero::Zona(z)) => Motivo::Rutina(z.to_owned()),
                Some(Paradero::Dentro(z)) => Motivo::Dentro(z.to_owned()),
                None => continue,
            }
        };
        let sigue = match (&p.motivo, &motivo) {
            // Quien habla no persigue cada paso: le basta con estar a mano.
            (Some(Motivo::Habla(_)), Motivo::Habla(_)) => lejos(p.meta.sitio(), aqui) <= 130.0,
            // Los que esperan juntos no se corren cuando llega otro.
            (Some(Motivo::Guion(a)), Motivo::Guion(b)) => lejos(*a, *b) <= 140.0,
            (Some(a), b) => a == b,
            (None, _) => false,
        };
        if !sigue {
            ocupados.retain(|(q, _)| *q != p.quien);
            let los_demas: Vec<(f32, f32)> = ocupados.iter().map(|(_, o)| *o).collect();
            let estar = |base, zona: Option<&str>| {
                let mut o = los_demas.clone();
                // Ni encima del narrador.
                o.push(aqui);
                Meta::Estar(sitio_libre(mapa, &relieve.0, base, zona, &o))
            };
            p.meta = match &motivo {
                // Si ya está al lado, habla desde donde está.
                Motivo::Habla(_)
                    if p.cuerpo.esta()
                        && (HUECO * 0.8..=120.0).contains(&lejos(p.cuerpo.pos, aqui))
                        && los_demas
                            .iter()
                            .all(|o| lejos(*o, p.cuerpo.pos) >= HUECO * 0.8) =>
                {
                    Meta::Estar(p.cuerpo.pos)
                }
                Motivo::Habla(donde) | Motivo::Guion(donde) => estar(*donde, None),
                Motivo::EnCasa(z) => {
                    let Some(c) = cuarto else { continue };
                    // Si llega con el narrador ya dentro, entra por la puerta.
                    if ventana.is_some() && !c.tiene(p.cuerpo.pos) {
                        p.cuerpo.asomar_por(c.llegada);
                    }
                    Meta::Estar(
                        c.sitio_del_anexo(z)
                            .unwrap_or_else(|| c.sitio_de(p.quien, &los_demas)),
                    )
                }
                // Bajo techo, lo demás queda fuera: quien estaba en el
                // cuarto se va por la puerta, y los otros no se ven.
                Motivo::Rutina(_) | Motivo::Dentro(_) if hojas.bajo_techo() => match cuarto {
                    Some(c) if c.tiene(p.cuerpo.pos) && p.cuerpo.esta() => Meta::Entrar(c.llegada),
                    _ => continue,
                },
                Motivo::Rutina(z) => match base_de(mapa, &relieve.0, z) {
                    Some(base) => estar(base, Some(z)),
                    None => continue,
                },
                Motivo::Dentro(z) => match puerta_en(mapa, &relieve.0, z) {
                    Some(puerta) => Meta::Entrar(puerta),
                    None => continue,
                },
            };
            if let Meta::Estar(d) = p.meta {
                ocupados.push((p.quien, d));
            }
            p.motivo = Some(motivo);
        }
        let rapidez = if matches!(p.motivo, Some(Motivo::Habla(_))) {
            PRISA
        } else {
            PASEO
        };
        p.cuerpo.estorba = Some(aqui);
        p.cuerpo.vivir(mapa, p.meta, ventana, rapidez, dt);
        if p.cuerpo.esta() && lejos(p.cuerpo.pos, aqui) <= CERCA_PX {
            cerca.insert(p.quien.to_owned());
        }
    }
    cuerpos.vecinos.clear();
    cuerpos
        .vecinos
        .extend(gente.iter().filter_map(Personaje::donde_pisa));
    // Hay gente del guion que todavía no tiene dibujo en el mapa: cuando
    // el guion la pide aquí, está, y se anota para que se sepa.
    for quien in crate::hojas::presentes_sin_dibujo(&juego.partida, &ELENCO_CON_REPOSO) {
        let sin_dibujo = !ELENCO_SOLO_DE_PERFIL.contains(&quien.as_str());
        if sin_dibujo && !juego.partida.mundo.cerca.contains(&quien) {
            bitacora.anotar(format!("{} está aquí.", crate::valle::nombre(&quien)));
        }
        cerca.insert(quien);
    }
    // El guion puede pedir que alguien esté cerca (Cerca("ari")).
    // Acercarse con una ficha a la vista es enseñársela a quien esté.
    if juego.partida.mundo.cerca != cerca {
        let sucesos = juego.partida.acercarse(cerca);
        if !sucesos.is_empty() {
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
}

fn aclarar(sprite: &mut Mut<Sprite>, alfa: f32) {
    if sprite.color.alpha() != alfa {
        sprite.color.set_alpha(alfa);
    }
}

fn volver(sprite: &mut Mut<Sprite>, en_espejo: bool) {
    if sprite.flip_x != en_espejo {
        sprite.flip_x = en_espejo;
    }
}

fn pasar_a(sprite: &mut Mut<Sprite>, celda: usize) {
    if sprite
        .texture_atlas
        .as_ref()
        .is_some_and(|a| a.index != celda)
        && let Some(atlas) = &mut sprite.texture_atlas
    {
        atlas.index = celda;
    }
}

/// Pone cada dibujo donde está su dueño, con la pose que le toca.
pub fn dibujar_a_la_gente(
    time: Res<Time>,
    mapa: Res<MapaDelValle>,
    dialogo: Res<Dialogo>,
    luz: Res<crate::relieve::LuzDelDia>,
    mut gente: Query<(&Personaje, &mut Transform, &mut Visibility, &Children)>,
    mut dibujos: Query<
        (
            &mut Sprite,
            &mut Transform,
            &mut Visibility,
            Option<&mut EnReposo>,
            Has<Andando>,
            Option<&HojaDeAndar>,
        ),
        (Without<Personaje>, Without<Sombra>),
    >,
    mut sombras: Query<(&mut Sprite, &mut Transform), (With<Sombra>, Without<Personaje>)>,
) {
    let habla_ahora = dialogo
        .cola
        .first()
        .map(|(quien, _)| quien.to_lowercase())
        .unwrap_or_default();
    let ver = |si: bool| {
        if si {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        }
    };
    let (corrida, estirada, se_ve) = luz.sombra_de_pie();
    for (p, mut tr, mut visible, hijos) in &mut gente {
        let cuerpo = &p.cuerpo;
        visible.set_if_neq(ver(cuerpo.presencia > 0.0));
        if cuerpo.presencia <= 0.0 {
            continue;
        }
        // Quien está quieto no escribe nada: así no se vuelve a preparar.
        let sitio = a_mundo(&mapa.0, cuerpo.pos).extend(z_de_pie(cuerpo.pos.1));
        if tr.translation != sitio {
            tr.translation = sitio;
        }
        let alza = alza_en(cuerpo.pos);
        for hijo in hijos.iter() {
            if let Ok((mut sprite, mut t)) = sombras.get_mut(hijo) {
                aclarar(&mut sprite, FUERZA_SOMBRA * cuerpo.presencia * se_ve);
                let sitio = Vec3::new(corrida, alza + SOMBRA_Y, t.translation.z);
                if t.translation != sitio || t.scale.x != estirada {
                    t.translation = sitio;
                    t.scale.x = estirada;
                }
                continue;
            }
            let Ok((mut sprite, mut t, mut v, reposo, andando, hoja)) = dibujos.get_mut(hijo)
            else {
                continue;
            };
            // Hasta que llega su hoja no se le ve: sin ella sería un cuadro blanco.
            v.set_if_neq(ver(andando == cuerpo.anda && hoja.is_none_or(|h| h.lista)));
            aclarar(&mut sprite, cuerpo.presencia);
            if t.translation.y != alza {
                t.translation.y = alza;
            }
            if andando && !cuerpo.anda {
                continue;
            }
            if andando {
                volver(&mut sprite, cuerpo.mirada.en_espejo(p.quien));
                let paso = 1 + crate::andar::cuadro_del_paso(
                    cuerpo.andado,
                    PX_POR_CUADRO * 4.0,
                    crate::andar::TIEMPOS_DEL_PASO,
                );
                let celda = crate::andar::celda(p.quien, cuerpo.mirada.vista, paso);
                pasar_a(&mut sprite, celda);
            }
            // Los vecinos no tienen tiras de reposo: de pie, respiran y miran
            // hacia donde iban.
            if !andando
                && hoja.is_some_and(|h| h.lista)
                && crate::andar::tiene_todas_las_vistas(p.quien)
            {
                volver(&mut sprite, cuerpo.mirada.en_espejo(p.quien));
                let celda = crate::andar::celda(p.quien, cuerpo.mirada.vista, 0);
                pasar_a(&mut sprite, celda);
                let aire = (time.elapsed_secs() * 1.7 + p.quien.len() as f32 * 1.3).sin();
                t.scale.y = ESCALA_DE_ANDAR * (1.0 + 0.008 * aire);
            }
            // Quien tiene la palabra hace su gesto propio.
            if let Some(mut r) = reposo
                && p.quien == habla_ahora
            {
                r.gesto_propio();
            }
        }
    }
}

/// Dónde se encuentra a alguien por su rutina, si está a la vista.
pub fn donde_anda(
    rutinas: &Rutinas,
    mundo: &guion::Mundo,
    llave: &guion::Llave,
    mapa: &Mapa,
    quien: &str,
) -> Option<(f32, f32)> {
    match rutinas.paradero(quien, mundo, llave)? {
        Paradero::Zona(z) | Paradero::Dentro(z) => mapa
            .puerta_de(z)
            .map(|p| (p.x, p.y))
            .or_else(|| centro_de(mapa, z)),
    }
}

pub struct VecindarioPlugin;

impl Plugin for VecindarioPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(RutinasDelValle(cargar_rutinas()))
            .init_resource::<Cuerpos>()
            .add_systems(Startup, poblar);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::valle::cargar_mapa;
    use yssa_core::guion::{Dia, Instante, Mundo};

    const DT: f32 = 1.0 / 60.0;

    #[test]
    fn la_camara_tumbada_ensena_mas_por_delante() {
        let mapa = cargar_mapa();
        let aqui = (1285.0, 2290.0);
        let mira = a_mundo(&mapa, aqui).extend(0.0);
        let ojo = mira + Vec3::new(0.0, -0.75, 0.67) * 470.0;
        let camara = Transform::from_translation(ojo).looking_at(mira, Vec3::Z);
        let lente = Projection::Perspective(PerspectiveProjection {
            fov: 0.56,
            ..default()
        });
        let v = Ventana::de_la_camara(&camara, &lente, Vec2::new(1280.0, 800.0), &mapa);
        assert!(v.0.contains(aqui.into()));
        let (delante, detras) = (aqui.1 - v.0.min.y, v.0.max.y - aqui.1);
        assert!(delante > 150.0, "{delante}");
        assert!(delante > detras * 0.5, "{delante} {detras}");
        // Desde arriba, lo de siempre: la ventana centrada en la cámara.
        let recta = Projection::Orthographic(OrthographicProjection::default_2d());
        let arriba = Transform::from_translation(mira);
        let v = Ventana::de_la_camara(&arriba, &recta, Vec2::new(1280.0, 800.0), &mapa);
        assert!((v.0.center() - Vec2::from(aqui)).length() < 0.01);
        assert!((v.0.width() - 1280.0).abs() < 0.01);
    }

    fn ventana_en(x: f32, y: f32) -> Option<Ventana> {
        Some(Ventana(Rect::from_center_size(
            Vec2::new(x, y),
            Vec2::new(1280.0, 800.0),
        )))
    }

    /// Lo hace vivir y comprueba que, a la vista, no da saltos ni aparece.
    fn vivir_sin_saltos(
        c: &mut Caminante,
        mapa: &Mapa,
        meta: Meta,
        ventana: Option<Ventana>,
        segundos: f32,
    ) {
        for _ in 0..(segundos / DT) as usize {
            let antes = c.clone();
            c.vivir(mapa, meta, ventana, PRISA, DT);
            let ve = |p| ventana.is_some_and(|v| v.ve(p));
            if ve(antes.pos) && antes.presencia > 0.0 {
                assert!(
                    lejos(antes.pos, c.pos) <= PRISA * DT + 0.01,
                    "salta de {:?} a {:?}",
                    antes.pos,
                    c.pos
                );
            }
            if ve(antes.pos) || ve(c.pos) {
                let aparece = c.presencia - antes.presencia;
                assert!(
                    aparece <= DT / CRUZAR_LA_PUERTA + 1e-3 || !ve(antes.pos),
                    "aparece de golpe en {:?}",
                    c.pos
                );
                assert!(aparece >= -DT / CRUZAR_LA_PUERTA - 1e-3);
            }
            if !ve(antes.pos) && ve(c.pos) {
                // Entra andando por el borde del cuadro.
                assert!(lejos(antes.pos, c.pos) <= PRISA * DT + 0.01);
            }
        }
    }

    #[test]
    fn quien_viene_a_hablar_entra_andando_por_el_borde() {
        let mapa = cargar_mapa();
        let aqui = mapa.caminable_cerca(760.0, 1290.0);
        let ventana = ventana_en(aqui.0, aqui.1);
        let casa = mapa.caminable_cerca(2700.0, 1500.0);
        let mut c = Caminante::default();
        c.vivir(&mapa, Meta::Estar(casa), ventana, PASEO, DT);
        assert_eq!(c.pos, casa, "la primera vez ya está en su sitio");
        // Lo primero que hace es ponerse justo fuera del cuadro.
        let junto = mapa.caminable_cerca(aqui.0 + 60.0, aqui.1);
        c.vivir(&mapa, Meta::Estar(junto), ventana, PRISA, DT);
        assert!(lejos(c.pos, aqui) < 1000.0 && lejos(c.pos, aqui) > 300.0);
        vivir_sin_saltos(&mut c, &mapa, Meta::Estar(junto), ventana, 6.0);
        assert_eq!(c.pos, junto);
        assert!(!c.anda && c.esta());
        // Y al terminar se va a pie y, ya fuera de la vista, llega.
        vivir_sin_saltos(&mut c, &mapa, Meta::Estar(casa), ventana, 9.0);
        assert_eq!(c.pos, casa);
    }

    #[test]
    fn para_recogerse_se_entra_por_la_puerta() {
        let mapa = cargar_mapa();
        let volumenes = Relieve::default().0;
        let puerta = puerta_en(&mapa, &volumenes, "taller").unwrap();
        let ventana = ventana_en(puerta.0, puerta.1);
        let fuera = mapa.caminable_cerca(puerta.0 - 150.0, puerta.1 + 60.0);
        let mut c = Caminante::default();
        c.vivir(&mapa, Meta::Estar(fuera), ventana, PASEO, DT);
        vivir_sin_saltos(&mut c, &mapa, Meta::Entrar(puerta), ventana, 4.0);
        assert!(!c.esta() && c.presencia == 0.0);
        vivir_sin_saltos(&mut c, &mapa, Meta::Estar(fuera), ventana, 4.0);
        assert_eq!((c.pos, c.presencia), (fuera, 1.0));
    }

    #[test]
    fn quien_se_queda_en_su_casa_no_aparece_en_la_calle() {
        let mapa = cargar_mapa();
        let puerta = puerta_en(&mapa, &Relieve::default().0, "casa_lasse").unwrap();
        let interiores = crate::interiores::Interiores::cargar();
        let cuarto = interiores.cuarto("casa_lasse").unwrap();
        let ventana = ventana_en(puerta.0, puerta.1 + 60.0);
        // Estaba en su cuarto, con el narrador, que sale a la calle.
        let mut c = Caminante::default();
        c.vivir(&mapa, Meta::Estar(cuarto.llegada), None, PASEO, DT);
        assert!(interiores.cuarto_en(c.pos).is_some() && c.esta());
        c.asomar_por(puerta);
        for _ in 0..200 {
            c.vivir(&mapa, Meta::Entrar(puerta), ventana, PASEO, DT);
            assert!(!c.esta(), "{:?}", c.pos);
        }
    }

    #[test]
    fn una_semana_entera_sin_que_nadie_aparezca_de_golpe() {
        let mapa = cargar_mapa();
        let volumenes = Relieve::default().0;
        let rutinas = cargar_rutinas();
        let llave = crate::valle::guion_del_circulo().llave;
        // Desde una esquina de cada barrio, mirando siempre al mismo sitio.
        for centro in [(700.0, 1200.0), (1000.0, 1900.0), (500.0, 2200.0)] {
            let ventana = ventana_en(centro.0, centro.1);
            for quien in ELENCO_CON_REPOSO {
                let mut c = Caminante::default();
                let mut antes = None;
                let mut meta = Meta::Estar((0.0, 0.0));
                for dia in [Dia::Viernes, Dia::Domingo] {
                    for hora in 5..24 {
                        let mundo = Mundo {
                            instante: Some(Instante {
                                semana: 1,
                                dia,
                                hora: (hora, 0),
                            }),
                            ..Default::default()
                        };
                        let donde = rutinas.paradero(quien, &mundo, &llave);
                        let empieza = antes.is_none();
                        if donde != antes {
                            antes = donde;
                            meta = match donde.expect(quien) {
                                Paradero::Zona(z) => Meta::Estar(sitio_libre(
                                    &mapa,
                                    &volumenes,
                                    base_de(&mapa, &volumenes, z).expect(z),
                                    Some(z),
                                    &[],
                                )),
                                Paradero::Dentro(z) => {
                                    Meta::Entrar(puerta_en(&mapa, &volumenes, z).expect(z))
                                }
                            };
                        }
                        if empieza {
                            c.vivir(&mapa, meta, ventana, PASEO, DT);
                        }
                        vivir_sin_saltos(&mut c, &mapa, meta, ventana, 1.0);
                    }
                }
            }
        }
    }

    #[test]
    fn cada_cual_espera_donde_se_le_ve_y_sin_amontonarse() {
        let mapa = cargar_mapa();
        let volumenes = Relieve::default().0;
        for zona in [
            "casa_edda",
            "casa_orla",
            "archivo",
            "escuela",
            "taller",
            "estacion_bombeo",
            "mirador",
            "terreno",
            "grieta_bomba",
        ] {
            let base = base_de(&mapa, &volumenes, zona).expect(zona);
            let mut puestos: Vec<(f32, f32)> = Vec::new();
            for _ in 0..5 {
                let p = sitio_libre(&mapa, &volumenes, base, Some(zona), &puestos);
                assert!(mapa.caminable(p.0, p.1), "{zona}: {p:?} no se pisa");
                assert!(!volumenes.tapado(p), "{zona}: una casa tapa {p:?}");
                assert!(lejos(p, base) < 260.0, "{zona}: {p:?} queda lejos");
                assert!(puestos.iter().all(|o| lejos(*o, p) >= HUECO), "{zona}");
                puestos.push(p);
            }
        }
    }

    #[test]
    fn con_el_narrador_en_su_sitio_nadie_le_da_vueltas() {
        let mapa = cargar_mapa();
        let (x, y) = crate::valle::centro_de(&mapa, "plaza_mayor").unwrap();
        let sitio = mapa.caminable_cerca(x, y);
        let desde = mapa.caminable_cerca(sitio.0 - 150.0, sitio.1 + 20.0);
        let ventana = ventana_en(sitio.0, sitio.1);
        for meta in [Meta::Estar(sitio), Meta::Entrar(sitio)] {
            for d in [0.0_f32, 6.0, 12.0, 18.0, 21.0, 30.0] {
                for a in 0..8 {
                    let hacia = Vec2::from_angle(a as f32 * std::f32::consts::FRAC_PI_4) * d;
                    let narrador = (sitio.0 + hacia.x, sitio.1 + hacia.y);
                    let mut c = Caminante {
                        estorba: Some(narrador),
                        ..Default::default()
                    };
                    c.vivir(&mapa, Meta::Estar(desde), None, PASEO, DT);
                    for _ in 0..(60 * 12) {
                        c.vivir(&mapa, meta, ventana, PASEO, DT);
                    }
                    assert!(!c.anda, "{meta:?} {narrador:?}: {c:?}");
                    if matches!(meta, Meta::Entrar(_)) {
                        // Aunque se le plante en la puerta, acaba entrando.
                        assert!(!c.esta(), "{narrador:?}: {c:?}");
                        continue;
                    }
                    assert!(lejos(c.pos, narrador) > NO_SE_PISAN - 2.0, "{narrador:?}");
                    assert!(lejos(c.pos, sitio) < 2.0 * NO_SE_PISAN, "{narrador:?}");
                    // Y cuando se aparta, ocupa su sitio.
                    c.estorba = Some((sitio.0 + 200.0, sitio.1));
                    for _ in 0..60 * 2 {
                        c.vivir(&mapa, meta, ventana, PASEO, DT);
                    }
                    assert!(lejos(c.pos, sitio) < 1.0 && !c.anda, "{c:?}");
                }
            }
        }
    }
}
