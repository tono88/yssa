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
            .init_resource::<Altura>()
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

/// Lo que tarda la mirada en levantarse del mapa hasta ver la mesa entera.
pub const SEGUNDOS_DE_SUBIDA: f32 = 3.2;

/// La altura de la mirada sobre el mapa del Valle: 0 es caminar por él y 1 es
/// verlo entero, diminuto, sobre la mesa. Es el mismo mundo y la misma cámara:
/// al subir no hay corte, solo cambia la escala; al llegar arriba la cámara
/// empieza a inclinarse hacia el círculo abierto.
#[derive(Resource, Debug)]
pub struct Altura {
    pub s: f32,
    pub subiendo: bool,
    /// Círculo al que se inclina la cámara cuando termina de subir.
    pub meta: f32,
    /// Punto de la mesa que queda bajo la cámara del mapa, en metros de la sala.
    pub ancla: Vec3,
    /// Alto, en metros de la sala, de lo que enseña la cámara del mapa.
    pub encuadre_mapa: f32,
}

impl Default for Altura {
    fn default() -> Self {
        Self {
            s: 0.0,
            subiendo: false,
            meta: 0.0,
            ancla: crate::auditorio::MESA_CENTRO,
            encuadre_mapa: 0.16,
        }
    }
}

/// Punto de mira y alto del encuadre a esta altura. El encuadre crece de forma
/// exponencial (cada instante se aleja la misma proporción) y el punto de mira
/// se desliza al ritmo del encuadre, para que el mapa se encoja hacia su sitio
/// en la mesa sin bailar por la pantalla.
pub fn encuadre(altura: &Altura, p: &Parametros) -> (Vec3, f32) {
    let k = altura.s.clamp(0.0, 1.0);
    let k = k * k * (3.0 - 2.0 * k);
    let (e0, e1) = (altura.encuadre_mapa, p.encuadre_metros);
    let e = (e0.ln() + (e1.ln() - e0.ln()) * k).exp();
    let avance = if (e1 - e0).abs() < 1e-6 {
        k
    } else {
        (e - e0) / (e1 - e0)
    };
    (altura.ancla.lerp(objetivo(p), avance), e)
}

/// Sube o baja la mirada. Al terminar de subir, inclina la cámara hacia el
/// círculo abierto; al bajar, primero la endereza y luego desciende al mapa.
pub fn mover_altura(
    time: Res<Time>,
    mut altura: ResMut<Altura>,
    mut t: ResMut<Transicion>,
    mut vista: ResMut<crate::valle::Vista>,
) {
    if *vista != crate::valle::Vista::Acoplado {
        altura.s = 0.0;
        return;
    }
    // A tiempo real, como el reloj del Valle: con render lento la subida
    // dura lo mismo. El tope solo evita un salto tras una pausa larga.
    let paso = time.delta_secs().min(0.25) / SEGUNDOS_DE_SUBIDA;
    if altura.subiendo {
        if altura.s < 1.0 {
            altura.s = (altura.s + paso).min(1.0);
            if altura.s >= 1.0 {
                t.objetivo = altura.meta;
            }
        }
    } else {
        t.objetivo = 0.0;
        if t.actual < 0.01 {
            t.actual = 0.0;
            altura.s = (altura.s - paso).max(0.0);
            if altura.s <= 0.0 {
                *vista = crate::valle::Vista::Valle;
            }
        }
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
    pulsadas: Res<crate::teclas::Pulsadas>,
    time: Res<Time>,
    vista: Res<crate::valle::Vista>,
    depurar: Res<crate::valle::Depurar>,
    mut altura: ResMut<Altura>,
    mut t: ResMut<Transicion>,
) {
    // En el mapa, las flechas son para caminar; y hasta no estar arriba del
    // todo no se cambia de círculo.
    if *vista != crate::valle::Vista::Acoplado || !depurar.0 || !altura.subiendo {
        return;
    }
    // Mientras la mirada sube, el salto se guarda para cuando llegue arriba.
    let arriba = altura.s >= 1.0;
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
        if pulsadas.una(tecla) {
            if arriba {
                t.objetivo = destino;
            } else {
                altura.meta = destino;
            }
        }
    }
    if !arriba {
        return;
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
#[cfg(test)]
pub fn pose(p: &Parametros) -> (Vec3, Vec3, f32) {
    pose_en(p, objetivo(p), p.encuadre_metros)
}

/// La misma pose, mirando a otro punto y con otro alto de encuadre.
pub fn pose_en(p: &Parametros, objetivo: Vec3, encuadre_metros: f32) -> (Vec3, Vec3, f32) {
    let theta = p.inclinacion_grados.to_radians();
    // Mezcla en escala logarítmica para que la perspectiva aparezca de forma pareja.
    let fov = (FOV_MIN.ln() + (FOV_MAX.ln() - FOV_MIN.ln()) * p.perspectiva).exp();
    let distancia = encuadre_metros * 0.5 / (fov * 0.5).tan();
    // La cámara se levanta desde el lado de la mesa (-Z) y mira hacia el público
    // (+Z): es la mirada del Valle hacia sus árboles, y así se les ve la cara.
    let direccion = Vec3::new(0.0, theta.cos(), -theta.sin());
    let arriba = Vec3::new(0.0, theta.sin(), theta.cos());
    (objetivo + direccion * distancia, arriba, fov)
}

pub fn colocar_camara(
    t: Res<Transicion>,
    altura: Res<Altura>,
    mut camara: Query<(&mut Transform, &mut Projection), With<CamaraNarrador>>,
) {
    let Ok((mut transform, mut projection)) = camara.single_mut() else {
        return;
    };
    let p = t.parametros();
    let (mira, alto) = encuadre(&altura, &p);
    let (posicion, arriba, fov) = pose_en(&p, mira, alto);
    *transform = Transform::from_translation(posicion).looking_at(mira, arriba);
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
    fn la_subida_va_del_mapa_a_la_mesa_sin_saltos() {
        let p = Circulo::Valle.parametros();
        let mut a = Altura {
            ancla: Vec3::new(0.3, 0.81, -3.3),
            ..Default::default()
        };
        // Abajo, la cámara enseña justo lo que la del mapa; arriba, el círculo.
        let (mira, alto) = encuadre(&a, &p);
        assert!(mira.distance(a.ancla) < 1e-5 && (alto - a.encuadre_mapa).abs() < 1e-5);
        a.s = 1.0;
        let (mira, alto) = encuadre(&a, &p);
        assert!(mira.distance(objetivo(&p)) < 1e-4);
        assert!((alto - p.encuadre_metros).abs() < 1e-3);
        // Entre medias el encuadre solo crece, y nunca más de un 4 % por paso.
        let mut anterior = a.encuadre_mapa;
        for i in 0..=200 {
            a.s = i as f32 / 200.0;
            let (mira, alto) = encuadre(&a, &p);
            assert!(mira.is_finite());
            assert!(
                alto >= anterior - 1e-6 && alto / anterior < 1.04,
                "paso {i}"
            );
            anterior = alto;
        }
    }

    /// Al alejarse, el punto del mapa que está bajo el punto de mira final no
    /// se mueve en pantalla: el mapa se encoge hacia su sitio, sin bailar.
    #[test]
    fn el_mapa_se_encoge_hacia_su_sitio() {
        let p = Circulo::Valle.parametros();
        let mut a = Altura {
            ancla: Vec3::new(0.3, 0.81, -3.3),
            ..Default::default()
        };
        a.s = 0.0;
        let (e0, e1) = (a.encuadre_mapa, p.encuadre_metros);
        let o = objetivo(&p);
        // El centro del zoom está en la recta ancla-objetivo, fuera del tramo.
        let centro = a.ancla + (o - a.ancla) * (-e0 / (e1 - e0));
        let relativo = |a: &Altura| {
            let (mira, alto) = encuadre(a, &p);
            ((mira.x - centro.x) / alto, (mira.z - centro.z) / alto)
        };
        let r0 = relativo(&a);
        for i in 1..=10 {
            a.s = i as f32 / 10.0;
            let r = relativo(&a);
            assert!(
                (r.0 - r0.0).abs() < 1e-3 && (r.1 - r0.1).abs() < 1e-3,
                "s={}",
                a.s
            );
        }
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
