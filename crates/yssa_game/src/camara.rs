//! La cámara del narrador: se levanta de cenital a 3D círculo a círculo.
//!
//! El paso de ortográfica a perspectiva se hace como un «dolly zoom»: la cámara
//! se aleja mucho con un campo de visión casi nulo (que se ve igual que una
//! ortográfica) y se acerca abriendo el campo de visión, manteniendo siempre el
//! mismo encuadre. Así la transición es continua y no hay saltos de proyección.

use bevy::prelude::*;
use yssa_core::{Circulo, Parametros};

/// Punto al que mira la cámara: el centro del público, un poco hacia la mesa.
const OBJETIVO: Vec3 = Vec3::new(0.0, 0.6, -0.2);
/// Alto del encuadre en metros a la altura del objetivo.
const ALTO_ENCUADRE: f32 = 15.0;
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

fn teclas(teclado: Res<ButtonInput<KeyCode>>, time: Res<Time>, mut t: ResMut<Transicion>) {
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

/// Pose de cámara (posición, hacia arriba y campo de visión) para unos parámetros.
pub fn pose(p: &Parametros) -> (Vec3, Vec3, f32) {
    let theta = p.inclinacion_grados.to_radians();
    // Mezcla en escala logarítmica para que la perspectiva aparezca de forma pareja.
    let fov = (FOV_MIN.ln() + (FOV_MAX.ln() - FOV_MIN.ln()) * p.perspectiva).exp();
    let distancia = ALTO_ENCUADRE * 0.5 / (fov * 0.5).tan();
    // La cámara se levanta desde el lado de la mesa (-Z) y mira hacia el público
    // (+Z): es la mirada del Valle hacia sus árboles, y así se les ve la cara.
    let direccion = Vec3::new(0.0, theta.cos(), -theta.sin());
    let arriba = Vec3::new(0.0, theta.sin(), theta.cos());
    (OBJETIVO + direccion * distancia, arriba, fov)
}

pub fn colocar_camara(
    t: Res<Transicion>,
    mut camara: Query<(&mut Transform, &mut Projection), With<CamaraNarrador>>,
) {
    let Ok((mut transform, mut projection)) = camara.single_mut() else {
        return;
    };
    let (posicion, arriba, fov) = pose(&t.parametros());
    *transform = Transform::from_translation(posicion).looking_at(OBJETIVO, arriba);
    if let Projection::Perspective(persp) = projection.as_mut() {
        persp.fov = fov;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn en_el_valle_la_camara_mira_hacia_abajo() {
        let (pos, arriba, _) = pose(&Circulo::Valle.parametros());
        let mirada = (OBJETIVO - pos).normalize();
        assert!(mirada.dot(Vec3::NEG_Y) > 0.999);
        // El público queda arriba en la pantalla y la mesa abajo.
        assert!(arriba.dot(Vec3::Z) > 0.999);
    }

    #[test]
    fn el_encuadre_se_mantiene_al_cambiar_de_circulo() {
        for c in Circulo::PROTOTIPO {
            let (pos, _, fov) = pose(&c.parametros());
            let d = pos.distance(OBJETIVO);
            let alto = 2.0 * d * (fov * 0.5).tan();
            assert!((alto - ALTO_ENCUADRE).abs() < 1e-2, "{c:?}: {alto}");
        }
    }

    #[test]
    fn la_camara_se_acerca_a_medida_que_sube_la_perspectiva() {
        let d: Vec<f32> = Circulo::PROTOTIPO
            .iter()
            .map(|c| pose(&c.parametros()).0.distance(OBJETIVO))
            .collect();
        assert!(d[0] > d[1] && d[1] > d[2], "{d:?}");
    }
}
