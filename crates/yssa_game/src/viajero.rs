//! «El viajero no cambia» (regla de canon de Ana).
//!
//! Quien sube de círculo es el narrador y, para sí mismo, sigue igual: mismo
//! dibujo, mismo tamaño en pantalla. Lo que cambia es lo que percibe. Por eso
//! al mirar no se encoge con el mapa: pasa a un primer plano que pinta una
//! cámara propia, a escala fija, y lo que se transforma es lo que lo rodea.
//! Los árboles se vuelven personas (eso es `persona.rs`) y la gente del
//! Valle, que vive cada vez más deprisa que él, se vuelve fantasma: figuras
//! que cruzan con estela y acaban en polvo de luz. El día y la noche del
//! Valle le pasan por encima como un pulso de luz.

use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;
use yssa_core::circulo::Fantasmas;

use crate::camara::{Altura, Transicion};
use crate::valle::{CamaraValle, DibujoNarrador, HojaPersonajes, Narrador};

pub struct ViajeroPlugin;

/// La capa del primer plano: el narrador mientras mira, y lo que ve pasar.
const PRIMER_PLANO: usize = 1;
/// Dónde queda el narrador en pantalla al terminar de subir, en fracción de
/// la ventana desde el centro (x a la derecha, y hacia arriba). Abajo a la
/// izquierda, fuera de los paneles.
const SITIO: Vec2 = Vec2::new(-0.30, -0.20);
/// Cuántos fantasmas cruzan y cuántas copias de estela lleva cada uno.
const FANTASMAS: usize = 7;
const ESTELA: usize = 5;
/// Paso normal de la gente del Valle, en px por segundo.
const PASO: f32 = 60.0;
/// El pulso de día y noche nunca va más deprisa que esto (ciclos por
/// segundo): es luz que respira, no un destello.
const PULSO_MAXIMO: f32 = 0.35;

impl Plugin for ViajeroPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, crear).add_systems(
            Update,
            (primer_plano, cruzar, pulso)
                .chain()
                .after(crate::valle::seguir_al_narrador),
        );
    }
}

#[derive(Component)]
struct CamaraPrimerPlano;

/// Alguien del Valle visto desde arriba en el tiempo: cruza y deja estela.
#[derive(Component)]
struct Fantasma {
    /// Desfase de salida, de 0 a 1, y carril (fracción del alto, desde el centro).
    fase: f32,
    carril: f32,
    sentido: f32,
    cuadro: usize,
}

/// Una copia de la estela: cuántos pasos por detrás va.
#[derive(Component)]
struct Estela(usize);

/// El velo que respira con el día y la noche del Valle.
#[derive(Component)]
struct Pulso;

fn crear(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        Camera {
            // Encima del mapa y de la sala; no borra lo que ya está pintado.
            order: 3,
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
}

/// El sitio del narrador en pantalla a esta altura de la mirada: parte de
/// donde estaba en el mapa y se desliza a su sitio de primer plano.
fn sitio_en_pantalla(desde: Vec2, vista: Vec2, s: f32) -> Vec2 {
    let k = s.clamp(0.0, 1.0);
    let k = k * k * (3.0 - 2.0 * k);
    desde.lerp(SITIO * vista, k)
}

fn primer_plano(
    mut commands: Commands,
    altura: Res<Altura>,
    ventana: Query<&Window>,
    hoja: Option<Res<HojaPersonajes>>,
    narrador: Query<&Transform, (With<Narrador>, Without<CamaraPrimerPlano>)>,
    camara_mapa: Query<&Transform, (With<CamaraValle>, Without<CamaraPrimerPlano>)>,
    dibujo: Query<(Entity, Has<RenderLayers>), With<DibujoNarrador>>,
    mut camara: Query<&mut Transform, With<CamaraPrimerPlano>>,
    fantasmas: Query<(), With<Fantasma>>,
    mut salida: Local<Vec2>,
) {
    let (Ok(n), Ok(mapa), Ok((dibujo, en_primer_plano)), Ok(mut c)) = (
        narrador.single(),
        camara_mapa.single(),
        dibujo.single(),
        camara.single_mut(),
    ) else {
        return;
    };
    let vista = ventana
        .single()
        .map(|v| Vec2::new(v.width(), v.height()))
        .unwrap_or(Vec2::new(1280.0, 800.0));
    let pies = n.translation.truncate();
    if altura.s <= 0.0 {
        // A ras de mapa el narrador es uno más del dibujo: camina bajo las copas.
        *salida = pies - mapa.translation.truncate();
        if en_primer_plano {
            commands.entity(dibujo).remove::<RenderLayers>();
        }
    } else if !en_primer_plano {
        commands
            .entity(dibujo)
            .insert(RenderLayers::layer(PRIMER_PLANO));
    }
    // La cámara del primer plano no cambia de escala nunca: se coloca para
    // que el narrador caiga en su sitio de la pantalla.
    let sitio = sitio_en_pantalla(*salida, vista, altura.s);
    c.translation.x = pies.x - sitio.x;
    c.translation.y = pies.y - sitio.y;

    // Los fantasmas se crean una vez, cuando ya está cargada la hoja de arte.
    let Some(hoja) = hoja else {
        return;
    };
    if fantasmas.is_empty() {
        for i in 0..FANTASMAS {
            let u = i as f32 / FANTASMAS as f32;
            // Cada personaje de la hoja ocupa ocho cuadros a partir del 36.
            let cuadro = 36 + 8 * (i % 8);
            let figura = |alfa: f32| {
                let mut s = Sprite::from_atlas_image(
                    hoja.imagen.clone(),
                    TextureAtlas {
                        layout: hoja.rejilla.clone(),
                        index: cuadro,
                    },
                );
                s.color = Color::srgba(1.0, 1.0, 1.0, alfa);
                s
            };
            commands
                .spawn((
                    figura(0.0),
                    Transform::from_xyz(0.0, 0.0, 1.0 + u),
                    RenderLayers::layer(PRIMER_PLANO),
                    Fantasma {
                        fase: (u * 7.3).fract(),
                        carril: -0.42 + 0.62 * (u * 3.7).fract(),
                        sentido: if i % 2 == 0 { 1.0 } else { -1.0 },
                        cuadro,
                    },
                ))
                .with_children(|f| {
                    for k in 0..ESTELA {
                        f.spawn((
                            figura(0.0),
                            Transform::from_xyz(0.0, 0.0, -0.01 * (k + 1) as f32),
                            RenderLayers::layer(PRIMER_PLANO),
                            Estela(k),
                        ));
                    }
                });
        }
    }
}

/// Dónde va un fantasma: cruza la pantalla de lado a lado y vuelve a salir.
fn avance(tiempo: f32, rapidez: f32, fase: f32, ancho: f32) -> f32 {
    let recorrido = ancho + 240.0;
    ((tiempo * PASO * rapidez / recorrido + fase).fract() - 0.5) * recorrido
}

fn cruzar(
    time: Res<Time>,
    altura: Res<Altura>,
    t: Res<Transicion>,
    ventana: Query<&Window>,
    camara: Query<&Transform, (With<CamaraPrimerPlano>, Without<Fantasma>, Without<Estela>)>,
    mut fantasmas: Query<(&Fantasma, &mut Transform, &mut Sprite, &Children), Without<Estela>>,
    mut estelas: Query<(&Estela, &mut Transform, &mut Sprite), Without<Fantasma>>,
    mut reloj: Local<f32>,
) {
    let Ok(c) = camara.single() else {
        return;
    };
    let vista = ventana
        .single()
        .map(|v| Vec2::new(v.width(), v.height()))
        .unwrap_or(Vec2::new(1280.0, 800.0));
    let f = Fantasmas::en_posicion(t.actual);
    // El reloj propio avanza según la rapidez: cambiar de círculo no hace
    // saltar a nadie de sitio.
    *reloj += time.delta_secs() * f.rapidez;
    // Solo se ven mirando; aparecen con la subida.
    let presencia = altura.s.clamp(0.0, 1.0);
    for (fantasma, mut tr, mut sprite, hijos) in &mut fantasmas {
        let x = avance(*reloj, 1.0, fantasma.fase, vista.x) * fantasma.sentido;
        tr.translation.x = c.translation.x + x;
        tr.translation.y = c.translation.y + fantasma.carril * vista.y;
        let titila = 1.0
            - f.titileo * (0.5 + 0.5 * (time.elapsed_secs() * 9.0 + fantasma.fase * 40.0).sin());
        let alfa = f.alfa * presencia * titila;
        sprite.color.set_alpha(alfa);
        sprite.flip_x = fantasma.sentido < 0.0;
        if let Some(atlas) = &mut sprite.texture_atlas {
            // El paso también se acelera.
            atlas.index = fantasma.cuadro + (*reloj * 3.0) as usize % 2;
        }
        for hijo in hijos.iter() {
            let Ok((estela, mut te, mut se)) = estelas.get_mut(hijo) else {
                continue;
            };
            let k = (estela.0 + 1) as f32;
            // La estela se alarga con la rapidez y se apaga hacia atrás.
            te.translation.x = -fantasma.sentido * k * 5.0 * f.rapidez.sqrt();
            let visible = (f.estela - estela.0 as f32).clamp(0.0, 1.0);
            se.color.set_alpha(alfa * visible * 0.6 / k);
            se.flip_x = fantasma.sentido < 0.0;
            if let Some(atlas) = &mut se.texture_atlas {
                atlas.index = fantasma.cuadro;
            }
        }
    }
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

    #[test]
    fn el_narrador_se_desliza_a_su_sitio_sin_saltos() {
        let (desde, vista) = (Vec2::new(120.0, -40.0), Vec2::new(1280.0, 800.0));
        assert_eq!(sitio_en_pantalla(desde, vista, 0.0), desde);
        assert_eq!(sitio_en_pantalla(desde, vista, 1.0), SITIO * vista);
        let mut anterior = desde;
        for i in 1..=100 {
            let p = sitio_en_pantalla(desde, vista, i as f32 / 100.0);
            assert!(p.distance(anterior) < 12.0, "salto en {i}");
            anterior = p;
        }
    }

    #[test]
    fn los_fantasmas_cruzan_la_pantalla_entera() {
        let ancho = 1280.0;
        let xs: Vec<f32> = (0..400)
            .map(|i| avance(i as f32 * 0.1, 4.0, 0.3, ancho))
            .collect();
        let (min, max) = xs
            .iter()
            .fold((f32::MAX, f32::MIN), |(a, b), x| (a.min(*x), b.max(*x)));
        assert!(min < -ancho / 2.0 && max > ancho / 2.0);
    }

    #[test]
    fn el_pulso_de_luz_respira_despacio() {
        assert!(noche(0.0) < 1e-6 && (noche(0.5) - 1.0).abs() < 1e-6);
        // Ni al factor pleno pasa de un ciclo cada tres segundos.
        const { assert!(PULSO_MAXIMO <= 0.35) };
    }
}
