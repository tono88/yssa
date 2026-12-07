//! La cámara del narrador: se levanta de cenital a 3D círculo a círculo.
//!
//! El paso de ortográfica a perspectiva se hace como un «dolly zoom»: la cámara
//! se aleja mucho con un campo de visión casi nulo (que se ve igual que una
//! ortográfica) y se acerca abriendo el campo de visión, manteniendo siempre el
//! mismo encuadre. Así la transición es continua y no hay saltos de proyección.

use bevy::prelude::*;
use yssa_core::{Circulo, Parametros};

/// A dónde mira la cámara en el Valle: la meseta y los árboles del borde.
const OBJETIVO_VALLE: Vec3 = Vec3::new(0.0, 0.6, -2.2);
/// A dónde mira cuando ya son personas: las primeras filas, para leer las caras.
const OBJETIVO_PUBLICO: Vec3 = Vec3::new(0.0, 0.9, -0.7);
/// Campo de visión vertical en los extremos de la mezcla.
const FOV_MIN: f32 = 1.5_f32.to_radians();
const FOV_MAX: f32 = 50.0_f32.to_radians();
/// Hasta dónde se puede llegar con las flechas. El 3 es vista previa.
pub const POSICION_MAXIMA: f32 = 3.0;

pub struct CamaraPlugin;

impl Plugin for CamaraPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Transicion>()
            .add_systems(Startup, crear_camara)
            .add_systems(Update, (teclas, avanzar_transicion, colocar_camara).chain());
    }
}

/// Dónde está la cámara en la escala de círculos y hacia dónde va.
#[derive(Resource, Debug)]
pub struct Transicion {
    /// Posición continua: 0.0 = Valle, 1.0 = Relojes, 2.0 = Aplauso.
    pub actual: f32,
    pub objetivo: f32,
}

impl Default for Transicion {
    fn default() -> Self {
        Self {
            actual: 0.0,
            objetivo: 0.0,
        }
    }
}

impl Transicion {
    pub fn parametros(&self) -> Parametros {
        Parametros::en_posicion(self.actual)
    }

    /// El círculo más cercano a la posición actual.
    pub fn circulo(&self) -> Circulo {
        Circulo::desde_indice(self.actual.round() as usize).unwrap_or(Circulo::Valle)
    }
}

#[derive(Component)]
pub struct CamaraNarrador;

fn crear_camara(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Projection::from(PerspectiveProjection {
            fov: FOV_MIN,
            near: 0.5,
            far: 3000.0,
            ..default()
        }),
        Transform::default(),
        CamaraNarrador,
    ));
}

/// Saltos de círculo con el teclado. Solo en modo de pruebas (F1): en el
/// juego, la mirada sube hasta el círculo que la deducción ya abrió.
pub fn teclas(
    teclado: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    vista: Res<crate::valle::Vista>,
    depurar: Res<crate::valle::Depurar>,
    mut t: ResMut<Transicion>,
) {
    // En el mapa, las flechas son para caminar.
    if *vista != crate::valle::Vista::Acoplado || !depurar.0 {
        return;
    }
    let saltos = [
        (KeyCode::Digit0, 0.0),
        (KeyCode::Digit1, 1.0),
        (KeyCode::Digit2, 2.0),
        (KeyCode::Digit3, 3.0),
        (KeyCode::Numpad0, 0.0),
        (KeyCode::Numpad1, 1.0),
        (KeyCode::Numpad2, 2.0),
        (KeyCode::Numpad3, 3.0),
    ];
    for (tecla, destino) in saltos {
        if teclado.just_pressed(tecla) {
            t.objetivo = destino;
        }
    }
    let fino = 0.6 * time.delta_secs();
    if teclado.pressed(KeyCode::ArrowRight) {
        t.objetivo = (t.objetivo + fino).min(POSICION_MAXIMA);
    }
    if teclado.pressed(KeyCode::ArrowLeft) {
        t.objetivo = (t.objetivo - fino).max(0.0);
    }
}

fn avanzar_transicion(time: Res<Time>, mut t: ResMut<Transicion>) {
    // Acercamiento suave: rápido al principio y lento al llegar, como un
    // lavado de acuarela que se asienta.
    let k = 1.0 - (-1.6 * time.delta_secs()).exp();
    t.actual += (t.objetivo - t.actual) * k;
    if (t.objetivo - t.actual).abs() < 1e-4 {
        t.actual = t.objetivo;
    }
}

/// Punto de mira: se desliza de la meseta al público a medida que se revelan.
pub fn objetivo(p: &Parametros) -> Vec3 {
    OBJETIVO_VALLE.lerp(OBJETIVO_PUBLICO, 1.0 - p.abstraccion)
}

/// Pose de cámara (posición, hacia arriba y campo de visión) para unos parámetros.
pub fn pose(p: &Parametros) -> (Vec3, Vec3, f32) {
    let theta = p.inclinacion_grados.to_radians();
    // Mezcla en escala logarítmica para que la perspectiva aparezca de forma pareja.
    let fov = (FOV_MIN.ln() + (FOV_MAX.ln() - FOV_MIN.ln()) * p.perspectiva).exp();
    let distancia = p.encuadre_metros * 0.5 / (fov * 0.5).tan();
    // La cámara se levanta desde el lado de la mesa (-Z) y mira hacia el público
    // (+Z): es la mirada del Valle hacia sus árboles, y así se les ve la cara.
    let direccion = Vec3::new(0.0, theta.cos(), -theta.sin());
    let arriba = Vec3::new(0.0, theta.sin(), theta.cos());
    (objetivo(p) + direccion * distancia, arriba, fov)
}

pub fn colocar_camara(
    t: Res<Transicion>,
    mut camara: Query<(&mut Transform, &mut Projection), With<CamaraNarrador>>,
) {
    let Ok((mut transform, mut projection)) = camara.single_mut() else {
        return;
    };
    let p = t.parametros();
    let (posicion, arriba, fov) = pose(&p);
    *transform = Transform::from_translation(posicion).looking_at(objetivo(&p), arriba);
    if let Projection::Perspective(persp) = projection.as_mut() {
        persp.fov = fov;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn en_el_valle_la_camara_mira_hacia_abajo() {
        let p = Circulo::Valle.parametros();
        let (pos, arriba, _) = pose(&p);
        let mirada = (objetivo(&p) - pos).normalize();
        assert!(mirada.dot(Vec3::NEG_Y) > 0.999);
        // El público queda arriba en la pantalla y la mesa abajo.
        assert!(arriba.dot(Vec3::Z) > 0.999);
    }

    #[test]
    fn el_encuadre_es_el_que_pide_cada_circulo() {
        for c in Circulo::PROTOTIPO {
            let p = c.parametros();
            let (pos, _, fov) = pose(&p);
            let d = pos.distance(objetivo(&p));
            let alto = 2.0 * d * (fov * 0.5).tan();
            assert!((alto - p.encuadre_metros).abs() < 1e-2, "{c:?}: {alto}");
        }
    }

    #[test]
    fn la_camara_no_salta_entre_circulos() {
        // Recorre la escala en pasos pequeños: ni la dirección de la mirada ni
        // el campo de visión pueden cambiar de golpe, tampoco al cruzar un círculo.
        let pasos = 400;
        let mut anterior: Option<(Vec3, f32)> = None;
        for i in 0..=pasos {
            let p = Parametros::en_posicion(POSICION_MAXIMA * i as f32 / pasos as f32);
            let (pos, _, fov) = pose(&p);
            assert!(pos.is_finite() && fov.is_finite());
            let mirada = (objetivo(&p) - pos).normalize();
            if let Some((m0, f0)) = anterior {
                assert!(mirada.angle_between(m0).to_degrees() < 0.5, "paso {i}");
                assert!((fov / f0).ln().abs() < 0.05, "paso {i}");
            }
            anterior = Some((mirada, fov));
        }
    }

    #[test]
    fn la_camara_se_acerca_a_medida_que_sube_la_perspectiva() {
        let d: Vec<f32> = Circulo::PROTOTIPO
            .iter()
            .map(|c| {
                let p = c.parametros();
                pose(&p).0.distance(objetivo(&p))
            })
            .collect();
        assert!(d[0] > d[1] && d[1] > d[2], "{d:?}");
    }
}
