//! El oficio en el mapa: recoger, sembrar y hacer cosas con la misma tecla
//! de lo de cada día, y la hoja del cuaderno que lleva la cuenta.
//!
//! Las reglas están en `yssa_core::oficio`; aquí se ofrecen, se cuentan en
//! pantalla, se cobran en tiempo y se apuntan.

use bevy::prelude::*;
use yssa_core::guion::Mundo;
use yssa_core::mapa::Mapa;
use yssa_core::oficio::{Faena, Oficio};
use yssa_core::partida::{Partida, Suceso};
use yssa_core::vida::Vida;

use crate::valle::{Bitacora, Dialogo, Juego, Paneles};

const OFICIO_RON: &str = include_str!("../../../assets/progresion/oficio.ron");

/// La hoja del cuaderno que lleva el oficio (su puesto en `vida::HOJAS`).
pub(crate) const HOJA: usize = 3;

#[derive(Resource)]
pub struct OficioDelValle(pub Oficio);

impl Default for OficioDelValle {
    fn default() -> Self {
        OficioDelValle(Oficio::leer(OFICIO_RON).expect("oficio.ron debe cargar"))
    }
}

/// La faena que hay a mano en ese punto del mapa.
pub(crate) fn a_mano(partida: &Partida, oficio: &Oficio, aqui: (f32, f32)) -> Option<Faena> {
    oficio.a_mano(aqui, &partida.mundo)
}

fn costumbre_de(faena: &Faena) -> &'static str {
    match faena {
        Faena::Recoger { .. } => "recoger",
        _ => "huerto",
    }
}

/// Hace la faena: la cuenta, apunta lo que haya que apuntar y cobra su
/// rato. Devuelve lo que pasó en el Valle mientras tanto.
pub(crate) fn hacer(
    faena: &Faena,
    oficio: &Oficio,
    vida: &Vida,
    partida: &mut Partida,
    bitacora: &mut Bitacora,
    dialogo: &mut Dialogo,
) -> Vec<Suceso> {
    let costumbre = costumbre_de(faena);
    let antes = vida.grado(&partida.mundo, costumbre);
    let grado = |m: &Mundo, c: &str| vida.grado(m, c);
    let mut hecho = oficio.hacer(faena, &mut partida.mundo, &grado);
    if hecho.texto.is_empty() {
        return Vec::new();
    }
    vida.al_repetir(costumbre, antes, &mut partida.mundo, &mut hecho);
    dialogo.contar_de("", &hecho.texto);
    for nota in hecho.notas {
        bitacora.anotar(nota);
    }
    partida.avanzar(hecho.minutos as f64 * 60.0)
}

/// Las dos páginas de la hoja de «Oficio».
pub(crate) fn paginas(
    partida: &Partida,
    oficio: &Oficio,
    vida: &Vida,
    mapa: &Mapa,
    paneles: &Paneles,
) -> (String, String) {
    let grado = |m: &Mundo, c: &str| vida.grado(m, c);
    let lugar = |z: &str| crate::vida::lugar(mapa, z);
    let cursor = paneles.cursor().min(oficio.recetas.len().saturating_sub(1));
    let (mut izquierda, derecha) = oficio.hoja(&partida.mundo, cursor, &grado, &lugar);
    // Quien sabe leer el aire apunta lo que viene.
    if partida.mundo.habilidades.contains("pronostico")
        && let Some(i) = partida.mundo.instante
    {
        izquierda += &format!("\n\nEl aire\n{}", yssa_core::clima::manana(i));
    }
    (
        format!("{}\n\n{izquierda}", crate::vida::pestanas(HOJA)),
        derecha,
    )
}

/// Hace una receta donde se está: lo cuenta, lo apunta y cobra el rato.
/// Si no sale, devuelve por qué.
pub(crate) fn fabricar(
    id: &str,
    oficio: &Oficio,
    vida: &Vida,
    partida: &mut Partida,
    bitacora: &mut Bitacora,
    dialogo: &mut Dialogo,
) -> Result<Vec<Suceso>, String> {
    let grado = |m: &Mundo, c: &str| vida.grado(m, c);
    let hecho = oficio.fabricar(id, &mut partida.mundo, &grado)?;
    dialogo.contar_de("", &hecho.texto);
    let nombre = oficio
        .recetas
        .iter()
        .find(|r| r.id == id)
        .map_or(id.to_owned(), |r| r.nombre.to_lowercase());
    bitacora.anotar(format!("Hecho: {nombre}."));
    Ok(partida.avanzar(hecho.minutos as f64 * 60.0))
}

/// Con el cuaderno abierto por «Oficio», F hace lo que señala el cursor.
fn hacer_en_el_cuaderno(
    pulsadas: Res<crate::teclas::Pulsadas>,
    oficio: Res<OficioDelValle>,
    vida: Res<crate::vida::VidaDelValle>,
    mapa: Res<crate::valle::MapaDelValle>,
    mut juego: ResMut<Juego>,
    mut bitacora: ResMut<Bitacora>,
    mut dialogo: ResMut<Dialogo>,
    mut paneles: ResMut<Paneles>,
) {
    if !paneles.cuaderno
        || paneles.hoja() != HOJA
        || !dialogo.vacio()
        || !pulsadas.una(crate::valle::TECLA_DE_HACER)
    {
        return;
    }
    // Antes de mirar lo que hay, lo sembrado se pone al día.
    oficio.0.poner_al_dia(&mut juego.partida.mundo);
    let Some(receta) = oficio.0.recetas.get(paneles.cursor()) else {
        return;
    };
    let id = receta.id.clone();
    let nombre = receta.nombre.clone();
    match fabricar(
        &id,
        &oficio.0,
        &vida.0,
        &mut juego.partida,
        &mut bitacora,
        &mut dialogo,
    ) {
        Ok(sucesos) => {
            paneles.cuaderno = false;
            crate::valle::contar(
                &juego.partida,
                &mapa.0,
                sucesos,
                &mut bitacora,
                &mut dialogo,
                Some(&mut paneles),
            );
        }
        Err(falta) => bitacora.anotar(format!("{nombre}: {falta}.")),
    }
}

/// Cada día nuevo, lo sembrado crece y el depósito sube (o no).
fn poner_al_dia(oficio: Res<OficioDelValle>, mut juego: ResMut<Juego>, mut visto: Local<i32>) {
    let Some(i) = juego.partida.mundo.instante else {
        return;
    };
    let hoy = yssa_core::clima::dia_de(i) as i32 + 1;
    if *visto != hoy {
        *visto = hoy;
        oficio.0.poner_al_dia(&mut juego.partida.mundo);
    }
}

pub struct OficioPlugin;

impl Plugin for OficioPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<OficioDelValle>()
            .add_systems(Update, (poner_al_dia, hacer_en_el_cuaderno));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_todo_lo_que_se_recoge_se_llega_y_nada_estorba_en_una_puerta() {
        let oficio = OficioDelValle::default().0;
        let mapa = crate::valle::cargar_mapa();
        let casa = mapa.puerta_de("casa_narrador").unwrap();
        for s in oficio.sitios.iter().filter(|s| s.con.is_none()) {
            let (x, y) = s.sitio;
            // Desde al lado se alcanza con la mano.
            let (px, py) = mapa.caminable_cerca(x, y);
            assert!((px - x).hypot(py - y) < 24.0, "{}: {px}, {py}", s.id);
            assert!(
                mapa.camino((casa.x, casa.y), (px, py)).is_some(),
                "{}",
                s.id
            );
            // En la puerta, la F y los pasos son para entrar.
            for p in &mapa.datos.puertas {
                let lejos = (p.x - x).hypot(p.y - y);
                assert!(lejos > 40.0, "{} está en la puerta de {}", s.id, p.zona);
            }
        }
    }

    #[test]
    fn una_faena_se_cuenta_se_cobra_y_hace_costumbre() {
        let oficio = OficioDelValle::default().0;
        let vida = crate::vida::VidaDelValle::default().0;
        let mut juego = crate::valle::juego_de_prueba();
        let (mut bitacora, mut dialogo) = (Bitacora::default(), Dialogo::default());
        let sitio = oficio.sitios.iter().find(|s| s.con.is_none()).unwrap();
        let faena = a_mano(&juego.partida, &oficio, sitio.sitio).expect("algo que recoger");
        let antes = juego.partida.instante();
        hacer(
            &faena,
            &oficio,
            &vida,
            &mut juego.partida,
            &mut bitacora,
            &mut dialogo,
        );
        assert!(!dialogo.vacio());
        assert_ne!(juego.partida.instante(), antes, "recoger lleva su rato");
        assert_eq!(vida.grado(&juego.partida.mundo, "recoger"), 1);
        assert_eq!(a_mano(&juego.partida, &oficio, sitio.sitio), None);
        // La hoja lo enseña.
        let mapa = crate::valle::cargar_mapa();
        let paneles = Paneles::en_la_hoja(HOJA);
        let (izquierda, derecha) = paginas(&juego.partida, &oficio, &vida, &mapa, &paneles);
        assert!(
            izquierda.contains("«Oficio»") && izquierda.contains(&sitio.da),
            "{izquierda}"
        );
        assert!(
            derecha.contains("Cordel") && derecha.contains("La franja de cultivo"),
            "{derecha}"
        );
        assert!(!izquierda.contains("Mañana"), "{izquierda}");
        // El tiempo de mañana va con lo que se lleva, a la izquierda.
        juego.partida.mundo.habilidades.insert("pronostico".into());
        let (izquierda, _) = paginas(&juego.partida, &oficio, &vida, &mapa, &paneles);
        assert!(izquierda.contains("Mañana"), "{izquierda}");
    }
}
