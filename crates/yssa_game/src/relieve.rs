//! El bulto del Valle: suelo con luz y sombras, y todo lo que está de pie.
//!
//! A ras de mapa el Valle tiene volumen: las casas se levantan, se pasa por
//! detrás y por delante de ellas y las copas quedan más cerca del ojo que el
//! suelo. Al subir la mirada todo eso se desvanece y queda la hoja pintada,
//! que es lo que se ve desde arriba.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::sprite::Anchor;
use yssa_core::relieve::{Sol, Volumenes, alza_en, sol, tinte, velo};

use crate::camara::Altura;
use crate::valle::{
    CamaraValle, Copas, DelMapa, DibujoNarrador, MapaDelValle, Narrador, SeDesvanece, a_mundo, a_px,
};

const VOLUMENES_RON: &str = include_str!("../../../assets/mapas/valle_c0/volumenes.ron");

/// Capas de la hoja que hay que tener antes de enseñar el Valle.
pub const IMAGENES: [&str; 2] = ["suelo", "volumenes"];

/// Encima de la hoja pintada y debajo de todo lo demás.
const Z_SUELO: f32 = 0.05;
/// La luz pasa por encima de la gente y de los tejados.
pub const Z_LUZ: f32 = 2.6;
pub const Z_FRANJA: f32 = 2.7;
const Z_HUMO: f32 = 2.5;
/// Las sombras, respecto a quien las da.
const Z_SOMBRA: f32 = -0.6;
/// Las sombras de las casas: sobre el suelo y debajo de todo lo que pisa.
const Z_SOMBRAS_DE_CASAS: f32 = 0.3;
/// El velo del cielo, por encima de la luz; y las lumbres, por encima del velo.
const Z_VELO: f32 = 2.75;
const Z_LUMBRE: f32 = 2.8;
/// Lo oscuras que llegan a ser las sombras de las casas.
const FUERZA_SOMBRA_DE_CASA: f32 = 0.30;
/// De lo que mide el dibujo de una casa, lo que cuenta como alto para su
/// sombra: el resto es tejado visto desde arriba.
const ALTO_QUE_DA_SOMBRA: f32 = 0.75;

/// Lo que queda de una casa cuando el narrador está detrás.
const CASA_ACLARADA: f32 = 0.32;
/// Cuánto más cerca del ojo están las copas: se corren al andar.
const COPAS_MAS_CERCA: f32 = 0.05;

/// Quién tapa a quién: lo que pisa más al sur va delante.
pub fn z_de_pie(y: f32) -> f32 {
    2.0 + y * 1e-4
}

#[derive(Resource)]
pub struct Relieve(pub Volumenes);

impl Default for Relieve {
    fn default() -> Self {
        Relieve(Volumenes::leer(VOLUMENES_RON).expect("volumenes.ron debe cargar"))
    }
}

/// Una mancha redonda de borde suave: sombras y humo.
#[derive(Resource)]
pub struct Mancha(pub Handle<Image>);

impl FromWorld for Mancha {
    fn from_world(mundo: &mut World) -> Self {
        const LADO: u32 = 32;
        let mut datos = Vec::with_capacity((LADO * LADO * 4) as usize);
        for i in 0..LADO * LADO {
            let c = (LADO as f32 - 1.0) / 2.0;
            let d = ((i % LADO) as f32 - c).hypot((i / LADO) as f32 - c) / c;
            let k = (1.0 - d).clamp(0.0, 1.0);
            let alfa = k * k * (3.0 - 2.0 * k);
            datos.extend([255, 255, 255, (alfa * 255.0) as u8]);
        }
        let imagen = Image::new(
            Extent3d {
                width: LADO,
                height: LADO,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            datos,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        );
        Mancha(mundo.resource_mut::<Assets<Image>>().add(imagen))
    }
}

impl Mancha {
    /// La sombra de alguien de pie, para colgarla de quien la da.
    pub fn sombra(&self) -> impl Bundle {
        (
            Sprite {
                image: self.0.clone(),
                color: Color::srgba(0.23, 0.17, 0.33, FUERZA_SOMBRA),
                custom_size: Some(Vec2::new(34.0, 13.0)),
                ..default()
            },
            // La luz viene del noroeste.
            Transform::from_xyz(4.0, SOMBRA_Y, Z_SOMBRA),
            Sombra,
            crate::tercera::Tumbado,
        )
    }
}

pub const FUERZA_SOMBRA: f32 = 0.55;

/// La luz de ahora mismo: de dónde viene el sol y cuánto alumbra.
#[derive(Resource, Clone, Copy)]
pub struct LuzDelDia {
    pub sol: Sol,
    /// 0 de día, 1 en plena noche.
    pub noche: f32,
}

impl Default for LuzDelDia {
    fn default() -> Self {
        LuzDelDia {
            sol: sol(12.0),
            noche: 0.0,
        }
    }
}

impl LuzDelDia {
    /// La sombra de alguien de pie, a esta hora: hacia dónde se corre (en px
    /// del mundo), cuánto se estira y cuánto se ve (de noche queda un resto,
    /// para que nadie flote).
    pub fn sombra_de_pie(&self) -> (f32, f32, f32) {
        let de_lado = self.sol.sombra.0;
        (
            de_lado * 13.0,
            1.0 + 0.55 * de_lado.abs(),
            0.35 + 0.65 * self.sol.fuerza,
        )
    }
}

pub const SOMBRA_Y: f32 = -1.0;

#[derive(Component)]
pub struct Sombra;

/// La hoja plana que hay debajo del suelo con bulto. A ras de mapa no se ve,
/// así que no se pinta: es la capa más grande del juego.
#[derive(Component)]
pub struct HojaPintada;

fn guardar_la_hoja(
    altura: Res<Altura>,
    assets: Res<AssetServer>,
    suelo: Query<&Sprite, With<Suelo>>,
    mut hoja: Query<&mut Visibility, With<HojaPintada>>,
) {
    let cubierta = altura.s <= 0.0
        && suelo
            .iter()
            .any(|s| assets.load_state(s.image.id()).is_loaded());
    for mut v in &mut hoja {
        v.set_if_neq(if cubierta {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
}

/// Algo del mapa que toma el color de la hora, como las casas: las matas,
/// los bancales, un portón.
#[derive(Component)]
pub struct SeTine;

#[derive(Component)]
struct Suelo;

/// Las sombras de todas las casas, en una sola malla que gira con el sol.
#[derive(Component)]
struct SombrasDeCasas {
    /// La hora (en minutos del día) con la que se tendió la malla.
    tendida: Option<u32>,
}

/// El color del cielo sobre el Valle: nada de día, ámbar al caer la luz,
/// azul de noche.
#[derive(Component)]
struct Velo;

/// Una capa que es luz de sol sobre el mapa: de noche no está.
#[derive(Component)]
pub struct DeSol;

/// La luz de una casa habitada, que se enciende al anochecer.
#[derive(Component)]
struct Lumbre;

/// Algo que está de pie en el mapa (el índice de su puesto).
#[derive(Component)]
pub(crate) struct DePie(pub usize);

/// Una bocanada de una chimenea.
#[derive(Component)]
struct Humo {
    boca: Vec2,
    fase: f32,
}
const BOCANADAS: usize = 3;

fn levantar(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mapa: Res<MapaDelValle>,
    relieve: Res<Relieve>,
    mancha: Res<Mancha>,
    mut mallas: ResMut<Assets<Mesh>>,
    mut colores: ResMut<Assets<ColorMaterial>>,
) {
    let mapa = &mapa.0;
    let tamano = Vec2::new(mapa.datos.tamano.0 as f32, mapa.datos.tamano.1 as f32);
    commands.spawn((
        Sprite {
            image: assets.load("mapas/valle_c0/suelo.png"),
            custom_size: Some(tamano),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, Z_SUELO),
        Suelo,
        SeDesvanece(1.0),
        DelMapa,
    ));
    let atlas: Handle<Image> = assets.load("mapas/valle_c0/volumenes.png");
    commands.spawn((
        // Empieza con un triángulo sin área: una malla vacía no se admite.
        Mesh2d(
            mallas.add(
                Mesh::new(
                    PrimitiveTopology::TriangleList,
                    RenderAssetUsages::default(),
                )
                .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0, 0.0, 0.0]; 3])
                .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 0.0, 1.0]; 3])
                .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0, 0.0]; 3])
                .with_inserted_indices(Indices::U32(vec![0, 1, 2])),
            ),
        ),
        MeshMaterial2d(colores.add(ColorMaterial {
            color: Color::srgba(0.23, 0.17, 0.33, 0.0),
            texture: Some(atlas.clone()),
            ..default()
        })),
        Transform::from_xyz(0.0, 0.0, Z_SOMBRAS_DE_CASAS),
        Visibility::Hidden,
        SombrasDeCasas { tendida: None },
        DelMapa,
    ));
    commands.spawn((
        Sprite {
            color: Color::NONE,
            custom_size: Some(tamano * 1.5),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, Z_VELO),
        SeDesvanece(0.0),
        Velo,
        DelMapa,
    ));
    for (i, p) in relieve.0.puestos.iter().enumerate() {
        let pieza = &relieve.0.piezas[p.pieza];
        let (x, y, ancho, alto) = pieza.rect;
        let (x, y, ancho, alto) = (x as f32, y as f32, ancho as f32, alto as f32);
        let sitio = a_mundo(mapa, p.sitio);
        commands.spawn((
            Sprite {
                image: atlas.clone(),
                rect: Some(Rect::new(x, y, x + ancho, y + alto)),
                ..default()
            },
            Anchor(Vec2::new(
                pieza.ancla.0 / ancho - 0.5,
                0.5 - pieza.ancla.1 / alto,
            )),
            Transform::from_translation(sitio.extend(z_de_pie(p.orden)))
                .with_scale(Vec3::splat(pieza.escala)),
            SeDesvanece(1.0),
            DePie(i),
            DelMapa,
        ));
        let Some((dx, dy)) = p.humo else { continue };
        // Donde hay humo vive alguien: de noche, luz en la puerta.
        commands.spawn((
            Sprite {
                image: mancha.0.clone(),
                color: Color::srgba(1.0, 0.80, 0.46, 0.0),
                custom_size: Some(Vec2::new(104.0, 72.0)),
                ..default()
            },
            // En mitad de la fachada, que cae por debajo de lo que pisa.
            Transform::from_translation(
                (sitio - Vec2::Y * (alto - pieza.ancla.1) * pieza.escala * 0.5).extend(Z_LUMBRE),
            ),
            SeDesvanece(0.0),
            Lumbre,
            DelMapa,
        ));
        for k in 0..BOCANADAS {
            commands.spawn((
                Sprite {
                    image: mancha.0.clone(),
                    color: Color::srgba(0.70, 0.67, 0.78, 0.0),
                    custom_size: Some(Vec2::splat(18.0)),
                    ..default()
                },
                Transform::from_translation((sitio + Vec2::new(dx, -dy)).extend(Z_HUMO)),
                SeDesvanece(0.0),
                Humo {
                    boca: sitio + Vec2::new(dx, -dy),
                    fase: k as f32 / BOCANADAS as f32 + (i as f32 * 0.618).fract(),
                },
                DelMapa,
            ));
        }
    }
}

/// Las cuatro esquinas de la sombra de un puesto, en px del mundo, y las
/// de su recorte en el atlas (en px): la silueta de la casa, tumbada en el
/// suelo desde la línea que pisa hacia donde no da el sol.
fn sombra_de_un_puesto(
    relieve: &Volumenes,
    i: usize,
    sitio: Vec2,
    sol: &Sol,
) -> ([Vec2; 4], [Vec2; 4]) {
    let puesto = &relieve.puestos[i];
    let pieza = &relieve.piezas[puesto.pieza];
    let (x, y, ancho, alto) = pieza.rect;
    let (x, y, ancho, alto) = (x as f32, y as f32, ancho as f32, alto as f32);
    let recorte = [
        Vec2::new(x, y),
        Vec2::new(x + ancho, y),
        Vec2::new(x + ancho, y + alto),
        Vec2::new(x, y + alto),
    ];
    let esquinas = recorte.map(|p| {
        // Respecto a lo que pisa, con la y hacia arriba.
        let de_lado = (p.x - x - pieza.ancla.0) * pieza.escala;
        let alto = (y + pieza.ancla.1 - p.y) * pieza.escala * ALTO_QUE_DA_SOMBRA;
        sitio + Vec2::new(de_lado + alto * sol.sombra.0, -alto * sol.sombra.1)
    });
    (esquinas, recorte)
}

/// El color de la luz de dentro de las casas y cuánto pesa sobre la de fuera.
const LUZ_DE_LAMPARA: [f32; 3] = [1.0, 0.93, 0.82];
const CUANTO_ALUMBRA_LA_LAMPARA: f32 = 0.7;

/// El sol de esta hora, y con él las sombras de las casas, el color del
/// cielo y las lumbres.
fn mover_el_sol(
    juego: Res<crate::valle::Juego>,
    mapa: Res<MapaDelValle>,
    relieve: Res<Relieve>,
    (altura, hojas): (Res<Altura>, Option<Res<crate::hojas::Hojas>>),
    imagenes: Res<Assets<Image>>,
    mut luz: ResMut<LuzDelDia>,
    mut mallas: ResMut<Assets<Mesh>>,
    mut colores: ResMut<Assets<ColorMaterial>>,
    mut sombras: Query<(
        &Mesh2d,
        &MeshMaterial2d<ColorMaterial>,
        &mut SombrasDeCasas,
        &mut Visibility,
    )>,
    mut camara: Query<&mut Camera, With<CamaraValle>>,
    mut velos: Query<(&mut Sprite, &mut SeDesvanece), (With<Velo>, Without<Lumbre>)>,
    mut lumbres: Query<&mut SeDesvanece, (With<Lumbre>, Without<Velo>)>,
    (mut pintados, gente, mut tenido): (
        Query<
            (
                &mut Sprite,
                Option<&ChildOf>,
                Has<DeSol>,
                AnyOf<(
                    &Suelo,
                    &DePie,
                    &Copas,
                    &HojaPintada,
                    &DeSol,
                    &crate::valle::Etiquetas,
                    &SeTine,
                    &ChildOf,
                )>,
            ),
            (
                Without<Velo>,
                Without<Lumbre>,
                Without<Sombra>,
                Without<Humo>,
            ),
        >,
        Query<(), Or<(With<Narrador>, With<crate::vecindario::Personaje>)>>,
        Local<Option<[u8; 3]>>,
    ),
) {
    let (h, m) = juego.partida.instante_visible().hora;
    let minuto = h as u32 * 60 + m as u32;
    let hora = minuto as f32 / 60.0;
    let (color, tapa) = velo(hora);
    *luz = LuzDelDia {
        sol: sol(hora),
        noche: 1.0 - sol(hora).fuerza,
    };
    for (mut sprite, mut ver) in &mut velos {
        let color = Color::srgba(color[0], color[1], color[2], sprite.color.alpha());
        if sprite.color != color {
            sprite.color = color;
        }
        if ver.0 != tapa {
            ver.0 = tapa;
        }
    }
    // Todo lo del mapa toma el color de la hora; lo que es luz de sol,
    // además, se apaga con él. Solo se repinta cuando el color cambia.
    let mut color = tinte(hora);
    // Bajo techo manda la lámpara: de noche la casa no se queda a oscuras.
    if hojas.is_some_and(|h| h.bajo_techo()) {
        for (c, lampara) in color.iter_mut().zip(LUZ_DE_LAMPARA) {
            *c += (lampara - *c) * CUANTO_ALUMBRA_LA_LAMPARA;
        }
    }
    let en_bytes = color.map(|c| (c * 255.0) as u8);
    // El papel de más allá de la orilla también anochece.
    if let Ok(mut camara) = camara.single_mut()
        && let ClearColorConfig::Custom(papel) = camara.clear_color
    {
        let base = crate::valle::PAPEL_MAPA.to_srgba();
        let quiere = Color::srgb(
            base.red * color[0],
            base.green * color[1],
            base.blue * color[2],
        );
        if papel != quiere {
            camara.clear_color = ClearColorConfig::Custom(quiere);
        }
    }
    let otro_color = *tenido != Some(en_bytes);
    *tenido = Some(en_bytes);
    let sol = luz.sol.fuerza;
    for (mut sprite, de, de_sol, (.., propio, _)) in &mut pintados {
        // Lo que se acaba de poner toma el color aunque la hora no cambie.
        if !otro_color && !sprite.is_added() {
            continue;
        }
        // Las capas del mapa, lo que se marca a sí mismo y los dibujos
        // de la gente; nada más.
        if propio.is_none() && de.is_some_and(|de| !gente.contains(de.parent())) {
            continue;
        }
        let alfa = sprite.color.alpha();
        sprite.color = if de_sol {
            Color::srgba(sol, sol, sol, alfa)
        } else {
            Color::srgba(color[0], color[1], color[2], alfa)
        };
    }
    let lumbre = 0.62 * luz.noche;
    for mut ver in &mut lumbres {
        if ver.0 != lumbre {
            ver.0 = lumbre;
        }
    }
    let Ok((malla, material, mut sombras, mut visible)) = sombras.single_mut() else {
        return;
    };
    // A ras de mapa y con sol; al subir la mirada se van con el relieve.
    let a_ras = (1.0 - altura.s * 4.0).clamp(0.0, 1.0);
    let alfa = FUERZA_SOMBRA_DE_CASA * luz.sol.fuerza * a_ras;
    visible.set_if_neq(if alfa > 0.0 {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
    if colores
        .get(&material.0)
        .is_some_and(|m| m.color.alpha() != alfa)
        && let Some(mut m) = colores.get_mut(&material.0)
    {
        m.color.set_alpha(alfa);
    }
    if alfa <= 0.0 || sombras.tendida == Some(minuto) {
        return;
    }
    // El recorte se mide contra el atlas: hasta que no llega, no hay malla.
    let Some(atlas) = colores
        .get(&material.0)
        .and_then(|m| m.texture.as_ref())
        .and_then(|t| imagenes.get(t))
        .map(|i| i.size().as_vec2())
    else {
        return;
    };
    let Some(mut malla) = mallas.get_mut(&malla.0) else {
        return;
    };
    let cuantos = relieve.0.puestos.len();
    let mut puntos = Vec::with_capacity(cuantos * 4);
    let mut uvs = Vec::with_capacity(cuantos * 4);
    let mut caras = Vec::with_capacity(cuantos * 6);
    for (i, puesto) in relieve.0.puestos.iter().enumerate() {
        let sitio = a_mundo(&mapa.0, puesto.sitio);
        let (esquinas, recorte) = sombra_de_un_puesto(&relieve.0, i, sitio, &luz.sol);
        let base = puntos.len() as u32;
        puntos.extend(esquinas.map(|p| [p.x, p.y, 0.0]));
        uvs.extend(recorte.map(|p| [p.x / atlas.x, p.y / atlas.y]));
        caras.extend([base, base + 2, base + 1, base, base + 3, base + 2]);
    }
    let normales = vec![[0.0, 0.0, 1.0]; puntos.len()];
    malla.insert_attribute(Mesh::ATTRIBUTE_POSITION, puntos);
    malla.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normales);
    malla.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    malla.insert_indices(Indices::U32(caras));
    sombras.tendida = Some(minuto);
}

/// Dónde va, cuánto mide y cuánto se ve una bocanada en su viaje (0 a 1).
fn bocanada(viaje: f32) -> (Vec2, f32, f32) {
    let sitio = Vec2::new(viaje * 16.0 + (viaje * 7.0).sin() * 3.0, viaje * 44.0);
    let ver = 0.6 * (viaje * 8.0).min(1.0) * (1.0 - viaje);
    (sitio, 0.5 + 1.2 * viaje, ver)
}

fn echar_humo(
    time: Res<Time>,
    reposos: Res<crate::reposo::Reposos>,
    mut humos: Query<(&Humo, &mut Transform, &mut SeDesvanece, &ViewVisibility)>,
) {
    // Con «reducir movimiento» el humo se queda donde está.
    let ahora = if reposos.parado() {
        0.0
    } else {
        time.elapsed_secs() * 0.13
    };
    for (h, mut tr, mut ver, a_la_vista) in &mut humos {
        if !a_la_vista.get() {
            continue;
        }
        let (sitio, tamano, alfa) = bocanada((ahora + h.fase).fract());
        tr.translation = (h.boca + sitio).extend(Z_HUMO);
        tr.scale = Vec3::splat(tamano);
        ver.0 = alfa;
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

/// Si un dibujo que va delante deja al narrador detrás. `pies` es dónde pisa
/// visto en el dibujo, desde su esquina de abajo a la izquierda; `tinta` da
/// la opacidad en un punto, con la y hacia abajo.
pub(crate) fn queda_detras(
    pies: Vec2,
    alto: f32,
    dibujo: Vec2,
    tinta: impl Fn(u32, u32) -> f32,
) -> bool {
    NO_SE_PIERDE.iter().any(|&(x, y)| {
        let p = pies + Vec2::new(x, y) * alto;
        let p = Vec2::new(p.x, dibujo.y - p.y);
        p.cmpge(Vec2::ZERO).all() && p.cmplt(dibujo).all() && tinta(p.x as u32, p.y as u32) > 0.5
    })
}

/// La casa que esconde al narrador se aclara hasta que sale de detrás.
fn aclarar_lo_que_tapa(
    time: Res<Time>,
    mapa: Res<MapaDelValle>,
    relieve: Res<Relieve>,
    narrador: Query<&Transform, With<Narrador>>,
    mut de_pie: Query<(&DePie, &mut SeDesvanece)>,
) {
    let Ok(n) = narrador.single() else { return };
    let aqui = a_px(&mapa.0, n.translation.truncate());
    let k = (6.0 * time.delta_secs()).min(1.0);
    for (d, mut ver) in &mut de_pie {
        let puesto = &relieve.0.puestos[d.0];
        if !puesto.tapa {
            continue;
        }
        let meta = if relieve.0.esconde(puesto, aqui) {
            CASA_ACLARADA
        } else {
            1.0
        };
        if (ver.0 - meta).abs() > 1e-3 {
            ver.0 += (meta - ver.0) * k;
        }
    }
}

/// El narrador tapa y es tapado según dónde pisa, y sube con la piedra.
fn asentar_al_narrador(
    mapa: Res<MapaDelValle>,
    luz: Res<LuzDelDia>,
    hojas: Res<crate::hojas::Hojas>,
    juego: Res<crate::valle::Juego>,
    mut narrador: Query<(Entity, &mut Transform), With<Narrador>>,
    mut dibujos: Query<
        (&ChildOf, &mut Transform, Has<DibujoNarrador>, Has<Sombra>),
        Without<Narrador>,
    >,
) {
    let Ok((quien, mut n)) = narrador.single_mut() else {
        return;
    };
    let aqui = a_px(&mapa.0, n.translation.truncate());
    // En la cápsula cerrada va por delante de la penumbra de fuera: arrimado
    // a la consola, la cabeza pasa del borde y se le cortaba.
    n.translation.z = if hojas.capsula_a_la_vista(&juego.partida) {
        crate::hojas::Z_DENTRO_DE_LA_CAPSULA
    } else {
        z_de_pie(aqui.1)
    };
    let alza = alza_en(aqui);
    let (corrida, estirada, _) = luz.sombra_de_pie();
    for (de, mut tr, de_la_hoja, sombra) in &mut dibujos {
        if de.parent() != quien {
            continue;
        }
        if sombra && (tr.translation.x != corrida || tr.scale.x != estirada) {
            tr.translation.x = corrida;
            tr.scale.x = estirada;
        }
        let y = alza
            + if de_la_hoja {
                crate::valle::PIES_DE_LA_HOJA
            } else if sombra {
                SOMBRA_Y
            } else {
                0.0
            };
        if tr.translation.y != y {
            tr.translation.y = y;
        }
    }
}

/// Las copas están más cerca del ojo que el suelo: al andar se corren más.
fn acercar_las_copas(
    altura: Res<Altura>,
    movimiento: Res<crate::interfaz::Movimiento>,
    camara: Query<&Transform, (With<CamaraValle>, Without<Copas>)>,
    mut copas: Query<&mut Transform, With<Copas>>,
) {
    let (Ok(c), Ok(mut tr)) = (camara.single(), copas.single_mut()) else {
        return;
    };
    let cerca = if movimiento.reducido {
        0.0
    } else {
        COPAS_MAS_CERCA * (1.0 - altura.s * 4.0).clamp(0.0, 1.0)
    };
    // Crecen desde el centro de lo que se mira.
    let sitio = -cerca * c.translation.truncate();
    tr.translation.x = sitio.x;
    tr.translation.y = sitio.y;
    tr.scale = Vec3::new(1.0 + cerca, 1.0 + cerca, 1.0);
}

pub struct RelievePlugin;

impl Plugin for RelievePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Relieve>()
            .init_resource::<Mancha>()
            .init_resource::<LuzDelDia>()
            .add_systems(Startup, levantar)
            .add_systems(
                Update,
                (
                    guardar_la_hoja,
                    mover_el_sol,
                    echar_humo,
                    aclarar_lo_que_tapa,
                    asentar_al_narrador,
                    acercar_las_copas,
                )
                    .after(crate::valle::seguir_al_narrador)
                    .before(crate::valle::desvanecer_al_subir),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lo_de_delante_solo_cuenta_si_tapa_la_cabeza_o_el_pecho() {
        let dibujo = Vec2::new(400.0, 300.0);
        // Roca en los cien primeros px, solo por encima de los 150 de alto.
        let roca = |x: u32, y: u32| if x < 100 && y < 150 { 1.0 } else { 0.0 };
        let detras = |x, y| queda_detras(Vec2::new(x, y), 95.0, dibujo, roca);
        // La cabeza queda a unos 180 de alto: dentro de la roca.
        assert!(detras(50.0, 95.0));
        // Más allá de la roca, o por debajo de ella, no.
        assert!(!detras(200.0, 95.0));
        assert!(!detras(50.0, 10.0));
        // Fuera del dibujo no hay nada que tape.
        assert!(!detras(-90.0, 95.0));
    }

    #[test]
    fn lo_del_sur_va_delante_y_todo_cabe_bajo_la_luz() {
        assert!(z_de_pie(900.0) > z_de_pie(880.0));
        assert!(z_de_pie(2620.0) < Z_HUMO);
        assert!(z_de_pie(2620.0) + Z_SOMBRA < z_de_pie(0.0));
        assert!(z_de_pie(0.0) + Z_SOMBRA > Z_SUELO);
    }

    #[test]
    fn el_humo_nace_y_muere_sin_golpes() {
        assert_eq!(bocanada(0.0).2, 0.0);
        assert!(bocanada(1.0).2 < 1e-6);
        assert!(bocanada(0.3).2 > 0.2);
    }
}
