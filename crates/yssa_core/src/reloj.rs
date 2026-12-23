//! El reloj doble: el tiempo del Valle y el tiempo humano corren a la vez.
//!
//! El jugador vive en el tiempo del narrador. Acoplado con factor `f`, cada
//! segundo vivido son `f` segundos del Valle (la familia, el cordel de Ari) y
//! `f / 950.400` segundos humanos. El reloj del Valle no se detiene nunca: ese es
//! el precio de mirar.

use serde::{Deserialize, Serialize};

use crate::circulo::SEGUNDOS_VALLE_POR_SEGUNDO_HUMANO;

const SEGUNDOS_POR_DIA: f64 = 24.0 * 3600.0;
const DIAS_POR_SEMANA: f64 = 7.0;

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct RelojDoble {
    /// Segundos que el narrador ha vivido (lo que siente el jugador).
    pub vividos: f64,
    /// Segundos transcurridos en el Valle.
    pub valle: f64,
    /// Segundos transcurridos en el auditorio humano.
    pub humano: f64,
}

impl RelojDoble {
    pub fn nuevo() -> Self {
        Self::default()
    }

    /// Avanza `dt` segundos vividos con el factor de acoplamiento dado.
    ///
    /// El tiempo nunca retrocede: un `dt` negativo o no finito se ignora, y un
    /// factor no finito cuenta como 1 (sin acoplar).
    pub fn avanzar(&mut self, dt: f64, factor_acoplamiento: f64) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let f = if factor_acoplamiento.is_finite() {
            factor_acoplamiento.max(1.0)
        } else {
            1.0
        };
        self.vividos += dt;
        self.valle += dt * f;
        self.humano += dt * f / SEGUNDOS_VALLE_POR_SEGUNDO_HUMANO;
    }

    pub fn dias_valle(&self) -> f64 {
        self.valle / SEGUNDOS_POR_DIA
    }

    /// Nudos del cordel de Ari: uno por semana del Valle.
    pub fn nudos_del_cordel(&self) -> u64 {
        (self.dias_valle() / DIAS_POR_SEMANA).floor() as u64
    }

    /// Texto corto para la interfaz: «3 años, 12 días» o «4 h 20 min».
    pub fn texto_valle(&self) -> String {
        texto_duracion(self.valle)
    }

    pub fn texto_humano(&self) -> String {
        texto_duracion(self.humano)
    }
}

/// Duración legible en español, con las dos unidades más grandes.
pub fn texto_duracion(segundos: f64) -> String {
    // Por debajo del minuto se muestran centésimas; se redondea antes de partir
    // en unidades para que 59,999 s no aparezca como «60,00 s».
    let s = if segundos.is_finite() {
        segundos.max(0.0)
    } else {
        0.0
    };
    let s = if s < 59.995 { s } else { (s + 0.005).floor() };
    let anios = (s / (365.0 * SEGUNDOS_POR_DIA)).floor();
    let resto = s - anios * 365.0 * SEGUNDOS_POR_DIA;
    let dias = (resto / SEGUNDOS_POR_DIA).floor();
    let resto = resto - dias * SEGUNDOS_POR_DIA;
    let horas = (resto / 3600.0).floor();
    let minutos = ((resto - horas * 3600.0) / 60.0).floor();
    let seg = resto - horas * 3600.0 - minutos * 60.0;
    let plural = |n: f64, uno: &str, varios: &str| {
        format!("{} {}", n as u64, if n as u64 == 1 { uno } else { varios })
    };
    if anios > 0.0 {
        format!(
            "{}, {}",
            plural(anios, "año", "años"),
            plural(dias, "día", "días")
        )
    } else if dias > 0.0 {
        format!("{}, {} h", plural(dias, "día", "días"), horas as u64)
    } else if horas > 0.0 {
        format!("{} h {} min", horas as u64, minutos as u64)
    } else if minutos > 0.0 {
        format!("{} min {} s", minutos as u64, seg as u64)
    } else {
        // Coma decimal: la interfaz está en español.
        format!("{seg:.2} s").replace('.', ",")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sin_acoplar_los_humanos_estan_congelados() {
        let mut r = RelojDoble::nuevo();
        r.avanzar(60.0, 1.0);
        assert_eq!(r.valle, 60.0);
        assert!(r.humano < 1e-3);
    }

    #[test]
    fn el_tiempo_nunca_retrocede_ni_se_rompe() {
        let mut r = RelojDoble::nuevo();
        r.avanzar(10.0, 12.0);
        let antes = r;
        r.avanzar(-5.0, 12.0);
        r.avanzar(f64::NAN, 12.0);
        r.avanzar(f64::INFINITY, 12.0);
        assert_eq!(r, antes);
        r.avanzar(1.0, f64::NAN);
        assert!((r.valle - antes.valle - 1.0).abs() < 1e-9);
        assert!(r.valle.is_finite() && r.humano.is_finite());
    }

    #[test]
    fn un_segundo_humano_son_once_dias() {
        let mut r = RelojDoble::nuevo();
        r.avanzar(1.0, SEGUNDOS_VALLE_POR_SEGUNDO_HUMANO);
        assert!((r.humano - 1.0).abs() < 1e-9);
        assert!((r.dias_valle() - 11.0).abs() < 1e-9);
    }

    #[test]
    fn el_cordel_gana_nudos_solo_mientras_miras() {
        let mut r = RelojDoble::nuevo();
        // Dos segundos acoplado a ×1.000.000: unas 3 semanas del Valle.
        r.avanzar(2.0, 1.0e6);
        assert_eq!(r.nudos_del_cordel(), 3);
    }

    #[test]
    fn textos_de_duracion() {
        assert_eq!(texto_duracion(0.5), "0,50 s");
        assert_eq!(texto_duracion(59.999), "1 min 0 s");
        assert_eq!(texto_duracion(59.99), "59,99 s");
        assert_eq!(texto_duracion(f64::NAN), "0,00 s");
        assert_eq!(texto_duracion(125.0), "2 min 5 s");
        assert_eq!(texto_duracion(3.0 * 3600.0 + 60.0), "3 h 1 min");
        assert_eq!(texto_duracion(86400.0 * 1.5), "1 día, 12 h");
        assert_eq!(texto_duracion(86400.0 * 400.0), "1 año, 35 días");
    }
}
