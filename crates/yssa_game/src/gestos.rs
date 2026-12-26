//! Lo que se toma y lo que se hace, a la vista en quien lo hace.
//!
//! Cuando el narrador recoge algo, siembra, riega, fabrica, compra el pan o
//! apunta en el cuaderno, se le ve el objeto subir a la mano y quedarse un
//! momento. La gente del Valle lleva en la mano lo que pide lo que está
//! haciendo a esa hora (la taza de Emil, la regadera de Edda, el cesto del
//! mercado), según su rutina. Los dibujos salen de `tools/arte/objetos.py`.
//!
//! Nada de esto cambia las reglas: solo se mira la partida y se pinta.

use std::collections::HashMap;

use bevy::prelude::*;

use crate::relieve::SeTine;
use crate::valle::{DelMapa, Juego, Narrador, Vista};
use crate::vecindario::{Personaje, RutinasDelValle};

/// Los objetos, en el orden de las celdas de la hoja.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Objeto {
    Fibra,
    Semilla,
    Sedimento,
    Madera,
    Fruto,
    Cordel,
    Cuerda,
    Tabla,
    Vela,
    Pan,
    Taza,
    Cuaderno,
    Regadera,
    Herramienta,
    Cesto,
    Olla,
    Placa,
    Mochila,
    Trapo,
    Lampara,
}

const HOJA: &str = "arte/valle/objetos/objetos.png";
const CELDA: u32 = 64;
const COLUMNAS: u32 = 5;
const FILAS: u32 = 4;
/// Lo que mide un objeto en la mano, frente a su dibujo.
const ESCALA: f32 = 0.3;
/// A qué altura queda la mano, desde los pies, y cuánto se aparta del cuerpo.
const MANO: Vec2 = Vec2::new(9.0, 24.0);
/// Lo que tarda en subir a la mano, lo que se queda y lo que tarda en irse.
const SUBE_S: f32 = 0.4;
const DURA_S: f32 = 3.2;
const SE_VA_S: f32 = 0.5;
/// Cuántos objetos puede haber a la vez en el mapa.
const MANOS: usize = 14;

impl Objeto {
    /// El de una materia o de algo hecho con ellas (`oficio.ron`).
    fn de_materia(materia: &str) -> Option<Objeto> {
        Some(match materia {
            "fibra" => Objeto::Fibra,
            "semilla" => Objeto::Semilla,
            "sedimento" => Objeto::Sedimento,
            "madera" => Objeto::Madera,
            "fruto" => Objeto::Fruto,
            "cordel" => Objeto::Cordel,
            "cuerda" => Objeto::Cuerda,
            "tabla" => Objeto::Tabla,
            "vela" => Objeto::Vela,
            _ => return None,
        })
    }

    /// El de una costumbre del narrador (`vida.ron`), si se hace con algo.
    fn de_costumbre(costumbre: &str) -> Option<Objeto> {
        Some(match costumbre {
            "pan" => Objeto::Pan,
            "comedor" => Objeto::Taza,
            "luz" => Objeto::Cuaderno,
            "banco" => Objeto::Herramienta,
            _ => return None,
        })
    }
}

/// Lo que alguien lleva en la mano mientras hace lo que dice su rutina.
/// Se busca por lo que nombra la frase; si no nombra nada, no lleva nada.
pub(crate) fn de_lo_que_hace(hace: &str) -> Option<Objeto> {
    let hace = hace.to_lowercase();
    const PISTAS: [(&[&str], Objeto); 12] = [
        (&["taza"], Objeto::Taza),
        (&["riega"], Objeto::Regadera),
        (&["cordel"], Objeto::Cordel),
        (&["mochila"], Objeto::Mochila),
        (&["placa", "visor"], Objeto::Placa),
        (&["mercado", "vende comida", "cesto"], Objeto::Cesto),
        (&["olla", "sirve"], Objeto::Olla),
        (&["trapo", "seca ropa", "recoge despacio"], Objeto::Trapo),
        (&["guardia de noche", "lámpara"], Objeto::Lampara),
        (
            &[
                "madera",
                "lija",
                "repara",
                "herramienta",
                "tornillos",
                "fusibles",
            ],
            Objeto::Herramienta,
        ),
        (&["cuerdas", "rutas"], Objeto::Cuerda),
        (
            &["apunta", "anota lo", "cuentas", "pasa a tabla", "tableros"],
            Objeto::Cuaderno,
        ),
    ];
    PISTAS
        .iter()
        .find(|(pistas, _)| pistas.iter().any(|p| hace.contains(p)))
        .map(|(_, o)| *o)
}

/// Lo que el narrador acaba de tomar o de usar, mirando qué cambió en lo
/// que la partida lleva apuntado.
fn de_lo_que_cambio(antes: &HashMap<String, i32>, ahora: &HashMap<String, i32>) -> Option<Objeto> {
    let mut visto = None;
    for (clave, valor) in ahora {
        let era = antes.get(clave).copied().unwrap_or(0);
        if *valor == era {
            continue;
        }
        let objeto = if let Some(materia) = clave.strip_prefix("m_") {
            // Lo que aumenta se acaba de tomar o de hacer.
            (*valor > era)
                .then(|| Objeto::de_materia(materia))
                .flatten()
        } else if let Some(costumbre) = clave.strip_prefix("c_") {
            (*valor > era)
                .then(|| Objeto::de_costumbre(costumbre))
                .flatten()
        } else if clave.starts_with('b') && clave.ends_with("_riego") {
            Some(Objeto::Regadera)
        } else if clave.starts_with('b') && clave.ends_with("_abono") {
            Some(Objeto::Sedimento)
        } else if clave.starts_with('b') && clave.ends_with("_dia") && *valor != 0 {
            Some(Objeto::Semilla)
        } else {
            None
        };
        // Lo hecho (un cordel, una vela) se ve antes que lo gastado en hacerlo.
        let hecho = matches!(
            objeto,
            Some(Objeto::Cordel | Objeto::Cuerda | Objeto::Tabla | Objeto::Vela)
        );
        if objeto.is_some() && (visto.is_none() || hecho) {
            visto = objeto;
        }
    }
    visto
}

/// Dónde está un objeto que sube a la mano: de 0 (en el suelo) a 1.
fn subida(edad: f32) -> f32 {
    let t = (edad / SUBE_S).clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

/// Cuánto se ve: entero, y al final se va.
fn presencia(edad: f32) -> f32 {
    ((DURA_S - edad) / SE_VA_S).clamp(0.0, 1.0)
}

#[derive(Resource, Default)]
pub(crate) struct Gestos {
    /// Lo que el narrador tiene en la mano y hace cuánto lo tomó.
    narrador: Option<(Objeto, f32)>,
    /// Las fichas y las cuentas del cuadro anterior.
    antes: Option<(usize, HashMap<String, i32>)>,
}

impl Gestos {
    /// El narrador toma esto: se le ve en la mano un momento.
    pub(crate) fn tomar(&mut self, objeto: Objeto) {
        self.narrador = Some((objeto, 0.0));
    }
}

/// Una mano del mapa: la primera es la del narrador.
#[derive(Component)]
struct EnLaMano(usize);

fn preparar(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut rejillas: ResMut<Assets<TextureAtlasLayout>>,
) {
    let rejilla = rejillas.add(TextureAtlasLayout::from_grid(
        UVec2::splat(CELDA),
        COLUMNAS,
        FILAS,
        None,
        None,
    ));
    for i in 0..MANOS {
        commands.spawn((
            Sprite::from_atlas_image(
                assets.load(HOJA),
                TextureAtlas {
                    layout: rejilla.clone(),
                    index: 0,
                },
            ),
            Transform::from_scale(Vec3::splat(ESCALA)),
            Visibility::Hidden,
            EnLaMano(i),
            crate::tercera::DePie,
            SeTine,
            DelMapa,
        ));
    }
}

/// Mira qué ha tomado o hecho el narrador desde el cuadro anterior.
fn fijarse_en_el_narrador(time: Res<Time>, juego: Res<Juego>, mut gestos: ResMut<Gestos>) {
    let mundo = &juego.partida.mundo;
    let ahora = (mundo.fichas.len(), mundo.claves.clone());
    if let Some((fichas, claves)) = &gestos.antes {
        if let Some(objeto) = de_lo_que_cambio(claves, &ahora.1) {
            gestos.tomar(objeto);
        } else if ahora.0 > *fichas {
            // Una ficha nueva: se le ve apuntarla.
            gestos.tomar(Objeto::Cuaderno);
        }
    }
    if gestos.antes.as_ref() != Some(&ahora) {
        gestos.antes = Some(ahora);
    }
    if let Some((_, edad)) = &mut gestos.narrador {
        *edad += time.delta_secs();
        if *edad >= DURA_S {
            gestos.narrador = None;
        }
    }
}

/// Pone cada objeto en la mano de quien lo lleva.
fn llevar_en_la_mano(
    time: Res<Time>,
    juego: Res<Juego>,
    gestos: Res<Gestos>,
    rutinas: Res<RutinasDelValle>,
    vista: Res<Vista>,
    perfil: Res<crate::grieta::Perfil>,
    (ademan, reposos): (Res<crate::ademanes::Ademan>, Res<crate::reposo::Reposos>),
    narrador: Query<(&Transform, &crate::valle::Figura), (With<Narrador>, Without<EnLaMano>)>,
    gente: Query<(&Personaje, &Transform), Without<EnLaMano>>,
    mut manos: Query<(&EnLaMano, &mut Sprite, &mut Transform, &mut Visibility)>,
) {
    let se_ve = *vista == Vista::Valle && !perfil.ocupado();
    // Quién lleva qué, dónde tiene los pies, cuánto ha subido y cuánto se ve.
    let mut llevan: Vec<(Objeto, Vec3, f32, f32)> = Vec::new();
    let mut en_la_mano = MANO;
    let del_narrador =
        gestos
            .narrador
            .zip(narrador.single().ok())
            .map(|((objeto, edad), (t, figura))| {
                // Con un gesto en marcha, el objeto va donde va la mano.
                let mano = ademan
                    .a_la_vista()
                    .and_then(|(gesto, s)| reposos.mano(figura.direccion(), gesto, s));
                en_la_mano = mano.unwrap_or(MANO);
                (objeto, t.translation, subida(edad), presencia(edad))
            });
    if se_ve {
        let p = &juego.partida;
        for (persona, t) in &gente {
            if persona.cuerpo.presencia < 0.99 {
                continue;
            }
            let lleva = rutinas
                .0
                .tramo(persona.quien, &p.mundo, &p.guion.llave)
                .and_then(|(_, tramo)| de_lo_que_hace(&tramo.hace));
            if let Some(objeto) = lleva {
                // Un vaivén pequeño, distinto en cada uno.
                let fase = persona.quien.len() as f32 * 1.7;
                let vaiven = (time.elapsed_secs() * 1.6 + fase).sin() * 0.04;
                llevan.push((objeto, t.translation, 1.0 + vaiven, 1.0));
            }
        }
    }
    for (mano, mut dibujo, mut sitio, mut visible) in &mut manos {
        let lleva = match mano.0 {
            0 => del_narrador.filter(|_| se_ve),
            n => llevan.get(n - 1).copied(),
        };
        let Some((objeto, pies, arriba, cuanto)) = lleva else {
            visible.set_if_neq(Visibility::Hidden);
            continue;
        };
        if let Some(atlas) = &mut dibujo.texture_atlas {
            atlas.index = objeto as usize;
        }
        dibujo.color.set_alpha(cuanto);
        let suya = if mano.0 == 0 { en_la_mano } else { MANO };
        sitio.translation = pies + Vec3::new(suya.x, 4.0 + (suya.y - 4.0) * arriba, 0.02);
        // Al subir crece un poco, como algo que se levanta del suelo.
        sitio.scale = Vec3::splat(ESCALA * (0.7 + 0.3 * arriba.min(1.0)));
        visible.set_if_neq(Visibility::Inherited);
    }
}

pub struct GestosPlugin;

impl Plugin for GestosPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Gestos>()
            .add_systems(Startup, preparar)
            .add_systems(
                PostUpdate,
                (fijarse_en_el_narrador, llevar_en_la_mano).chain(),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_hoja_de_objetos_tiene_una_celda_para_cada_uno() {
        let hoja = format!("{}/../../assets/{HOJA}", env!("CARGO_MANIFEST_DIR"));
        let bytes = std::fs::read(&hoja).unwrap_or_else(|_| panic!("falta {hoja}"));
        let ancho = u32::from_be_bytes(bytes[16..20].try_into().unwrap());
        let alto = u32::from_be_bytes(bytes[20..24].try_into().unwrap());
        assert_eq!((ancho, alto), (COLUMNAS * CELDA, FILAS * CELDA));
        assert_eq!(Objeto::Lampara as u32, COLUMNAS * FILAS - 1);
    }

    #[test]
    fn lo_que_se_toma_se_ve_en_la_mano() {
        let antes: HashMap<String, i32> = [("m_fibra".to_string(), 1)].into();
        let mut ahora = antes.clone();
        assert_eq!(de_lo_que_cambio(&antes, &ahora), None);
        ahora.insert("m_fibra".into(), 2);
        assert_eq!(de_lo_que_cambio(&antes, &ahora), Some(Objeto::Fibra));
        // Al hacer un cordel se gasta fibra: se ve el cordel, no la fibra.
        let mut hecho = antes.clone();
        hecho.insert("m_fibra".into(), 0);
        hecho.insert("m_cordel".into(), 1);
        assert_eq!(de_lo_que_cambio(&antes, &hecho), Some(Objeto::Cordel));
        // Regar, sembrar y comprar el pan también se ven.
        let mut riego = antes.clone();
        riego.insert("b0_riego".into(), 4);
        assert_eq!(de_lo_que_cambio(&antes, &riego), Some(Objeto::Regadera));
        let mut siembra = antes.clone();
        siembra.insert("b1_dia".into(), 3);
        assert_eq!(de_lo_que_cambio(&antes, &siembra), Some(Objeto::Semilla));
        let mut pan = antes.clone();
        pan.insert("c_pan".into(), 1);
        assert_eq!(de_lo_que_cambio(&antes, &pan), Some(Objeto::Pan));
        // Lo que no es de tomar no enseña nada.
        let mut otra = antes.clone();
        otra.insert("ciclos".into(), 2);
        assert_eq!(de_lo_que_cambio(&antes, &otra), None);
    }

    #[test]
    fn la_gente_lleva_lo_que_pide_su_rutina() {
        assert_eq!(
            de_lo_que_hace("Llega al instituto con la taza en la mano y el abrigo mal puesto."),
            Some(Objeto::Taza)
        );
        assert_eq!(
            de_lo_que_hace("Riega y revisa los frascos del fondo."),
            Some(Objeto::Regadera)
        );
        assert_eq!(
            de_lo_que_hace("Lija, encola, deja secar. No apura nada."),
            Some(Objeto::Herramienta)
        );
        assert_eq!(
            de_lo_que_hace("Se sienta al pie del grande. No hace nada que se pueda anotar."),
            None
        );
        // Las rutinas del guion dan objeto a más de uno.
        let rutinas = crate::vecindario::cargar_rutinas();
        let con_objeto = rutinas
            .personajes
            .iter()
            .flat_map(|p| p.tramos.iter())
            .filter(|t| de_lo_que_hace(&t.hace).is_some())
            .count();
        assert!(con_objeto >= 10, "{con_objeto}");
    }

    #[test]
    fn el_objeto_sube_a_la_mano_y_luego_se_va() {
        assert_eq!(subida(0.0), 0.0);
        assert!(subida(SUBE_S / 2.0) > 0.5);
        assert_eq!(subida(SUBE_S), 1.0);
        assert_eq!(presencia(0.0), 1.0);
        assert_eq!(presencia(DURA_S), 0.0);
    }
}
