//! Manifiesto de la interfaz del diseñador (`assets/arte/interfaz/interfaz.ron`).
//!
//! Son piezas sueltas en mancha de acuarela: aquí solo se lee qué hay, qué
//! archivo toca en cada plataforma y cómo se anima. Pintarlas es cosa del juego.

use std::collections::HashMap;

use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct Fuentes {
    pub normal: String,
    pub cursiva: String,
    pub mano: String,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct Fila {
    pub nombre: String,
    pub fila: u32,
    pub cuadros: u32,
    pub fps: f32,
    pub bucle: bool,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct Animacion {
    pub columnas: u32,
    pub celda: (u32, u32),
    pub filas: Vec<Fila>,
}

impl Animacion {
    pub fn fila(&self, nombre: &str) -> Option<&Fila> {
        self.filas.iter().find(|f| f.nombre == nombre)
    }

    /// Recorte del cuadro que toca a los `t` segundos: (x, y, ancho, alto).
    /// Una animación que no va en bucle se queda en su último cuadro.
    pub fn recorte(&self, nombre: &str, t: f32) -> Option<(u32, u32, u32, u32)> {
        let f = self.fila(nombre)?;
        let paso = (t.max(0.0) * f.fps) as u32;
        let cuadro = if f.bucle {
            paso % f.cuadros.max(1)
        } else {
            paso.min(f.cuadros.saturating_sub(1))
        };
        let (ancho, alto) = self.celda;
        Some((
            (cuadro % self.columnas) * ancho,
            (f.fila + cuadro / self.columnas) * alto,
            ancho,
            alto,
        ))
    }
}

#[derive(Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct Pieza {
    pub grupo: String,
    pub archivo: String,
    pub archivo_2x: Option<String>,
    pub archivo_web: Option<String>,
    pub tam: (u32, u32),
    /// (arriba, derecha, abajo, izquierda), en px a 1x.
    pub nueve_cortes: Option<(u32, u32, u32, u32)>,
    pub pivote: Option<(f32, f32)>,
    pub ancla: Option<(f32, f32)>,
    pub areas: HashMap<String, (u32, u32, u32, u32)>,
    pub medidas: HashMap<String, f32>,
    pub animacion: Option<Animacion>,
}

impl Pieza {
    /// El archivo que se carga: en la web, el ligero si lo hay; el de 2x
    /// nunca viaja a la web.
    pub fn archivo_para(&self, web: bool) -> &str {
        match (&self.archivo_web, web) {
            (Some(ligero), true) => ligero,
            _ => &self.archivo,
        }
    }
}

#[derive(Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct Interfaz {
    pub version: String,
    pub referencia: (u32, u32),
    pub fuentes: Fuentes,
    pub colores: HashMap<String, String>,
    pub piezas: HashMap<String, Pieza>,
}

pub fn leer(texto: &str) -> Result<Interfaz, String> {
    ron::from_str(texto).map_err(|e| format!("interfaz.ron: {e}"))
}

impl Interfaz {
    pub fn pieza(&self, id: &str) -> Option<&Pieza> {
        self.piezas.get(id)
    }

    /// Un color del manifiesto («#rrggbb») como tres valores de 0 a 1.
    pub fn color(&self, nombre: &str) -> Option<(f32, f32, f32)> {
        let hex = self.colores.get(nombre)?.strip_prefix('#')?;
        let canal = |i: usize| {
            u8::from_str_radix(hex.get(i..i + 2)?, 16)
                .ok()
                .map(|v| v as f32 / 255.0)
        };
        Some((canal(0)?, canal(2)?, canal(4)?))
    }
}

/// En qué punto de la semana está el Valle, de 0 a 1: una vuelta de la luz
/// en el reloj del diseñador. Sin cifras: solo el giro.
pub fn giro_de_la_semana(dia: u32, hora: u32, minuto: u32) -> f32 {
    (dia as f32 + (hora as f32 + minuto as f32 / 60.0) / 24.0) / 7.0
}

#[cfg(test)]
mod tests {
    use super::*;

    const MANIFIESTO: &str = include_str!("../../../assets/arte/interfaz/interfaz.ron");

    #[test]
    fn el_manifiesto_del_disenador_se_lee_entero() {
        let i = leer(MANIFIESTO).unwrap();
        assert_eq!(i.referencia, (1920, 1080));
        assert!(i.piezas.len() >= 68);
        assert!(
            i.pieza("globo_dialogo")
                .unwrap()
                .areas
                .contains_key("nombre")
        );
        assert_eq!(i.fuentes.mano, "Caveat-Medium.ttf");
        let cuaderno = i.pieza("cuaderno_doble").unwrap();
        assert!(cuaderno.areas.contains_key("fichas") && cuaderno.areas.contains_key("notas"));
        let (r, g, b) = i.color("tinta").unwrap();
        assert!(r > g && g > b, "tinta sepia");
    }

    #[test]
    fn todo_archivo_del_manifiesto_esta_en_assets() {
        let i = leer(MANIFIESTO).unwrap();
        let raiz = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/arte/interfaz/");
        for (id, p) in &i.piezas {
            for web in [false, true] {
                let ruta = format!("{raiz}{}", p.archivo_para(web));
                assert!(std::path::Path::new(&ruta).exists(), "{id}: falta {ruta}");
            }
        }
    }

    #[test]
    fn en_la_web_se_carga_el_archivo_ligero() {
        let i = leer(MANIFIESTO).unwrap();
        let p = i.pieza("cuaderno_doble").unwrap();
        assert!(p.archivo_para(true).ends_with("_web.png"));
        assert!(!p.archivo_para(false).contains("_web"));
        assert_eq!(
            i.pieza("pastilla_tecla").unwrap().archivo_para(true),
            "camara/pastilla_tecla.png"
        );
    }

    #[test]
    fn las_animaciones_dan_su_recorte() {
        let i = leer(MANIFIESTO).unwrap();
        let a = i
            .pieza("indicador_camara")
            .unwrap()
            .animacion
            .as_ref()
            .unwrap();
        assert_eq!(a.recorte("lejos", 0.0), Some((0, 0, 128, 128)));
        // «lista» va a 7 cuadros por segundo, en la tercera fila, y en bucle.
        assert_eq!(a.recorte("lista", 0.2), Some((128, 256, 128, 128)));
        assert_eq!(
            a.recorte("lista", 4.0 / 7.0 + 0.01),
            Some((0, 256, 128, 128))
        );
        let r = i
            .pieza("retrato_narrador")
            .unwrap()
            .animacion
            .as_ref()
            .unwrap();
        let gesto = &r.filas[1];
        assert!(!gesto.bucle);
        // Un gesto que no va en bucle se queda en su último cuadro.
        let ultimo = r.recorte(&gesto.nombre, 99.0).unwrap();
        assert_eq!(ultimo.0, (gesto.cuadros - 1) * r.celda.0);
    }

    #[test]
    fn la_luz_da_una_vuelta_por_semana() {
        assert_eq!(giro_de_la_semana(0, 0, 0), 0.0);
        assert!((giro_de_la_semana(3, 12, 0) - 0.5).abs() < 1e-6);
        assert!(giro_de_la_semana(6, 23, 59) < 1.0);
    }
}
