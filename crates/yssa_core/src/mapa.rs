//! El mapa del Valle: zonas, colisiones y rincones.
//!
//! Los datos los pinta arte (`assets/mapas/valle_c0/`). Las coordenadas son las
//! de sus capas: píxeles, con el origen arriba a la izquierda y la `y` hacia
//! abajo. La rejilla la genera `tools/mapa_a_juego.py`.

use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct MapaValle {
    pub tamano: (u32, u32),
    pub mm_por_px: f32,
    pub zonas: Vec<Zona>,
    pub rutas: Vec<Ruta>,
    pub capas: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Zona {
    pub id: String,
    pub nombre: String,
    pub forma: Forma,
    pub color: (u8, u8, u8),
    pub nota: String,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq)]
pub enum Forma {
    Rect {
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
    },
    Elipse {
        cx: f32,
        cy: f32,
        rx: f32,
        ry: f32,
    },
    /// Todo lo que no es otra zona.
    Fondo,
}

impl Forma {
    fn area(self) -> f32 {
        match self {
            Forma::Rect { x0, y0, x1, y1 } => (x1 - x0).abs() * (y1 - y0).abs(),
            Forma::Elipse { rx, ry, .. } => std::f32::consts::PI * rx * ry,
            Forma::Fondo => f32::INFINITY,
        }
    }

    /// Un punto representativo de la zona, si tiene forma.
    pub fn centro(self) -> Option<(f32, f32)> {
        match self {
            Forma::Rect { x0, y0, x1, y1 } => Some(((x0 + x1) / 2.0, (y0 + y1) / 2.0)),
            Forma::Elipse { cx, cy, .. } => Some((cx, cy)),
            Forma::Fondo => None,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Ruta {
    pub id: String,
    pub nombre: String,
    pub puntos: Vec<(f32, f32)>,
    pub nota: String,
}

/// Un rincón que se descubre acercándose a él.
#[derive(Debug, Clone, Deserialize)]
pub struct Rincon {
    pub id: String,
    pub nombre: String,
    pub pos: (f32, f32),
    pub zona: String,
    pub que: String,
    pub ruta: Option<String>,
}

pub fn leer_zonas(texto: &str) -> Result<MapaValle, ron::error::SpannedError> {
    ron::from_str(texto)
}

pub fn leer_rincones(texto: &str) -> Result<Vec<Rincon>, ron::error::SpannedError> {
    ron::from_str(texto)
}

/// El mapa listo para consultar: qué zona hay en un punto y si se puede pisar.
#[derive(Debug, Clone)]
pub struct Mapa {
    pub datos: MapaValle,
    pub rincones: Vec<Rincon>,
    /// Lado de la celda de la rejilla, en px.
    celda: f32,
    columnas: usize,
    filas: usize,
    /// Dos bytes por celda: zona (índice + 1; 0 = ninguna) y caminable.
    rejilla: Vec<u8>,
}

/// Distancia, en px, a la que una zona cercana ya cuenta: el radio generoso.
pub const RADIO_GENEROSO: f32 = 28.0;
/// Distancia a la que se alcanza un rincón.
pub const ALCANCE_RINCON: f32 = 110.0;

impl Mapa {
    pub fn nuevo(
        datos: MapaValle,
        rincones: Vec<Rincon>,
        celda: u32,
        rejilla: Vec<u8>,
    ) -> Result<Mapa, String> {
        let columnas = (datos.tamano.0 / celda) as usize;
        let filas = (datos.tamano.1 / celda) as usize;
        if rejilla.len() != columnas * filas * 2 {
            return Err(format!(
                "la rejilla mide {} bytes y debería medir {}",
                rejilla.len(),
                columnas * filas * 2
            ));
        }
        Ok(Mapa {
            datos,
            rincones,
            celda: celda as f32,
            columnas,
            filas,
            rejilla,
        })
    }

    fn celda_en(&self, x: f32, y: f32) -> Option<usize> {
        if !(x.is_finite() && y.is_finite()) || x < 0.0 || y < 0.0 {
            return None;
        }
        let (c, f) = ((x / self.celda) as usize, (y / self.celda) as usize);
        (c < self.columnas && f < self.filas).then_some((f * self.columnas + c) * 2)
    }

    fn zona_exacta(&self, x: f32, y: f32) -> Option<&Zona> {
        let i = self.celda_en(x, y)?;
        match self.rejilla[i] {
            0 => None,
            n => self.datos.zonas.get(n as usize - 1),
        }
    }

    /// La zona de un punto. Si el punto cae en el fondo o en ninguna, una zona
    /// con forma a menos del radio generoso también cuenta; entre varias gana
    /// la más pequeña (un cuarto dentro de una casa).
    pub fn zona_en(&self, x: f32, y: f32) -> Option<&Zona> {
        // Fuera del mapa no hay zona, por cerca que quede una.
        self.celda_en(x, y)?;
        let aqui = self.zona_exacta(x, y);
        if aqui.is_some_and(|z| z.forma != Forma::Fondo) {
            return aqui;
        }
        let mut mejor: Option<&Zona> = None;
        for k in 0..8 {
            let a = k as f32 * std::f32::consts::FRAC_PI_4;
            let (px, py) = (x + a.cos() * RADIO_GENEROSO, y + a.sin() * RADIO_GENEROSO);
            if let Some(z) = self.zona_exacta(px, py).filter(|z| z.forma != Forma::Fondo)
                && mejor.is_none_or(|m| z.forma.area() < m.forma.area())
            {
                mejor = Some(z);
            }
        }
        mejor.or(aqui)
    }

    /// ¿Se puede pisar? Fuera del mapa, no.
    pub fn caminable(&self, x: f32, y: f32) -> bool {
        self.celda_en(x, y)
            .is_some_and(|i| self.rejilla[i + 1] != 0)
    }

    /// El punto caminable más cercano a uno dado (por ejemplo, la puerta de una casa).
    pub fn caminable_cerca(&self, x: f32, y: f32) -> (f32, f32) {
        if self.caminable(x, y) {
            return (x, y);
        }
        for radio in 1..200 {
            let r = radio as f32 * self.celda;
            for k in 0..(8 * radio) {
                let a = k as f32 / (8 * radio) as f32 * std::f32::consts::TAU;
                let (px, py) = (x + a.cos() * r, y + a.sin() * r);
                if self.caminable(px, py) {
                    return (px, py);
                }
            }
        }
        (x, y)
    }

    /// ¿Se puede ir andando de un punto a otro? Recorre la rejilla celda a
    /// celda, sin diagonales, que es como se mueve quien camina.
    pub fn conectados(&self, desde: (f32, f32), hasta: (f32, f32)) -> bool {
        let (Some(a), Some(b)) = (
            self.celda_en(desde.0, desde.1),
            self.celda_en(hasta.0, hasta.1),
        ) else {
            return false;
        };
        let (a, b) = (a / 2, b / 2);
        let libre = |i: usize| self.rejilla[i * 2 + 1] != 0;
        if !libre(a) || !libre(b) {
            return false;
        }
        let mut visto = vec![false; self.columnas * self.filas];
        let mut cola = std::collections::VecDeque::from([a]);
        visto[a] = true;
        while let Some(i) = cola.pop_front() {
            if i == b {
                return true;
            }
            let (c, f) = (i % self.columnas, i / self.columnas);
            let mut probar = |c: usize, f: usize| {
                let j = f * self.columnas + c;
                if !visto[j] && libre(j) {
                    visto[j] = true;
                    cola.push_back(j);
                }
            };
            if c > 0 {
                probar(c - 1, f);
            }
            if c + 1 < self.columnas {
                probar(c + 1, f);
            }
            if f > 0 {
                probar(c, f - 1);
            }
            if f + 1 < self.filas {
                probar(c, f + 1);
            }
        }
        false
    }

    pub fn nombre_de_zona<'a>(&'a self, id: &'a str) -> &'a str {
        self.datos
            .zonas
            .iter()
            .find(|z| z.id == id)
            .map(|z| z.nombre.as_str())
            .unwrap_or(id)
    }

    pub fn rincon(&self, id: &str) -> Option<&Rincon> {
        self.rincones.iter().find(|r| r.id == id)
    }

    /// ¿Está el punto lo bastante cerca del rincón como para descubrirlo?
    pub fn alcanza_rincon(&self, id: &str, x: f32, y: f32) -> bool {
        self.rincon(id).is_some_and(|r| {
            let (dx, dy) = (r.pos.0 - x, r.pos.1 - y);
            dx * dx + dy * dy <= ALCANCE_RINCON * ALCANCE_RINCON
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Mapa de 80×40 px con celdas de 8: una casa (elipse) dentro de un barrio
    /// (rect), fondo al oriente y una franja bloqueada.
    fn mapa() -> Mapa {
        let datos = leer_zonas(
            r#"MapaValle(tamano: (80, 40), mm_por_px: 0.2, zonas: [
                Zona(id: "barrio", nombre: "El barrio", forma: Rect(x0: 0, y0: 0, x1: 32, y1: 40), color: (1, 2, 3), nota: ""),
                Zona(id: "casa", nombre: "La casa", forma: Elipse(cx: 12, cy: 12, rx: 8, ry: 8), color: (4, 5, 6), nota: ""),
                Zona(id: "salon", nombre: "Salón", forma: Fondo, color: (40, 40, 40), nota: ""),
            ], rutas: [], capas: [])"#,
        )
        .unwrap();
        let rincones = leer_rincones(
            r#"[Rincon(id: "nudo", nombre: "El nudo", pos: (60, 20), zona: "salon", que: "Un remolino.", ruta: None)]"#,
        )
        .unwrap();
        let (columnas, filas) = (10, 5);
        let mut rejilla = vec![0u8; columnas * filas * 2];
        for f in 0..filas {
            for c in 0..columnas {
                let i = (f * columnas + c) * 2;
                rejilla[i] = match (c, f) {
                    (1, 1) => 2,     // la casa
                    (0..=3, _) => 1, // el barrio
                    (4, _) => 0,     // tierra de nadie
                    _ => 3,          // el salón
                };
                rejilla[i + 1] = u8::from(c != 7); // una grieta sin cruce
            }
        }
        Mapa::nuevo(datos, rincones, 8, rejilla).unwrap()
    }

    #[test]
    fn la_zona_sale_de_la_rejilla() {
        let m = mapa();
        assert_eq!(m.zona_en(12.0, 12.0).unwrap().id, "casa");
        assert_eq!(m.zona_en(28.0, 36.0).unwrap().id, "barrio");
        assert_eq!(m.zona_en(76.0, 20.0).unwrap().id, "salon");
        assert!(m.zona_en(-5.0, 3.0).is_none());
        assert!(m.zona_en(f32::NAN, 3.0).is_none());
    }

    #[test]
    fn cerca_de_una_zona_ya_cuenta_y_gana_la_mas_pequena() {
        let m = mapa();
        // En tierra de nadie, pero a un paso del barrio.
        assert_eq!(m.zona_en(36.0, 36.0).unwrap().id, "barrio");
        // En el salón, pegado al barrio: gana la zona con forma.
        assert_eq!(m.zona_en(44.0, 36.0).unwrap().id, "barrio");
        // Lejos de todo sigue siendo el salón.
        assert_eq!(m.zona_en(76.0, 36.0).unwrap().id, "salon");
    }

    #[test]
    fn las_colisiones_y_el_punto_libre_mas_cercano() {
        let m = mapa();
        assert!(m.caminable(4.0, 4.0));
        assert!(!m.caminable(60.0, 4.0));
        assert!(!m.caminable(500.0, 4.0));
        let (x, y) = m.caminable_cerca(60.0, 20.0);
        assert!(m.caminable(x, y));
        assert!((x - 60.0).abs() <= 16.0 && (y - 20.0).abs() <= 16.0);
    }

    #[test]
    fn los_rincones_se_alcanzan_de_cerca() {
        let m = mapa();
        assert!(m.alcanza_rincon("nudo", 70.0, 20.0));
        assert!(!m.alcanza_rincon("nudo", 60.0, 20.0 + ALCANCE_RINCON + 1.0));
        assert!(!m.alcanza_rincon("no_existe", 60.0, 20.0));
    }

    #[test]
    fn la_rejilla_debe_medir_lo_que_dice_el_mapa() {
        let m = mapa();
        assert!(Mapa::nuevo(m.datos, vec![], 8, vec![0; 3]).is_err());
    }

    /// El mapa real del repositorio: carga, y toda zona con forma se puede pisar
    /// en algún punto cercano a su centro.
    #[test]
    fn el_mapa_del_repositorio_carga() {
        let carpeta =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/mapas/valle_c0");
        let (Ok(z), Ok(r), Ok(b)) = (
            std::fs::read_to_string(carpeta.join("zonas.ron")),
            std::fs::read_to_string(carpeta.join("rincones.ron")),
            std::fs::read(carpeta.join("rejilla.bin")),
        ) else {
            return;
        };
        let m = Mapa::nuevo(leer_zonas(&z).unwrap(), leer_rincones(&r).unwrap(), 8, b).unwrap();
        for zona in &m.datos.zonas {
            let Some((x, y)) = zona.forma.centro() else {
                continue;
            };
            let (px, py) = m.caminable_cerca(x, y);
            let d = ((px - x).powi(2) + (py - y).powi(2)).sqrt();
            assert!(
                d < 260.0,
                "{}: el punto libre más cercano está a {d} px",
                zona.id
            );
            // En el centro está la propia zona o una más pequeña que vive dentro
            // (el mirador sobre la piedra del lindero).
            let en_centro = m.zona_en(x, y).expect("el centro debe tener zona");
            assert!(
                en_centro.id == zona.id || en_centro.forma.area() < zona.forma.area(),
                "el centro de {} cae en {}",
                zona.id,
                en_centro.id
            );
        }
        for rincon in &m.rincones {
            assert!(
                m.datos.zonas.iter().any(|z| z.id == rincon.zona),
                "{}",
                rincon.id
            );
        }
    }
}
