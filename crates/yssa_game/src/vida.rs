//! La vida de cada día en el mapa: los quehaceres del narrador, las
//! historias de la gente y lo que el cuaderno va sabiendo de cada cual.
//!
//! Las reglas están en `yssa_core::vida`; aquí se ofrecen con la tecla de
//! siempre, se cuentan en pantalla, se cobran en tiempo y se apuntan.

use bevy::prelude::*;
use yssa_core::mapa::Mapa;
use yssa_core::partida::{Partida, Suceso};
use yssa_core::rutina::Rutinas;
use yssa_core::vida::{Oferta, Vida, nombre};

use crate::valle::{Bitacora, Dialogo, Juego, Narrador, Paneles};
use crate::vecindario::{Personaje, RutinasDelValle};

const VIDA_RON: &str = include_str!("../../../assets/progresion/vida.ron");

/// Hasta dónde alcanza el narrador a fijarse en lo que hace alguien.
const SE_FIJA_A: f32 = 230.0;

#[derive(Resource)]
pub struct VidaDelValle(pub Vida);

impl Default for VidaDelValle {
    fn default() -> Self {
        VidaDelValle(Vida::leer(VIDA_RON).expect("vida.ron debe cargar"))
    }
}

/// Lo que la tecla de mirar haría ahora, si el guion no pide otra cosa.
pub(crate) fn a_mano(partida: &Partida, vida: &Vida, rutinas: &Rutinas) -> Option<Oferta> {
    vida.a_mano(rutinas, &partida.mundo, &partida.guion.llave)
}

/// De quién trata una oferta, para ponerle cara al cuadro de texto.
fn de_quien<'a>(vida: &'a Vida, oferta: &'a Oferta) -> &'a str {
    match oferta {
        Oferta::Paso { hilo } => vida
            .hilos
            .iter()
            .find(|h| h.id == *hilo)
            .map_or("", |h| h.de.as_str()),
        Oferta::Acompanar { quien, .. } => quien,
        Oferta::Quehacer { .. } => "",
    }
}

/// Hace lo ofrecido: lo cuenta, lo apunta y cobra su rato. Devuelve lo
/// que pasó en el Valle mientras tanto.
pub(crate) fn hacer(
    oferta: &Oferta,
    vida: &Vida,
    rutinas: &Rutinas,
    partida: &mut Partida,
    bitacora: &mut Bitacora,
    dialogo: &mut Dialogo,
) -> Vec<Suceso> {
    let hecho = vida.hacer(oferta, rutinas, &mut partida.mundo);
    if hecho.texto.is_empty() {
        return Vec::new();
    }
    dialogo.contar_de(de_quien(vida, oferta), &hecho.texto);
    for nota in hecho.notas {
        bitacora.anotar(nota);
    }
    partida.avanzar(hecho.minutos as f64 * 60.0)
}

/// El narrador se fija en lo que hace la gente que tiene a la vista: queda
/// en el cuaderno dónde anda cada cual y, si es un momento de su historia,
/// una nota al margen.
fn fijarse(
    time: Res<Time>,
    vida: Res<VidaDelValle>,
    rutinas: Res<RutinasDelValle>,
    mapa: Res<crate::valle::MapaDelValle>,
    vista: Res<crate::valle::Vista>,
    mut juego: ResMut<Juego>,
    mut bitacora: ResMut<Bitacora>,
    narrador: Query<&Transform, With<Narrador>>,
    gente: Query<(&Personaje, &Transform, &InheritedVisibility)>,
    mut espera: Local<f32>,
) {
    *espera -= time.delta_secs();
    if *espera > 0.0 || *vista != crate::valle::Vista::Valle {
        return;
    }
    *espera = 0.5;
    let Ok(n) = narrador.single() else { return };
    let aqui = n.translation.truncate();
    let (vida, rutinas) = (&vida.0, &rutinas.0);
    for (p, tr, visible) in &gente {
        if !visible.get() || !p.en_lo_suyo() || tr.translation.truncate().distance(aqui) > SE_FIJA_A
        {
            continue;
        }
        let partida = &juego.partida;
        let Some((tramo, t)) = rutinas.tramo(p.quien, &partida.mundo, &partida.guion.llave) else {
            continue;
        };
        // Quien está esperando no está en lo de su semana: no hay qué apuntar.
        if tramo >= yssa_core::rutina::ESPERANDO
            || t.zona == "fuera"
            || partida
                .mundo
                .claves
                .contains_key(&format!("v_{}_{tramo}", p.quien))
        {
            continue;
        }
        let nuevo = vida.conocidos(rutinas, &partida.mundo).contains(&p.quien);
        let pista = vida.pista_al_ver(p.quien, &t.zona, &partida.mundo);
        let partida = &mut juego.partida;
        vida.ver(p.quien, tramo, &mut partida.mundo);
        if let Some(pista) = pista {
            vida.pista_anotada(p.quien, &mut partida.mundo);
            bitacora.anotar(format!("Me fijo: {pista}"));
        } else if !nuevo {
            bitacora.anotar(format!(
                "Apunto a {} en el cuaderno: {}, {}.",
                nombre(p.quien),
                yssa_core::vida::franja(t.desde),
                lugar(&mapa.0, &t.zona)
            ));
        }
    }
}

/// El nombre de un sitio como se escribe en mitad de una frase.
pub(crate) fn lugar(mapa: &Mapa, zona: &str) -> String {
    let n = mapa.nombre_de_zona(zona);
    // «Casa de Edda · fondo» → «casa de Edda, fondo».
    let n = n.replace(" · ", ", ");
    let mut c = n.chars();
    match c.next() {
        Some(p) => p.to_lowercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

/// Las hojas del cuaderno, por orden.
pub(crate) const HOJAS: [&str; 5] = ["Fichas", "Gente", "Costumbres", "Oficio", "Encargos"];

/// La tira de arriba del cuaderno: en qué hoja se está.
pub(crate) fn pestanas(hoja: usize) -> String {
    HOJAS
        .iter()
        .enumerate()
        .map(|(i, h)| {
            if i == hoja {
                format!("«{h}»")
            } else {
                (*h).to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("   ")
}

/// Cuánta gente hay en la hoja de «Gente» (para mover el cursor).
pub(crate) fn cuantos_conocidos(partida: &Partida, vida: &Vida, rutinas: &Rutinas) -> usize {
    vida.conocidos(rutinas, &partida.mundo).len()
}

/// Cuántas personas caben en la hoja de «Gente», con sus puntos suspensivos.
const CABEN: usize = 14;

/// Desde qué persona se lee la lista para que el cursor quede a la vista.
pub(crate) fn desde_donde_se_lee(cursor: usize, cuantas: usize, caben: usize) -> usize {
    cursor
        .saturating_sub(caben / 2)
        .min(cuantas.saturating_sub(caben))
}

/// Las dos páginas del cuaderno en las hojas de «Gente» y «Costumbres».
pub(crate) fn paginas(
    partida: &Partida,
    vida: &Vida,
    rutinas: &Rutinas,
    mapa: &Mapa,
    paneles: &Paneles,
) -> (String, String) {
    let hoja = paneles.hoja();
    let mut izquierda = pestanas(hoja) + "\n";
    if hoja == 2 {
        izquierda += "\n";
        izquierda += &vida.hoja_de_costumbres(&partida.mundo);
        let mut derecha = String::from("Lo de cada día");
        let conocidos: Vec<&yssa_core::vida::Quehacer> = vida
            .quehaceres
            .iter()
            .filter(|q| partida.mundo.claves.contains_key(&format!("q_{}", q.id)))
            .collect();
        if conocidos.is_empty() {
            derecha += "\nAún no he apuntado nada.\nSe apunta lo que se hace:\nen casa, en el taller, en el mercado,\nen el comedor, en la plaza, en el lindero.";
        }
        for q in conocidos {
            derecha += &format!(
                "\n· {}: {}, {}.",
                q.accion,
                lugar(mapa, &q.zona),
                yssa_core::vida::franja(q.desde)
            );
        }
        return (izquierda, derecha);
    }
    let conocidos = vida.conocidos(rutinas, &partida.mundo);
    if conocidos.is_empty() {
        izquierda += "\nTodavía no he apuntado a nadie.\nSe apunta a la gente al verla\nen lo suyo, cada cual a su hora.";
        return (izquierda, String::new());
    }
    let cursor = paneles.cursor().min(conocidos.len() - 1);
    // Con el Valle entero conocido no caben todos: se ve el trozo en el que
    // está el cursor.
    let desde = desde_donde_se_lee(cursor, conocidos.len(), CABEN);
    if desde > 0 {
        izquierda += "\n…";
    }
    for (i, quien) in conocidos.iter().enumerate().skip(desde).take(CABEN) {
        let marca = if i == cursor { "»" } else { "·" };
        izquierda += &format!("\n{marca} {}", nombre(quien));
        let abiertas = vida
            .hilos
            .iter()
            .filter(|h| h.de == *quien)
            .map(|h| (vida.pasos_dados(&partida.mundo, &h.id), h.pasos.len()))
            .find(|(dados, _)| *dados > 0);
        match abiertas {
            Some((dados, todos)) if dados >= todos => izquierda += "   (su historia, entera)",
            Some(_) => izquierda += "   (su historia, a medias)",
            None => {}
        }
    }
    if desde + CABEN < conocidos.len() {
        izquierda += "\n…";
    }
    let quien = conocidos[cursor];
    let mut derecha = vida.hoja_de(quien, rutinas, &partida.mundo, &|z| lugar(mapa, z));
    // Debajo del nombre, lo que es del narrador.
    if let Some(es) = crate::promesas::quien_es(partida, quien) {
        let donde = derecha.find('\n').unwrap_or(derecha.len());
        derecha.insert_str(donde, &format!("\n{es}"));
    }
    (izquierda, derecha)
}

pub struct VidaPlugin;

impl Plugin for VidaPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<VidaDelValle>()
            .add_systems(Update, fijarse);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use yssa_core::guion::{self, Mundo};

    fn partida() -> Partida {
        let guion = guion::leer(include_str!("../../../assets/guion/circulo_0.ron")).unwrap();
        Partida::nueva(guion, Mundo::default(), 7)
    }

    #[test]
    fn un_paso_de_historia_se_cuenta_con_su_cara_y_cuesta_su_rato() {
        let vida = VidaDelValle::default().0;
        let rutinas = crate::vecindario::cargar_rutinas();
        let mapa = crate::valle::cargar_mapa();
        let mut p = partida();
        // Lunes, pasada la una: Edda come sola en su casa.
        p.avanzar(6.2 * 3600.0);
        p.mover_a(Some("casa_edda"));
        p.acercarse(["edda".to_owned()].into());
        let oferta = a_mano(&p, &vida, &rutinas).expect("la mesa de Edda");
        assert_eq!(vida.accion(&oferta, &p.mundo), "Sentarte a su mesa");
        let (mut bitacora, mut dialogo) = (Bitacora::default(), Dialogo::default());
        let antes = p.instante_visible();
        hacer(
            &oferta,
            &vida,
            &rutinas,
            &mut p,
            &mut bitacora,
            &mut dialogo,
        );
        // El cuadro lleva la cara de Edda, pero quien cuenta es el narrador.
        assert_eq!(dialogo.voz(), Some(("edda".to_owned(), "")));
        let despues = p.instante_visible();
        assert!(despues.hora > antes.hora, "cuesta su rato");
        assert!(
            bitacora
                .notas()
                .iter()
                .any(|n| n.contains("El segundo plato"))
        );
        // Y queda en el cuaderno, en la hoja de «Gente».
        let paneles = Paneles::en_la_hoja(1);
        let (izquierda, derecha) = paginas(&p, &vida, &rutinas, &mapa, &paneles);
        assert!(izquierda.starts_with("Fichas   «Gente»   Costumbres"));
        assert!(
            izquierda.contains("» Edda   (su historia, a medias)"),
            "{izquierda}"
        );
        assert!(derecha.contains("«El segundo plato»") && derecha.contains("Me falta:"));
        assert!(!derecha.chars().any(|c| c.is_ascii_digit()), "{derecha}");
    }

    #[test]
    fn el_cursor_de_la_gente_siempre_se_ve() {
        for cuantas in 1..60 {
            for cursor in 0..cuantas {
                let desde = desde_donde_se_lee(cursor, cuantas, CABEN);
                assert!((desde..desde + CABEN).contains(&cursor));
                assert!(desde == 0 || desde + CABEN <= cuantas);
            }
        }
    }

    #[test]
    fn un_quehacer_sale_en_la_hoja_de_costumbres() {
        let vida = VidaDelValle::default().0;
        let rutinas = crate::vecindario::cargar_rutinas();
        let mapa = crate::valle::cargar_mapa();
        let mut p = partida();
        p.mover_a(Some("casa_narrador"));
        let oferta = a_mano(&p, &vida, &rutinas).expect("la luz de la mañana");
        let (mut bitacora, mut dialogo) = (Bitacora::default(), Dialogo::default());
        hacer(
            &oferta,
            &vida,
            &rutinas,
            &mut p,
            &mut bitacora,
            &mut dialogo,
        );
        // Lo cuenta el narrador: sin cara ni nombre.
        assert_eq!(dialogo.voz(), Some((String::new(), "")));
        assert_eq!(a_mano(&p, &vida, &rutinas), None, "una vez al día");
        let (izquierda, derecha) = paginas(&p, &vida, &rutinas, &mapa, &Paneles::en_la_hoja(2));
        assert!(
            izquierda.contains("Apuntar la luz, empezada."),
            "{izquierda}"
        );
        assert!(derecha.contains("tu casa, al amanecer"), "{derecha}");
    }
}
