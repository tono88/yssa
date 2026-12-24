//! La interfaz del diseñador: papel en mancha suelta, sin contornos.
//!
//! Las piezas vienen de `assets/arte/interfaz/` y se usan sin retocar: el
//! manifiesto dice qué archivo toca, por dónde se estira cada papel y dónde
//! gira cada parte de los relojes. Aquí viven también la pausa y la opción
//! «reducir movimiento» (#33), que congela el reposo y la vida de fondo.

use bevy::prelude::*;
use bevy::sprite::{BorderRect, SliceScaleMode, TextureSlicer};
use bevy::ui::widget::NodeImageMode;
use bevy::window::WindowFocused;
use yssa_core::interfaz::{Interfaz, Pieza};

use crate::inercia::Tension;
use crate::sonido::Volumen;
use crate::teclas::Pulsadas;

pub struct InterfazPlugin;

impl Plugin for InterfazPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Piezas>()
            .init_resource::<Movimiento>()
            .init_resource::<Pausa>()
            .add_systems(Startup, crear_pausa)
            .add_systems(
                PreUpdate,
                atender_pausa
                    .after(crate::teclas::leer)
                    .after(bevy::input::InputSystems),
            )
            .add_systems(Update, (pintar_pausa, animar_piezas));
    }
}

/// Las piezas se pintaron para 1920×1080; la ventana de juego es de 1280.
pub const ESCALA: f32 = 0.62;

const MANIFIESTO: &str = include_str!("../../../assets/arte/interfaz/interfaz.ron");

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Letra {
    /// Fraunces: títulos, botones, lo que dice el juego.
    Normal,
    Cursiva,
    /// Caveat: la mano del narrador en el cuaderno y en las notas.
    Mano,
}

#[derive(Resource)]
pub struct Piezas {
    datos: Interfaz,
}

impl Default for Piezas {
    fn default() -> Self {
        Piezas {
            datos: yssa_core::interfaz::leer(MANIFIESTO).unwrap_or_else(|e| panic!("{e}")),
        }
    }
}

impl Piezas {
    pub fn pieza(&self, id: &str) -> &Pieza {
        self.datos
            .pieza(id)
            .unwrap_or_else(|| panic!("la interfaz no tiene la pieza {id}"))
    }

    pub fn imagen(&self, assets: &AssetServer, id: &str) -> Handle<Image> {
        let archivo = self
            .pieza(id)
            .archivo_para(cfg!(any(target_arch = "wasm32", target_os = "horizon")));
        assets.load(format!("arte/interfaz/{archivo}"))
    }

    /// La pieza como imagen de interfaz. Los papeles con nueve cortes se
    /// estiran por el centro y conservan sus bordes rasgados.
    pub fn nodo(&self, assets: &AssetServer, id: &str) -> ImageNode {
        let mut nodo = ImageNode::new(self.imagen(assets, id));
        if let Some((arriba, derecha, abajo, izquierda)) = self.pieza(id).nueve_cortes {
            // Los archivos ligeros de la web miden lo mismo que los de 1x.
            nodo.image_mode = NodeImageMode::Sliced(TextureSlicer {
                border: BorderRect {
                    min_inset: Vec2::new(izquierda as f32, arriba as f32),
                    max_inset: Vec2::new(derecha as f32, abajo as f32),
                },
                center_scale_mode: SliceScaleMode::Stretch,
                sides_scale_mode: SliceScaleMode::Stretch,
                max_corner_scale: 1.0,
            });
        }
        nodo
    }

    /// La pieza como fondo de un panel: va de primera hija, ocupa todo el
    /// panel y no cuenta para su tamaño. (Una imagen con hijos no se mide
    /// por ellos: el papel tiene que ir debajo, no alrededor.)
    pub fn fondo(&self, assets: &AssetServer, id: &str) -> impl Bundle {
        let mut imagen = self.nodo(assets, id);
        if self.pieza(id).nueve_cortes.is_none() {
            imagen.image_mode = NodeImageMode::Stretch;
        }
        (
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            imagen,
        )
    }

    /// Tamaño de la pieza en pantalla, a la escala de la interfaz.
    pub fn tam(&self, id: &str) -> Vec2 {
        let (ancho, alto) = self.pieza(id).tam;
        Vec2::new(ancho as f32, alto as f32) * ESCALA
    }

    pub fn letra(&self, assets: &AssetServer, letra: Letra, px: f32) -> TextFont {
        let f = &self.datos.fuentes;
        let archivo = match letra {
            Letra::Normal => &f.normal,
            Letra::Cursiva => &f.cursiva,
            Letra::Mano => &f.mano,
        };
        TextFont {
            font: assets.load::<Font>(format!("fuentes/{archivo}")).into(),
            font_size: FontSize::Px(px),
            ..default()
        }
    }

    fn color(&self, nombre: &str) -> Color {
        let (r, g, b) = self.datos.color(nombre).unwrap_or((0.24, 0.15, 0.09));
        Color::srgb(r, g, b)
    }

    /// Tinta de títulos y botones.
    pub fn tinta(&self) -> Color {
        self.color("tinta")
    }

    /// Tinta de lo escrito a mano.
    pub fn mano(&self) -> Color {
        self.color("mano")
    }
}

/// «Reducir movimiento»: con ella puesta nadie respira ni hace gestos, las
/// lianas y las luciérnagas se quedan quietas y los papeles no laten.
#[derive(Resource)]
pub struct Movimiento {
    pub reducido: bool,
}

impl Default for Movimiento {
    fn default() -> Self {
        Movimiento {
            reducido: crate::valle::parametro("reposo").as_deref() == Some("0")
                || crate::guardado::opciones()
                    .reducir_movimiento
                    .unwrap_or_else(el_sistema_pide_menos_movimiento),
        }
    }
}

/// Lo que el jugador ya le dijo a su sistema (prefers-reduced-motion).
fn el_sistema_pide_menos_movimiento() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        js_sys::eval("!!(window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches)")
            .ok()
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        false
    }
}

/// Una pieza animada de la interfaz (rejilla del manifiesto).
#[derive(Component)]
pub struct Animada {
    pub pieza: &'static str,
    pub fila: &'static str,
    pub t: f32,
}

fn animar_piezas(
    time: Res<Time<Real>>,
    piezas: Res<Piezas>,
    movimiento: Res<Movimiento>,
    mut animadas: Query<(&mut Animada, &mut ImageNode)>,
) {
    for (mut a, mut imagen) in &mut animadas {
        if !movimiento.reducido {
            a.t += time.delta_secs().min(0.25);
        }
        let Some(anim) = &piezas.pieza(a.pieza).animacion else {
            continue;
        };
        if let Some((x, y, ancho, alto)) = anim.recorte(a.fila, a.t) {
            let recorte = Rect::new(x as f32, y as f32, (x + ancho) as f32, (y + alto) as f32);
            if imagen.rect != Some(recorte) {
                imagen.rect = Some(recorte);
            }
        }
    }
}

// --- pausa -----------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Opcion {
    /// Portada: seguir la partida guardada.
    Retomar,
    /// Portada: empezar otra. Se pregunta una vez, porque borra la anterior.
    Empezar,
    Seguir,
    ReducirMovimiento,
    Sonido,
    /// Lo que no reconoce al narrador: entero, suave o nada.
    Amenazas,
    /// Solo en el navegador: vuelve a cargar la página, que es donde se elige
    /// por dónde empezar.
    AlInicio,
}

const EN_PAUSA: [Opcion; 5] = [
    Opcion::Seguir,
    Opcion::Sonido,
    Opcion::ReducirMovimiento,
    Opcion::Amenazas,
    Opcion::AlInicio,
];
const EN_PORTADA: [Opcion; 2] = [Opcion::Retomar, Opcion::Empezar];
/// Los botones que hay hechos: los que sobran se esconden.
const BOTONES: usize = 5;

/// El panel que para el juego: la pausa, o la portada al volver a una
/// partida guardada.
#[derive(Resource, Default)]
pub struct Pausa {
    pub abierta: bool,
    cursor: usize,
    portada: bool,
    /// Ya se avisó de que empezar otra borra la guardada.
    seguro: bool,
    /// Lo elegido en la portada, para quien tenga que hacerlo.
    pub elegida: Option<Opcion>,
}

impl Pausa {
    pub fn abrir_portada(&mut self) {
        *self = Pausa {
            abierta: true,
            portada: true,
            ..Pausa::default()
        };
    }

    pub fn en_portada(&self) -> bool {
        self.abierta && self.portada
    }

    pub fn cerrar(&mut self) {
        *self = Pausa::default();
    }

    /// Qué botón lleva la hoja, para que suene al moverse.
    pub fn oido(&self) -> (bool, usize) {
        (self.abierta, self.cursor)
    }

    fn opciones(&self) -> &'static [Opcion] {
        if self.portada {
            &EN_PORTADA
        } else if cfg!(target_arch = "wasm32") {
            &EN_PAUSA
        } else {
            &EN_PAUSA[..EN_PAUSA.len() - 1]
        }
    }

    /// Lo que hace una tecla con el panel abierto. Devuelve la opción que hay
    /// que cambiar, si es de las que se cambian sin cerrar.
    fn tecla(&mut self, tecla: KeyCode) -> Option<Opcion> {
        let n = self.opciones().len();
        match tecla {
            KeyCode::Escape if !self.portada => self.cerrar(),
            KeyCode::KeyW | KeyCode::ArrowUp => {
                self.cursor = (self.cursor + n - 1) % n;
                self.seguro = false;
            }
            KeyCode::KeyS | KeyCode::ArrowDown => {
                self.cursor = (self.cursor + 1) % n;
                self.seguro = false;
            }
            KeyCode::Enter | KeyCode::Space | KeyCode::KeyE => match self.opciones()[self.cursor] {
                Opcion::Seguir => self.cerrar(),
                Opcion::Retomar => self.elegida = Some(Opcion::Retomar),
                Opcion::Empezar if self.seguro => self.elegida = Some(Opcion::Empezar),
                Opcion::Empezar => self.seguro = true,
                otra => return Some(otra),
            },
            _ => {}
        }
        None
    }

    fn titulo(&self) -> &'static str {
        if self.portada {
            "¿Y si fuéramos árboles?"
        } else {
            "Pausa"
        }
    }

    fn pie(&self) -> &'static str {
        if self.portada {
            "W S  elegir     Enter  aceptar"
        } else {
            "W S  elegir     Enter  cambiar     Esc  seguir"
        }
    }
}

fn rotulo(
    opcion: Opcion,
    seguro: bool,
    reducido: bool,
    volumen: Volumen,
    tension: Tension,
) -> String {
    match opcion {
        Opcion::Retomar => "Seguir donde lo dejé".into(),
        Opcion::Empezar if seguro => "¿Borrar la guardada? Enter".into(),
        Opcion::Empezar => "Empezar otra vez".into(),
        Opcion::Seguir => "Seguir".into(),
        Opcion::ReducirMovimiento => {
            format!("Reducir movimiento: {}", if reducido { "sí" } else { "no" })
        }
        Opcion::Sonido => format!("Sonido: {}", volumen.nombre()),
        Opcion::Amenazas => format!("Amenazas: {}", tension.nombre()),
        Opcion::AlInicio => "Volver al inicio".into(),
    }
}

#[derive(Component)]
struct PanelDePausa;

#[derive(Component)]
struct TituloDePausa;
#[derive(Component)]
struct PieDePausa;
#[derive(Component)]
struct BotonDePausa(usize);

#[derive(Component)]
struct FondoDeBoton;

pub(crate) fn crear_pausa(mut commands: Commands, assets: Res<AssetServer>, piezas: Res<Piezas>) {
    let boton = piezas.tam("boton_normal");
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                top: Val::Px(0.0),
                bottom: Val::Px(0.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                display: Display::None,
                ..default()
            },
            // El papel del velo es muy fino: debajo va una aguada del color
            // del papel para que los rótulos del mapa no compitan con el panel.
            BackgroundColor(Color::srgba(0.95, 0.91, 0.83, 0.55)),
            GlobalZIndex(40),
            PanelDePausa,
        ))
        .with_children(|velo| {
            velo.spawn(piezas.fondo(&assets, "velo_pausa"));
            velo.spawn((Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexStart,
                padding: UiRect::axes(Val::Px(54.0), Val::Px(48.0)),
                row_gap: Val::Px(10.0),
                ..default()
            },))
                .with_children(|panel| {
                    panel.spawn(piezas.fondo(&assets, "panel_pausa"));
                    panel.spawn((
                        Text::new("Pausa"),
                        piezas.letra(&assets, Letra::Normal, 34.0),
                        TextColor(piezas.tinta()),
                        TituloDePausa,
                    ));
                    let separador = piezas.tam("separador");
                    panel.spawn((
                        Node {
                            width: Val::Px(separador.x),
                            height: Val::Px(separador.y),
                            margin: UiRect::bottom(Val::Px(8.0)),
                            ..default()
                        },
                        piezas.nodo(&assets, "separador"),
                    ));
                    for i in 0..BOTONES {
                        panel
                            .spawn((
                                Node {
                                    width: Val::Px(boton.x * 1.25),
                                    height: Val::Px(boton.y),
                                    padding: UiRect::left(Val::Px(52.0)),
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                BotonDePausa(i),
                            ))
                            .with_children(|b| {
                                b.spawn((piezas.fondo(&assets, "boton_normal"), FondoDeBoton));
                                b.spawn((
                                    Text::new(""),
                                    piezas.letra(&assets, Letra::Normal, 19.0),
                                    TextColor(piezas.tinta()),
                                ));
                            });
                    }
                    panel.spawn((
                        Node {
                            margin: UiRect::top(Val::Px(10.0)),
                            max_width: Val::Px(boton.x * 1.25),
                            ..default()
                        },
                        Text::new("W S  elegir     Enter  cambiar     Esc  seguir"),
                        piezas.letra(&assets, Letra::Cursiva, 15.0),
                        TextColor(piezas.mano()),
                        PieDePausa,
                    ));
                });
        });
}

/// Lo guardado sigue ahí: la portada lo ofrece al cargar.
fn volver_al_inicio() {
    #[cfg(target_arch = "wasm32")]
    if let Some(ventana) = web_sys::window() {
        let _ = ventana.location().reload();
    }
}

/// La pausa se abre y se cierra con Esc en el Valle (acoplado a la sala,
/// Esc sigue siendo volver). Mientras está abierta el tiempo del juego no
/// corre y ninguna tecla llega al mundo.
pub(crate) fn atender_pausa(
    mut pausa: ResMut<Pausa>,
    mut movimiento: ResMut<Movimiento>,
    mut pulsadas: ResMut<Pulsadas>,
    mut teclado: ResMut<ButtonInput<KeyCode>>,
    mut tiempo: ResMut<Time<Virtual>>,
    mut volumen: ResMut<Volumen>,
    mut tension: ResMut<Tension>,
    mut focos: MessageReader<WindowFocused>,
    vista: Res<crate::valle::Vista>,
) {
    // Al cambiar de ventana el Valle no sigue corriendo a espaldas de nadie:
    // aquí el tiempo cuesta.
    let se_fue = focos.read().any(|f| !f.focused);
    if !pausa.abierta {
        if *vista == crate::valle::Vista::Valle && (se_fue || pulsadas.una(KeyCode::Escape)) {
            pausa.abierta = true;
            tiempo.pause();
            pulsadas.vaciar();
            teclado.reset_all();
        }
        return;
    }
    for tecla in pulsadas.todas() {
        match pausa.tecla(tecla) {
            Some(Opcion::ReducirMovimiento) => movimiento.reducido = !movimiento.reducido,
            Some(Opcion::Sonido) => volumen.siguiente(),
            Some(Opcion::Amenazas) => tension.siguiente(),
            Some(Opcion::AlInicio) => volver_al_inicio(),
            _ => {}
        }
        if !pausa.abierta {
            break;
        }
    }
    pulsadas.vaciar();
    teclado.reset_all();
    if !pausa.abierta {
        tiempo.unpause();
    }
}

fn pintar_pausa(
    pausa: Res<Pausa>,
    movimiento: Res<Movimiento>,
    volumen: Res<Volumen>,
    tension: Res<Tension>,
    piezas: Res<Piezas>,
    assets: Res<AssetServer>,
    mut panel: Query<&mut Node, (With<PanelDePausa>, Without<BotonDePausa>)>,
    mut botones: Query<(&BotonDePausa, &Children, &mut Node)>,
    mut fondos: Query<&mut ImageNode, With<FondoDeBoton>>,
    mut titulo: Query<&mut Text, (With<TituloDePausa>, Without<PieDePausa>)>,
    mut pie: Query<&mut Text, With<PieDePausa>>,
    mut textos: Query<&mut Text, (Without<TituloDePausa>, Without<PieDePausa>)>,
) {
    if !pausa.is_changed()
        && !movimiento.is_changed()
        && !volumen.is_changed()
        && !tension.is_changed()
    {
        return;
    }
    let mostrar = |si: bool| if si { Display::Flex } else { Display::None };
    if let Ok(mut nodo) = panel.single_mut() {
        nodo.display = mostrar(pausa.abierta);
    }
    if let Ok(mut t) = titulo.single_mut() {
        t.0 = pausa.titulo().into();
    }
    if let Ok(mut t) = pie.single_mut() {
        t.0 = pausa.pie().into();
    }
    for (boton, hijos, mut nodo) in &mut botones {
        let opcion = pausa.opciones().get(boton.0).copied();
        nodo.display = mostrar(opcion.is_some());
        let Some(opcion) = opcion else {
            continue;
        };
        // El botón con foco es el que lleva la hoja.
        let pieza = if boton.0 == pausa.cursor {
            "boton_foco"
        } else {
            "boton_normal"
        };
        for hijo in hijos.iter() {
            if let Ok(mut imagen) = fondos.get_mut(hijo) {
                imagen.image = piezas.imagen(&assets, pieza);
            }
            if let Ok(mut texto) = textos.get_mut(hijo) {
                texto.0 = rotulo(
                    opcion,
                    pausa.seguro,
                    movimiento.reducido,
                    *volumen,
                    *tension,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn abierta() -> Pausa {
        Pausa {
            abierta: true,
            ..Pausa::default()
        }
    }

    #[test]
    fn la_pausa_se_recorre_y_cambia_las_opciones_sin_cerrarse() {
        let mut p = abierta();
        assert_eq!(p.tecla(KeyCode::KeyS), None);
        assert_eq!(p.tecla(KeyCode::Enter), Some(Opcion::Sonido));
        assert_eq!(p.tecla(KeyCode::KeyS), None);
        assert_eq!(p.tecla(KeyCode::Enter), Some(Opcion::ReducirMovimiento));
        assert_eq!(p.tecla(KeyCode::KeyS), None);
        assert_eq!(p.tecla(KeyCode::Enter), Some(Opcion::Amenazas));
        assert!(p.abierta);
        // Da la vuelta y Enter sobre «Seguir» cierra.
        assert_eq!(p.tecla(KeyCode::KeyS), None);
        assert_eq!(p.tecla(KeyCode::Enter), None);
        assert!(!p.abierta);
        // Esc cierra desde cualquier opción.
        let mut p = abierta();
        p.tecla(KeyCode::KeyS);
        p.tecla(KeyCode::Escape);
        assert!(!p.abierta);
    }

    #[test]
    fn la_portada_no_se_cierra_sin_elegir_ni_borra_a_la_primera() {
        let mut p = Pausa::default();
        p.abrir_portada();
        p.tecla(KeyCode::Escape);
        assert!(p.en_portada() && p.elegida.is_none());
        // Lo primero que se ofrece es seguir.
        let mut q = Pausa::default();
        q.abrir_portada();
        q.tecla(KeyCode::Enter);
        assert_eq!(q.elegida, Some(Opcion::Retomar));
        // Empezar otra pide dos veces, y moverse retira la primera.
        p.tecla(KeyCode::KeyS);
        p.tecla(KeyCode::Enter);
        assert!(p.elegida.is_none() && p.seguro);
        p.tecla(KeyCode::KeyW);
        p.tecla(KeyCode::KeyS);
        p.tecla(KeyCode::Enter);
        assert!(p.elegida.is_none());
        p.tecla(KeyCode::Enter);
        assert_eq!(p.elegida, Some(Opcion::Empezar));
    }

    #[test]
    fn el_rotulo_dice_como_esta_la_opcion() {
        let v = Volumen::default();
        let t = Tension::Entera;
        assert_eq!(
            rotulo(Opcion::ReducirMovimiento, false, true, v, t),
            "Reducir movimiento: sí"
        );
        assert_eq!(rotulo(Opcion::Sonido, false, true, v, t), "Sonido: alto");
        assert!(rotulo(Opcion::Empezar, true, true, v, t).contains("Borrar"));
    }

    #[test]
    fn los_papeles_que_se_estiran_llevan_sus_cortes() {
        let piezas = Piezas::default();
        for id in [
            "boton_normal",
            "boton_foco",
            "panel_pausa",
            "pastilla_tecla",
            "ficha_1",
            "marco_mapa",
        ] {
            assert!(piezas.pieza(id).nueve_cortes.is_some(), "{id}");
        }
        // La tinta del diseñador es sepia oscura.
        let t = piezas.tinta().to_srgba();
        assert!(t.red < 0.3 && t.red > t.blue);
    }
}
