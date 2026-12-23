//! Los atajos que van cosiendo el Valle: una cuerda propia tendida en una
//! argolla, la canaleta que une las grietas con las galerías y el portón
//! que saca de las galerías a la calle de Edda.
//!
//! Todos se abren una vez, desde el lado al que se llega dando la vuelta, y
//! quedan abiertos (clave `at_<id>` del mundo, que se guarda). Dónde están
//! lo dicen los escenarios (`assets/mundo/*.ron`).

use bevy::prelude::*;
use yssa_core::perfil::Escenario;

use crate::grieta::{DeRegion, Escena, Perfil};
use crate::valle::{Bitacora, Dialogo, Juego, MapaDelValle, Narrador, Vista, a_mundo, a_px};

/// A qué distancia del portón, por fuera, se puede entrar.
const CERCA_DEL_PORTON: f32 = 60.0;

fn abierto(juego: &Juego, id: &str) -> bool {
    juego.partida.mundo.claves.contains_key(&format!("at_{id}"))
}

fn abrir(juego: &mut Juego, id: &str) {
    juego.partida.mundo.claves.insert(format!("at_{id}"), 1);
}

/// La salida que queda a mano desde un punto del mapa, si ya está abierta:
/// la región y el sitio en el que se aparece dentro.
pub(crate) fn porton_a_mano(
    perfil: &Perfil,
    juego: &Juego,
    px: (f32, f32),
) -> Option<(usize, (f32, f32), &'static str)> {
    if perfil.ocupado() {
        return None;
    }
    (0..perfil.cuantas()).find_map(|cual| {
        perfil
            .escenario_de(cual)
            .salidas
            .iter()
            .find(|s| {
                abierto(juego, &s.id)
                    && (px.0 - s.en_el_mapa.0).hypot(px.1 - s.en_el_mapa.1) <= CERCA_DEL_PORTON
            })
            .map(|s| (cual, s.sitio, "Entrar por el portón de las galerías"))
    })
}

/// Lo que E hace con el atajo que haya delante, y si se puede.
#[derive(Debug, Clone, PartialEq)]
enum Gesto {
    Tender(String),
    SinCuerda,
    Destrancar(String),
    Atrancada,
    Pasar(usize, (f32, f32)),
    AOscuras,
    AbrirPorton(String, (f32, f32)),
    Salir((f32, f32)),
}

impl Gesto {
    fn pista(&self) -> &'static str {
        match self {
            Gesto::Tender(_) => "E  echar tu cuerda a la argolla",
            Gesto::SinCuerda => "Arriba hay una argolla. Haría falta una cuerda",
            Gesto::Destrancar(_) => "E  quitar la tranca de la canaleta",
            Gesto::Atrancada => "La canaleta está atrancada por el otro lado",
            Gesto::Pasar(..) => "E  pasar por la canaleta",
            Gesto::AOscuras => "La canaleta: sin una luz no se entra",
            Gesto::AbrirPorton(..) => "E  quitar la tranca del portón",
            Gesto::Salir(_) => "E  salir por el portón",
        }
    }
}

fn gesto(perfil: &Perfil, juego: &Juego, e: &Escenario) -> Option<Gesto> {
    let c = &perfil.cuerpo;
    let mundo = &juego.partida.mundo;
    if let Some(a) = e.argolla_a_mano(c).filter(|a| !abierto(juego, &a.id)) {
        return Some(if yssa_core::oficio::lleva(mundo, "cuerda") > 0 {
            Gesto::Tender(a.id.clone())
        } else {
            Gesto::SinCuerda
        });
    }
    if let Some(p) = e.pasadizo_a_mano(c) {
        let cual = perfil.cual_es(&p.a)?;
        return Some(if !abierto(juego, &p.id) {
            if p.abre {
                Gesto::Destrancar(p.id.clone())
            } else {
                Gesto::Atrancada
            }
        } else if cual == crate::grieta::GALERIAS && !crate::galerias::tiene_luz(mundo) {
            Gesto::AOscuras
        } else {
            Gesto::Pasar(cual, p.llega)
        });
    }
    e.salida_a_mano(c).map(|s| {
        if abierto(juego, &s.id) {
            Gesto::Salir(s.en_el_mapa)
        } else {
            Gesto::AbrirPorton(s.id.clone(), s.en_el_mapa)
        }
    })
}

fn usar(
    pulsadas: Res<crate::teclas::Pulsadas>,
    vista: Res<Vista>,
    mapa: Res<MapaDelValle>,
    oficio: Res<crate::oficio::OficioDelValle>,
    dialogo: Res<Dialogo>,
    mut perfil: ResMut<Perfil>,
    mut juego: ResMut<Juego>,
    mut bitacora: ResMut<Bitacora>,
    mut narrador: Query<&mut Transform, With<Narrador>>,
) {
    perfil.pista_de_atajo = None;
    if *vista != Vista::Valle || !dialogo.vacio() {
        return;
    }
    let accion = pulsadas.una(KeyCode::KeyE);
    let mut llevar_al_mapa = |px: (f32, f32)| {
        if let Ok(mut n) = narrador.single_mut() {
            let donde = a_mundo(&mapa.0, px);
            n.translation.x = donde.x;
            n.translation.y = donde.y;
        }
    };
    if !perfil.activo {
        // Desde la calle, por un portón ya abierto.
        let Some(aqui) = narrador
            .single()
            .ok()
            .map(|n| a_px(&mapa.0, n.translation.truncate()))
        else {
            return;
        };
        if accion && let Some((cual, sitio, _)) = porton_a_mano(&perfil, &juego, aqui) {
            perfil.pasar_a(cual, sitio);
        }
        return;
    }
    if perfil.en_camara || perfil.ocupado_cambiando() {
        return;
    }
    let e = perfil.escenario.clone();
    let Some(g) = gesto(&perfil, &juego, &e) else {
        return;
    };
    perfil.pista_de_atajo = Some(g.pista());
    if !accion {
        return;
    }
    match g {
        Gesto::Tender(id) => {
            if oficio.0.gastar(&mut juego.partida.mundo, "cuerda") {
                abrir(&mut juego, &id);
                bitacora.anotar(
                    "Echo mi cuerda a la argolla y la afirmo. Desde hoy se sube y se baja por aquí."
                        .into(),
                );
            }
        }
        Gesto::Destrancar(id) => {
            abrir(&mut juego, &id);
            bitacora.anotar(
                "Quito la tranca. La canaleta vieja va a dar a las galerías: cabe uno agachado."
                    .into(),
            );
        }
        Gesto::Pasar(cual, sitio) => {
            // El narrador del mapa espera en la boca de la otra región.
            llevar_al_mapa(perfil.escenario_de(cual).boca_en_el_mapa);
            perfil.pasar_a(cual, sitio);
        }
        Gesto::AbrirPorton(id, fuera) => {
            abrir(&mut juego, &id);
            bitacora.anotar(
                "El portón tenía la tranca por dentro. Da a la calle de mi madre: ya no hay que dar la vuelta."
                    .into(),
            );
            llevar_al_mapa(fuera);
            perfil.salir_al_mapa();
        }
        Gesto::Salir(fuera) => {
            llevar_al_mapa(fuera);
            perfil.salir_al_mapa();
        }
        Gesto::SinCuerda | Gesto::Atrancada | Gesto::AOscuras => {}
    }
}

/// Una cuerda tendida o la argolla que la espera.
#[derive(Component)]
struct DeArgolla {
    id: String,
    cuerda: bool,
}

/// La hoja de un paso o de una salida: cerrada o abierta.
#[derive(Component)]
struct Hoja {
    id: String,
    abierta: bool,
}

const TOSTADO: Color = Color::srgb(0.62, 0.50, 0.36);
const MADERA: Color = Color::srgb(0.45, 0.33, 0.24);
const HUECO: Color = Color::srgb(0.16, 0.13, 0.12);

fn crear(
    mut commands: Commands,
    assets: Res<AssetServer>,
    perfil: Res<Perfil>,
    mapa: Res<MapaDelValle>,
    escena: Query<Entity, With<Escena>>,
) {
    let Ok(raiz) = escena.single() else { return };
    for cual in 0..perfil.cuantas() {
        let e = perfil.escenario_de(cual);
        let sitio = |x: f32, y: f32, z: f32| Vec3::new(x - e.ancho / 2.0, y - e.alto / 2.0, z);
        let grupo = commands
            .spawn((
                Transform::default(),
                Visibility::Hidden,
                DeRegion(cual),
                ChildOf(raiz),
            ))
            .id();
        for a in &e.argollas {
            let largo = a.arriba - a.abajo;
            // La argolla, siempre; la cuerda, cuando se tiende.
            commands.spawn((
                Sprite::from_color(MADERA, Vec2::new(12.0, 12.0)),
                Transform::from_translation(sitio(a.x, a.arriba - 8.0, 2.6))
                    .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_4)),
                ChildOf(grupo),
            ));
            commands
                .spawn((
                    Sprite::from_color(TOSTADO, Vec2::new(5.0, largo)),
                    Transform::from_translation(sitio(a.x, a.abajo + largo / 2.0, 2.5)),
                    Visibility::Hidden,
                    DeArgolla {
                        id: a.id.clone(),
                        cuerda: true,
                    },
                    ChildOf(grupo),
                ))
                .with_children(|n| {
                    // Nudos cada tanto, para que se lea como cuerda.
                    let nudos = (largo / 42.0) as i32;
                    for k in 0..nudos {
                        n.spawn((
                            Sprite::from_color(MADERA, Vec2::new(9.0, 5.0)),
                            Transform::from_xyz(0.0, -largo / 2.0 + 24.0 + k as f32 * 42.0, 0.1),
                        ));
                    }
                });
            commands.spawn((
                Sprite::from_color(TOSTADO.with_alpha(0.0), Vec2::ZERO),
                Transform::default(),
                DeArgolla {
                    id: a.id.clone(),
                    cuerda: false,
                },
                ChildOf(grupo),
            ));
        }
        let huecos = e
            .pasos
            .iter()
            .map(|p| (&p.id, p.sitio, 46.0, 58.0))
            .chain(e.salidas.iter().map(|s| (&s.id, s.sitio, 62.0, 100.0)));
        for (id, (x, y), ancho, alto) in huecos {
            commands.spawn((
                Sprite::from_color(HUECO, Vec2::new(ancho, alto)),
                Transform::from_translation(sitio(x, y + alto / 2.0, 2.2)),
                ChildOf(grupo),
            ));
            // La hoja: tres tablas y la tranca. Abierta, se queda a un lado.
            commands
                .spawn((
                    Sprite::from_color(MADERA, Vec2::new(ancho, alto)),
                    Transform::from_translation(sitio(x, y + alto / 2.0, 2.3)),
                    Hoja {
                        id: id.clone(),
                        abierta: false,
                    },
                    ChildOf(grupo),
                ))
                .with_children(|n| {
                    for k in [-1.0, 1.0] {
                        n.spawn((
                            Sprite::from_color(HUECO.with_alpha(0.5), Vec2::new(2.0, alto)),
                            Transform::from_xyz(k * ancho / 6.0, 0.0, 0.1),
                        ));
                    }
                    n.spawn((
                        Sprite::from_color(TOSTADO, Vec2::new(ancho + 10.0, 7.0)),
                        Transform::from_xyz(0.0, 0.0, 0.2),
                    ));
                });
        }
        // Por fuera, en el mapa: el portón en su calle.
        for s in &e.salidas {
            let donde = a_mundo(&mapa.0, (s.en_el_mapa.0, s.en_el_mapa.1 - 34.0));
            commands
                .spawn((
                    Sprite {
                        image: assets.load("arte/valle/piezas/porton.png"),
                        custom_size: Some(Vec2::new(40.0, 52.0)),
                        ..default()
                    },
                    Transform::from_xyz(
                        donde.x,
                        donde.y + 26.0,
                        crate::relieve::z_de_pie(s.en_el_mapa.1 - 34.0),
                    ),
                    PortonDeFuera(s.id.clone()),
                ))
                .with_children(|n| {
                    n.spawn((
                        Sprite::from_color(HUECO, Vec2::new(30.0, 42.0)),
                        Transform::from_xyz(0.0, -3.0, 0.05),
                        Visibility::Hidden,
                        HuecoDeFuera,
                    ));
                });
        }
    }
}

#[derive(Component)]
struct PortonDeFuera(String);

#[derive(Component)]
struct HuecoDeFuera;

fn dibujar(
    juego: Res<Juego>,
    mut cuerdas: Query<(&DeArgolla, &mut Visibility), (Without<Hoja>, Without<HuecoDeFuera>)>,
    mut hojas: Query<(&mut Hoja, &mut Transform, &Sprite), Without<DeArgolla>>,
    portones: Query<(&PortonDeFuera, &Children)>,
    mut huecos: Query<&mut Visibility, (With<HuecoDeFuera>, Without<DeArgolla>)>,
) {
    for (a, mut v) in &mut cuerdas {
        let quiere = if a.cuerda && abierto(&juego, &a.id) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        v.set_if_neq(quiere);
    }
    for (mut hoja, mut t, sprite) in &mut hojas {
        let esta = abierto(&juego, &hoja.id);
        if esta != hoja.abierta {
            hoja.abierta = esta;
            let ancho = sprite.custom_size.map_or(50.0, |s| s.x);
            // Abierta, la hoja se ve de canto a un lado del hueco.
            t.translation.x += if esta { ancho * 0.62 } else { -ancho * 0.62 };
            t.scale.x = if esta { 0.22 } else { 1.0 };
        }
    }
    for (porton, hijos) in &portones {
        let esta = abierto(&juego, &porton.0);
        for h in hijos.iter() {
            if let Ok(mut v) = huecos.get_mut(h) {
                v.set_if_neq(if esta {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                });
            }
        }
    }
}

pub struct AtajosPlugin;

impl Plugin for AtajosPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, crear.after(crate::grieta::crear))
            .add_systems(
                Update,
                (usar, dibujar)
                    .chain()
                    .after(crate::grieta::Paso::Mover)
                    .before(crate::grieta::Paso::Dibujar),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cada_atajo_tiene_su_aviso_y_ninguno_lleva_cifras() {
        let gestos = [
            Gesto::Tender("a".into()),
            Gesto::SinCuerda,
            Gesto::Destrancar("a".into()),
            Gesto::Atrancada,
            Gesto::Pasar(0, (0.0, 0.0)),
            Gesto::AOscuras,
            Gesto::AbrirPorton("a".into(), (0.0, 0.0)),
            Gesto::Salir((0.0, 0.0)),
        ];
        for g in gestos {
            let pista = g.pista();
            assert!(!pista.is_empty() && !pista.chars().any(|c| c.is_ascii_digit()));
            // Lo que no se puede hacer no promete tecla.
            let se_puede = !matches!(g, Gesto::SinCuerda | Gesto::Atrancada | Gesto::AOscuras);
            assert_eq!(pista.starts_with("E  "), se_puede, "{pista}");
        }
    }

    #[test]
    fn el_porton_da_a_una_calle_que_se_pisa_y_no_se_entra_sin_abrirlo() {
        let perfil = Perfil::nuevo();
        let mapa = MapaDelValle(crate::valle::cargar_mapa());
        let juego = crate::valle::juego_de_prueba();
        let mut salidas = 0;
        for cual in 0..perfil.cuantas() {
            for s in &perfil.escenario_de(cual).salidas {
                salidas += 1;
                let (x, y) = s.en_el_mapa;
                assert!(mapa.0.caminable(x, y), "{} da a roca", s.id);
                // Lejos de las bocas: que E no dude entre bajar y entrar.
                for otra in 0..perfil.cuantas() {
                    let (bx, by) = perfil.escenario_de(otra).boca_en_el_mapa;
                    assert!((x - bx).hypot(y - by) > 200.0, "{}", s.id);
                }
                assert_eq!(porton_a_mano(&perfil, &juego, s.en_el_mapa), None);
                let mut abierta = crate::valle::juego_de_prueba();
                abrir(&mut abierta, &s.id);
                let (region, sitio, _) =
                    porton_a_mano(&perfil, &abierta, s.en_el_mapa).expect("abierto se entra");
                assert_eq!((region, sitio), (cual, s.sitio));
            }
        }
        assert!(salidas >= 1);
    }
}
