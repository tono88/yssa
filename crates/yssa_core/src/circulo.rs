//! Los círculos temporales.
//!
//! Regla visual del juego: los «árboles» son personas desde el principio. Lo que
//! cambia de un círculo a otro es la cámara y el tiempo, nunca el modelo. Por eso
//! un solo valor, la posición en la escala de círculos, decide el ángulo de la
//! cámara, cuánto de perspectiva tiene, cuánto detalle se revela y a qué
//! velocidad se mueven los humanos.

/// Los seis círculos del diseño. El prototipo implementa del 0 al 2.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Circulo {
    /// 0. El Valle: cenital puro, los árboles son copas inmóviles.
    Valle,
    /// 1. Los relojes: 2.5D, aparecen los apoyos y las bandas.
    Relojes,
    /// 2. El aplauso: 3D a 45°, volúmenes, la mano se abre, parpadean.
    Aplauso,
    /// 3. Tres destellos.
    TresDestellos,
    /// 4. La mesa.
    Mesa,
    /// 5. Los árboles de los otros.
    ArbolesDeLosOtros,
}

impl Circulo {
    pub const TODOS: [Circulo; 6] = [
        Circulo::Valle,
        Circulo::Relojes,
        Circulo::Aplauso,
        Circulo::TresDestellos,
        Circulo::Mesa,
        Circulo::ArbolesDeLosOtros,
    ];

    /// Los círculos que el prototipo sabe dibujar.
    pub const PROTOTIPO: [Circulo; 3] = [Circulo::Valle, Circulo::Relojes, Circulo::Aplauso];

    pub fn indice(self) -> usize {
        self as usize
    }

    pub fn desde_indice(i: usize) -> Option<Circulo> {
        Self::TODOS.get(i).copied()
    }

    pub fn nombre(self) -> &'static str {
        match self {
            Circulo::Valle => "El Valle",
            Circulo::Relojes => "Los relojes",
            Circulo::Aplauso => "El aplauso",
            Circulo::TresDestellos => "Tres destellos",
            Circulo::Mesa => "La mesa",
            Circulo::ArbolesDeLosOtros => "Los árboles de los otros",
        }
    }

    /// La pregunta que el círculo deja abierta.
    pub fn pregunta(self) -> &'static str {
        match self {
            Circulo::Valle => "¿Qué son?",
            Circulo::Relojes => "¿Se mueven?",
            Circulo::Aplauso => "¿Están vivos? ¿Nos ven?",
            Circulo::TresDestellos => "¿Podemos hablar?",
            Circulo::Mesa => "¿Qué les hicimos? ¿Qué nos hicieron?",
            Circulo::ArbolesDeLosOtros => "¿Hay un círculo más grande?",
        }
    }

    /// Parámetros fijos del círculo, tal como los pide el documento de diseño.
    pub fn parametros(self) -> Parametros {
        match self {
            Circulo::Valle => Parametros {
                inclinacion_grados: 0.0,
                perspectiva: 0.0,
                revelacion: 0.0,
                abstraccion: 1.0,
                encuadre_metros: 7.5,
                factor_acoplamiento: 1.0,
            },
            Circulo::Relojes => Parametros {
                inclinacion_grados: 20.0,
                perspectiva: 0.35,
                revelacion: 0.33,
                abstraccion: 0.7,
                encuadre_metros: 10.0,
                factor_acoplamiento: 12.0,
            },
            Circulo::Aplauso => Parametros {
                inclinacion_grados: 45.0,
                perspectiva: 0.7,
                revelacion: 0.6,
                abstraccion: 0.0,
                encuadre_metros: 8.0,
                factor_acoplamiento: ACOPLAMIENTO_PLENO,
            },
            Circulo::TresDestellos => Parametros {
                inclinacion_grados: 60.0,
                perspectiva: 0.85,
                revelacion: 0.8,
                abstraccion: 0.0,
                encuadre_metros: 7.0,
                factor_acoplamiento: ACOPLAMIENTO_PLENO,
            },
            Circulo::Mesa => Parametros {
                inclinacion_grados: 70.0,
                perspectiva: 1.0,
                revelacion: 1.0,
                abstraccion: 0.0,
                encuadre_metros: 9.0,
                factor_acoplamiento: ACOPLAMIENTO_PLENO,
            },
            Circulo::ArbolesDeLosOtros => Parametros {
                inclinacion_grados: 75.0,
                perspectiva: 1.0,
                revelacion: 1.0,
                abstraccion: 0.0,
                encuadre_metros: 14.0,
                factor_acoplamiento: ACOPLAMIENTO_PLENO,
            },
        }
    }
}

/// Cuántos segundos del Valle caben en un segundo humano: unos 11 días.
pub const SEGUNDOS_VALLE_POR_SEGUNDO_HUMANO: f64 = 11.0 * 24.0 * 3600.0;

/// El ×1.000.000 del aplauso: a partir de aquí el narrador ya vive al ritmo
/// humano. Del círculo 3 en adelante lo que crece es cuánto tiempo se queda
/// acoplado (12 s, 20 min, 2 h), no el factor.
pub const ACOPLAMIENTO_PLENO: f64 = 1.0e6;

/// Todo lo que el círculo controla. Valores normalizados para que la capa del
/// motor los traduzca a cámara, mallas y animación.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Parametros {
    /// Ángulo de la cámara respecto a la vertical. 0 = cenital.
    pub inclinacion_grados: f32,
    /// 0 = ortográfica pura, 1 = perspectiva completa.
    pub perspectiva: f32,
    /// Cuánto de la persona se deja ver: 0 = copa (silueta), 1 = cara completa.
    pub revelacion: f32,
    /// Cuánto parece una formación natural: 1 = árbol y roca (follaje, corteza,
    /// piedra), 0 = persona y mueble. El modelo es el mismo; cambia el disfraz.
    pub abstraccion: f32,
    /// Alto de lo que abarca la cámara, en metros. El Valle mira de cerca:
    /// en el círculo 0 solo caben la meseta y los árboles del borde.
    pub encuadre_metros: f32,
    /// Factor de acoplamiento del libro: cuántas veces se ralentiza el Valle
    /// respecto a su tiempo propio. 1 = tiempo del Valle.
    pub factor_acoplamiento: f64,
}

impl Parametros {
    /// Elevación de la cámara sobre el suelo, la convención que usa el arte:
    /// 90° es cenital (círculo 0), 70° el círculo 1 y 45° el círculo 2.
    /// Es el complemento de `inclinacion_grados`.
    pub fn elevacion_grados(&self) -> f32 {
        90.0 - self.inclinacion_grados
    }

    /// Velocidad aparente de los humanos para el jugador acoplado:
    /// segundos humanos que pasan por cada segundo vivido.
    pub fn velocidad_humana(&self) -> f64 {
        self.factor_acoplamiento / SEGUNDOS_VALLE_POR_SEGUNDO_HUMANO
    }

    /// Velocidad de animación que se ve en pantalla, de 0 (congelados) a 1.
    ///
    /// Sigue la escala logarítmica del factor para que cada círculo se note:
    /// en el círculo 1 casi no se mueven (solo se inclinan) y en el 2 ya
    /// aplauden y parpadean.
    pub fn velocidad_animacion(&self) -> f32 {
        let f = self.factor_acoplamiento.max(1.0).log10() as f32;
        // log10(1) = 0 → congelados; log10(1e6) = 6 → velocidad casi normal.
        (f / 6.0).clamp(0.0, 1.0).powf(1.5)
    }

    /// Interpolación lineal entre dos círculos. El factor se interpola en
    /// escala logarítmica, porque crece por órdenes de magnitud.
    pub fn mezclar(a: Parametros, b: Parametros, t: f32) -> Parametros {
        let t = t.clamp(0.0, 1.0);
        let lerp = |x: f32, y: f32| x + (y - x) * t;
        let la = a.factor_acoplamiento.max(1.0).ln();
        let lb = b.factor_acoplamiento.max(1.0).ln();
        Parametros {
            inclinacion_grados: lerp(a.inclinacion_grados, b.inclinacion_grados),
            perspectiva: lerp(a.perspectiva, b.perspectiva),
            revelacion: lerp(a.revelacion, b.revelacion),
            abstraccion: lerp(a.abstraccion, b.abstraccion),
            encuadre_metros: lerp(a.encuadre_metros, b.encuadre_metros),
            factor_acoplamiento: (la + (lb - la) * t as f64).exp(),
        }
    }

    /// Parámetros en una posición continua de la escala de círculos
    /// (0.0 = Valle, 1.5 = a medio camino entre Relojes y Aplauso).
    pub fn en_posicion(posicion: f32) -> Parametros {
        let max = (Circulo::TODOS.len() - 1) as f32;
        // Una posición no numérica vuelve al Valle en vez de propagarse.
        let p = if posicion.is_nan() {
            0.0
        } else {
            posicion.clamp(0.0, max)
        };
        let i = p.floor() as usize;
        let a = Circulo::TODOS[i].parametros();
        match Circulo::desde_indice(i + 1) {
            Some(siguiente) => Parametros::mezclar(a, siguiente.parametros(), p - i as f32),
            None => a,
        }
    }
}

/// Cómo ve el narrador a la gente del Valle cuando mira desde un círculo.
/// Él no cambia; al atrasarse, los suyos se vuelven «fantasmas»: van cada
/// vez más deprisa, dejan estela y se transparentan hasta ser polvo de luz.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fantasmas {
    /// Veces más deprisa que el paso normal del Valle.
    pub rapidez: f32,
    /// Opacidad de la figura, de 0 a 1.
    pub alfa: f32,
    /// Copias que deja detrás.
    pub estela: f32,
    /// Cuánto titila (0 nada, 1 se enciende y se apaga del todo).
    pub titileo: f32,
}

impl Fantasmas {
    /// Para una posición continua en la escala de círculos.
    pub fn en_posicion(posicion: f32) -> Fantasmas {
        // círculo: (rapidez, alfa, estela, titileo)
        const ANCLAS: [(f32, f32, f32, f32); 4] = [
            (1.0, 1.0, 0.0, 0.0),
            (4.0, 0.75, 3.0, 0.0),
            (10.0, 0.32, 5.0, 0.6),
            (16.0, 0.12, 5.0, 1.0),
        ];
        let p = if posicion.is_finite() {
            posicion.clamp(0.0, (ANCLAS.len() - 1) as f32)
        } else {
            0.0
        };
        let i = (p.floor() as usize).min(ANCLAS.len() - 2);
        let t = p - i as f32;
        let (a, b) = (ANCLAS[i], ANCLAS[i + 1]);
        let l = |x: f32, y: f32| x + (y - x) * t;
        Fantasmas {
            rapidez: l(a.0, b.0),
            alfa: l(a.1, b.1),
            estela: l(a.2, b.2),
            titileo: l(a.3, b.3),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_valle_es_cenital_ortografico_y_congelado() {
        let p = Circulo::Valle.parametros();
        assert_eq!(p.inclinacion_grados, 0.0);
        assert_eq!(p.perspectiva, 0.0);
        assert_eq!(p.revelacion, 0.0);
        assert_eq!(p.abstraccion, 1.0);
        assert_eq!(p.velocidad_animacion(), 0.0);
    }

    #[test]
    fn la_elevacion_sigue_la_convencion_del_arte() {
        let e: Vec<f32> = Circulo::PROTOTIPO
            .iter()
            .map(|c| c.parametros().elevacion_grados())
            .collect();
        assert_eq!(e, [90.0, 70.0, 45.0]);
    }

    #[test]
    fn el_giro_no_se_destapa_antes_del_aplauso() {
        // En el Valle todo parece árbol y roca; en los relojes sigue ambiguo.
        assert_eq!(Circulo::Valle.parametros().abstraccion, 1.0);
        assert!(Circulo::Relojes.parametros().abstraccion >= 0.5);
        assert_eq!(Circulo::Aplauso.parametros().abstraccion, 0.0);
    }

    #[test]
    fn cada_circulo_es_mas_3d_y_mas_humano() {
        for par in Circulo::TODOS.windows(2) {
            let (a, b) = (par[0].parametros(), par[1].parametros());
            assert!(b.inclinacion_grados > a.inclinacion_grados, "{par:?}");
            assert!(b.perspectiva >= a.perspectiva, "{par:?}");
            assert!(b.revelacion >= a.revelacion, "{par:?}");
            assert!(b.abstraccion <= a.abstraccion, "{par:?}");
            assert!(b.factor_acoplamiento >= a.factor_acoplamiento, "{par:?}");
        }
    }

    #[test]
    fn en_posicion_coincide_con_los_circulos_enteros() {
        for c in Circulo::TODOS {
            let p = Parametros::en_posicion(c.indice() as f32);
            assert_eq!(p.inclinacion_grados, c.parametros().inclinacion_grados);
            let rel = p.factor_acoplamiento / c.parametros().factor_acoplamiento;
            assert!((rel - 1.0).abs() < 1e-9);
        }
    }

    #[test]
    fn la_mezcla_del_factor_es_logaritmica() {
        // A medio camino entre ×12 y ×1.000.000 el factor es la media geométrica.
        let p = Parametros::en_posicion(1.5);
        let esperado = (12.0f64 * 1.0e6).sqrt();
        assert!((p.factor_acoplamiento / esperado - 1.0).abs() < 1e-9);
    }

    #[test]
    fn en_el_aplauso_los_humanos_van_casi_a_velocidad_real() {
        // ×1.000.000 ≈ un segundo humano cada segundo vivido.
        let v = Circulo::Aplauso.parametros().velocidad_humana();
        assert!(v > 0.9 && v < 1.2, "{v}");
    }

    #[test]
    fn del_aplauso_en_adelante_el_factor_ya_no_sube() {
        for c in &Circulo::TODOS[2..] {
            assert_eq!(c.parametros().factor_acoplamiento, ACOPLAMIENTO_PLENO);
        }
        for par in Circulo::PROTOTIPO.windows(2) {
            assert!(
                par[1].parametros().factor_acoplamiento > par[0].parametros().factor_acoplamiento
            );
        }
    }

    #[test]
    fn una_posicion_no_numerica_vuelve_al_valle() {
        assert_eq!(
            Parametros::en_posicion(f32::NAN),
            Circulo::Valle.parametros()
        );
    }

    #[test]
    fn fuera_de_rango_se_recorta() {
        assert_eq!(Parametros::en_posicion(-3.0), Circulo::Valle.parametros());
        assert_eq!(
            Parametros::en_posicion(99.0),
            Circulo::ArbolesDeLosOtros.parametros()
        );
    }

    #[test]
    fn la_gente_del_valle_se_vuelve_fantasma_al_subir() {
        let f0 = Fantasmas::en_posicion(0.0);
        assert_eq!((f0.rapidez, f0.alfa, f0.estela), (1.0, 1.0, 0.0));
        let mut anterior = f0;
        for i in 1..=30 {
            let f = Fantasmas::en_posicion(i as f32 / 10.0);
            assert!(f.rapidez >= anterior.rapidez && f.alfa <= anterior.alfa);
            anterior = f;
        }
        assert!(Fantasmas::en_posicion(2.0).alfa < 0.5);
        assert_eq!(Fantasmas::en_posicion(f32::NAN), f0);
        assert_eq!(Fantasmas::en_posicion(99.0), Fantasmas::en_posicion(3.0));
    }
}
