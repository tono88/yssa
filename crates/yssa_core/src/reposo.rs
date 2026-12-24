//! Personajes en reposo (#77): respiran siempre y, de vez en cuando, hacen
//! su gesto propio. Aquí se leen las hojas de arte
//! (assets/arte/personajes/<id>/reposo/reposo.ron, descritas en
//! docs/arte/reposo.md) y se decide qué fotograma toca, sin motor.
//!
//! Reglas de arte: cada uno empieza el bucle en un punto al azar (dos que
//! respiran a la vez se ven sincronizados); un gesto cada 8 a 20 s; el
//! propio sale más que el secundario; nunca dos gestos seguidos.

use serde::Deserialize;

/// Una tira de fotogramas de arte.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Anim {
    pub nombre: String,
    /// `perfil` o `cenital`.
    pub vista: String,
    pub archivo: String,
    pub fotogramas: usize,
    pub ancho: u32,
    pub alto: u32,
    /// Los pies, en px desde arriba a la izquierda del fotograma.
    pub ancla: (u32, u32),
    pub bucle: bool,
    /// Segundos de cada fotograma.
    pub dur: Vec<f32>,
    /// Dónde queda la mano derecha en cada fotograma, si arte lo dice: ahí
    /// va lo que se lleve en ella.
    #[serde(default)]
    pub mano: Vec<(i32, i32)>,
}

impl Anim {
    /// La mano a los `t` segundos, contada desde los pies (x a la derecha,
    /// y hacia arriba), en px de la tira.
    pub fn mano_en(&self, t: f32) -> Option<(f32, f32)> {
        let (x, y) = self.mano.get(self.fotograma(t))?;
        Some((
            *x as f32 - self.ancla.0 as f32,
            self.ancla.1 as f32 - *y as f32,
        ))
    }

    pub fn duracion(&self) -> f32 {
        self.dur.iter().sum()
    }

    /// El fotograma que toca a los `t` segundos; pasado el final, el último.
    pub fn fotograma(&self, t: f32) -> usize {
        let mut resta = t.max(0.0);
        for (i, d) in self.dur.iter().enumerate() {
            if resta < *d {
                return i;
            }
            resta -= d;
        }
        self.fotogramas.saturating_sub(1)
    }
}

/// El archivo de reposo de un personaje, tal como lo escribe arte.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Reposo {
    pub personaje: String,
    pub anims: Vec<Anim>,
}

/// Quien lleva algo en brazos no «respira» de base: mece.
const BUCLES_DE_BASE: [&str; 2] = ["mecer_a_compas", "respirar"];

impl Reposo {
    pub fn leer(texto: &str) -> Result<Self, String> {
        let r: Reposo = ron::from_str(texto).map_err(|e| e.to_string())?;
        for a in &r.anims {
            if a.fotogramas == 0 || a.dur.len() != a.fotogramas {
                return Err(format!(
                    "{}: «{}» ({}) dice {} fotogramas y trae {} duraciones",
                    r.personaje,
                    a.nombre,
                    a.vista,
                    a.fotogramas,
                    a.dur.len()
                ));
            }
            if a.dur.iter().any(|d| *d <= 0.0) {
                return Err(format!(
                    "{}: «{}» tiene un fotograma sin duración",
                    r.personaje, a.nombre
                ));
            }
        }
        Ok(r)
    }

    /// Lo que se usa en una vista: el bucle de base y los gestos, el propio
    /// primero. `None` si esa vista no tiene bucle.
    pub fn hoja(&self, vista: &str) -> Option<Hoja> {
        let de_la_vista = || self.anims.iter().filter(|a| a.vista == vista);
        let base = BUCLES_DE_BASE
            .iter()
            .find_map(|n| de_la_vista().find(|a| a.bucle && a.nombre == *n))?;
        Some(Hoja {
            base: base.clone(),
            gestos: de_la_vista().filter(|a| !a.bucle).cloned().collect(),
            a_pedido: Vec::new(),
        })
    }
}

/// Una pieza suelta de arte (assets/arte/secretos/secretos.ron): un dibujo
/// fijo o, si trae fotogramas, una tira animada.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Pieza {
    pub id: String,
    pub archivo: String,
    pub ancho: u32,
    pub alto: u32,
    /// El (0,0) del mundo en px desde arriba a la izquierda; puede caer
    /// fuera del recorte.
    pub ancla: (i32, i32),
    #[serde(default)]
    pub fotogramas: usize,
    #[serde(default)]
    pub bucle: bool,
    #[serde(default)]
    pub dur: Vec<f32>,
}

impl Pieza {
    fn tira(&self) -> Option<Anim> {
        (self.fotogramas > 0 && self.dur.len() == self.fotogramas).then(|| Anim {
            nombre: self.id.clone(),
            vista: "perfil".into(),
            archivo: self.archivo.clone(),
            fotogramas: self.fotogramas,
            ancho: self.ancho,
            alto: self.alto,
            ancla: (self.ancla.0.max(0) as u32, self.ancla.1.max(0) as u32),
            bucle: self.bucle,
            dur: self.dur.clone(),
            mano: Vec::new(),
        })
    }
}

/// El índice de las piezas de los secretos de sala.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Secretos {
    pub piezas: Vec<Pieza>,
}

impl Secretos {
    pub fn leer(texto: &str) -> Result<Self, String> {
        ron::from_str(texto).map_err(|e| e.to_string())
    }

    /// El dibujo fijo de un secreto.
    pub fn pieza(&self, id: &str) -> Option<&Pieza> {
        self.piezas.iter().find(|p| p.id == id && p.fotogramas == 0)
    }

    /// Lo que se mueve en un secreto (las tiras `<id>_…`): un bucle y, si
    /// los hay, gestos que se lanzan de vez en cuando.
    pub fn vida(&self, id: &str) -> Option<Hoja> {
        let suyas = || {
            self.piezas
                .iter()
                .filter(|p| p.id.strip_prefix(id).is_some_and(|r| r.starts_with('_')))
                .filter_map(Pieza::tira)
        };
        Some(Hoja {
            base: suyas().find(|a| a.bucle)?,
            gestos: suyas().filter(|a| !a.bucle).collect(),
            a_pedido: Vec::new(),
        })
    }
}

/// El bucle de base y los gestos de un personaje en una vista.
#[derive(Debug, Clone, PartialEq)]
pub struct Hoja {
    pub base: Anim,
    pub gestos: Vec<Anim>,
    /// Los que no salen solos: los pide lo que se toca o el sitio en que se
    /// está (`ademanes`).
    pub a_pedido: Vec<Anim>,
}

impl Hoja {
    /// La tira `i`: 0 es el bucle de base; después van los gestos y, al
    /// final, los que se piden.
    pub fn tira(&self, i: usize) -> &Anim {
        match i {
            0 => &self.base,
            n if n <= self.gestos.len() => &self.gestos[n - 1],
            n => &self.a_pedido[n - 1 - self.gestos.len()],
        }
    }

    /// Cuántas tiras tiene, con la de base.
    pub fn cuantas(&self) -> usize {
        1 + self.gestos.len() + self.a_pedido.len()
    }

    /// El puesto de la tira que se llama así.
    pub fn puesto(&self, nombre: &str) -> Option<usize> {
        (0..self.cuantas()).find(|i| self.tira(*i).nombre == nombre)
    }
}

/// Cada cuánto sale un gesto, en segundos.
pub const ESPERA: (f32, f32) = (8.0, 20.0);
/// De cada diez gestos, cuántos son el propio.
const PROPIO_DE_DIEZ: u64 = 7;

/// Qué hace ahora mismo alguien que está quieto.
#[derive(Debug, Clone, PartialEq)]
pub struct Animador {
    azar: u64,
    /// El gesto en curso (índice en `Hoja::gestos`) y lo que lleva.
    gesto: Option<(usize, f32)>,
    /// Por dónde va el bucle de base.
    fase: f32,
    /// Segundos que faltan para el próximo gesto.
    falta: f32,
}

impl Animador {
    /// Cada personaje con su semilla: empieza el bucle en un punto distinto
    /// y hace sus gestos a su aire.
    pub fn nuevo(semilla: u64, hoja: &Hoja) -> Self {
        let mut a = Animador {
            azar: semilla.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1,
            gesto: None,
            fase: 0.0,
            falta: 0.0,
        };
        a.fase = a.tirar() * hoja.base.duracion();
        a.falta = a.entre(ESPERA);
        a
    }

    fn tirar(&mut self) -> f32 {
        // xorshift64: de sobra para repartir gestos.
        self.azar ^= self.azar << 13;
        self.azar ^= self.azar >> 7;
        self.azar ^= self.azar << 17;
        (self.azar >> 40) as f32 / (1u64 << 24) as f32
    }

    fn entre(&mut self, (de, a): (f32, f32)) -> f32 {
        de + self.tirar() * (a - de)
    }

    /// Pasan `dt` segundos.
    pub fn avanzar(&mut self, hoja: &Hoja, dt: f32) {
        if let Some((g, t)) = &mut self.gesto {
            *t += dt;
            if *t >= hoja.gestos[*g].duracion() {
                // El gesto acaba en la pose de reposo: se vuelve a respirar
                // desde el principio, sin salto, y se espera al siguiente.
                self.gesto = None;
                self.fase = 0.0;
                self.falta = self.entre(ESPERA);
            }
            return;
        }
        self.fase = (self.fase + dt) % hoja.base.duracion();
        self.falta -= dt;
        if self.falta <= 0.0 && !hoja.gestos.is_empty() {
            self.hacer(hoja, None);
        }
    }

    /// Empieza un gesto ya (el que se pida o uno al azar), si no hay otro
    /// en curso.
    pub fn hacer(&mut self, hoja: &Hoja, cual: Option<usize>) {
        if self.gesto.is_some() || hoja.gestos.is_empty() {
            return;
        }
        let propio = (self.tirar() * 10.0) as u64 % 10 < PROPIO_DE_DIEZ;
        let g = match cual {
            Some(g) => g.min(hoja.gestos.len() - 1),
            None if propio || hoja.gestos.len() == 1 => 0,
            None => {
                1 + (self.tirar() * (hoja.gestos.len() - 1) as f32) as usize
                    % (hoja.gestos.len() - 1)
            }
        };
        self.gesto = Some((g, 0.0));
    }

    /// La tira (0 = base) y el fotograma que tocan.
    pub fn cuadro(&self, hoja: &Hoja) -> (usize, usize) {
        match self.gesto {
            Some((g, t)) => (g + 1, hoja.gestos[g].fotograma(t)),
            None => (0, hoja.base.fotograma(self.fase)),
        }
    }

    /// Acaba de hacer otra cosa: vuelve a respirar desde el principio y
    /// tarda en hacer un gesto suyo.
    pub fn descansar(&mut self) {
        self.gesto = None;
        self.fase = 0.0;
        self.falta = self.entre(ESPERA);
    }

    pub fn en_gesto(&self) -> bool {
        self.gesto.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn de_arte(quien: &str) -> Reposo {
        let ruta = format!(
            "{}/../../assets/arte/personajes/{quien}/reposo/reposo.ron",
            env!("CARGO_MANIFEST_DIR")
        );
        Reposo::leer(&std::fs::read_to_string(ruta).unwrap()).unwrap()
    }

    const ELENCO: [&str; 10] = [
        "narrador", "clara", "ari", "joel", "edda", "orla", "mara", "ilse", "emil", "bruno",
    ];

    #[test]
    fn se_leen_las_hojas_de_arte_con_bucle_y_gestos_en_las_dos_vistas() {
        for quien in ELENCO {
            let r = de_arte(quien);
            assert_eq!(r.personaje, quien);
            for vista in ["perfil", "cenital"] {
                let h = r.hoja(vista).unwrap_or_else(|| panic!("{quien} {vista}"));
                assert!(h.base.bucle);
                assert!(h.gestos.len() >= 2, "{quien} {vista}");
                assert!(h.gestos.iter().all(|g| !g.bucle));
            }
        }
        // Clara siempre lleva a Noa: su base es mecer.
        assert_eq!(
            de_arte("clara").hoja("perfil").unwrap().base.nombre,
            "mecer_a_compas"
        );
        assert_eq!(
            de_arte("joel").hoja("perfil").unwrap().gestos[0].nombre,
            "nudo"
        );
    }

    #[test]
    fn los_secretos_de_arte_traen_su_pieza_y_el_perro_su_vida() {
        let ruta = format!(
            "{}/../../assets/arte/secretos/secretos.ron",
            env!("CARGO_MANIFEST_DIR")
        );
        let s = Secretos::leer(&std::fs::read_to_string(ruta).unwrap()).unwrap();
        for id in ["cordel_de_otro", "rincon_del_perro", "vaso_boca_arriba"] {
            assert!(s.pieza(id).is_some(), "{id}");
        }
        let perro = s.vida("rincon_del_perro").unwrap();
        assert!(perro.base.bucle && perro.base.fotogramas == 8);
        assert_eq!(perro.gestos.len(), 1);
        assert!(s.vida("cordel_de_otro").is_none());
        // Una tira no se confunde con el dibujo fijo.
        assert_eq!(s.pieza("rincon_del_perro_perro_oreja"), None);
    }

    #[test]
    fn una_hoja_con_duraciones_de_menos_no_se_acepta() {
        let mal = r#"Reposo(personaje: "x", anims: [Anim(nombre: "respirar", vista: "perfil", archivo: "a.png", fotogramas: 3, ancho: 1, alto: 1, ancla: (0, 0), bucle: true, dur: [0.5, 0.5])])"#;
        assert!(Reposo::leer(mal).unwrap_err().contains("3 fotogramas"));
    }

    #[test]
    fn dos_que_respiran_no_van_a_la_vez() {
        let h = de_arte("edda").hoja("cenital").unwrap();
        let fases: Vec<_> = (1..=12).map(|s| Animador::nuevo(s, &h).fase).collect();
        let mut distintas = fases.clone();
        distintas.sort_by(f32::total_cmp);
        distintas.dedup_by(|a, b| (*a - *b).abs() < 0.05);
        assert!(distintas.len() >= 10, "{fases:?}");
    }

    #[test]
    fn hay_un_gesto_cada_ocho_a_veinte_segundos_y_nunca_dos_seguidos() {
        let h = de_arte("joel").hoja("perfil").unwrap();
        let mut a = Animador::nuevo(7, &h);
        let dt = 0.05;
        let (mut quieto, mut gestos, mut propios) = (0.0f32, 0, 0);
        let mut antes = false;
        for _ in 0..(3600.0 / dt) as usize {
            a.avanzar(&h, dt);
            let (tira, cuadro) = a.cuadro(&h);
            assert!(cuadro < h.tira(tira).fotogramas);
            if a.en_gesto() && !antes {
                assert!(
                    quieto >= ESPERA.0 - dt && quieto <= ESPERA.1 + dt,
                    "{quieto}"
                );
                gestos += 1;
                propios += usize::from(tira == 1);
                quieto = 0.0;
            } else if !a.en_gesto() {
                quieto += dt;
            }
            antes = a.en_gesto();
        }
        assert!(gestos > 150, "{gestos}");
        // El propio (el nudo) sale más que el secundario, pero no siempre.
        assert!(
            propios * 2 > gestos && propios < gestos,
            "{propios}/{gestos}"
        );
    }

    #[test]
    fn el_gesto_empieza_y_acaba_en_su_primer_y_ultimo_fotograma() {
        let h = de_arte("narrador").hoja("perfil").unwrap();
        let mut a = Animador::nuevo(3, &h);
        a.hacer(&h, Some(0));
        assert_eq!(a.cuadro(&h), (1, 0));
        let largo = h.gestos[0].duracion();
        a.avanzar(&h, largo - 0.01);
        assert_eq!(a.cuadro(&h), (1, h.gestos[0].fotogramas - 1));
        a.avanzar(&h, 0.02);
        assert_eq!(a.cuadro(&h), (0, 0));
        // Pedir otro mientras hay uno en curso no lo corta.
        a.hacer(&h, Some(1));
        a.hacer(&h, Some(0));
        assert_eq!(a.cuadro(&h).0, 2);
    }
}
