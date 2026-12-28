//! El mando de la consola, puesto encima del teclado.
//!
//! El juego entero se lleva con teclas. Aquí cada botón se convierte en la
//! tecla que toca según lo que haya delante (A pasa una línea si alguien
//! habla y mira de cerca si no), y los rótulos que nombran teclas se leen con
//! el nombre del botón. Vale para los Joy-Con y el mando Pro.
//!
//! | Botón | En el mapa | Con algo que leer o un papel abierto |
//! |---|---|---|
//! | Palanca izquierda, cruceta | andar | elegir, pasar hoja |
//! | A | mirar de cerca, hablar | seguir, aceptar |
//! | B | saltar (de perfil), quedarse quieto; si no, buscar a alguien | cerrar, volver |
//! | X | lo que no tiene vuelta | igual |
//! | Y | hacer | llevar la ficha a la vista |
//! | L | mirar por la cámara | dejarlo |
//! | R | dormir, esperar a la luz | |
//! | ZL (mantener) | pasar el rato | |
//! | ZR | zancada; dejar que llegue | |
//! | Palanca derecha | girar la vista (círculo 6) | |
//! | − / + | cuaderno / pausa | |
//! | Clic izquierdo / derecho | agenda / la ayuda | |

use std::borrow::Cow;

use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::grieta::Perfil;
use crate::interfaz::Pausa;
use crate::valle::{Dialogo, Juego, Paneles, Vista};

/// Los botones, en el orden de bits de libnx (`HidNpadButton`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u32)]
pub(crate) enum Boton {
    A = 0,
    B = 1,
    X = 2,
    Y = 3,
    PalancaIzquierda = 4,
    PalancaDerecha = 5,
    L = 6,
    R = 7,
    ZL = 8,
    ZR = 9,
    Mas = 10,
    Menos = 11,
    Izquierda = 12,
    Arriba = 13,
    Derecha = 14,
    Abajo = 15,
}

/// Lo que llega del mando en este cuadro.
#[derive(Resource, Default, Clone, Copy, Debug, PartialEq)]
pub(crate) struct EstadoDelMando {
    pub botones: u64,
    pub izquierda: Vec2,
    pub derecha: Vec2,
}

/// Lo que hay delante, que decide qué tecla es cada botón.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
struct Delante {
    pausa: bool,
    portada: bool,
    /// Los papeles del menú: el título, las ranuras, las opciones.
    menu: bool,
    /// Los créditos y la llegada al Valle, que solo se saltan.
    creditos: bool,
    /// Un papel a pantalla limpia: una portada, un balance, un final.
    pagina: bool,
    dialogo: bool,
    /// La hoja del cuaderno que está abierta.
    cuaderno: Option<usize>,
    /// Ante el banco de medir, la matriz de luces o la agenda.
    en_un_tablero: bool,
    /// Un papel de la matriz, del que se vuelve sin dejar la matriz.
    en_la_matriz: bool,
    /// La cubierta del círculo 5, y si pide decidir algo.
    cubierta: bool,
    decision: bool,
    /// Mirando desde la mesa.
    acoplado: bool,
    /// Ante lo que no reconoce al narrador (`inercia.rs`): B es quedarse quieto.
    roce: bool,
    /// En una grieta o dentro de una cámara: se salta o se espera.
    abajo: bool,
}

/// Cuánto hay que empujar una palanca para que cuente, y cuánto aflojarla
/// para que deje de contar.
const EMPUJE: f32 = 0.45;
const SUELTA: f32 = 0.3;

/// Los mandos del juego: los dieciséis botones y las cuatro puntas de cada
/// palanca.
const ENTRADAS: usize = 24;

/// La tecla de cada entrada con esto delante.
fn tecla_de(entrada: usize, d: &Delante) -> Option<KeyCode> {
    use KeyCode::*;
    const A: usize = Boton::A as usize;
    const B: usize = Boton::B as usize;
    const X: usize = Boton::X as usize;
    const Y: usize = Boton::Y as usize;
    const CLIC_I: usize = Boton::PalancaIzquierda as usize;
    const CLIC_D: usize = Boton::PalancaDerecha as usize;
    const L: usize = Boton::L as usize;
    const R: usize = Boton::R as usize;
    const ZL: usize = Boton::ZL as usize;
    const ZR: usize = Boton::ZR as usize;
    const MAS: usize = Boton::Mas as usize;
    const MENOS: usize = Boton::Menos as usize;
    const IZQUIERDA: usize = Boton::Izquierda as usize;
    const ARRIBA: usize = Boton::Arriba as usize;
    const DERECHA: usize = Boton::Derecha as usize;
    const ABAJO: usize = Boton::Abajo as usize;
    let leyendo = d.pausa || d.pagina || d.dialogo || d.cuaderno.is_some() || d.decision;
    if d.menu || d.creditos {
        return Some(match entrada {
            A => Enter,
            B | MAS if !d.menu => Enter,
            B | MAS => Escape,
            X if d.menu => KeyX,
            IZQUIERDA | 16 => KeyA,
            ARRIBA | 17 => KeyW,
            DERECHA | 18 => KeyD,
            ABAJO | 19 => KeyS,
            _ => return None,
        });
    }
    Some(match entrada {
        IZQUIERDA | 16 => KeyA,
        ARRIBA | 17 => KeyW,
        DERECHA | 18 => KeyD,
        ABAJO | 19 => KeyS,
        // En el banco, la matriz y la agenda lo hace F, que también es Y.
        A if d.en_un_tablero && !d.pausa && !d.dialogo => KeyF,
        A if leyendo => Enter,
        A => KeyE,
        B if d.portada => return None,
        B if d.pausa => Escape,
        B if d.roce => Space,
        B if d.pagina => Enter,
        B if d.en_la_matriz => Backspace,
        B if d.cuaderno.is_some() => Tab,
        B if d.abajo => Space,
        B if d.cubierta || d.acoplado => KeyQ,
        B if leyendo => return None,
        // Buscar a alguien (`buscar.rs`), o dejar de buscar.
        B => KeyB,
        X => KeyX,
        Y if d.pagina => KeyR,
        Y if d.cuaderno == Some(0) => KeyL,
        Y if d.cuaderno == Some(1) => KeyT,
        Y if d.acoplado => Space,
        Y => KeyF,
        CLIC_I => KeyC,
        CLIC_D => Slash,
        L => KeyQ,
        R => KeyG,
        ZL => KeyT,
        ZR if d.abajo => ShiftLeft,
        ZR => KeyO,
        MENOS => Tab,
        MAS => Escape,
        // La palanca derecha: girar y acercar la vista en el círculo 6.
        20 => KeyZ,
        21 => KeyV,
        22 => KeyX,
        _ => return None,
    })
}

/// Qué entradas están pulsadas, con las palancas hechas botones.
fn entradas(m: &EstadoDelMando, antes: &[bool; ENTRADAS]) -> [bool; ENTRADAS] {
    let mut e = [false; ENTRADAS];
    for (i, pulsada) in e.iter_mut().enumerate().take(16) {
        *pulsada = m.botones & (1 << i) != 0;
    }
    for (desde, p) in [(16, m.izquierda), (20, m.derecha)] {
        for (j, v) in [-p.x, p.y, p.x, -p.y].into_iter().enumerate() {
            let hace_falta = if antes[desde + j] { SUELTA } else { EMPUJE };
            e[desde + j] = v > hace_falta;
        }
    }
    e
}

/// La tecla que apretó cada entrada: al soltarla se suelta la misma, aunque
/// mientras tanto haya cambiado lo que hay delante.
#[derive(Resource, Default)]
pub(crate) struct Apretadas {
    antes: [bool; ENTRADAS],
    teclas: [Option<KeyCode>; ENTRADAS],
}

impl Apretadas {
    /// Lo que se aprieta y se suelta en este cuadro.
    fn pasar(&mut self, m: &EstadoDelMando, d: &Delante) -> Vec<(KeyCode, ButtonState)> {
        let ahora = entradas(m, &self.antes);
        let mut salen = Vec::new();
        for (i, &pulsada) in ahora.iter().enumerate() {
            if self.antes[i] && !pulsada {
                if let Some(t) = self.teclas[i].take()
                    // Otra entrada puede tener apretada la misma tecla.
                    && !self.teclas.contains(&Some(t))
                {
                    salen.push((t, ButtonState::Released));
                }
            } else if !self.antes[i]
                && pulsada
                && let Some(t) = tecla_de(i, d)
            {
                self.teclas[i] = Some(t);
                salen.push((t, ButtonState::Pressed));
            }
        }
        self.antes = ahora;
        salen
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn del_mando_al_teclado(
    mando: Res<EstadoDelMando>,
    mut apretadas: ResMut<Apretadas>,
    (pausa, paneles, dialogo): (Res<Pausa>, Res<Paneles>, Res<Dialogo>),
    (menu, creditos): (Res<crate::menu::Menu>, Res<crate::portada::Portada>),
    (vista, perfil, juego): (Res<Vista>, Res<Perfil>, Res<Juego>),
    (luces, cubierta, encuentro): (
        Res<crate::matriz::Luces>,
        Res<crate::contemplar::Cubierta>,
        Res<crate::inercia::Encuentro>,
    ),
    ventana: Query<Entity, With<PrimaryWindow>>,
    mut teclas: MessageWriter<KeyboardInput>,
) {
    let Ok(window) = ventana.single() else {
        return;
    };
    let cubierta_a_la_vista = cubierta.a_la_vista(&juego.partida, &paneles, &vista);
    let delante = Delante {
        pausa: pausa.abierta,
        portada: pausa.en_portada(),
        menu: menu.abierto(),
        creditos: creditos.activa(),
        pagina: paneles.a_pantalla_limpia() || juego.partida.terminada(),
        dialogo: !dialogo.vacio(),
        cuaderno: paneles.cuaderno.then(|| paneles.hoja()),
        en_un_tablero: paneles.cuaderno
            && [crate::banco::HOJA, crate::matriz::HOJA, crate::agenda::HOJA]
                .contains(&paneles.hoja()),
        en_la_matriz: paneles.cuaderno
            && paneles.hoja() == crate::matriz::HOJA
            && luces.en_un_papel(),
        cubierta: cubierta_a_la_vista,
        decision: cubierta_a_la_vista && cubierta.decidiendo(),
        acoplado: *vista == Vista::Acoplado,
        roce: encuentro.en_curso(),
        abajo: perfil.activo || perfil.en_camara,
    };
    for (key_code, state) in apretadas.pasar(&mando, &delante) {
        teclas.write(KeyboardInput {
            key_code,
            logical_key: if key_code == KeyCode::Slash {
                Key::Character("?".into())
            } else {
                Key::Unidentified(bevy::input::keyboard::NativeKey::Unidentified)
            },
            state,
            text: None,
            repeat: false,
            window,
        });
    }
}

// --- los rótulos -----------------------------------------------------------

/// El nombre del botón que hace lo de esa tecla (o grupo de teclas) en un
/// rótulo de los de «tecla  acción».
///
/// Sin flechas dibujadas, que las letras del juego no tienen, y con «Más» y
/// «Menos» en letra, que de signo casi no se ven.
fn boton_de(tecla: &str) -> Option<&'static str> {
    Some(match tecla {
        "WASD o flechas" | "WASD, flechas o arrastrar" | "WASD" | "W A S D" => "Palanca",
        "W S" => "Arriba, abajo",
        "A D" => "Izq., der.",
        "W" => "Arriba",
        "S" => "Abajo",
        "A" => "Izq.",
        "D" => "Der.",
        "E" | "Enter" => "A",
        "F" | "L" | "R" | "espacio" => "Y",
        "Q" => "L",
        "X" => "X",
        "Tab" => "Menos",
        "Esc" => "Más",
        "Espacio" | "B" => "B",
        "Mayús" | "O" => "ZR",
        "T" => "ZL",
        "G" => "R",
        "C" => "Clic izq.",
        "?" => "Clic der.",
        "Z X" => "Palanca der.",
        "V" => "Palanca der. arriba",
        _ => return None,
    })
}

/// Los botones, como se enseñan en «Controles»: qué hace y cuál es.
pub(crate) const EN_CONTROLES: [(&str, &str); crate::controles::MANDOS.len()] = [
    ("Andar", "Palanca izq."),
    ("Mirar y hablar", "A"),
    ("Saltar, buscar", "B"),
    ("Hacer", "Y"),
    ("Decidir", "X"),
    ("Cámara", "L"),
    ("Dormir", "R"),
    ("Pasar el rato", "ZL"),
    ("Zancada", "ZR"),
    ("Cuaderno", "Menos"),
    ("Pausa", "Más"),
    ("Agenda", "Clic izq."),
];

/// Las teclas nombradas dentro de una frase.
const EN_UNA_FRASE: [(&str, &str); 24] = [
    ("(Tab)", "(botón Menos)"),
    ("(Espacio)", "(B)"),
    ("(E)", "(A)"),
    ("(F)", "(Y)"),
    ("(L)", "(Y)"),
    ("(C)", "(clic de la palanca izquierda)"),
    ("(X)", "(X)"),
    ("(Q)", "(L)"),
    ("(WASD o flechas)", "(palanca)"),
    ("con Tab", "con el botón Menos"),
    ("Enter para", "A para"),
    ("Enter sobre", "A sobre"),
    ("? Enter", "? A"),
    ("pulsa Enter", "pulsa A"),
    ("con W S", "con la palanca"),
    // Antes que la Q, que en la consola es L.
    ("pulsa L", "pulsa Y"),
    ("pulsa F", "pulsa Y"),
    ("pulsa Q", "pulsa L"),
    ("tra vez E", "tra vez A"),
    ("(T)", "(ZL)"),
    ("otra vez T", "otra vez ZL"),
    ("F para hacerlo", "Y para hacerlo"),
    ("F (sin soltar)", "Y (sin soltar)"),
    ("E o seguir subiendo", "A o seguir subiendo"),
];

/// El mismo texto, con los botones de la consola en vez de las teclas.
pub(crate) fn con_botones(texto: &str) -> Cow<'_, str> {
    let mut sale = String::with_capacity(texto.len());
    for (i, linea) in texto.split('\n').enumerate() {
        if i > 0 {
            sale.push('\n');
        }
        let mut resto = linea;
        while !resto.is_empty() {
            // Cada par empieza al principio o tras un hueco de tres espacios.
            let hueco = resto.len() - resto.trim_start_matches(' ').len();
            sale.push_str(&resto[..hueco]);
            resto = &resto[hueco..];
            let fin = resto.find("   ").unwrap_or(resto.len());
            let (par, sigue) = resto.split_at(fin);
            match par.split_once("  ") {
                // En la hoja «Gente», donde se elige, esa la hace Y.
                Some(("T", accion)) if accion.starts_with("esperar a su hora") => {
                    sale.push_str("Y  ");
                    sale.push_str(accion);
                }
                // Más también vuelve, pero B es lo que se busca.
                Some(("Esc", accion)) if accion.starts_with("volver") => {
                    sale.push_str("B  ");
                    sale.push_str(accion);
                }
                Some((tecla, accion)) if boton_de(tecla).is_some() => {
                    sale.push_str(boton_de(tecla).unwrap_or(tecla));
                    sale.push_str("  ");
                    sale.push_str(accion);
                }
                _ => sale.push_str(par),
            }
            resto = sigue;
        }
    }
    for (tecla, boton) in EN_UNA_FRASE {
        if sale.contains(tecla) {
            sale = sale.replace(tecla, boton);
        }
    }
    if sale == texto {
        Cow::Borrowed(texto)
    } else {
        Cow::Owned(sale)
    }
}

/// Lo que va escrito sobre un dibujo (`Text2d`), con los botones si se juega
/// con mando: `nombrar_los_botones` solo mira los textos de la interfaz.
pub(crate) fn en_pantalla(texto: &str) -> Cow<'_, str> {
    if se_juega_con_mando() {
        con_botones(texto)
    } else {
        Cow::Borrowed(texto)
    }
}

/// Una pastilla con solo la letra de una tecla dentro.
#[derive(Component)]
pub(crate) struct Pastilla;

/// Con qué se juega: decide cómo se nombran las teclas.
pub(crate) fn se_juega_con_mando() -> bool {
    cfg!(target_os = "horizon") || crate::consola::se_prueba()
}

/// El rótulo de una pastilla: el de la tecla o el de su botón.
pub(crate) fn rotulo(tecla: &str, accion: &str) -> String {
    if !se_juega_con_mando() {
        return tecla.to_owned();
    }
    if tecla == "T" && accion.starts_with("esperar a su hora") {
        return "Y".into();
    }
    boton_de(tecla).unwrap_or(tecla).to_owned()
}

/// Lo que se escribió con teclas se lee con botones. Las pastillas ya vienen
/// con el suyo.
fn nombrar_los_botones(
    mut textos: Query<&mut Text, (Changed<Text>, Without<Pastilla>)>,
    mut hechos: Local<std::collections::HashMap<String, String>>,
) {
    for mut t in &mut textos {
        if t.0.is_empty() {
            continue;
        }
        if let Some(h) = hechos.get(&t.0) {
            if *h != t.0 {
                let h = h.clone();
                t.bypass_change_detection().0 = h;
            }
            continue;
        }
        let nuevo = con_botones(&t.0).into_owned();
        if hechos.len() > 400 {
            hechos.clear();
        }
        hechos.insert(t.0.clone(), nuevo.clone());
        hechos.insert(nuevo.clone(), nuevo.clone());
        if nuevo != t.0 {
            t.bypass_change_detection().0 = nuevo;
        }
    }
}

pub(crate) struct MandoPlugin;

impl Plugin for MandoPlugin {
    fn build(&self, app: &mut App) {
        if !se_juega_con_mando() {
            return;
        }
        app.init_resource::<EstadoDelMando>()
            .init_resource::<Apretadas>()
            .add_systems(
                PreUpdate,
                // Los botones ya mandan la tecla de siempre: no se cambia.
                del_mando_al_teclado
                    .after(crate::controles::cambiar_las_teclas)
                    .before(bevy::input::InputSystems),
            )
            .add_systems(
                PostUpdate,
                nombrar_los_botones
                    .after(crate::controles::nombrar_las_teclas)
                    .before(bevy::ui::UiSystems::Content),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn con(b: Boton) -> EstadoDelMando {
        EstadoDelMando {
            botones: 1 << b as u32,
            ..default()
        }
    }

    #[test]
    fn a_pasa_lineas_si_alguien_habla_y_mira_si_no() {
        let mapa = Delante::default();
        let hablan = Delante {
            dialogo: true,
            ..mapa
        };
        assert_eq!(tecla_de(Boton::A as usize, &mapa), Some(KeyCode::KeyE));
        assert_eq!(tecla_de(Boton::A as usize, &hablan), Some(KeyCode::Enter));
        // B busca a alguien, pero no mientras hablan.
        assert_eq!(tecla_de(Boton::B as usize, &mapa), Some(KeyCode::KeyB));
        assert_eq!(tecla_de(Boton::B as usize, &hablan), None);
        // En la lista, A elige y B la cierra.
        let lista = Delante {
            cuaderno: Some(crate::buscar::HOJA),
            ..mapa
        };
        assert_eq!(tecla_de(Boton::A as usize, &lista), Some(KeyCode::Enter));
        assert_eq!(tecla_de(Boton::B as usize, &lista), Some(KeyCode::Tab));
        assert_eq!(con_botones("B  dejarlo"), "B  dejarlo");
        assert_eq!(
            con_botones("Ve con W S a otra y pulsa Enter"),
            "Ve con la palanca a otra y pulsa A"
        );
        assert_eq!(
            con_botones("pulsa L: la llevarás; pulsa Q"),
            "pulsa Y: la llevarás; pulsa L"
        );
    }

    #[test]
    fn se_suelta_la_misma_tecla_que_se_apreto() {
        let mut a = Apretadas::default();
        let mapa = Delante::default();
        let hablan = Delante {
            dialogo: true,
            ..mapa
        };
        assert_eq!(
            a.pasar(&con(Boton::A), &mapa),
            [(KeyCode::KeyE, ButtonState::Pressed)]
        );
        // Mantenerlo no lo vuelve a pulsar, aunque ya hablen.
        assert_eq!(a.pasar(&con(Boton::A), &hablan), []);
        assert_eq!(
            a.pasar(&EstadoDelMando::default(), &hablan),
            [(KeyCode::KeyE, ButtonState::Released)]
        );
    }

    #[test]
    fn la_palanca_y_la_cruceta_no_se_pisan() {
        let mut a = Apretadas::default();
        let d = Delante::default();
        let empuja = |x: f32| EstadoDelMando {
            izquierda: Vec2::new(x, 0.0),
            ..default()
        };
        assert_eq!(a.pasar(&empuja(0.35), &d), []);
        assert_eq!(
            a.pasar(&empuja(0.9), &d),
            [(KeyCode::KeyD, ButtonState::Pressed)]
        );
        // Un poco menos no la suelta: no tiembla en el borde.
        assert_eq!(a.pasar(&empuja(0.35), &d), []);
        let las_dos = EstadoDelMando {
            botones: 1 << Boton::Derecha as u32,
            ..empuja(0.9)
        };
        a.pasar(&las_dos, &d);
        // Soltar una con la otra puesta deja andando.
        assert_eq!(a.pasar(&empuja(0.9), &d), []);
        assert_eq!(
            a.pasar(&empuja(0.0), &d),
            [(KeyCode::KeyD, ButtonState::Released)]
        );
    }

    /// La palanca derecha manda la X en el círculo 6: en las ranuras, la X
    /// borra la partida.
    #[test]
    fn en_el_menu_la_palanca_derecha_no_borra_nada() {
        let menu = Delante {
            menu: true,
            creditos: true,
            ..default()
        };
        assert!((20..ENTRADAS).all(|i| tecla_de(i, &menu).is_none()));
        assert_eq!(tecla_de(Boton::X as usize, &menu), Some(KeyCode::KeyX));
        let creditos = Delante {
            menu: false,
            ..menu
        };
        for b in [Boton::A, Boton::B, Boton::Mas] {
            assert_eq!(tecla_de(b as usize, &creditos), Some(KeyCode::Enter));
        }
    }

    #[test]
    fn todo_lo_que_se_hace_con_teclas_tiene_boton() {
        use KeyCode::*;
        let casos = [
            Delante::default(),
            Delante {
                abajo: true,
                ..default()
            },
            Delante {
                acoplado: true,
                ..default()
            },
            Delante {
                pagina: true,
                ..default()
            },
            Delante {
                cuaderno: Some(0),
                ..default()
            },
            Delante {
                cuaderno: Some(crate::matriz::HOJA),
                en_la_matriz: true,
                ..default()
            },
        ];
        for tecla in [
            KeyW, KeyA, KeyS, KeyD, KeyE, KeyF, KeyQ, KeyX, KeyR, KeyL, KeyT, KeyG, KeyC, KeyO,
            KeyZ, KeyV, Enter, Escape, Tab, Space, ShiftLeft, Backspace, Slash,
        ] {
            assert!(
                casos
                    .iter()
                    .any(|d| (0..ENTRADAS).any(|i| tecla_de(i, d) == Some(tecla))),
                "{tecla:?}"
            );
        }
        // El modo de pruebas no está en ningún botón.
        for tecla in [F1, F2, Digit0, Digit1, Digit2, Digit3] {
            for d in &casos {
                assert!((0..ENTRADAS).all(|i| tecla_de(i, d) != Some(tecla)));
            }
        }
    }

    #[test]
    fn los_rotulos_nombran_botones() {
        assert_eq!(
            con_botones("¿Listo?\n\nEnter  seguir"),
            "¿Listo?\n\nA  seguir"
        );
        assert_eq!(
            con_botones("W S  elegir     Enter  cambiar     Esc  seguir"),
            "Arriba, abajo  elegir     A  cambiar     Más  seguir"
        );
        assert_eq!(
            con_botones("Esto no tiene vuelta.   X  hacerlo     Enter  dejarlo"),
            "Esto no tiene vuelta.   X  hacerlo     A  dejarlo"
        );
        assert_eq!(
            con_botones("Enter  otro ciclo     R  volver al momento de decidir"),
            "A  otro ciclo     Y  volver al momento de decidir"
        );
        assert_eq!(
            con_botones("Junta fichas (E). Átalas en el cuaderno (Tab)."),
            "Junta fichas (A). Átalas en el cuaderno (botón Menos)."
        );
        assert_eq!(
            con_botones("Con la matriz de luces: pulsa F"),
            "Con la matriz de luces: pulsa Y"
        );
        assert_eq!(con_botones("T  esperar a su hora"), "Y  esperar a su hora");
        assert_eq!(
            con_botones("Quédate quieto (Espacio).\nWASD  andar     Espacio  quedarse quieto"),
            "Quédate quieto (B).\nPalanca  andar     B  quedarse quieto"
        );
        assert_eq!(
            con_botones("W S  elegir     Enter  seguirla     X  borrarla     Esc  volver"),
            "Arriba, abajo  elegir     A  seguirla     X  borrarla     B  volver"
        );
        assert_eq!(
            con_botones("Si te saca del círculo, despiertas en casa.   Enter  empezar"),
            "Si te saca del círculo, despiertas en casa.   A  empezar"
        );
        // Los ratos de «Lo que prometí».
        assert_eq!(
            con_botones("W A S D  mover la mano     F  contar"),
            "Palanca  mover la mano     Y  contar"
        );
        assert_eq!(
            con_botones("A  a la izquierda     W  recto          Q  que lo acabe Joel"),
            "Izq.  a la izquierda     Arriba  recto          L  que lo acabe Joel"
        );
        // Lo que no nombra teclas se queda igual, y dos veces es como una.
        for t in ["A veces, de noche, baja.", "E", "X  hacerlo"] {
            assert_eq!(con_botones(t), t);
        }
    }

    /// Ningún texto del juego se queda nombrando una tecla que la consola no
    /// tiene.
    #[test]
    fn no_queda_ninguna_tecla_en_las_portadas_ni_en_las_metas() {
        let mundo = yssa_core::guion::Mundo::default();
        for n in 0..=crate::circulos::ULTIMO {
            let texto = crate::circulos::portada(&crate::circulos::guion_de(n, &mundo));
            let leido = con_botones(&texto);
            for tecla in [
                "Tab",
                "Enter",
                "WASD",
                "Esc ",
                "(E)",
                "(F)",
                "(Q)",
                "(Espacio)",
            ] {
                assert!(!leido.contains(tecla), "{n}: {tecla}: {leido}");
            }
        }
    }
}
