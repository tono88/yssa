//! Movimiento de perfil: las grietas y galerías se recorren de lado.
//!
//! Lógica pura y de paso fijo, para probarla sin ventana: gravedad, salto
//! (con un instante de gracia al dejar el borde), plataformas macizas,
//! pasarelas que se atraviesan desde abajo y cuerdas por las que se sube y
//! se baja. No hay combate ni caídas que maten: caerse cuesta tiempo, nada
//! más. Las unidades son px del nivel, con la y hacia arriba.

use serde::Deserialize;

/// Un rectángulo del nivel: esquina de abajo a la izquierda y tamaño.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Caja {
    pub x: f32,
    pub y: f32,
    pub ancho: f32,
    pub alto: f32,
}

impl Caja {
    pub const fn nueva(x: f32, y: f32, ancho: f32, alto: f32) -> Caja {
        Caja { x, y, ancho, alto }
    }

    fn derecha(&self) -> f32 {
        self.x + self.ancho
    }

    fn arriba(&self) -> f32 {
        self.y + self.alto
    }

    fn toca(&self, otra: &Caja) -> bool {
        self.x < otra.derecha()
            && otra.x < self.derecha()
            && self.y < otra.arriba()
            && otra.y < self.arriba()
    }
}

/// Una cuerda o escalera: se sube y se baja por ella entre dos alturas.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Cuerda {
    pub x: f32,
    pub abajo: f32,
    pub arriba: f32,
}

/// Una región de perfil: lo que se pisa y por donde se trepa.
#[derive(Debug, Clone, PartialEq, Deserialize, Default)]
pub struct Nivel {
    /// Roca: no se atraviesa por ningún lado.
    #[serde(default)]
    pub macizos: Vec<Caja>,
    /// Pasarelas: se pisan desde arriba y se atraviesan desde abajo.
    #[serde(default)]
    pub pasarelas: Vec<Caja>,
    #[serde(default)]
    pub cuerdas: Vec<Cuerda>,
}

pub fn leer(texto: &str) -> Result<Nivel, ron::error::SpannedError> {
    ron::from_str(texto)
}

/// Cómo se mueve el narrador de perfil. Es el mismo en todas las regiones:
/// el viajero no cambia.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Andar {
    pub velocidad: f32,
    pub gravedad: f32,
    pub salto: f32,
    pub trepar: f32,
    /// Tope de caída, para que no atraviese el suelo en un paso.
    pub caida_maxima: f32,
    /// Segundos tras dejar un borde en los que aún se puede saltar.
    pub gracia: f32,
    /// Tamaño del cuerpo (los pies en el centro de la base).
    pub ancho: f32,
    pub alto: f32,
}

impl Default for Andar {
    fn default() -> Self {
        Andar {
            velocidad: 180.0,
            gravedad: 1500.0,
            salto: 560.0,
            trepar: 130.0,
            caida_maxima: 900.0,
            gracia: 0.1,
            ancho: 22.0,
            alto: 52.0,
        }
    }
}

impl Andar {
    /// Altura máxima de un salto, en px.
    pub fn altura_de_salto(&self) -> f32 {
        self.salto * self.salto / (2.0 * self.gravedad)
    }

    /// Lo más lejos que llega un salto en llano, en px.
    pub fn largo_de_salto(&self) -> f32 {
        self.velocidad * 2.0 * self.salto / self.gravedad
    }
}

/// Lo que pide quien juega en este paso.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Mando {
    /// De -1 (izquierda) a 1 (derecha).
    pub lado: f32,
    /// De -1 (bajar) a 1 (subir): para cuerdas y para dejarse caer de una pasarela.
    pub alto: f32,
    /// Acaba de pulsar saltar.
    pub saltar: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Cuerpo {
    /// Los pies.
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub en_suelo: bool,
    pub en_cuerda: bool,
    /// Segundos desde que dejó de pisar.
    pub en_el_aire: f32,
}

impl Cuerpo {
    pub fn en(x: f32, y: f32) -> Cuerpo {
        Cuerpo {
            x,
            y,
            ..Default::default()
        }
    }

    fn caja(&self, a: &Andar) -> Caja {
        Caja::nueva(self.x - a.ancho / 2.0, self.y, a.ancho, a.alto)
    }
}

/// Paso fijo de la simulación, en segundos.
pub const PASO: f32 = 1.0 / 120.0;

impl Nivel {
    fn cuerda_en(&self, c: &Cuerpo, a: &Andar) -> Option<&Cuerda> {
        self.cuerdas.iter().find(|q| {
            (c.x - q.x).abs() <= a.ancho / 2.0 + 4.0
                && c.y >= q.abajo - 2.0
                && c.y <= q.arriba + 2.0
        })
    }

    /// Avanza `dt` segundos en pasos fijos.
    pub fn avanzar(&self, cuerpo: &mut Cuerpo, mando: Mando, a: &Andar, dt: f32) {
        let pasos = (dt / PASO).ceil().clamp(1.0, 24.0) as usize;
        let h = dt / pasos as f32;
        let mut mando = mando;
        for _ in 0..pasos {
            self.paso(cuerpo, mando, a, h);
            // El salto es una pulsación: solo cuenta en el primer paso.
            mando.saltar = false;
        }
    }

    fn paso(&self, c: &mut Cuerpo, mando: Mando, a: &Andar, h: f32) {
        // Cuerdas: se agarran pidiendo subir o bajar junto a una.
        if let Some(cuerda) = self.cuerda_en(c, a) {
            let quiere = mando.alto.abs() > 0.3;
            if c.en_cuerda
                || (quiere && !(c.en_suelo && mando.alto < 0.0 && c.y <= cuerda.abajo + 1.0))
            {
                if mando.saltar {
                    c.en_cuerda = false;
                    c.vy = a.salto * 0.7;
                } else {
                    c.en_cuerda = true;
                    c.x = cuerda.x;
                    c.vx = 0.0;
                    c.vy = 0.0;
                    c.y = (c.y + mando.alto.clamp(-1.0, 1.0) * a.trepar * h)
                        .clamp(cuerda.abajo, cuerda.arriba);
                    c.en_suelo = false;
                    c.en_el_aire = 0.0;
                    // Al llegar a un extremo se suelta sola si hay donde pisar.
                    if (c.y >= cuerda.arriba && mando.alto > 0.0)
                        || (c.y <= cuerda.abajo && mando.alto < 0.0)
                    {
                        c.en_cuerda = false;
                    }
                    return;
                }
            }
        } else {
            c.en_cuerda = false;
        }

        c.vx = mando.lado.clamp(-1.0, 1.0) * a.velocidad;
        if mando.saltar && (c.en_suelo || c.en_el_aire <= a.gracia) && c.vy <= 0.0 {
            c.vy = a.salto;
            c.en_suelo = false;
            c.en_el_aire = a.gracia + 1.0;
        }
        c.vy = (c.vy - a.gravedad * h).max(-a.caida_maxima);

        // Primero de lado: la roca frena.
        c.x += c.vx * h;
        let caja = c.caja(a);
        for m in &self.macizos {
            if caja.toca(m) {
                if c.vx > 0.0 {
                    c.x = m.x - a.ancho / 2.0;
                } else if c.vx < 0.0 {
                    c.x = m.derecha() + a.ancho / 2.0;
                }
                c.vx = 0.0;
            }
        }

        // Luego en vertical: se pisa o se da con la cabeza.
        let antes = c.y;
        c.y += c.vy * h;
        let mut pisa = false;
        let caja = c.caja(a);
        for m in &self.macizos {
            if caja.toca(m) {
                if c.vy <= 0.0 {
                    c.y = m.arriba();
                    pisa = true;
                } else {
                    c.y = m.y - a.alto;
                }
                c.vy = 0.0;
            }
        }
        // Pasarelas: solo sostienen a quien venía de arriba y no pide bajar.
        let baja = mando.alto < -0.5;
        if c.vy <= 0.0 && !baja {
            let caja = c.caja(a);
            for p in &self.pasarelas {
                let cae_encima = antes >= p.arriba() - 0.01 && c.y <= p.arriba();
                if cae_encima && caja.x < p.derecha() && p.x < caja.derecha() {
                    c.y = p.arriba();
                    c.vy = 0.0;
                    pisa = true;
                }
            }
        }
        c.en_suelo = pisa;
        c.en_el_aire = if pisa { 0.0 } else { c.en_el_aire + h };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nivel() -> Nivel {
        Nivel {
            macizos: vec![
                // Suelo, un escalón y una pared.
                Caja::nueva(0.0, -40.0, 1000.0, 40.0),
                Caja::nueva(300.0, 0.0, 100.0, 80.0),
                Caja::nueva(700.0, 0.0, 40.0, 400.0),
            ],
            pasarelas: vec![Caja::nueva(480.0, 120.0, 140.0, 8.0)],
            cuerdas: vec![Cuerda {
                x: 650.0,
                abajo: 0.0,
                arriba: 300.0,
            }],
        }
    }

    fn correr(n: &Nivel, c: &mut Cuerpo, mando: Mando, segundos: f32) {
        let a = Andar::default();
        let cuadros = (segundos * 60.0) as usize;
        for i in 0..cuadros {
            let m = Mando {
                saltar: mando.saltar && i == 0,
                ..mando
            };
            n.avanzar(c, m, &a, 1.0 / 60.0);
        }
    }

    #[test]
    fn cae_y_se_posa_en_el_suelo() {
        let n = nivel();
        let mut c = Cuerpo::en(100.0, 200.0);
        correr(&n, &mut c, Mando::default(), 1.5);
        assert!(c.en_suelo && c.y.abs() < 0.01, "{c:?}");
    }

    #[test]
    fn la_roca_frena_y_el_salto_la_supera() {
        let n = nivel();
        let a = Andar::default();
        let mut c = Cuerpo::en(200.0, 0.0);
        correr(
            &n,
            &mut c,
            Mando {
                lado: 1.0,
                ..Default::default()
            },
            2.0,
        );
        // Andando no pasa del escalón.
        assert!((c.x - (300.0 - a.ancho / 2.0)).abs() < 0.5, "{c:?}");
        // El escalón (80 px) cabe en un salto.
        assert!(a.altura_de_salto() > 80.0);
        correr(
            &n,
            &mut c,
            Mando {
                lado: 1.0,
                saltar: true,
                ..Default::default()
            },
            0.8,
        );
        assert!(
            c.en_suelo && (c.y - 80.0).abs() < 0.01 && c.x > 300.0,
            "{c:?}"
        );
    }

    #[test]
    fn solo_se_salta_pisando_o_recien_dejado_el_borde() {
        let n = nivel();
        let mut c = Cuerpo::en(100.0, 0.0);
        correr(&n, &mut c, Mando::default(), 0.2);
        correr(
            &n,
            &mut c,
            Mando {
                saltar: true,
                ..Default::default()
            },
            0.1,
        );
        let subiendo = c.vy;
        assert!(subiendo > 0.0);
        // En el aire, otro salto no hace nada.
        let a = Andar::default();
        n.avanzar(
            &mut c,
            Mando {
                saltar: true,
                ..Default::default()
            },
            &a,
            1.0 / 60.0,
        );
        assert!(c.vy < subiendo);
    }

    #[test]
    fn la_pasarela_se_atraviesa_desde_abajo_y_se_pisa_desde_arriba() {
        let n = nivel();
        // Desde arriba se posa.
        let mut c = Cuerpo::en(550.0, 200.0);
        correr(&n, &mut c, Mando::default(), 1.0);
        assert!(c.en_suelo && (c.y - 128.0).abs() < 0.01, "{c:?}");
        // Pidiendo bajar, se deja caer al suelo.
        correr(
            &n,
            &mut c,
            Mando {
                alto: -1.0,
                ..Default::default()
            },
            1.0,
        );
        assert!(c.en_suelo && c.y.abs() < 0.01, "{c:?}");
        // Desde abajo, saltando, la cabeza no choca.
        correr(
            &n,
            &mut c,
            Mando {
                saltar: true,
                ..Default::default()
            },
            0.25,
        );
        assert!(c.y > 60.0, "{c:?}");
    }

    #[test]
    fn por_la_cuerda_se_sube_y_se_baja() {
        let n = nivel();
        let mut c = Cuerpo::en(650.0, 0.0);
        correr(&n, &mut c, Mando::default(), 0.2);
        correr(
            &n,
            &mut c,
            Mando {
                alto: 1.0,
                ..Default::default()
            },
            1.0,
        );
        assert!(c.en_cuerda && c.y > 100.0 && c.vy == 0.0, "{c:?}");
        // Quieto en la cuerda no se cae.
        let y = c.y;
        correr(&n, &mut c, Mando::default(), 0.5);
        assert_eq!(c.y, y);
        correr(
            &n,
            &mut c,
            Mando {
                alto: -1.0,
                ..Default::default()
            },
            3.0,
        );
        correr(&n, &mut c, Mando::default(), 0.3);
        assert!(c.en_suelo && c.y.abs() < 0.01, "{c:?}");
    }

    #[test]
    fn no_atraviesa_el_suelo_ni_con_un_cuadro_largo() {
        let n = nivel();
        let a = Andar::default();
        let mut c = Cuerpo::en(100.0, 2000.0);
        for _ in 0..40 {
            // Un tirón de 150 ms, peor que la meta de 100 ms.
            n.avanzar(&mut c, Mando::default(), &a, 0.15);
        }
        assert!(c.en_suelo && c.y.abs() < 0.01, "{c:?}");
        // En un paso fijo nunca avanza más que el grosor del suelo.
        assert!(a.caida_maxima * PASO < 40.0);
    }
}
