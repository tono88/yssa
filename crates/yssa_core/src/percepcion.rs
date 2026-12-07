//! Cómo ve el narrador a la gente del Valle cuando mira desde un círculo.
//!
//! Regla de la autora, «El viajero no cambia»: él sigue igual; lo que cambia
//! es su percepción. Al atrasarse, los suyos viven cada vez más deprisa que
//! él. Decisión: **fantasmas cerca, insectos lejos**.
//!
//! - Cercanos (la casa, siempre, y quien tenga vínculo de 3 o más): la misma
//!   persona en varias poses a la vez, cada una más aguada, hasta quedar en
//!   una estela cálida donde solo deja silueta quien se queda quieto.
//! - Lejanos (extraños, multitudes y quien perdió el vínculo): personas
//!   nerviosas, luego puntos de luz con alas, luego una nube que tiembla.

/// Los de casa son siempre cercanos; el vínculo solo decide cuánto dura su
/// estela y lo cálida que es.
pub const CASA: [&str; 3] = ["clara", "ari", "noa"];
/// Vínculo desde el que alguien con nombre sigue siendo cercano («presente»).
pub const VINCULO_PRESENTE: i32 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Clase {
    Cercano,
    Lejano,
}

/// ¿Cómo se le ve? `quien` vacío es un extraño.
pub fn clase(quien: &str, vinculo: i32) -> Clase {
    if CASA.contains(&quien) || (!quien.is_empty() && vinculo >= VINCULO_PRESENTE) {
        Clase::Cercano
    } else {
        Clase::Lejano
    }
}

/// Cuánto se ve de todo esto: nada sin atraso. En el círculo 0 el narrador
/// vive al paso del Valle y su gente es gente; fantasmas y enjambres solo
/// aparecen al subir el acople.
pub fn presencia(posicion: f32) -> f32 {
    entre(posicion, [0.0, 1.0, 1.0, 1.0])
}

/// Veces más deprisa que el narrador vive el Valle visto desde un círculo
/// (para el dibujo, no para el reloj: el reloj usa el factor de acoplamiento).
pub fn rapidez(posicion: f32) -> f32 {
    entre(posicion, [1.0, 4.0, 10.0, 16.0])
}

/// Un cercano visto desde un círculo: un fantasma.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fantasma {
    /// Poses de más que se ven a la vez (0 en el Valle, 1 en el círculo 1,
    /// tres o cuatro en el 2).
    pub poses: f32,
    /// Opacidad de la figura principal mientras se mueve.
    pub alfa: f32,
    /// Cuánto se ha vuelto estela cálida (0 nada, 1 del todo: círculo 3).
    pub estela: f32,
    /// Lo cálida que es la estela, de 0 a 1: crece con el vínculo.
    pub calidez: f32,
    /// Cuánto dura la estela, en veces la normal: crece con el vínculo.
    pub duracion: f32,
}

impl Fantasma {
    pub fn en_posicion(posicion: f32, vinculo: i32) -> Fantasma {
        let v = (vinculo.clamp(0, 6) as f32) / 6.0;
        Fantasma {
            poses: entre(posicion, [0.0, 1.0, 3.5, 4.0]),
            alfa: entre(posicion, [1.0, 0.85, 0.5, 0.12]),
            estela: entre(posicion, [0.0, 0.0, 0.25, 1.0]),
            calidez: 0.35 + 0.65 * v,
            duracion: 0.6 + 0.9 * v,
        }
    }

    /// Opacidad de la silueta: en la estela plena solo se ve a quien se
    /// queda quieto.
    pub fn silueta(&self, quieto: bool) -> f32 {
        if quieto {
            self.alfa
                .max(0.55 * self.estela + self.alfa * (1.0 - self.estela))
        } else {
            self.alfa
        }
    }
}

/// Un lejano visto desde un círculo: parte de un enjambre.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Enjambre {
    /// Cuánto queda de persona (1 en el Valle y en el círculo 1, 0 desde el 2).
    pub persona: f32,
    /// Temblor nervioso, de 0 a 1.
    pub nervios: f32,
    /// Cuánto es ya puntos de luz con alas.
    pub puntos: f32,
    /// Cuánto es ya una nube sin individuos.
    pub nube: f32,
}

impl Enjambre {
    pub fn en_posicion(posicion: f32) -> Enjambre {
        Enjambre {
            persona: entre(posicion, [1.0, 1.0, 0.0, 0.0]),
            nervios: entre(posicion, [0.0, 1.0, 1.0, 1.0]),
            puntos: entre(posicion, [0.0, 0.0, 1.0, 0.35]),
            nube: entre(posicion, [0.0, 0.0, 0.0, 1.0]),
        }
    }
}

/// Interpola entre los valores de los círculos 0 a 3; más arriba vale el 3.
fn entre(posicion: f32, anclas: [f32; 4]) -> f32 {
    let p = if posicion.is_finite() {
        posicion.clamp(0.0, 3.0)
    } else {
        0.0
    };
    let i = (p.floor() as usize).min(2);
    anclas[i] + (anclas[i + 1] - anclas[i]) * (p - i as f32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_casa_es_siempre_cercana_y_los_demas_segun_el_vinculo() {
        for quien in CASA {
            assert_eq!(clase(quien, -5), Clase::Cercano);
        }
        assert_eq!(clase("emil", 3), Clase::Cercano);
        assert_eq!(clase("emil", 2), Clase::Lejano);
        // Un extraño no tiene nombre ni vínculo que valga.
        assert_eq!(clase("", 9), Clase::Lejano);
    }

    #[test]
    fn en_el_valle_todos_son_personas() {
        let f = Fantasma::en_posicion(0.0, 4);
        assert_eq!((f.poses, f.alfa, f.estela), (0.0, 1.0, 0.0));
        let e = Enjambre::en_posicion(0.0);
        assert_eq!(
            (e.persona, e.nervios, e.puntos, e.nube),
            (1.0, 0.0, 0.0, 0.0)
        );
        assert_eq!(rapidez(0.0), 1.0);
        // Y no hay nada que ver de más: ni fantasmas ni enjambres.
        assert_eq!(presencia(0.0), 0.0);
        assert_eq!(presencia(1.0), 1.0);
    }

    #[test]
    fn el_fantasma_gana_poses_y_acaba_en_estela() {
        assert_eq!(Fantasma::en_posicion(1.0, 3).poses, 1.0);
        let dos = Fantasma::en_posicion(2.0, 3);
        assert!((3.0..=4.0).contains(&dos.poses));
        let tres = Fantasma::en_posicion(3.0, 3);
        assert_eq!(tres.estela, 1.0);
        // En la estela solo deja silueta quien se queda quieto.
        assert!(tres.silueta(true) > 3.0 * tres.silueta(false));
        // Más arriba no cambia más.
        assert_eq!(Fantasma::en_posicion(5.0, 3), tres);
        let mut anterior = Fantasma::en_posicion(0.0, 3);
        for i in 1..=30 {
            let f = Fantasma::en_posicion(i as f32 / 10.0, 3);
            assert!(f.alfa <= anterior.alfa && f.poses >= anterior.poses);
            anterior = f;
        }
    }

    #[test]
    fn el_vinculo_decide_cuanto_dura_la_estela_y_lo_calida_que_es() {
        let (poco, mucho) = (Fantasma::en_posicion(3.0, 0), Fantasma::en_posicion(3.0, 6));
        assert!(mucho.calidez > poco.calidez && mucho.duracion > poco.duracion);
        assert_eq!(Fantasma::en_posicion(3.0, 99), mucho);
        assert_eq!(Fantasma::en_posicion(3.0, -4), poco);
    }

    #[test]
    fn el_enjambre_pasa_de_personas_nerviosas_a_puntos_y_a_nube() {
        let uno = Enjambre::en_posicion(1.0);
        assert_eq!((uno.persona, uno.nervios, uno.puntos), (1.0, 1.0, 0.0));
        let dos = Enjambre::en_posicion(2.0);
        assert_eq!((dos.persona, dos.puntos, dos.nube), (0.0, 1.0, 0.0));
        let tres = Enjambre::en_posicion(3.0);
        assert_eq!(tres.nube, 1.0);
        assert_eq!(Enjambre::en_posicion(f32::NAN), Enjambre::en_posicion(0.0));
    }
}
