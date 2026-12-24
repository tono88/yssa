//! Los papeles del menú: el de la pantalla de título, las tres ranuras, las
//! opciones y las teclas. Los dos últimos se abren también desde la pausa.
//!
//! Todo se lleva con arriba, abajo, los lados, Enter y Esc; el ratón también
//! vale. Aquí se decide qué hay en cada papel y qué hace cada tecla; lo que
//! pasa después de elegir partida lo cuenta `portada.rs`.

use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;

use crate::brillo::Brillo;
use crate::controles::{Controles, MANDOS, nombre_de};
use crate::guardado::{EnLaRanura, RANURAS};
use crate::inercia::Tension;
use crate::interfaz::{Letra, Movimiento, Piezas};
use crate::mando::{EN_CONTROLES, se_juega_con_mando};
use crate::sonido::{Efecto, QueSuene, VOLUMEN_MAS_ALTO, Volumen};
use crate::teclas::Pulsadas;

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Menu>()
            .add_systems(
                PreUpdate,
                atender
                    .after(crate::teclas::leer)
                    .after(bevy::ui::UiSystems::Focus)
                    .before(crate::portada::avanzar)
                    .before(crate::interfaz::atender_pausa),
            )
            .add_systems(Update, pintar);
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Papel {
    Titulo,
    Partidas,
    Opciones,
    Teclas,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Renglon {
    Seguir,
    Empezar,
    Partidas,
    Opciones,
    Salir,
    Ranura(usize),
    Brillo,
    General,
    Musica,
    Efectos,
    Teclas,
    Movimiento,
    Amenazas,
    Mando(usize),
    DeFabrica,
    Volver,
}

/// Lo que hay que hacer con lo elegido y no es cosa del menú.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Hacer {
    Jugar(usize),
    Borrar(usize),
    /// Un paso a un lado u otro.
    Mover(Renglon, i8),
    /// Un deslizador, a este punto.
    Poner(Renglon, u8),
    Elegir(usize, KeyCode),
    DeFabrica,
    Salir,
}

#[derive(Resource, Default)]
pub struct Menu {
    papel: Option<Papel>,
    cursor: usize,
    /// Desde dónde se abrió, para volver ahí con el cursor donde estaba.
    antes: Vec<(Papel, usize)>,
    ranuras: Vec<EnLaRanura>,
    ultima: usize,
    /// Ya se avisó de que borrar esta ranura no tiene vuelta.
    seguro: bool,
    /// Se está esperando la tecla nueva de este mando.
    esperando: bool,
    /// La ranura elegida, para `portada.rs`.
    pub elegida: Option<usize>,
}

impl Menu {
    pub fn abierto(&self) -> bool {
        self.papel.is_some()
    }

    /// Se ve el menú del título, y no un papel encima.
    pub fn en_el_titulo(&self) -> bool {
        self.papel == Some(Papel::Titulo)
    }

    pub fn abrir_opciones(&mut self) {
        self.antes.clear();
        self.ir(Papel::Opciones);
    }

    /// El menú del título, con lo que haya en las ranuras.
    pub fn abrir_titulo(&mut self) {
        self.mirar_las_ranuras();
        let ultima = crate::guardado::opciones().ultima_ranura.unwrap_or(0);
        self.ultima = usize::from(ultima).min(RANURAS.len() - 1);
        if !self.hay_en(self.ultima)
            && let Some(otra) = (0..RANURAS.len()).find(|i| self.hay_en(*i))
        {
            self.ultima = otra;
        }
        self.antes.clear();
        self.ir(Papel::Titulo);
    }

    pub fn cerrar(&mut self) {
        self.papel = None;
        self.antes.clear();
        self.esperando = false;
    }

    fn mirar_las_ranuras(&mut self) {
        self.ranuras = (0..RANURAS.len())
            .map(crate::guardado::que_hay_en)
            .collect();
    }

    fn hay_en(&self, ranura: usize) -> bool {
        matches!(self.ranuras.get(ranura), Some(EnLaRanura::Guardada { .. }))
    }

    fn ir(&mut self, papel: Papel) {
        self.papel = Some(papel);
        self.cursor = 0;
        self.seguro = false;
    }

    fn entrar(&mut self, papel: Papel) {
        if let Some(p) = self.papel {
            self.antes.push((p, self.cursor));
        }
        self.ir(papel);
    }

    fn volver(&mut self) {
        match self.antes.pop() {
            Some((papel, cursor)) => {
                self.papel = Some(papel);
                self.cursor = cursor;
                self.seguro = false;
            }
            // La pantalla de título no se cierra sin elegir.
            None if self.papel == Some(Papel::Titulo) => {}
            None => self.cerrar(),
        }
    }

    fn renglones(&self) -> Vec<Renglon> {
        match self.papel {
            None => Vec::new(),
            Some(Papel::Titulo) => {
                let primero = if self.hay_en(self.ultima) {
                    Renglon::Seguir
                } else {
                    Renglon::Empezar
                };
                let mut v = vec![primero, Renglon::Partidas, Renglon::Opciones];
                // El navegador se cierra solo; la consola, con su botón.
                if cfg!(not(any(target_arch = "wasm32", target_os = "horizon"))) {
                    v.push(Renglon::Salir);
                }
                v
            }
            Some(Papel::Partidas) => (0..RANURAS.len())
                .map(Renglon::Ranura)
                .chain([Renglon::Volver])
                .collect(),
            Some(Papel::Opciones) => vec![
                Renglon::Brillo,
                Renglon::General,
                Renglon::Musica,
                Renglon::Efectos,
                Renglon::Teclas,
                Renglon::Movimiento,
                Renglon::Amenazas,
                Renglon::Volver,
            ],
            // Los botones de la consola se miran; no se cambian.
            Some(Papel::Teclas) => (0..MANDOS.len())
                .map(Renglon::Mando)
                .chain((!se_juega_con_mando()).then_some(Renglon::DeFabrica))
                .chain([Renglon::Volver])
                .collect(),
        }
    }

    fn mover_el_cursor(&mut self, a: isize) {
        let n = self.renglones().len() as isize;
        if n > 0 {
            self.cursor = (self.cursor as isize + a).rem_euclid(n) as usize;
            self.seguro = false;
        }
    }

    /// Lo que hace una tecla. `pulsada` es la de verdad, sin cambiar: hace
    /// falta para elegir otra.
    fn tecla(&mut self, tecla: KeyCode, pulsada: KeyCode) -> Option<Hacer> {
        let papel = self.papel?;
        let aqui = self.renglones().get(self.cursor).copied()?;
        if self.esperando {
            if tecla == KeyCode::Escape {
                self.esperando = false;
            } else if let Renglon::Mando(i) = aqui
                && nombre_de(pulsada).is_some()
            {
                self.esperando = false;
                return Some(Hacer::Elegir(i, pulsada));
            }
            return None;
        }
        match tecla {
            KeyCode::KeyW | KeyCode::ArrowUp => self.mover_el_cursor(-1),
            KeyCode::KeyS | KeyCode::ArrowDown => self.mover_el_cursor(1),
            KeyCode::KeyA | KeyCode::ArrowLeft if papel == Papel::Teclas => self.otra_columna(),
            KeyCode::KeyD | KeyCode::ArrowRight if papel == Papel::Teclas => self.otra_columna(),
            KeyCode::KeyA | KeyCode::ArrowLeft => return Some(Hacer::Mover(aqui, -1)),
            KeyCode::KeyD | KeyCode::ArrowRight => return Some(Hacer::Mover(aqui, 1)),
            KeyCode::Escape => self.volver(),
            KeyCode::KeyX | KeyCode::Delete => {
                if let Renglon::Ranura(i) = aqui
                    && self.ranuras.get(i).is_some_and(|r| *r != EnLaRanura::Vacia)
                {
                    if self.seguro {
                        self.seguro = false;
                        return Some(Hacer::Borrar(i));
                    }
                    self.seguro = true;
                }
            }
            KeyCode::Enter | KeyCode::Space | KeyCode::KeyE => return self.aceptar(),
            _ => {}
        }
        None
    }

    /// Las teclas van en dos columnas.
    fn otra_columna(&mut self) {
        let mitad = MANDOS.len() / 2;
        if self.cursor < mitad {
            self.cursor += mitad;
        } else if self.cursor < 2 * mitad {
            self.cursor -= mitad;
        }
    }

    fn aceptar(&mut self) -> Option<Hacer> {
        let aqui = self.renglones().get(self.cursor).copied()?;
        match aqui {
            Renglon::Seguir => return Some(Hacer::Jugar(self.ultima)),
            Renglon::Empezar => {
                // Una que no se pudo leer no se pisa si hay otra libre.
                let libre = self.ranuras.iter().position(|r| *r == EnLaRanura::Vacia);
                return Some(Hacer::Jugar(libre.unwrap_or(0)));
            }
            Renglon::Ranura(i) => return Some(Hacer::Jugar(i)),
            Renglon::Partidas => self.entrar(Papel::Partidas),
            Renglon::Opciones => self.entrar(Papel::Opciones),
            Renglon::Teclas => self.entrar(Papel::Teclas),
            Renglon::Mando(_) => self.esperando = !se_juega_con_mando(),
            Renglon::DeFabrica => return Some(Hacer::DeFabrica),
            Renglon::Volver => self.volver(),
            Renglon::Salir => return Some(Hacer::Salir),
            Renglon::Movimiento | Renglon::Amenazas => return Some(Hacer::Mover(aqui, 1)),
            Renglon::Brillo | Renglon::General | Renglon::Musica | Renglon::Efectos => {}
        }
        None
    }

    fn titulo(&self) -> &'static str {
        match self.papel {
            Some(Papel::Partidas) => "Partidas",
            Some(Papel::Opciones) => "Opciones",
            Some(Papel::Teclas) => "Controles",
            _ => "",
        }
    }

    fn pie(&self) -> &'static str {
        let aqui = self.renglones().get(self.cursor).copied();
        match (self.papel, aqui) {
            (Some(Papel::Titulo), _) => "",
            _ if self.esperando => "Pulsa la tecla nueva     Esc  dejarla como está",
            (_, Some(Renglon::Ranura(_))) if self.seguro => {
                "Esta partida se pierde del todo.   X  borrarla     W S  dejarla"
            }
            (_, Some(Renglon::Ranura(i))) => match self.ranuras.get(i) {
                Some(EnLaRanura::Guardada { .. }) => {
                    "W S  elegir     Enter  seguirla     X  borrarla     Esc  volver"
                }
                _ => "W S  elegir     Enter  empezar aquí     Esc  volver",
            },
            (Some(Papel::Opciones), Some(Renglon::Teclas | Renglon::Volver)) => {
                "W S  elegir     Enter  aceptar     Esc  volver"
            }
            (Some(Papel::Teclas), _) if se_juega_con_mando() => "Esc  volver",
            (Some(Papel::Opciones), _) => "W S  elegir     A D  cambiar     Esc  volver",
            _ => "W S  elegir     Enter  cambiar     Esc  volver",
        }
    }
}

// --- lo que se cambia --------------------------------------------------------

#[derive(bevy::ecs::system::SystemParam)]
struct Ajustes<'w> {
    brillo: ResMut<'w, Brillo>,
    volumen: ResMut<'w, Volumen>,
    movimiento: ResMut<'w, Movimiento>,
    tension: ResMut<'w, Tension>,
    controles: ResMut<'w, Controles>,
}

impl Ajustes<'_> {
    fn cambiaron(&self) -> bool {
        self.brillo.is_changed()
            || self.volumen.is_changed()
            || self.movimiento.is_changed()
            || self.tension.is_changed()
            || self.controles.is_changed()
    }

    /// Por dónde va un deslizador, de 0 a 10.
    fn paso(&self, r: Renglon) -> Option<u8> {
        Some(match r {
            Renglon::Brillo => self.brillo.paso(),
            Renglon::General => self.volumen.general,
            Renglon::Musica => self.volumen.musica,
            Renglon::Efectos => self.volumen.efectos,
            _ => return None,
        })
    }

    fn poner(&mut self, r: Renglon, paso: u8) {
        let paso = paso.min(VOLUMEN_MAS_ALTO);
        if self.paso(r).is_none_or(|p| p == paso) {
            return;
        }
        match r {
            Renglon::Brillo => self.brillo.poner(paso),
            Renglon::General => self.volumen.general = paso,
            Renglon::Musica => self.volumen.musica = paso,
            Renglon::Efectos => self.volumen.efectos = paso,
            _ => {}
        }
    }

    fn mover(&mut self, r: Renglon, a: i8) {
        match r {
            Renglon::Movimiento => self.movimiento.reducido = !self.movimiento.reducido,
            Renglon::Amenazas if a > 0 => self.tension.siguiente(),
            Renglon::Amenazas => {
                self.tension.siguiente();
                self.tension.siguiente();
            }
            _ => {
                if let Some(p) = self.paso(r) {
                    self.poner(r, p.saturating_add_signed(a));
                }
            }
        }
    }
}

/// Un renglón que se puede señalar con el ratón.
#[derive(Component)]
struct Fila(usize);
/// El riel de un deslizador: el clic lo lleva ahí.
#[derive(Component)]
struct Riel(usize);

fn atender(
    mut menu: ResMut<Menu>,
    mut ajustes: Ajustes,
    mut pulsadas: ResMut<Pulsadas>,
    mut teclado: ResMut<ButtonInput<KeyCode>>,
    mut suene: ResMut<QueSuene>,
    mut salir: MessageWriter<AppExit>,
    raton: Res<ButtonInput<MouseButton>>,
    mut se_movio: MessageReader<CursorMoved>,
    filas: Query<(&RelativeCursorPosition, &Fila)>,
    rieles: Query<(&RelativeCursorPosition, &Riel)>,
) {
    // El ratón quieto no le quita el renglón al teclado.
    let clic = raton.just_pressed(MouseButton::Left);
    let mira_el_raton = se_movio.read().count() > 0 || clic;
    if !menu.abierto() {
        return;
    }
    let antes = (menu.papel, menu.cursor, menu.esperando, menu.seguro);
    // Mirar no cuenta como cambiar: así el papel no se vuelve a montar.
    let m = menu.bypass_change_detection();
    let mut hacer = Vec::new();
    for tecla in pulsadas.todas() {
        hacer.extend(m.tecla(tecla, ajustes.controles.tecla_para(tecla)));
    }
    pulsadas.vaciar();
    teclado.reset_all();
    if !m.esperando && mira_el_raton {
        for (donde, fila) in &filas {
            if !donde.cursor_over() || fila.0 >= m.renglones().len() {
                continue;
            }
            if m.cursor != fila.0 {
                m.cursor = fila.0;
                m.seguro = false;
            }
            if clic {
                hacer.extend(m.aceptar());
            }
        }
        for (donde, riel) in &rieles {
            let Some(r) = m.renglones().get(riel.0).copied() else {
                continue;
            };
            if clic
                && donde.cursor_over()
                && let Some(p) = donde.normalized
            {
                m.cursor = riel.0;
                let paso = ((p.x + 0.5) * 10.0).round().clamp(0.0, 10.0) as u8;
                hacer.push(Hacer::Poner(r, paso));
            }
        }
    }
    for h in hacer {
        match h {
            Hacer::Jugar(i) => m.elegida = Some(i),
            Hacer::Borrar(i) => {
                crate::guardado::borrar_la_ranura(i);
                m.mirar_las_ranuras();
                menu.set_changed();
                suene.0.push(Efecto::NoEncaja);
                return;
            }
            Hacer::Mover(r, a) => {
                ajustes.mover(r, a);
                suene.0.push(Efecto::Boton);
            }
            Hacer::Poner(r, paso) => {
                ajustes.poner(r, paso);
                suene.0.push(Efecto::Boton);
            }
            Hacer::Elegir(i, tecla) => {
                ajustes.controles.poner(MANDOS[i].1, tecla);
                suene.0.push(Efecto::Nudo);
            }
            Hacer::DeFabrica => {
                *ajustes.controles = Controles::default();
                suene.0.push(Efecto::Pagina);
            }
            Hacer::Salir => {
                salir.write(AppExit::Success);
            }
        }
    }
    let ahora = (menu.papel, menu.cursor, menu.esperando, menu.seguro);
    if antes != ahora {
        suene.0.push(if antes.0 != ahora.0 {
            Efecto::Pagina
        } else {
            Efecto::Boton
        });
        menu.set_changed();
    }
}

// --- cómo se ve --------------------------------------------------------------

#[derive(Component)]
struct Papeles;

/// Lo que se lee en un renglón: el nombre y, a la derecha, cómo está.
fn leer_renglon(r: Renglon, m: &Menu, a: &Ajustes) -> (String, String) {
    let solo = |t: &str| (t.to_owned(), String::new());
    match r {
        Renglon::Seguir => solo("Seguir"),
        Renglon::Empezar => solo("Empezar"),
        Renglon::Partidas => solo("Partidas"),
        Renglon::Opciones => solo("Opciones"),
        Renglon::Salir => solo("Salir"),
        Renglon::Volver => solo("Volver"),
        Renglon::Ranura(i) => match m.ranuras.get(i) {
            Some(EnLaRanura::Guardada { titulo, detalle }) => (titulo.clone(), detalle.clone()),
            Some(EnLaRanura::Ilegible) => (
                "No se puede leer".into(),
                "Es de otra versión. Si empiezas aquí, se aparta.".into(),
            ),
            _ => ("Vacía".into(), "Empezar una partida nueva".into()),
        },
        Renglon::Brillo => solo("Brillo"),
        Renglon::General => solo("Volumen general"),
        Renglon::Musica => solo("Música"),
        Renglon::Efectos => solo("Efectos"),
        Renglon::Teclas if se_juega_con_mando() => ("Controles".into(), "ver".into()),
        Renglon::Teclas => ("Controles".into(), "ver y cambiar".into()),
        Renglon::Movimiento => (
            "Reducir movimiento".into(),
            if a.movimiento.reducido { "sí" } else { "no" }.into(),
        ),
        Renglon::Amenazas => ("Amenazas".into(), a.tension.nombre().into()),
        Renglon::Mando(i) if se_juega_con_mando() => {
            let (nombre, boton) = EN_CONTROLES[i];
            (nombre.into(), boton.into())
        }
        Renglon::Mando(i) => {
            let (nombre, tecla) = MANDOS[i];
            let esta = m.cursor == i && m.esperando;
            let elegida = nombre_de(a.controles.tecla_para(tecla)).unwrap_or("?");
            (nombre.into(), if esta { "…" } else { elegida }.into())
        }
        Renglon::DeFabrica => solo("Dejar las de siempre"),
    }
}

fn pintar(
    mut commands: Commands,
    menu: Res<Menu>,
    ajustes: Ajustes,
    piezas: Res<Piezas>,
    assets: Res<AssetServer>,
    camara: Query<Entity, With<crate::portada::CamaraDeFrente>>,
    puestos: Query<Entity, With<Papeles>>,
) {
    if !menu.is_changed() && !(menu.abierto() && ajustes.cambiaron()) {
        return;
    }
    for e in &puestos {
        commands.entity(e).despawn();
    }
    let (Some(papel), Ok(camara)) = (menu.papel, camara.single()) else {
        return;
    };
    let en_el_titulo = papel == Papel::Titulo;
    let renglones = menu.renglones();
    let leidos: Vec<_> = renglones
        .iter()
        .map(|r| (*r, leer_renglon(*r, &menu, &ajustes), ajustes.paso(*r)))
        .collect();
    let escribe = |texto: String, letra: Letra, px: f32, color: Color| {
        (
            Text::new(texto),
            piezas.letra(&assets, letra, px),
            TextColor(color),
        )
    };
    let raiz = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: if en_el_titulo {
                    JustifyContent::FlexEnd
                } else {
                    JustifyContent::Center
                },
                padding: UiRect::bottom(Val::Percent(if en_el_titulo { 4.0 } else { 0.0 })),
                ..default()
            },
            UiTargetCamera(camara),
            GlobalZIndex(50),
            Papeles,
        ))
        .id();
    let mut caja = commands.spawn(Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        padding: if en_el_titulo {
            UiRect::ZERO
        } else {
            UiRect::axes(Val::Px(56.0), Val::Px(34.0))
        },
        row_gap: Val::Px(if papel == Papel::Partidas { 10.0 } else { 6.0 }),
        ..default()
    });
    caja.with_children(|caja| {
        if !en_el_titulo {
            caja.spawn(piezas.fondo(&assets, "panel_pausa"));
            caja.spawn(escribe(
                menu.titulo().into(),
                Letra::Normal,
                32.0,
                piezas.tinta(),
            ));
            let separador = piezas.tam("separador");
            caja.spawn((
                Node {
                    width: Val::Px(separador.x),
                    height: Val::Px(separador.y),
                    margin: UiRect::bottom(Val::Px(6.0)),
                    ..default()
                },
                piezas.nodo(&assets, "separador"),
            ));
        }
        let tamano = match papel {
            Papel::Titulo => Vec2::new(270.0, 50.0),
            Papel::Partidas => Vec2::new(560.0, 82.0),
            Papel::Opciones => Vec2::new(560.0, 46.0),
            Papel::Teclas => Vec2::new(286.0, 42.0),
        };
        let fila = |padre: &mut ChildSpawnerCommands, i: usize, tamano: Vec2| {
            let (r, (nombre, estado), paso) = &leidos[i];
            let con_foco = i == menu.cursor;
            let doble = matches!(r, Renglon::Ranura(_));
            padre
                .spawn((
                    Node {
                        width: Val::Px(tamano.x),
                        height: Val::Px(tamano.y),
                        padding: UiRect::axes(
                            Val::Px(if doble { 62.0 } else { 38.0 }),
                            Val::Px(4.0),
                        ),
                        flex_direction: if doble {
                            FlexDirection::Column
                        } else {
                            FlexDirection::Row
                        },
                        align_items: if doble {
                            AlignItems::FlexStart
                        } else {
                            AlignItems::Center
                        },
                        justify_content: if doble || (estado.is_empty() && paso.is_none()) {
                            JustifyContent::Center
                        } else {
                            JustifyContent::SpaceBetween
                        },
                        ..default()
                    },
                    RelativeCursorPosition::default(),
                    Fila(i),
                ))
                .with_children(|f| {
                    let papel = if con_foco {
                        "boton_foco"
                    } else {
                        "boton_normal"
                    };
                    f.spawn(piezas.fondo(&assets, papel));
                    let nombre = match r {
                        Renglon::Ranura(n) => format!("{}.  {nombre}", n + 1),
                        _ => nombre.clone(),
                    };
                    let px = if matches!(r, Renglon::Mando(_)) {
                        17.0
                    } else {
                        20.0
                    };
                    f.spawn(escribe(nombre, Letra::Normal, px, piezas.tinta()));
                    if let Some(paso) = paso {
                        f.spawn(deslizador(&piezas, &assets, i))
                            .with_children(|riel| {
                                riel.spawn(nudo(&piezas, &assets, *paso));
                            });
                    } else if !estado.is_empty() {
                        let letra = if doble { Letra::Mano } else { Letra::Normal };
                        f.spawn((
                            escribe(
                                estado.clone(),
                                letra,
                                if doble { 21.0 } else { 17.0 },
                                piezas.mano(),
                            ),
                            // La tecla de un mando ya es la elegida.
                            crate::controles::TalCual,
                        ));
                    }
                });
        };
        if papel == Papel::Teclas {
            // Dos columnas, y debajo lo demás.
            let mitad = MANDOS.len() / 2;
            caja.spawn(Node {
                column_gap: Val::Px(12.0),
                ..default()
            })
            .with_children(|dos| {
                for columna in 0..2 {
                    dos.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(5.0),
                        ..default()
                    })
                    .with_children(|c| {
                        for i in columna * mitad..(columna + 1) * mitad {
                            fila(c, i, tamano);
                        }
                    });
                }
            });
            caja.spawn((
                Node {
                    margin: UiRect::vertical(Val::Px(4.0)),
                    ..default()
                },
                escribe(
                    if se_juega_con_mando() {
                        "El clic de la palanca derecha enseña los de cada momento."
                    } else {
                        "Las flechas, Enter y Esc sirven siempre. Correr va con Mayús."
                    }
                    .into(),
                    Letra::Mano,
                    19.0,
                    piezas.mano(),
                ),
            ));
            for i in MANDOS.len()..leidos.len() {
                fila(caja, i, tamano);
            }
        } else {
            for (i, leido) in leidos.iter().enumerate() {
                let t = if papel == Papel::Partidas && leido.0 == Renglon::Volver {
                    Vec2::new(270.0, 46.0)
                } else {
                    tamano
                };
                fila(caja, i, t);
            }
        }
        if !en_el_titulo {
            caja.spawn((
                Node {
                    margin: UiRect::top(Val::Px(8.0)),
                    ..default()
                },
                escribe(menu.pie().into(), Letra::Cursiva, 15.0, piezas.mano()),
            ));
        }
    });
    let caja = caja.id();
    commands.entity(raiz).add_child(caja);
}

const ANCHO_DEL_RIEL: f32 = 230.0;

fn deslizador(piezas: &Piezas, assets: &AssetServer, i: usize) -> impl Bundle {
    (
        Node {
            width: Val::Px(ANCHO_DEL_RIEL),
            height: Val::Px(20.0),
            ..default()
        },
        piezas.nodo(assets, "deslizador_riel"),
        RelativeCursorPosition::default(),
        Riel(i),
    )
}

fn nudo(piezas: &Piezas, assets: &AssetServer, paso: u8) -> impl Bundle {
    let lado = 30.0;
    let x = ANCHO_DEL_RIEL * f32::from(paso) / 10.0 - lado / 2.0;
    (
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(x),
            top: Val::Px(-5.0),
            width: Val::Px(lado),
            height: Val::Px(lado),
            ..default()
        },
        piezas.nodo(assets, "deslizador_nudo"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn los_sistemas_no_se_pisan() {
        let mut mundo = World::new();
        IntoSystem::into_system(atender).initialize(&mut mundo);
        IntoSystem::into_system(pintar).initialize(&mut mundo);
    }

    fn llena() -> EnLaRanura {
        EnLaRanura::Guardada {
            titulo: "Círculo 0 · El Valle".into(),
            detalle: String::new(),
        }
    }

    fn titulo(ranuras: [EnLaRanura; 3], ultima: usize) -> Menu {
        Menu {
            papel: Some(Papel::Titulo),
            ranuras: ranuras.to_vec(),
            ultima,
            ..default()
        }
    }

    fn da(m: &mut Menu, t: KeyCode) -> Option<Hacer> {
        m.tecla(t, t)
    }

    #[test]
    fn la_primera_vez_se_empieza_y_despues_se_sigue_la_ultima() {
        use EnLaRanura::{Ilegible, Vacia};
        let mut m = titulo([Vacia, Vacia, Vacia], 0);
        assert_eq!(m.renglones()[0], Renglon::Empezar);
        assert_eq!(da(&mut m, KeyCode::Enter), Some(Hacer::Jugar(0)));
        let mut m = titulo([Vacia, Vacia, llena()], 2);
        assert_eq!(m.renglones()[0], Renglon::Seguir);
        assert_eq!(da(&mut m, KeyCode::Enter), Some(Hacer::Jugar(2)));
        // Una que no se puede leer no se pisa sin elegirla.
        let mut m = titulo([Ilegible, Vacia, Vacia], 0);
        assert_eq!(da(&mut m, KeyCode::Enter), Some(Hacer::Jugar(1)));
        // Del título no se sale con Esc.
        da(&mut m, KeyCode::Escape);
        assert_eq!(m.papel, Some(Papel::Titulo));
    }

    #[test]
    fn borrar_una_partida_pide_dos_veces_y_moverse_lo_retira() {
        let mut m = titulo([llena(), llena(), EnLaRanura::Vacia], 0);
        da(&mut m, KeyCode::KeyS);
        da(&mut m, KeyCode::Enter);
        assert_eq!(m.papel, Some(Papel::Partidas));
        assert_eq!(da(&mut m, KeyCode::KeyX), None);
        da(&mut m, KeyCode::KeyS);
        assert_eq!(da(&mut m, KeyCode::KeyX), None);
        assert_eq!(da(&mut m, KeyCode::KeyX), Some(Hacer::Borrar(1)));
        // La vacía no tiene nada que borrar.
        da(&mut m, KeyCode::KeyS);
        da(&mut m, KeyCode::KeyX);
        assert!(!m.seguro);
        assert_eq!(da(&mut m, KeyCode::Enter), Some(Hacer::Jugar(2)));
        // Al volver, el cursor está donde estaba.
        da(&mut m, KeyCode::Escape);
        assert_eq!((m.papel, m.cursor), (Some(Papel::Titulo), 1));
    }

    #[test]
    fn desde_la_pausa_esc_deshace_el_camino_y_cierra() {
        let mut m = Menu::default();
        m.abrir_opciones();
        assert_eq!(
            da(&mut m, KeyCode::ArrowRight),
            Some(Hacer::Mover(Renglon::Brillo, 1))
        );
        for _ in 0..4 {
            da(&mut m, KeyCode::KeyS);
        }
        da(&mut m, KeyCode::Enter);
        assert_eq!(m.papel, Some(Papel::Teclas));
        da(&mut m, KeyCode::Escape);
        assert_eq!(m.papel, Some(Papel::Opciones));
        da(&mut m, KeyCode::Escape);
        assert!(!m.abierto());
    }

    #[test]
    fn se_elige_la_tecla_que_se_pulsa_y_no_la_que_hace() {
        let mut m = Menu {
            papel: Some(Papel::Teclas),
            ..default()
        };
        // A la otra columna y vuelta.
        da(&mut m, KeyCode::KeyD);
        assert_eq!(m.cursor, MANDOS.len() / 2);
        da(&mut m, KeyCode::KeyA);
        da(&mut m, KeyCode::Enter);
        assert!(m.esperando);
        // Una que no se puede elegir deja esperando; Esc lo deja.
        assert_eq!(da(&mut m, KeyCode::F5), None);
        assert!(m.esperando);
        assert_eq!(
            m.tecla(KeyCode::KeyE, KeyCode::KeyP),
            Some(Hacer::Elegir(0, KeyCode::KeyP))
        );
        da(&mut m, KeyCode::Enter);
        da(&mut m, KeyCode::Escape);
        assert!(!m.esperando && m.abierto());
    }

    #[test]
    fn todas_las_opciones_pedidas_estan() {
        let m = Menu {
            papel: Some(Papel::Opciones),
            ..default()
        };
        let r = m.renglones();
        for falta in [
            Renglon::Brillo,
            Renglon::General,
            Renglon::Musica,
            Renglon::Efectos,
            Renglon::Teclas,
        ] {
            assert!(r.contains(&falta), "{falta:?}");
        }
    }
}
