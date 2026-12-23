//! Lo que está de pie en el mapa del Valle: casas, puestos, troncos y matas.
//!
//! Los datos los escribe `tools/arte/relieve.py`. Aquí se decide quién pasa
//! por delante de qué y qué se aclara para no perder a nadie detrás.

use serde::Deserialize;

/// Un dibujo del atlas `volumenes.png`.
#[derive(Debug, Clone, Deserialize)]
pub struct Pieza {
    /// x, y, ancho y alto en el atlas.
    pub rect: (u32, u32, u32, u32),
    /// El punto que pisa, en px del recorte.
    pub ancla: (f32, f32),
    pub escala: f32,
}

/// Una pieza puesta en su sitio del mapa.
#[derive(Debug, Clone, Deserialize)]
pub struct Puesto {
    pub pieza: usize,
    pub sitio: (f32, f32),
    /// La `y` con la que se compara quien pasa: con una mayor, va delante.
    pub orden: f32,
    /// Dónde sale el humo, desde `sitio`.
    pub humo: Option<(f32, f32)>,
    /// ¿Es tan grande que puede esconder a alguien?
    pub tapa: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Volumenes {
    pub piezas: Vec<Pieza>,
    pub puestos: Vec<Puesto>,
}

/// A media figura: lo que hay que ver de alguien para no perderlo.
const MEDIO_CUERPO: f32 = 22.0;

impl Volumenes {
    pub fn leer(texto: &str) -> Result<Volumenes, ron::error::SpannedError> {
        ron::from_str(texto)
    }

    /// El rectángulo que ocupa un puesto en el mapa: x0, y0, x1, y1.
    pub fn caja(&self, p: &Puesto) -> (f32, f32, f32, f32) {
        let pieza = &self.piezas[p.pieza];
        let (x, y) = (
            p.sitio.0 - pieza.ancla.0 * pieza.escala,
            p.sitio.1 - pieza.ancla.1 * pieza.escala,
        );
        (
            x,
            y,
            x + pieza.rect.2 as f32 * pieza.escala,
            y + pieza.rect.3 as f32 * pieza.escala,
        )
    }

    /// ¿Esconde este puesto a quien pisa en ese punto?
    pub fn esconde(&self, p: &Puesto, (x, y): (f32, f32)) -> bool {
        if !p.tapa || p.orden <= y {
            return false;
        }
        let (x0, y0, x1, y1) = self.caja(p);
        let y = y - MEDIO_CUERPO;
        // Los recortes llevan margen: en el borde ya se ve a quien pasa.
        x > x0 + 10.0 && x < x1 - 10.0 && y > y0 + 10.0 && y < y1
    }

    /// ¿Hay algo delante de quien pisa en ese punto?
    pub fn tapado(&self, donde: (f32, f32)) -> bool {
        self.puestos.iter().any(|p| self.esconde(p, donde))
    }

    /// El pie de la casa más cercana a un punto.
    pub fn casa_cerca(&self, (x, y): (f32, f32)) -> Option<(f32, f32)> {
        self.puestos
            .iter()
            .filter(|p| p.humo.is_some())
            .map(|p| (p.sitio.0, p.orden + 6.0))
            .min_by(|a, b| {
                (a.0 - x)
                    .hypot(a.1 - y)
                    .total_cmp(&(b.0 - x).hypot(b.1 - y))
            })
    }
}

/// La piedra del mirador levanta a quien se sube: cuánto, en px del mapa.
/// Es la misma cuesta que pinta `relieve.py` (`altura_de_la_piedra`).
pub fn alza_en((x, y): (f32, f32)) -> f32 {
    const ALTO: f32 = 30.0;
    let d = ((x - 1440.0) / 150.0).hypot((y - 1500.0) / 120.0);
    let k = ((1.10 - d) / 0.30).clamp(0.0, 1.0);
    ALTO * k * k * (3.0 - 2.0 * k)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn volumenes() -> Volumenes {
        Volumenes::leer(include_str!("../../../assets/mapas/valle_c0/volumenes.ron")).unwrap()
    }

    #[test]
    fn cada_puesto_usa_una_pieza_que_existe_y_cae_en_el_mapa() {
        let v = volumenes();
        assert!(v.puestos.len() > 100);
        for p in &v.puestos {
            assert!(p.pieza < v.piezas.len());
            assert!((0.0..=4096.0).contains(&p.sitio.0), "{p:?}");
            // Una casa de la orilla sur puede tener el pie fuera del papel.
            assert!((0.0..=2620.0).contains(&p.orden), "{p:?}");
        }
    }

    #[test]
    fn una_casa_esconde_a_quien_pasa_por_detras_y_no_por_delante() {
        let v = volumenes();
        let casa = v.puestos.iter().find(|p| p.humo.is_some()).unwrap();
        let (_, y0, _, _) = v.caja(casa);
        assert!(v.esconde(casa, (casa.sitio.0, (y0 + casa.orden) / 2.0 + 22.0)));
        assert!(!v.esconde(casa, (casa.sitio.0, casa.orden + 4.0)));
        assert!(!v.esconde(casa, (casa.sitio.0, y0 - 10.0)));
    }

    #[test]
    fn la_piedra_del_mirador_se_sube_poco_a_poco() {
        assert_eq!(alza_en((1440.0, 1500.0)), 30.0);
        assert_eq!(alza_en((1700.0, 1500.0)), 0.0);
        let mut antes = 0.0;
        for x in (1440..1620).rev() {
            let a = alza_en((x as f32, 1500.0));
            assert!(a >= antes && a - antes < 1.5);
            antes = a;
        }
    }
}
