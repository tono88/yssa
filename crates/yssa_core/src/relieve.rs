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

/// La luz del día sobre el Valle: hacia dónde caen las sombras y cuánto
/// se ven.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sol {
    /// Lo que se corre la sombra por cada px de alto de lo que la echa, en
    /// px del mapa (x a la derecha, y hacia abajo).
    pub sombra: (f32, f32),
    /// 0 de noche, 1 a pleno día.
    pub fuerza: f32,
}

const AMANECE: f32 = 6.0;
const ANOCHECE: f32 = 20.0;

/// La luz entra por oriente y se va por poniente: por la mañana las sombras
/// caen largas hacia el poniente, a mediodía son cortas y por la tarde se
/// alargan hacia el oriente.
pub fn sol(hora: f32) -> Sol {
    let t = ((hora - AMANECE) / (ANOCHECE - AMANECE)).clamp(0.0, 1.0);
    let de_lado = -(std::f32::consts::PI * t).cos();
    let largo = 0.15 + 0.50 * de_lado.abs().powf(1.5);
    let asoma = |h: f32| (h / 1.2).clamp(0.0, 1.0);
    Sol {
        sombra: (de_lado * largo, 0.34),
        fuerza: asoma(hora - AMANECE).min(asoma(ANOCHECE - hora)),
    }
}

/// De qué color se ve todo a cada hora: lo que multiplica al color de
/// cada cosa. De día, nada; al caer la luz, cálido; de noche, azul oscuro.
pub fn tinte(hora: f32) -> [f32; 3] {
    const NOCHE: [f32; 3] = [0.36, 0.42, 0.72];
    const TARDE: [f32; 3] = [1.0, 0.90, 0.80];
    const DIA: [f32; 3] = [1.0, 1.0, 1.0];
    let paradas = [
        (0.0, NOCHE),
        (5.0, NOCHE),
        (6.5, TARDE),
        (8.0, DIA),
        (17.0, DIA),
        (19.0, TARDE),
        (20.5, NOCHE),
        (24.0, NOCHE),
    ];
    let hora = hora.clamp(0.0, 24.0);
    for par in paradas.windows(2) {
        let ((h0, c0), (h1, c1)) = (par[0], par[1]);
        if hora <= h1 {
            let k = ((hora - h0) / (h1 - h0)).clamp(0.0, 1.0);
            return [0, 1, 2].map(|i| c0[i] + (c1[i] - c0[i]) * k);
        }
    }
    NOCHE
}

/// El velo del cielo a cada hora: color y cuánto tapa. Un poco de ámbar al
/// amanecer y al caer la luz, un resto de azul de noche; de día, nada.
pub fn velo(hora: f32) -> ([f32; 3], f32) {
    const NOCHE: ([f32; 3], f32) = ([0.06, 0.08, 0.26], 0.16);
    const AMBAR: ([f32; 3], f32) = ([1.0, 0.62, 0.34], 0.13);
    const DIA: ([f32; 3], f32) = ([1.0, 0.90, 0.70], 0.0);
    // (hora, color): entre dos, se mezcla.
    let paradas = [
        (0.0, NOCHE),
        (5.0, NOCHE),
        (6.5, AMBAR),
        (8.5, DIA),
        (16.5, DIA),
        (19.0, AMBAR),
        (20.5, NOCHE),
        (24.0, NOCHE),
    ];
    let hora = hora.clamp(0.0, 24.0);
    for par in paradas.windows(2) {
        let ((h0, (c0, a0)), (h1, (c1, a1))) = (par[0], par[1]);
        if hora <= h1 {
            let k = ((hora - h0) / (h1 - h0)).clamp(0.0, 1.0);
            let m = |a: f32, b: f32| a + (b - a) * k;
            return (
                [m(c0[0], c1[0]), m(c0[1], c1[1]), m(c0[2], c1[2])],
                m(a0, a1),
            );
        }
    }
    NOCHE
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

    #[test]
    fn las_sombras_giran_con_el_dia_y_de_noche_no_hay() {
        let (manana, mediodia, tarde) = (sol(8.0), sol(13.0), sol(18.0));
        assert!(manana.sombra.0 < -0.25, "por la mañana caen al poniente");
        assert!(tarde.sombra.0 > 0.25, "por la tarde, al oriente");
        assert!(mediodia.sombra.0.abs() < 0.05 && mediodia.fuerza == 1.0);
        assert_eq!(sol(3.0).fuerza, 0.0);
        assert_eq!(sol(22.0).fuerza, 0.0);
        // Sin saltos de una hora a la siguiente.
        let mut antes = sol(0.0);
        for m in 1..=24 * 60 {
            let ahora = sol(m as f32 / 60.0);
            assert!((ahora.sombra.0 - antes.sombra.0).abs() < 0.01);
            assert!((ahora.fuerza - antes.fuerza).abs() < 0.02);
            antes = ahora;
        }
    }

    #[test]
    fn de_dia_no_hay_velo_y_de_noche_si() {
        assert_eq!(velo(12.0).1, 0.0);
        assert!(velo(23.0).1 > 0.1 && velo(2.0).1 > 0.1);
        assert_eq!(tinte(12.0), [1.0, 1.0, 1.0]);
        assert!(
            tinte(23.0)[0] < 0.5 && tinte(23.0)[2] > tinte(23.0)[0],
            "de noche, azul"
        );
        assert!(tinte(19.0)[0] > tinte(19.0)[2], "al caer la luz, cálido");
        assert!(velo(19.0).0[0] > velo(23.0).0[0], "al caer la luz, ámbar");
        let mut antes = velo(0.0).1;
        for m in 1..=24 * 60 {
            let ahora = velo(m as f32 / 60.0).1;
            assert!((ahora - antes).abs() < 0.01);
            antes = ahora;
        }
    }
}
