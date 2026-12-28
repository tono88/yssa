//! Buscar a alguien: se elige a quién y una hoja, junto al narrador, apunta
//! hacia donde está esa persona, hasta dar con ella.
//!
//! La lista se abre con su tecla, como una hoja más del cuaderno, y con ella
//! abierta el Valle espera. Se puede buscar a los de siempre y a quien ya se
//! ha apuntado en el cuaderno. Dónde está cada cual no se decide aquí: se
//! mira el cuerpo, si anda por esta hoja del mapa, y si no lo que mandan el
//! guion y su rutina, en el mismo orden que `valle::elenco_en_escena`.

use bevy::prelude::*;
use yssa_core::partida::Partida;
use yssa_core::rutina::{Paradero, Rutinas};
use yssa_core::vida::Vida;

use crate::hojas::Hojas;
use crate::interfaz::{Letra, Movimiento, Piezas};
use crate::interiores::Interiores;
use crate::valle::{
    Bitacora, CamaraValle, ColumnaDelSitio, Dialogo, Juego, MapaDelValle, Narrador, Paneles, Vista,
    a_mundo, a_px, nombre, rumbo_a,
};
use crate::vecindario::{Personaje, RutinasDelValle};
use crate::vida::VidaDelValle;

/// La hoja de la lista: detrás de las del cuaderno, y solo con su tecla.
pub(crate) const HOJA: usize = crate::vida::HOJAS.len() + 6;
/// La tecla que abre la lista y la cierra.
pub(crate) const TECLA: KeyCode = KeyCode::KeyB;

/// Con quien el narrador trata desde siempre: no hace falta apuntarlos.
const DE_SIEMPRE: [&str; 9] = [
    "clara", "ari", "edda", "ilse", "emil", "joel", "mara", "bruno", "orla",
];

/// A qué distancia, en px del mapa, se ha dado ya con alguien.
const DAR_CON: f32 = 105.0;
/// Lo que se separa del narrador la hoja que guía, y su lado, en px.
const RADIO: f32 = 104.0;
const LADO: f32 = 60.0;
/// Cuántas personas caben en la página.
const CABEN: usize = 14;

/// A quién se busca.
#[derive(Resource, Default)]
pub(crate) struct Busqueda {
    a: Option<String>,
    rastro: Option<Rastro>,
}

/// Hacia dónde ir, en px del juego, y cómo se dice.
#[derive(Debug, Clone, PartialEq, Default)]
struct Rastro {
    hacia: Option<(f32, f32)>,
    dice: String,
    /// Está a la vista y a un paso.
    aqui: bool,
}

/// A quién se puede buscar ahora, por orden: los de siempre y luego los que
/// se han ido apuntando en el cuaderno.
pub(crate) fn gente(p: &Partida, vida: &Vida, rutinas: &Rutinas) -> Vec<String> {
    let mut todos: Vec<&str> = DE_SIEMPRE.to_vec();
    // Quien ha mandado llamar al narrador, aunque no lo conozca.
    todos.extend(
        p.eventos_abiertos()
            .filter_map(|(e, _)| e.aviso.as_ref().map(|l| l.quien.as_str())),
    );
    todos.extend(vida.conocidos(rutinas, &p.mundo));
    let mut salen: Vec<String> = Vec::new();
    for quien in todos {
        if crate::regreso::vive(p, quien)
            && crate::valle::anda_por_el_valle(quien)
            && !salen.iter().any(|q| q == quien)
        {
            salen.push(quien.to_owned());
        }
    }
    salen
}

/// La zona en la que está alguien, y si está dentro de su casa. Nada, si no
/// se sabe o si anda fuera del Valle.
fn zona_de<'a>(p: &'a Partida, rutinas: &'a Rutinas, quien: &str) -> Option<(&'a str, bool)> {
    if let Some((e, _)) = p
        .eventos_abiertos()
        .find(|(e, _)| e.aviso.as_ref().is_some_and(|l| l.quien == quien))
    {
        return Some((e.lugar.as_str(), false));
    }
    if quien == "emil" && crate::valle::emil_en_el_mirador(p) {
        return Some(("mirador", false));
    }
    if let Some(r) = p.guion.relecturas.iter().find(|r| {
        r.con == quien
            && p.mundo.en_la_mano.as_deref() == Some(r.ficha.as_str())
            && !p.mundo.hechos.contains(&r.id)
    }) && let Some(zona) = r
        .cuando
        .zona_pedida()
        .or_else(|| crate::valle::donde_suele_estar(quien))
    {
        return Some((zona, false));
    }
    match rutinas.paradero(quien, &p.mundo, &p.guion.llave)? {
        Paradero::Zona("fuera") | Paradero::Dentro("fuera") => None,
        Paradero::Zona(z) => Some((z, false)),
        Paradero::Dentro(z) => Some((z, true)),
    }
}

/// Por dónde queda una zona desde donde se está.
fn hacia_la_zona(
    p: &Partida,
    hojas: &Hojas,
    aqui: (f32, f32),
    zona: &str,
) -> Option<((f32, f32), String)> {
    let (hacia, por) = hojas.camino_a(zona, p.guion.circulo)?;
    Some((
        hacia,
        por.map_or_else(|| rumbo_a(aqui, hacia).to_owned(), str::to_owned),
    ))
}

/// El rastro de alguien. `cuerpo` es dónde se le ve (o la puerta por la que
/// entró), si es en esta hoja; `a_la_vista`, si no está dentro de una casa.
fn rastro(
    p: &Partida,
    rutinas: &Rutinas,
    hojas: &Hojas,
    aqui: (f32, f32),
    quien: &str,
    cuerpo: Option<((f32, f32), bool)>,
    salida: Option<(f32, f32)>,
) -> Rastro {
    let zona = zona_de(p, rutinas, quien);
    let sitio = zona.map(|(z, dentro)| {
        let n = hojas.mapas()[hojas.actual()].nombre_de_zona(z);
        if n == z {
            "por ahí".to_owned()
        } else if dentro {
            format!("{n}, dentro")
        } else {
            n.to_owned()
        }
    });
    if let Some((donde, a_la_vista)) = cuerpo {
        let lejos = (donde.0 - aqui.0).hypot(donde.1 - aqui.1);
        let rumbo = rumbo_a(aqui, donde);
        return Rastro {
            hacia: Some(donde),
            dice: match sitio {
                Some(s) => format!("{s}, {rumbo}"),
                None => en_mayuscula(rumbo),
            },
            aqui: a_la_vista && lejos <= DAR_CON,
        };
    }
    let Some((zona, _)) = zona else {
        return Rastro {
            dice: "Hoy no está en el Valle".to_owned(),
            ..default()
        };
    };
    let sitio = sitio.unwrap_or_default();
    if hojas.bajo_techo() {
        return Rastro {
            hacia: salida,
            dice: format!("Sal a la calle: {sitio}"),
            aqui: false,
        };
    }
    match hacia_la_zona(p, hojas, aqui, zona) {
        Some((hacia, rumbo)) => Rastro {
            hacia: Some(hacia),
            dice: format!("{sitio}, {rumbo}"),
            aqui: false,
        },
        None => Rastro {
            dice: sitio,
            ..default()
        },
    }
}

fn en_mayuscula(texto: &str) -> String {
    let mut letras = texto.chars();
    letras
        .next()
        .map(|c| c.to_uppercase().chain(letras).collect())
        .unwrap_or_default()
}

/// Las dos páginas: a quién y, de quien señala el cursor, dónde anda.
pub(crate) fn paginas(
    p: &Partida,
    vida: &Vida,
    rutinas: &Rutinas,
    hojas: &Hojas,
    paneles: &Paneles,
    aqui: (f32, f32),
) -> (String, String) {
    let quienes = gente(p, vida, rutinas);
    let mut izquierda = String::from("¿A quién buscas?\n");
    if quienes.is_empty() {
        izquierda += "\nDe los míos no queda nadie\na quien ir a buscar.";
        return (izquierda, String::new());
    }
    let cursor = paneles.cursor().min(quienes.len() - 1);
    let desde = crate::vida::desde_donde_se_lee(cursor, quienes.len(), CABEN);
    if desde > 0 {
        izquierda += "\n…";
    }
    for (i, quien) in quienes.iter().enumerate().skip(desde).take(CABEN) {
        let marca = if i == cursor { "»" } else { "·" };
        izquierda += &format!("\n{marca} {}", nombre(quien));
    }
    if desde + CABEN < quienes.len() {
        izquierda += "\n…";
    }
    let quien = &quienes[cursor];
    let r = rastro(p, rutinas, hojas, aqui, quien, None, None);
    (
        izquierda,
        format!(
            "{}\n\nA esta hora:\n{}.\n\nSi vas en su busca, una hoja te dirá hacia dónde andar hasta que des con {}.",
            nombre(quien),
            r.dice,
            nombre(quien)
        ),
    )
}

/// La tecla abre la lista, y la cierra; al elegir, se empieza a buscar.
#[allow(clippy::too_many_arguments)]
fn elegir(
    pulsadas: Res<crate::teclas::Pulsadas>,
    vista: Res<Vista>,
    (perfil, espera, hojas): (
        Res<crate::grieta::Perfil>,
        Res<crate::esperar::Espera>,
        Res<Hojas>,
    ),
    juego: Res<Juego>,
    (vida, rutinas): (Res<VidaDelValle>, Res<RutinasDelValle>),
    dialogo: Res<Dialogo>,
    encuentro: Res<crate::inercia::Encuentro>,
    visita: Res<crate::promesas::Visita>,
    mut paneles: ResMut<Paneles>,
    mut busqueda: ResMut<Busqueda>,
) {
    let abierta = paneles.cuaderno && paneles.hoja() == HOJA;
    if abierta {
        if pulsadas.una(TECLA) {
            paneles.cuaderno = false;
        } else if pulsadas.alguna(&[KeyCode::Enter, KeyCode::KeyF, KeyCode::KeyE]) {
            let quienes = gente(&juego.partida, &vida.0, &rutinas.0);
            busqueda.a = quienes.get(paneles.cursor()).cloned();
            busqueda.rastro = None;
            paneles.cuaderno = false;
        }
        return;
    }
    if !pulsadas.una(TECLA)
        || *vista != Vista::Valle
        || perfil.ocupado()
        || perfil.en_capsula
        || paneles.cuaderno
        || paneles.a_pantalla_limpia()
        || !dialogo.vacio()
        || hojas.cambiando()
        || espera.corriendo()
        || encuentro.en_curso()
        || visita.en_curso()
        || juego.partida.terminada()
        || crate::hojas::encerrado(&juego.partida)
    {
        return;
    }
    // Mientras se busca a alguien, la tecla lo deja.
    if busqueda.a.take().is_some() {
        busqueda.rastro = None;
        return;
    }
    paneles.abrir_por(HOJA);
}

/// Sigue la pista de quien se busca, y se da por hallado al llegar.
#[allow(clippy::too_many_arguments)]
fn seguir(
    juego: Res<Juego>,
    mapa: Res<MapaDelValle>,
    (hojas, interiores): (Res<Hojas>, Res<Interiores>),
    rutinas: Res<RutinasDelValle>,
    narrador: Query<&Transform, With<Narrador>>,
    cuerpos: Query<&Personaje>,
    mut busqueda: ResMut<Busqueda>,
    mut bitacora: ResMut<Bitacora>,
) {
    let Some(quien) = busqueda.a.clone() else {
        if busqueda.rastro.is_some() {
            busqueda.rastro = None;
        }
        return;
    };
    let p = &juego.partida;
    if hojas.cambiando() {
        return;
    }
    if !crate::regreso::vive(p, &quien) || crate::hojas::encerrado(p) {
        busqueda.a = None;
        return;
    }
    let Ok(n) = narrador.single() else { return };
    let aqui = a_px(&mapa.0, n.translation.truncate());
    let cuarto = hojas
        .bajo_techo()
        .then(|| interiores.cuarto_en(aqui))
        .flatten();
    let cuerpo = cuerpos
        .iter()
        .find(|c| c.quien == quien)
        .and_then(Personaje::donde_para)
        .filter(|((x, y), _)| {
            mapa.0.contiene(*x, *y)
                && (!hojas.bajo_techo() || cuarto.is_some_and(|c| c.tiene((*x, *y))))
        });
    let r = rastro(
        p,
        &rutinas.0,
        &hojas,
        aqui,
        &quien,
        cuerpo,
        cuarto.map(|c| c.llegada),
    );
    if r.aqui {
        bitacora.anotar(format!("Aquí está {}.", nombre(&quien)));
        busqueda.a = None;
        busqueda.rastro = None;
        return;
    }
    if busqueda.rastro.as_ref() != Some(&r) {
        busqueda.rastro = Some(r);
    }
}

// --- lo que se ve ----------------------------------------------------------

#[derive(Component)]
struct PapelDeBuscar;
#[derive(Component)]
struct LetraDeBuscar;
#[derive(Component)]
struct HojaQueGuia;

fn crear(
    mut commands: Commands,
    assets: Res<AssetServer>,
    piezas: Res<Piezas>,
    columna: Query<Entity, With<ColumnaDelSitio>>,
) {
    let Ok(columna) = columna.single() else {
        return;
    };
    let papel = commands
        .spawn((
            Node {
                max_width: Val::Px(360.0),
                padding: UiRect::axes(Val::Px(18.0), Val::Px(9.0)),
                display: Display::None,
                ..default()
            },
            PapelDeBuscar,
        ))
        .with_child(piezas.fondo(&assets, "rotulo_zona"))
        .with_child((
            Text::new(""),
            piezas.letra(&assets, Letra::Mano, 20.0),
            TextColor(piezas.mano()),
            LetraDeBuscar,
        ))
        .id();
    commands.entity(columna).add_child(papel);
    // Por debajo de los papeles: nunca tapa lo que se lee.
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: Val::Px(LADO),
            height: Val::Px(LADO),
            ..default()
        },
        ImageNode::new(assets.load("arte/interfaz/mapa/hoja_que_guia.png")),
        UiTransform::IDENTITY,
        GlobalZIndex(-1),
        Visibility::Hidden,
        HojaQueGuia,
    ));
}

#[allow(clippy::type_complexity)]
fn pintar(
    time: Res<Time>,
    (movimiento, escala, vista): (Res<Movimiento>, Res<UiScale>, Res<Vista>),
    (paneles, dialogo, hojas, mapa, busqueda): (
        Res<Paneles>,
        Res<Dialogo>,
        Res<Hojas>,
        Res<MapaDelValle>,
        Res<Busqueda>,
    ),
    perfil: Res<crate::grieta::Perfil>,
    camara: Query<(&Camera, &GlobalTransform), With<CamaraValle>>,
    narrador: Query<&GlobalTransform, With<Narrador>>,
    mut papel: Query<&mut Node, (With<PapelDeBuscar>, Without<HojaQueGuia>)>,
    mut letra: Query<&mut Text, With<LetraDeBuscar>>,
    mut hoja: Query<(&mut Node, &mut UiTransform, &mut Visibility), With<HojaQueGuia>>,
) {
    let libre = *vista == Vista::Valle
        && !perfil.en_capsula
        && !perfil.en_camara
        && !paneles.cuaderno
        && !paneles.a_pantalla_limpia();
    let visto = busqueda.a.as_ref().zip(busqueda.rastro.as_ref());
    if let Ok(mut n) = papel.single_mut() {
        let como = if libre && visto.is_some() {
            Display::Flex
        } else {
            Display::None
        };
        if n.display != como {
            n.display = como;
        }
    }
    if let (Some((quien, r)), Ok(mut t)) = (visto, letra.single_mut()) {
        let donde = if perfil.activo {
            "Arriba, en el Valle"
        } else {
            &r.dice
        };
        let dice = format!("Buscas a {}\n{donde}\nB  dejarlo", nombre(quien));
        if t.0 != dice {
            t.0 = dice;
        }
    }
    let Ok((mut nodo, mut giro, mut visible)) = hoja.single_mut() else {
        return;
    };
    let hacia = visto
        .and_then(|(_, r)| r.hacia)
        .filter(|_| libre && !perfil.activo && dialogo.vacio() && !hojas.cambiando());
    let (Some(hacia), Ok((camara, donde)), Ok(yo)) = (hacia, camara.single(), narrador.single())
    else {
        visible.set_if_neq(Visibility::Hidden);
        return;
    };
    let yo = yo.translation();
    // Se mira hacia dónde cae en la pantalla un punto cercano en esa
    // dirección: el sitio, si está lejos, puede quedar tras el horizonte.
    let rumbo = (a_mundo(&mapa.0, hacia) - yo.truncate()).normalize_or_zero();
    let en_pantalla = |punto: Vec3| camara.world_to_viewport(donde, punto).ok();
    let (Some(medio), Some(punta)) = (
        // A la altura del pecho, no de los pies.
        en_pantalla(yo + Vec3::new(0.0, 22.0, 0.0)),
        en_pantalla(yo + Vec3::new(rumbo.x * 40.0, 22.0 + rumbo.y * 40.0, 0.0)),
    ) else {
        visible.set_if_neq(Visibility::Hidden);
        return;
    };
    let d = (punta - medio).normalize_or_zero();
    if d == Vec2::ZERO {
        visible.set_if_neq(Visibility::Hidden);
        return;
    }
    let vaiven = if movimiento.reducido {
        0.0
    } else {
        (time.elapsed_secs() * 2.6).sin() * 5.0
    };
    let centro = medio / escala.0 + d * (RADIO + vaiven);
    let (izquierda, arriba) = (
        Val::Px(centro.x - LADO / 2.0),
        Val::Px(centro.y - LADO / 2.0),
    );
    if nodo.left != izquierda || nodo.top != arriba {
        nodo.left = izquierda;
        nodo.top = arriba;
    }
    // En su dibujo la punta mira a la derecha.
    let quiere = Rot2::radians(d.y.atan2(d.x));
    if giro.rotation != quiere {
        giro.rotation = quiere;
    }
    visible.set_if_neq(Visibility::Inherited);
}

pub struct BuscarPlugin;

impl Plugin for BuscarPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Busqueda>()
            // Detrás del papel del objetivo, en la misma columna.
            .add_systems(PostStartup, crear.after(crate::objetivo::crear))
            .add_systems(
                Update,
                (elegir, seguir, pintar)
                    .chain()
                    .after(crate::valle::hacer_lo_de_cada_dia)
                    .before(crate::valle::InterfazEscrita),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn todo() -> (Hojas, Rutinas, Vida) {
        (
            Hojas::nuevas(crate::valle::cargar_mapa()),
            crate::vecindario::cargar_rutinas(),
            VidaDelValle::default().0,
        )
    }

    fn partida(circulo: u8) -> Partida {
        crate::valle::juego_de_circulo(circulo).partida
    }

    #[test]
    fn a_los_de_siempre_se_les_encuentra_a_cualquier_hora() {
        let (hojas, rutinas, vida) = todo();
        let aqui = hojas.mapas()[crate::hojas::VALLE].centro();
        for circulo in 0..=2 {
            let mut p = partida(circulo);
            for _ in 0..(7 * 6) {
                for quien in gente(&p, &vida, &rutinas) {
                    let r = rastro(&p, &rutinas, &hojas, aqui, &quien, None, None);
                    assert!(!r.dice.contains('_'), "{quien}: {r:?}");
                    if DE_SIEMPRE.contains(&quien.as_str()) {
                        assert!(r.hacia.is_some(), "{circulo} {quien}: {r:?}");
                    }
                }
                p.avanzar(4.0 * 3600.0);
            }
        }
    }

    #[test]
    fn se_dice_el_mismo_sitio_en_el_que_se_le_ve() {
        let (hojas, rutinas, _) = todo();
        let mapa = &hojas.mapas()[crate::hojas::VALLE];
        let mut p = partida(0);
        p.mundo.fichas.insert("algo_muy_largo".into());
        p.llevar(Some("algo_muy_largo"));
        assert_eq!(zona_de(&p, &rutinas, "emil"), Some(("mirador", false)));
        let escena = crate::valle::elenco_en_escena(&p, mapa, &[], mapa.centro());
        let (_, donde) = escena.iter().find(|(q, _)| q == "emil").unwrap();
        let r = rastro(
            &p,
            &rutinas,
            &hojas,
            *donde,
            "emil",
            Some((*donde, true)),
            None,
        );
        assert!(r.aqui && r.dice.starts_with("Mirador"), "{r:?}");
        // Quien está dentro de su casa no se da por hallado en la puerta.
        let r = rastro(
            &p,
            &rutinas,
            &hojas,
            *donde,
            "emil",
            Some((*donde, false)),
            None,
        );
        assert!(!r.aqui);
    }

    #[test]
    fn en_el_ultimo_circulo_no_se_busca_a_los_de_antes() {
        let (hojas, rutinas, vida) = todo();
        let p = partida(6);
        let quienes = gente(&p, &vida, &rutinas);
        assert!(
            quienes.iter().all(|q| !DE_SIEMPRE.contains(&q.as_str())),
            "{quienes:?}"
        );
        let (izquierda, _) = paginas(
            &p,
            &vida,
            &rutinas,
            &hojas,
            &Paneles::en_la_hoja(HOJA),
            (0.0, 0.0),
        );
        assert!(izquierda.contains("nadie"), "{izquierda}");
    }
}
