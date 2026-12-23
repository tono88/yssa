//! El puzle de la cámara `mano_ocre`: la luz que se corre.
//!
//! Una bóveda con cinco lumbreras en fila. Solo una puede estar abierta. La
//! columna de luz cruza la bóveda de un lado a otro y luego se apaga: con la
//! lumbrera abierta bajo la luz, la placa del suelo la guarda. La prueba no
//! es verla pasar, sino verla irse por la última y encontrarla otra vez por
//! la primera: entonces deja de ser una vez y es un ritmo.
//!
//! Dentro, el tiempo solo corre al andar o al velar, y cada día que corre
//! gasta la vela de Orla. Las reglas son las de la demo «La mano ocre».

use serde::{Deserialize, Serialize};

/// Dónde está cada lumbrera a lo largo de la bóveda, en metros.
pub const LUMBRERAS: [f32; 5] = [-8.0, -4.0, 0.0, 4.0, 8.0];
/// Lo que tarda en repetirse la luz, en días del Valle.
pub const CICLO: f32 = 3.5;
/// De cada ciclo, lo que dura la luz cruzando la bóveda. El resto es noche.
pub const DIAS_DE_LUZ: f32 = 2.0;
/// Por dónde entra la luz y cuánto avanza por día.
const ENTRA_EN: f32 = -10.0;
const METROS_POR_DIA: f32 = 10.0;
/// A qué distancia de la lumbrera cae la luz dentro del hueco.
pub const ALCANCE: f32 = 1.7;
/// Lo que tarda una placa en guardar la luz, en días.
pub const DIAS_DE_REGISTRO: f32 = 0.2;
/// Lo que dura la vela de Orla, en días.
/// Cera que cuesta salir y volver (andar la galería dos veces), en días.
pub const CERA_DE_SALIR: f32 = 0.5;
pub const VELA: f32 = 5.0;
/// Lo que dura una vela de cabos (desde la tercera): menos que la entera,
/// pero lo bastante para andar la galería, esperar un ciclo y ver volver
/// la luz una vez.
pub const VELA_DE_CABOS: f32 = 4.5;
/// A partir de aquí la vela avisa: le queda menos de la mitad.
const AVISO_DE_VELA: f32 = 0.55;

/// Lo que ocurre al pasar el tiempo dentro. El juego lo convierte en notas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Suceso {
    /// Una placa terminó de guardar la luz de su lumbrera.
    Registrada(usize),
    /// A la vela le queda menos de la mitad.
    VelaAMedias,
    /// La luz se fue por la última lumbrera, ya vista, y quedó la noche.
    SeApago,
    /// Se la vio irse y se la encontró otra vez: es un ritmo.
    Volvio,
    /// La vela se acabó: hay que salir.
    VelaGastada,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Boveda {
    /// Días desde la primera vez que se entró.
    pub dia: f32,
    /// La lumbrera abierta, si hay alguna.
    pub abierta: Option<usize>,
    /// Cuánto ha guardado cada placa, de 0 a 1.
    pub registro: [f32; 5],
    /// El ciclo en que se vio irse la luz.
    se_fue_en: Option<i32>,
    /// Cuánto se lleva viendo la luz de vuelta, de 0 a 1.
    pub regreso: f32,
    pub resuelto: bool,
    /// Cera gastada, en días.
    pub gastado: f32,
    aviso_dado: bool,
    noche_vista: bool,
    /// La vela ya se encendió alguna vez (se ha estado dentro).
    encendida: bool,
    /// Velas que Orla ha dado después de la primera.
    pub velas_de_mas: u32,
}

impl Default for Boveda {
    fn default() -> Self {
        Boveda {
            dia: 0.0,
            abierta: None,
            registro: [0.0; 5],
            se_fue_en: None,
            regreso: 0.0,
            resuelto: false,
            gastado: 0.0,
            aviso_dado: false,
            noche_vista: false,
            encendida: false,
            velas_de_mas: 0,
        }
    }
}

impl Boveda {
    /// En qué ciclo va la luz y cuánto lleva de él, en días.
    fn ciclo(&self) -> (i32, f32) {
        (
            (self.dia / CICLO).floor() as i32,
            self.dia.rem_euclid(CICLO),
        )
    }

    /// Dónde cae la columna de luz, o `None` si es la noche de ellos.
    pub fn luz(&self) -> Option<f32> {
        let (_, u) = self.ciclo();
        (u < DIAS_DE_LUZ).then_some(ENTRA_EN + u * METROS_POR_DIA)
    }

    /// ¿Cae la luz por la lumbrera abierta?
    pub fn entra_luz(&self) -> bool {
        match (self.abierta, self.luz()) {
            (Some(i), Some(x)) => (x - LUMBRERAS[i]).abs() <= ALCANCE,
            _ => false,
        }
    }

    /// Lo que dura la vela que arde ahora: la primera y la segunda son
    /// enteras; desde la tercera, Orla las hace fundiendo cabos.
    pub fn dura(&self) -> f32 {
        if self.velas_de_mas >= 2 {
            VELA_DE_CABOS
        } else {
            VELA
        }
    }

    /// Lo que queda de vela, de 1 (entera) a 0.
    pub fn vela(&self) -> f32 {
        (1.0 - self.gastado / self.dura()).clamp(0.0, 1.0)
    }

    pub fn vela_gastada(&self) -> bool {
        self.gastado >= self.dura()
    }

    /// ¿Se vio ya irse la luz? Desde entonces la mano de la primera
    /// lumbrera es la que late.
    pub fn se_fue(&self) -> bool {
        self.se_fue_en.is_some()
    }

    /// La mano ocre que late como señal: la de la última lumbrera mientras
    /// no se ha visto irse la luz, la de la primera mientras no ha vuelto.
    /// Solo late con la luz cerca.
    pub fn mano_que_late(&self) -> Option<usize> {
        let x = self.luz()?;
        let i = match (self.se_fue_en, self.resuelto) {
            (None, _) => 4,
            (Some(_), false) => 0,
            (Some(_), true) => return None,
        };
        ((x - LUMBRERAS[i]).abs() < 2.4).then_some(i)
    }

    /// Tira de la cuerda de una lumbrera: la abre y tapa la que hubiera, o
    /// la tapa si era la abierta. Devuelve si quedó abierta.
    pub fn alternar(&mut self, lumbrera: usize) -> bool {
        self.abierta = (self.abierta != Some(lumbrera)).then_some(lumbrera);
        self.abierta.is_some()
    }

    /// ¿Hace falta otra vela? Solo si se gastó sin haber visto volver la
    /// luz: sin vela el tiempo no corre dentro y la prueba no se acabaría.
    pub fn pide_otra_vela(&self) -> bool {
        self.vela_gastada() && !self.resuelto
    }

    /// Orla da otra vela. Lo ya visto no se pierde: las placas guardan su
    /// luz y, si se la vio irse, eso sigue contando.
    pub fn vela_nueva(&mut self) {
        self.gastado = 0.0;
        self.aviso_dado = false;
        self.velas_de_mas += 1;
    }

    /// Salir a vivir y volver: fuera el Valle sigue y la luz cruza sin
    /// testigos. Salir cuesta cera: tras la primera visita la vela también
    /// se gasta al andar la galería, a la ida y a la vuelta. Quien no ha
    /// encendido aún la vela (no ha entrado nunca) no gasta nada.
    pub fn salir_y_volver(&mut self, dias_fuera: f32) {
        self.dia += dias_fuera.max(0.0);
        if self.encendida {
            self.gastado = (self.gastado + CERA_DE_SALIR).min(self.dura());
        }
    }

    /// Pasa el tiempo dentro (andando o velando), en pasos pequeños para
    /// no saltarse la luz.
    pub fn pasar(&mut self, dias: f32) -> Vec<Suceso> {
        let mut sucesos = Vec::new();
        let mut resta = dias.max(0.0);
        while resta > 0.0 && !self.vela_gastada() {
            let paso = resta.min(0.02);
            resta -= paso;
            self.paso(paso, &mut sucesos);
        }
        sucesos
    }

    fn paso(&mut self, dd: f32, sucesos: &mut Vec<Suceso>) {
        let habia_luz = self.luz().is_some();
        let (ciclo_antes, _) = self.ciclo();
        self.dia += dd;
        self.gastado += dd;
        self.encendida = true;
        let luz = self.luz();
        let (ciclo, _) = self.ciclo();
        // La luz se va: si ya había alguna placa con luz guardada, eso es
        // haberla visto irse.
        if habia_luz
            && luz.is_none()
            && self.se_fue_en.is_none()
            && self.registro.iter().any(|r| *r >= 1.0)
        {
            self.se_fue_en = Some(ciclo_antes);
        }
        if self.vela_gastada() {
            sucesos.push(Suceso::VelaGastada);
            return;
        }
        if self.gastado > self.dura() * AVISO_DE_VELA && !self.aviso_dado {
            self.aviso_dado = true;
            sucesos.push(Suceso::VelaAMedias);
        }
        let Some(x) = luz else {
            if !self.noche_vista && self.se_fue_en.is_some() {
                self.noche_vista = true;
                sucesos.push(Suceso::SeApago);
            }
            return;
        };
        let Some(i) = self.abierta else {
            return;
        };
        if (x - LUMBRERAS[i]).abs() > ALCANCE {
            return;
        }
        if let Some(se_fue) = self.se_fue_en
            && ciclo > se_fue
            && !self.resuelto
        {
            self.regreso = (self.regreso + dd / DIAS_DE_REGISTRO).min(1.0);
            if self.regreso >= 1.0 {
                self.resuelto = true;
                sucesos.push(Suceso::Volvio);
            }
        }
        if self.registro[i] < 1.0 {
            self.registro[i] = (self.registro[i] + dd / DIAS_DE_REGISTRO).min(1.0);
            if self.registro[i] >= 1.0 {
                sucesos.push(Suceso::Registrada(i));
                // Guardarla en la última lumbrera es verla salir.
                if i == 4 && self.se_fue_en.is_none() {
                    self.se_fue_en = Some(ciclo);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lleva el reloj hasta que la luz cae en la lumbrera `i`, sin gastar
    /// más que lo que tarda.
    fn hasta_la_lumbrera(b: &mut Boveda, i: usize) -> Vec<Suceso> {
        let mut todos = Vec::new();
        for _ in 0..2000 {
            if b.luz().is_some_and(|x| (x - LUMBRERAS[i]).abs() < 0.5) {
                return todos;
            }
            todos.extend(b.pasar(0.01));
        }
        panic!("la luz no llegó a la lumbrera {i}");
    }

    /// Quien sabe lo que hay que hacer: abrir la lumbrera por donde va a
    /// pasar la luz, verla irse y esperarla en la primera. Devuelve cuántas
    /// velas de más pidió.
    fn resolver_desde(b: &mut Boveda) -> u32 {
        let antes = b.velas_de_mas;
        for _ in 0..40_000 {
            if b.resuelto {
                return b.velas_de_mas - antes;
            }
            if b.pide_otra_vela() {
                // Salir a por la vela es un día fuera y la cera del camino.
                b.vela_nueva();
                b.salir_y_volver(1.0);
                continue;
            }
            let quiere = if b.se_fue() {
                0
            } else {
                // La lumbrera por la que la luz pasa ahora o va a pasar.
                let x = b.luz().unwrap_or(ENTRA_EN);
                LUMBRERAS
                    .iter()
                    .position(|l| *l + ALCANCE >= x)
                    .unwrap_or(4)
            };
            if b.abierta != Some(quiere) {
                b.alternar(quiere);
            }
            b.pasar(0.01);
        }
        panic!("no se resolvió: {b:?}");
    }

    #[test]
    fn desde_cualquier_estado_alcanzable_el_puzle_tiene_salida() {
        // Regla del proyecto: ningún estado sin salida. Se llega a muchos
        // estados jugando a ciegas (abrir, velar, salir, gastar la vela) y
        // desde cada uno, quien sabe resolverlo lo resuelve, pidiendo como
        // mucho dos velas más.
        let mut semilla: u32 = 12_345;
        let mut azar = move |n: u32| {
            semilla = semilla.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (semilla >> 16) % n
        };
        let mut peor = 0;
        for _ in 0..400 {
            let mut b = Boveda::default();
            for _ in 0..azar(40) {
                match azar(4) {
                    0 => {
                        b.alternar(azar(5) as usize);
                    }
                    1 => {
                        b.pasar(azar(200) as f32 / 100.0);
                    }
                    2 => b.salir_y_volver(azar(900) as f32 / 100.0),
                    _ => {
                        if b.pide_otra_vela() {
                            b.vela_nueva();
                        }
                    }
                }
            }
            // Sin vela y sin resolver, dentro no corre el tiempo: ese era
            // el estado sin salida.
            if b.pide_otra_vela() {
                let dia = b.dia;
                b.pasar(1.0);
                assert_eq!(b.dia, dia);
            }
            peor = peor.max(resolver_desde(&mut b));
        }
        assert!(peor <= 2, "hicieron falta {peor} velas de más");
    }

    #[test]
    fn la_vela_nueva_no_borra_lo_ya_visto() {
        let mut b = Boveda::default();
        b.alternar(4);
        hasta_la_lumbrera(&mut b, 4);
        b.pasar(0.4);
        assert!(b.se_fue());
        b.pasar(VELA);
        assert!(b.pide_otra_vela());
        b.vela_nueva();
        assert!(!b.vela_gastada() && b.se_fue() && b.registro[4] >= 1.0);
        assert_eq!(b.velas_de_mas, 1);
        assert_eq!(b.dura(), VELA);
        // Resuelto, ya no se pide vela aunque se gaste.
        assert_eq!(resolver_desde(&mut b), 0);
        b.pasar(VELA);
        assert!(b.vela_gastada() && !b.pide_otra_vela());
    }

    #[test]
    fn una_vela_de_cabos_dura_menos_pero_alcanza_para_un_ciclo() {
        let mut b = Boveda {
            velas_de_mas: 2,
            ..Default::default()
        };
        assert!(b.dura() < VELA);
        assert!(b.dura() >= CERA_DE_SALIR + CICLO + 2.0 * DIAS_DE_REGISTRO);
        b.pasar(VELA_DE_CABOS);
        assert!(b.vela_gastada());
    }

    #[test]
    fn la_luz_cruza_la_boveda_y_luego_es_de_noche() {
        let mut b = Boveda::default();
        assert_eq!(b.luz(), Some(-10.0));
        b.salir_y_volver(1.0);
        assert_eq!(b.luz(), Some(0.0));
        b.salir_y_volver(1.2);
        assert_eq!(b.luz(), None, "tras dos días es la noche de ellos");
        b.salir_y_volver(CICLO - 2.2);
        assert_eq!(b.luz(), Some(-10.0), "y vuelve por el mismo lado");
    }

    #[test]
    fn solo_una_lumbrera_abierta_a_la_vez() {
        let mut b = Boveda::default();
        assert!(b.alternar(1));
        assert!(b.alternar(3));
        assert_eq!(b.abierta, Some(3));
        assert!(!b.alternar(3));
        assert_eq!(b.abierta, None);
    }

    #[test]
    fn la_placa_guarda_la_luz_solo_con_la_lumbrera_abierta() {
        let mut b = Boveda::default();
        hasta_la_lumbrera(&mut b, 0);
        let antes = b.registro;
        b.pasar(0.3);
        assert_eq!(b.registro, antes, "cerrada no guarda nada");
        let mut b = Boveda::default();
        b.alternar(0);
        let s = {
            let mut s = hasta_la_lumbrera(&mut b, 0);
            s.extend(b.pasar(0.3));
            s
        };
        assert!(s.contains(&Suceso::Registrada(0)), "{s:?}");
        assert!(b.entra_luz() || b.registro[0] >= 1.0);
        assert!(!b.se_fue(), "verla entrar no es verla irse");
    }

    #[test]
    fn verla_irse_y_encontrarla_otra_vez_es_la_prueba() {
        let mut b = Boveda::default();
        b.alternar(4);
        let mut s = hasta_la_lumbrera(&mut b, 4);
        s.extend(b.pasar(0.4));
        assert!(s.contains(&Suceso::Registrada(4)), "{s:?}");
        assert!(b.se_fue());
        assert!(!b.resuelto);
        // Ahora late la mano de la primera lumbrera, cuando la luz ronda.
        b.alternar(0);
        // Salir a vivir: velar costaría el domingo; salir cuesta cera, la
        // de andar la galería, y no los días que se pasen fuera.
        let cera = b.gastado;
        b.salir_y_volver(1.5);
        assert!((b.gastado - cera - CERA_DE_SALIR).abs() < 1e-6);
        let mut s = hasta_la_lumbrera(&mut b, 0);
        assert_eq!(b.mano_que_late(), Some(0));
        s.extend(b.pasar(0.4));
        assert!(s.contains(&Suceso::Volvio), "{s:?}");
        assert!(b.resuelto);
        assert_eq!(b.mano_que_late(), None);
    }

    #[test]
    fn en_el_mismo_ciclo_no_cuenta_como_regreso() {
        let mut b = Boveda::default();
        b.alternar(3);
        hasta_la_lumbrera(&mut b, 3);
        b.pasar(0.3);
        b.alternar(4);
        hasta_la_lumbrera(&mut b, 4);
        b.pasar(0.3);
        assert!(b.se_fue());
        assert!(!b.resuelto, "la misma pasada no prueba que vuelve");
        assert_eq!(b.regreso, 0.0);
    }

    #[test]
    fn velar_la_noche_gasta_la_vela_y_avisa() {
        let mut b = Boveda::default();
        b.alternar(4);
        hasta_la_lumbrera(&mut b, 4);
        let mut s = b.pasar(0.4);
        // Velar: quedarse hasta que vuelva.
        b.alternar(0);
        s.extend(b.pasar(1.0));
        assert!(s.contains(&Suceso::SeApago), "{s:?}");
        s.extend(hasta_la_lumbrera(&mut b, 0));
        s.extend(b.pasar(0.4));
        assert!(s.contains(&Suceso::VelaAMedias), "{s:?}");
        assert!(
            s.contains(&Suceso::Volvio),
            "velando alcanza la vela: {s:?}"
        );
        assert!(b.vela() > 0.0 && b.vela() < 0.45);
    }

    #[test]
    fn la_vela_gastada_echa_fuera_y_no_corre_mas() {
        let mut b = Boveda::default();
        let s = b.pasar(VELA + 1.0);
        assert_eq!(s.last(), Some(&Suceso::VelaGastada));
        assert_eq!(s.iter().filter(|x| **x == Suceso::VelaGastada).count(), 1);
        assert!(b.vela_gastada());
        let dia = b.dia;
        assert!(b.pasar(1.0).is_empty());
        assert_eq!(b.dia, dia);
        // Salir y volver muchas veces también la acaba, sin pasarse.
        let mut b = Boveda::default();
        b.pasar(0.1);
        for _ in 0..40 {
            b.salir_y_volver(0.1);
        }
        assert_eq!(b.vela(), 0.0);
        // Antes de entrar por primera vez no hay vela que gastar.
        let mut b = Boveda::default();
        b.salir_y_volver(3.0);
        assert_eq!(b.gastado, 0.0);
    }

    #[test]
    fn ver_apagarse_la_luz_con_una_lumbrera_registrada_cuenta() {
        // No hace falta registrar la última: basta haber guardado la luz en
        // alguna placa y estar dentro cuando se apaga.
        let mut b = Boveda::default();
        b.alternar(1);
        let mut s = hasta_la_lumbrera(&mut b, 1);
        s.extend(b.pasar(0.4));
        assert!(s.contains(&Suceso::Registrada(1)), "{s:?}");
        assert!(!b.se_fue(), "mientras hay luz no se ha ido");
        while b.luz().is_some() {
            s.extend(b.pasar(0.05));
        }
        assert!(s.contains(&Suceso::SeApago), "{s:?}");
        assert!(b.se_fue());
        // Sin ninguna placa con luz, verla apagarse no prueba nada.
        let mut b = Boveda::default();
        while b.luz().is_some() {
            b.pasar(0.05);
        }
        assert!(!b.se_fue());
    }

    #[test]
    fn la_mano_de_la_ultima_late_hasta_verla_irse() {
        let mut b = Boveda::default();
        assert_eq!(
            b.mano_que_late(),
            None,
            "la luz aún está lejos de la última"
        );
        hasta_la_lumbrera(&mut b, 4);
        assert_eq!(b.mano_que_late(), Some(4));
    }
}
