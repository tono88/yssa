//! Los animales, a la vista: pájaros que picotean en las plazas y se posan
//! en los tejados, liebres en el salón, lagartijas al sol, ranas donde
//! gotea, mariposas en las flores, polillas en las lumbres, escarabajos en
//! la franja, bandos que cruzan muy alto y el perro de tres patas de Joel.
//!
//! Dónde vive cada uno, a qué hora sale y qué lo espanta está en
//! `yssa_core::fauna`; aquí se les pone dibujo, sombra y un poco de sonido.
//! No dan ni piden nada: solo están. Los dibujos y las perchas salen de
//! `tools/arte/fauna.py`.
//!
//! Con «reducir movimiento» no revolotea ni cruza nadie: quedan los que
//! están en el suelo.

use bevy::prelude::*;
use bevy::sprite::Anchor;
use yssa_core::fauna::{
    Animal, Cielo, Entorno, Especie, Paso, Percha, Perro, Sitios, Travesia, poblar,
};
use yssa_core::mapa::Mapa;
use yssa_core::relieve::{Volumenes, alza_en};

use crate::camara::Altura;
use crate::clima::ClimaDelValle;
use crate::grieta::Perfil;
use crate::hojas::{Hojas, INTERIORES, MESETA, VALLE};
use crate::interfaz::Movimiento;
use crate::oficio::OficioDelValle;
use crate::relieve::{LuzDelDia, Mancha, Relieve, SeTine, z_de_pie};
use crate::sonido::{Efecto, QueSuene};
use crate::tercera::{DePie, Tumbado};
use crate::valle::{
    CamaraValle, DelMapa, Juego, MapaDelValle, Narrador, SeDesvanece, Vista, a_mundo, a_px,
};
use crate::vecindario::{Personaje, Ventana};

const HOJA: &str = "arte/valle/fauna/fauna.png";
const PERCHAS_RON: &str = include_str!("../../../assets/arte/valle/fauna/perchas.ron");
const CELDA: f32 = 96.0;
const COLUMNAS: usize = 8;
/// Lo que pisa cada dibujo dentro de su celda.
const PIE: Vec2 = Vec2::new(48.0, 84.0);

/// El orden de las celdas: el de `NOMBRES` en `tools/arte/fauna.py`.
const NOMBRES: [&str; 55] = [
    "pardo_posado",
    "pardo_mira",
    "pardo_pica",
    "pardo_vuela_a",
    "pardo_vuela_b",
    "pardo_vuela_c",
    "azul_posado",
    "azul_mira",
    "azul_pica",
    "azul_vuela_a",
    "azul_vuela_b",
    "azul_vuela_c",
    "ocre_posado",
    "ocre_mira",
    "ocre_pica",
    "ocre_vuela_a",
    "ocre_vuela_b",
    "ocre_vuela_c",
    "alto_a",
    "alto_b",
    "alto_c",
    "mariposa_ambar_a",
    "mariposa_ambar_b",
    "mariposa_ambar_c",
    "mariposa_lila_a",
    "mariposa_lila_b",
    "mariposa_lila_c",
    "mariposa_blanca_a",
    "mariposa_blanca_b",
    "mariposa_blanca_c",
    "escarabajo_a",
    "escarabajo_b",
    "lagartija_quieta",
    "lagartija_a",
    "lagartija_b",
    "liebre_sentada",
    "liebre_oreja",
    "liebre_come",
    "liebre_salta_a",
    "liebre_salta_b",
    "rana_quieta",
    "rana_croa",
    "rana_salta",
    "perro_sentado",
    "perro_cola",
    "perro_echado",
    "perro_echado_oreja",
    "perro_anda_a",
    "perro_anda_b",
    "perro_anda_c",
    "perro_anda_d",
    "perro_huele",
    "perro_ladra",
    "libelula_a",
    "libelula_b",
];

/// La primera mitad del nombre de sus dibujos, lo que mide frente a la hoja
/// y su sombra (ancho y alto, en px del mapa).
fn porte(especie: Especie) -> (&'static str, f32, Vec2) {
    match especie {
        Especie::Pajaro(0) => ("pardo_", 0.38, Vec2::new(12.0, 5.0)),
        Especie::Pajaro(1) => ("azul_", 0.38, Vec2::new(12.0, 5.0)),
        Especie::Pajaro(_) => ("ocre_", 0.38, Vec2::new(12.0, 5.0)),
        Especie::Liebre => ("liebre_", 0.46, Vec2::new(20.0, 8.0)),
        Especie::Lagartija => ("lagartija_", 0.36, Vec2::new(16.0, 6.0)),
        Especie::Rana => ("rana_", 0.34, Vec2::new(11.0, 5.0)),
        Especie::Mariposa(0) => ("mariposa_ambar_", 0.34, Vec2::new(7.0, 3.5)),
        Especie::Mariposa(_) => ("mariposa_lila_", 0.34, Vec2::new(7.0, 3.5)),
        Especie::Polilla => ("mariposa_blanca_", 0.24, Vec2::ZERO),
        Especie::Libelula => ("libelula_", 0.38, Vec2::new(8.0, 3.0)),
        Especie::Escarabajo => ("escarabajo_", 0.34, Vec2::new(9.0, 4.0)),
    }
}

const PORTE_DEL_PERRO: (f32, Vec2) = (0.52, Vec2::new(32.0, 11.0));

/// Los que cruzan alto: cuántos caben, lo que miden, por dónde pasan y
/// dónde cae su sombra.
const EN_LA_PUNTA: usize = 8;
const ESCALA_ALTO: f32 = 0.55;
const Z_ALTO: f32 = 2.68;
/// Con la cámara tumbada la altura es de verdad.
const Z_ALTO_TUMBADA: f32 = 120.0;
const Z_SOMBRA_ALTA: f32 = 0.45;
const SOMBRA_ALTA: Vec2 = Vec2::new(46.0, -88.0);
/// Volando por encima de esto se pasa por delante de los tejados.
const SOBRE_LOS_TEJADOS: f32 = 60.0;
const Z_VOLANDO: f32 = 2.45;
/// Lo que se ve la sombra de un animal en el suelo.
const FUERZA_DE_LA_SOMBRA: f32 = 0.42;
/// Lo que hay que moverse en un cuadro para contar que se anda, en px.
const SE_ANDA: f32 = 0.05;

/// Lo más que se aparta una percha del centro de su casa, en px.
const MEDIO_TEJADO: f32 = 160.0;

/// El recorte de un dibujo en la hoja.
fn celda(nombre: &str) -> Option<Rect> {
    let i = NOMBRES.iter().position(|n| *n == nombre)?;
    let esquina = Vec2::new((i % COLUMNAS) as f32, (i / COLUMNAS) as f32) * CELDA;
    Some(Rect::from_corners(esquina, esquina + CELDA))
}

/// El recorte de un dibujo que va en dos trozos: quién y qué hace.
fn celda_de(quien: &str, que: &str) -> Option<Rect> {
    let i = NOMBRES
        .iter()
        .position(|n| n.strip_prefix(quien) == Some(que))?;
    celda(NOMBRES[i])
}

fn pie() -> Anchor {
    Anchor(Vec2::new(PIE.x / CELDA - 0.5, 0.5 - PIE.y / CELDA))
}

/// Un animal del mapa y la hoja en la que vive.
#[derive(Component)]
struct Bicho {
    hoja: usize,
    animal: Animal,
}

#[derive(Component)]
struct DibujoDeFauna;

#[derive(Component)]
struct SombraDeFauna;

#[derive(Component, Default)]
struct PerroDeJoel(Perro);

/// Uno de los que cruzan alto, o su sombra.
#[derive(Component)]
struct Alto {
    puesto: usize,
    sombra: bool,
}

/// Lo que comparten todos.
#[derive(Resource, Default)]
struct Fauna {
    perchas: Vec<Percha>,
    travesia: Travesia,
    /// Dónde estaba el narrador y cuánto lleva parado.
    antes: Option<(f32, f32)>,
    parado: f32,
    /// Hasta el próximo trino.
    trino: f32,
    veces: u32,
}

/// Los puntos del Valle donde se posa un pájaro.
fn perchas(volumenes: &Volumenes) -> Vec<Percha> {
    let de_pieza: Vec<Vec<(f32, f32)>> =
        ron::from_str(PERCHAS_RON).expect("assets/arte/valle/fauna/perchas.ron debe cargar");
    let mut todas = Vec::new();
    for p in &volumenes.puestos {
        for (dx, sube) in de_pieza.get(p.pieza).into_iter().flatten() {
            // Se pinta por delante de su casa, así que pisa algo más al sur.
            let suelo = p.orden + 1.0;
            todas.push(Percha {
                pie: (p.sitio.0 + dx, suelo),
                alto: suelo - (p.sitio.1 - sube),
            });
        }
    }
    todas
}

/// Las lumbres de las casas habitadas, donde las pinta `relieve.rs`.
fn lumbres(volumenes: &Volumenes) -> Vec<Percha> {
    volumenes
        .puestos
        .iter()
        .filter(|p| p.humo.is_some())
        .map(|p| {
            let pieza = &volumenes.piezas[p.pieza];
            let baja = (pieza.rect.3 as f32 - pieza.ancla.1) * pieza.escala * 0.5;
            let suelo = p.orden + 2.0;
            Percha {
                pie: (p.sitio.0, suelo),
                // El dibujo de lo que revolotea va ya algo levantado.
                alto: suelo - (p.sitio.1 + baja),
            }
        })
        .collect()
}

/// Lo que hay en una hoja que a un animal le importa.
fn sitios_de(hoja: usize, mapa: &Mapa, volumenes: &Volumenes, oficio: &OficioDelValle) -> Sitios {
    let mut sitios = Sitios::default();
    for p in crate::vegetacion::sembrar(mapa, &oficio.0) {
        if p.dibujo.starts_with("flor_") {
            sitios.flores.push(p.sitio);
        } else if p.dibujo == "juncos" {
            sitios.agua.push(p.sitio);
        }
    }
    if hoja == VALLE {
        sitios.perchas = perchas(volumenes);
        sitios.lumbres = lumbres(volumenes);
        let terreno = |z: &&yssa_core::mapa::Zona| z.id == "terreno";
        if let Some(yssa_core::mapa::Forma::Rect { x0, y0, x1, y1 }) =
            mapa.datos.zonas.iter().find(terreno).map(|z| z.forma)
        {
            sitios.franjas.push((x0, y0, x1, y1));
        }
    }
    sitios
}

/// La fauna de una hoja.
fn fauna_de(
    hoja: usize,
    mapa: &Mapa,
    volumenes: &Volumenes,
    oficio: &OficioDelValle,
) -> Vec<Animal> {
    let sitios = sitios_de(hoja, mapa, volumenes, oficio);
    let todos = poblar(mapa, &sitios, |p| hoja == VALLE && volumenes.tapado(p));
    todos
        .into_iter()
        // En la meseta no hay más que piedra lisa y viento: solo pájaros.
        .filter(|a| hoja != MESETA || matches!(a.especie, Especie::Pajaro(_)))
        .collect()
}

fn soltar(
    mut commands: Commands,
    assets: Res<AssetServer>,
    hojas: Res<Hojas>,
    relieve: Res<Relieve>,
    oficio: Res<OficioDelValle>,
    mancha: Res<Mancha>,
) {
    let imagen: Handle<Image> = assets.load(HOJA);
    let dibujo = |nombre: &str| Sprite {
        image: imagen.clone(),
        rect: celda(nombre),
        color: Color::WHITE.with_alpha(0.0),
        ..default()
    };
    let sombra = |medida: Vec2| {
        (
            Sprite {
                image: mancha.0.clone(),
                color: Color::srgba(0.23, 0.17, 0.33, 0.0),
                custom_size: Some(medida),
                ..default()
            },
            Transform::from_xyz(0.0, 0.0, -0.4),
            SombraDeFauna,
            SeDesvanece(0.0),
            Tumbado,
        )
    };
    for (hoja, mapa) in hojas.mapas().iter().enumerate().take(INTERIORES) {
        for animal in fauna_de(hoja, mapa, &relieve.0, &oficio) {
            let especie = animal.especie;
            let (nombre, escala, medida) = porte(especie);
            let mut quien = commands.spawn((
                Transform::from_translation(a_mundo(mapa, animal.pos).extend(z_de_pie(0.0))),
                Visibility::Hidden,
                Bicho { hoja, animal },
                DePie,
                DelMapa,
            ));
            quien.with_children(|n| {
                if medida != Vec2::ZERO {
                    n.spawn(sombra(medida));
                }
                let mut cuerpo = n.spawn((
                    Sprite {
                        rect: NOMBRES
                            .iter()
                            .find(|n| n.starts_with(nombre))
                            .and_then(|n| celda(n)),
                        ..dibujo("")
                    },
                    pie(),
                    Transform::from_scale(Vec3::splat(escala)),
                    DibujoDeFauna,
                    SeDesvanece(0.0),
                ));
                // Las polillas dan vueltas a la lumbre: las alumbra ella.
                if especie != Especie::Polilla {
                    cuerpo.insert(SeTine);
                }
            });
        }
    }
    commands
        .spawn((
            Transform::from_xyz(0.0, 0.0, 2.0),
            Visibility::Hidden,
            PerroDeJoel::default(),
            DePie,
            DelMapa,
        ))
        .with_children(|n| {
            n.spawn(sombra(PORTE_DEL_PERRO.1));
            n.spawn((
                dibujo("perro_sentado"),
                pie(),
                Transform::from_scale(Vec3::splat(PORTE_DEL_PERRO.0)),
                DibujoDeFauna,
                SeDesvanece(0.0),
                SeTine,
            ));
        });
    for puesto in 0..EN_LA_PUNTA {
        for es_sombra in [false, true] {
            let mut uno = commands.spawn((
                dibujo("alto_a"),
                // Vistos desde arriba: giran sobre su propio centro.
                Anchor(Vec2::new(0.0, 0.5 - (PIE.y - 30.0) / CELDA)),
                Transform::from_scale(Vec3::splat(ESCALA_ALTO)),
                Visibility::Hidden,
                Alto {
                    puesto,
                    sombra: es_sombra,
                },
                SeDesvanece(0.0),
                DelMapa,
            ));
            if !es_sombra {
                uno.insert(SeTine);
            }
        }
    }
    commands.insert_resource(Fauna {
        perchas: perchas(&relieve.0),
        trino: 4.0,
        ..default()
    });
}

/// Lo que se ve del mapa, si se ve: en px, x0, y0, x1, y1.
#[derive(Resource, Default)]
struct LoQueSeVe {
    ventana: Option<(f32, f32, f32, f32)>,
    tumbada: bool,
}

fn mirar(
    mapa: Res<MapaDelValle>,
    (vista, altura, perfil, hojas): (Res<Vista>, Res<Altura>, Res<Perfil>, Res<Hojas>),
    juego: Res<Juego>,
    ventana: Query<&Window>,
    camara: Query<(&Transform, &Projection), With<CamaraValle>>,
    mut ve: ResMut<LoQueSeVe>,
) {
    ve.ventana = None;
    let Ok((c, proyeccion)) = camara.single() else {
        return;
    };
    ve.tumbada = matches!(proyeccion, Projection::Perspective(_));
    // Al subir la mirada, los animales se quedan abajo y se desvanecen.
    let a_ras = *vista == Vista::Valle && altura.s < 0.25;
    // Con la cápsula cerrada no se ve ni se oye a nadie de fuera.
    let encerrado = perfil.en_capsula || hojas.capsula_a_la_vista(&juego.partida);
    if !a_ras || perfil.activo || perfil.en_camara || encerrado || hojas.mira_afuera() {
        return;
    }
    let medida = ventana
        .single()
        .map(|v| Vec2::new(v.width(), v.height()))
        .unwrap_or(Vec2::new(1280.0, 800.0));
    let r = Ventana::de_la_camara(c, proyeccion, medida, &mapa.0).0;
    ve.ventana = Some((r.min.x, r.min.y, r.max.x, r.max.y));
}

/// Hace vivir a los que están cerca y olvida a los demás.
fn vivir(
    time: Res<Time>,
    ve: Res<LoQueSeVe>,
    mapa: Res<MapaDelValle>,
    hojas: Res<Hojas>,
    juego: Res<Juego>,
    clima: Res<ClimaDelValle>,
    movimiento: Res<Movimiento>,
    relieve: Res<Relieve>,
    mut fauna: ResMut<Fauna>,
    mut suena: ResMut<QueSuene>,
    narrador: Query<&Transform, With<Narrador>>,
    gente: Query<&Personaje>,
    mut perros: Query<&mut PerroDeJoel>,
    mut bichos: Query<&mut Bicho>,
) {
    let dt = time.delta_secs().min(0.1);
    let fauna = &mut *fauna;
    let Ok(n) = narrador.single() else {
        return;
    };
    let aqui = a_px(&mapa.0, n.translation.truncate());
    let anda = fauna
        .antes
        .is_some_and(|a| (a.0 - aqui.0).hypot(a.1 - aqui.1) > SE_ANDA);
    fauna.antes = Some(aqui);
    fauna.parado = if anda { 0.0 } else { fauna.parado + dt };
    let en_marcha = |p: &Personaje| {
        p.donde_pisa().map(|donde| Paso {
            donde,
            anda: p.cuerpo.anda,
        })
    };
    let mut otros: Vec<Paso> = gente.iter().filter_map(en_marcha).collect();

    // El perro va con Joel, aunque Joel esté dentro de una casa: lo espera.
    let joel = gente
        .iter()
        .find(|p| p.quien == "joel")
        .map(|p| p.cuerpo.pos)
        .filter(|p| *p != (0.0, 0.0) && mapa.0.contiene(p.0, p.1));
    if let Ok(mut perro) = perros.single_mut() {
        match joel {
            Some(joel) => {
                let se_ve = |p: (f32, f32)| {
                    ve.ventana.is_some_and(|(x0, y0, x1, y1)| {
                        p.0 > x0 - 40.0 && p.0 < x1 + 40.0 && p.1 > y0 - 20.0 && p.1 < y1 + 50.0
                    })
                };
                perro.0.vivir(&mapa.0, joel, aqui, se_ve, dt);
                otros.push(Paso {
                    donde: perro.0.pos,
                    anda: perro.0.anda,
                });
            }
            None => perro.0.esta = false,
        }
    }

    let (h, m) = juego.partida.instante_visible().hora;
    let cielo = Cielo {
        hora: h as f32 + m as f32 / 60.0,
        tiempo: clima.tiempo(),
    };
    let Some(ventana) = ve.ventana else {
        for mut b in &mut bichos {
            if b.animal.presencia > 0.0 {
                b.animal.olvidar();
            }
        }
        return;
    };
    let hoja = hojas.actual();
    let en_el_valle = hoja == VALLE;
    let e = Entorno {
        mapa: &mapa.0,
        ventana,
        cielo,
        narrador: Paso { donde: aqui, anda },
        parado: fauna.parado,
        otros: &otros,
        perchas: if en_el_valle { &fauna.perchas } else { &[] },
        dt,
    };
    // Los tejados que se aclaran porque esconden al narrador: ahí no se queda
    // nadie posado en el aire.
    let aclarados: Vec<(f32, f32)> = relieve
        .0
        .puestos
        .iter()
        .filter(|p| en_el_valle && p.tapa && relieve.0.esconde(p, aqui))
        .map(|p| (p.sitio.0, p.orden + 1.0))
        .collect();
    let mut avisos: Vec<(u32, (f32, f32))> = Vec::new();
    let (mut canta, mut croa) = (false, false);
    let dentro =
        |p: (f32, f32)| p.0 > ventana.0 && p.0 < ventana.2 && p.1 > ventana.1 && p.1 < ventana.3;
    for mut b in &mut bichos {
        let revolotea = matches!(
            b.animal.especie,
            Especie::Mariposa(_) | Especie::Polilla | Especie::Libelula
        );
        // Mientras el papel se lava, cada cual vuelve a lo suyo.
        if b.hoja != hoja
            || hojas.cambiando()
            || !b.animal.a_mano(ventana)
            || (revolotea && movimiento.reducido)
        {
            if b.animal.presencia > 0.0 {
                b.animal.olvidar();
            }
            continue;
        }
        let animal = &mut b.animal;
        if animal.alto > 1.0
            && aclarados.iter().any(|(x, y)| {
                (animal.pos.1 - y).abs() < 0.5 && (animal.pos.0 - x).abs() < MEDIO_TEJADO
            })
        {
            animal.oir(animal.pos);
        }
        if animal.vivir(&e) && matches!(animal.especie, Especie::Pajaro(_)) {
            avisos.push((animal.bando, animal.pos));
        }
        if animal.presencia > 0.9 && dentro(animal.pos) {
            canta |= matches!(animal.especie, Especie::Pajaro(_)) && animal.posado();
            croa |= animal.croa();
        }
    }
    if !avisos.is_empty() {
        suena.0.push(Efecto::Aleteo);
        for mut b in &mut bichos {
            let suyo = b.animal.bando;
            for (_, donde) in avisos.iter().filter(|(bando, _)| *bando == suyo) {
                b.animal.oir(*donde);
            }
        }
    }
    fauna.trino -= dt;
    if fauna.trino <= 0.0 {
        fauna.veces += 1;
        // Entre siete y dieciocho segundos: de fondo, nunca encima.
        fauna.trino = 7.0 + (fauna.veces as f32 * 0.618).fract() * 11.0;
        if croa {
            suena.0.push(Efecto::Croar);
        } else if canta {
            suena.0.push(Efecto::Trino);
        }
    }

    // Los que cruzan alto. Con lluvia de condensación no cruza nadie.
    let sale = Especie::Pajaro(0).sale(cielo, 0.5)
        && !cielo.tiempo.gotea()
        && hoja != INTERIORES
        && !movimiento.reducido;
    fauna.travesia.vivir(ventana, sale, dt);
}

/// Pone cada dibujo donde está su dueño.
fn dibujar(
    ve: Res<LoQueSeVe>,
    mapa: Res<MapaDelValle>,
    hojas: Res<Hojas>,
    luz: Res<LuzDelDia>,
    mut bichos: Query<(&Bicho, &mut Transform, &mut Visibility, &Children)>,
    mut perros: Query<(&PerroDeJoel, &mut Transform, &mut Visibility, &Children), Without<Bicho>>,
    mut cuerpos: Query<
        (&mut Sprite, &mut Transform, &mut SeDesvanece),
        (With<DibujoDeFauna>, Without<Bicho>, Without<PerroDeJoel>),
    >,
    mut sombras: Query<
        (&mut Transform, &mut SeDesvanece),
        (
            With<SombraDeFauna>,
            Without<DibujoDeFauna>,
            Without<Bicho>,
            Without<PerroDeJoel>,
        ),
    >,
    narrador: Query<
        &Transform,
        (
            With<Narrador>,
            Without<Bicho>,
            Without<PerroDeJoel>,
            Without<DibujoDeFauna>,
            Without<SombraDeFauna>,
        ),
    >,
) {
    let (corrida, estirada, se_ve) = luz.sombra_de_pie();
    let mut pintar = |hijos: &Children, p: Puesto| {
        for hijo in hijos.iter() {
            if let Ok((mut t, mut ver)) = sombras.get_mut(hijo) {
                // Cuanto más alto, más lejos cae la sombra y menos se ve.
                let sube = (p.alto / 90.0).clamp(0.0, 1.0);
                t.translation.x = corrida * (0.25 + p.alto * 0.05);
                t.translation.y = p.alza - 0.5;
                t.scale = Vec3::new(
                    estirada.min(1.3) * (1.0 - 0.3 * sube),
                    1.0 - 0.3 * sube,
                    1.0,
                );
                let posado_en_alto = p.en_percha;
                ver.0 = if posado_en_alto {
                    0.0
                } else {
                    FUERZA_DE_LA_SOMBRA * p.presencia * se_ve * (1.0 - 0.75 * sube)
                };
            } else if let Ok((mut sprite, mut t, mut ver)) = cuerpos.get_mut(hijo) {
                if p.recorte.is_some() && sprite.rect != p.recorte {
                    sprite.rect = p.recorte;
                }
                if sprite.flip_x == p.derecha {
                    sprite.flip_x = !p.derecha;
                }
                t.translation.y = p.alto + p.alza;
                ver.0 = p.presencia;
            }
        }
    };
    for (b, mut tr, mut visible, hijos) in &mut bichos {
        let a = &b.animal;
        let hay = ve.ventana.is_some() && b.hoja == hojas.actual() && a.presencia > 0.0;
        visible.set_if_neq(ver(hay));
        if !hay {
            continue;
        }
        let alto = a.alto + a.brinco();
        let delante = if !ve.tumbada && a.huye() && alto > SOBRE_LOS_TEJADOS {
            Z_VOLANDO
        } else {
            z_de_pie(a.pos.1)
        };
        tr.translation = a_mundo(&mapa.0, a.pos).extend(delante);
        pintar(
            hijos,
            Puesto {
                recorte: celda_de(porte(a.especie).0, a.cuadro()),
                derecha: a.derecha,
                alto: alto - levantado_en_la_hoja(a.especie),
                alza: alza_del_suelo(b.hoja, a.pos),
                presencia: a.presencia,
                en_percha: a.alto > 1.0 && a.posado() && matches!(a.especie, Especie::Pajaro(_)),
            },
        );
    }
    let Ok((perro, mut tr, mut visible, hijos)) = perros.single_mut() else {
        return;
    };
    let p = &perro.0;
    let hay = ve.ventana.is_some() && p.esta && !hojas.cambiando();
    visible.set_if_neq(ver(hay));
    if hay {
        let cerca = narrador.single().is_ok_and(|n| {
            let aqui = a_px(&mapa.0, n.translation.truncate());
            (aqui.0 - p.pos.0).hypot(aqui.1 - p.pos.1) < 70.0
        });
        tr.translation = a_mundo(&mapa.0, p.pos).extend(z_de_pie(p.pos.1));
        pintar(
            hijos,
            Puesto {
                recorte: celda_de("perro_", p.cuadro(cerca)),
                derecha: p.derecha,
                alto: 0.0,
                alza: alza_del_suelo(hojas.actual(), p.pos),
                presencia: 1.0,
                en_percha: false,
            },
        );
    }
}

/// Cómo se pinta uno ahora.
struct Puesto {
    recorte: Option<Rect>,
    derecha: bool,
    alto: f32,
    alza: f32,
    presencia: f32,
    en_percha: bool,
}

fn ver(si: bool) -> Visibility {
    if si {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}

/// Lo que revolotea se dibuja en la hoja algo por encima de su pie.
fn levantado_en_la_hoja(especie: Especie) -> f32 {
    match especie {
        Especie::Mariposa(_) | Especie::Polilla | Especie::Libelula => 26.0 * porte(especie).1,
        _ => 0.0,
    }
}

/// La piedra del mirador levanta a quien la pisa, también a un pájaro.
fn alza_del_suelo(hoja: usize, p: (f32, f32)) -> f32 {
    if hoja == VALLE { alza_en(p) } else { 0.0 }
}

fn dibujar_a_los_altos(
    time: Res<Time>,
    ve: Res<LoQueSeVe>,
    mapa: Res<MapaDelValle>,
    luz: Res<LuzDelDia>,
    fauna: Res<Fauna>,
    mut altos: Query<(
        &Alto,
        &mut Sprite,
        &mut Transform,
        &mut Visibility,
        &mut SeDesvanece,
    )>,
) {
    let t = time.elapsed_secs();
    for (uno, mut sprite, mut tr, mut visible, mut se_ve) in &mut altos {
        let puesto = ve
            .ventana
            .and_then(|_| fauna.travesia.puesto(uno.puesto, t));
        visible.set_if_neq(ver(puesto.is_some()));
        let Some((p, rumbo)) = puesto else {
            continue;
        };
        let centro = a_mundo(&mapa.0, p);
        let (z, corre) = match (uno.sombra, ve.tumbada) {
            (false, false) => (Z_ALTO, Vec2::ZERO),
            (false, true) => (Z_ALTO_TUMBADA, Vec2::ZERO),
            (true, false) => (Z_SOMBRA_ALTA, SOMBRA_ALTA),
            (true, true) => (Z_SOMBRA_ALTA, Vec2::new(SOMBRA_ALTA.x, 0.0)),
        };
        tr.translation = (centro + corre).extend(z);
        // En el mapa la y crece hacia abajo; en la pantalla, hacia arriba.
        tr.rotation = Quat::from_rotation_z(-rumbo);
        // Baten un rato y planean otro, cada uno por su cuenta.
        let fase = t * 0.9 + uno.puesto as f32 * 1.7;
        let nombre = if fase.sin() > 0.1 {
            "alto_a"
        } else {
            ["alto_a", "alto_b", "alto_c", "alto_b"][(t * 9.0 + uno.puesto as f32) as usize % 4]
        };
        let recorte = celda(nombre);
        if sprite.rect != recorte {
            sprite.rect = recorte;
        }
        if uno.sombra {
            let alfa = sprite.color.alpha();
            sprite.color = Color::srgba(0.16, 0.12, 0.24, alfa);
            se_ve.0 = 0.17 * luz.sol.fuerza;
        } else {
            se_ve.0 = 0.95;
        }
    }
}

pub struct FaunaPlugin;

impl Plugin for FaunaPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LoQueSeVe>()
            // Las hojas y las casas ya están puestas.
            .add_systems(PostStartup, soltar)
            .add_systems(
                Update,
                (mirar, vivir, dibujar, dibujar_a_los_altos)
                    .chain()
                    .after(crate::valle::seguir_al_narrador)
                    .before(crate::valle::desvanecer_al_subir),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valle() -> (Mapa, Volumenes, OficioDelValle) {
        (
            crate::valle::cargar_mapa(),
            Relieve::default().0,
            OficioDelValle::default(),
        )
    }

    #[test]
    fn la_hoja_tiene_una_celda_para_cada_dibujo() {
        let hoja = format!("{}/../../assets/{HOJA}", env!("CARGO_MANIFEST_DIR"));
        let bytes = std::fs::read(hoja).expect("la hoja de fauna");
        let lee = |i: usize| u32::from_be_bytes(bytes[i..i + 4].try_into().unwrap());
        assert_eq!(lee(16), CELDA as u32 * COLUMNAS as u32);
        assert_eq!(
            lee(20),
            CELDA as u32 * NOMBRES.len().div_ceil(COLUMNAS) as u32
        );
    }

    #[test]
    fn todo_lo_que_hacen_tiene_dibujo() {
        let (mapa, volumenes, oficio) = valle();
        let perchas = perchas(&volumenes);
        let mut todos = fauna_de(VALLE, &mapa, &volumenes, &oficio);
        assert!((250..900).contains(&todos.len()), "{}", todos.len());
        // Un paseo por el camino, a dos horas y con dos tiempos.
        for (hora, tiempo) in [
            (11.0, yssa_core::clima::Tiempo::Templado),
            (21.5, yssa_core::clima::Tiempo::Gotea),
        ] {
            for i in 0..1500 {
                let quien = (
                    600.0 + i as f32 * 1.3,
                    1290.0 + (i as f32 * 0.02).sin() * 120.0,
                );
                let e = Entorno {
                    mapa: &mapa,
                    ventana: (
                        quien.0 - 290.0,
                        quien.1 - 160.0,
                        quien.0 + 290.0,
                        quien.1 + 160.0,
                    ),
                    cielo: Cielo { hora, tiempo },
                    narrador: Paso {
                        donde: quien,
                        anda: i % 400 < 300,
                    },
                    parado: (i % 400) as f32 / 30.0,
                    otros: &[],
                    perchas: &perchas,
                    dt: 1.0 / 30.0,
                };
                for a in &mut todos {
                    if a.a_mano(e.ventana) {
                        a.vivir(&e);
                    }
                    let (nombre, ..) = porte(a.especie);
                    let que = a.cuadro();
                    assert!(celda_de(nombre, que).is_some(), "falta {nombre}{que}");
                }
            }
        }
        let mut perro = Perro::default();
        for i in 0..2000 {
            let joel = (640.0 + (i / 700) as f32 * 120.0, 1250.0);
            perro.vivir(&mapa, joel, joel, |_| true, 1.0 / 30.0);
            for cerca in [false, true] {
                assert!(celda_de("perro_", perro.cuadro(cerca)).is_some());
            }
        }
    }

    #[test]
    fn cada_tejado_tiene_su_percha() {
        let (_, volumenes, _) = valle();
        let de_pieza: Vec<Vec<(f32, f32)>> = ron::from_str(PERCHAS_RON).unwrap();
        // Si arte cambia las casas, hay que volver a pasar fauna.py.
        assert_eq!(de_pieza.len(), volumenes.piezas.len());
        for (pieza, puntos) in volumenes.piezas.iter().zip(&de_pieza) {
            for (dx, sube) in puntos {
                let x = dx / pieza.escala + pieza.ancla.0;
                let y = pieza.ancla.1 - sube / pieza.escala;
                assert!(x > 0.0 && x < pieza.rect.2 as f32, "{x}");
                assert!(y > -2.0 && y < pieza.rect.3 as f32 * 0.4, "{y}");
            }
        }
        assert!(perchas(&volumenes).len() > 150);
    }

    #[test]
    fn hay_vida_en_todas_las_hojas_menos_bajo_techo() {
        let (mapa, volumenes, oficio) = valle();
        let hojas = Hojas::nuevas(mapa);
        for (i, m) in hojas.mapas().iter().enumerate().take(INTERIORES) {
            let hay = fauna_de(i, m, &volumenes, &oficio);
            assert!(hay.len() >= 6, "la hoja {i} tiene {}", hay.len());
            for a in &hay {
                let (x, y) = a.casa();
                assert!(m.contiene(x, y), "{:?} fuera de la hoja {i}", a.especie);
            }
        }
    }
}
