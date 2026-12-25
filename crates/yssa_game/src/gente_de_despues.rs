//! La gente del Valle de después: quien vive allí doscientos veinte años más
//! tarde y no conoce al narrador.
//!
//! Están de día en el mercado del sur y en la plaza: unos en su puesto, otros
//! yendo despacio de un sitio a otro, y dos viejos que tocan en una esquina,
//! como dice el guion. No tienen nombre, ni tecla, ni nada que contar: solo
//! están. Al caer la tarde se van a pie a su casa, cada cual a su hora, y
//! nadie aparece ni desaparece a la vista del narrador.

use bevy::audio::Volume;
use bevy::prelude::*;
use yssa_core::relieve::alza_en;

use crate::andar::{COLUMNAS_DE_ANDAR, FILAS_DE_ANDAR, TIEMPOS_DEL_PASO, Vista as Lado};
use crate::camara::Altura;
use crate::hojas::VALLE;
use crate::relieve::{FUERZA_SOMBRA, Mancha, SOMBRA_Y, Sombra, z_de_pie};
use crate::sonido::{MURMULLOS, TOCAN_EN_LA_PLAZA, Volumen, lineal, ruta};
use crate::valle::{
    CamaraValle, DelMapa, Dialogo, Juego, MapaDelValle, Narrador, Paneles, Vista, a_mundo, a_px,
};
use crate::vecindario::{
    Caminante, ESCALA_DE_ANDAR, HOJA_DE_ANDAR, Meta, PIES_DE_ANDAR, PX_POR_CUADRO, Ventana,
};

/// Lo que se anda sin prisa, en px del mapa por segundo.
const DESPACIO: f32 = 52.0;
/// Cuadros de la hoja de quien toca y cuánto dura cada uno, en segundos.
const TIEMPOS_DE_TOCAR: u32 = 4;
const CADA_TIEMPO: f32 = 0.31;
/// Desde dónde se oye hablar y tocar, en px del mapa.
const SE_OYE_HABLAR: f32 = 170.0;
const SE_OYE_TOCAR: f32 = 380.0;
/// Más bajo que cuando le hablan a uno.
const MURMULLO_DB: f32 = -19.0;
const TONADA_DB: f32 = -9.0;
/// Cuánto cambia por segundo el volumen de la tonada, para que no salte.
const RELEVO: f32 = 0.9;

struct Vecino {
    dibujo: &'static str,
    /// Dónde está de día, en px del mapa. Si son dos sitios, va y viene.
    sitios: &'static [(f32, f32)],
    /// Cuánto se queda en cada sitio, en segundos.
    se_queda: f32,
    /// Hacia dónde mira cuando está quieto, y si es en espejo.
    mira: (Lado, bool),
    /// A qué hora sale de casa y a cuál se va, y por qué puerta.
    de: f32,
    a: f32,
    casa: (f32, f32),
    toca: bool,
    tono: f32,
}

const CASA_DEL_MERCADO: (f32, f32) = (1212.0, 2388.0);
const CASA_DEL_CAMINO: (f32, f32) = (600.0, 1014.0);
const CASA_DE_LA_PLAZA: (f32, f32) = (898.0, 1238.0);

const VECINOS: [Vecino; 8] = [
    // En el mercado: el puesto del grano y el de las telas.
    Vecino {
        dibujo: "despues_1",
        sitios: &[(1290.0, 2222.0)],
        se_queda: 0.0,
        mira: (Lado::Frente, false),
        de: 6.5,
        a: 18.5,
        casa: CASA_DEL_MERCADO,
        toca: false,
        tono: 1.04,
    },
    Vecino {
        dibujo: "despues_2",
        sitios: &[(1218.0, 2292.0)],
        se_queda: 0.0,
        mira: (Lado::DiagonalDeFrente, false),
        de: 7.0,
        a: 19.0,
        casa: CASA_DEL_MERCADO,
        toca: false,
        tono: 1.2,
    },
    // Quien carga sacos de un puesto a otro.
    Vecino {
        dibujo: "despues_3",
        sitios: &[(1318.0, 2306.0), (1246.0, 2356.0)],
        se_queda: 9.0,
        mira: (Lado::DiagonalDeEspaldas, false),
        de: 7.5,
        a: 17.5,
        casa: CASA_DEL_MERCADO,
        toca: false,
        tono: 0.82,
    },
    // Quien mira sin comprar.
    Vecino {
        dibujo: "despues_8",
        sitios: &[(1180.0, 2352.0), (1296.0, 2286.0)],
        se_queda: 14.0,
        mira: (Lado::Perfil, false),
        de: 9.0,
        a: 18.0,
        casa: CASA_DEL_MERCADO,
        toca: false,
        tono: 0.9,
    },
    // En la plaza, junto al banco del nordeste, los viejos que tocan.
    Vecino {
        dibujo: "despues_4",
        sitios: &[(800.0, 1108.0)],
        se_queda: 0.0,
        mira: (Lado::DiagonalDeFrente, false),
        de: 8.0,
        a: 19.5,
        casa: CASA_DE_LA_PLAZA,
        toca: true,
        tono: 0.78,
    },
    Vecino {
        dibujo: "despues_5",
        sitios: &[(848.0, 1114.0)],
        se_queda: 0.0,
        mira: (Lado::DiagonalDeFrente, true),
        de: 8.0,
        a: 19.5,
        casa: CASA_DE_LA_PLAZA,
        toca: true,
        tono: 0.96,
    },
    // La niña da vueltas cerca de la fuente.
    Vecino {
        dibujo: "despues_6",
        sitios: &[(690.0, 1168.0), (778.0, 1182.0), (772.0, 1080.0)],
        se_queda: 5.0,
        mira: (Lado::Frente, false),
        de: 9.5,
        a: 17.0,
        casa: CASA_DEL_CAMINO,
        toca: false,
        tono: 1.5,
    },
    // Y alguien que cruza la plaza y vuelve.
    Vecino {
        dibujo: "despues_7",
        sitios: &[(626.0, 1086.0), (858.0, 1160.0)],
        se_queda: 11.0,
        mira: (Lado::DiagonalDeFrente, false),
        de: 8.5,
        a: 20.0,
        casa: CASA_DEL_CAMINO,
        toca: false,
        tono: 1.16,
    },
];

impl Vecino {
    /// Adónde va a una hora del día (de 0 a 24), estando en su sitio `cual`.
    fn meta(&self, hora: f32, cual: usize) -> Meta {
        if (self.de..self.a).contains(&hora) {
            Meta::Estar(self.sitios[cual % self.sitios.len()])
        } else {
            Meta::Entrar(self.casa)
        }
    }
}

/// Uno de ellos en el mapa, con los pies en el origen de su entidad.
#[derive(Component)]
struct DeDespues {
    cual: usize,
    cuerpo: Caminante,
    sitio: usize,
    /// Segundos que lleva quieto en el sitio en el que está.
    quieto: f32,
}

impl DeDespues {
    fn vecino(&self) -> &'static Vecino {
        &VECINOS[self.cual]
    }

    /// ¿Está tocando ahora mismo, a la vista o no?
    fn toca(&self, hora: f32) -> bool {
        let v = self.vecino();
        v.toca
            && self.cuerpo.esta()
            && !self.cuerpo.anda
            && matches!(v.meta(hora, self.sitio), Meta::Estar(_))
    }
}

/// El dibujo de quien toca, que solo se ve mientras toca.
#[derive(Component)]
struct Tocando;

/// La tonada de la plaza, y cuánto se oye, de 0 a 1.
#[derive(Component)]
struct Tonada(f32);

fn poblar(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut atlas: ResMut<Assets<TextureAtlasLayout>>,
    mancha: Res<Mancha>,
) {
    let mut rejilla = |columnas, filas| {
        atlas.add(TextureAtlasLayout::from_grid(
            HOJA_DE_ANDAR,
            columnas,
            filas,
            None,
            None,
        ))
    };
    let de_andar = rejilla(COLUMNAS_DE_ANDAR, FILAS_DE_ANDAR);
    let de_tocar = rejilla(TIEMPOS_DE_TOCAR, 1);
    let hoja = |quien: &str, que: &str, layout: &Handle<TextureAtlasLayout>| {
        (
            Sprite::from_atlas_image(
                assets.load(archivo(quien, que)),
                TextureAtlas {
                    layout: layout.clone(),
                    index: 0,
                },
            ),
            bevy::sprite::Anchor(Vec2::new(0.0, 0.5 - PIES_DE_ANDAR / HOJA_DE_ANDAR.y as f32)),
            Transform::from_scale(Vec3::splat(ESCALA_DE_ANDAR)),
        )
    };
    for (cual, v) in VECINOS.iter().enumerate() {
        commands
            .spawn((
                Transform::from_xyz(0.0, 0.0, 2.0),
                Visibility::Hidden,
                DeDespues {
                    cual,
                    cuerpo: Caminante::default(),
                    sitio: 0,
                    quieto: 0.0,
                },
                crate::tercera::DePie,
                DelMapa,
            ))
            .with_children(|p| {
                p.spawn(mancha.sombra());
                p.spawn(hoja(v.dibujo, "andar", &de_andar));
                if v.toca {
                    p.spawn((
                        hoja(v.dibujo, "toca", &de_tocar),
                        Visibility::Hidden,
                        Tocando,
                    ));
                }
            });
    }
}

fn archivo(quien: &str, que: &str) -> String {
    format!("arte/valle/gente_despues/{quien}_{que}_200x300.png")
}

/// La hora de la partida, de 0 a 24.
fn hora_de(juego: &Juego) -> f32 {
    let hora = juego.partida.instante_visible().hora;
    hora.0 as f32 + hora.1 as f32 / 60.0
}

/// Va cada cual a lo suyo.
#[allow(clippy::too_many_arguments)]
fn vivir(
    time: Res<Time>,
    (mapa, juego, hojas): (Res<MapaDelValle>, Res<Juego>, Res<crate::hojas::Hojas>),
    (vista, altura, perfil, espera): (
        Res<Vista>,
        Res<Altura>,
        Res<crate::grieta::Perfil>,
        Res<crate::esperar::Espera>,
    ),
    ventana: Query<&Window>,
    camara: Query<(&Transform, &Projection), With<CamaraValle>>,
    mut gente: Query<&mut DeDespues>,
    narrador: Query<&Transform, (With<Narrador>, Without<CamaraValle>)>,
    mut cuerpos: ResMut<crate::vecindario::Cuerpos>,
) {
    // Mientras la mirada sube o baja se ve el mapa entero: nadie se mueve.
    if altura.s > 0.0 && altura.s < 1.0 {
        return;
    }
    let aqui = crate::regreso::es(&juego.partida) && hojas.actual() == VALLE;
    let a_la_vista = *vista == Vista::Valle && !perfil.activo && !hojas.cambiando();
    let ventana = camara.single().ok().filter(|_| a_la_vista).map(|(c, p)| {
        let vista = ventana
            .single()
            .map(|v| Vec2::new(v.width(), v.height()))
            .unwrap_or(Vec2::new(1280.0, 800.0));
        Ventana::de_la_camara(c, p, vista, &mapa.0)
    });
    let hora = hora_de(&juego);
    let dt = time.delta_secs().min(0.25);
    let n = narrador
        .single()
        .ok()
        .map(|t| a_px(&mapa.0, t.translation.truncate()));
    cuerpos.de_despues.clear();
    for mut g in &mut gente {
        let g = &mut *g;
        if !aqui {
            if g.cuerpo.presencia > 0.0 {
                g.cuerpo = Caminante::default();
            }
            continue;
        }
        let v = g.vecino();
        let meta = v.meta(hora, g.sitio);
        g.cuerpo.estorba = n;
        g.cuerpo
            .vivir(&mapa.0, meta, ventana, DESPACIO, dt * espera.prisa());
        if g.cuerpo.esta() {
            cuerpos.de_despues.push(g.cuerpo.pos);
        }
        if g.cuerpo.anda || v.sitios.len() < 2 || matches!(meta, Meta::Entrar(_)) {
            g.quieto = 0.0;
            continue;
        }
        g.quieto += dt;
        if g.quieto >= v.se_queda {
            g.quieto = 0.0;
            g.sitio = (g.sitio + 1) % v.sitios.len();
        }
    }
}

/// Pone cada dibujo donde está su dueño.
fn dibujar(
    time: Res<Time>,
    (mapa, juego, luz): (
        Res<MapaDelValle>,
        Res<Juego>,
        Res<crate::relieve::LuzDelDia>,
    ),
    mut gente: Query<(&DeDespues, &mut Transform, &mut Visibility, &Children)>,
    mut dibujos: Query<
        (&mut Sprite, &mut Transform, &mut Visibility, Has<Tocando>),
        (Without<DeDespues>, Without<Sombra>),
    >,
    mut sombras: Query<(&mut Sprite, &mut Transform), (With<Sombra>, Without<DeDespues>)>,
) {
    let ver = |si: bool| {
        if si {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        }
    };
    let hora = hora_de(&juego);
    let ahora = time.elapsed_secs();
    let (corrida, estirada, se_ve) = luz.sombra_de_pie();
    for (g, mut tr, mut visible, hijos) in &mut gente {
        let cuerpo = &g.cuerpo;
        visible.set_if_neq(ver(cuerpo.presencia > 0.0));
        if cuerpo.presencia <= 0.0 {
            continue;
        }
        tr.translation = a_mundo(&mapa.0, cuerpo.pos).extend(z_de_pie(cuerpo.pos.1));
        let alza = alza_en(cuerpo.pos);
        let toca = g.toca(hora);
        for hijo in hijos.iter() {
            if let Ok((mut sprite, mut t)) = sombras.get_mut(hijo) {
                sprite
                    .color
                    .set_alpha(FUERZA_SOMBRA * cuerpo.presencia * se_ve);
                t.translation.y = alza + SOMBRA_Y;
                t.translation.x = corrida;
                t.scale.x = estirada;
                continue;
            }
            let Ok((mut sprite, mut t, mut v, tocando)) = dibujos.get_mut(hijo) else {
                continue;
            };
            v.set_if_neq(ver(tocando == toca));
            sprite.color.set_alpha(cuerpo.presencia);
            t.translation.y = alza;
            // Quieto, respira: cada cual a su paso.
            let aire = (ahora * 1.7 + g.cual as f32 * 1.9).sin();
            t.scale.y = ESCALA_DE_ANDAR * if cuerpo.anda { 1.0 } else { 1.0 + 0.008 * aire };
            let (mira, espejo) = g.vecino().mira;
            let (celda, espejo) = if tocando {
                let tiempo = (ahora / CADA_TIEMPO) as usize + g.cual;
                (tiempo % TIEMPOS_DE_TOCAR as usize, espejo)
            } else if cuerpo.anda {
                let paso = crate::andar::cuadro_del_paso(
                    cuerpo.andado,
                    PX_POR_CUADRO * 4.0,
                    TIEMPOS_DEL_PASO,
                );
                (
                    cuerpo.mirada.vista.fila() * COLUMNAS_DE_ANDAR as usize + 1 + paso,
                    cuerpo.mirada.en_espejo_con_vistas(),
                )
            } else {
                (mira.fila() * COLUMNAS_DE_ANDAR as usize, espejo)
            };
            sprite.flip_x = espejo;
            if let Some(atlas) = &mut sprite.texture_atlas {
                atlas.index = celda;
            }
        }
    }
}

/// Cuánto se oye algo a esa distancia: todo al lado, nada en `hasta`.
fn se_oye(lejos: f32, hasta: f32) -> f32 {
    let k = (1.0 - lejos / hasta).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// Al pasar cerca se les oye hablar entre ellos, sin entenderlos, y en la
/// plaza se oye a los que tocan.
#[allow(clippy::too_many_arguments)]
fn sonar(
    mut commands: Commands,
    time: Res<Time<Real>>,
    assets: Res<AssetServer>,
    (mapa, juego, volumen): (Res<MapaDelValle>, Res<Juego>, Res<Volumen>),
    (vista, dialogo, paneles, pausa): (
        Res<Vista>,
        Res<Dialogo>,
        Res<Paneles>,
        Res<crate::interfaz::Pausa>,
    ),
    narrador: Query<&Transform, With<Narrador>>,
    gente: Query<&DeDespues>,
    mut tonada: Query<(Entity, &mut Tonada, Option<&mut AudioSink>)>,
    mut hasta_el_proximo: Local<f32>,
    mut veces: Local<usize>,
) {
    let Ok(n) = narrador.single() else { return };
    let aqui = Vec2::from(a_px(&mapa.0, n.translation.truncate()));
    let lejos = |g: &DeDespues| aqui.distance(g.cuerpo.pos.into());
    let dt = time.delta_secs().min(0.25);
    let hora = hora_de(&juego);
    let callado = *vista != Vista::Valle || pausa.abierta;

    // La tonada: suena solo mientras alguien toca lo bastante cerca.
    let quiere = gente
        .iter()
        .filter(|g| !callado && g.toca(hora))
        .map(|g| se_oye(lejos(g), SE_OYE_TOCAR))
        .fold(0.0, f32::max);
    match tonada.single_mut() {
        Ok((e, mut suena, sink)) => {
            let paso = RELEVO * dt;
            suena.0 += (quiere - suena.0).clamp(-paso, paso);
            if let Some(mut sink) = sink {
                sink.set_volume(Volume::Linear(
                    suena.0 * lineal(TONADA_DB) * volumen.de_la_musica(),
                ));
            }
            if suena.0 <= 0.0 && quiere <= 0.0 {
                commands.entity(e).despawn();
            }
        }
        Err(_) if quiere > 0.0 => {
            commands.spawn((
                AudioPlayer::<AudioSource>(assets.load(ruta(TOCAN_EN_LA_PLAZA))),
                PlaybackSettings::LOOP.with_volume(Volume::SILENT),
                Tonada(0.0),
            ));
        }
        Err(_) => {}
    }

    // Los murmullos no pisan a quien está hablando con el narrador.
    if callado || !dialogo.vacio() || paneles.a_pantalla_limpia() || volumen.cuanto() == 0.0 {
        return;
    }
    let cerca: Vec<&DeDespues> = gente
        .iter()
        .filter(|g| g.cuerpo.esta() && !g.toca(hora) && lejos(g) < SE_OYE_HABLAR)
        .collect();
    if cerca.is_empty() {
        *hasta_el_proximo = 0.6;
        return;
    }
    *hasta_el_proximo -= dt;
    if *hasta_el_proximo > 0.0 {
        return;
    }
    *veces += 1;
    // Hablan por turnos, con pausas desiguales.
    *hasta_el_proximo = [1.9, 3.4, 1.5, 4.6, 2.6][*veces % 5];
    let g = cerca[(*veces * 7 / 3) % cerca.len()];
    commands.spawn((
        AudioPlayer::<AudioSource>(assets.load(ruta(MURMULLOS[(*veces * 3) % MURMULLOS.len()]))),
        PlaybackSettings::DESPAWN
            .with_volume(Volume::Linear(
                lineal(MURMULLO_DB) * se_oye(lejos(g), SE_OYE_HABLAR) * volumen.cuanto(),
            ))
            .with_speed(g.vecino().tono),
    ));
}

/// Para las pruebas en el navegador: dónde está cada uno.
#[cfg(target_arch = "wasm32")]
fn publicar(gente: Query<&DeDespues>, mut antes: Local<String>) {
    let mut todos: Vec<&DeDespues> = gente.iter().collect();
    todos.sort_by_key(|g| g.cual);
    let todos: Vec<String> = todos
        .iter()
        .map(|g| {
            let c = &g.cuerpo;
            format!(
                "[{:.0},{:.0},{:.2},{}]",
                c.pos.0, c.pos.1, c.presencia, c.anda
            )
        })
        .collect();
    let dice = format!("[{}]", todos.join(","));
    if *antes != dice {
        if let Some(w) = web_sys::window() {
            let _ = js_sys::Reflect::set(&w, &"yssa_gente".into(), &dice.as_str().into());
        }
        *antes = dice;
    }
}

pub(crate) struct GenteDeDespuesPlugin;

impl Plugin for GenteDeDespuesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, poblar).add_systems(
            Update,
            (vivir, dibujar, sonar)
                .chain()
                .after(crate::vecindario::dibujar_a_la_gente),
        );
        #[cfg(target_arch = "wasm32")]
        app.add_systems(Update, publicar.after(dibujar));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn se_pisa_donde_estan_y_se_llega_a_su_casa() {
        let mapa = crate::valle::cargar_mapa();
        for v in &VECINOS {
            for &(x, y) in v.sitios.iter().chain([&v.casa]) {
                assert!(mapa.caminable(x, y), "{}: {x},{y}", v.dibujo);
                assert!(mapa.conectados(v.casa, (x, y)), "{}: {x},{y}", v.dibujo);
            }
        }
    }

    #[test]
    fn cada_uno_esta_en_su_zona_y_no_encima_de_otro() {
        for (i, v) in VECINOS.iter().enumerate() {
            for w in &VECINOS[i + 1..] {
                for a in v.sitios {
                    for b in w.sitios {
                        let d = (a.0 - b.0).hypot(a.1 - b.1);
                        assert!(d > 20.0, "{} y {}: {d}", v.dibujo, w.dibujo);
                    }
                }
            }
        }
    }

    #[test]
    fn de_noche_no_queda_nadie_y_de_dia_estan_todos() {
        for v in &VECINOS {
            for hora in [0.0, 5.0, 21.0, 23.9] {
                assert!(matches!(v.meta(hora, 0), Meta::Entrar(_)), "{}", v.dibujo);
            }
            assert!(matches!(v.meta(12.0, 1), Meta::Estar(_)), "{}", v.dibujo);
        }
    }

    #[test]
    fn delante_del_narrador_nadie_salta_de_sitio() {
        let mapa = crate::valle::cargar_mapa();
        let dt = 1.0 / 30.0;
        for v in &VECINOS {
            let todo = Some(Ventana(Rect::from_center_size(
                Vec2::from(v.casa),
                Vec2::splat(4000.0),
            )));
            let mut c = Caminante::default();
            c.vivir(&mapa, v.meta(12.0, 0), todo, DESPACIO, dt);
            let mut antes = c.pos;
            for _ in 0..(60 * 30) {
                c.vivir(&mapa, v.meta(22.0, 0), todo, DESPACIO, dt);
                let salto = (c.pos.0 - antes.0).hypot(c.pos.1 - antes.1);
                assert!(salto <= DESPACIO * dt + 0.01, "{}: {salto}", v.dibujo);
                // Solo se desvanece en la puerta.
                assert!(c.presencia >= 1.0 || c.pos == v.casa, "{}", v.dibujo);
                antes = c.pos;
            }
            assert_eq!((c.pos, c.presencia), (v.casa, 0.0), "{}", v.dibujo);
        }
    }

    #[test]
    fn los_dibujos_estan_y_miden_lo_suyo() {
        let mide = |quien: &str, que: &str| {
            let ruta = format!(
                "{}/../../assets/{}",
                env!("CARGO_MANIFEST_DIR"),
                archivo(quien, que)
            );
            let datos = std::fs::read(&ruta).unwrap_or_else(|e| panic!("{ruta}: {e}"));
            let n = |i: usize| u32::from_be_bytes(datos[i..i + 4].try_into().unwrap());
            (n(16), n(20))
        };
        for v in &VECINOS {
            assert_eq!(
                mide(v.dibujo, "andar"),
                (200 * COLUMNAS_DE_ANDAR, 300 * FILAS_DE_ANDAR)
            );
            if v.toca {
                assert_eq!(mide(v.dibujo, "toca"), (200 * TIEMPOS_DE_TOCAR, 300));
            }
        }
    }

    #[test]
    fn lo_lejano_no_se_oye() {
        assert_eq!(se_oye(0.0, 100.0), 1.0);
        assert_eq!(se_oye(100.0, 100.0), 0.0);
        assert!(se_oye(30.0, 100.0) > se_oye(60.0, 100.0));
    }
}
