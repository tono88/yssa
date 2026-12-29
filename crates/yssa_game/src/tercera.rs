//! El mismo mapa, visto en tercera persona.
//!
//! En el último círculo el Valle ya no se mira desde arriba: la cámara baja
//! detrás del narrador y lo sigue. El escenario es la misma hoja pintada:
//! lo que en el plano no se pisa (muros, bancos, tapias) se levanta del
//! papel con su misma pintura, y la gente y las matas se ponen de pie. Las
//! reglas no cambian: se anda, se mira y se habla igual, desde otro sitio.
//!
//! La cámara es del jugador: gira a un lado y a otro (`Z` y `X`, o
//! arrastrando) y se acerca o se aleja (`V`, o la rueda), y se queda donde
//! se deja: nada la recoloca sola. Lo único que hace ella es no perder al
//! narrador: si un tejado se le pone delante, sube hasta volver a verlo.
//!
//! Todo sigue siendo el mapa 2D del juego: la cámara del Valle cambia de
//! ortográfica a perspectiva y se inclina, y lo levantado son mallas que
//! tapan de verdad lo que tienen detrás.

use bevy::asset::RenderAssetUsages;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::sprite_render::AlphaMode2d;
use yssa_core::mapa::Mapa;

use crate::hojas::Hojas;
use crate::interfaz::Movimiento;
use crate::valle::{
    CamaraValle, DelMapa, Dialogo, Figura, Juego, MapaDelValle, Narrador, Paneles, Vista, a_mundo,
    a_px,
};

/// Lo que mide una celda de la rejilla del mapa, en px.
const CELDA: f32 = 8.0;
/// Cuánto se levanta lo que no se pisa: lo que toca suelo, y cada celda
/// más hacia dentro, hasta el tope.
const ALTO_AL_BORDE: f32 = 15.0;
const ALTO_POR_CELDA: f32 = 11.0;
const CELDAS_DE_TOPE: u8 = 4;
/// Dónde cae la pared entre el centro de la última celda que se pisa y el de
/// la primera que no. Va metida (0,5 sería el borde) para que quien se arrima
/// a ella no la atraviese.
const HASTA_LA_PARED: f32 = 0.9;
/// La cámara: cuánto se tumba desde la vertical, a qué distancia sigue al
/// narrador, cuánto abre y a qué punto mira (algo por delante y a media altura).
const TUMBADA: f32 = 0.92;
const DISTANCIA: f32 = 470.0;
const ABRE: f32 = 0.56;
const MIRA: Vec3 = Vec3::new(0.0, 46.0, 24.0);
/// Girar: hasta dónde se deja, a cada lado (más allá se verían las espaldas
/// de lo pintado), y lo deprisa que va con la tecla, en radianes por segundo.
const GIRO_TOPE: f32 = 0.68;
const GIRO_POR_S: f32 = 1.15;
/// Lo que gira por cada px que se arrastra.
const GIRO_POR_PX: f32 = 0.004;
/// Las tres distancias de `V`, y entre qué dos se mueve la rueda.
const DISTANCIAS: [f32; 3] = [1.0, 1.55, 0.72];
const RUEDA: (f32, f32) = (0.65, 1.7);
/// Andando, la cámara enseña un poco más de lo que hay por delante.
const POR_DELANTE: f32 = 38.0;
/// Lo que tarda en llegar adonde va: el giro casi nada, lo demás más calmo.
const PRISA_DEL_GIRO: f32 = 14.0;
const PRISA_DE_LO_DEMAS: f32 = 2.6;
/// Para no perder al narrador: hasta qué altura suya hay que verlo, hasta
/// qué distancia se busca lo que lo tapa y cuánto se endereza como mucho.
const SE_LE_VE_DESDE: f32 = 16.0;
const TAPA_HASTA: f32 = 110.0;
const TUMBADA_MINIMA: f32 = 0.42;

const TECLA_GIRAR_A_UN_LADO: KeyCode = KeyCode::KeyZ;
const TECLA_GIRAR_AL_OTRO: KeyCode = KeyCode::KeyX;
const TECLA_DE_ACERCAR: KeyCode = KeyCode::KeyV;
/// Lo que dice la barra de ayuda.
pub(crate) const AYUDA: &str = "Z X  girar la vista     V  acercarla";
/// Cuánto se endereza lo que está de pie: casi a plomo.
const DE_PIE: f32 = 1.46;
/// La luz no da igual en lo alto que en las caras.
const CARA_AL_SUR: f32 = 0.7;
const CARA_AL_LADO: f32 = 0.82;

/// Lo que se pone de pie cuando la cámara baja: gente, matas, objetos.
#[derive(Component)]
pub(crate) struct DePie;

/// Lo que cuelga de alguien de pie y debe seguir tumbado en el suelo.
#[derive(Component)]
pub(crate) struct Tumbado;

/// Una malla del mapa que toma el color de la hora, como los dibujos.
#[derive(Component)]
pub(crate) struct MallaQueSeTine;

/// Lo levantado de una hoja.
#[derive(Component)]
struct Levantado(usize);

/// Cómo se mira: cuánto se tumba la cámara desde la vertical, cuánto se
/// endereza lo que está de pie y si lo que no se pisa se levanta en bloque.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Lente {
    tumbada: f32,
    de_pie: f32,
    con_relieve: bool,
    /// Si la cámara es del jugador: gira y se acerca.
    se_gira: bool,
    /// Cuánto abre, en radianes, y lo lejos que sigue, de veces `DISTANCIA`.
    abre: f32,
    lejos: f32,
}

/// La del regreso: la cámara detrás del narrador y el mundo levantado.
const DE_CERCA: Lente = Lente {
    tumbada: TUMBADA,
    de_pie: DE_PIE,
    con_relieve: true,
    se_gira: true,
    abre: ABRE,
    lejos: 1.0,
};

/// La de la meseta en el regreso: más baja y más abierta, para que se vea
/// lo alta que es la Cinta que la rodea (`cinta.rs`).
const A_RAS: Lente = Lente {
    tumbada: 1.09,
    abre: 0.76,
    lejos: 0.72,
    ..DE_CERCA
};

/// La del Valle en el regreso: la misma cámara detrás del narrador, sobre
/// el mapa de siempre, con las casas y la gente de pie.
const EL_VALLE_DESPUES: Lente = Lente {
    tumbada: 0.84,
    de_pie: 1.26,
    con_relieve: false,
    se_gira: false,
    abre: ABRE,
    lejos: 1.0,
};

impl Lente {
    /// Una lente a medio tumbar, con el papel del mapa plano y lo demás de
    /// pie sobre él, como un teatrillo.
    fn de_teatrillo(tumbada: f32) -> Lente {
        Lente {
            tumbada,
            de_pie: (tumbada * 1.5).min(DE_PIE),
            con_relieve: false,
            se_gira: false,
            abre: ABRE,
            lejos: 1.0,
        }
    }
}

#[derive(Resource, Default)]
pub(crate) struct Tercera {
    activa: bool,
    /// La lente en uso, si se mira en perspectiva.
    lente: Option<Lente>,
    /// Pedida a mano para probar, en cualquier hoja: `?tercera=1` es la del
    /// regreso; `?tercera=0.5` (un ángulo) es la de teatrillo a ese ángulo.
    forzada: Option<Lente>,
    /// Las hojas que ya tienen lo suyo levantado.
    hechas: Vec<usize>,
    /// Lo que se levanta cada celda de la hoja en la que se está, para saber
    /// qué tapa al narrador.
    alturas: Option<(usize, Alturas)>,
    /// Hacia dónde mira la cámara y hacia dónde va girando.
    giro: f32,
    giro_pedido: f32,
    /// Lo lejos que está, de veces `DISTANCIA`, y lo que se pidió.
    lejos: Suave,
    lejos_pedido: f32,
    /// Cuánto se tumba ahora mismo (menos si algo tapa al narrador).
    tumbada: Suave,
    /// Lo que se adelanta al narrador cuando anda.
    delante: Vec2,
}

/// Algo que va suavemente adonde se le pide; hasta la primera vez, no está
/// en ninguna parte y va de golpe.
#[derive(Default, Clone, Copy)]
struct Suave(Option<f32>);

impl Suave {
    fn ir(&mut self, meta: f32, k: f32) -> f32 {
        let ahora = self.0.map_or(meta, |v| v + (meta - v) * k);
        self.0 = Some(ahora);
        ahora
    }
}

/// Lo que sube cada celda de una hoja.
struct Alturas {
    nx: usize,
    ny: usize,
    origen: (f32, f32),
    sube: Vec<f32>,
}

impl Alturas {
    fn de(mapa: &Mapa) -> Alturas {
        let (nx, ny, hondo) = hondura(mapa);
        Alturas {
            nx,
            ny,
            origen: mapa.origen(),
            sube: hondo
                .iter()
                .map(|d| match d {
                    0 => 0.0,
                    d => ALTO_AL_BORDE + ALTO_POR_CELDA * f32::from(d - 1),
                })
                .collect(),
        }
    }

    /// Lo que sube un punto, en px del juego.
    fn en(&self, (x, y): (f32, f32)) -> f32 {
        let i = ((x - self.origen.0) / CELDA).floor();
        let j = ((y - self.origen.1) / CELDA).floor();
        if i < 0.0 || j < 0.0 || i as usize >= self.nx || j as usize >= self.ny {
            return 0.0;
        }
        self.sube[j as usize * self.nx + i as usize]
    }

    /// Cuánto se puede tumbar la cámara, girada así, sin que algo tape al
    /// narrador, que está en `aqui`.
    fn deja_tumbar(&self, aqui: (f32, f32), giro: f32, tumbada: f32) -> f32 {
        // De él hacia la cámara, en px de la hoja (la y baja al sur).
        let hacia = (giro.sin(), giro.cos());
        let mut deja = tumbada;
        let mut lejos = CELDA;
        while lejos <= TAPA_HASTA {
            let sube = self.en((aqui.0 + hacia.0 * lejos, aqui.1 + hacia.1 * lejos));
            if sube > SE_LE_VE_DESDE {
                deja = deja.min((lejos / (sube - SE_LE_VE_DESDE)).atan());
            }
            lejos += CELDA / 2.0;
        }
        deja.max(TUMBADA_MINIMA.min(tumbada))
    }
}

impl Tercera {
    /// Si ahora mismo se mira en tercera persona.
    pub(crate) fn activa(&self) -> bool {
        self.activa
    }

    /// Si se mira en perspectiva y la cámara se puede girar.
    pub(crate) fn se_gira(&self) -> bool {
        self.lente.is_some_and(|l| l.se_gira)
    }

    /// Hacia dónde se anda en el papel cuando en la pantalla se pide ir
    /// hacia `d`: arriba es siempre lo que la cámara tiene delante.
    pub(crate) fn rumbo(&self, d: Vec2) -> Vec2 {
        if self.se_gira() {
            Vec2::from_angle(self.giro).rotate(d)
        } else {
            d
        }
    }

    /// Lo que se enseña a las pruebas.
    pub(crate) fn estado(&self) -> String {
        match self.lente {
            Some(_) => format!(
                r#"{{"giro":{:.2},"lejos":{:.2},"tumbada":{:.2}}}"#,
                self.giro,
                self.lejos.0.unwrap_or(1.0),
                self.tumbada.0.unwrap_or(0.0)
            ),
            None => "null".into(),
        }
    }
}

/// Cuánto se tumba la cámara en los círculos de en medio: en cada uno se
/// mira el mismo mundo desde un poco más abajo.
const TUMBADA_DEL_CIRCULO_1: f32 = 0.35;
const TUMBADA_DEL_CIRCULO_2: f32 = 0.6;

/// Cómo toca mirar. En el primer círculo, desde arriba; en el segundo y el
/// tercero la cámara se va tumbando sobre el mismo papel, con la gente y las
/// casas de pie; en la cápsula se vuelve a mirar desde arriba; y en el
/// regreso (y en la meseta cuando el narrador ya ha vuelto), en tercera
/// persona, detrás de él y con el mundo levantado.
fn toca(circulo: u8, hoja: usize) -> Option<Lente> {
    if hoja == crate::hojas::REGRESO {
        return Some(DE_CERCA);
    }
    if circulo >= crate::circulos::ULTIMO && hoja == crate::hojas::MESETA {
        return Some(A_RAS);
    }
    match circulo {
        1 => Some(Lente::de_teatrillo(TUMBADA_DEL_CIRCULO_1)),
        2 => Some(Lente::de_teatrillo(TUMBADA_DEL_CIRCULO_2)),
        crate::circulos::ULTIMO if hoja == crate::hojas::VALLE => Some(EL_VALLE_DESPUES),
        _ => None,
    }
}

/// La lente que pide `?tercera=`: nada, la del regreso o un ángulo.
fn pedida(valor: Option<&str>) -> Option<Lente> {
    match valor? {
        "0" | "" => None,
        "1" => Some(DE_CERCA),
        angulo => angulo
            .parse::<f32>()
            .ok()
            .filter(|a| (0.05..=1.2).contains(a))
            .map(Lente::de_teatrillo),
    }
}

/// Cuántas celdas hay desde cada una hasta suelo que se pisa: 0 lo que se
/// pisa, y de ahí hacia dentro hasta el tope.
fn hondura(mapa: &Mapa) -> (usize, usize, Vec<u8>) {
    let (ox, oy) = mapa.origen();
    let (w, h) = mapa.datos.tamano;
    let (nx, ny) = ((w as f32 / CELDA) as usize, (h as f32 / CELDA) as usize);
    let en = |i: usize, j: usize| j * nx + i;
    let mut hondo = vec![0u8; nx * ny];
    for j in 0..ny {
        for i in 0..nx {
            let (x, y) = (ox + (i as f32 + 0.5) * CELDA, oy + (j as f32 + 0.5) * CELDA);
            // El corro del patio no se pisa, pero sus piedras son dibujos.
            if !mapa.caminable(x, y) && !crate::brote::en_el_corro((x, y)) {
                hondo[en(i, j)] = u8::MAX;
            }
        }
    }
    for vuelta in 1..=CELDAS_DE_TOPE {
        let antes = hondo.clone();
        for j in 0..ny {
            for i in 0..nx {
                if antes[en(i, j)] != u8::MAX {
                    continue;
                }
                let toca_menos = (j.saturating_sub(1)..=(j + 1).min(ny - 1)).any(|b| {
                    (i.saturating_sub(1)..=(i + 1).min(nx - 1))
                        .any(|a| antes[en(a, b)] == vuelta - 1)
                });
                if toca_menos {
                    hondo[en(i, j)] = vuelta;
                }
            }
        }
    }
    for d in &mut hondo {
        *d = (*d).min(CELDAS_DE_TOPE);
    }
    (nx, ny, hondo)
}

/// De dónde viene la luz (del noroeste y de arriba), para dar forma a lo
/// levantado.
const LUZ: Vec3 = Vec3::new(-0.42, 0.38, 0.82);

/// La malla de lo levantado. Donde lo que no se pisa toca suelo sube una
/// pared corta; de ahí hacia dentro, el papel se comba hacia arriba como un
/// tejado bajo. La pintura es la de la hoja, con la luz de cada cara.
///
/// El contorno no sigue la rejilla celda a celda: se traza entre los centros
/// de las celdas, de modo que un borde en diagonal o en curva sale en
/// chaflán y no en escalera. Los tramos rectos caen donde caían.
fn malla(mapa: &Mapa) -> Mesh {
    let (nx, ny, hondo) = hondura(mapa);
    let (ox, oy) = mapa.origen();
    let (w, h) = (mapa.datos.tamano.0 as f32, mapa.datos.tamano.1 as f32);
    // La hondura de una celda; fuera de la hoja vale la del borde, para que
    // la hoja no acabe en una pared.
    let de = |i: isize, j: isize| -> u8 {
        let (i, j) = (i.clamp(0, nx as isize - 1), j.clamp(0, ny as isize - 1));
        hondo[j as usize * nx + i as usize]
    };
    // El centro de una celda, en px de la hoja, con lo que sube: lo que
    // piden de media ella y las que la rodean, para que un poste de tres
    // celdas no acabe en pico y un muro ancho se combe poco a poco.
    let centro = |i: isize, j: isize| -> (f32, f32, f32) {
        let dentro: f32 = (-1..=1)
            .flat_map(|b| (-1..=1).map(move |a| (a, b)))
            .map(|(a, b)| f32::from(de(i + a, j + b).saturating_sub(1)))
            .sum();
        let sube = ALTO_AL_BORDE + ALTO_POR_CELDA * dentro / 9.0;
        ((i as f32 + 0.5) * CELDA, (j as f32 + 0.5) * CELDA, sube)
    };
    let mut sitios: Vec<[f32; 3]> = Vec::new();
    let mut pintura: Vec<[f32; 2]> = Vec::new();
    let mut luz: Vec<[f32; 4]> = Vec::new();
    let mut orden: Vec<u32> = Vec::new();
    // Una cara: sus esquinas en px de la hoja, con su altura, dadas en
    // orden contrario al reloj vistas desde arriba.
    let mut cara = |esquinas: &[(f32, f32, f32)], claro: Option<f32>| {
        let base = sitios.len() as u32;
        let en_el_mundo: Vec<Vec3> = esquinas
            .iter()
            .map(|&(x, y, z)| a_mundo(mapa, (ox + x, oy + y)).extend(z))
            .collect();
        // Sin luz dada, la que le toca por cómo está inclinada.
        let claro = claro.unwrap_or_else(|| {
            let n = en_el_mundo.len();
            let normal: Vec3 = (0..n)
                .map(|k| en_el_mundo[k].cross(en_el_mundo[(k + 1) % n]))
                .sum();
            0.66 + 0.4 * normal.normalize_or_zero().dot(LUZ.normalize()).max(0.0)
        });
        for (m, &(x, y, _)) in en_el_mundo.iter().zip(esquinas) {
            sitios.push(m.to_array());
            pintura.push([x / w, y / h]);
            luz.push([claro, claro, claro, 1.0]);
        }
        for k in 1..esquinas.len() as u32 - 1 {
            orden.extend([base, base + k, base + k + 1]);
        }
    };
    // Entre cada cuatro centros vecinos, la parte levantada: sus centros
    // levantados y, donde un lado pasa de levantado a suelo, su mitad.
    for j in -1..ny as isize {
        for i in -1..nx as isize {
            // Noroeste, suroeste, sureste, noreste: contra el reloj.
            let vecinos = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)];
            let sube = vecinos.map(|(a, b)| de(a, b) > 0);
            if !sube.contains(&true) {
                continue;
            }
            let puntos = vecinos.map(|(a, b)| centro(a, b));
            // Cada esquina de la cara, y si es la mitad de un lado.
            let mut arriba: Vec<((f32, f32, f32), bool)> = Vec::with_capacity(8);
            for k in 0..4 {
                let sig = (k + 1) % 4;
                if sube[k] {
                    arriba.push((puntos[k], false));
                }
                if sube[k] != sube[sig] {
                    // Del suelo a lo levantado, casi hasta su centro.
                    let (suelo, alto) = if sube[k] {
                        (puntos[sig], puntos[k])
                    } else {
                        (puntos[k], puntos[sig])
                    };
                    let mitad = (
                        suelo.0 + (alto.0 - suelo.0) * HASTA_LA_PARED,
                        suelo.1 + (alto.1 - suelo.1) * HASTA_LA_PARED,
                        ALTO_AL_BORDE,
                    );
                    arriba.push((mitad, true));
                }
            }
            let esquinas: Vec<(f32, f32, f32)> = arriba.iter().map(|(p, _)| *p).collect();
            cara(&esquinas, None);
            // Las paredes: de mitad a mitad, que es por donde pasa el borde.
            for n in 0..arriba.len() {
                let ((desde, una), (hasta, otra)) = (arriba[n], arriba[(n + 1) % arriba.len()]);
                if !(una && otra) {
                    continue;
                }
                // Hacia dónde mira, en px de la hoja (la y baja al sur). La
                // que mira al norte no se ve nunca; la del sur va más en sombra.
                let fuera = Vec2::new(desde.1 - hasta.1, hasta.0 - desde.0).normalize_or_zero();
                if fuera.y < -0.9 {
                    continue;
                }
                let claro = CARA_AL_LADO + (CARA_AL_SUR - CARA_AL_LADO) * fuera.y.max(0.0);
                cara(
                    &[
                        (desde.0, desde.1, ALTO_AL_BORDE),
                        (desde.0, desde.1, 0.0),
                        (hasta.0, hasta.1, 0.0),
                        (hasta.0, hasta.1, ALTO_AL_BORDE),
                    ],
                    Some(claro),
                );
            }
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, sitios)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, pintura)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, luz)
    .with_inserted_indices(Indices::U32(orden))
}

/// Decide si toca y levanta lo de la hoja en la que se está, una vez.
fn decidir(
    mut commands: Commands,
    assets: Res<AssetServer>,
    juego: Res<Juego>,
    hojas: Res<Hojas>,
    mapa: Res<MapaDelValle>,
    vista: Res<Vista>,
    perfil: Res<crate::grieta::Perfil>,
    mut tercera: ResMut<Tercera>,
    mut mallas: ResMut<Assets<Mesh>>,
    mut colores: ResMut<Assets<ColorMaterial>>,
    mut levantado: Query<(&Levantado, &mut Visibility)>,
) {
    let hoja = hojas.actual();
    let lente = tercera
        .forzada
        .or_else(|| toca(juego.partida.guion.circulo, hoja))
        .filter(|_| *vista == Vista::Valle && !perfil.ocupado() && !hojas.bajo_techo());
    let activa = lente.is_some();
    if tercera.activa != activa {
        tercera.activa = activa;
    }
    if tercera.lente != lente {
        tercera.lente = lente;
    }
    let con_relieve = lente.is_some_and(|l| l.con_relieve);
    if con_relieve && tercera.alturas.as_ref().is_none_or(|(h, _)| *h != hoja) {
        tercera.alturas = Some((hoja, Alturas::de(&mapa.0)));
    } else if !con_relieve && tercera.alturas.is_some() {
        tercera.alturas = None;
    }
    if con_relieve && !tercera.hechas.contains(&hoja) {
        tercera.hechas.push(hoja);
        commands.spawn((
            Mesh2d(mallas.add(malla(&mapa.0))),
            MeshMaterial2d(colores.add(ColorMaterial {
                texture: Some(assets.load(crate::hojas::pintura_de(hoja))),
                alpha_mode: AlphaMode2d::Opaque,
                ..default()
            })),
            Transform::from_xyz(0.0, 0.0, 0.5),
            Levantado(hoja),
            MallaQueSeTine,
            DelMapa,
        ));
    }
    for (de, mut visible) in &mut levantado {
        let quiere = if con_relieve && de.0 == hoja {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        visible.set_if_neq(quiere);
    }
}

/// Lo levantado toma el color de la hora: de noche no brilla solo.
fn tenir_las_mallas(
    juego: Res<Juego>,
    mallas: Query<&MeshMaterial2d<ColorMaterial>, With<MallaQueSeTine>>,
    mut colores: ResMut<Assets<ColorMaterial>>,
) {
    let (h, m) = juego.partida.instante_visible().hora;
    let [r, g, b] = yssa_core::relieve::tinte(f32::from(h) + f32::from(m) / 60.0);
    let color = Color::srgb(r, g, b);
    for material in &mallas {
        if colores.get(&material.0).is_some_and(|c| c.color != color)
            && let Some(mut c) = colores.get_mut(&material.0)
        {
            c.color = color;
        }
    }
}

/// El jugador gira la cámara y la acerca.
fn llevar_la_camara(
    time: Res<Time>,
    teclado: Res<ButtonInput<KeyCode>>,
    pulsadas: Res<crate::teclas::Pulsadas>,
    raton: Res<ButtonInput<MouseButton>>,
    arrastre: Res<AccumulatedMouseMotion>,
    rueda: Res<AccumulatedMouseScroll>,
    paneles: Res<Paneles>,
    dialogo: Res<Dialogo>,
    mut tercera: ResMut<Tercera>,
) {
    if tercera.lejos_pedido == 0.0 {
        tercera.lejos_pedido = DISTANCIAS[0];
    }
    if !tercera.se_gira() {
        // Donde la cámara no gira, vuelve a su sitio.
        tercera.giro_pedido = 0.0;
        return;
    }
    if paneles.cuaderno || paneles.a_pantalla_limpia() {
        return;
    }
    let dt = time.delta_secs().min(0.1);
    let mut gira = 0.0;
    // Girar a un lado es ver más de ese lado.
    if teclado.pressed(TECLA_GIRAR_A_UN_LADO) {
        gira += GIRO_POR_S * dt;
    }
    if teclado.pressed(TECLA_GIRAR_AL_OTRO) {
        gira -= GIRO_POR_S * dt;
    }
    if raton.pressed(MouseButton::Left) || raton.pressed(MouseButton::Right) {
        gira -= arrastre.delta.x * GIRO_POR_PX;
    }
    if gira != 0.0 {
        tercera.giro_pedido = (tercera.giro_pedido + gira).clamp(-GIRO_TOPE, GIRO_TOPE);
    }
    if !dialogo.vacio() {
        return;
    }
    if pulsadas.una(TECLA_DE_ACERCAR) {
        tercera.lejos_pedido = siguiente_distancia(tercera.lejos_pedido);
    }
    if rueda.delta.y != 0.0 {
        let paso = 1.0 - rueda.delta.y.signum() * 0.08;
        tercera.lejos_pedido = (tercera.lejos_pedido * paso).clamp(RUEDA.0, RUEDA.1);
    }
}

/// La distancia que sigue a la que hay: de paseo, de lejos, de cerca.
fn siguiente_distancia(ahora: f32) -> f32 {
    let cual = DISTANCIAS
        .iter()
        .enumerate()
        .min_by(|a, b| (a.1 - ahora).abs().total_cmp(&(b.1 - ahora).abs()))
        .map_or(0, |(i, _)| i);
    DISTANCIAS[(cual + 1) % DISTANCIAS.len()]
}

/// Lo que la cámara no se acerca a cada borde de la hoja, para que no se
/// vea dónde acaba el papel: a los lados, al norte y al sur, en px.
const DEL_BORDE: (f32, f32, f32) = (190.0, 210.0, 90.0);

/// El punto que sigue la cámara, sin salirse de lo pintado.
fn dentro_de_la_hoja(mapa: &Mapa, sigue: Vec2, lejos: f32) -> Vec2 {
    let (ox, oy) = mapa.origen();
    let (w, h) = (mapa.datos.tamano.0 as f32, mapa.datos.tamano.1 as f32);
    let (lado, norte, sur) = DEL_BORDE;
    let (x, y) = a_px(mapa, sigue);
    let entre = |v: f32, de: f32, hasta: f32| v.clamp(de.min(hasta), hasta.max(de));
    a_mundo(
        mapa,
        (
            entre(x, ox + lado * lejos, ox + w - lado * lejos),
            entre(y, oy + norte * lejos, oy + h - sur * lejos),
        ),
    )
}

/// Baja la cámara detrás del narrador, o la devuelve a lo alto.
fn colocar_la_camara(
    time: Res<Time>,
    movimiento: Res<Movimiento>,
    mapa: Res<MapaDelValle>,
    mut tercera: ResMut<Tercera>,
    narrador: Query<(&Transform, &Figura), (With<Narrador>, Without<CamaraValle>)>,
    mut camara: Query<(&mut Transform, &mut Projection), With<CamaraValle>>,
) {
    let (Ok((n, figura)), Ok((mut c, mut proyeccion))) = (narrador.single(), camara.single_mut())
    else {
        return;
    };
    let en_perspectiva = matches!(*proyeccion, Projection::Perspective(_));
    let Some(lente) = tercera.lente else {
        if en_perspectiva {
            *proyeccion = Projection::Orthographic(OrthographicProjection::default_2d());
            c.rotation = Quat::IDENTITY;
            c.translation.z = 0.0;
            tercera.tumbada = Suave::default();
            tercera.lejos = Suave::default();
        }
        return;
    };
    let abre_ahora = match &*proyeccion {
        Projection::Perspective(p) => p.fov,
        _ => 0.0,
    };
    if !en_perspectiva || abre_ahora != lente.abre {
        *proyeccion = Projection::Perspective(PerspectiveProjection {
            fov: lente.abre,
            near: 4.0,
            far: 9000.0,
            ..default()
        });
    }
    let dt = time.delta_secs().min(0.1);
    let k = |prisa: f32| 1.0 - (-prisa * dt).exp();
    tercera.giro += (tercera.giro_pedido - tercera.giro) * k(PRISA_DEL_GIRO);
    let giro = tercera.giro;
    // Lo que haga falta para no perderlo detrás de un tejado.
    let aqui = a_px(&mapa.0, n.translation.truncate());
    let deja = match &tercera.alturas {
        Some((_, a)) => a.deja_tumbar(aqui, giro, lente.tumbada),
        None => lente.tumbada,
    };
    let tumbada = tercera.tumbada.ir(deja, k(PRISA_DE_LO_DEMAS));
    let pedido = if lente.se_gira {
        tercera.lejos_pedido
    } else {
        DISTANCIAS[0]
    };
    let veces = tercera.lejos.ir(pedido, k(PRISA_DE_LO_DEMAS * 1.6));
    let lejos = veces * lente.lejos * DISTANCIA;
    // Quien pidió menos movimiento no tiene una cámara que se adelanta.
    let meta = if lente.se_gira && figura.paso().is_some() && !movimiento.reducido {
        figura.rumbo() * POR_DELANTE
    } else {
        Vec2::ZERO
    };
    let delante = tercera.delante;
    tercera.delante = delante + (meta - delante) * k(PRISA_DE_LO_DEMAS);
    // De cerca se mira más a su altura; de lejos, más por delante.
    let por_delante = Vec2::from_angle(giro).rotate(MIRA.truncate()) * veces;
    let sigue = n.translation.truncate() + tercera.delante;
    let sigue = if lente.con_relieve || lente == EL_VALLE_DESPUES {
        dentro_de_la_hoja(&mapa.0, sigue, veces)
    } else {
        sigue
    };
    let mira = (sigue + por_delante).extend(MIRA.z);
    let atras = Vec2::from_angle(giro).rotate(Vec2::NEG_Y) * tumbada.sin();
    let ojo = mira + atras.extend(tumbada.cos()) * lejos;
    *c = Transform::from_translation(ojo).looking_at(mira, Vec3::Z);
}

/// Cómo está girado algo de pie: lo que gira en su propio papel, quitando
/// lo que se le enderezó y lo que se volvió hacia la cámara.
fn giro_en_el_papel(giro: Quat) -> f32 {
    let alto = giro * Vec3::Z;
    let tumbo = alto.truncate().length();
    let de_pie = if tumbo > 1e-4 {
        Quat::from_rotation_z(alto.x.atan2(-alto.y)) * Quat::from_rotation_x(tumbo.atan2(alto.z))
    } else {
        Quat::IDENTITY
    };
    let x = de_pie.inverse() * (giro * Vec3::X);
    x.y.atan2(x.x)
}

/// El giro de lo que está de pie, vuelto hacia la cámara.
fn puesto_de_pie(volverse: f32, enderezarse: f32, en_el_papel: f32) -> Quat {
    Quat::from_rotation_z(volverse)
        * Quat::from_rotation_x(enderezarse)
        * Quat::from_rotation_z(en_el_papel)
}

/// Pone de pie (o vuelve a tumbar) lo que debe verse levantado, siempre de
/// cara a la cámara.
fn poner_de_pie(
    tercera: Res<Tercera>,
    mut de_pie: Query<&mut Transform, (With<DePie>, Without<Tumbado>)>,
    mut tumbados: Query<&mut Transform, With<Tumbado>>,
) {
    let (cuanto, volverse) = tercera
        .lente
        .map_or((0.0, 0.0), |l| (l.de_pie, tercera.giro));
    for mut t in &mut de_pie {
        let quiere = puesto_de_pie(volverse, cuanto, giro_en_el_papel(t.rotation));
        if !t.rotation.abs_diff_eq(quiere, 1e-4) {
            t.rotation = quiere;
        }
    }
    let quiere = puesto_de_pie(volverse, cuanto, 0.0).inverse();
    for mut t in &mut tumbados {
        if !t.rotation.abs_diff_eq(quiere, 1e-4) {
            t.rotation = quiere;
        }
    }
}

pub struct TerceraPlugin;

impl Plugin for TerceraPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Tercera {
            forzada: pedida(crate::valle::parametro("tercera").as_deref()),
            ..default()
        })
        .add_systems(
            Update,
            (
                decidir,
                tenir_las_mallas,
                llevar_la_camara,
                colocar_la_camara,
            )
                .chain()
                .after(crate::valle::seguir_al_narrador),
        )
        .add_systems(
            PostUpdate,
            poner_de_pie.before(bevy::transform::TransformSystems::Propagate),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solo_el_regreso_se_mira_en_tercera_persona() {
        assert_eq!(toca(6, crate::hojas::REGRESO), Some(DE_CERCA));
        assert_eq!(toca(6, crate::hojas::MESETA), Some(A_RAS));
        assert_eq!(toca(3, crate::hojas::MESETA), None);
        // En el Valle de siempre, la misma cámara sin levantar el papel.
        let valle = toca(6, crate::hojas::VALLE).unwrap();
        assert!(!valle.con_relieve && !valle.se_gira);
        assert!(valle.tumbada > TUMBADA_DEL_CIRCULO_2 && valle.tumbada < DE_CERCA.tumbada);
        assert_eq!(toca(0, crate::hojas::VALLE), None);
    }

    #[test]
    fn cada_circulo_mira_desde_un_poco_mas_abajo() {
        let uno = toca(1, crate::hojas::VALLE).unwrap();
        let dos = toca(2, crate::hojas::VALLE).unwrap();
        assert!(!uno.con_relieve && !dos.con_relieve);
        assert!(0.0 < uno.tumbada && uno.tumbada < dos.tumbada && dos.tumbada < DE_CERCA.tumbada);
        // En la cápsula se mira desde arriba.
        for c in 3..=5 {
            assert_eq!(toca(c, crate::hojas::MESETA), None);
        }
    }

    #[test]
    fn la_lente_pedida_a_mano_es_la_del_regreso_o_un_angulo() {
        assert_eq!(pedida(None), None);
        assert_eq!(pedida(Some("0")), None);
        assert_eq!(pedida(Some("1")), Some(DE_CERCA));
        let l = pedida(Some("0.5")).unwrap();
        assert!(!l.con_relieve && l.tumbada == 0.5 && l.de_pie > 0.5);
        assert_eq!(pedida(Some("9")), None);
        assert_eq!(pedida(Some("algo")), None);
    }

    #[test]
    fn lo_que_no_se_pisa_se_levanta_y_lo_que_se_pisa_no() {
        for mapa in &Hojas::nuevas(crate::valle::cargar_mapa()).mapas()[1..] {
            let (nx, ny, hondo) = hondura(mapa);
            assert_eq!(nx * ny, hondo.len());
            let (ox, oy) = mapa.origen();
            let mut levantadas = 0;
            for j in 0..ny {
                for i in 0..nx {
                    let px = (ox + (i as f32 + 0.5) * CELDA, oy + (j as f32 + 0.5) * CELDA);
                    let pisa = mapa.caminable(px.0, px.1) || crate::brote::en_el_corro(px);
                    let d = hondo[j * nx + i];
                    assert_eq!(pisa, d == 0, "celda {i},{j}");
                    assert!(d <= CELDAS_DE_TOPE);
                    levantadas += usize::from(d > 0);
                }
            }
            assert!(levantadas > 100);
            // Cada celda levantada tiene al menos su cara de arriba, y
            // nada sube más que el tope.
            let malla = malla(mapa);
            assert!(malla.count_vertices() >= levantadas * 4);
            let tope = ALTO_AL_BORDE + ALTO_POR_CELDA * (CELDAS_DE_TOPE - 1) as f32;
            let Some(bevy::mesh::VertexAttributeValues::Float32x3(sitios)) =
                malla.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("la malla no tiene sitios");
            };
            assert!(sitios.iter().all(|p| (0.0..=tope + 0.01).contains(&p[2])));
        }
    }

    #[test]
    fn el_giro_en_el_papel_se_conserva_al_ponerse_de_pie() {
        for giro in [-0.4f32, 0.0, 0.25, 1.1] {
            let tumbado = Quat::from_rotation_z(giro);
            assert!((giro_en_el_papel(tumbado) - giro).abs() < 1e-4);
            // Se mire desde donde se mire.
            for volverse in [-GIRO_TOPE, -0.2, 0.0, 0.5] {
                let de_pie = puesto_de_pie(volverse, DE_PIE, giro);
                assert!(
                    (giro_en_el_papel(de_pie) - giro).abs() < 1e-3,
                    "{giro} {volverse}"
                );
            }
        }
    }

    #[test]
    fn lo_tumbado_sigue_en_el_suelo_se_mire_desde_donde_se_mire() {
        for volverse in [-0.6, 0.0, 0.4] {
            let de_pie = puesto_de_pie(volverse, DE_PIE, 0.0);
            let sombra = de_pie * puesto_de_pie(volverse, DE_PIE, 0.0).inverse();
            assert!(sombra.abs_diff_eq(Quat::IDENTITY, 1e-4));
        }
    }

    #[test]
    fn arriba_es_siempre_lo_que_la_camara_tiene_delante() {
        let mut t = Tercera {
            lente: Some(DE_CERCA),
            giro: 0.5,
            ..default()
        };
        // La cámara mira hacia donde se va al pedir «arriba».
        let arriba = t.rumbo(Vec2::Y);
        let mira = Vec2::from_angle(0.5).rotate(Vec2::Y);
        assert!(arriba.distance(mira) < 1e-5);
        assert!((arriba.length() - 1.0).abs() < 1e-5);
        // Desde arriba, o donde no gira, arriba es el norte.
        t.lente = None;
        assert_eq!(t.rumbo(Vec2::Y), Vec2::Y);
        t.lente = Some(EL_VALLE_DESPUES);
        assert_eq!(t.rumbo(Vec2::X), Vec2::X);
    }

    #[test]
    fn la_camara_sube_cuando_algo_tapa_al_narrador() {
        let hojas = Hojas::nuevas(crate::valle::cargar_mapa());
        let mapa = &hojas.mapas()[crate::hojas::REGRESO];
        let a = Alturas::de(mapa);
        let px = |x, y| hojas.px(crate::hojas::REGRESO, (x, y));
        // En mitad del patio no hay nada que lo tape.
        let libre = a.deja_tumbar(px(1000.0, 520.0), 0.0, TUMBADA);
        assert_eq!(libre, TUMBADA);
        // Justo detrás de una casa de la hoja, sí: sube, sin llegar a plomo.
        let (w, h) = mapa.datos.tamano;
        let detras_de_una_casa: Vec<(f32, f32)> = (0..h / 8)
            .flat_map(|j| (0..w / 8).map(move |i| (i as f32 * 8.0 + 4.0, j as f32 * 8.0 + 4.0)))
            .map(|(x, y)| px(x, y))
            .filter(|&(x, y)| mapa.caminable(x, y) && a.en((x, y + 30.0)) > 45.0)
            .collect();
        assert!(detras_de_una_casa.len() > 20);
        for (x, y) in detras_de_una_casa {
            let detras = a.deja_tumbar((x, y), 0.0, TUMBADA);
            assert!((TUMBADA_MINIMA..TUMBADA).contains(&detras), "{detras}");
            // Y con ella subida, la vista le pasa por encima a todo.
            let mut lejos = CELDA;
            while lejos < TAPA_HASTA && detras > TUMBADA_MINIMA {
                let tapa = a.en((x, y + lejos));
                assert!(tapa <= SE_LE_VE_DESDE + lejos / detras.tan() + 1e-2);
                lejos += CELDA / 2.0;
            }
        }
    }

    #[test]
    fn la_camara_no_ensena_donde_acaba_el_papel() {
        let hojas = Hojas::nuevas(crate::valle::cargar_mapa());
        let mapa = &hojas.mapas()[crate::hojas::REGRESO];
        let sigue = |x, y| {
            let p = a_mundo(mapa, hojas.px(crate::hojas::REGRESO, (x, y)));
            let (x, y) = a_px(mapa, dentro_de_la_hoja(mapa, p, 1.0));
            let o = mapa.origen();
            (x - o.0, y - o.1)
        };
        let cerca =
            |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).abs() < 0.1 && (a.1 - b.1).abs() < 0.1;
        // En medio sigue al narrador; en una esquina se queda dentro.
        assert!(cerca(sigue(900.0, 600.0), (900.0, 600.0)));
        assert!(cerca(sigue(20.0, 20.0), (DEL_BORDE.0, DEL_BORDE.1)));
        let (x, y) = sigue(2040.0, 1270.0);
        assert!(x < 2040.0 - 150.0 && y < 1270.0 - 50.0);
    }

    #[test]
    fn acercar_da_la_vuelta_a_las_tres_distancias() {
        let mut d = DISTANCIAS[0];
        for esperada in [DISTANCIAS[1], DISTANCIAS[2], DISTANCIAS[0]] {
            d = siguiente_distancia(d);
            assert_eq!(d, esperada);
        }
        // Desde donde la dejó la rueda se pasa a la que sigue a la más próxima.
        assert_eq!(siguiente_distancia(1.6), DISTANCIAS[2]);
    }
}
