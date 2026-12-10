//! Las grietas, de perfil: se baja por la boca y el Valle se recorre de lado.
//!
//! La boca es el umbral único entre las dos vistas. En el mapa cenital el
//! narrador no se mueve de ella mientras está abajo: sigue «en la grieta»
//! para el reloj, el guion y la mirada. Lo que se ve es el dibujo de perfil
//! de arte, puesto por encima del mapa, y dentro manda la física de
//! `yssa_core::perfil` (gravedad, salto, cuerdas y puentes).

use bevy::prelude::*;
use yssa_core::perfil::{self, Cuerpo, Escenario, Mando};

use crate::camara::Altura;
use crate::valle::{CamaraValle, MapaDelValle, Narrador, Vista, a_mundo, a_px};

pub struct GrietaPlugin;

impl Plugin for GrietaPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Perfil::nuevo())
            .add_systems(Startup, crear)
            .add_systems(
                Update,
                (pasar_por_la_boca, aguada, mover, dibujar)
                    .chain()
                    .after(crate::valle::seguir_al_narrador),
            );
    }
}

const ESCENARIO: &str = include_str!("../../../assets/mundo/grieta_norte.ron");

/// A qué distancia de la boca, en px del mapa, se puede bajar por ella.
const CERCA_DE_LA_BOCA: f32 = 72.0;
/// Lo que dura la aguada de papel que cambia de vista, en segundos.
const AGUADA_S: f32 = 0.8;
/// Cuánto se acerca la cámara abajo: el narrador tiene que leerse bien.
const ACERCAMIENTO: f32 = 1.5;
const LEJOS_DEL_MAPA: Vec2 = Vec2::new(40_000.0, 0.0);
const PAPEL_GRIETA: Color = Color::srgb(0.941, 0.910, 0.843);

/// Los cuadros de la hoja de perfil de arte, en su orden.
const CUADRO: UVec2 = UVec2::new(200, 300);
const REPOSO: usize = 0;
const CAMINAR: usize = 1;
const SALTAR: usize = 5;
const TREPAR: usize = 6;
/// En la hoja, el cuerpo mide 224 px de alto y los pies caen 126 px por
/// debajo del centro del cuadro.
const ALTO_EN_LA_HOJA: f32 = 224.0;
const PIES_EN_LA_HOJA: f32 = 126.0;

/// El estado de la vista de perfil.
#[derive(Resource)]
pub struct Perfil {
    pub activo: bool,
    pub cuerpo: Cuerpo,
    pub escenario: Escenario,
    a_la_izquierda: bool,
    reloj: f32,
    /// La aguada en curso: segundos que lleva y a qué vista lleva.
    cambio: Option<(f32, bool)>,
}

impl Perfil {
    fn nuevo() -> Perfil {
        let escenario = perfil::leer_escenario(ESCENARIO).expect("grieta_norte.ron debe cargar");
        Perfil {
            activo: false,
            cuerpo: Cuerpo::default(),
            escenario,
            a_la_izquierda: false,
            reloj: 0.0,
            cambio: None,
        }
    }

    /// ¿Está el narrador del mapa junto a la boca? `px` son px del mapa.
    pub fn boca_cerca(&self, px: (f32, f32)) -> bool {
        let (bx, by) = self.escenario.boca_en_el_mapa;
        !self.activo && (px.0 - bx).hypot(px.1 - by) <= CERCA_DE_LA_BOCA
    }

    /// Abajo o cambiando de vista: el narrador del mapa no anda.
    pub fn ocupado(&self) -> bool {
        self.activo || self.cambio.is_some()
    }

    /// De pie junto a la cámara de la grieta.
    pub fn junto_a_la_camara(&self) -> bool {
        self.activo && self.cuerpo.en_suelo && self.escenario.junto_a_la_camara(&self.cuerpo)
    }

    /// Donde se puede volver a subir.
    pub fn en_la_boca(&self) -> bool {
        self.activo && self.escenario.en_la_boca(&self.cuerpo)
    }

    /// La región del mundo que se está recorriendo de perfil.
    pub fn region(&self) -> &str {
        &self.escenario.region
    }

    fn cuadro(&self) -> usize {
        let c = &self.cuerpo;
        if c.en_cuerda {
            TREPAR + (self.reloj * 4.0) as usize % 2
        } else if !c.en_suelo {
            SALTAR
        } else if c.vx.abs() > 1.0 {
            CAMINAR + (self.reloj * 8.0) as usize % 4
        } else {
            REPOSO
        }
    }
}

/// Lo que pinta la grieta: todo cuelga de aquí y se oculta al salir.
#[derive(Component)]
struct Escena;
#[derive(Component)]
struct NarradorDePerfil;
/// Una capa que se mueve a otro ritmo que el plano de juego.
#[derive(Component)]
struct Capa(f32);
#[derive(Component)]
struct Aguada;

fn crear(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mapa: Res<MapaDelValle>,
    perfil: Res<Perfil>,
    mut atlas: ResMut<Assets<TextureAtlasLayout>>,
) {
    let e = &perfil.escenario;
    // El dibujo va lejos del mapa, fuera de su encuadre: así, mientras se
    // está abajo, el motor no pinta las capas del mapa que no se ven.
    let centro = LEJOS_DEL_MAPA;
    // De px del dibujo (origen abajo a la izquierda) a la escena.
    let sitio = |x: f32, y: f32, z: f32| Vec3::new(x - e.ancho / 2.0, y - e.alto / 2.0, z);
    let capa = |nombre: &str| {
        Sprite::from_image(assets.load(format!("arte/valle/grietas_del_norte/{nombre}.png")))
    };
    commands
        .spawn((
            Transform::from_translation(centro.extend(500.0)),
            Visibility::Hidden,
            Escena,
        ))
        .with_children(|n| {
            // Papel de sobra alrededor: nunca se ve el mapa por los lados.
            n.spawn((
                Sprite::from_color(PAPEL_GRIETA, Vec2::new(e.ancho * 3.0, e.alto * 3.0)),
                Transform::from_xyz(0.0, 0.0, 0.0),
            ));
            n.spawn((
                capa("capa_1_fondo"),
                Transform::from_xyz(0.0, 0.0, 1.0),
                Capa(0.5),
            ));
            n.spawn((capa("capa_2_juego"), Transform::from_xyz(0.0, 0.0, 2.0)));
            // La cámara, con el ancla abajo al centro, junto a donde se
            // para quien mira por ella.
            if let Some((cx, cy)) = e.camara {
                n.spawn((
                    Sprite {
                        image: assets.load("arte/valle/piezas/camara_natural_perfil.png"),
                        ..default()
                    },
                    bevy::sprite::Anchor::BOTTOM_CENTER,
                    Transform::from_translation(sitio(cx - 62.0, cy - 3.0, 2.2)),
                ));
            }
            n.spawn((
                Sprite::from_atlas_image(
                    assets.load("arte/valle/narrador_perfil/narrador_perfil_hoja_200x300.png"),
                    TextureAtlas {
                        layout: atlas.add(TextureAtlasLayout::from_grid(CUADRO, 8, 1, None, None)),
                        index: REPOSO,
                    },
                ),
                Transform::from_xyz(0.0, 0.0, 3.0),
                NarradorDePerfil,
            ));
            // La cuerda del torno pasa por delante de quien trepa por ella.
            n.spawn((capa("capa_2b_torno"), Transform::from_xyz(0.0, 0.0, 3.5)));
            n.spawn((
                capa("capa_3_frente"),
                Transform::from_xyz(0.0, 0.0, 4.0),
                Capa(1.3),
            ));
        });

    // La boca en el mapa, vista desde arriba.
    let boca = a_mundo(&mapa.0, e.boca_en_el_mapa);
    commands.spawn((
        Sprite::from_image(assets.load("arte/valle/piezas/boca_cenital.png")),
        Transform::from_xyz(boca.x, boca.y, 1.6),
    ));

    // La aguada de papel que se lleva una vista y trae la otra.
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        BackgroundColor(PAPEL_GRIETA.with_alpha(0.0)),
        GlobalZIndex(50),
        Aguada,
    ));
}

/// Con E junto a la boca se baja; abajo, con E en la boca o trepando hasta
/// arriba del todo, se vuelve al mapa.
fn pasar_por_la_boca(
    pulsadas: Res<crate::teclas::Pulsadas>,
    teclado: Res<ButtonInput<KeyCode>>,
    vista: Res<Vista>,
    altura: Res<Altura>,
    mapa: Res<MapaDelValle>,
    mut narrador: Query<&mut Transform, With<Narrador>>,
    mut perfil: ResMut<Perfil>,
    mut arranque: Local<u8>,
) {
    // Para pruebas: `?perfil=1` (o YSSA_PERFIL=1) empieza ya abajo, y
    // `?inicio=<zona de la boca>` empieza junto a ella. Primero se lleva al
    // narrador a la boca, para que el mapa sepa en qué zona está, y un par
    // de cuadros después, si se pidió, se baja.
    if *arranque < 3 {
        *arranque += 1;
        let (bx, by) = perfil.escenario.boca_en_el_mapa;
        let abajo = crate::valle::parametro("perfil").as_deref() == Some("1");
        let junto = crate::valle::parametro("inicio")
            .is_some_and(|z| mapa.0.zona_en(bx, by).is_some_and(|zona| zona.id == z));
        if *arranque == 1 && (abajo || junto) {
            // Junto a la boca: un paso al sur, si se puede pisar.
            let sitio = if !abajo && mapa.0.caminable(bx, by + 48.0) {
                (bx, by + 48.0)
            } else {
                (bx, by)
            };
            if let Ok(mut n) = narrador.single_mut() {
                let donde = a_mundo(&mapa.0, sitio);
                n.translation.x = donde.x;
                n.translation.y = donde.y;
            }
        } else if *arranque == 3 && abajo {
            perfil.cambio = Some((AGUADA_S / 2.0 - 0.001, true));
        }
        if abajo {
            return;
        }
    }
    if *vista != Vista::Valle || altura.s > 0.0 || perfil.cambio.is_some() {
        return;
    }
    let accion = pulsadas.una(KeyCode::KeyE);
    if perfil.activo {
        let arriba_del_todo = perfil.cuerpo.en_cuerda
            && perfil.en_la_boca()
            && perfil.cuerpo.y >= perfil.escenario.entrada.1 + 24.0
            && teclado.any_pressed([KeyCode::KeyW, KeyCode::ArrowUp]);
        if (accion && perfil.en_la_boca()) || arriba_del_todo {
            perfil.cambio = Some((0.0, false));
        }
    } else if accion
        && narrador
            .single()
            .is_ok_and(|n| perfil.boca_cerca(a_px(&mapa.0, n.translation.truncate())))
    {
        perfil.cambio = Some((0.0, true));
    }
}

fn aguada(
    time: Res<Time>,
    mut perfil: ResMut<Perfil>,
    mut velo: Query<&mut BackgroundColor, With<Aguada>>,
) {
    let Some((antes, destino)) = perfil.cambio else {
        return;
    };
    let t = antes + time.delta_secs().min(0.1);
    // A media aguada, con la pantalla cubierta, se cambia de vista.
    if antes < AGUADA_S / 2.0 && t >= AGUADA_S / 2.0 {
        perfil.activo = destino;
        if destino {
            // Se aparece ya agarrado a la cuerda de la boca.
            let (x, y) = perfil.escenario.entrada;
            perfil.cuerpo = Cuerpo {
                en_cuerda: true,
                ..Cuerpo::en(x, y)
            };
            perfil.a_la_izquierda = false;
        }
    }
    perfil.cambio = (t < AGUADA_S).then_some((t, destino));
    if let Ok(mut color) = velo.single_mut() {
        color.0 = PAPEL_GRIETA.with_alpha(opacidad_de_la_aguada(t));
    }
}

/// Sube hasta cubrirlo todo a media aguada y se retira.
fn opacidad_de_la_aguada(t: f32) -> f32 {
    let mitad = AGUADA_S / 2.0;
    (1.0 - (t - mitad).abs() / mitad).clamp(0.0, 1.0)
}

fn mover(
    time: Res<Time>,
    teclado: Res<ButtonInput<KeyCode>>,
    pulsadas: Res<crate::teclas::Pulsadas>,
    vista: Res<Vista>,
    altura: Res<Altura>,
    mut perfil: ResMut<Perfil>,
) {
    if !perfil.activo || *vista != Vista::Valle || altura.s > 0.0 {
        return;
    }
    let eje = |menos: [KeyCode; 2], mas: [KeyCode; 2]| {
        f32::from(u8::from(teclado.any_pressed(mas)))
            - f32::from(u8::from(teclado.any_pressed(menos)))
    };
    let mando = Mando {
        lado: eje(
            [KeyCode::KeyA, KeyCode::ArrowLeft],
            [KeyCode::KeyD, KeyCode::ArrowRight],
        ),
        alto: eje(
            [KeyCode::KeyS, KeyCode::ArrowDown],
            [KeyCode::KeyW, KeyCode::ArrowUp],
        ),
        saltar: pulsadas.una(KeyCode::Space),
    };
    let dt = time.delta_secs().min(0.1);
    let p = &mut *perfil;
    p.escenario
        .nivel
        .avanzar(&mut p.cuerpo, mando, &p.escenario.andar, dt);
    // Nadie se pierde por abajo: la cuerda de la boca lo devuelve arriba.
    if p.cuerpo.y < -150.0 {
        let (x, y) = p.escenario.entrada;
        p.cuerpo = Cuerpo {
            en_cuerda: true,
            ..Cuerpo::en(x, y)
        };
    }
    if mando.lado != 0.0 {
        p.a_la_izquierda = mando.lado < 0.0;
    }
    let quieto = p.cuerpo.en_suelo && p.cuerpo.vx.abs() <= 1.0;
    let colgado = p.cuerpo.en_cuerda && mando.alto == 0.0;
    p.reloj = if quieto || colgado { 0.0 } else { p.reloj + dt };
}

/// Hasta dónde puede ir el centro de la cámara sin enseñar más allá del
/// dibujo; si la ventana es mayor que el dibujo, se queda en el centro.
fn encuadre(pies: f32, medio_dibujo: f32, media_vista: f32) -> f32 {
    let margen = (medio_dibujo - media_vista).max(0.0);
    pies.clamp(-margen, margen)
}

fn dibujar(
    perfil: Res<Perfil>,
    altura: Res<Altura>,
    ventana: Query<&Window>,
    mut escena: Query<(&Transform, &mut Visibility), With<Escena>>,
    mut narrador: Query<
        (&mut Transform, &mut Sprite),
        (With<NarradorDePerfil>, Without<Escena>, Without<Capa>),
    >,
    mut capas: Query<(&mut Transform, &Capa), (Without<Escena>, Without<NarradorDePerfil>)>,
    mut camara: Query<
        (&mut Transform, &mut Projection),
        (
            With<CamaraValle>,
            Without<Escena>,
            Without<Capa>,
            Without<NarradorDePerfil>,
        ),
    >,
) {
    let Ok((raiz, mut visible)) = escena.single_mut() else {
        return;
    };
    // Mientras se mira por la cámara, lo que hay bajo la mirada es el mapa.
    let se_ve = perfil.activo && altura.s <= 0.0;
    let quiere = if se_ve {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    if *visible != quiere {
        *visible = quiere;
    }
    if !se_ve {
        return;
    }
    let e = &perfil.escenario;
    let c = &perfil.cuerpo;
    let escala = e.andar.alto / ALTO_EN_LA_HOJA;
    let pies = Vec2::new(c.x - e.ancho / 2.0, c.y - e.alto / 2.0);
    if let Ok((mut tr, mut sprite)) = narrador.single_mut() {
        tr.translation.x = pies.x;
        tr.translation.y = pies.y + PIES_EN_LA_HOJA * escala;
        tr.scale = Vec3::splat(escala);
        sprite.flip_x = perfil.a_la_izquierda;
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = perfil.cuadro();
        }
    }
    let vista = ventana
        .single()
        .map(|v| Vec2::new(v.width(), v.height()))
        .unwrap_or(Vec2::new(1280.0, 800.0))
        / ACERCAMIENTO;
    let mira = Vec2::new(
        encuadre(pies.x, e.ancho / 2.0, vista.x / 2.0),
        encuadre(pies.y + e.andar.alto * 0.6, e.alto / 2.0, vista.y / 2.0),
    );
    if let Ok((mut cam, mut proyeccion)) = camara.single_mut() {
        cam.translation.x = raiz.translation.x + mira.x;
        cam.translation.y = raiz.translation.y + mira.y;
        if let Projection::Orthographic(o) = proyeccion.as_mut() {
            o.scale = 1.0 / ACERCAMIENTO;
        }
    }
    // El fondo se mueve menos que el plano de juego y el frente, más.
    for (mut tr, capa) in &mut capas {
        let desfase = mira * (1.0 - capa.0);
        tr.translation.x = desfase.x;
        tr.translation.y = desfase.y;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_aguada_cubre_la_pantalla_justo_al_cambiar() {
        assert!(opacidad_de_la_aguada(0.0) < 0.01);
        assert!(opacidad_de_la_aguada(AGUADA_S / 2.0) > 0.99);
        assert!(opacidad_de_la_aguada(AGUADA_S) < 0.01);
    }

    #[test]
    fn la_camara_no_ensena_mas_alla_del_dibujo() {
        // Ventana de 1280 sobre un dibujo de 1920: 320 px de margen.
        assert_eq!(encuadre(-900.0, 960.0, 640.0), -320.0);
        assert_eq!(encuadre(100.0, 960.0, 640.0), 100.0);
        // Ventana mayor que el dibujo: centrada.
        assert_eq!(encuadre(300.0, 540.0, 720.0), 0.0);
    }

    #[test]
    fn la_boca_del_mapa_esta_en_la_zona_de_su_camara_y_se_llega_andando() {
        let p = Perfil::nuevo();
        let mapa = crate::valle::cargar_mapa();
        let (x, y) = p.escenario.boca_en_el_mapa;
        assert!(mapa.caminable(x, y), "la boca cae en roca");
        let progresion = yssa_core::progresion::leer(crate::valle::PROGRESION_RON).unwrap();
        let zona = mapa.zona_en(x, y).map(|z| z.id.clone()).unwrap();
        let camara = p.escenario.camara_id.as_deref().unwrap();
        let camara = progresion.camaras.iter().find(|c| c.id == camara).unwrap();
        assert_eq!(zona, camara.zona, "la boca está en la zona de su cámara");
        assert_eq!(
            progresion.region_de_zona(&zona).map(|r| r.id.as_str()),
            Some(p.region())
        );
        assert!(p.boca_cerca((x + 30.0, y)));
        assert!(!p.boca_cerca((x + 300.0, y)));
    }

    #[test]
    fn los_cuadros_siguen_lo_que_hace_el_cuerpo() {
        let mut p = Perfil::nuevo();
        p.cuerpo.en_suelo = true;
        assert_eq!(p.cuadro(), REPOSO);
        p.cuerpo.vx = 200.0;
        p.reloj = 0.3;
        assert!((CAMINAR..CAMINAR + 4).contains(&p.cuadro()));
        p.cuerpo.en_suelo = false;
        assert_eq!(p.cuadro(), SALTAR);
        p.cuerpo.en_cuerda = true;
        assert!((TREPAR..TREPAR + 2).contains(&p.cuadro()));
    }
}
