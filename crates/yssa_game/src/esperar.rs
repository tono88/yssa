//! Dejar pasar el tiempo: quedarse quieto y que el Valle corra.
//!
//! Hay tres maneras, y cada una se aprende viviendo:
//!
//! - Con `T` sostenida, quieto, pasa el rato. Quien ha hecho costumbre de
//!   la plaza (`dejar_correr`) lo deja correr mucho más deprisa.
//! - Con `G`, en casa y de noche, se duerme hasta que vuelve la luz. Quien
//!   ha hecho costumbre de mirar la luz (`hasta_la_luz`) puede esperar al
//!   próximo cambio de luz en cualquier sitio y a cualquier hora.
//! - En la hoja «Gente» del cuaderno, `T` espera a la hora de la historia
//!   de quien ya se trata de saludo.
//!
//! Nada de esto salta el tiempo: corre a la vista, con su sol, su clima y
//! su gente, y se corta en cuanto alguien habla o el guion pide algo.

use bevy::prelude::*;
use yssa_core::clima::minutos_de;
use yssa_core::partida::Partida;

use crate::grieta::Perfil;
use crate::valle::{Bitacora, Dialogo, Juego, Paneles, Vista, nombre};
use crate::vecindario::RutinasDelValle;
use crate::vida::VidaDelValle;

pub(crate) const TECLA_DE_PASAR_EL_RATO: KeyCode = KeyCode::KeyT;
pub(crate) const TECLA_DE_LA_LUZ: KeyCode = KeyCode::KeyG;

/// Cuánto más deprisa corre el Valle con `T` sostenida.
const PASANDO_EL_RATO: f32 = 8.0;
const DEJANDO_CORRER: f32 = 20.0;
/// Y cuando corre solo hasta una hora.
const CORRIENDO_SOLO: f32 = 45.0;
/// Trabajando, algo menos: que se vea pasar el día y dé tiempo a que
/// alguien llame.
const TRABAJANDO: f32 = 20.0;
/// Dejando que lleguen los días: unos segundos cada uno, no más.
const DIAS_ENTEROS: f32 = 120.0;
/// Si faltan semanas, más: cada semana de más por delante suma otro tanto,
/// hasta este tope.
const VECES_DIAS_ENTEROS: f32 = 6.0;
/// La gente no anda más deprisa que esto, corra lo que corra el reloj.
const PRISA_DE_LA_GENTE: f32 = 6.0;
/// Las horas en que cambia la luz: vuelve, está en lo alto, cae y se va.
const CAMBIOS_DE_LUZ: [u64; 4] = [6 * 60, 12 * 60, 18 * 60, 21 * 60];

/// Por qué corre solo el tiempo, para decirlo al acabar.
#[derive(Debug, Clone, PartialEq)]
enum Hasta {
    Dormir,
    LaLuz,
    SuHora(String),
    /// Junto al banco de medir, hasta la hora que toca; con lo que se
    /// apunta al llegar.
    ElBanco(&'static str),
    /// Volviendo cada día al banco a dar cuerda, hasta que la medida diga
    /// algo.
    CadaDia(&'static str),
    /// Trabajando por horas en lo que la agenda tenía apuntado.
    Faena,
    /// Dejando que llegue un día señalado en la agenda.
    ElDia,
}

#[derive(Resource)]
pub struct Espera {
    /// Cuánto más deprisa corre ahora el Valle (1 = como siempre).
    factor: f32,
    /// El minuto del círculo en que acaba la espera que corre sola.
    hasta: Option<(u64, Hasta)>,
    /// Cuántas citas había abiertas al empezar: una nueva la corta.
    citas: usize,
    /// Segundos en que las teclas todavía no la cortan: la que la pidió
    /// sigue apretada.
    sin_cortar: f32,
}

impl Default for Espera {
    fn default() -> Self {
        Espera {
            factor: 1.0,
            hasta: None,
            citas: 0,
            sin_cortar: 0.0,
        }
    }
}

impl Espera {
    /// Por cuánto se multiplica el paso del reloj del Valle.
    pub(crate) fn factor(&self) -> f64 {
        self.factor as f64
    }

    /// Por cuánto se multiplica el paso de la gente.
    pub(crate) fn prisa(&self) -> f32 {
        self.factor.min(PRISA_DE_LA_GENTE)
    }

    /// ¿Está durmiendo hasta que vuelva la luz?
    pub(crate) fn durmiendo(&self) -> bool {
        matches!(self.hasta, Some((_, Hasta::Dormir)))
    }

    /// Quedarse junto al banco de medir hasta ese minuto del círculo.
    pub(crate) fn velar(&mut self, fin: u64, citas: usize, al_llegar: &'static str) {
        self.hasta = Some((fin, Hasta::ElBanco(al_llegar)));
        self.citas = citas;
        self.sin_cortar = 0.5;
    }

    /// ¿Se está esperando junto al banco?
    pub(crate) fn velando(&self) -> bool {
        matches!(self.hasta, Some((_, Hasta::ElBanco(_))))
    }

    /// Volver cada día al banco, a la hora de la cuerda, hasta ese minuto.
    pub(crate) fn volver_cada_dia(&mut self, fin: u64, citas: usize, al_llegar: &'static str) {
        self.hasta = Some((fin, Hasta::CadaDia(al_llegar)));
        self.citas = citas;
        self.sin_cortar = 0.5;
    }

    /// ¿Se está volviendo cada día al banco?
    pub(crate) fn volviendo_cada_dia(&self) -> bool {
        matches!(self.hasta, Some((_, Hasta::CadaDia(_))))
    }

    /// Ponerse a un trabajo que lleva horas, hasta ese minuto del círculo.
    pub(crate) fn faenar(&mut self, fin: u64, citas: usize) {
        self.hasta = Some((fin, Hasta::Faena));
        self.citas = citas;
        self.sin_cortar = 0.5;
    }

    /// Vivir los días que faltan hasta ese minuto del círculo.
    pub(crate) fn hasta_el_dia(&mut self, fin: u64, citas: usize) {
        self.hasta = Some((fin, Hasta::ElDia));
        self.citas = citas;
        self.sin_cortar = 0.5;
    }

    /// ¿Se está trabajando por horas?
    pub(crate) fn faenando(&self) -> bool {
        matches!(self.hasta, Some((_, Hasta::Faena)))
    }

    /// Deja lo que corría solo.
    pub(crate) fn parar(&mut self) {
        self.hasta = None;
    }

    pub(crate) fn corriendo(&self) -> bool {
        self.factor > 1.5
    }

    /// Lo que se lee junto al reloj mientras corre.
    pub(crate) fn rotulo(&self) -> Option<&'static str> {
        match &self.hasta {
            Some((_, Hasta::Dormir)) => Some("Duermes"),
            Some((_, Hasta::LaLuz)) => Some("Esperas a que cambie la luz"),
            Some((_, Hasta::SuHora(_))) => Some("Esperas a su hora"),
            Some((_, Hasta::ElBanco(_))) => Some("Te quedas junto al banco"),
            Some((_, Hasta::CadaDia(_))) => Some("Vuelves cada día, a la hora de la cuerda"),
            Some((_, Hasta::Faena)) => Some("Trabajas"),
            Some((_, Hasta::ElDia)) => Some("Dejas que pasen los días"),
            None if self.corriendo() => Some("Dejas pasar el rato"),
            None => None,
        }
    }
}

/// El minuto del día (0 a 1439) y el minuto del círculo.
fn ahora(partida: &Partida) -> (u64, u64) {
    let total = minutos_de(partida.instante());
    (total % 1440, total)
}

/// Cuántos minutos faltan para el próximo cambio de luz.
pub(crate) fn hasta_el_cambio_de_luz(del_dia: u64) -> u64 {
    CAMBIOS_DE_LUZ
        .iter()
        .map(|c| (c + 1440 - del_dia) % 1440)
        .filter(|m| *m > 0)
        .min()
        .unwrap_or(1440)
}

/// Cuántos minutos faltan para que vuelva la luz.
pub(crate) fn hasta_el_alba(del_dia: u64) -> u64 {
    match (CAMBIOS_DE_LUZ[0] + 1440 - del_dia) % 1440 {
        0 => 1440,
        m => m,
    }
}

/// Si a esta hora se duerme: de la caída de la noche a antes del alba.
pub(crate) fn es_hora_de_dormir(del_dia: u64) -> bool {
    !(CAMBIOS_DE_LUZ[0] - 60..CAMBIOS_DE_LUZ[3]).contains(&del_dia)
}

/// Lo que `G` ofrece aquí y ahora, si ofrece algo.
pub(crate) fn lo_de_la_luz(partida: &Partida) -> Option<&'static str> {
    let (del_dia, _) = ahora(partida);
    if partida.mundo.zona.as_deref() == Some(crate::regreso::su_casa(partida))
        && es_hora_de_dormir(del_dia)
    {
        Some("dormir hasta que vuelva la luz")
    } else if partida.mundo.habilidades.contains("hasta_la_luz") {
        Some("esperar a que cambie la luz")
    } else {
        None
    }
}

/// Lo que `T` ofrece en el mapa.
pub(crate) fn lo_del_rato(partida: &Partida) -> &'static str {
    if partida.mundo.habilidades.contains("dejar_correr") {
        "dejar correr el día"
    } else {
        "dejar pasar el rato"
    }
}

/// La persona de la hoja «Gente» a cuya hora se puede esperar, y cuánto falta.
pub(crate) fn su_hora(
    partida: &Partida,
    vida: &yssa_core::vida::Vida,
    rutinas: &yssa_core::rutina::Rutinas,
    cursor: usize,
) -> Option<(String, u32)> {
    let conocidos = vida.conocidos(rutinas, &partida.mundo);
    let quien = conocidos.get(cursor.min(conocidos.len().checked_sub(1)?))?;
    let faltan = vida.minutos_hasta_su_hora(&partida.mundo, quien)?;
    (faltan > 0).then(|| ((*quien).to_owned(), faltan))
}

const TECLAS_QUE_CORTAN: [KeyCode; 12] = [
    KeyCode::KeyW,
    KeyCode::KeyA,
    KeyCode::KeyS,
    KeyCode::KeyD,
    KeyCode::ArrowUp,
    KeyCode::ArrowDown,
    KeyCode::ArrowLeft,
    KeyCode::ArrowRight,
    KeyCode::KeyE,
    KeyCode::KeyF,
    KeyCode::Escape,
    KeyCode::Tab,
];

#[allow(clippy::too_many_arguments)]
fn esperar(
    time: Res<Time>,
    teclado: Res<ButtonInput<KeyCode>>,
    pulsadas: Res<crate::teclas::Pulsadas>,
    (vista, perfil, reloj): (Res<Vista>, Res<Perfil>, Res<crate::reloj::Reloj>),
    (vida, rutinas): (Res<VidaDelValle>, Res<RutinasDelValle>),
    juego: Res<Juego>,
    dialogo: Res<Dialogo>,
    mut paneles: ResMut<Paneles>,
    mut bitacora: ResMut<Bitacora>,
    mut espera: ResMut<Espera>,
) {
    let partida = &juego.partida;
    let (del_dia, total) = ahora(partida);
    let se_puede = *vista == Vista::Valle
        && !perfil.activo
        && !perfil.en_capsula
        && !perfil.ocupado_cambiando()
        && !reloj.en_pausa
        && dialogo.vacio()
        && !partida.terminada();
    let citas = partida.eventos_abiertos().count();
    let mut meta = 1.0;
    if !se_puede {
        espera.hasta = None;
    } else if let Some((fin, hasta)) = espera.hasta.clone() {
        // Corre solo: lo corta llegar, que alguien lo pida o moverse.
        espera.sin_cortar = (espera.sin_cortar - time.delta_secs()).max(0.0);
        let cortado = (espera.sin_cortar <= 0.0
            && (teclado.any_pressed(TECLAS_QUE_CORTAN)
                || pulsadas.alguna(&[TECLA_DE_PASAR_EL_RATO, TECLA_DE_LA_LUZ])))
            || citas > espera.citas;
        if total >= fin {
            let nota = match hasta {
                Hasta::Dormir => "Vuelve la luz.".into(),
                Hasta::LaLuz => "Ya cambió la luz.".into(),
                Hasta::SuHora(quien) => format!("Es la hora de {}.", nombre(&quien)),
                Hasta::ElBanco(nota) | Hasta::CadaDia(nota) => nota.into(),
                // Lo que se acabó lo apunta la agenda.
                Hasta::Faena => String::new(),
                Hasta::ElDia => "Llegó el día.".into(),
            };
            if !nota.is_empty() {
                bitacora.anotar(nota);
            }
            espera.hasta = None;
        } else if cortado {
            espera.hasta = None;
        } else {
            // Al acercarse a la hora afloja, para no pasarse de largo.
            let faltan = (fin - total) as f32;
            let tope = match hasta {
                Hasta::Faena => TRABAJANDO,
                Hasta::ElDia => {
                    DIAS_ENTEROS * (1.0 + faltan / (7.0 * 1440.0)).min(VECES_DIAS_ENTEROS)
                }
                _ => CORRIENDO_SOLO,
            };
            meta = tope.min(2.0 + faltan / 6.0);
        }
    } else if paneles.cuaderno {
        // En la hoja «Gente», esperar a la hora de quien se señala.
        if paneles.hoja() == 1
            && pulsadas.una(TECLA_DE_PASAR_EL_RATO)
            && let Some((quien, faltan)) = su_hora(partida, &vida.0, &rutinas.0, paneles.cursor())
        {
            espera.hasta = Some((total + faltan as u64, Hasta::SuHora(quien)));
            espera.citas = citas;
            paneles.cuaderno = false;
        }
    } else if pulsadas.una(TECLA_DE_LA_LUZ)
        && let Some(que) = lo_de_la_luz(partida)
    {
        let (faltan, hasta) = if que.starts_with("dormir") {
            (hasta_el_alba(del_dia), Hasta::Dormir)
        } else {
            (hasta_el_cambio_de_luz(del_dia), Hasta::LaLuz)
        };
        espera.hasta = Some((total + faltan, hasta));
        espera.citas = citas;
    } else if teclado.pressed(TECLA_DE_PASAR_EL_RATO) && !teclado.any_pressed(TECLAS_QUE_CORTAN) {
        meta = if partida.mundo.habilidades.contains("dejar_correr") {
            DEJANDO_CORRER
        } else {
            PASANDO_EL_RATO
        };
    }
    // Arranca y frena con un poco de cuerpo, no de golpe.
    let k = (time.delta_secs() * 5.0).min(1.0);
    let nuevo = espera.factor + (meta - espera.factor) * k;
    let nuevo = if (nuevo - meta).abs() < 0.02 {
        meta
    } else {
        nuevo
    };
    if nuevo != espera.factor {
        espera.factor = nuevo;
    }
}

pub struct EsperarPlugin;

impl Plugin for EsperarPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Espera>()
            .add_systems(Update, esperar.before(crate::valle::InterfazEscrita));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_luz_cambia_cuatro_veces_al_dia() {
        assert_eq!(hasta_el_cambio_de_luz(7 * 60), 5 * 60);
        assert_eq!(hasta_el_cambio_de_luz(12 * 60), 6 * 60);
        assert_eq!(hasta_el_cambio_de_luz(20 * 60 + 30), 30);
        assert_eq!(hasta_el_cambio_de_luz(23 * 60), 7 * 60);
        // Nunca cero: en el mismo minuto del cambio se espera al siguiente.
        assert!((0..1440).all(|m| hasta_el_cambio_de_luz(m) > 0));
    }

    #[test]
    fn se_duerme_de_noche_y_hasta_el_alba() {
        assert!(es_hora_de_dormir(22 * 60));
        assert!(es_hora_de_dormir(2 * 60));
        assert!(!es_hora_de_dormir(5 * 60 + 30));
        assert!(!es_hora_de_dormir(13 * 60));
        assert_eq!(hasta_el_alba(22 * 60), 8 * 60);
        assert_eq!(hasta_el_alba(3 * 60), 3 * 60);
        assert_eq!(hasta_el_alba(6 * 60), 1440);
    }

    #[test]
    fn dormir_es_cosa_de_casa_y_esperar_la_luz_se_aprende() {
        let mut juego = crate::valle::juego_de_prueba();
        let p = &mut juego.partida;
        // Lunes a las siete, en casa: ni se duerme ni se sabe esperar.
        p.mover_a(Some("casa_narrador"));
        assert_eq!(lo_de_la_luz(p), None);
        assert_eq!(lo_del_rato(p), "dejar pasar el rato");
        p.mundo.habilidades.insert("hasta_la_luz".into());
        p.mundo.habilidades.insert("dejar_correr".into());
        assert_eq!(lo_de_la_luz(p), Some("esperar a que cambie la luz"));
        assert_eq!(lo_del_rato(p), "dejar correr el día");
        // De noche, en casa, se duerme; fuera, se espera.
        p.avanzar(15.0 * 3600.0);
        assert_eq!(lo_de_la_luz(p), Some("dormir hasta que vuelva la luz"));
        p.mover_a(Some("lindero"));
        assert_eq!(lo_de_la_luz(p), Some("esperar a que cambie la luz"));
        p.mundo.habilidades.remove("hasta_la_luz");
        assert_eq!(lo_de_la_luz(p), None);
    }

    #[test]
    fn el_valle_corre_mas_y_la_gente_no_tanto() {
        let mut e = Espera::default();
        assert_eq!(e.factor(), 1.0);
        assert!(!e.corriendo() && e.rotulo().is_none());
        e.factor = CORRIENDO_SOLO;
        e.hasta = Some((100, Hasta::Dormir));
        assert_eq!(e.prisa(), PRISA_DE_LA_GENTE);
        assert_eq!(e.rotulo(), Some("Duermes"));
    }
}
