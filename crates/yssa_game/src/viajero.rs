//! «El viajero no cambia» (regla de canon de Ana).
//!
//! Quien sube de círculo es el narrador y, para sí mismo, sigue igual: mismo
//! dibujo, mismo tamaño en pantalla. Lo que cambia es lo que percibe. Por eso
//! al mirar no se encoge con el mapa: pasa a un primer plano que pinta una
//! cámara propia, a escala fija, y lo que se transforma es lo que lo rodea.
//! Los árboles se vuelven personas (eso es `persona.rs`) y la gente del
//! Valle, que vive cada vez más deprisa que él, se vuelve otra cosa:
//! **fantasmas cerca, insectos lejos** (`yssa_core::percepcion`). Los
//! cercanos se ven en varias poses a la vez, cada una más aguada, hasta ser
//! una estela cálida; los lejanos, personas nerviosas, luego puntos de luz
//! con alas, luego una nube que tiembla. El día y la noche del Valle le
//! pasan por encima como un pulso de luz. Todo es efecto por código sobre
//! los sprites actuales, hasta que arte entregue los definitivos.

use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;
use yssa_core::percepcion::{self, Clase, Enjambre, Fantasma};

use crate::camara::{Altura, Transicion};
use crate::valle::{CamaraValle, DibujoNarrador, HojaPersonajes, Juego, Narrador, cuadro_de};

pub struct ViajeroPlugin;

/// La capa del primer plano: el narrador mientras mira, y lo que ve pasar.
const PRIMER_PLANO: usize = 1;
/// Dónde queda el narrador en pantalla al terminar de subir, en fracción de
/// la ventana desde el centro (x a la derecha, y hacia arriba). Abajo a la
/// izquierda, fuera de los paneles.
const SITIO: Vec2 = Vec2::new(-0.30, -0.20);
/// Quiénes cruzan ante el narrador mientras mira. Los que no tienen nombre
/// son extraños: siempre enjambre.
const GENTE: [&str; 10] = [
    "clara", "ari", "emil", "edda", "ilse", "joel", "mara", "bruno", "", "",
];
/// Poses de más y puntos de luz que lleva cada figura.
const POSES: usize = 4;
const PUNTOS: usize = 6;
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

/// Alguien del Valle visto por el narrador mientras mira: cruza ante él.
#[derive(Component)]
struct Figura {
    quien: &'static str,
    /// Desfase propio, de 0 a 1, y carril (fracción del alto, desde el centro).
    fase: f32,
    carril: f32,
    sentido: f32,
    cuadro: usize,
    /// Dónde va, en px desde el centro de la pantalla.
    x: f32,
}

/// Una pose de más del fantasma: cuántos pasos por detrás va.
#[derive(Component)]
struct Pose(usize);

/// Un punto de luz del enjambre.
#[derive(Component)]
struct Punto(usize);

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
    figuras: Query<(), With<Figura>>,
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

    // La gente se crea una vez, cuando ya está cargada la hoja de arte.
    let Some(hoja) = hoja else {
        return;
    };
    if !figuras.is_empty() {
        return;
    }
    for (i, quien) in GENTE.into_iter().enumerate() {
        let u = i as f32 / GENTE.len() as f32;
        // Los extraños toman prestado un dibujo: de todos modos no se les distingue.
        let cuadro = cuadro_de(quien).unwrap_or(76 + 16 * (i % 2));
        let dibujo = || {
            let mut s = Sprite::from_atlas_image(
                hoja.imagen.clone(),
                TextureAtlas {
                    layout: hoja.rejilla.clone(),
                    index: cuadro,
                },
            );
            s.color = Color::srgba(1.0, 1.0, 1.0, 0.0);
            s
        };
        commands
            .spawn((
                dibujo(),
                Transform::from_xyz(0.0, 0.0, 1.0 + u),
                RenderLayers::layer(PRIMER_PLANO),
                Figura {
                    quien,
                    fase: (u * 7.3).fract(),
                    carril: -0.42 + 0.62 * (u * 3.7).fract(),
                    sentido: if i % 2 == 0 { 1.0 } else { -1.0 },
                    cuadro,
                    x: (u * 5.1).fract() * 1200.0 - 600.0,
                },
            ))
            .with_children(|f| {
                for k in 0..POSES {
                    f.spawn((
                        dibujo(),
                        Transform::from_xyz(0.0, 0.0, -0.01 * (k + 1) as f32),
                        RenderLayers::layer(PRIMER_PLANO),
                        Pose(k),
                    ));
                }
                for k in 0..PUNTOS {
                    f.spawn((
                        Sprite::from_color(Color::srgba(1.0, 0.95, 0.72, 0.0), Vec2::splat(3.0)),
                        Transform::from_xyz(0.0, 0.0, 0.02),
                        RenderLayers::layer(PRIMER_PLANO),
                        Punto(k),
                    ));
                }
            });
    }
}

/// Un número fijo entre -1 y 1 para cada (figura, punto): reparte el enjambre.
fn azar(a: f32, b: f32) -> f32 {
    ((a * 12.9898 + b * 78.233).sin() * 43_758.547)
        .fract()
        .abs()
        * 2.0
        - 1.0
}

/// Quien se queda quieto un rato: en la estela plena solo él deja silueta.
fn se_queda_quieto(reloj: f32, fase: f32) -> bool {
    (reloj * 0.35 + fase * 9.0).sin() > 0.55
}

fn cruzar(
    time: Res<Time>,
    altura: Res<Altura>,
    t: Res<Transicion>,
    juego: Res<Juego>,
    ventana: Query<&Window>,
    camara: Query<
        &Transform,
        (
            With<CamaraPrimerPlano>,
            Without<Figura>,
            Without<Pose>,
            Without<Punto>,
        ),
    >,
    mut figuras: Query<
        (&mut Figura, &mut Transform, &mut Sprite, &Children),
        (Without<Pose>, Without<Punto>),
    >,
    mut poses: Query<(&Pose, &mut Transform, &mut Sprite), (Without<Figura>, Without<Punto>)>,
    mut puntos: Query<(&Punto, &mut Transform, &mut Sprite), (Without<Figura>, Without<Pose>)>,
) {
    let Ok(c) = camara.single() else {
        return;
    };
    let vista = ventana
        .single()
        .map(|v| Vec2::new(v.width(), v.height()))
        .unwrap_or(Vec2::new(1280.0, 800.0));
    let ahora = time.elapsed_secs();
    let rapidez = percepcion::rapidez(t.actual);
    let enjambre = Enjambre::en_posicion(t.actual);
    // Solo se ven mirando; aparecen con la subida.
    let presencia = altura.s.clamp(0.0, 1.0);
    let recorrido = vista.x + 240.0;
    for (mut figura, mut tr, mut sprite, hijos) in &mut figuras {
        let vinculo = juego
            .partida
            .mundo
            .vinculos
            .get(figura.quien)
            .copied()
            .unwrap_or(0);
        let cercano = percepcion::clase(figura.quien, vinculo) == Clase::Cercano;
        let fantasma = Fantasma::en_posicion(t.actual, vinculo);
        let quieto = cercano && fantasma.estela > 0.0 && se_queda_quieto(ahora, figura.fase);
        if !quieto {
            figura.x += time.delta_secs() * PASO * rapidez * figura.sentido;
            if figura.x.abs() > recorrido / 2.0 {
                figura.x = -figura.sentido * recorrido / 2.0;
            }
        }
        // Los lejanos tiemblan: no paran quietos ni un instante.
        let nervios = if cercano { 0.0 } else { enjambre.nervios };
        let tiembla = Vec2::new(
            (ahora * 31.0 + figura.fase * 50.0).sin(),
            (ahora * 27.0 + figura.fase * 80.0).cos(),
        ) * 2.5
            * nervios;
        tr.translation.x = c.translation.x + figura.x + tiembla.x;
        tr.translation.y = c.translation.y + figura.carril * vista.y + tiembla.y;

        let paso = (ahora * 3.0 * rapidez.min(6.0)) as usize % 2;
        let (alfa, tinte) = if cercano {
            // La estela es cálida: más cuanto más vínculo.
            let k = fantasma.estela * fantasma.calidez;
            (
                fantasma.silueta(quieto) * presencia,
                Color::srgb(1.0, 1.0 - 0.22 * k, 1.0 - 0.5 * k),
            )
        } else {
            (enjambre.persona * presencia, Color::WHITE)
        };
        sprite.color = tinte.with_alpha(alfa);
        sprite.flip_x = figura.sentido < 0.0;
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = figura.cuadro + if quieto { 0 } else { paso };
        }
        for hijo in hijos.iter() {
            if let Ok((pose, mut tp, mut sp)) = poses.get_mut(hijo) {
                let k = (pose.0 + 1) as f32;
                // Cada pose va un poco más atrás y más aguada que la anterior.
                let visible = if cercano && !quieto {
                    (fantasma.poses - pose.0 as f32).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                tp.translation.x =
                    -figura.sentido * k * 15.0 * fantasma.duracion * (1.0 + fantasma.estela);
                let aguada = 0.62_f32.powf(k) * (1.0 - fantasma.estela)
                    + fantasma.estela * 0.4 * fantasma.calidez / k;
                sp.color = tinte.with_alpha(presencia * visible * aguada);
                sp.flip_x = figura.sentido < 0.0;
                if let Some(atlas) = &mut sp.texture_atlas {
                    // Poses distintas: el paso y el gesto, alternados.
                    atlas.index = figura.cuadro + [1, 4, 0, 5][pose.0 % 4];
                }
            } else if let Ok((punto, mut tp, mut sp)) = puntos.get_mut(hijo) {
                let (a, b) = (figura.fase * 97.0 + punto.0 as f32, punto.0 as f32 * 3.7);
                let radio = 9.0 + 30.0 * enjambre.nube;
                let vuelo = Vec2::new(
                    (ahora * (5.0 + 3.0 * azar(a, 1.0)) + b).sin(),
                    (ahora * (6.0 + 3.0 * azar(a, 2.0)) + b).cos(),
                );
                let sitio = Vec2::new(azar(a, 3.0), azar(a, 4.0) + 0.9) * radio + vuelo * 4.0;
                tp.translation.x = sitio.x;
                tp.translation.y = sitio.y + 20.0;
                // Las alas: el punto se abre y se cierra. En la nube ya no hay alas.
                let ala = 0.5 + 0.5 * (ahora * 18.0 + b * 5.0).sin();
                let ancho = 3.0 + 6.0 * ala * (1.0 - enjambre.nube) + 9.0 * enjambre.nube;
                let alto = 3.0 + 6.0 * enjambre.nube;
                sp.custom_size = Some(Vec2::new(ancho, alto));
                let luz = if cercano {
                    0.0
                } else {
                    enjambre.puntos * 0.9 + enjambre.nube * 0.22
                };
                sp.color.set_alpha(luz * presencia);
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
    fn el_enjambre_se_reparte_y_no_se_sale_de_madre() {
        let valores: Vec<f32> = (0..200).map(|i| azar(i as f32 * 0.37, 3.0)).collect();
        assert!(valores.iter().all(|v| (-1.0..=1.0).contains(v)));
        assert!(valores.iter().any(|v| *v > 0.5) && valores.iter().any(|v| *v < -0.5));
    }

    #[test]
    fn la_casa_cruza_como_fantasma_y_los_extranos_como_enjambre() {
        assert!(GENTE.contains(&"clara") && GENTE.contains(&""));
        for quien in GENTE {
            let esperado = if percepcion::CASA.contains(&quien) {
                Clase::Cercano
            } else {
                Clase::Lejano
            };
            // Sin vínculo ganado, solo la casa es cercana.
            assert_eq!(percepcion::clase(quien, 0), esperado, "{quien}");
        }
    }

    #[test]
    fn el_pulso_de_luz_respira_despacio() {
        assert!(noche(0.0) < 1e-6 && (noche(0.5) - 1.0).abs() < 1e-6);
        // Ni al factor pleno pasa de un ciclo cada tres segundos.
        const { assert!(PULSO_MAXIMO <= 0.35) };
    }
}
