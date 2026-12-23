//! El paso de quien anda: que las piernas vayan con lo que se avanza.
//!
//! El cuadro del paso sale de lo andado, no del reloj: quien arranca da
//! pasos cortos, quien frena los acaba, y quien empuja un muro no patalea.
//! Sirve igual para una hoja con cuatro cuadros de paso que con ocho.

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
}
