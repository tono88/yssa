//! El paso de quien anda: que las piernas vayan con lo que se avanza.
//!
//! El cuadro del paso sale de lo andado, no del reloj: quien arranca da
//! pasos cortos, quien frena los acaba, y quien empuja un muro no patalea.
//! Sirve igual para una hoja con cuatro cuadros de paso que con ocho.

use bevy::math::UVec2;

/// Las hojas de perfil del elenco (`<id>_perfil_hoja12_200x300.png`): de
/// pie, ocho tiempos de paso, el salto y dos de trepar.
pub(crate) const CELDAS_DE_LA_HOJA: u32 = 12;
pub(crate) const TIEMPOS_DEL_PASO: usize = 8;

/// Lo que tarda el narrador en coger el paso y en soltarlo, en segundos.
const ARRANQUE_S: f32 = 0.16;
const FRENADA_S: f32 = 0.11;
/// Lo más que se echa hacia delante andando, y en una zancada, en radianes.
const ECHADO_AL_ANDAR: f32 = 0.045;
const ECHADO_EN_ZANCADA: f32 = 0.17;

/// El cuadro del paso (de 0 a `tiempos` - 1) con lo que se lleva andado.
/// `ciclo` es lo que se avanza en un paso entero, los dos pies.
pub(crate) fn cuadro_del_paso(andado: f32, ciclo: f32, tiempos: usize) -> usize {
    ((andado / ciclo).rem_euclid(1.0) * tiempos as f32) as usize % tiempos
}

/// Las veces que se ha apoyado un pie: dos por paso entero.
pub(crate) fn pisadas(andado: f32, ciclo: f32) -> u32 {
    (andado / (ciclo / 2.0)) as u32
}

/// El brío (de 0 a 1) un instante después: sube mientras se quiere andar
/// y baja al soltar, más deprisa de lo que subió.
pub(crate) fn brio(ahora: f32, quiere: bool, dt: f32) -> f32 {
    if quiere {
        (ahora + dt / ARRANQUE_S).min(1.0)
    } else {
        (ahora - dt / FRENADA_S).max(0.0)
    }
}

/// Cuánto se echa el cuerpo hacia donde va, en radianes: nada quieto, un
/// poco andando (`paso` de 0 a 1) y bastante en plena zancada.
pub(crate) fn echado(paso: f32, en_zancada: bool) -> f32 {
    if en_zancada {
        ECHADO_EN_ZANCADA
    } else {
        ECHADO_AL_ANDAR * paso.clamp(0.0, 1.0)
    }
}

/// Cuánto se encoge (menos de 1) quien acaba de caer de pie: `desde` son
/// los segundos que hace que tocó el suelo.
pub(crate) fn encogido(desde: f32) -> f32 {
    const DURA: f32 = 0.16;
    if !(0.0..DURA).contains(&desde) {
        return 1.0;
    }
    let t = desde / DURA;
    1.0 - 0.09 * (1.0 - t) * (1.0 - t)
}

/// Desde dónde se ve a quien anda por el mapa: el orden es el de las filas
/// de su hoja de andar (`<id>_andar_200x300.png`).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum Vista {
    /// De lado, mirando a la derecha.
    Perfil,
    /// Viene hacia quien mira: baja por el mapa. Así se está al empezar.
    #[default]
    Frente,
    /// Se aleja: sube por el mapa.
    Espaldas,
    /// Baja en diagonal, hacia la derecha.
    DiagonalDeFrente,
    /// Sube en diagonal, hacia la derecha.
    DiagonalDeEspaldas,
}

impl Vista {
    pub(crate) const TODAS: [Vista; 5] = [
        Vista::Perfil,
        Vista::Frente,
        Vista::Espaldas,
        Vista::DiagonalDeFrente,
        Vista::DiagonalDeEspaldas,
    ];

    pub(crate) fn fila(self) -> usize {
        self as usize
    }

    /// Las vistas de lado se dan la vuelta en espejo; de frente y de
    /// espaldas, no (lo que se lleva en una mano no cambia de mano).
    fn tiene_lado(self) -> bool {
        !matches!(self, Vista::Frente | Vista::Espaldas)
    }
}

/// Las hojas de andar llevan una fila por vista y, en cada una, el de pie
/// y los ocho tiempos del paso.
pub(crate) const COLUMNAS_DE_ANDAR: u32 = 1 + TIEMPOS_DEL_PASO as u32;
pub(crate) const FILAS_DE_ANDAR: u32 = Vista::TODAS.len() as u32;

/// Quiénes tienen ya la hoja de andar con todas las vistas. Los demás
/// andan con su hoja de perfil, mirando a un lado o al otro.
pub(crate) const CON_TODAS_LAS_VISTAS: &[&str] = &[
    "narrador", "clara", "ari", "joel", "bruno", "edda", "emil", "ilse", "orla", "mara", "tilda",
    "nils", "signe", "ciro", "otto", "alma", "lasse", "rufo", "dagna", "runa", "hugo", "marit",
    "anselmo", "frida",
];

/// Los vecinos de los barrios (`assets/progresion/vecinos.ron`). Son muchos
/// y sus hojas van a menos tamaño, para que quepan en memoria.
pub(crate) const VECINOS: [&str; 14] = [
    "tilda", "nils", "signe", "ciro", "otto", "alma", "lasse", "rufo", "dagna", "runa", "hugo",
    "marit", "anselmo", "frida",
];

/// Lo que mide cada celda de la hoja de andar de alguien.
pub(crate) fn medida_de_la_celda(quien: &str) -> UVec2 {
    if VECINOS.contains(&quien) {
        UVec2::new(160, 240)
    } else {
        crate::vecindario::HOJA_DE_ANDAR
    }
}

pub(crate) fn tiene_todas_las_vistas(quien: &str) -> bool {
    CON_TODAS_LAS_VISTAS.contains(&quien)
}

/// La carpeta de los dibujos de perfil de cada cual, dentro de `assets`.
fn carpeta_de(quien: &str) -> String {
    if quien == "narrador" {
        "arte/valle/narrador_perfil".to_string()
    } else {
        format!("arte/valle/elenco_perfil/{quien}")
    }
}

/// La hoja con la que anda alguien por el mapa: dónde está y cuántas
/// columnas y filas tiene.
pub(crate) fn hoja_de(quien: &str) -> (String, u32, u32) {
    let carpeta = carpeta_de(quien);
    if tiene_todas_las_vistas(quien) {
        let UVec2 { x, y } = medida_de_la_celda(quien);
        (
            format!("{carpeta}/{quien}_andar_{x}x{y}.png"),
            COLUMNAS_DE_ANDAR,
            FILAS_DE_ANDAR,
        )
    } else {
        (
            format!("{carpeta}/{quien}_perfil_hoja12_200x300.png"),
            CELDAS_DE_LA_HOJA,
            1,
        )
    }
}

/// La celda de la hoja de alguien: `cuadro` es 0 de pie y de 1 a 8 el paso.
pub(crate) fn celda(quien: &str, vista: Vista, cuadro: usize) -> usize {
    if tiene_todas_las_vistas(quien) {
        vista.fila() * COLUMNAS_DE_ANDAR as usize + cuadro
    } else {
        cuadro
    }
}

/// Cómo se ve a quien va hacia `rumbo` (x a la derecha, y hacia arriba de
/// la pantalla): la vista y si es en espejo. Ocho rumbos, de 45° cada uno.
pub(crate) fn vista_hacia(rumbo: (f32, f32)) -> Option<(Vista, bool)> {
    let (x, y) = rumbo;
    if x.hypot(y) < 1e-4 {
        return None;
    }
    let octante = (y.atan2(x) / std::f32::consts::FRAC_PI_4).round() as i32;
    Some(match octante.rem_euclid(8) {
        0 => (Vista::Perfil, false),
        1 => (Vista::DiagonalDeEspaldas, false),
        2 => (Vista::Espaldas, false),
        3 => (Vista::DiagonalDeEspaldas, true),
        4 => (Vista::Perfil, true),
        5 => (Vista::DiagonalDeFrente, true),
        6 => (Vista::Frente, false),
        _ => (Vista::DiagonalDeFrente, false),
    })
}

/// Hacia dónde mira alguien en el mapa. No gira al instante: un rumbo
/// nuevo tiene que durar un momento, para que soltar dos teclas a
/// destiempo o un quiebro del camino no le den la vuelta.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Mirada {
    pub vista: Vista,
    /// El último lado al que anduvo: con la hoja de perfil es todo lo
    /// que se ve.
    pub a_la_izquierda: bool,
    quiere: Option<(Vista, bool)>,
    lleva: f32,
}

impl Mirada {
    /// Un instante andando hacia `rumbo`; `asienta` son los segundos que
    /// tarda en dar por bueno un rumbo nuevo.
    pub(crate) fn girar(&mut self, rumbo: (f32, f32), asienta: f32, dt: f32) {
        let Some(nueva) = vista_hacia(rumbo) else {
            return;
        };
        if nueva.0 == self.vista && (!nueva.0.tiene_lado() || nueva.1 == self.a_la_izquierda) {
            self.quiere = None;
            return;
        }
        if self.quiere != Some(nueva) {
            self.quiere = Some(nueva);
            self.lleva = 0.0;
        }
        self.lleva += dt;
        if self.lleva >= asienta {
            self.vista = nueva.0;
            if nueva.0.tiene_lado() {
                self.a_la_izquierda = nueva.1;
            }
            self.quiere = None;
        }
    }

    /// Si su dibujo va en espejo: de frente y de espaldas, nunca.
    pub(crate) fn en_espejo(&self, quien: &str) -> bool {
        if tiene_todas_las_vistas(quien) {
            self.en_espejo_con_vistas()
        } else {
            self.a_la_izquierda
        }
    }

    /// Lo mismo, para una hoja de andar que tiene todas las vistas.
    pub(crate) fn en_espejo_con_vistas(&self) -> bool {
        self.vista.tiene_lado() && self.a_la_izquierda
    }

    /// La dirección de las tiras de reposo del mapa que mejor le va:
    /// 0 abajo, 1 arriba, 2 izquierda, 3 derecha.
    pub(crate) fn de_reposo(&self) -> usize {
        match (self.vista, self.a_la_izquierda) {
            (Vista::Frente, _) => 0,
            (Vista::Espaldas, _) => 1,
            (_, true) => 2,
            (_, false) => 3,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_paso_va_con_lo_andado() {
        // Un paso entero recorre todos los cuadros, en orden, y vuelve.
        let cuadros: Vec<usize> = (0..9)
            .map(|i| cuadro_del_paso(i as f32 * 10.0 + 1.0, 80.0, 8))
            .collect();
        assert_eq!(cuadros, [0, 1, 2, 3, 4, 5, 6, 7, 0]);
        // Con una hoja de cuatro cuadros, lo mismo a su ritmo.
        assert_eq!(cuadro_del_paso(41.0, 80.0, 4), 2);
        // Quien no avanza no cambia de cuadro.
        assert_eq!(
            cuadro_del_paso(33.0, 80.0, 4),
            cuadro_del_paso(33.0, 80.0, 4)
        );
        assert_eq!(pisadas(79.0, 80.0), 1);
        assert_eq!(pisadas(81.0, 80.0), 2);
    }

    #[test]
    fn se_arranca_y_se_frena_con_cuerpo() {
        let mut b = 0.0;
        b = brio(b, true, 0.05);
        assert!(b > 0.0 && b < 1.0);
        for _ in 0..10 {
            b = brio(b, true, 0.05);
        }
        assert_eq!(b, 1.0);
        b = brio(b, false, 0.05);
        assert!(b > 0.0 && b < 1.0);
        // Se frena antes de lo que se arranca.
        assert!(1.0 - b > brio(0.0, true, 0.05));
        assert_eq!(brio(0.02, false, 0.05), 0.0);
    }

    #[test]
    fn el_cuerpo_acompana() {
        assert_eq!(echado(0.0, false), 0.0);
        assert!(echado(1.0, false) < echado(0.0, true));
        assert_eq!(encogido(-1.0), 1.0);
        assert!(encogido(0.0) < encogido(0.1));
        assert_eq!(encogido(0.5), 1.0);
    }

    #[test]
    fn se_le_ve_segun_hacia_donde_anda() {
        assert_eq!(vista_hacia((1.0, 0.0)), Some((Vista::Perfil, false)));
        assert_eq!(vista_hacia((-1.0, 0.0)), Some((Vista::Perfil, true)));
        assert_eq!(vista_hacia((0.0, -1.0)), Some((Vista::Frente, false)));
        assert_eq!(vista_hacia((0.0, 1.0)), Some((Vista::Espaldas, false)));
        assert_eq!(
            vista_hacia((0.7, -0.7)),
            Some((Vista::DiagonalDeFrente, false))
        );
        assert_eq!(
            vista_hacia((-0.7, -0.7)),
            Some((Vista::DiagonalDeFrente, true))
        );
        assert_eq!(
            vista_hacia((0.7, 0.7)),
            Some((Vista::DiagonalDeEspaldas, false))
        );
        assert_eq!(
            vista_hacia((-0.7, 0.7)),
            Some((Vista::DiagonalDeEspaldas, true))
        );
        // Un camino que sube casi recto se ve de espaldas, no en diagonal.
        assert_eq!(vista_hacia((0.2, 1.0)), Some((Vista::Espaldas, false)));
        assert_eq!(vista_hacia((0.0, 0.0)), None);
    }

    #[test]
    fn no_se_da_la_vuelta_por_un_instante() {
        let mut m = Mirada::default();
        // Baja en diagonal un rato: gira.
        for _ in 0..10 {
            m.girar((1.0, -1.0), 0.06, 0.016);
        }
        assert_eq!(m.vista, Vista::DiagonalDeFrente);
        // Suelta una tecla un cuadro antes que la otra: sigue en diagonal.
        m.girar((1.0, 0.0), 0.06, 0.016);
        assert_eq!(m.vista, Vista::DiagonalDeFrente);
        // Si de verdad cambia de rumbo, acaba girando.
        for _ in 0..10 {
            m.girar((-1.0, 0.0), 0.06, 0.016);
        }
        assert_eq!((m.vista, m.a_la_izquierda), (Vista::Perfil, true));
        // De frente recuerda el lado del que venía, para la hoja de perfil.
        for _ in 0..10 {
            m.girar((0.0, -1.0), 0.06, 0.016);
        }
        assert_eq!(m.vista, Vista::Frente);
        assert!(m.a_la_izquierda);
        assert!(m.en_espejo("nadie_con_hoja"));
        assert_eq!(m.de_reposo(), 0);
    }

    #[test]
    fn cada_hoja_de_andar_esta_y_mide_lo_suyo() {
        let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        for quien in CON_TODAS_LAS_VISTAS {
            let (ruta, columnas, filas) = hoja_de(quien);
            let bytes =
                std::fs::read(assets.join(&ruta)).unwrap_or_else(|_| panic!("falta {ruta}"));
            let ancho = u32::from_be_bytes(bytes[16..20].try_into().unwrap());
            let alto = u32::from_be_bytes(bytes[20..24].try_into().unwrap());
            let celda_de = medida_de_la_celda(quien);
            assert_eq!(
                (ancho, alto),
                (celda_de.x * columnas, celda_de.y * filas),
                "{ruta}"
            );
            assert_eq!(
                celda(quien, Vista::DiagonalDeEspaldas, 8),
                (columnas * filas) as usize - 1
            );
        }
        // Quien no la tiene sigue con la de perfil, de una fila.
        let (ruta, columnas, filas) = hoja_de("nadie_con_hoja");
        assert!(ruta.ends_with("nadie_con_hoja_perfil_hoja12_200x300.png"));
        assert_eq!((columnas, filas), (CELDAS_DE_LA_HOJA, 1));
        assert_eq!(celda("nadie_con_hoja", Vista::Espaldas, 3), 3);
        // Y ninguna hoja entregada se queda sin usar.
        for carpeta in ["arte/valle/narrador_perfil", "arte/valle/elenco_perfil"] {
            let mut pendientes = vec![assets.join(carpeta)];
            while let Some(dir) = pendientes.pop() {
                for entrada in std::fs::read_dir(&dir).unwrap().flatten() {
                    let ruta = entrada.path();
                    if ruta.is_dir() {
                        pendientes.push(ruta);
                        continue;
                    }
                    let nombre = entrada.file_name().to_string_lossy().to_string();
                    let de_andar = nombre
                        .strip_suffix("_andar_200x300.png")
                        .or(nombre.strip_suffix("_andar_160x240.png"));
                    if let Some(quien) = de_andar {
                        assert!(
                            tiene_todas_las_vistas(quien),
                            "{quien} tiene hoja de andar y no está en la lista"
                        );
                    }
                }
            }
        }
    }
}
