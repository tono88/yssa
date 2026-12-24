//! Las grietas, de perfil: se baja por la boca y el Valle se recorre de lado.
//!
//! La boca es el umbral único entre las dos vistas. En el mapa cenital el
//! narrador no se mueve de ella mientras está abajo: sigue «en la grieta»
//! para el reloj, el guion y la mirada. Lo que se ve es el dibujo de perfil
//! de arte, puesto por encima del mapa, y dentro manda la física de
//! `yssa_core::perfil` (gravedad, salto, cuerdas y puentes).

use bevy::prelude::*;
use yssa_core::perfil::{self, Cuerpo, Escenario, Mando};

use crate::camara::Altura;
use crate::valle::{CamaraValle, MapaDelValle, Narrador, Vista, a_mundo, a_px};

pub struct GrietaPlugin;

impl Plugin for GrietaPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Perfil::nuevo())
            .add_systems(Startup, crear)
            .add_systems(
                Update,
                (
                    aviso_del_tramo,
                    pasar_por_la_boca,
                    recordar_la_bajada,
                    aguada,
                    mover.in_set(Paso::Mover),
                    hablar_con_el_maestro,
                    dibujar.in_set(Paso::Dibujar),
                    aclarar_el_frente,
                    dar_vida,
                    mostrar_la_region,
                )
                    .chain()
                    .after(crate::valle::seguir_al_narrador),
            );
    }
}

/// Dónde se cuelgan las reglas propias de una región: después de mover
/// al narrador y antes de pintarlo.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum Paso {
    Mover,
    Dibujar,
}

/// Las regiones de perfil que se juegan, cada una con su boca en el mapa.
const ESCENARIOS: [&str; 2] = [
    include_str!("../../../assets/mundo/grieta_norte.ron"),
    include_str!("../../../assets/mundo/galerias_viejas.ron"),
];
/// La región de las galerías viejas en `Perfil::todos`.
pub const GALERIAS: usize = 1;

/// A qué distancia de la boca, en px del mapa, se puede bajar por ella.
const CERCA_DE_LA_BOCA: f32 = 72.0;
/// La zancada: cualquiera de las dos mayúsculas, o la K para quien juega
/// con una mano en las flechas.
pub const TECLAS_DE_ZANCADA: [KeyCode; 3] =
    [KeyCode::ShiftLeft, KeyCode::ShiftRight, KeyCode::KeyK];
/// Lo que dura la aguada de papel que cambia de vista, en segundos.
const AGUADA_S: f32 = 0.8;
/// Cuánto se acerca la cámara abajo: el narrador tiene que leerse bien.
const ACERCAMIENTO: f32 = 1.5;
pub(crate) const LEJOS_DEL_MAPA: Vec2 = Vec2::new(40_000.0, 0.0);
const PAPEL_GRIETA: Color = Color::srgb(0.941, 0.910, 0.843);

/// Los cuadros de la hoja de perfil de arte, en su orden.
const CUADRO: UVec2 = UVec2::new(200, 300);
const REPOSO: usize = 0;
const CAMINAR: usize = 1;
const SALTAR: usize = CAMINAR + crate::andar::TIEMPOS_DEL_PASO;
const TREPAR: usize = SALTAR + 1;
/// En la hoja, el cuerpo mide 224 px de alto y los pies caen 126 px por
/// debajo del centro del cuadro.
const ALTO_EN_LA_HOJA: f32 = 224.0;
const PIES_EN_LA_HOJA: f32 = 126.0;

/// El estado de la vista de perfil.
#[derive(Resource)]
pub struct Perfil {
    pub activo: bool,
    /// Dentro de la cámara de la grieta: ni se anda ni se pinta el perfil.
    pub en_camara: bool,
    /// Dentro de la cápsula, en primera persona (`capsula`): ni se anda por
    /// el mapa ni se hace nada en él, pero el globo y la ayuda siguen.
    pub en_capsula: bool,
    pub cuerpo: Cuerpo,
    /// La región en la que se está o la última en la que se estuvo.
    pub escenario: Escenario,
    todos: Vec<Escenario>,
    cual: usize,
    /// El nivel tal como está ahora: con o sin las cuerdas de oficio, con
    /// la pasarela rota o rehecha (`sabe`, `rehecha`).
    nivel: perfil::Nivel,
    rehecha: bool,
    /// El narrador ya tiene el saber de esta región (o se está probando).
    sabe: bool,
    /// Ya se dijo que por esa cuerda no sabe bajar.
    avisado: bool,
    a_la_izquierda: bool,
    reloj: f32,
    /// Lo que lleva andado por el suelo, en px: de ahí sale el cuadro del paso.
    andado: f32,
    /// Segundos desde que cayó de pie por última vez.
    desde_que_cayo: f32,
    /// Segundos que lleva de pie sin moverse: pasado un rato, reposa.
    quieto_s: f32,
    /// El último sitio de roca que pisó: ahí vuelve si se cae.
    ultimo_firme: Option<(f32, f32)>,
    /// Desde qué suelo cayó la última vez y cuántas veces seguidas.
    cayo_desde: Option<(i32, i32)>,
    caidas_seguidas: u32,
    ultima_linea_al_caer: Option<usize>,
    /// Ya se soltó de la cuerda de la boca o bajó un trecho: desde
    /// entonces, trepar hasta arriba es salir. Antes no, para que una W
    /// recién llegado no eche a nadie.
    ha_bajado: bool,
    empieza_en_la_camara: bool,
    /// La aguada en curso: segundos que lleva y a qué vista lleva.
    cambio: Option<(f32, bool)>,
    /// Lo que E hace aquí según las reglas propias de la región (el agua
    /// de las galerías); la barra de ayuda lo enseña.
    pub pista_de_region: Option<&'static str>,
    /// Tras un percance (empaparse) no se anda hasta soltar las teclas: así
    /// la tecla mantenida no vuelve a meter al narrador donde estaba.
    pub hasta_soltar: bool,
    /// Lo que E hace aquí con un atajo (argolla, canaleta, portón).
    pub pista_de_atajo: Option<&'static str>,
    /// Al acabar la aguada en curso no se aparece en la boca, sino en esta
    /// región y en este sitio: se viene por un paso o por una salida.
    pub llegada: Option<(usize, (f32, f32))>,
    /// Qué argollas de la región tienen ya cuerda: si cambia, se rehace el
    /// nivel.
    atadas: Vec<bool>,
}

impl Perfil {
    pub(crate) fn nuevo() -> Perfil {
        let todos: Vec<Escenario> = ESCENARIOS
            .iter()
            .map(|texto| perfil::leer_escenario(texto).expect("los escenarios de perfil cargan"))
            .collect();
        let escenario = todos[0].clone();
        Perfil {
            todos,
            cual: 0,
            nivel: escenario.nivel_para(false, false),
            rehecha: false,
            sabe: false,
            avisado: false,
            activo: false,
            en_camara: false,
            en_capsula: false,
            cuerpo: Cuerpo::default(),
            escenario,
            a_la_izquierda: false,
            reloj: 0.0,
            andado: 0.0,
            desde_que_cayo: 9.0,
            quieto_s: 0.0,
            ultimo_firme: None,
            cayo_desde: None,
            caidas_seguidas: 0,
            ultima_linea_al_caer: None,
            ha_bajado: false,
            empieza_en_la_camara: false,
            cambio: None,
            pista_de_region: None,
            hasta_soltar: false,
            pista_de_atajo: None,
            llegada: None,
            atadas: Vec::new(),
        }
    }

    /// ¿Está el narrador del mapa junto a una boca? `px` son px del mapa.
    pub fn boca_cerca(&self, px: (f32, f32)) -> bool {
        self.boca_a_mano(px).is_some()
    }

    /// Cómo se llama la región a cuya boca se llega desde `px` del mapa.
    pub fn region_de_la_boca(&self, px: (f32, f32)) -> Option<&str> {
        self.boca_a_mano(px).map(|i| self.todos[i].region.as_str())
    }

    /// La región a cuya boca se llega desde `px` del mapa.
    fn boca_a_mano(&self, px: (f32, f32)) -> Option<usize> {
        if self.activo {
            return None;
        }
        self.todos.iter().position(|e| {
            let (bx, by) = e.boca_en_el_mapa;
            (px.0 - bx).hypot(px.1 - by) <= CERCA_DE_LA_BOCA
        })
    }

    /// Cambia de región de perfil (antes de bajar por su boca).
    pub(crate) fn ir_a(&mut self, cual: usize) {
        if cual != self.cual {
            self.cual = cual;
            self.atadas.clear();
            self.escenario = self.todos[cual].clone();
            self.nivel = self.escenario.nivel_para(self.sabe, self.rehecha);
            self.ultimo_firme = None;
            self.cayo_desde = None;
        }
    }

    /// El puesto de una región de perfil, por su id del mundo.
    pub fn cual_es(&self, region: &str) -> Option<usize> {
        self.todos.iter().position(|e| e.region == region)
    }

    /// La boca de cada región en el mapa: de qué región es y dónde está.
    pub fn bocas(&self) -> impl Iterator<Item = (&str, (f32, f32))> {
        self.todos
            .iter()
            .map(|e| (e.region.as_str(), e.boca_en_el_mapa))
    }

    /// Cuántas regiones de perfil hay.
    pub fn cuantas(&self) -> usize {
        self.todos.len()
    }

    /// Empieza la aguada que lleva a otro sitio de perfil (o al mismo).
    pub fn pasar_a(&mut self, cual: usize, sitio: (f32, f32)) {
        self.llegada = Some((cual, sitio));
        self.cambio = Some((0.0, true));
    }

    /// En plena aguada: no se toca nada hasta que acabe.
    pub fn ocupado_cambiando(&self) -> bool {
        self.cambio.is_some()
    }

    /// Empieza la aguada de vuelta al mapa.
    pub fn salir_al_mapa(&mut self) {
        self.cambio = Some((0.0, false));
    }

    /// Los datos de una región, esté o no en curso.
    pub fn escenario_de(&self, cual: usize) -> &Escenario {
        &self.todos[cual]
    }

    /// La región de perfil en curso (su puesto en la lista).
    pub fn cual(&self) -> usize {
        self.cual
    }

    /// Para las reglas propias de una región (el agua de las galerías):
    /// mueve al narrador a un sitio, de pie.
    pub fn llevar_a(&mut self, x: f32, y: f32) {
        self.cuerpo = Cuerpo::en(x, y);
        self.cuerpo.en_suelo = true;
    }

    /// Abajo o cambiando de vista: el narrador del mapa no anda.
    pub fn ocupado(&self) -> bool {
        self.activo || self.cambio.is_some()
    }

    /// Delante del hueco de la cámara, pise o no (en pausa, o en el aire,
    /// la física no dice que esté en el suelo).
    pub fn en_el_zocalo(&self) -> bool {
        self.activo && self.escenario.junto_a_la_camara(&self.cuerpo)
    }

    /// ¿Se puede guardar ahora? A mitad de una aguada o dentro de la
    /// cámara, no.
    pub fn a_salvo(&self) -> bool {
        self.cambio.is_none() && !self.en_camara
    }

    /// Si se está abajo, la región y el último suelo firme pisado; quien solo
    /// ha pisado tablas, donde está de pie. Quien aún cuelga de la cuerda de
    /// la boca se guarda arriba, junto a ella.
    pub fn guardar(&self) -> Option<(String, (f32, f32))> {
        let de_pie = self
            .cuerpo
            .en_suelo
            .then_some((self.cuerpo.x, self.cuerpo.y));
        self.activo
            .then_some(self.ultimo_firme.or(de_pie))
            .flatten()
            .map(|sitio| (self.escenario.region.clone(), sitio))
    }

    /// Vuelve al sitio guardado de una región, de pie. Si la región ya no
    /// existe, se queda en el mapa, junto a la boca.
    pub fn retomar(&mut self, region: &str, (x, y): (f32, f32)) {
        let Some(cual) = self.todos.iter().position(|e| e.region == region) else {
            return;
        };
        self.ir_a(cual);
        self.llevar_a(x, y);
        self.activo = true;
        self.ha_bajado = true;
        self.ultimo_firme = Some((x, y));
        self.quieto_s = 0.0;
        self.cambio = None;
    }

    /// Lo que se oye del narrador abajo.
    pub fn oido(&self) -> Pisadas {
        Pisadas {
            en_suelo: self.cuerpo.en_suelo,
            sube: self.cuerpo.vy > 0.0,
            // Cada dos cuadros de la hoja se apoya un pie, o una mano.
            paso: if self.cuerpo.en_cuerda {
                (self.reloj * 2.0) as u32
            } else {
                crate::andar::pisadas(self.andado, self.ciclo_del_paso())
            },
            en_cuerda: self.cuerpo.en_cuerda,
            aguada: self.cambio.is_some(),
        }
    }

    /// De pie junto a la cámara de la grieta.
    pub fn junto_a_la_camara(&self) -> bool {
        self.activo && self.cuerpo.en_suelo && self.escenario.junto_a_la_camara(&self.cuerpo)
    }

    /// De pie junto a quien enseña el saber de la región.
    /// El secreto de sala que el narrador tiene delante.
    pub fn secreto_a_mano(&self) -> Option<&str> {
        (self.activo && !self.en_camara)
            .then(|| self.escenario.secreto_a_mano(&self.cuerpo))
            .flatten()
            .map(|s| s.id.as_str())
    }

    pub fn junto_al_maestro(&self, ya_miro: bool) -> bool {
        self.secreto_a_mano().is_none()
            && self.activo
            && !self.en_camara
            && self.cuerpo.en_suelo
            && self
                .sitio_del_maestro(ya_miro)
                .is_some_and(|s| self.escenario.a_mano(&self.cuerpo, s))
    }

    fn sitio_del_maestro(&self, ya_miro: bool) -> Option<(f32, f32)> {
        let m = self.escenario.maestro.as_ref()?;
        Some(if ya_miro { m.despues } else { m.espera })
    }

    /// Donde se puede volver a subir.
    pub fn en_la_boca(&self) -> bool {
        self.activo && self.escenario.en_la_boca(&self.cuerpo)
    }

    /// La región del mundo que se está recorriendo de perfil.
    pub fn region(&self) -> &str {
        &self.escenario.region
    }

    /// Lo que avanza en un paso entero: algo más que su propia altura.
    fn ciclo_del_paso(&self) -> f32 {
        self.escenario.andar.alto * 1.25
    }

    /// Cuánto se echa hacia delante (en radianes, con signo: positivo hacia
    /// la derecha) y cuánto se encoge al caer.
    fn porte(&self) -> (f32, f32) {
        let c = &self.cuerpo;
        if c.en_cuerda {
            return (0.0, 1.0);
        }
        let paso = c.vx.abs() / self.escenario.andar.velocidad.max(1.0);
        let echado = crate::andar::echado(paso, c.zancada_s > 0.0);
        (
            echado * c.vx.signum(),
            crate::andar::encogido(self.desde_que_cayo),
        )
    }

    fn cuadro(&self) -> usize {
        let c = &self.cuerpo;
        if c.en_cuerda {
            TREPAR + (self.reloj * 4.0) as usize % 2
        } else if !c.en_suelo {
            SALTAR
        } else if c.vx.abs() > 1.0 {
            CAMINAR
                + crate::andar::cuadro_del_paso(
                    self.andado,
                    self.ciclo_del_paso(),
                    crate::andar::TIEMPOS_DEL_PASO,
                )
        } else {
            REPOSO
        }
    }
}

/// Cómo se mueve el narrador abajo, para ponerle sonido.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Pisadas {
    pub en_suelo: bool,
    pub sube: bool,
    pub paso: u32,
    pub en_cuerda: bool,
    pub aguada: bool,
}

/// Lo que pinta la grieta: todo cuelga de aquí y se oculta al salir.
#[derive(Component)]
pub(crate) struct Escena;
/// Lo que solo se pinta en una región de perfil (su puesto en la lista).
#[derive(Component)]
pub struct DeRegion(pub usize);
#[derive(Component)]
pub(crate) struct NarradorDePerfil;
/// El narrador cuando lleva un rato quieto: respira y hace sus gestos, los
/// mismos en todas partes.
#[derive(Component)]
struct NarradorEnReposo;
/// Lo más cerca que se le habla al maestro, en px del dibujo.
const DISTANCIA_DE_HABLAR: f32 = 46.0;
/// Cuánto tarda en pasar de la pose de la hoja a reposar.
const TARDA_EN_REPOSAR: f32 = 0.6;
/// El primer plano de una región, para aclararlo cuando tapa al narrador.
#[derive(Component)]
pub(crate) struct PrimerPlano;
/// Lo que queda del primer plano mientras tapa a alguien.
const FRENTE_ACLARADO: f32 = 0.25;
/// Una capa que se mueve a otro ritmo que el plano de juego.
#[derive(Component)]
struct Capa(f32);
#[derive(Component)]
struct Aguada;
/// Quien enseña el saber de la región (Joel, en las grietas del norte).
#[derive(Component)]
struct MaestroDePerfil;
/// Una capa que solo se ve antes (false) o después (true) de que el
/// narrador vuelva de la cámara: la pasarela rota, la rehecha, las huellas.
#[derive(Component)]
struct TrasLaVuelta(bool);

/// ¿Se pidió el tramo de la terraza? `?tramo=terraza` empieza junto a la
/// boca con lo que el narrador llevaría a esas alturas del círculo 1 (el
/// captador y el aviso de Emil), pero sin el saber de Joel: así se juega
/// el recorrido entero sin el modo de pruebas.
pub fn tramo_de_la_terraza() -> bool {
    crate::valle::parametro("tramo").as_deref() == Some("terraza")
}

/// `?tramo=mano_ocre`: el segundo tramo, las galerías viejas y su cámara.
pub fn tramo_de_la_mano_ocre() -> bool {
    crate::valle::parametro("tramo").as_deref() == Some("mano_ocre")
}

/// Cada región de perfil enseña solo lo suyo.
fn mostrar_la_region(perfil: Res<Perfil>, mut grupos: Query<(&DeRegion, &mut Visibility)>) {
    for (region, mut v) in &mut grupos {
        let quiere = if region.0 == perfil.cual {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *v != quiere {
            *v = quiere;
        }
    }
}

/// El aviso de Emil (círculo 1) abre el tramo de la terraza. Se dice en
/// cuanto el jugador toca la primera tecla y no hay apertura ni balance
/// delante: dicho al arrancar, pasaba mientras la página cargaba y nadie lo
/// leía.
fn aviso_del_tramo(
    teclado: Res<ButtonInput<KeyCode>>,
    vista: Res<crate::valle::Vista>,
    paneles: Res<crate::valle::Paneles>,
    guardado: Res<crate::guardado::Guardado>,
    mut dialogo: ResMut<crate::valle::Dialogo>,
    mut ya_juega: Local<bool>,
    mut dicho: Local<bool>,
) {
    // Quien retoma la partida ya lo leyó.
    if *dicho || guardado.retomada || !tramo_de_la_terraza() {
        return;
    }
    // Un cuadro después de la primera tecla: así esa pulsación (un Enter,
    // por ejemplo) no se lo salta.
    if *ya_juega && !crate::valle::leyendo_balance(&vista, &paneles) {
        *dicho = true;
        dialogo.decir_primero(
            "Emil",
            "Llegó un árbol nuevo al borde norte. Solo. Grande. Avisa a Joel.",
        );
    }
    *ya_juega |= teclado.get_just_pressed().next().is_some();
}

/// Lo que anota el narrador al fallar un salto y volver al último suelo
/// firme. Líneas del guion (fuente Nuevo); la de Joel solo vale en las
/// grietas, que es donde está esto.
const AL_CAER: [&str; 4] = [
    "Medí mal. Otra vez.",
    "La pared no tiene prisa. Yo tampoco.",
    "Joel diría que el paso estaba un nudo más allá.",
    "De pie. Después lo explico.",
];

/// Qué línea toca: se alternan sin repetir la misma dos veces seguidas y, a
/// la tercera caída en el mismo sitio, silencio (que el juego no comente).
fn linea_al_caer(seguidas_en_el_sitio: u32, ultima: Option<usize>) -> Option<usize> {
    (seguidas_en_el_sitio < 3).then(|| ultima.map_or(0, |i| (i + 1) % AL_CAER.len()))
}

/// Los guiones donde viven los secretos de sala de las regiones de perfil.
const GUIONES_CON_SECRETOS: [&str; 2] = [
    include_str!("../../../assets/guion/circulo_0.ron"),
    include_str!("../../../assets/guion/circulo_1.ron"),
];

/// Lo que se ve en un secreto de sala: el texto del guion.
fn texto_del_secreto(id: &str) -> Option<String> {
    GUIONES_CON_SECRETOS.iter().find_map(|texto| {
        yssa_core::guion::leer(texto)
            .ok()?
            .descubrimientos
            .into_iter()
            .find(|d| d.id == id)
            .map(|d| d.que)
    })
}

/// Lo que dice Joel, según lo que ya pasó. Líneas del guion (fuente Nuevo,
/// salvo «Está en la pared», que es del libro): habla corto, de paredes, y
/// nunca pregunta qué viste.
fn dice_el_maestro(
    sabia: bool,
    resultado: Option<yssa_core::trapo::Resultado>,
) -> Vec<&'static str> {
    match (sabia, resultado) {
        (false, _) => vec![
            "Está en la pared. Cada nudo lo dejó alguien que pasó antes.",
            "Átate a mi cuerda. Hasta la terraza alta yo no llego: el aire pesa distinto. Mira tú. Yo reviso las rutas.",
        ],
        (true, None) => vec!["Allá se siente antes de verse. Baja y mira."],
        (true, Some(r)) if r.atrapados == 0 && r.falsas == 0 => {
            vec!["Salieron a tiempo. No te pregunto qué viste. Yo sé de paredes."]
        }
        (true, Some(r)) if r.atrapados == 0 => vec![
            "Salieron todos. Algunos dejaron la olla en el fuego por nada. Mañana me lo cobran a mí.",
        ],
        (true, Some(r)) if r.avisadas == 0 => {
            vec!["Los sacamos uno por uno. Están vivos. No oyeron nada hasta tenerlo encima."]
        }
        (true, Some(_)) => {
            vec!["Los sacamos uno por uno. Están vivos. Faltó una ruta por avisar."]
        }
    }
}
/// Las lianas, que se mecen.
#[derive(Component)]
struct Liana;
/// Una luciérnaga del hueco: por dónde ronda (px del dibujo) y su desfase.
#[derive(Component)]
struct Luciernaga(Vec2, f32);

/// Por dónde rondan las luciérnagas, en px del dibujo: el hueco entre las
/// dos paredes, lejos de las cuerdas para no confundirse con ellas.
const LUCIERNAGAS: [(f32, f32); 9] = [
    (760.0, 880.0),
    (1080.0, 820.0),
    (820.0, 660.0),
    (1130.0, 590.0),
    (700.0, 470.0),
    (1010.0, 430.0),
    (860.0, 300.0),
    (1150.0, 250.0),
    (740.0, 170.0),
];

/// Dónde está una luciérnaga y qué cuadro enseña en un momento dado.
fn luciernaga(base: Vec2, fase: f32, t: f32) -> (Vec2, usize) {
    let ronda = Vec2::new(
        (t * 0.31 + fase).sin() * 46.0 + (t * 0.83 + fase * 2.0).sin() * 9.0,
        (t * 0.23 + fase * 1.7).cos() * 30.0,
    );
    (base + ronda, ((t * 2.5 + fase) as usize) % 4)
}

pub(crate) fn crear(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mapa: Res<MapaDelValle>,
    perfil: Res<Perfil>,
    mut reposos: ResMut<crate::reposo::Reposos>,
    mut atlas: ResMut<Assets<TextureAtlasLayout>>,
    mut juego: ResMut<crate::valle::Juego>,
    mut bitacora: ResMut<crate::valle::Bitacora>,
) {
    if tramo_de_la_mano_ocre() {
        // El tramo empieza con la lámpara y el saber de los legajos; el
        // saber del agua lo da Mara dentro.
        let m = &mut juego.partida.mundo;
        m.habilidades.insert("lampara".into());
        m.habilidades.insert("leer_legajos".into());
        bitacora.anotar(
            "Un legajo de Ilse nombra una mano pintada al fondo de las galerías viejas, detrás del nivel que se seca. Mara anda ahí dentro."
                .into(),
        );
    }
    if tramo_de_la_terraza() {
        let m = &mut juego.partida.mundo;
        m.habilidades.insert("captador".into());
        m.hechos.insert("ev_arbol_solitario".into());
        // A estas alturas la medición de los sábados con Ari ya existe: si
        // el narrador se queda mirando, la paga.
        m.promesas.insert(
            "sabado_medir".into(),
            "Sábado, terreno, medición (cada semana)".into(),
        );
        bitacora.anotar("Joel está abajo, en la grieta. La boca queda a un paso.".into());
    }
    let e = &perfil.todos[0];
    let piezas = yssa_core::reposo::Secretos::leer(include_str!(
        "../../../assets/arte/secretos/secretos.ron"
    ))
    .expect("secretos.ron de arte");
    // El dibujo va lejos del mapa, fuera de su encuadre: así, mientras se
    // está abajo, el motor no pinta las capas del mapa que no se ven.
    let centro = LEJOS_DEL_MAPA;
    // De px del dibujo (origen abajo a la izquierda) a la escena.
    let sitio = |x: f32, y: f32, z: f32| Vec3::new(x - e.ancho / 2.0, y - e.alto / 2.0, z);
    let capa = |nombre: &str| {
        Sprite::from_image(assets.load(format!("arte/valle/grietas_del_norte/{nombre}.png")))
    };
    let raiz = commands
        .spawn((
            Transform::from_translation(centro.extend(500.0)),
            Visibility::Hidden,
            Escena,
        ))
        .with_children(|n| {
            // Papel de sobra alrededor: nunca se ve el mapa por los lados.
            n.spawn((
                Sprite::from_color(PAPEL_GRIETA, Vec2::new(e.ancho * 3.0, e.alto * 3.0)),
                Transform::from_xyz(0.0, 0.0, 0.0),
            ));
            // El narrador es el mismo en todas las regiones.
            n.spawn((
                Sprite::from_atlas_image(
                    assets.load("arte/valle/narrador_perfil/narrador_perfil_hoja12_200x300.png"),
                    TextureAtlas {
                        layout: atlas.add(TextureAtlasLayout::from_grid(
                            CUADRO,
                            crate::andar::CELDAS_DE_LA_HOJA,
                            1,
                            None,
                            None,
                        )),
                        index: REPOSO,
                    },
                ),
                Transform::from_xyz(0.0, 0.0, 3.0),
                NarradorDePerfil,
            ));
            if let Some(dibujo) = reposos.dibujo(&assets, "narrador", crate::reposo::Vista::Perfil)
            {
                n.spawn((
                    dibujo,
                    Transform::from_xyz(0.0, 0.0, 3.0)
                        .with_scale(Vec3::splat(crate::reposo::ESCALA_DE_PERFIL)),
                    Visibility::Hidden,
                    NarradorEnReposo,
                ));
            }
        })
        .id();
    // Las grietas del norte.
    commands
        .spawn((
            Transform::default(),
            Visibility::Inherited,
            DeRegion(0),
            ChildOf(raiz),
        ))
        .with_children(|n| {
            n.spawn((
                capa("capa_1_fondo"),
                Transform::from_xyz(0.0, 0.0, 1.0),
                Capa(0.5),
            ));
            n.spawn((capa("capa_2_juego"), Transform::from_xyz(0.0, 0.0, 2.0)));
            // La pasarela de la cámara, rota al llegar; al volver, rehecha y
            // con las huellas de quien pasó mientras tanto.
            for (nombre, despues) in [
                ("capa_2d_pasarela_rota", false),
                ("capa_2d_pasarela_rehecha", true),
                ("capa_2d_huella_nudo", true),
                ("capa_2d_huella_marcas", true),
            ] {
                n.spawn((
                    capa(nombre),
                    Transform::from_xyz(0.0, 0.0, 2.1),
                    if despues {
                        Visibility::Hidden
                    } else {
                        Visibility::Inherited
                    },
                    TrasLaVuelta(despues),
                ));
            }
            // La cámara, con el ancla abajo al centro, junto a donde se
            // para quien mira por ella.
            if let Some((cx, cy)) = e.camara {
                n.spawn((
                    Sprite {
                        image: assets.load("arte/valle/piezas/camara_natural_perfil.png"),
                        ..default()
                    },
                    bevy::sprite::Anchor::BOTTOM_CENTER,
                    Transform::from_translation(sitio(cx - 4.0, cy - 3.0, 2.2)),
                ));
            }
            // Los secretos de sala, con el dibujo de arte: la pieza fija y,
            // si la tiene, su vida (el perro respira y levanta la oreja).
            for s in &e.secretos {
                let (x, y) = s.pieza.unwrap_or(s.sitio);
                if let Some(p) = piezas.pieza(&s.id) {
                    n.spawn((
                        Sprite::from_image(assets.load(format!("arte/secretos/{}", p.archivo))),
                        bevy::sprite::Anchor(Vec2::new(
                            p.ancla.0 as f32 / p.ancho as f32 - 0.5,
                            0.5 - p.ancla.1 as f32 / p.alto as f32,
                        )),
                        Transform::from_translation(sitio(x, y, 2.45)),
                    ));
                }
                if let Some(vida) = piezas.vida(&s.id) {
                    let clave: &'static str = Box::leak(s.id.clone().into_boxed_str());
                    n.spawn((
                        reposos.dibujo_de_hoja(&assets, clave, "arte/secretos", vida),
                        Transform::from_translation(sitio(x, y, 2.5)),
                    ));
                }
            }
            // Joel, de perfil: la misma hoja, cámara y escala que el narrador.
            if let Some(m) = &e.maestro {
                let pies = Transform::from_translation(sitio(m.espera.0, m.espera.1, 2.9));
                // Mira hacia el torno, por donde llega el narrador. Con las
                // tiras de reposo de arte respira y hace sus gestos; si no
                // las hubiera, la pose quieta de su hoja.
                if let Some((mut dibujo, ancla, reposo)) =
                    reposos.dibujo(&assets, &m.quien, crate::reposo::Vista::Perfil)
                {
                    dibujo.flip_x = true;
                    n.spawn((
                        dibujo,
                        ancla,
                        reposo,
                        pies.with_scale(Vec3::splat(crate::reposo::ESCALA_DE_PERFIL)),
                        MaestroDePerfil,
                    ));
                } else {
                    let mut dibujo = Sprite::from_atlas_image(
                        assets.load(format!(
                            "arte/valle/elenco_perfil/{0}/{0}_perfil_hoja12_200x300.png",
                            m.quien
                        )),
                        TextureAtlas {
                            layout: atlas.add(TextureAtlasLayout::from_grid(
                                CUADRO,
                                crate::andar::CELDAS_DE_LA_HOJA,
                                1,
                                None,
                                None,
                            )),
                            index: REPOSO,
                        },
                    );
                    dibujo.flip_x = true;
                    n.spawn((
                        dibujo,
                        bevy::sprite::Anchor(Vec2::new(0.0, -PIES_EN_LA_HOJA / CUADRO.y as f32)),
                        pies.with_scale(Vec3::splat(e.andar.alto / ALTO_EN_LA_HOJA)),
                        MaestroDePerfil,
                    ));
                }
            }
            // La cuerda del torno pasa por delante de quien trepa por ella.
            n.spawn((capa("capa_2b_torno"), Transform::from_xyz(0.0, 0.0, 3.5)));
            // Vida de fondo: luciérnagas en el hueco y lianas que se mecen.
            let latido = atlas.add(TextureAtlasLayout::from_grid(
                UVec2::splat(64),
                4,
                1,
                None,
                None,
            ));
            for (i, (x, y)) in LUCIERNAGAS.into_iter().enumerate() {
                n.spawn((
                    Sprite::from_atlas_image(
                        assets.load("arte/valle/vida/luciernaga_64.png"),
                        TextureAtlas {
                            layout: latido.clone(),
                            index: i % 4,
                        },
                    ),
                    Transform::from_translation(sitio(x, y, 2.6)).with_scale(Vec3::splat(0.6)),
                    Luciernaga(Vec2::new(x, y), i as f32 * 1.9),
                ));
            }
            n.spawn((
                capa("capa_2c_lianas"),
                Transform::from_xyz(0.0, 0.0, 3.8),
                Capa(1.12),
                Liana,
                PrimerPlano,
            ));
            n.spawn((
                capa("capa_3_frente"),
                Transform::from_xyz(0.0, 0.0, 4.0),
                Capa(1.3),
                PrimerPlano,
            ));
        });

    // Las galerías viejas: las mismas tres capas. Lo que se mueve (agua,
    // palanca, balsa, mano) lo pone y lo anima `galerias`.
    let capa_de = |nombre: &str| {
        Sprite::from_image(assets.load(format!("arte/valle/galerias_viejas/{nombre}.png")))
    };
    commands
        .spawn((
            Transform::default(),
            Visibility::Hidden,
            DeRegion(GALERIAS),
            ChildOf(raiz),
        ))
        .with_children(|n| {
            n.spawn((
                capa_de("capa_1_fondo"),
                Transform::from_xyz(0.0, 0.0, 1.0),
                Capa(0.5),
            ));
            n.spawn((capa_de("capa_2_juego"), Transform::from_xyz(0.0, 0.0, 2.0)));
            n.spawn((
                capa_de("capa_3_frente"),
                Transform::from_xyz(0.0, 0.0, 4.0),
                Capa(1.3),
                PrimerPlano,
            ));
        });

    // Las bocas en el mapa, vistas desde arriba.
    for e in &perfil.todos {
        let boca = a_mundo(&mapa.0, e.boca_en_el_mapa);
        commands.spawn((
            Sprite::from_image(assets.load("arte/valle/piezas/boca_cenital.png")),
            Transform::from_xyz(boca.x, boca.y, 1.6),
        ));
    }

    // La aguada de papel que se lleva una vista y trae la otra.
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        BackgroundColor(PAPEL_GRIETA.with_alpha(0.0)),
        GlobalZIndex(50),
        Aguada,
    ));
}

/// La primera vez que se pisa cada sitio de abajo queda apuntada en la
/// partida: desde entonces el reloj deja de señalar su boca.
fn recordar_la_bajada(perfil: Res<Perfil>, mut juego: ResMut<crate::valle::Juego>) {
    if !perfil.activo {
        return;
    }
    let clave = format!("bajo_{}", perfil.region());
    // Mirar no marca la partida como cambiada; apuntar, sí.
    if juego
        .partida
        .mundo
        .claves
        .get(&clave)
        .is_some_and(|v| *v > 0)
    {
        return;
    }
    juego.partida.mundo.claves.insert(clave, 1);
}

/// Con E junto a la boca se baja; abajo, con E en la boca o trepando hasta
/// arriba del todo, se vuelve al mapa.
fn pasar_por_la_boca(
    pulsadas: Res<crate::teclas::Pulsadas>,
    teclado: Res<ButtonInput<KeyCode>>,
    vista: Res<Vista>,
    altura: Res<Altura>,
    mapa: Res<MapaDelValle>,
    mut narrador: Query<&mut Transform, With<Narrador>>,
    mut perfil: ResMut<Perfil>,
    mut arranque: Local<u8>,
) {
    // Para pruebas: `?perfil=1` (o YSSA_PERFIL=1) empieza ya abajo,
    // `?perfil=camara` empieza abajo y junto a la cámara, y
    // `?inicio=<zona de la boca>` empieza junto a ella. Primero se lleva al
    // narrador a la boca, para que el mapa sepa en qué zona está, y un par
    // de cuadros después, si se pidió, se baja.
    if *arranque < 3 {
        *arranque += 1;
        if *arranque == 1 && tramo_de_la_mano_ocre() {
            perfil.ir_a(GALERIAS);
        }
        let (bx, by) = perfil.escenario.boca_en_el_mapa;
        let pedido = crate::valle::parametro("perfil");
        let junto_a_la_camara = pedido.as_deref() == Some("camara");
        let abajo = junto_a_la_camara || pedido.as_deref() == Some("1");
        let junto = tramo_de_la_terraza()
            || tramo_de_la_mano_ocre()
            || crate::valle::parametro("inicio")
                .is_some_and(|z| mapa.0.zona_en(bx, by).is_some_and(|zona| zona.id == z));
        if *arranque == 1 && (abajo || junto) {
            // Junto a la boca: un paso al sur, si se puede pisar.
            let sitio = if !abajo && mapa.0.caminable(bx, by + 48.0) {
                (bx, by + 48.0)
            } else {
                (bx, by)
            };
            if let Ok(mut n) = narrador.single_mut() {
                let donde = a_mundo(&mapa.0, sitio);
                n.translation.x = donde.x;
                n.translation.y = donde.y;
            }
        } else if *arranque == 3 && abajo {
            perfil.cambio = Some((AGUADA_S / 2.0 - 0.001, true));
            perfil.empieza_en_la_camara = junto_a_la_camara;
        }
        if abajo {
            return;
        }
    }
    if *vista != Vista::Valle || altura.s > 0.0 || perfil.cambio.is_some() || perfil.en_camara {
        return;
    }
    let accion = pulsadas.una(KeyCode::KeyE);
    if perfil.activo {
        let arriba_del_todo = perfil.ha_bajado
            && perfil.cuerpo.en_cuerda
            && perfil.en_la_boca()
            && perfil.cuerpo.y >= perfil.escenario.entrada.1 + 24.0
            && teclado.any_pressed([KeyCode::KeyW, KeyCode::ArrowUp]);
        if (accion && perfil.en_la_boca()) || arriba_del_todo {
            perfil.cambio = Some((0.0, false));
        }
    } else if accion
        && let Some(cual) = narrador
            .single()
            .ok()
            .and_then(|n| perfil.boca_a_mano(a_px(&mapa.0, n.translation.truncate())))
    {
        perfil.ir_a(cual);
        perfil.cambio = Some((0.0, true));
    }
}

fn aguada(
    time: Res<Time>,
    mut perfil: ResMut<Perfil>,
    mut velo: Query<&mut BackgroundColor, With<Aguada>>,
) {
    let Some((antes, destino)) = perfil.cambio else {
        return;
    };
    let t = antes + time.delta_secs().min(0.1);
    // A media aguada, con la pantalla cubierta, se cambia de vista.
    if antes < AGUADA_S / 2.0 && t >= AGUADA_S / 2.0 {
        perfil.activo = destino;
        if let Some((cual, (x, y))) = perfil.llegada.take().filter(|_| destino) {
            // Por un paso o una salida se llega de pie, al otro lado.
            perfil.ir_a(cual);
            perfil.llevar_a(x, y);
            perfil.ha_bajado = true;
            perfil.empieza_en_la_camara = false;
        } else if destino {
            // Se aparece ya agarrado a la cuerda de la boca.
            let (x, y) = perfil.escenario.entrada;
            perfil.cuerpo = Cuerpo {
                en_cuerda: true,
                ..Cuerpo::en(x, y)
            };
            perfil.a_la_izquierda = false;
            perfil.ha_bajado = false;
            // Para pruebas (`?perfil=camara`): de pie junto a la cámara.
            if std::mem::take(&mut perfil.empieza_en_la_camara)
                && let Some((cx, cy)) = perfil.escenario.camara
            {
                perfil.cuerpo = Cuerpo::en(cx + 12.0, cy);
                perfil.ha_bajado = true;
            }
        }
    }
    perfil.cambio = (t < AGUADA_S).then_some((t, destino));
    if let Ok(mut color) = velo.single_mut() {
        color.0 = PAPEL_GRIETA.with_alpha(opacidad_de_la_aguada(t));
    }
}

/// Sube hasta cubrirlo todo a media aguada y se retira.
fn opacidad_de_la_aguada(t: f32) -> f32 {
    let mitad = AGUADA_S / 2.0;
    (1.0 - (t - mitad).abs() / mitad).clamp(0.0, 1.0)
}

fn mover(
    time: Res<Time>,
    teclado: Res<ButtonInput<KeyCode>>,
    pulsadas: Res<crate::teclas::Pulsadas>,
    vista: Res<Vista>,
    altura: Res<Altura>,
    juego: Res<crate::valle::Juego>,
    depurar: Res<crate::valle::Depurar>,
    terraza: Res<crate::terraza::Terraza>,
    mut bitacora: ResMut<crate::valle::Bitacora>,
    mut perfil: ResMut<Perfil>,
) {
    if !perfil.activo || perfil.en_camara || *vista != Vista::Valle || altura.s > 0.0 {
        return;
    }
    let sabe = depurar.0
        || perfil
            .escenario
            .oficio
            .as_ref()
            .is_none_or(|o| juego.partida.mundo.habilidades.contains(o));
    // Quien vuelve de la cámara encuentra la pasarela rehecha.
    let rehecha = terraza.visitada();
    let claves = &juego.partida.mundo.claves;
    let tendida = |id: &str| claves.contains_key(&format!("at_{id}"));
    let atadas: Vec<bool> = perfil
        .escenario
        .argollas
        .iter()
        .map(|a| tendida(&a.id))
        .collect();
    if (sabe, rehecha) != (perfil.sabe, perfil.rehecha) || atadas != perfil.atadas {
        perfil.sabe = sabe;
        perfil.rehecha = rehecha;
        perfil.nivel = perfil.escenario.nivel_para(sabe, rehecha);
        let cuerdas = perfil.escenario.tendidas(&tendida);
        perfil.nivel.cuerdas.extend(cuerdas);
        perfil.atadas = atadas;
    }
    // Lo aprendido fuera vale aquí dentro: la zancada y el apoyo.
    let saberes = &juego.partida.mundo.habilidades;
    let todo = depurar.0 || crate::valle::parametro("saberes").is_some();
    let eje = |menos: [KeyCode; 2], mas: [KeyCode; 2]| {
        f32::from(u8::from(teclado.any_pressed(mas)))
            - f32::from(u8::from(teclado.any_pressed(menos)))
    };
    let lado = eje(
        [KeyCode::KeyA, KeyCode::ArrowLeft],
        [KeyCode::KeyD, KeyCode::ArrowRight],
    );
    perfil.hasta_soltar &= lado != 0.0;
    let lado = if perfil.hasta_soltar { 0.0 } else { lado };
    let mando = Mando {
        lado,
        alto: eje(
            [KeyCode::KeyS, KeyCode::ArrowDown],
            [KeyCode::KeyW, KeyCode::ArrowUp],
        ),
        saltar: pulsadas.una(KeyCode::Space),
        suelta: !teclado.pressed(KeyCode::Space),
        zancada: pulsadas.alguna(&TECLAS_DE_ZANCADA),
        sabe_zancada: todo || saberes.contains("zancada"),
        sabe_apoyo: todo || saberes.contains("apoyo"),
    };
    let dt = time.delta_secs().min(0.1);
    let p = &mut *perfil;
    let (x_antes, en_suelo_antes) = (p.cuerpo.x, p.cuerpo.en_suelo);
    p.nivel
        .avanzar(&mut p.cuerpo, mando, &p.escenario.andar, dt);
    if p.cuerpo.en_suelo {
        p.andado += (p.cuerpo.x - x_antes).abs();
    }
    p.desde_que_cayo = if p.cuerpo.en_suelo && !en_suelo_antes {
        0.0
    } else {
        p.desde_que_cayo + dt
    };
    // Quien no sabe y lo intenta, se entera de por qué no puede.
    let lo_intenta = !p.sabe && mando.alto != 0.0 && p.escenario.cuerda_de_oficio_cerca(&p.cuerpo);
    if lo_intenta && !p.avisado {
        bitacora.anotar(
            "Por esta cuerda baja la gente de la grieta. Joel sabría por cuál nudo empezar. Yo no."
                .into(),
        );
    }
    p.avisado = lo_intenta || (p.avisado && p.escenario.cuerda_de_oficio_cerca(&p.cuerpo));
    // Nadie se pierde por abajo: quien se cae vuelve al último suelo firme
    // que pisó (roca, no tablas), sin repetir la bajada. Si aún no pisó
    // ninguno, la cuerda de la boca lo devuelve arriba.
    if let Some(firme) = p.nivel.suelo_firme(&p.cuerpo, &p.escenario.andar) {
        p.ultimo_firme = Some(firme);
    }
    if p.cuerpo.y < -150.0 {
        p.cuerpo = match p.ultimo_firme {
            Some((x, y)) => {
                // Una línea corta del narrador; si se repite en el mismo
                // sitio, a la tercera ya calla.
                if p.cayo_desde == Some((x as i32 / 40, y as i32 / 40)) {
                    p.caidas_seguidas += 1;
                } else {
                    p.cayo_desde = Some((x as i32 / 40, y as i32 / 40));
                    p.caidas_seguidas = 1;
                }
                if let Some(i) = linea_al_caer(p.caidas_seguidas, p.ultima_linea_al_caer) {
                    p.ultima_linea_al_caer = Some(i);
                    bitacora.anotar(AL_CAER[i].into());
                }
                Cuerpo::en(x, y)
            }
            None => {
                let (x, y) = p.escenario.entrada;
                Cuerpo {
                    en_cuerda: true,
                    ..Cuerpo::en(x, y)
                }
            }
        };
    }
    if mando.lado != 0.0 {
        p.a_la_izquierda = mando.lado < 0.0;
    }
    p.ha_bajado |= !p.cuerpo.en_cuerda || p.cuerpo.y < p.escenario.entrada.1 - 80.0;
    let quieto = p.cuerpo.en_suelo && p.cuerpo.vx.abs() <= 1.0;
    let colgado = p.cuerpo.en_cuerda && mando.alto == 0.0;
    p.reloj = if quieto || colgado { 0.0 } else { p.reloj + dt };
    // Las piernas van con lo que avanza por el suelo.
    if quieto {
        p.andado = 0.0;
    }
    p.quieto_s = if quieto { p.quieto_s + dt } else { 0.0 };
}

/// La vida de fondo de la grieta. Tiene su propio reloj, que se para
/// mientras se está dentro de la cámara o si se pidió sin reposo.
fn dar_vida(
    time: Res<Time>,
    perfil: Res<Perfil>,
    mut lianas: Query<&mut Transform, With<Liana>>,
    mut bichos: Query<(&mut Transform, &mut Sprite, &Luciernaga), Without<Liana>>,
    mut reloj: Local<f32>,
    movimiento: Res<crate::interfaz::Movimiento>,
) {
    if !perfil.activo || perfil.en_camara {
        return;
    }
    // Con «reducir movimiento» las lianas y las luciérnagas se quedan quietas.
    if !movimiento.reducido {
        *reloj += time.delta_secs().min(0.1);
    }
    let t = *reloj;
    let e = &perfil.escenario;
    for mut tr in &mut lianas {
        // Encima del paralaje que ya puso `dibujar`.
        tr.translation.x += (t * 0.7).sin() * 5.0;
        tr.rotation = Quat::from_rotation_z((t * 0.7).sin() * 0.004);
    }
    for (mut tr, mut sprite, l) in &mut bichos {
        let (donde, cuadro) = luciernaga(l.0, l.1, t);
        tr.translation.x = donde.x - e.ancho / 2.0;
        tr.translation.y = donde.y - e.alto / 2.0;
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = cuadro;
        }
    }
}

/// Con E junto a Joel: la primera vez enseña su saber; después dice cómo
/// va lo suyo.
fn hablar_con_el_maestro(
    pulsadas: Res<crate::teclas::Pulsadas>,
    terraza: Res<crate::terraza::Terraza>,
    mut perfil: ResMut<Perfil>,
    mut juego: ResMut<crate::valle::Juego>,
    mut bitacora: ResMut<crate::valle::Bitacora>,
    mut dialogo: ResMut<crate::valle::Dialogo>,
    mut maestro: Query<(&mut Transform, &mut Sprite), With<MaestroDePerfil>>,
    mut capas: Query<(&mut Visibility, &TrasLaVuelta)>,
) {
    let ya_miro = terraza.visitada();
    for (mut v, capa) in &mut capas {
        let quiere = if capa.0 == ya_miro {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *v != quiere {
            *v = quiere;
        }
    }
    // Cuando el narrador ya miró, Joel ha bajado a la terraza de enfrente.
    let sitio = perfil.sitio_del_maestro(ya_miro);
    if let (Some((x, y)), Ok((mut tr, mut dibujo))) = (sitio, maestro.single_mut()) {
        let e = &perfil.escenario;
        tr.translation.x = x - e.ancho / 2.0;
        tr.translation.y = y - e.alto / 2.0;
        // Mira hacia donde esté el narrador.
        let a_la_izquierda = perfil.cuerpo.x <= x;
        if dibujo.flip_x != a_la_izquierda {
            dibujo.flip_x = a_la_izquierda;
        }
    }
    // Un secreto de sala: se mira y queda anotado; nada depende de él.
    if pulsadas.una(KeyCode::KeyE)
        && let Some(id) = perfil.secreto_a_mano().map(str::to_owned)
        && let Some(texto) = texto_del_secreto(&id)
    {
        juego.partida.mundo.hechos.insert(id);
        bitacora.anotar(texto);
        return;
    }
    if !pulsadas.una(KeyCode::KeyE) || !perfil.junto_al_maestro(ya_miro) {
        return;
    }
    // Para hablar no se le pone encima: un paso atrás, de cara a él.
    if let Some((x, _)) = sitio
        && (perfil.cuerpo.x - x).abs() < DISTANCIA_DE_HABLAR
    {
        perfil.cuerpo.x = x - DISTANCIA_DE_HABLAR;
        perfil.a_la_izquierda = false;
    }
    let (Some(m), Some(oficio)) = (&perfil.escenario.maestro, &perfil.escenario.oficio) else {
        return;
    };
    let sabia = !juego.partida.mundo.habilidades.insert(oficio.clone());
    if !sabia {
        bitacora
            .anotar("Joel te enseña a leer las marcas de la pared y te ata a su cuerda.".into());
    }
    let quien = crate::valle::nombre(&m.quien);
    for linea in dice_el_maestro(sabia, terraza.trapo.resultado) {
        dialogo.decir(&quien, linea);
    }
}

/// Hasta dónde puede ir el centro de la cámara sin enseñar más allá del
/// dibujo; si la ventana es mayor que el dibujo, se queda en el centro.
fn encuadre(pies: f32, medio_dibujo: f32, media_vista: f32) -> f32 {
    let margen = (medio_dibujo - media_vista).max(0.0);
    pies.clamp(-margen, margen)
}

fn dibujar(
    perfil: Res<Perfil>,
    altura: Res<Altura>,
    ventana: Query<&Window>,
    mut escena: Query<(&Transform, &mut Visibility), With<Escena>>,
    reposos: Res<crate::reposo::Reposos>,
    mut narrador: Query<
        (&mut Transform, &mut Sprite, &mut Visibility),
        (
            With<NarradorDePerfil>,
            Without<Escena>,
            Without<Capa>,
            Without<NarradorEnReposo>,
        ),
    >,
    mut en_reposo: Query<
        (&mut Transform, &mut Sprite, &mut Visibility),
        (
            With<NarradorEnReposo>,
            Without<NarradorDePerfil>,
            Without<Escena>,
            Without<Capa>,
            Without<CamaraValle>,
        ),
    >,
    mut capas: Query<
        (&mut Transform, &Capa),
        (
            Without<Escena>,
            Without<NarradorDePerfil>,
            Without<NarradorEnReposo>,
        ),
    >,
    mut camara: Query<
        (&mut Transform, &mut Projection),
        (
            With<CamaraValle>,
            Without<Escena>,
            Without<Capa>,
            Without<NarradorDePerfil>,
            Without<NarradorEnReposo>,
        ),
    >,
) {
    let Ok((raiz, mut visible)) = escena.single_mut() else {
        return;
    };
    // Mientras se mira por la cámara, lo que hay bajo la mirada es el mapa.
    // Dentro de la cámara pinta la terraza: la cámara del mapa se va a un
    // sitio vacío para no tapar nada (la interfaz sigue colgando de ella).
    if perfil.en_camara
        && let Ok((mut cam, _)) = camara.single_mut()
    {
        cam.translation.x = -LEJOS_DEL_MAPA.x;
    }
    let se_ve = perfil.activo && !perfil.en_camara && altura.s <= 0.0;
    let quiere = if se_ve {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    if *visible != quiere {
        *visible = quiere;
    }
    if !se_ve {
        return;
    }
    let e = &perfil.escenario;
    let c = &perfil.cuerpo;
    let escala = e.andar.alto / ALTO_EN_LA_HOJA;
    let pies = Vec2::new(c.x - e.ancho / 2.0, c.y - e.alto / 2.0);
    // Tras un momento quieto, el narrador pasa a sus tiras de reposo.
    let reposa = perfil.quieto_s >= TARDA_EN_REPOSAR && !reposos.parado() && !en_reposo.is_empty();
    let ver = |si: bool| {
        if si {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        }
    };
    if let Ok((mut tr, mut sprite, mut v)) = narrador.single_mut() {
        // Se echa hacia donde va y se encoge al caer, sin despegar los pies.
        let (echado, encogido) = perfil.porte();
        let hasta_el_centro = PIES_EN_LA_HOJA * escala * encogido;
        tr.translation.x = pies.x + echado.sin() * hasta_el_centro;
        tr.translation.y = pies.y + echado.cos() * hasta_el_centro;
        tr.scale = Vec3::new(escala, escala * encogido, 1.0);
        tr.rotation = Quat::from_rotation_z(-echado);
        sprite.flip_x = perfil.a_la_izquierda;
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = perfil.cuadro();
        }
        if *v != ver(!reposa) {
            *v = ver(!reposa);
        }
    }
    if let Ok((mut tr, mut sprite, mut v)) = en_reposo.single_mut() {
        tr.translation.x = pies.x;
        tr.translation.y = pies.y;
        if sprite.flip_x != perfil.a_la_izquierda {
            sprite.flip_x = perfil.a_la_izquierda;
        }
        if *v != ver(reposa) {
            *v = ver(reposa);
        }
    }
    let vista = ventana
        .single()
        .map(|v| Vec2::new(v.width(), v.height()))
        .unwrap_or(Vec2::new(1280.0, 800.0))
        / ACERCAMIENTO;
    let mira = Vec2::new(
        encuadre(pies.x, e.ancho / 2.0, vista.x / 2.0),
        encuadre(pies.y + e.andar.alto * 0.6, e.alto / 2.0, vista.y / 2.0),
    );
    if let Ok((mut cam, mut proyeccion)) = camara.single_mut() {
        cam.translation.x = raiz.translation.x + mira.x;
        cam.translation.y = raiz.translation.y + mira.y;
        if let Projection::Orthographic(o) = proyeccion.as_mut() {
            o.scale = 1.0 / ACERCAMIENTO;
        }
    }
    // El fondo se mueve menos que el plano de juego y el frente, más.
    for (mut tr, capa) in &mut capas {
        let desfase = mira * (1.0 - capa.0);
        tr.translation.x = desfase.x;
        tr.translation.y = desfase.y;
    }
}

/// Los puntos del narrador que no se pueden perder de vista, en partes de su
/// alto desde los pies: la cabeza, con sus dos lados, y el pecho.
const NO_SE_PIERDE: [(f32, f32); 5] = [
    (0.0, 0.92),
    (-0.09, 0.88),
    (0.09, 0.88),
    (0.0, 0.8),
    (0.0, 0.6),
];

/// Si un dibujo del tamaño de la región, corrido `desfase` px, deja al
/// narrador detrás. `tinta` da la opacidad del dibujo en un punto suyo, con
/// la y hacia abajo.
fn queda_detras(
    pies: Vec2,
    alto: f32,
    region: Vec2,
    desfase: Vec2,
    tinta: impl Fn(u32, u32) -> f32,
) -> bool {
    NO_SE_PIERDE.iter().any(|&(x, y)| {
        let p = pies + Vec2::new(x, y) * alto - desfase;
        let en_el_dibujo = Vec2::new(p.x, region.y - p.y);
        en_el_dibujo.cmpge(Vec2::ZERO).all()
            && en_el_dibujo.cmplt(region).all()
            && tinta(en_el_dibujo.x as u32, en_el_dibujo.y as u32) > 0.5
    })
}

/// La roca y el entibado del frente corren más que el dibujo y a veces se
/// ponen delante del narrador: mientras le tapan la cabeza, se aclaran.
fn aclarar_el_frente(
    time: Res<Time>,
    perfil: Res<Perfil>,
    imagenes: Res<Assets<Image>>,
    grupos: Query<&DeRegion>,
    mut frentes: Query<(&mut Sprite, &Transform, &ChildOf), With<PrimerPlano>>,
) {
    if !perfil.activo {
        return;
    }
    let e = &perfil.escenario;
    let c = &perfil.cuerpo;
    // En las galerías, cerca de los dos extremos, además están la boca y el
    // hueco de la cámara, que tampoco se tapan.
    let en_un_extremo = perfil.cual == GALERIAS && (c.y > 700.0 || c.x < 420.0 || c.x > 1500.0);
    let k = (6.0 * time.delta_secs()).min(1.0);
    for (mut frente, tr, padre) in &mut frentes {
        if !grupos.get(padre.parent()).is_ok_and(|r| r.0 == perfil.cual) {
            continue;
        }
        let tapa = imagenes.get(&frente.image).is_some_and(|dibujo| {
            queda_detras(
                Vec2::new(c.x, c.y),
                e.andar.alto,
                Vec2::new(e.ancho, e.alto),
                tr.translation.truncate(),
                |x, y| dibujo.get_color_at(x, y).map_or(0.0, |c| c.alpha()),
            )
        });
        let quiere = if tapa || en_un_extremo {
            FRENTE_ACLARADO
        } else {
            1.0
        };
        let ahora = frente.color.alpha();
        if (quiere - ahora).abs() > 0.002 {
            frente.color.set_alpha(ahora + (quiere - ahora) * k);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn al_caer_las_lineas_se_alternan_y_a_la_tercera_en_el_mismo_sitio_calla() {
        assert_eq!(linea_al_caer(1, None), Some(0));
        assert_eq!(linea_al_caer(2, Some(0)), Some(1));
        assert_eq!(linea_al_caer(3, Some(1)), None);
        assert_eq!(linea_al_caer(9, Some(1)), None);
        // En otro sitio vuelve a hablar, con la siguiente, sin repetir.
        let mut ultima = Some(1);
        for _ in 0..8 {
            let i = linea_al_caer(1, ultima).unwrap();
            assert_ne!(Some(i), ultima);
            ultima = Some(i);
        }
        assert!(
            AL_CAER
                .iter()
                .all(|l| !l.chars().any(|c| c.is_ascii_digit()))
        );
    }

    #[test]
    fn cada_secreto_de_la_grieta_tiene_su_texto_en_el_guion() {
        let p = Perfil::nuevo();
        assert!(!p.escenario.secretos.is_empty());
        for s in &p.escenario.secretos {
            let texto = texto_del_secreto(&s.id).unwrap_or_else(|| panic!("{}", s.id));
            assert!(texto.len() > 20, "{texto}");
        }
        assert_eq!(texto_del_secreto("no_existe"), None);
    }

    #[test]
    fn el_frente_se_aclara_solo_cuando_tapa_la_cabeza() {
        let region = Vec2::new(400.0, 300.0);
        // Roca en los cien primeros px, solo por encima de los 150 de alto.
        let roca = |x: u32, y: u32| if x < 100 && y < 150 { 1.0 } else { 0.0 };
        let detras = |pies, desfase| queda_detras(pies, 95.0, region, desfase, roca);
        // La cabeza queda a unos 180 de alto: dentro de la roca.
        assert!(detras(Vec2::new(50.0, 95.0), Vec2::ZERO));
        // Más allá de la roca, o por debajo de ella, no.
        assert!(!detras(Vec2::new(200.0, 95.0), Vec2::ZERO));
        assert!(!detras(Vec2::new(50.0, 10.0), Vec2::ZERO));
        // Cuenta dónde está el dibujo ahora, que se mueve con la cámara.
        assert!(detras(Vec2::new(200.0, 95.0), Vec2::new(120.0, 0.0)));
        // Fuera del dibujo no hay nada que tape.
        assert!(!detras(Vec2::new(-90.0, 95.0), Vec2::ZERO));
    }

    #[test]
    fn la_aguada_cubre_la_pantalla_justo_al_cambiar() {
        assert!(opacidad_de_la_aguada(0.0) < 0.01);
        assert!(opacidad_de_la_aguada(AGUADA_S / 2.0) > 0.99);
        assert!(opacidad_de_la_aguada(AGUADA_S) < 0.01);
    }

    #[test]
    fn la_camara_no_ensena_mas_alla_del_dibujo() {
        // Ventana de 1280 sobre un dibujo de 1920: 320 px de margen.
        assert_eq!(encuadre(-900.0, 960.0, 640.0), -320.0);
        assert_eq!(encuadre(100.0, 960.0, 640.0), 100.0);
        // Ventana mayor que el dibujo: centrada.
        assert_eq!(encuadre(300.0, 540.0, 720.0), 0.0);
    }

    #[test]
    fn la_boca_del_mapa_esta_en_la_zona_de_su_camara_y_se_llega_andando() {
        let p = Perfil::nuevo();
        let mapa = crate::valle::cargar_mapa();
        let (x, y) = p.escenario.boca_en_el_mapa;
        assert!(mapa.caminable(x, y), "la boca cae en roca");
        let progresion = yssa_core::progresion::leer(crate::valle::PROGRESION_RON).unwrap();
        let zona = mapa.zona_en(x, y).map(|z| z.id.clone()).unwrap();
        let camara = p.escenario.camara_id.as_deref().unwrap();
        let camara = progresion.camaras.iter().find(|c| c.id == camara).unwrap();
        assert_eq!(zona, camara.zona, "la boca está en la zona de su cámara");
        assert_eq!(
            progresion.region_de_zona(&zona).map(|r| r.id.as_str()),
            Some(p.region())
        );
        assert!(p.boca_cerca((x + 30.0, y)));
        assert!(!p.boca_cerca((x + 300.0, y)));
    }

    #[test]
    fn las_luciernagas_rondan_el_hueco_sin_meterse_en_la_roca() {
        let p = Perfil::nuevo();
        for (i, (x, y)) in LUCIERNAGAS.into_iter().enumerate() {
            let mut cuadros = std::collections::HashSet::new();
            for paso in 0..400 {
                let (d, cuadro) = luciernaga(Vec2::new(x, y), i as f32 * 1.9, paso as f32 * 0.25);
                cuadros.insert(cuadro);
                assert!(cuadro < 4);
                // Entre las dos paredes y dentro del dibujo.
                assert!(d.x > 520.0 && d.x < 1380.0, "{i}: x={}", d.x);
                assert!(
                    d.y > 60.0 && d.y < p.escenario.alto - 60.0,
                    "{i}: y={}",
                    d.y
                );
            }
            assert_eq!(cuadros.len(), 4, "late con sus cuatro cuadros");
        }
    }

    #[test]
    fn joel_ensena_una_vez_y_luego_cuenta_como_fue() {
        use yssa_core::trapo::Resultado;
        assert_eq!(dice_el_maestro(false, None).len(), 2);
        assert!(dice_el_maestro(false, None)[0].contains("Está en la pared"));
        assert_eq!(dice_el_maestro(true, None).len(), 1);
        let bien = Resultado {
            atrapados: 0,
            avisadas: 2,
            falsas: 0,
        };
        let mal = Resultado {
            atrapados: 40,
            ..bien
        };
        assert_ne!(
            dice_el_maestro(true, Some(bien)),
            dice_el_maestro(true, Some(mal))
        );
        // Joel está donde se llega sin su saber, y luego baja.
        let mut p = Perfil::nuevo();
        p.activo = true;
        let m = p.escenario.maestro.clone().unwrap();
        p.cuerpo = Cuerpo {
            en_suelo: true,
            ..Cuerpo::en(m.espera.0 - 40.0, m.espera.1)
        };
        assert!(p.junto_al_maestro(false));
        assert!(!p.junto_al_maestro(true));
        assert!(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(format!(
                    "../../assets/arte/valle/elenco_perfil/{0}/{0}_perfil_hoja12_200x300.png",
                    m.quien
                ))
                .exists(),
            "falta la hoja de perfil de {}",
            m.quien
        );
    }

    #[test]
    fn los_cuadros_siguen_lo_que_hace_el_cuerpo() {
        let mut p = Perfil::nuevo();
        p.cuerpo.en_suelo = true;
        assert_eq!(p.cuadro(), REPOSO);
        p.cuerpo.vx = 200.0;
        p.reloj = 0.3;
        assert!((CAMINAR..SALTAR).contains(&p.cuadro()));
        p.cuerpo.en_suelo = false;
        assert_eq!(p.cuadro(), SALTAR);
        p.cuerpo.en_cuerda = true;
        assert!((TREPAR..TREPAR + 2).contains(&p.cuadro()));
    }
}
