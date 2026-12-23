//! Las galerías viejas: lo que esta región de perfil tiene de suyo.
//!
//! La escena, el andar y la boca son de `grieta`. Aquí van el agua del nivel
//! inundado (sube hasta la mancha de la pared y baja con la bomba vieja), la
//! balsa de Mara, la oscuridad sin lámpara y el saber de Mara: «mira la
//! pared, no el agua». Reglas de la demo «La mano ocre», sobre el dibujo y
//! las medidas de arte.

use bevy::prelude::*;
use yssa_core::perfil::{Agua, Balsa, Bomba, Cuerpo};

use crate::grieta::{DeRegion, GALERIAS, Perfil};
use crate::valle::{Bitacora, Dialogo, Juego};

pub struct GaleriasPlugin;

impl Plugin for GaleriasPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Galerias>()
            .add_systems(Startup, crear.after(crate::grieta::crear))
            .add_systems(
                Update,
                (reglas, dibujar)
                    .chain()
                    .after(crate::grieta::Paso::Mover)
                    .before(crate::grieta::Paso::Dibujar),
            );
    }
}

/// Lo que tarda el agua en subir o bajar del todo, en segundos.
const TARDA_EL_AGUA: f32 = 8.0;
/// Cada golpe de palanca baja el agua un tercio.
const GOLPES_DE_BOMBA: f32 = 3.0;
/// Lo que el agua se queda donde la deja la bomba antes de volver a subir,
/// y lo que tarda luego en subir del todo, en segundos.
const AGUANTA_EL_AGUA: f32 = 45.0;
const TARDA_EN_VOLVER: f32 = 40.0;
/// Lo que dura el vaivén de la palanca con cada golpe.
const VAIVEN_S: f32 = 0.45;
/// Lo que tarda la balsa en cruzar, en segundos.
const TARDA_LA_BALSA: f32 = 5.0;
/// Sin lámpara no se pasa de aquí en la galería de arriba (px del dibujo).
const HASTA_DONDE_SE_VE: f32 = 560.0;
/// Dónde espera Mara, en la orilla de la bomba (los pies).
const MARA: (f32, f32) = (640.0, 46.0);
/// El saber que da Mara y los que hay que traer.
pub const LEER_EL_AGUA: &str = "leer_el_agua";
const LAMPARA: &str = "lampara";
/// Empaparse cuesta medio día junto a la bomba.
const DIAS_DE_SECARSE: f64 = 0.5;

#[derive(Resource)]
pub struct Galerias {
    /// El nivel del agua, de 0 (baja) a 1 (alta, hasta la mancha).
    pub agua: f32,
    meta: f32,
    /// Dónde está la balsa a lo largo del agua, de 0 (orilla de la bomba) a
    /// 1 (orilla de la cámara), y adónde va.
    balsa: f32,
    balsa_meta: f32,
    /// El narrador va en la balsa.
    a_bordo: bool,
    /// Veces que ha vuelto de la bóveda: desde la primera, el agua está
    /// alta y Mara ha traído la balsa.
    pub visitas: u32,
    sin_luz_dicho: bool,
    bomba_dicho: bool,
    /// Segundos que le quedan al agua antes de empezar a subir sola.
    quieta: f32,
    /// Lo que queda del vaivén de la palanca tras un golpe.
    golpe: f32,
    /// Cuántas veces se ha mirado cada cosa de las paredes.
    leidas: Vec<u32>,
}

impl Default for Galerias {
    fn default() -> Self {
        Galerias {
            agua: 1.0,
            meta: 1.0,
            balsa: 0.25,
            balsa_meta: 0.25,
            a_bordo: false,
            visitas: 0,
            sin_luz_dicho: false,
            bomba_dicho: false,
            quieta: 0.0,
            golpe: 0.0,
            leidas: Vec::new(),
        }
    }
}

/// Lo que se puede hacer con E en las galerías, según dónde se esté.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gesto {
    AprenderDeMara,
    HablarConMara,
    Bomba,
    BombaSinSaber,
    Cruzar,
}

impl Gesto {
    pub fn pista(self, agua_alta: bool) -> &'static str {
        match self {
            Gesto::AprenderDeMara | Gesto::HablarConMara => "E  hablar con Mara",
            Gesto::Bomba if agua_alta => "E  dar a la bomba vieja",
            Gesto::Bomba => "E  dar otra vez a la bomba vieja",
            Gesto::BombaSinSaber => "E  mirar la bomba vieja",
            Gesto::Cruzar => "E  cruzar en la balsa",
        }
    }
}

/// El tramo de agua que recorre la balsa: los centros en cada orilla.
fn recorrido(agua: &Agua, balsa: &Balsa) -> (f32, f32) {
    let medio = balsa.ancho / 2.0 + 6.0;
    (agua.x0 + medio, agua.x1 - medio)
}

fn centro_de_la_balsa(agua: &Agua, balsa: &Balsa, t: f32) -> f32 {
    let (de, a) = recorrido(agua, balsa);
    de + (a - de) * t.clamp(0.0, 1.0)
}

/// Dónde deja la balsa a quien cruza: un paso más allá del agua.
fn orilla(agua: &Agua, t: f32) -> f32 {
    if t < 0.5 {
        agua.x0 - 30.0
    } else {
        agua.x1 + 30.0
    }
}

/// Lo que se guarda de las galerías: el agua, la balsa y lo ya leído.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct GaleriasGuardadas {
    agua: f32,
    meta: f32,
    quieta: f32,
    balsa: f32,
    visitas: u32,
    leidas: Vec<u32>,
}

impl Default for GaleriasGuardadas {
    fn default() -> Self {
        let g = Galerias::default();
        GaleriasGuardadas {
            agua: g.agua,
            meta: g.meta,
            quieta: g.quieta,
            balsa: g.balsa,
            visitas: g.visitas,
            leidas: g.leidas,
        }
    }
}

impl Galerias {
    /// `None` mientras la balsa cruza con el narrador: ahí no se guarda.
    pub fn guardar(&self) -> Option<GaleriasGuardadas> {
        (!self.a_bordo).then(|| GaleriasGuardadas {
            agua: self.agua,
            meta: self.meta,
            quieta: self.quieta,
            balsa: self.balsa_meta,
            visitas: self.visitas,
            leidas: self.leidas.clone(),
        })
    }

    pub fn retomar(&mut self, g: GaleriasGuardadas) {
        *self = Galerias {
            agua: g.agua.clamp(0.0, 1.0),
            meta: g.meta.clamp(0.0, 1.0),
            quieta: g.quieta,
            balsa: g.balsa.clamp(0.0, 1.0),
            balsa_meta: g.balsa.clamp(0.0, 1.0),
            visitas: g.visitas,
            leidas: g.leidas,
            ..Galerias::default()
        };
    }

    /// Lo que se oye: si la palanca se está moviendo y si la balsa cruza.
    pub fn oido(&self) -> (bool, bool) {
        (self.golpe > VAIVEN_S * 0.5, self.a_bordo)
    }

    fn agua_alta(&self) -> bool {
        self.meta >= 0.5
    }

    /// ¿Qué hace E aquí? `sabe` es si el narrador ya lee el agua.
    pub fn gesto(
        &self,
        c: &Cuerpo,
        agua: &Agua,
        bomba: &Bomba,
        _balsa: &Balsa,
        sabe: bool,
    ) -> Option<Gesto> {
        if !c.en_suelo || self.a_bordo {
            return None;
        }
        let junto_a =
            |x: f32, y: f32, alcance: f32| (c.x - x).abs() <= alcance && (c.y - y).abs() <= 24.0;
        // La balsa se toma desde la orilla en la que está amarrada, con el
        // agua alta y quieta. Mara la trae tras la primera visita.
        let amarrada = self.balsa == self.balsa_meta && (self.balsa == 0.0 || self.balsa == 1.0);
        if self.visitas > 0
            && self.agua >= 1.0
            && amarrada
            && junto_a(orilla(agua, self.balsa), bomba.y, 46.0)
        {
            return Some(Gesto::Cruzar);
        }
        if junto_a(bomba.x, bomba.y, 34.0) {
            return Some(if sabe {
                Gesto::Bomba
            } else {
                Gesto::BombaSinSaber
            });
        }
        if junto_a(MARA.0, MARA.1, 60.0) {
            return Some(if sabe {
                Gesto::HablarConMara
            } else {
                Gesto::AprenderDeMara
            });
        }
        None
    }

    /// Un golpe de palanca: el agua baja un tercio y se queda ahí un rato.
    /// Con tres golpes queda baja del todo. Nunca vuelve a subirla un
    /// golpe: la bomba solo saca.
    fn bombear(&mut self) {
        let meta = self.meta - 1.0 / GOLPES_DE_BOMBA;
        self.meta = if meta < 0.01 { 0.0 } else { meta };
        self.quieta = AGUANTA_EL_AGUA;
        self.golpe = VAIVEN_S;
    }

    /// Cuánto se aparta la palanca de su sitio con el golpe, en radianes.
    fn vaiven(&self) -> f32 {
        0.4 * (std::f32::consts::PI * self.golpe / VAIVEN_S).sin()
    }

    /// Pasa el tiempo: el agua va a su nivel y la balsa a su orilla.
    /// Devuelve si la balsa acaba de llegar con el narrador a bordo.
    fn pasar(&mut self, dt: f32) -> bool {
        self.golpe = (self.golpe - dt).max(0.0);
        // Pasado el rato, el agua vuelve sola hacia la mancha, despacio.
        self.quieta = (self.quieta - dt).max(0.0);
        if self.quieta <= 0.0 && self.meta < 1.0 {
            self.meta = (self.meta + dt / TARDA_EN_VOLVER).min(1.0);
        }
        let paso = dt / TARDA_EL_AGUA;
        self.agua = if self.agua < self.meta {
            (self.agua + paso).min(self.meta)
        } else {
            (self.agua - paso).max(self.meta)
        };
        let paso = dt / TARDA_LA_BALSA;
        self.balsa = if self.balsa < self.balsa_meta {
            (self.balsa + paso).min(self.balsa_meta)
        } else {
            (self.balsa - paso).max(self.balsa_meta)
        };
        if self.a_bordo && self.balsa == self.balsa_meta {
            self.a_bordo = false;
            return true;
        }
        false
    }

    /// Al volver de la bóveda: empezó la condensación, el agua subió hasta
    /// la mancha y Mara trajo la balsa a la orilla de la cámara.
    pub fn volver_de_la_boveda(&mut self) -> bool {
        self.visitas += 1;
        self.agua = 1.0;
        self.meta = 1.0;
        self.quieta = 0.0;
        self.balsa = 1.0;
        self.balsa_meta = 1.0;
        self.a_bordo = false;
        self.visitas == 1
    }

    /// Para las pruebas: el estado como JSON.
    pub fn estado(&self) -> String {
        format!(
            r#"{{"agua":{:.2},"balsa":{:.2},"a_bordo":{},"visitas":{}}}"#,
            self.agua, self.balsa, self.a_bordo, self.visitas
        )
    }
}

fn reglas(
    time: Res<Time>,
    pulsadas: Res<crate::teclas::Pulsadas>,
    mut perfil: ResMut<Perfil>,
    mut galerias: ResMut<Galerias>,
    mut juego: ResMut<Juego>,
    mut bitacora: ResMut<Bitacora>,
    mut dialogo: ResMut<Dialogo>,
    depurar: Res<crate::valle::Depurar>,
    mut boveda: ResMut<crate::boveda::MirarLaLuz>,
) {
    perfil.pista_de_region = None;
    // El papel en blanco del rato de secarse se va solo.
    if boveda.velo_de_fuera > 0.0 {
        boveda.velo_de_fuera =
            (boveda.velo_de_fuera - time.delta_secs().min(0.1) / SE_VA_EL_PAPEL).max(0.0);
    }
    if !perfil.activo || perfil.en_camara || perfil.cual() != GALERIAS {
        return;
    }
    let e = &perfil.escenario;
    let (Some(agua), Some(bomba), Some(balsa)) = (e.agua, e.bomba, e.balsa) else {
        return;
    };
    let andar = e.andar;
    let suelo_de_arriba = e.nivel.cuerdas.first().map(|c| c.abajo);
    let llega = galerias.pasar(time.delta_secs().min(0.1));
    if llega {
        let x = orilla(&agua, galerias.balsa);
        perfil.llevar_a(x, bomba.y);
    }
    // En la balsa: el narrador va con ella, de pie sobre los troncos.
    if galerias.a_bordo {
        let x = centro_de_la_balsa(&agua, &balsa, galerias.balsa);
        perfil.llevar_a(x, agua.superficie(galerias.agua) + 6.0);
        return;
    }
    // Con el narrador metido en el agua, el agua no empieza a subir: que
    // nadie se empape por ir despacio.
    if perfil.cuerpo.x > agua.x0 - 20.0
        && perfil.cuerpo.x < agua.x1 + 20.0
        && (perfil.cuerpo.y - bomba.y).abs() < 120.0
    {
        galerias.quieta = galerias.quieta.max(4.0);
    }
    let habilidades = &juego.partida.mundo.habilidades;
    let sabe = habilidades.contains(LEER_EL_AGUA);
    // Sin luz no se pasa de la entrada. Una vela hecha en casa de Orla vale.
    if !habilidades.contains(LAMPARA)
        && !lleva_vela(&juego.partida.mundo)
        && !depurar.0
        && perfil.cuerpo.x > HASTA_DONDE_SE_VE
        && suelo_de_arriba.is_some_and(|y| (perfil.cuerpo.y - y).abs() < 60.0)
    {
        perfil.cuerpo.x = HASTA_DONDE_SE_VE;
        perfil.cuerpo.vx = 0.0;
        if !galerias.sin_luz_dicho {
            galerias.sin_luz_dicho = true;
            dialogo.decir("Narrador", "Sin luz no paso de aquí.");
        }
    }
    // El agua alta cubre: se sale empapado, junto a la bomba.
    if agua.cubre(&perfil.cuerpo, &andar, galerias.agua) {
        perfil.llevar_a(bomba.x - 70.0, bomba.y);
        // Con la tecla mantenida volvería a entrar: no anda hasta soltarla.
        perfil.hasta_soltar = true;
        // Que se note que se fue medio día: el papel se queda en blanco
        // un momento, como al cruzar, y el reloj aparece más adelante.
        boveda.velo_de_fuera = 0.9;
        juego.partida.avanzar(DIAS_DE_SECARSE * 86_400.0);
        bitacora
            .anotar("Me cubrió el agua. Medio día secando la ropa junto a la bomba vieja.".into());
        dialogo.decir("Narrador", "Hasta el cuello.");
        if !sabe {
            dialogo.decir("Mara", "Debajo no se pasa. Sécate y ven.");
        }
        return;
    }
    let gesto = galerias.gesto(&perfil.cuerpo, &agua, &bomba, &balsa, sabe);
    perfil.pista_de_region = gesto.map(|g| g.pista(galerias.agua_alta()));
    // Sin nada que hacer, lo que haya en la pared se mira de cerca. Un
    // secreto de sala va antes: lo anota la grieta.
    if gesto.is_none() && perfil.secreto_a_mano().is_none() {
        let agua_baja = !galerias.agua_alta();
        let a_mano = perfil
            .escenario
            .lectura_a_mano(&perfil.cuerpo, agua_baja)
            .map(|(i, l)| (i, l.lineas.clone()));
        if let Some((i, lineas)) = a_mano {
            perfil.pista_de_region = Some("E  mirar de cerca");
            if pulsadas.una(KeyCode::KeyE) && !lineas.is_empty() {
                if galerias.leidas.len() <= i {
                    galerias.leidas.resize(i + 1, 0);
                }
                let vez = galerias.leidas[i] as usize;
                galerias.leidas[i] += 1;
                dialogo.decir("Narrador", &lineas[vez % lineas.len()]);
            }
            return;
        }
    }
    if !pulsadas.una(KeyCode::KeyE) {
        return;
    }
    match gesto {
        Some(Gesto::AprenderDeMara) => {
            juego
                .partida
                .mundo
                .habilidades
                .insert(LEER_EL_AGUA.to_owned());
            dialogo.decir(
                "Mara",
                "No mires el agua. Mira la pared: la mancha dice hasta dónde sube. La bomba vieja todavía obedece a quien la escucha.",
            );
            bitacora.anotar(
                "Mara me enseñó a leer el agua: la mancha de la pared dice hasta dónde sube, y la bomba vieja la sube y la baja.".into(),
            );
        }
        Some(Gesto::HablarConMara) => {
            let linea = if galerias.visitas > 0 {
                "Ya empezó la condensación. Con el agua así, la balsa cruza. Súbete y empuja."
            } else if galerias.agua_alta() {
                "Dale a la bomba, las veces que haga falta. Lo que aguanta te lo dice la mancha."
            } else {
                "Ya baja. Cruza cuando no te pase de la rodilla."
            };
            dialogo.decir("Mara", linea);
        }
        Some(Gesto::Bomba) => {
            galerias.bombear();
        }
        Some(Gesto::BombaSinSaber) => {
            if !galerias.bomba_dicho {
                galerias.bomba_dicho = true;
                bitacora.anotar(
                    "Una bomba vieja. No sé cuándo sube el agua ni cuándo baja. No la toco.".into(),
                );
            }
            dialogo.decir("Narrador", "No sé leer esta agua. Alguien de aquí sabrá.");
        }
        Some(Gesto::Cruzar) => {
            galerias.a_bordo = true;
            galerias.balsa_meta = if galerias.balsa < 0.5 { 1.0 } else { 0.0 };
        }
        None => {}
    }
}

// --- lo que se ve ------------------------------------------------------------

#[derive(Component)]
struct AguaAlta;
#[derive(Component)]
struct AguaBaja;
#[derive(Component)]
struct Palanca;
#[derive(Component)]
struct BalsaDeMara;
#[derive(Component)]
struct ManoDeLaCamara;

fn crear(
    mut commands: Commands,
    assets: Res<AssetServer>,
    perfil: Res<Perfil>,
    mut reposos: ResMut<crate::reposo::Reposos>,
    mut imagenes: ResMut<Assets<Image>>,
    grupos: Query<(Entity, &DeRegion)>,
) {
    let Some((grupo, _)) = grupos.iter().find(|(_, r)| r.0 == GALERIAS) else {
        return;
    };
    let capa = |nombre: &str| {
        Sprite::from_image(assets.load(format!("arte/valle/galerias_viejas/{nombre}.png")))
    };
    let e = perfil.escenario_de(GALERIAS);
    commands.entity(grupo).with_children(|n| {
        // El secreto de sala, con el dibujo de arte.
        let piezas = yssa_core::reposo::Secretos::leer(include_str!(
            "../../../assets/arte/secretos/secretos.ron"
        ))
        .expect("secretos.ron de arte");
        for s in &e.secretos {
            let (x, y) = s.pieza.unwrap_or(s.sitio);
            if let Some(p) = piezas.pieza(&s.id) {
                n.spawn((
                    Sprite::from_image(assets.load(format!("arte/secretos/{}", p.archivo))),
                    bevy::sprite::Anchor(Vec2::new(
                        p.ancla.0 as f32 / p.ancho as f32 - 0.5,
                        0.5 - p.ancla.1 as f32 / p.alto as f32,
                    )),
                    Transform::from_xyz(x - e.ancho / 2.0, y - e.alto / 2.0, 2.45),
                ));
            }
        }
        n.spawn((
            capa("capa_2e_agua_baja"),
            Transform::from_xyz(0.0, 0.0, 2.3),
            AguaBaja,
        ));
        n.spawn((
            capa("capa_2e_agua_alta"),
            Transform::from_xyz(0.0, 0.0, 2.31),
            AguaAlta,
        ));
        n.spawn((
            capa("capa_2f_bomba_palanca"),
            Transform::from_xyz(0.0, 0.0, 2.2),
            Palanca,
        ));
        n.spawn((
            capa("capa_2g_balsa"),
            Transform::from_xyz(0.0, 0.0, 2.4),
            BalsaDeMara,
        ));
        n.spawn((
            capa("capa_2h_mano_camara"),
            Transform::from_xyz(0.0, 0.0, 2.15),
            ManoDeLaCamara,
        ));
        n.spawn((
            Sprite {
                image: imagenes.add(pintar_la_oscuridad()),
                custom_size: Some(Vec2::splat(4000.0)),
                ..default()
            },
            Transform::from_xyz(0.0, 0.0, 6.0),
            Oscuridad,
        ));
        // Mara, en la orilla de la bomba, mirando hacia quien llega.
        if let Some((mut dibujo, ancla, reposo)) =
            reposos.dibujo(&assets, "mara", crate::reposo::Vista::Perfil)
        {
            dibujo.flip_x = true;
            n.spawn((
                dibujo,
                ancla,
                reposo,
                Transform::from_xyz(MARA.0 - e.ancho / 2.0, MARA.1 - e.alto / 2.0, 2.9)
                    .with_scale(Vec3::splat(crate::reposo::ESCALA_DE_PERFIL)),
            ));
        }
    });
}

/// Segundos que tarda en irse el papel en blanco de secarse.
const SE_VA_EL_PAPEL: f32 = 1.6;

// --- la oscuridad ----------------------------------------------------------

/// La oscuridad de las galerías: un paño oscuro con un claro alrededor
/// del narrador, tan ancho como alumbre lo que lleva.
#[derive(Component)]
struct Oscuridad;
/// El claro ocupa esta parte del medio lado del paño: así el paño, que
/// sigue al narrador, tapa siempre toda la pantalla.
const CLARO: f32 = 1.0 / 12.0;
const LADO_DEL_PAÑO: u32 = 384;
/// Por encima de esta altura entra la luz de la boca.
const LUZ_DE_LA_BOCA: (f32, f32) = (720.0, 900.0);
const NEGRURA: f32 = 0.94;

/// Cuántos px del dibujo alumbra lo que lleva el narrador: sin lámpara,
/// casi nada; con la lámpara, un buen trecho; con la vela de Orla (tras la
/// primera visita a la bóveda), lo que le quede de cera.
fn radio_de_luz(lampara: bool, vela: Option<f32>) -> f32 {
    match (lampara, vela) {
        (_, Some(v)) => 130.0 + 190.0 * v.clamp(0.0, 1.0),
        (true, None) => 320.0,
        (false, None) => 110.0,
    }
}

/// Lo que alumbra una vela hecha por el narrador (`oficio.ron`).
const LUZ_DE_UNA_VELA: f32 = 230.0;

/// ¿Lleva encima una vela de las suyas?
pub(crate) fn lleva_vela(mundo: &yssa_core::guion::Mundo) -> bool {
    yssa_core::oficio::lleva(mundo, "vela") > 0
}

/// ¿Tiene con qué alumbrarse ahí dentro?
pub(crate) fn tiene_luz(mundo: &yssa_core::guion::Mundo) -> bool {
    mundo.habilidades.contains(LAMPARA) || lleva_vela(mundo)
}

/// Cuánta oscuridad hay a la altura `y`: junto a la boca entra el día.
fn negrura_a(y: f32) -> f32 {
    let (abajo, arriba) = LUZ_DE_LA_BOCA;
    NEGRURA * (1.0 - ((y - abajo) / (arriba - abajo)).clamp(0.0, 1.0))
}

/// El paño: transparente en el centro y oscuro, de un pardo caliente,
/// fuera del claro, con el borde muy difuminado.
fn pintar_la_oscuridad() -> Image {
    use bevy::asset::RenderAssetUsages;
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    let n = LADO_DEL_PAÑO;
    let medio = n as f32 / 2.0;
    let mut datos = Vec::with_capacity((n * n * 4) as usize);
    for y in 0..n {
        for x in 0..n {
            let r = Vec2::new(x as f32 + 0.5 - medio, y as f32 + 0.5 - medio).length() / medio;
            let t = ((r - CLARO * 0.35) / (CLARO * 0.9)).clamp(0.0, 1.0);
            let alfa = t * t * (3.0 - 2.0 * t);
            datos.extend_from_slice(&[26, 18, 14, (alfa * 255.0) as u8]);
        }
    }
    let mut imagen = Image::new(
        Extent3d {
            width: n,
            height: n,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        datos,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    imagen.sampler = bevy::image::ImageSampler::linear();
    imagen
}

/// La palanca está dibujada vertical en una capa del tamaño del dibujo:
/// para girarla sobre su eje hay que mover la capa entera.
fn girada_sobre(eje: Vec2, angulo: f32, z: f32) -> Transform {
    let giro = Quat::from_rotation_z(angulo);
    let movido = giro * eje.extend(0.0);
    Transform {
        translation: Vec3::new(eje.x - movido.x, eje.y - movido.y, z),
        rotation: giro,
        ..default()
    }
}

fn dibujar(
    time: Res<Time>,
    perfil: Res<Perfil>,
    galerias: Res<Galerias>,
    movimiento: Res<crate::interfaz::Movimiento>,
    mut alta: Query<&mut Sprite, (With<AguaAlta>, Without<AguaBaja>, Without<ManoDeLaCamara>)>,
    mut baja: Query<&mut Sprite, (With<AguaBaja>, Without<AguaAlta>, Without<ManoDeLaCamara>)>,
    mut mano: Query<&mut Sprite, (With<ManoDeLaCamara>, Without<AguaAlta>, Without<AguaBaja>)>,
    mut palanca: Query<&mut Transform, (With<Palanca>, Without<BalsaDeMara>)>,
    mut balsa_dibujo: Query<
        &mut Transform,
        (With<BalsaDeMara>, Without<Palanca>, Without<Oscuridad>),
    >,
    juego: Res<Juego>,
    boveda: Res<crate::boveda::MirarLaLuz>,
    mut oscuridad: Query<
        (&mut Transform, &mut Sprite),
        (
            With<Oscuridad>,
            Without<Palanca>,
            Without<BalsaDeMara>,
            Without<AguaAlta>,
            Without<AguaBaja>,
            Without<ManoDeLaCamara>,
            Without<crate::grieta::PrimerPlano>,
        ),
    >,
    mut primer_plano: Query<
        (&mut Sprite, &ChildOf),
        (
            With<crate::grieta::PrimerPlano>,
            Without<Oscuridad>,
            Without<AguaAlta>,
            Without<AguaBaja>,
            Without<ManoDeLaCamara>,
        ),
    >,
    grupos: Query<&DeRegion>,
) {
    if !perfil.activo || perfil.cual() != GALERIAS {
        return;
    }
    // La oscuridad sigue al narrador; el claro es lo que alumbra.
    if let Ok((mut t, mut paño)) = oscuridad.single_mut() {
        let e = &perfil.escenario;
        let c = &perfil.cuerpo;
        let radio = radio_de_luz(
            juego.partida.mundo.habilidades.contains(LAMPARA),
            boveda.vela(),
        )
        .max(if lleva_vela(&juego.partida.mundo) {
            LUZ_DE_UNA_VELA
        } else {
            0.0
        });
        t.translation.x = c.x - e.ancho / 2.0;
        t.translation.y = c.y + e.andar.alto * 0.6 - e.alto / 2.0;
        let lado = Vec2::splat(2.0 * radio / CLARO);
        if paño.custom_size != Some(lado) {
            paño.custom_size = Some(lado);
        }
        paño.color.set_alpha(negrura_a(c.y));
    }
    // El entibado de primer plano corre más que el dibujo y, cerca de los
    // dos extremos, se pone delante del narrador, de la boca y del hueco
    // de la cámara: allí se aclara.
    for (mut frente, padre) in &mut primer_plano {
        if grupos.get(padre.parent()).is_ok_and(|r| r.0 == GALERIAS) {
            let c = &perfil.cuerpo;
            let quiere = if c.y > 700.0 || c.x < 420.0 || c.x > 1500.0 {
                0.25
            } else {
                1.0
            };
            let ahora = frente.color.alpha();
            let k = (6.0 * time.delta_secs()).min(1.0);
            frente.color.set_alpha(ahora + (quiere - ahora) * k);
        }
    }
    let e = &perfil.escenario;
    let (Some(agua), Some(bomba), Some(balsa)) = (e.agua, e.bomba, e.balsa) else {
        return;
    };
    // El agua pasa de un dibujo al otro.
    if let Ok(mut s) = alta.single_mut() {
        s.color.set_alpha(galerias.agua);
    }
    if let Ok(mut s) = baja.single_mut() {
        s.color.set_alpha(1.0 - galerias.agua * 0.999);
    }
    // La palanca: −0,9 rad con el agua baja y +0,9 con la alta (medidas de
    // arte, con la y de la imagen hacia abajo: aquí cambia el signo).
    if let Ok(mut t) = palanca.single_mut() {
        let eje = Vec2::new(bomba.eje.0 - e.ancho / 2.0, bomba.eje.1 - e.alto / 2.0);
        *t = girada_sobre(eje, -(galerias.agua * 1.8 - 0.9) + galerias.vaiven(), 2.2);
    }
    // La balsa está dibujada amarrada sobre el agua alta: se mueve a lo
    // largo y baja con el agua.
    if let Ok(mut t) = balsa_dibujo.single_mut() {
        t.translation.x = centro_de_la_balsa(&agua, &balsa, galerias.balsa) - balsa.x;
        t.translation.y = agua.superficie(galerias.agua) - agua.alta;
    }
    // La mano ocre junto a la cámara late como señal.
    if let Ok(mut s) = mano.single_mut() {
        let late = if movimiento.reducido {
            1.0
        } else {
            0.8 + 0.2 * (time.elapsed_secs() * 2.2).sin()
        };
        s.color.set_alpha(late);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use yssa_core::perfil::leer_escenario;

    fn piezas() -> (Agua, Bomba, Balsa) {
        let e = leer_escenario(include_str!("../../../assets/mundo/galerias_viejas.ron")).unwrap();
        (e.agua.unwrap(), e.bomba.unwrap(), e.balsa.unwrap())
    }

    fn de_pie(x: f32, y: f32) -> Cuerpo {
        let mut c = Cuerpo::en(x, y);
        c.en_suelo = true;
        c
    }

    #[test]
    fn a_oscuras_se_ve_lo_que_alumbra_lo_que_se_lleva() {
        // Sin lámpara casi nada; con ella, un buen trecho; con la vela de
        // Orla, cada vez menos.
        assert!(radio_de_luz(false, None) < radio_de_luz(true, None) / 2.0);
        assert!(radio_de_luz(true, Some(1.0)) >= radio_de_luz(true, None));
        assert!(radio_de_luz(true, Some(0.2)) < radio_de_luz(true, Some(0.8)));
        assert!(radio_de_luz(true, Some(0.0)) > radio_de_luz(false, None));
        // Junto a la boca entra el día; abajo, la negrura entera.
        assert_eq!(negrura_a(965.0), 0.0);
        assert_eq!(negrura_a(46.0), NEGRURA);
        // El paño es transparente en el centro y oscuro en el borde.
        let paño = pintar_la_oscuridad();
        let datos = paño.data.as_ref().unwrap();
        let n = LADO_DEL_PAÑO as usize;
        assert_eq!(datos[(n / 2 * n + n / 2) * 4 + 3], 0);
        assert_eq!(datos[3], 255);
        assert_eq!(datos[(n / 2 * n + n - 1) * 4 + 3], 255);
    }

    #[test]
    fn mara_ensena_y_solo_entonces_obedece_la_bomba() {
        let (agua, bomba, balsa) = piezas();
        let g = Galerias::default();
        let junto_a_mara = de_pie(MARA.0 + 20.0, MARA.1);
        let junto_a_la_bomba = de_pie(bomba.x, bomba.y);
        assert_eq!(
            g.gesto(&junto_a_mara, &agua, &bomba, &balsa, false),
            Some(Gesto::AprenderDeMara)
        );
        assert_eq!(
            g.gesto(&junto_a_la_bomba, &agua, &bomba, &balsa, false),
            Some(Gesto::BombaSinSaber)
        );
        assert_eq!(
            g.gesto(&junto_a_la_bomba, &agua, &bomba, &balsa, true),
            Some(Gesto::Bomba)
        );
        // Mara y la bomba no se pisan el gesto.
        assert!((MARA.0 - bomba.x).abs() > 34.0 + 60.0);
        // En el aire no hay gesto.
        let mut saltando = junto_a_la_bomba;
        saltando.en_suelo = false;
        assert_eq!(g.gesto(&saltando, &agua, &bomba, &balsa, true), None);
    }

    #[test]
    fn el_agua_baja_con_la_bomba_y_tarda() {
        let mut g = Galerias::default();
        assert!(g.agua_alta());
        // Un golpe la baja un tercio y ahí se queda; otro golpe no la sube.
        g.bombear();
        assert!(g.vaiven().abs() < 1e-4);
        g.pasar(VAIVEN_S / 2.0);
        assert!(g.vaiven() > 0.3);
        g.pasar(TARDA_EL_AGUA);
        assert!((g.agua - 2.0 / 3.0).abs() < 1e-3);
        g.pasar(AGUANTA_EL_AGUA / 2.0);
        assert!((g.agua - 2.0 / 3.0).abs() < 1e-3);
        g.bombear();
        g.bombear();
        g.pasar(TARDA_EL_AGUA);
        assert_eq!(g.agua, 0.0);
        assert!(!g.agua_alta());
        // Un golpe de más no hace nada raro.
        g.bombear();
        g.pasar(1.0);
        assert_eq!(g.agua, 0.0);
        // Pasado el rato vuelve a subir sola, despacio, hasta la mancha.
        g.pasar(AGUANTA_EL_AGUA + 1.0);
        for _ in 0..((TARDA_EN_VOLVER + TARDA_EL_AGUA) as usize + 2) {
            g.pasar(1.0);
        }
        assert_eq!(g.agua, 1.0);
        assert!(g.agua_alta());
    }

    #[test]
    fn la_balsa_solo_cruza_tras_la_primera_visita_y_con_el_agua_alta() {
        let (agua, bomba, balsa) = piezas();
        let mut g = Galerias::default();
        let en_la_orilla_de_la_camara = de_pie(orilla(&agua, 1.0), bomba.y);
        assert_eq!(
            g.gesto(&en_la_orilla_de_la_camara, &agua, &bomba, &balsa, true),
            None,
            "antes de la primera visita la balsa está amarrada en medio"
        );
        assert!(g.volver_de_la_boveda(), "la primera vuelta se cuenta");
        assert_eq!(
            g.gesto(&en_la_orilla_de_la_camara, &agua, &bomba, &balsa, true),
            Some(Gesto::Cruzar)
        );
        // Cruza con el narrador a bordo y lo deja en la otra orilla.
        g.a_bordo = true;
        g.balsa_meta = 0.0;
        assert!(!g.pasar(TARDA_LA_BALSA / 2.0));
        assert!(g.pasar(TARDA_LA_BALSA));
        assert!(!g.a_bordo);
        assert!(orilla(&agua, g.balsa) < agua.x0);
        assert!(
            !g.volver_de_la_boveda(),
            "las siguientes ya no son la primera"
        );
    }

    #[test]
    fn la_balsa_no_se_sale_del_agua() {
        let (agua, _, balsa) = piezas();
        for t in [0.0, 0.5, 1.0] {
            let x = centro_de_la_balsa(&agua, &balsa, t);
            assert!(x - balsa.ancho / 2.0 > agua.x0 && x + balsa.ancho / 2.0 < agua.x1);
        }
    }

    #[test]
    fn la_palanca_gira_sin_soltarse_de_su_eje() {
        let eje = Vec2::new(-176.0, -422.0);
        for angulo in [-0.9_f32, 0.0, 0.9] {
            let t = girada_sobre(eje, angulo, 2.2);
            let donde = t.transform_point(eje.extend(0.0));
            assert!((donde.truncate() - eje).length() < 1e-3, "{donde}");
        }
    }
}
