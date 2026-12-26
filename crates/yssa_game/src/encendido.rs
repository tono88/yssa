//! Lo que está encendido y lo que está vivo sin moverse del sitio.
//!
//! La tecnología del Valle se ve en marcha: los pilotos y las agujas de la
//! estación de bombeo, la cámara del laboratorio, el cerco y los cables de
//! la meseta, la consola de la cápsula. Las lumbres tiemblan, las ollas
//! echan vaho y, al caer la luz, las ventanas se van encendiendo una a una.
//!
//! Los grandes árboles no se mueven, y aquí tampoco: que respiran hay que
//! descubrirlo con el cordel. Lo que se mueve es la luz entre sus hojas, la
//! sombra que echan y el sedimento que cae de ellos.
//!
//! Nada de esto toca las reglas. Los ritmos están en
//! `yssa_core::encendido`; los sitios, en `assets/mapas/encendido.ron` y
//! `assets/mapas/valle_c0/ventanas.ron`. Con «reducir movimiento» las luces
//! siguen encendidas, pero quietas. Dentro de la cápsula, en primera
//! persona, lo encendido lo lleva `capsula.rs`.

use std::f32::consts::TAU;

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::sprite::Anchor;
use yssa_core::encendido::{self as reglas, Cosa, Cuando, Ritmo, azar};

use crate::clima::ClimaDelValle;
use crate::hojas::{Hojas, a_px_del_juego};
use crate::interfaz::Movimiento;
use crate::relieve::{DePie, LuzDelDia, Mancha, Relieve, z_de_pie};
use crate::valle::{Copas, DelMapa, Juego, MapaDelValle, SeDesvanece, a_mundo};

const ENCENDIDO_RON: &str = include_str!("../../../assets/mapas/encendido.ron");
const VENTANAS_RON: &str = include_str!("../../../assets/mapas/valle_c0/ventanas.ron");

/// Las hojas del mapa por su carpeta, en el orden de `hojas.rs`.
const CARPETAS: [&str; 5] = ["valle_c0", "poniente", "meseta", "regreso", "interiores"];
/// El grupo que solo se ve con la cápsula cerrada.
const POR_DENTRO: &str = "capsula_por_dentro";

/// La luz, pegada al papel y bajo quien pisa; su resplandor, por encima del
/// velo de la noche.
const Z_LUZ: f32 = 1.7;
const Z_AGUJA: f32 = 1.72;
const Z_RESPLANDOR: f32 = 2.82;
const Z_VAHO: f32 = 2.5;
const Z_LUZ_EN_EL_SUELO: f32 = 1.25;
const Z_SEDIMENTO: f32 = 2.62;

const TINTA: Color = Color::srgb(0.29, 0.20, 0.16);
const ESFERA: Color = Color::srgb(0.95, 0.92, 0.82);
const LAMPARA: Color = Color::srgb(1.0, 0.82, 0.46);

/// Los dos grandes árboles: dónde pisan sus troncos (los de `relieve.py`).
const TRONCOS: [(f32, f32); 2] = [(3040.0, 1468.0), (3666.0, 1539.0)];
/// Lo que cubren sus copas: centro y radios, en px del mapa.
const COPAS: [((f32, f32), (f32, f32)); 2] = [
    ((3060.0, 1390.0), (290.0, 480.0)),
    ((3580.0, 1390.0), (320.0, 480.0)),
];
/// El suelo al que llega la luz que dejan pasar.
const AL_PIE: [((f32, f32), (f32, f32)); 2] = [
    ((3040.0, 1650.0), (430.0, 270.0)),
    ((3640.0, 1700.0), (390.0, 250.0)),
];
const HOJAS_CON_LUZ: usize = 110;
const HOJAS_EN_SOMBRA: usize = 50;
const CLAROS_EN_EL_SUELO: usize = 84;
const LUCES_DEL_TRONCO: usize = 11;
const SEDIMENTO: usize = 30;
/// Al pasar por debajo la copa se aclara mucho; su luz, no tanto.
const COPA_AL_PASO: f32 = 0.6;

/// Un disco de borde limpio, para esferas y pernos.
#[derive(Resource)]
struct Disco(Handle<Image>);

impl FromWorld for Disco {
    fn from_world(mundo: &mut World) -> Self {
        const LADO: u32 = 48;
        let c = (LADO as f32 - 1.0) / 2.0;
        let imagen = pintada(LADO, LADO, |x, y| ((c - (x - c).hypot(y - c)) / 2.5, 1.0));
        Disco(mundo.resource_mut::<Assets<Image>>().add(imagen))
    }
}

/// Un cristal encendido, con la cruz de la ventana sin tapar.
#[derive(Resource)]
struct Cristal(Handle<Image>);

impl FromWorld for Cristal {
    fn from_world(mundo: &mut World) -> Self {
        const MIDE: (u32, u32) = (36, 45);
        let imagen = pintada(MIDE.0, MIDE.1, |x, y| {
            let (cx, cy) = (MIDE.0 as f32 / 2.0 - 0.5, MIDE.1 as f32 / 2.0 - 0.5);
            let (dx, dy) = ((x - cx).abs(), (y - cy).abs());
            let cruz = ((dx.min(dy) - 0.8) / 1.6).clamp(0.25, 1.0);
            let canto = (cx - dx).min(cy - dy) / 2.0 + 0.35;
            // Más claro hacia dentro: la lámpara está al fondo del cuarto.
            (cruz * canto.min(1.0), 1.0 - 0.16 * (dx / cx).max(dy / cy))
        });
        Cristal(mundo.resource_mut::<Assets<Image>>().add(imagen))
    }
}

/// Un dibujo hecho de una regla: lo que tapa y lo claro que es cada punto.
fn pintada(ancho: u32, alto: u32, punto: impl Fn(f32, f32) -> (f32, f32)) -> Image {
    let datos = (0..ancho * alto)
        .flat_map(|i| {
            let (alfa, claro) = punto((i % ancho) as f32, (i / ancho) as f32);
            let c = (claro.clamp(0.0, 1.0) * 255.0) as u8;
            [c, c, c, (alfa.clamp(0.0, 1.0) * 255.0) as u8]
        })
        .collect();
    Image::new(
        Extent3d {
            width: ancho,
            height: alto,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        datos,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// Dónde y en qué círculos está algo encendido.
#[derive(Component, Clone, Copy)]
struct De {
    hoja: usize,
    desde: u8,
    hasta: u8,
    por_dentro: bool,
}

/// Lo que se mueve o alumbra en una hoja.
#[derive(Component, Clone)]
enum Vive {
    Luz {
        ritmo: Ritmo,
        semilla: f32,
        /// Lo que se ve cuando alumbra del todo.
        tope: f32,
        cuando: Cuando,
    },
    Aguja {
        angulo: f32,
        tiembla: f32,
        semilla: f32,
    },
    /// Una manecilla: la del minutero o la de las horas.
    Manecilla {
        minutero: bool,
    },
    Muesca {
        centro: Vec2,
        radio: Vec2,
        vuelta: f32,
        fase: f32,
    },
    Vaho {
        boca: Vec2,
        fase: f32,
    },
    Senal {
        puntos: Vec<(f32, f32)>,
        cada: f32,
        fase: f32,
    },
    /// Lo que está ahí sin más: la cara de una esfera.
    Quieto,
}

fn mancha(imagen: &Handle<Image>, color: Color, mide: Vec2) -> Sprite {
    Sprite {
        image: imagen.clone(),
        color: color.with_alpha(0.0),
        custom_size: Some(mide),
        ..default()
    }
}

/// Una raya que gira por su pie.
fn raya(largo: f32, grueso: f32) -> impl Bundle {
    (
        Sprite {
            color: TINTA.with_alpha(0.0),
            custom_size: Some(Vec2::new(grueso, largo)),
            ..default()
        },
        Anchor(Vec2::new(0.0, -0.36)),
    )
}

fn encender(
    mut commands: Commands,
    hojas: Res<Hojas>,
    borroso: Res<Mancha>,
    disco: Res<Disco>,
    mapa: Res<MapaDelValle>,
) {
    let grupos = reglas::leer(ENCENDIDO_RON).expect("assets/mapas/encendido.ron debe cargar");
    let mut n = 0.0;
    for g in &grupos {
        let hoja = CARPETAS
            .iter()
            .position(|c| *c == g.hoja)
            .unwrap_or_else(|| panic!("encendido.ron: no hay hoja «{}»", g.hoja));
        let de = De {
            hoja,
            desde: g.desde,
            hasta: g.hasta,
            por_dentro: g.nombre == POR_DENTRO,
        };
        let suelo = &hojas.mapas()[hoja];
        let en_el_mundo = |p: (f32, f32)| a_mundo(suelo, a_px_del_juego(hoja, p));
        for cosa in &g.cosas {
            n += 1.0;
            let semilla = azar(n);
            let comun = |p: Vec2, z: f32, vive: Vive| {
                (
                    Transform::from_translation(p.extend(z)),
                    vive,
                    de,
                    SeDesvanece(0.0),
                    DelMapa,
                )
            };
            match cosa {
                Cosa::Luz {
                    en,
                    color: (r, g, b),
                    mide,
                    halo,
                    ritmo,
                    cuando,
                } => {
                    let p = en_el_mundo(*en);
                    let color = Color::srgb(*r, *g, *b);
                    let luz = |tope| Vive::Luz {
                        ritmo: *ritmo,
                        semilla,
                        tope,
                        cuando: *cuando,
                    };
                    // El borde es suave: se dibuja algo mayor para que el
                    // cuerpo de la luz llene lo pintado.
                    commands.spawn((
                        mancha(&borroso.0, color, Vec2::from(*mide) * 1.5),
                        comun(p, Z_LUZ, luz(0.95)),
                    ));
                    if *halo > 0.0 {
                        commands.spawn((
                            mancha(&borroso.0, color, Vec2::splat(*halo)),
                            comun(p, Z_RESPLANDOR, luz(0.42)),
                        ));
                    }
                }
                Cosa::Aguja {
                    en,
                    largo,
                    angulo,
                    tiembla,
                } => {
                    let p = en_el_mundo(*en);
                    commands.spawn((
                        mancha(&disco.0, ESFERA, Vec2::splat(largo * 2.2)),
                        comun(p, Z_LUZ, Vive::Quieto),
                    ));
                    commands.spawn((
                        raya(*largo, 1.6),
                        comun(
                            p,
                            Z_AGUJA,
                            Vive::Aguja {
                                angulo: *angulo,
                                tiembla: *tiembla,
                                semilla,
                            },
                        ),
                    ));
                }
                Cosa::Reloj { en, radio } => {
                    let p = en_el_mundo(*en);
                    commands.spawn((
                        mancha(&disco.0, ESFERA, Vec2::splat(radio * 2.0)),
                        comun(p, Z_LUZ, Vive::Quieto),
                    ));
                    for (minutero, largo, grueso) in [(true, 0.92, 1.3), (false, 0.62, 2.0)] {
                        commands.spawn((
                            raya(radio * largo, grueso),
                            comun(p, Z_AGUJA, Vive::Manecilla { minutero }),
                        ));
                    }
                }
                Cosa::Volante { en, radio, vuelta } => {
                    let centro = en_el_mundo(*en);
                    for i in 0..3 {
                        commands.spawn((
                            mancha(&disco.0, TINTA, Vec2::new(6.0, 5.0)),
                            comun(
                                centro,
                                Z_LUZ,
                                Vive::Muesca {
                                    centro,
                                    radio: Vec2::from(*radio),
                                    vuelta: *vuelta,
                                    fase: i as f32 / 3.0,
                                },
                            ),
                        ));
                    }
                }
                Cosa::Vaho { en } => {
                    let boca = en_el_mundo(*en);
                    for i in 0..3 {
                        commands.spawn((
                            mancha(&borroso.0, Color::srgb(0.98, 0.97, 0.94), Vec2::splat(15.0)),
                            comun(
                                boca,
                                Z_VAHO,
                                Vive::Vaho {
                                    boca,
                                    fase: semilla + i as f32 / 3.0,
                                },
                            ),
                        ));
                    }
                }
                Cosa::Cable {
                    puntos,
                    color: (r, g, b),
                    cada,
                } => {
                    let puntos: Vec<(f32, f32)> =
                        puntos.iter().map(|p| en_el_mundo(*p).into()).collect();
                    for i in 0..2 {
                        let fase = semilla + i as f32 * 0.5;
                        for (lado, z) in [(8.0, Z_LUZ), (24.0, Z_RESPLANDOR)] {
                            commands.spawn((
                                mancha(&borroso.0, Color::srgb(*r, *g, *b), Vec2::splat(lado)),
                                comun(
                                    Vec2::ZERO,
                                    z,
                                    Vive::Senal {
                                        puntos: puntos.clone(),
                                        cada: *cada,
                                        fase,
                                    },
                                ),
                            ));
                        }
                    }
                }
            }
        }
    }
    plantar_la_luz(&mut commands, &borroso.0, &mapa);
}

/// Cuánto se ha ido y cuánto le queda a algo que nace, vive y se va: 0 en
/// los extremos y 1 en medio.
fn nace_y_se_va(u: f32) -> f32 {
    (u * 6.0).min(1.0) * ((1.0 - u) * 3.0).min(1.0)
}

fn animar(
    time: Res<Time>,
    movimiento: Res<Movimiento>,
    juego: Res<Juego>,
    hojas: Res<Hojas>,
    luz: Res<LuzDelDia>,
    mut cosas: Query<(&De, &Vive, &mut Transform, &mut SeDesvanece)>,
) {
    let quieto = movimiento.reducido;
    let t = if quieto { 0.0 } else { time.elapsed_secs() };
    let circulo = juego.partida.guion.circulo;
    let cerrada = hojas.capsula_a_la_vista(&juego.partida);
    let (h, m) = juego.partida.instante_visible().hora;
    let minuto = f32::from(h) * 60.0 + f32::from(m);
    for (de, vive, mut tr, mut ver) in &mut cosas {
        if de.hoja != hojas.actual() {
            continue;
        }
        let esta = (de.desde..=de.hasta).contains(&circulo) && de.por_dentro == cerrada;
        let alfa = match vive {
            _ if !esta => 0.0,
            Vive::Luz {
                ritmo,
                semilla,
                tope,
                cuando,
            } => {
                let cuanto = if quieto {
                    ritmo.quieto()
                } else {
                    ritmo.cuanto(t, *semilla)
                };
                let toca = match cuando {
                    Cuando::Siempre => 1.0,
                    Cuando::DeNoche => luz.noche,
                };
                cuanto * tope * toca
            }
            Vive::Aguja {
                angulo,
                tiembla,
                semilla,
            } => {
                let a = reglas::aguja(*angulo, *tiembla, t, *semilla);
                tr.rotation = Quat::from_rotation_z(-a.to_radians());
                1.0
            }
            Vive::Manecilla { minutero } => {
                let vuelta = if *minutero { 60.0 } else { 720.0 };
                tr.rotation = Quat::from_rotation_z(-(minuto / vuelta).fract() * TAU);
                1.0
            }
            Vive::Muesca {
                centro,
                radio,
                vuelta,
                fase,
            } => {
                let a = (t / vuelta + fase).fract() * TAU;
                let p = *centro + Vec2::from_angle(a) * *radio * 0.72;
                tr.translation.x = p.x;
                tr.translation.y = p.y;
                0.75
            }
            Vive::Vaho { boca, fase } => {
                let u = (t / 3.4 + fase).fract();
                let p = *boca + Vec2::new((u * 6.0 + fase * TAU).sin() * 3.0, 4.0 + u * 26.0);
                tr.translation.x = p.x;
                tr.translation.y = p.y;
                tr.scale = Vec3::splat(0.8 + 1.3 * u);
                0.34 * nace_y_se_va(u)
            }
            Vive::Senal { puntos, cada, fase } => {
                let u = (t / cada + fase).fract();
                let p = reglas::en_la_linea(puntos, u);
                tr.translation.x = p.0;
                tr.translation.y = p.1;
                0.9 * nace_y_se_va(u)
            }
            Vive::Quieto => 1.0,
        };
        if ver.0 != alfa {
            ver.0 = alfa;
        }
    }
}

// --- las ventanas ------------------------------------------------------------------

/// El cristal de una ventana, o su resplandor.
#[derive(Component)]
struct Ventana {
    semilla: f32,
    /// Donde siempre queda alguien despierto.
    vela: bool,
    tope: f32,
}

/// Las ventanas cuelgan de su casa: se ponen de pie y se aclaran con ella.
fn abrir_las_ventanas(
    mut commands: Commands,
    relieve: Res<Relieve>,
    (borroso, cristal): (Res<Mancha>, Res<Cristal>),
    casas: Query<(Entity, &DePie), Added<DePie>>,
) {
    if casas.is_empty() {
        return;
    }
    let ventanas: Vec<(usize, Vec<(f32, f32)>)> =
        ron::from_str(VENTANAS_RON).expect("assets/mapas/valle_c0/ventanas.ron debe cargar");
    for (casa, de) in &casas {
        let puesto = &relieve.0.puestos[de.0];
        let Some((_, suyas)) = ventanas.iter().find(|(pieza, _)| *pieza == puesto.pieza) else {
            continue;
        };
        commands.entity(casa).with_children(|c| {
            for (i, (x, y)) in suyas.iter().enumerate() {
                let semilla = azar(de.0 as f32 * 7.0 + i as f32);
                let vela = puesto.humo.is_some() && i == 0;
                c.spawn((
                    mancha(&cristal.0, LAMPARA, Vec2::new(12.0, 15.0)),
                    Transform::from_xyz(*x, *y, 1e-5),
                    SeDesvanece(0.0),
                    Ventana {
                        semilla,
                        vela,
                        tope: 0.95,
                    },
                ));
                c.spawn((
                    mancha(&borroso.0, LAMPARA, Vec2::new(46.0, 44.0)),
                    Transform::from_xyz(*x, *y, Z_RESPLANDOR - z_de_pie(puesto.orden)),
                    SeDesvanece(0.0),
                    Ventana {
                        semilla,
                        vela,
                        tope: 0.62,
                    },
                ));
            }
        });
    }
}

fn encender_las_ventanas(
    time: Res<Time>,
    movimiento: Res<Movimiento>,
    juego: Res<Juego>,
    hojas: Res<Hojas>,
    casas: Query<&SeDesvanece, (With<DePie>, Without<Ventana>)>,
    mut ventanas: Query<(&Ventana, &ChildOf, &mut SeDesvanece)>,
) {
    if !hojas.en_el_valle() {
        return;
    }
    let (h, m) = juego.partida.instante_visible().hora;
    let hora = f32::from(h) + f32::from(m) / 60.0;
    let t = time.elapsed_secs();
    for (v, de, mut ver) in &mut ventanas {
        let casa = casas.get(de.parent()).map_or(1.0, |c| c.0);
        let luz = reglas::ventana(hora, v.semilla, v.vela);
        let alfa = if luz <= 0.0 {
            0.0
        } else if movimiento.reducido {
            luz * v.tope * casa
        } else {
            luz * Ritmo::Fijo.cuanto(t, v.semilla) * v.tope * casa
        };
        if ver.0 != alfa {
            ver.0 = alfa;
        }
    }
}

// --- los grandes árboles -----------------------------------------------------------

/// La luz (o la sombra) de las hojas en un sitio que no se mueve.
#[derive(Component)]
struct EntreHojas {
    sitio: Vec2,
    semilla: f32,
    /// Lo que tarda en ir y venir.
    cada: f32,
    tope: f32,
    /// Cuánto la corre el aire, en px.
    cede: f32,
    /// Si es luz: con el sol se va.
    de_sol: bool,
}

/// Un grano de sedimento que se desprende y baja.
#[derive(Component)]
struct Grano {
    arriba: Vec2,
    semilla: f32,
}

/// Un punto al azar dentro de una elipse.
fn en_la_elipse(((cx, cy), (rx, ry)): ((f32, f32), (f32, f32)), n: f32) -> (f32, f32) {
    let r = azar(n + 0.31).sqrt();
    let (s, c) = (azar(n + 0.77) * TAU).sin_cos();
    (cx + rx * r * c, cy + ry * r * s)
}

const LUZ_VERDE: Color = Color::srgb(1.0, 0.97, 0.58);
const LUZ_DE_SOL: Color = Color::srgb(1.0, 0.92, 0.62);
/// En el suelo, casi el blanco del papel.
const CLARO: Color = Color::srgb(1.0, 0.98, 0.84);
const SOMBRA_DE_HOJA: Color = Color::srgb(0.20, 0.26, 0.28);

/// Los claros que la luz deja en el suelo y el sedimento que cae.
fn plantar_la_luz(commands: &mut Commands, borroso: &Handle<Image>, mapa: &MapaDelValle) {
    for i in 0..CLAROS_EN_EL_SUELO {
        let n = 400.0 + i as f32;
        let sitio = a_mundo(&mapa.0, en_la_elipse(AL_PIE[i % 2], n));
        let lado = 22.0 + 34.0 * azar(n + 0.1);
        // Uno de cada tres es la sombra de una hoja, no un claro.
        let de_sol = i % 3 != 2;
        commands.spawn((
            mancha(
                borroso,
                if de_sol { CLARO } else { SOMBRA_DE_HOJA },
                Vec2::new(lado * 1.4, lado),
            ),
            Transform::from_translation(sitio.extend(Z_LUZ_EN_EL_SUELO)),
            EntreHojas {
                sitio,
                semilla: azar(n + 0.2),
                cada: 5.0 + 5.0 * azar(n + 0.3),
                tope: if de_sol { 0.66 } else { 0.26 },
                cede: 9.0,
                de_sol,
            },
            SeDesvanece(0.0),
            DelMapa,
        ));
    }
    for i in 0..SEDIMENTO {
        let n = 700.0 + i as f32;
        let arriba = a_mundo(&mapa.0, en_la_elipse(AL_PIE[i % 2], n)) + Vec2::Y * 130.0;
        commands.spawn((
            mancha(
                borroso,
                Color::srgb(0.93, 0.78, 0.52),
                Vec2::splat(5.0 + 4.0 * azar(n + 0.4)),
            ),
            Transform::from_translation(arriba.extend(Z_SEDIMENTO)),
            Grano {
                arriba,
                semilla: azar(n + 0.5),
            },
            SeDesvanece(0.0),
            DelMapa,
        ));
    }
}

/// La luz que se corre por la corteza cuelga del tronco; la de las hojas,
/// de las copas, y se aclara y se acerca con ellas.
fn posar_la_luz(
    mut commands: Commands,
    relieve: Res<Relieve>,
    borroso: Res<Mancha>,
    mapa: Res<MapaDelValle>,
    troncos: Query<(Entity, &DePie), Added<DePie>>,
    copas: Query<Entity, Added<Copas>>,
) {
    for (tronco, de) in &troncos {
        let puesto = &relieve.0.puestos[de.0];
        let es = |t: &(f32, f32)| (t.0 - puesto.sitio.0).hypot(t.1 - puesto.sitio.1) < 4.0;
        let Some(cual) = TRONCOS.iter().position(es) else {
            continue;
        };
        commands.entity(tronco).with_children(|c| {
            for i in 0..LUCES_DEL_TRONCO {
                let n = 900.0 + (cual * 100 + i) as f32;
                let de_sol = i % 3 != 2;
                // En px del recorte, que va al doble en el mapa.
                let alto = 6.0 + 250.0 * (i as f32 + azar(n)) / LUCES_DEL_TRONCO as f32;
                let sitio = Vec2::new((azar(n + 0.6) - 0.5) * 140.0, alto);
                let lado = 18.0 + 20.0 * azar(n + 0.7);
                // El tronco se pierde hacia arriba, y la luz con él.
                let se_pierde = 1.0 - ((alto - 140.0) / 200.0).clamp(0.0, 1.0);
                c.spawn((
                    mancha(
                        &borroso.0,
                        if de_sol { LUZ_DE_SOL } else { SOMBRA_DE_HOJA },
                        Vec2::new(lado, lado * 1.8),
                    ),
                    Transform::from_translation(sitio.extend(1e-5)),
                    EntreHojas {
                        sitio,
                        semilla: azar(n + 0.8),
                        cada: 6.0 + 6.0 * azar(n + 0.9),
                        tope: if de_sol { 0.46 } else { 0.24 } * se_pierde,
                        cede: 5.0,
                        de_sol,
                    },
                    SeDesvanece(0.0),
                ));
            }
        });
    }
    for copa in &copas {
        commands.entity(copa).with_children(|c| {
            for i in 0..HOJAS_CON_LUZ + HOJAS_EN_SOMBRA {
                let n = 1200.0 + i as f32;
                let de_sol = i < HOJAS_CON_LUZ;
                let sitio = a_mundo(&mapa.0, en_la_elipse(COPAS[i % 2], n));
                let lado = if de_sol { 12.0 } else { 26.0 } + 22.0 * azar(n + 0.1);
                c.spawn((
                    mancha(
                        &borroso.0,
                        if de_sol { LUZ_VERDE } else { SOMBRA_DE_HOJA },
                        Vec2::new(lado * 1.7, lado),
                    ),
                    Transform::from_translation(sitio.extend(0.01))
                        .with_rotation(Quat::from_rotation_z(azar(n + 0.2) * TAU)),
                    EntreHojas {
                        sitio,
                        semilla: azar(n + 0.3),
                        cada: 3.5 + 5.0 * azar(n + 0.4),
                        tope: if de_sol { 0.62 } else { 0.20 },
                        cede: 3.0,
                        de_sol,
                    },
                    SeDesvanece(0.0),
                ));
            }
        });
    }
}

/// Cuánto se ve la luz entre las hojas a los `t` segundos. Con más aire las
/// hojas se abren y se cierran más deprisa.
fn entre_hojas(t: f32, cada: f32, semilla: f32) -> f32 {
    let a = (t / cada + semilla) * TAU;
    // Dos vaivenes que no casan: nunca se repite igual.
    let v = 0.5 + 0.32 * a.sin() + 0.18 * (a * 1.73 + semilla * 9.0).sin();
    v * v * (3.0 - 2.0 * v)
}

fn correr_la_luz(
    time: Res<Time>,
    movimiento: Res<Movimiento>,
    hojas: Res<Hojas>,
    (clima, luz): (Res<ClimaDelValle>, Res<LuzDelDia>),
    padres: Query<&Sprite, (Without<EntreHojas>, Without<Grano>)>,
    mut claros: Query<(
        &EntreHojas,
        Option<&ChildOf>,
        &mut Transform,
        &mut SeDesvanece,
    )>,
    mut granos: Query<(&Grano, &mut Transform, &mut SeDesvanece), Without<EntreHojas>>,
    mut reloj: Local<f32>,
) {
    if !hojas.en_el_valle() {
        return;
    }
    let aire = clima.aire();
    // El aire acelera su reloj, no el valor: así no da saltos al cambiar.
    if !movimiento.reducido {
        *reloj += time.delta_secs() * (0.6 + 1.1 * aire);
    }
    let t = *reloj;
    let sol = luz.sol.fuerza;
    for (e, de, mut tr, mut ver) in &mut claros {
        let encima = de
            .and_then(|de| padres.get(de.parent()).ok())
            .map_or(1.0, |s| s.color.alpha().max(COPA_AL_PASO));
        let hora = if e.de_sol { sol } else { 0.35 + 0.65 * sol };
        let alfa = e.tope * hora * encima * entre_hojas(t, e.cada, e.semilla);
        if ver.0 != alfa {
            ver.0 = alfa;
        }
        if alfa <= 0.0 {
            continue;
        }
        let corre = (t * 0.55 + e.semilla * TAU).sin() * e.cede * (0.35 + aire);
        tr.translation.x = e.sitio.x + corre;
        tr.translation.y = e.sitio.y + corre * 0.3;
    }
    for (g, mut tr, mut ver) in &mut granos {
        // Con el movimiento reducido no cae nada.
        if movimiento.reducido {
            ver.0 = 0.0;
            continue;
        }
        let u = (t / (13.0 + 7.0 * g.semilla) + g.semilla).fract();
        let mece = (u * 14.0 + g.semilla * TAU).sin() * 11.0;
        tr.translation.x = g.arriba.x + mece + aire * 50.0 * u;
        tr.translation.y = g.arriba.y - 150.0 * u;
        ver.0 = 0.85 * nace_y_se_va(u) * (0.35 + 0.65 * sol);
    }
}

pub struct EncendidoPlugin;

impl Plugin for EncendidoPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Disco>()
            .init_resource::<Cristal>()
            .add_systems(PostStartup, encender)
            .add_systems(
                Update,
                (
                    (abrir_las_ventanas, posar_la_luz),
                    (animar, encender_las_ventanas, correr_la_luz),
                )
                    .chain()
                    .before(crate::valle::desvanecer_al_subir),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn relieve() -> Relieve {
        Relieve::default()
    }

    #[test]
    fn los_troncos_de_los_grandes_arboles_estan_donde_se_les_busca() {
        let r = relieve();
        for t in TRONCOS {
            let hay = r.0.puestos.iter().filter(|p| {
                (p.sitio.0 - t.0).hypot(p.sitio.1 - t.1) < 4.0 && r.0.piezas[p.pieza].escala > 1.5
            });
            assert_eq!(hay.count(), 1, "{t:?}");
        }
    }

    #[test]
    fn cada_ventana_cae_dentro_de_su_casa() {
        let r = relieve();
        let ventanas: Vec<(usize, Vec<(f32, f32)>)> = ron::from_str(VENTANAS_RON).unwrap();
        assert!(ventanas.iter().map(|v| v.1.len()).sum::<usize>() > 40);
        for (pieza, suyas) in ventanas {
            let p = &r.0.piezas[pieza];
            for (x, y) in suyas {
                let (px, py) = (p.ancla.0 + x, p.ancla.1 - y);
                assert!(px > 6.0 && px < p.rect.2 as f32 - 6.0, "{pieza}: {x}");
                assert!(py > 7.0 && py < p.rect.3 as f32 - 7.0, "{pieza}: {y}");
            }
        }
    }

    #[test]
    fn la_luz_entre_las_hojas_va_y_viene_sin_golpes() {
        let mut antes = entre_hojas(0.0, 3.5, 0.4);
        let (mut menos, mut mas) = (1.0f32, 0.0f32);
        for i in 1..6000 {
            let v = entre_hojas(i as f32 / 60.0, 3.5, 0.4);
            assert!((0.0..=1.0).contains(&v) && (v - antes).abs() < 0.05);
            (menos, mas) = (menos.min(v), mas.max(v));
            antes = v;
        }
        assert!(menos < 0.1 && mas > 0.9);
    }
}
