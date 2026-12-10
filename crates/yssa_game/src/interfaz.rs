//! La interfaz del diseñador: papel en mancha suelta, sin contornos.
//!
//! Las piezas vienen de `assets/arte/interfaz/` y se usan sin retocar: el
//! manifiesto dice qué archivo toca, por dónde se estira cada papel y dónde
//! gira cada parte de los relojes. Aquí viven también la pausa y la opción
//! «reducir movimiento» (#33), que congela el reposo y la vida de fondo.

use bevy::prelude::*;
use bevy::sprite::{BorderRect, SliceScaleMode, TextureSlicer};
use bevy::ui::widget::NodeImageMode;
use yssa_core::interfaz::{Interfaz, Pieza};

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
        let archivo = self.pieza(id).archivo_para(cfg!(target_arch = "wasm32"));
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
                || el_sistema_pide_menos_movimiento(),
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
enum Opcion {
    Seguir,
    ReducirMovimiento,
}

const OPCIONES: [Opcion; 2] = [Opcion::Seguir, Opcion::ReducirMovimiento];

#[derive(Resource, Default)]
pub struct Pausa {
    pub abierta: bool,
    cursor: usize,
}

impl Pausa {
    /// Lo que hace una tecla con la pausa abierta. Devuelve si hay que
    /// cambiar «reducir movimiento».
    fn tecla(&mut self, tecla: KeyCode) -> bool {
        match tecla {
            KeyCode::Escape => self.abierta = false,
            KeyCode::KeyW | KeyCode::ArrowUp => {
                self.cursor = (self.cursor + OPCIONES.len() - 1) % OPCIONES.len();
            }
            KeyCode::KeyS | KeyCode::ArrowDown => self.cursor = (self.cursor + 1) % OPCIONES.len(),
            KeyCode::Enter | KeyCode::Space | KeyCode::KeyE => match OPCIONES[self.cursor] {
                Opcion::Seguir => self.abierta = false,
                Opcion::ReducirMovimiento => return true,
            },
            _ => {}
        }
        false
    }
}

fn rotulo(opcion: Opcion, reducido: bool) -> &'static str {
    match (opcion, reducido) {
        (Opcion::Seguir, _) => "Seguir",
        (Opcion::ReducirMovimiento, true) => "Reducir movimiento: sí",
        (Opcion::ReducirMovimiento, false) => "Reducir movimiento: no",
    }
}

#[derive(Component)]
struct PanelDePausa;

#[derive(Component)]
struct BotonDePausa(usize);

#[derive(Component)]
struct FondoDeBoton;

fn crear_pausa(mut commands: Commands, assets: Res<AssetServer>, piezas: Res<Piezas>) {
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
                    for (i, opcion) in OPCIONES.into_iter().enumerate() {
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
                                    Text::new(rotulo(opcion, false)),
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
                    ));
                });
        });
}

/// La pausa se abre y se cierra con Esc en el Valle (acoplado a la sala,
/// Esc sigue siendo volver). Mientras está abierta el tiempo del juego no
/// corre y ninguna tecla llega al mundo.
fn atender_pausa(
    mut pausa: ResMut<Pausa>,
    mut movimiento: ResMut<Movimiento>,
    mut pulsadas: ResMut<Pulsadas>,
    mut teclado: ResMut<ButtonInput<KeyCode>>,
    mut tiempo: ResMut<Time<Virtual>>,
    vista: Res<crate::valle::Vista>,
) {
    if !pausa.abierta {
        if *vista == crate::valle::Vista::Valle && pulsadas.una(KeyCode::Escape) {
            pausa.abierta = true;
            pausa.cursor = 0;
            tiempo.pause();
            pulsadas.vaciar();
            teclado.reset_all();
        }
        return;
    }
    for tecla in pulsadas.todas() {
        if pausa.tecla(tecla) {
            movimiento.reducido = !movimiento.reducido;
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
    piezas: Res<Piezas>,
    assets: Res<AssetServer>,
    mut panel: Query<&mut Node, With<PanelDePausa>>,
    botones: Query<(&BotonDePausa, &Children)>,
    mut fondos: Query<&mut ImageNode, With<FondoDeBoton>>,
    mut textos: Query<&mut Text>,
) {
    if !pausa.is_changed() && !movimiento.is_changed() {
        return;
    }
    if let Ok(mut nodo) = panel.single_mut() {
        nodo.display = if pausa.abierta {
            Display::Flex
        } else {
            Display::None
        };
    }
    for (boton, hijos) in &botones {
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
                texto.0 = rotulo(OPCIONES[boton.0], movimiento.reducido).into();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_pausa_se_recorre_y_cambia_reducir_movimiento() {
        let mut p = Pausa {
            abierta: true,
            cursor: 0,
        };
        assert!(!p.tecla(KeyCode::KeyS));
        assert_eq!(OPCIONES[p.cursor], Opcion::ReducirMovimiento);
        // Enter sobre la opción la cambia y la pausa sigue abierta.
        assert!(p.tecla(KeyCode::Enter));
        assert!(p.abierta);
        // Da la vuelta y Enter sobre «Seguir» cierra.
        assert!(!p.tecla(KeyCode::KeyS));
        assert_eq!(OPCIONES[p.cursor], Opcion::Seguir);
        assert!(!p.tecla(KeyCode::Enter));
        assert!(!p.abierta);
        // Esc cierra desde cualquier opción.
        let mut p = Pausa {
            abierta: true,
            cursor: 1,
        };
        assert!(!p.tecla(KeyCode::Escape));
        assert!(!p.abierta);
    }

    #[test]
    fn el_rotulo_dice_como_esta_la_opcion() {
        assert_eq!(
            rotulo(Opcion::ReducirMovimiento, true),
            "Reducir movimiento: sí"
        );
        assert_eq!(
            rotulo(Opcion::ReducirMovimiento, false),
            "Reducir movimiento: no"
        );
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
