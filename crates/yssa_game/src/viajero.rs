//! «El viajero no cambia» (regla de canon de Ana).
//!
//! Quien sube de círculo es el narrador y, para sí mismo, sigue igual: el
//! mismo dibujo. Lo que cambia es lo que percibe. Por eso al mirar no se
//! encoge con el mapa: pasa a un primer plano que pinta una cámara propia y
//! queda de espaldas, grande, abajo a la izquierda, como marco fijo de la
//! mirada. Lo que se transforma es lo que tiene delante. Los árboles se
//! vuelven personas (eso es `persona.rs`) y la gente del Valle, que vive
//! cada vez más deprisa que él, se vuelve otra cosa: **fantasmas cerca,
//! insectos lejos** (`yssa_core::percepcion`).
//!
//! Sin atraso no hay nada de esto: en el círculo 0 la gente es gente. Al
//! subir el acople, los suyos (la gente real del mapa, cada cual donde
//! está) se ven en varias poses a la vez, cada una más aguada, hasta ser
//! una estela cálida; los extraños que van y vienen por los caminos son
//! personas nerviosas, luego luces con alas que avanzan a tirones, luego
//! una nube que tiembla. Las estelas y los enjambres son los de arte
//! (`assets/arte/percepcion/`). El día y la noche del Valle le pasan por
//! encima como un pulso de luz.

use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;
use yssa_core::percepcion::{self, Clase, Enjambre, Fantasma};

use crate::camara::{Altura, CamaraNarrador, Transicion};
use crate::valle::{
    CamaraValle, DibujoNarrador, Juego, MapaDelValle, Narrador, a_mundo, a_px, a_sala, cuadro_de,
    gente_del_valle,
};

pub struct ViajeroPlugin;

/// La capa del primer plano: el narrador mientras mira, y lo que ve.
const PRIMER_PLANO: usize = 1;
/// Dónde pisa el narrador en pantalla al terminar de subir, en fracción de
/// la ventana desde el centro (x a la derecha, y hacia arriba): en el borde
/// de abajo a la izquierda.
const SITIO: Vec2 = Vec2::new(-0.37, -0.42);
/// La línea de suelo de lo que ve, en fracción del alto: por encima de las
/// notas de abajo, para que no le tapen a nadie.
const SUELO: f32 = -0.21;
/// Veces su tamaño de mapa con que se le ve mientras mira: está más cerca
/// de quien juega que todo lo demás.
const MARCO: f32 = 3.0;
/// Veces que se amplía lo que sale del Valle para que se lea desde la sala.
const AMPLIACION: f32 = 6.0;
/// Poses de más que lleva quien no tiene estela de arte.
const POSES: usize = 3;
/// Paso normal de la gente del Valle, en px del mapa por segundo.
const PASO: f32 = 60.0;
/// El pulso de día y noche nunca va más deprisa que esto (ciclos por
/// segundo): es luz que respira, no un destello.
const PULSO_MAXIMO: f32 = 0.33;

/// Quién tiene estela de arte y en qué fila empieza (círculo 1, círculo 2,
/// quieto) y dónde las tres del vínculo.
const ESTELAS: [(&str, usize, usize); 2] = [("clara", 0, 9), ("ari", 3, 13)];
/// Clara lleva a Noa en brazos: su estela es la de las dos, en hoja aparte
/// (filas: círculo 1, círculo 2, quieta).
const CON_NOA: &str = "clara";
const FILAS_CON_NOA: [usize; 3] = [1, 2, 3];
/// Los extraños: por qué camino van y vienen, cuántos son (0 un vecino,
/// 1 un grupo, 2 una multitud) y con qué desfase.
const TROPELES: [(&str, usize, f32); 7] = [
    ("viejo_camino", 2, 0.10),
    ("camino_del_lindero", 2, 0.55),
    ("ramal_sur", 1, 0.30),
    ("camino_grieta_norte", 1, 0.80),
    ("camino_grieta_sur", 1, 0.45),
    ("camino_del_lindero", 1, 0.05),
    ("viejo_camino", 0, 0.70),
];
const NOMBRES: [&str; 8] = [
    "clara", "ari", "edda", "ilse", "emil", "mara", "joel", "bruno",
];

impl Plugin for ViajeroPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, crear).add_systems(
            Update,
            (primer_plano, percibir, pulso)
                .chain()
                .after(crate::valle::seguir_al_narrador)
                .after(crate::valle::animar_narrador),
        );
    }
}

#[derive(Component)]
struct CamaraPrimerPlano;

/// El narrador mientras mira: su mismo dibujo, de cerca y de espaldas.
#[derive(Component)]
struct Marco;

/// Alguien o algo del Valle visto por el narrador mientras mira.
#[derive(Component)]
struct Visto {
    /// Con nombre, alguien del mapa; vacío, un tropel de extraños.
    quien: &'static str,
    /// El camino del tropel y cuántos son.
    ruta: &'static str,
    caso: usize,
    fase: f32,
}

/// Las piezas con que se dibuja a cada visto.
#[derive(Component)]
enum Parte {
    /// Su dibujo del mapa.
    Cuerpo,
    /// Una pose de más, hecha con su dibujo: cuántos pasos por detrás va.
    Pose(usize),
    /// Su estela de arte.
    Estela,
    /// El enjambre de arte.
    Insectos,
}

/// El velo que respira con el día y la noche del Valle.
#[derive(Component)]
struct Pulso;

fn crear(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut atlas: ResMut<Assets<TextureAtlasLayout>>,
) {
    commands.spawn((
        Camera2d,
        Camera {
            // Encima del mapa y de la sala; no borra lo que ya está pintado.
            order: 3,
            // Apagada hasta que se mira.
            is_active: false,
            clear_color: ClearColorConfig::None,
            ..default()
        },
        RenderLayers::layer(PRIMER_PLANO),
        CamaraPrimerPlano,
    ));
    commands.spawn((
        Sprite::from_color(Color::srgba(0.10, 0.12, 0.28, 0.0), Vec2::splat(8000.0)),
        Transform::from_xyz(0.0, 0.0, -5.0),
        RenderLayers::layer(PRIMER_PLANO),
        Pulso,
    ));

    let hoja = |ruta: &'static str, celda: UVec2, filas: u32, atlas: &mut Assets<_>| {
        (
            assets.load::<Image>(ruta),
            atlas.add(TextureAtlasLayout::from_grid(celda, 4, filas, None, None)),
        )
    };
    let personajes = hoja(
        "arte/sprites3d/personajes_64.png",
        UVec2::splat(64),
        25,
        &mut atlas,
    );
    let estelas = hoja(
        "arte/percepcion/estelas_128.png",
        UVec2::new(192, 128),
        21,
        &mut atlas,
    );
    let enjambres = hoja(
        "arte/percepcion/enjambres_128.png",
        UVec2::splat(128),
        9,
        &mut atlas,
    );
    // El marco es el narrador de espaldas pintado en grande por arte: de
    // cerca se le ve nítido.
    let grande = (
        assets.load::<Image>("arte/sprites3d/narrador_espaldas_512.png"),
        atlas.add(TextureAtlasLayout::from_grid(
            UVec2::splat(512),
            2,
            1,
            None,
            None,
        )),
    );
    let mut marco = Sprite::from_atlas_image(
        grande.0,
        TextureAtlas {
            layout: grande.1,
            index: 0,
        },
    );
    marco.color = Color::srgba(1.0, 1.0, 1.0, 0.0);
    commands.spawn((
        marco,
        Transform::from_xyz(0.0, 0.0, 3.0),
        RenderLayers::layer(PRIMER_PLANO),
        Marco,
    ));
    let con_noa = hoja(
        "arte/percepcion/noa_estelas_128.png",
        UVec2::new(192, 128),
        4,
        &mut atlas,
    );
    let pieza = |(imagen, rejilla): &(Handle<Image>, Handle<TextureAtlasLayout>), index| {
        let mut s = Sprite::from_atlas_image(
            imagen.clone(),
            TextureAtlas {
                layout: rejilla.clone(),
                index,
            },
        );
        s.color = Color::srgba(1.0, 1.0, 1.0, 0.0);
        (s, RenderLayers::layer(PRIMER_PLANO))
    };
    let vistos = NOMBRES.into_iter().map(|quien| (quien, "", 0, 0.0)).chain(
        TROPELES
            .into_iter()
            .map(|(r, caso, fase)| ("", r, caso, fase)),
    );
    for (i, (quien, ruta, caso, fase)) in vistos.enumerate() {
        let fase = if quien.is_empty() {
            fase
        } else {
            (i as f32 * 0.37).fract()
        };
        commands
            .spawn((
                Transform::default(),
                Visibility::Hidden,
                RenderLayers::layer(PRIMER_PLANO),
                Visto {
                    quien,
                    ruta,
                    caso,
                    fase,
                },
            ))
            .with_children(|v| {
                // Los pies de cada dibujo van en el punto que pisa.
                if let Some(cuadro) = cuadro_de(quien) {
                    if ESTELAS.iter().any(|(q, ..)| *q == quien) {
                        v.spawn((
                            pieza(if quien == CON_NOA { &con_noa } else { &estelas }, 0),
                            Transform::from_xyz(-24.0, 30.0, 0.0)
                                .with_scale(Vec3::new(0.5, 0.5, 1.0)),
                            Parte::Estela,
                        ));
                        return;
                    }
                    v.spawn((
                        pieza(&personajes, cuadro),
                        Transform::from_xyz(0.0, 30.0, 0.0),
                        Parte::Cuerpo,
                    ));
                    for k in 0..POSES {
                        v.spawn((
                            pieza(&personajes, cuadro),
                            Transform::from_xyz(0.0, 30.0, -0.01 * (k + 1) as f32),
                            Parte::Pose(k),
                        ));
                    }
                }
                v.spawn((
                    pieza(&enjambres, 0),
                    Transform::from_xyz(0.0, 18.0, 0.0),
                    Parte::Insectos,
                ));
            });
    }
}

fn suave(s: f32) -> f32 {
    let k = s.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// El sitio del narrador en pantalla a esta altura de la mirada: parte de
/// donde estaba en el mapa y se desliza a su sitio de primer plano.
fn sitio_en_pantalla(desde: Vec2, vista: Vec2, s: f32) -> Vec2 {
    desde.lerp(SITIO * vista, suave(s))
}

fn tamano_de_vista(ventana: &Query<&Window>) -> Vec2 {
    ventana
        .single()
        .map(|v| Vec2::new(v.width(), v.height()))
        .unwrap_or(Vec2::new(1280.0, 800.0))
}

/// Cuánto se ve del narrador de primer plano: al subir, entero desde el
/// primer instante; al volver, se funde con el del mapa solo al final.
fn fundido(s: f32, subiendo: bool) -> f32 {
    if s <= 0.0 {
        0.0
    } else if subiendo {
        1.0
    } else {
        (s / 0.3).clamp(0.0, 1.0)
    }
}

fn primer_plano(
    time: Res<Time>,
    altura: Res<Altura>,
    ventana: Query<&Window>,
    narrador: Query<&Transform, (With<Narrador>, Without<CamaraPrimerPlano>, Without<Marco>)>,
    camara_mapa: Query<
        &Transform,
        (
            With<CamaraValle>,
            Without<CamaraPrimerPlano>,
            Without<Marco>,
        ),
    >,
    mut dibujo: Query<&mut Sprite, (With<DibujoNarrador>, Without<Marco>)>,
    mut camara: Query<(&mut Transform, &mut Camera), (With<CamaraPrimerPlano>, Without<Marco>)>,
    mut marco: Query<(&mut Transform, &mut Sprite), With<Marco>>,
    mut salida: Local<Vec2>,
    mut llegado: Local<f32>,
) {
    let (Ok(n), Ok(mapa), Ok(mut dibujo), Ok((mut c, mut lente)), Ok((mut m, mut sprite))) = (
        narrador.single(),
        camara_mapa.single(),
        dibujo.single_mut(),
        camara.single_mut(),
        marco.single_mut(),
    ) else {
        return;
    };
    // A ras de mapa el primer plano no pinta nada: la cámara se apaga para
    // no gastar un pase entero en balde (#63).
    let mirando = altura.s > 0.0;
    if lente.is_active != mirando {
        lente.is_active = mirando;
    }
    let vista = tamano_de_vista(&ventana);
    let pies = n.translation.truncate();
    if altura.s <= 0.0 {
        // A ras de mapa el narrador es uno más del dibujo: camina bajo las copas.
        *salida = pies - mapa.translation.truncate();
        *llegado = 0.0;
    } else {
        // Lo que ha crecido no lo pierde: al volver no encoge.
        *llegado = llegado.max(altura.s);
    }
    // La cámara del primer plano no cambia de escala nunca: se coloca para
    // que el narrador caiga en su sitio de la pantalla.
    let sitio = sitio_en_pantalla(*salida, vista, *llegado);
    c.translation.x = pies.x - sitio.x;
    c.translation.y = pies.y - sitio.y;

    // Mientras mira se le ve de espaldas y de cerca: es el marco de la
    // mirada. El dibujo es el mismo de siempre, de la hoja grande.
    let e = 1.0 + (MARCO - 1.0) * suave(*llegado);
    let alfa = fundido(altura.s, altura.subiendo);
    m.translation.x = pies.x;
    // La hoja del marco va a ocho veces el tamaño del dibujo del mapa.
    m.translation.y = pies.y + 29.5 * e;
    m.scale = Vec3::new(e / 8.0, e / 8.0, 1.0);
    sprite.color.set_alpha(alfa);
    dibujo.color.set_alpha(1.0 - alfa);
    if let Some(atlas) = &mut sprite.texture_atlas {
        // Respira.
        atlas.index = (time.elapsed_secs() * 2.0) as usize % 2;
    }
}

/// El hueco de cada uno de los suyos junto al narrador, en px de pantalla
/// desde el centro: en fila a su lado, en su mismo plano.
fn hueco(i: usize, vista: Vec2) -> Vec2 {
    Vec2::new(
        (SITIO.x + 0.125 + 0.105 * i as f32) * vista.x,
        (SUELO - 0.025) * vista.y,
    )
}

/// El ir y venir de alguien en su sitio: desvío de -1 a 1, hacia dónde mira
/// y si está quieto. Camina, se para, vuelve, se para.
fn paseo(u: f32) -> (f32, f32, bool) {
    let u = u.rem_euclid(1.0);
    if u < 0.35 {
        (-1.0 + 2.0 * u / 0.35, 1.0, false)
    } else if u < 0.5 {
        (1.0, 1.0, true)
    } else if u < 0.85 {
        (1.0 - 2.0 * (u - 0.5) / 0.35, -1.0, false)
    } else {
        (-1.0, -1.0, true)
    }
}

fn largo(puntos: &[(f32, f32)]) -> f32 {
    puntos
        .windows(2)
        .map(|w| Vec2::from(w[0]).distance(Vec2::from(w[1])))
        .sum()
}

/// El punto del camino a `d` px de su principio.
fn en_ruta(puntos: &[(f32, f32)], d: f32) -> Vec2 {
    let mut queda = d.max(0.0);
    for w in puntos.windows(2) {
        let (a, b) = (Vec2::from(w[0]), Vec2::from(w[1]));
        let tramo = a.distance(b);
        if queda <= tramo && tramo > 0.0 {
            return a.lerp(b, queda / tramo);
        }
        queda -= tramo;
    }
    puntos.last().copied().map(Vec2::from).unwrap_or_default()
}

/// Ida y vuelta por un camino de largo `l`: dónde va y en qué sentido.
fn ida_y_vuelta(recorrido: f32, l: f32) -> (f32, f32) {
    let d = recorrido.rem_euclid(2.0 * l.max(1.0));
    if d <= l {
        (d, 1.0)
    } else {
        (2.0 * l - d, -1.0)
    }
}

/// El tiempo a tirones de las luces con alas: avanzan de golpe y se paran.
fn a_tirones(t: f32) -> f32 {
    t.floor() + suave(t.fract() * 2.5)
}

fn percibir(
    time: Res<Time>,
    altura: Res<Altura>,
    t: Res<Transicion>,
    (juego, rutinas): (Res<Juego>, Res<crate::vecindario::RutinasDelValle>),
    mapa: Res<MapaDelValle>,
    ventana: Query<&Window>,
    narrador: Query<&Transform, (With<Narrador>, Without<Visto>, Without<Parte>)>,
    camara: Query<&Transform, (With<CamaraPrimerPlano>, Without<Visto>, Without<Parte>)>,
    sala: Query<(&Camera, &GlobalTransform), With<CamaraNarrador>>,
    mut vistos: Query<(&Visto, &mut Transform, &mut Visibility, &Children), Without<Parte>>,
    mut partes: Query<(&Parte, &mut Transform, &mut Sprite), Without<Visto>>,
) {
    let (Ok(c), Ok(n), Ok((ojo, desde))) = (camara.single(), narrador.single(), sala.single())
    else {
        return;
    };
    // Sin atraso no hay nada que ver de más: en el círculo 0, nadie.
    let presencia = suave(altura.s) * percepcion::presencia(t.actual);
    if presencia <= 0.0 {
        for (_, _, mut visible, _) in &mut vistos {
            *visible = Visibility::Hidden;
        }
        return;
    }
    let mapa = &mapa.0;
    let vista = tamano_de_vista(&ventana);
    let ahora = time.elapsed_secs();
    let aqui = Vec2::from(a_px(mapa, n.translation.truncate()));
    let gente = gente_del_valle(&juego.partida, &rutinas.0, mapa, aqui.into());
    let circulo = (t.actual.round() as usize).clamp(1, 3);
    let rapidez = percepcion::rapidez(t.actual);
    let enjambre = Enjambre::en_posicion(t.actual);
    // Dónde cae en pantalla un punto de la hoja del mapa, que está sobre la
    // mesa: ahí viven los extraños, anclados a su Valle.
    let en_la_hoja = |px: Vec2| {
        ojo.world_to_viewport(desde, a_sala(mapa, a_mundo(mapa, px.into())))
            .ok()
            .map(|v| Vec2::new(v.x - vista.x / 2.0, vista.y / 2.0 - v.y))
    };
    let (ancho, alto) = (mapa.datos.tamano.0 as f32, mapa.datos.tamano.1 as f32);
    // El Valle es una mota sobre la mesa: lo que sale de él se ve ampliado,
    // con su borde sur en el Valle mismo, para que no lo tapen las notas.
    let valle = en_la_hoja(Vec2::new(ancho / 2.0, alto / 2.0));
    let sur = en_la_hoja(Vec2::new(ancho / 2.0, alto));
    let ampliado = |px: Vec2| {
        let (valle, sur, p) = (valle?, sur?, en_la_hoja(px)?);
        Some(valle + (p - sur) * AMPLIACION)
    };
    let mut fila = 0;

    for (visto, mut tr, mut visible, hijos) in &mut vistos {
        // Dónde está en el mapa, hacia dónde va y si se ha parado.
        let (donde, sentido_mapa, quieto, desvio) = if visto.quien.is_empty() {
            let Some(ruta) = mapa.datos.rutas.iter().find(|r| r.id == visto.ruta) else {
                *visible = Visibility::Hidden;
                continue;
            };
            let l = largo(&ruta.puntos);
            let reloj = match circulo {
                1 => ahora,
                // Las luces avanzan a tirones; la nube ya no va a ninguna parte.
                2 => a_tirones(ahora * 1.5) / 1.5,
                _ => 0.0,
            };
            let recorrido = if circulo == 3 {
                l * 0.5
            } else {
                reloj * PASO * rapidez * 0.5 + visto.fase * 2.0 * l
            };
            let (d, sentido) = ida_y_vuelta(recorrido, l);
            (en_ruta(&ruta.puntos, d), sentido, circulo == 3, 0.0)
        } else {
            let Some((_, donde)) = gente.iter().find(|(q, _)| *q == visto.quien) else {
                *visible = Visibility::Hidden;
                continue;
            };
            let (desvio, sentido, quieto) = paseo(ahora * 0.05 * rapidez.min(6.0) + visto.fase);
            (Vec2::from(*donde), sentido, quieto, desvio)
        };
        *visible = Visibility::Inherited;
        let vinculo = juego
            .partida
            .mundo
            .vinculos
            .get(visto.quien)
            .copied()
            .unwrap_or(0);
        let cercano = percepcion::clase(visto.quien, vinculo) == Clase::Cercano;
        let con_nombre = !visto.quien.is_empty();
        let (sitio, escala, sentido) = if cercano {
            // Los suyos, en su plano: a su lado, a su escala, entre él y lo
            // que mira. Fantasmas cerca.
            let lejos = (donde - aqui).length() / ((donde - aqui).length() + 1500.0);
            let escala = 2.7 - 0.5 * lejos;
            let mut sitio = hueco(fila, vista);
            fila += 1;
            sitio.x += desvio * 16.0 * escala;
            (sitio, escala, sentido_mapa)
        } else {
            // Quien tiene nombre y perdió el vínculo ya es uno más: en el
            // círculo 1 no se le distingue entre los que pasan.
            if con_nombre && circulo == 1 {
                *visible = Visibility::Hidden;
                continue;
            }
            let Some(sitio) = ampliado(donde) else {
                *visible = Visibility::Hidden;
                continue;
            };
            // Hacia dónde va en pantalla: lo dice el siguiente paso del camino.
            let rumbo = donde
                + (en_ruta_adelante(mapa, visto.ruta, donde, sentido_mapa) - donde)
                    .normalize_or_zero()
                    * 60.0;
            let sentido = match ampliado(rumbo) {
                Some(r) if r.x < sitio.x => -1.0,
                _ => 1.0,
            };
            (sitio, 1.0, sentido)
        };
        let fantasma = Fantasma::en_posicion(t.actual, vinculo);
        // Los lejanos tiemblan: no paran quietos ni un instante.
        let nervios = if cercano { 0.0 } else { enjambre.nervios };
        let tiembla = Vec2::new(
            (ahora * 31.0 + visto.fase * 50.0).sin(),
            (ahora * 27.0 + visto.fase * 80.0).cos(),
        ) * 0.8
            * nervios;
        tr.translation.x = c.translation.x + sitio.x + tiembla.x;
        tr.translation.y = c.translation.y + sitio.y + tiembla.y;
        // Lo de más abajo en pantalla tapa a lo de más arriba; el narrador a todos.
        tr.translation.z = 1.5 - sitio.y / vista.y.max(1.0) * 0.5 + if cercano { 0.6 } else { 0.0 };
        tr.scale = Vec3::new(escala, escala, 1.0);

        // La estela es cálida: más cuanto más vínculo.
        let calor = fantasma.calidez * (0.35 + 0.65 * fantasma.estela);
        let calido = Color::srgb(1.0, 1.0 - 0.14 * calor, 1.0 - 0.34 * calor);
        for hijo in hijos.iter() {
            let Ok((parte, mut tp, mut sp)) = partes.get_mut(hijo) else {
                continue;
            };
            sp.flip_x = sentido < 0.0;
            match parte {
                Parte::Estela => {
                    let (base, del_vinculo) = ESTELAS
                        .iter()
                        .find(|(q, ..)| *q == visto.quien)
                        .map(|(_, b, v)| (*b, *v))
                        .unwrap_or((0, 9));
                    let grado = (vinculo.clamp(1, 3) - 1) as usize;
                    let (base, c2) = if visto.quien == CON_NOA {
                        (FILAS_CON_NOA[0], FILAS_CON_NOA[1])
                    } else {
                        (base, del_vinculo + grado)
                    };
                    let quieta = if visto.quien == CON_NOA {
                        FILAS_CON_NOA[2]
                    } else {
                        base + 2
                    };
                    // La pose de ahora va en el ancla; la estela, por detrás.
                    tp.translation.x = -24.0 * sentido;
                    let (fila, cuadros, fps, alfa, estira) = match circulo {
                        // En el círculo 1, apenas aguada: una pose de más.
                        1 => (base, 4, 8.0, 0.82, 1.0),
                        2 => (c2, 4, 8.0, 1.0, 1.0),
                        // En la estela plena solo deja silueta quien se queda quieto.
                        _ if quieto => (quieta, 2, 2.0, 1.0, 1.0),
                        _ => (c2, 4, 8.0, 0.38, 1.7),
                    };
                    let cuadro = if quieto && circulo < 3 {
                        0
                    } else {
                        (ahora * fps) as usize % cuadros
                    };
                    if let Some(atlas) = &mut sp.texture_atlas {
                        atlas.index = fila * 4 + cuadro;
                    }
                    tp.scale.x = 0.5 * estira;
                    sp.color = calido.with_alpha(alfa * presencia);
                }
                Parte::Cuerpo => {
                    let alfa = if cercano {
                        fantasma.silueta(quieto)
                    } else {
                        enjambre.persona
                    };
                    sp.color =
                        if cercano { calido } else { Color::WHITE }.with_alpha(alfa * presencia);
                    if let (Some(base), Some(atlas)) =
                        (cuadro_de(visto.quien), &mut sp.texture_atlas)
                    {
                        let paso = (ahora * 3.0 * rapidez.min(6.0)) as usize % 2;
                        atlas.index = base + if quieto { 0 } else { paso };
                    }
                }
                Parte::Pose(k) => {
                    let n = (*k + 1) as f32;
                    // Cada pose va un poco más atrás y más aguada que la anterior.
                    let se_ve = if cercano && !quieto {
                        (fantasma.poses - *k as f32).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    tp.translation.x =
                        -sentido * n * 13.0 * fantasma.duracion * (1.0 + fantasma.estela);
                    let aguada = 0.62_f32.powf(n) * (1.0 - fantasma.estela)
                        + fantasma.estela * 0.4 * fantasma.calidez / n;
                    sp.color = calido.with_alpha(presencia * se_ve * aguada);
                    if let (Some(base), Some(atlas)) =
                        (cuadro_de(visto.quien), &mut sp.texture_atlas)
                    {
                        // Poses distintas: el paso y el gesto, alternados.
                        atlas.index = base + [1, 4, 5][*k % 3];
                    }
                }
                Parte::Insectos => {
                    // Quien tiene nombre y perdió el vínculo sigue siendo
                    // persona en el círculo 1; los tropeles son de arte siempre.
                    let alfa = if cercano {
                        0.0
                    } else if con_nombre {
                        1.0 - enjambre.persona
                    } else {
                        1.0
                    };
                    let fps = [10.0, 6.0, 12.0][circulo - 1];
                    if let Some(atlas) = &mut sp.texture_atlas {
                        atlas.index =
                            (visto.caso + 3 * (circulo - 1)) * 4 + (ahora * fps) as usize % 4;
                    }
                    // De vez en cuando, dentro de la nube, el destello de
                    // una silueta: es gente que vive deprisa.
                    let destello = circulo == 3 && (ahora * 0.45 + visto.fase * 5.0).fract() < 0.07;
                    if destello && let Some(atlas) = &mut sp.texture_atlas {
                        atlas.index = visto.caso * 4 + (ahora * 10.0) as usize % 4;
                    }
                    // Van sobre la hoja del mapa: personas pequeñas en el
                    // círculo 1, luces y nube con cuerpo después.
                    let masa = match (con_nombre, circulo) {
                        _ if destello => 1.2,
                        (_, 1) => 0.9,
                        (true, _) => 2.2,
                        (false, 2) => 3.8,
                        (false, _) => 3.4,
                    };
                    // La hoja de enjambres va al doble de tamaño que las demás.
                    tp.scale = Vec3::new(masa / 2.0, masa / 2.0, 1.0);
                    tp.translation.y = 18.0 * masa;
                    let alfa = if destello { 0.45 * alfa } else { alfa };
                    sp.color = Color::WHITE.with_alpha(alfa * presencia);
                }
            }
        }
    }
}

/// Un punto un poco más adelante en el camino, en el sentido de la marcha.
fn en_ruta_adelante(mapa: &yssa_core::mapa::Mapa, ruta: &str, donde: Vec2, sentido: f32) -> Vec2 {
    let Some(ruta) = mapa.datos.rutas.iter().find(|r| r.id == ruta) else {
        return donde;
    };
    // El tramo más cercano dice hacia dónde sigue el camino.
    ruta.puntos
        .windows(2)
        .map(|w| (Vec2::from(w[0]), Vec2::from(w[1])))
        .min_by(|(a, b), (c, d)| {
            let da = donde.distance(a.midpoint(*b));
            let dc = donde.distance(c.midpoint(*d));
            da.total_cmp(&dc)
        })
        .map(|(a, b)| donde + (b - a) * sentido)
        .unwrap_or(donde)
}

/// Cuánto oscurece el velo a esta fase del día (0 mediodía, 0,5 medianoche).
fn noche(fase: f32) -> f32 {
    0.5 - 0.5 * (fase * std::f32::consts::TAU).cos()
}

fn pulso(
    time: Res<Time>,
    altura: Res<Altura>,
    t: Res<Transicion>,
    reloj: Res<crate::reloj::Reloj>,
    camara: Query<&Transform, (With<CamaraPrimerPlano>, Without<Pulso>)>,
    mut velo: Query<(&mut Transform, &mut Sprite), With<Pulso>>,
    mut fase: Local<f32>,
) {
    let (Ok(c), Ok((mut tr, mut sprite))) = (camara.single(), velo.single_mut()) else {
        return;
    };
    tr.translation.x = c.translation.x;
    tr.translation.y = c.translation.y;
    if !reloj.en_pausa {
        // Días del Valle por segundo real a este factor, con tope: la luz
        // respira, no parpadea.
        let dias = (t.parametros().factor_acoplamiento / 86_400.0) as f32;
        *fase = (*fase + time.delta_secs() * dias.min(PULSO_MAXIMO)).fract();
    }
    // Sin acoplamiento (círculo 0) el día pasa a su paso y no hay pulso.
    let fuerza = ((t.actual - 0.2) / 0.8).clamp(0.0, 1.0) * altura.s.clamp(0.0, 1.0);
    sprite.color.set_alpha(0.16 * fuerza * noche(*fase));
}

#[cfg(test)]
mod tests {
    use super::*;

    const VISTA: Vec2 = Vec2::new(1280.0, 800.0);

    #[test]
    fn el_narrador_se_desliza_a_su_sitio_sin_saltos() {
        let desde = Vec2::new(120.0, -40.0);
        assert_eq!(sitio_en_pantalla(desde, VISTA, 0.0), desde);
        assert_eq!(sitio_en_pantalla(desde, VISTA, 1.0), SITIO * VISTA);
        let mut anterior = desde;
        for i in 1..=100 {
            let p = sitio_en_pantalla(desde, VISTA, i as f32 / 100.0);
            assert!(p.distance(anterior) < 12.0, "salto en {i}");
            anterior = p;
        }
    }

    #[test]
    fn el_narrador_es_el_marco_abajo_a_la_izquierda() {
        // Pisa el borde de abajo, a la izquierda, y se le ve grande.
        const { assert!(SITIO.x < -0.3 && SITIO.y < -0.4) };
        const { assert!(MARCO >= 2.5) };
    }

    #[test]
    fn los_suyos_van_en_fila_a_su_lado_y_sobre_las_notas() {
        let yo = SITIO * VISTA;
        let mut anterior = yo.x;
        for i in 0..5 {
            let h = hueco(i, VISTA);
            assert!(h.x > anterior + 100.0, "hueco {i} pisa al anterior");
            // En el piso libre: por encima de las notas, bajo el público.
            assert!(h.y < SUELO * VISTA.y);
            assert!(h.x < VISTA.x / 2.0 && h.y > yo.y);
            anterior = h.x;
        }
    }

    #[test]
    fn al_volver_el_narrador_no_encoge_y_se_funde_al_final() {
        assert_eq!(fundido(0.0, true), 0.0);
        assert_eq!(fundido(0.01, true), 1.0);
        assert_eq!(fundido(0.6, false), 1.0);
        assert!(fundido(0.15, false) < 0.6);
    }

    #[test]
    fn la_gente_va_y_viene_sin_saltos() {
        let mut anterior = paseo(0.0).0;
        for i in 1..=400 {
            let (d, _, _) = paseo(i as f32 / 400.0);
            assert!((d - anterior).abs() < 0.05, "salto en {i}");
            anterior = d;
        }
        assert!(paseo(0.4).2 && !paseo(0.2).2);
    }

    #[test]
    fn los_tropeles_recorren_el_camino_de_ida_y_vuelta() {
        let camino = [(0.0, 0.0), (100.0, 0.0), (100.0, 50.0)];
        let l = largo(&camino);
        assert_eq!(l, 150.0);
        assert_eq!(en_ruta(&camino, 0.0), Vec2::ZERO);
        assert_eq!(en_ruta(&camino, 125.0), Vec2::new(100.0, 25.0));
        assert_eq!(en_ruta(&camino, 999.0), Vec2::new(100.0, 50.0));
        assert_eq!(ida_y_vuelta(40.0, l), (40.0, 1.0));
        assert_eq!(ida_y_vuelta(200.0, l), (100.0, -1.0));
        // A tirones se avanza lo mismo, pero con paradas.
        assert_eq!(a_tirones(3.0), 3.0);
        assert_eq!(a_tirones(3.9), 4.0);
    }

    #[test]
    fn los_de_casa_tienen_estela_de_arte_y_los_caminos_existen() {
        for (quien, ..) in ESTELAS {
            assert!(percepcion::CASA.contains(&quien) && NOMBRES.contains(&quien));
        }
        let zonas = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/mapas/valle_c0/zonas.ron"
        ))
        .unwrap();
        let mapa = yssa_core::mapa::leer_zonas(&zonas).unwrap();
        for (ruta, caso, _) in TROPELES {
            assert!(mapa.rutas.iter().any(|r| r.id == ruta), "{ruta}");
            assert!(caso < 3);
        }
    }

    #[test]
    fn el_pulso_de_luz_respira_despacio() {
        assert!(noche(0.0) < 1e-6 && (noche(0.5) - 1.0).abs() < 1e-6);
        // Ni al factor pleno pasa de un ciclo cada tres segundos.
        const { assert!(PULSO_MAXIMO <= 1.0 / 3.0) };
    }
}
