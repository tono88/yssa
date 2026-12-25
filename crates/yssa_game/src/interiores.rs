//! Las casas por dentro.
//!
//! En el Valle, andando contra la puerta de una casa se entra en ella: el
//! papel se lava y se pasa a su cuarto, que está con los demás en la hoja
//! de interiores (`hojas::INTERIORES`). Dentro, la zona se llama como la
//! casa, así que las escenas del guion, los quehaceres y las recetas de esa
//! casa valen igual que fuera. Además:
//!
//! - quien por su rutina está en esa casa a esa hora, está dentro, en su
//!   sitio (`vecindario` pregunta aquí dónde se pone cada cual);
//! - lo que hay en el cuarto se anota al mirarlo de cerca, una vez;
//! - con `F`, el dueño pide algo o recibe lo que pidió, y en los puestos se
//!   cambia una cosa por otra (`yssa_core::casas`).
//!
//! Se sale pisando el escalón de la puerta. Los cuartos los pinta
//! `tools/arte/interiores.py` (provisional, hasta que arte los pinte).

use bevy::prelude::*;
use serde::Deserialize;
use yssa_core::casas::{Casas, Trato};
use yssa_core::mapa::Mapa;
use yssa_core::partida::{Partida, Suceso};

use crate::hojas::{Hojas, INTERIORES, VALLE};
use crate::valle::{
    Bitacora, Dialogo, Figura, Juego, MapaDelValle, Narrador, Paneles, Vista, a_px,
};

const CUARTOS_RON: &str = include_str!("../../../assets/mapas/interiores/cuartos.ron");
const CASAS_RON: &str = include_str!("../../../assets/progresion/casas.ron");

/// A qué distancia del escalón de una casa del Valle se puede entrar.
const JUNTO_A_LA_PUERTA: f32 = 38.0;
/// Lo ancha que es una puerta: empujar más al lado es empujar la pared.
const ANCHO_DE_LA_PUERTA: f32 = 36.0;
/// Lo que hay que empujar contra la puerta para entrar, en segundos.
const EMPUJE_S: f32 = 0.22;
/// A qué distancia del escalón de dentro se sale.
const EN_EL_ESCALON: f32 = 13.0;
/// A cuánto del felpudo de fuera se está ya encima.
const SOBRE_EL_FELPUDO: f32 = 13.0;
/// A cuánto de la puerta se deja al narrador al salir: fuera del felpudo.
const PASO_AL_SALIR: f32 = 18.0;
/// Desde cuánto se mira una cosa de cerca.
const DE_CERCA: f32 = 30.0;
/// Lo que cuesta un trato, en minutos del Valle.
const MINUTOS_DE_UN_TRATO: f64 = 10.0;

/// Lo que tarda en abrir la puerta antes de pasar, y al salir.
const ABRE_S: f32 = 0.46;
const SALE_S: f32 = 0.3;
/// El paso que da hacia dentro cuando la hoja cede: lo que dura y sus px.
const PASO_ADENTRO_S: f32 = 0.18;
const PASO_ADENTRO: f32 = 12.0;
/// Lo que hay del escalón al umbral, y lo que se queda corto de él: pasado
/// el umbral, el narrador estaría detrás de la casa.
const DEL_ESCALON_AL_UMBRAL: f32 = 24.0;
const SIN_PASAR_DEL_UMBRAL: f32 = 9.0;
/// Lo que la hoja de la puerta tarda en abrirse o en cerrarse del todo.
const GIRA_LA_HOJA_S: f32 = 0.38;
/// La puerta que se abre: cuadros de su dibujo, lo que miden en px y a qué
/// escala van en el mapa (`tools/arte/puertas.py`).
const CUADROS_DE_PUERTA: usize = 5;
const CUADRO_DE_PUERTA: Vec2 = Vec2::new(48.0, 80.0);
const ESCALA_DE_PUERTA: f32 = 0.5;
/// En las casas con la puerta a un lado, lo que el muro sobresale del umbral.
const GRUESO_DEL_MURO: f32 = 7.0;
/// Cuánto se ve un felpudo: de lejos casi nada, y algo más al acercarse.
const FELPUDO_DE_LEJOS: f32 = 0.22;
const FELPUDO_DE_CERCA: f32 = 0.7;
/// A qué distancia empieza a notarse más y a cuál se ve del todo.
const SE_NOTA_DESDE: (f32, f32) = (150.0, 40.0);

/// Un cuarto de la hoja de interiores, en px del juego (ya con el origen
/// de la hoja).
#[derive(Debug, Clone, Deserialize)]
pub(crate) struct Cuarto {
    pub casa: String,
    suelo: (f32, f32, f32, f32),
    /// Donde se aparece al entrar: justo por dentro de la puerta.
    pub llegada: (f32, f32),
    /// El escalón: pisarlo es salir.
    salida: (f32, f32),
    sitios: Vec<(String, (f32, f32))>,
    cosas: Vec<(String, (f32, f32))>,
}

impl Cuarto {
    /// Si un punto cae en este cuarto (con su pared y su escalón).
    pub(crate) fn tiene(&self, (x, y): (f32, f32)) -> bool {
        let (x0, y0, x1, y1) = self.suelo;
        x >= x0 - 12.0 && x <= x1 + 12.0 && y >= y0 - 70.0 && y <= y1 + 48.0
    }

    /// Dónde se pone alguien: su sitio si lo tiene, y si no el primero de
    /// los de visita que quede libre.
    pub(crate) fn sitio_de(&self, quien: &str, ocupados: &[(f32, f32)]) -> (f32, f32) {
        let libre = |p: &(f32, f32)| ocupados.iter().all(|o| (o.0 - p.0).hypot(o.1 - p.1) > 30.0);
        self.sitios
            .iter()
            .find(|(q, _)| q == quien)
            .or_else(|| self.sitios.iter().find(|(q, p)| q.is_empty() && libre(p)))
            .or_else(|| self.sitios.iter().find(|(_, p)| libre(p)))
            .map_or(self.llegada, |(_, p)| *p)
    }
}

#[derive(Resource)]
pub(crate) struct Interiores {
    pub casas: Casas,
    cuartos: Vec<Cuarto>,
    /// Lo que lleva empujando contra una puerta.
    empuje: f32,
    /// Recién salido: hasta que no se suelta el paso, la puerta no vuelve a
    /// tragarse al narrador.
    recien_salido: bool,
    /// Si lo de arriba viene de haber salido por una puerta (y basta con
    /// dejar de andar hacia ella) o de empezar la partida junto a una (y
    /// entonces hay que apartarse).
    salio_por_la_puerta: bool,
    /// La puerta por la que se está pasando.
    pasa: Option<Pasa>,
    /// La última puerta que se abrió: la casa y cuánto está abierta.
    puerta: Option<(String, f32)>,
}

/// La mano en la puerta: a dónde se va cuando se abra.
#[derive(Debug, Clone, Copy)]
struct Pasa {
    falta: f32,
    hoja: usize,
    llega: (f32, f32),
    /// El paso que da hacia la casa, en la pantalla; nada, si se sale.
    adentro: Vec2,
}

impl Interiores {
    /// Al lado de la cama del narrador, donde se pone de pie al levantarse.
    pub(crate) fn junto_a_su_cama(&self) -> Option<(f32, f32)> {
        let cuarto = self.cuarto(SU_CASA)?;
        let cama = cuarto.cosas.iter().find(|(id, _)| id == "cama")?;
        Some(cama.1)
    }

    pub(crate) fn cargar() -> Interiores {
        let casas = Casas::leer(CASAS_RON).expect("assets/progresion/casas.ron debe cargar");
        let mut cuartos: Vec<Cuarto> =
            ron::from_str(CUARTOS_RON).expect("assets/mapas/interiores/cuartos.ron debe cargar");
        let (ox, oy) = crate::hojas::ORIGEN_DE_INTERIORES;
        let mover = |p: &mut (f32, f32)| {
            p.0 += ox;
            p.1 += oy;
        };
        for c in &mut cuartos {
            c.suelo = (
                c.suelo.0 + ox,
                c.suelo.1 + oy,
                c.suelo.2 + ox,
                c.suelo.3 + oy,
            );
            mover(&mut c.llegada);
            mover(&mut c.salida);
            c.sitios.iter_mut().for_each(|(_, p)| mover(p));
            c.cosas.iter_mut().for_each(|(_, p)| mover(p));
        }
        Interiores {
            casas,
            cuartos,
            empuje: 0.0,
            // Al empezar se puede estar ya a la puerta de casa: no se entra
            // hasta haberse apartado de ella una vez.
            recien_salido: true,
            salio_por_la_puerta: false,
            pasa: None,
            puerta: None,
        }
    }

    pub(crate) fn cuarto(&self, casa: &str) -> Option<&Cuarto> {
        self.cuartos.iter().find(|c| c.casa == casa)
    }

    /// La cosa de una casa que se tiene delante, y dónde está.
    pub(crate) fn cosa_cerca(&self, px: (f32, f32)) -> Option<(&str, (f32, f32))> {
        self.cuarto_en(px)?
            .cosas
            .iter()
            .find(|(_, p)| (p.0 - px.0).hypot(p.1 - px.1) <= DE_CERCA)
            .map(|(cosa, p)| (cosa.as_str(), *p))
    }

    /// El cuarto en el que cae un punto de la hoja de interiores.
    pub(crate) fn cuarto_en(&self, px: (f32, f32)) -> Option<&Cuarto> {
        self.cuartos.iter().find(|c| c.tiene(px))
    }
}

/// Lo que se adentra al abrir, sin pasar del umbral. Sale negativo si ya lo
/// ha pasado: eso es lo que hay que devolverlo.
fn paso_adentro(hacia: Vec2, desde: Vec2) -> f32 {
    (DEL_ESCALON_AL_UMBRAL - SIN_PASAR_DEL_UMBRAL - desde.dot(hacia)).min(PASO_ADENTRO)
}

/// Lo que hace quien anda con `rumbo` estando en `desde` (visto desde el
/// escalón) ante una puerta por la que se entra `hacia`: si la empuja y si
/// pisa el felpudo yendo a ella. Todo en px del mapa, con la y hacia abajo.
fn ante_la_puerta(hacia: Vec2, desde: Vec2, rumbo: Vec2) -> (bool, bool) {
    // Empujar es andar contra la hoja de la puerta, no contra la pared de
    // al lado: quien pasa junto a la casa sigue de largo.
    let enfrente = desde.perp_dot(hacia).abs() <= ANCHO_DE_LA_PUERTA / 2.0;
    let empuja = enfrente && rumbo.dot(hacia) > 0.6;
    // Pasar por encima del felpudo de largo no es entrar: hay que pisarlo
    // yendo hacia la casa.
    let pisa = desde.length() <= SOBRE_EL_FELPUDO && rumbo.dot(hacia) > 0.25;
    (empuja, pisa)
}

/// La puerta con cuarto que queda a mano desde `aqui`: su cuarto, el nombre
/// de la casa, hacia dónde se entra y dónde se está visto desde el escalón.
pub(crate) fn puerta_a_mano<'a>(
    interiores: &'a Interiores,
    valle: &Mapa,
    aqui: (f32, f32),
) -> Option<(&'a Cuarto, &'a str, Vec2, Vec2)> {
    valle.datos.puertas.iter().find_map(|p| {
        let lejos = (p.x - aqui.0).hypot(p.y - aqui.1);
        if lejos > JUNTO_A_LA_PUERTA {
            return None;
        }
        let cuarto = interiores.cuarto(&p.zona)?;
        let casa = interiores.casas.casa(&p.zona)?;
        let hacia = Vec2::new(p.umbral.0 - p.x, p.umbral.1 - p.y).normalize_or_zero();
        let desde = Vec2::new(aqui.0 - p.x, aqui.1 - p.y);
        Some((cuarto, casa.nombre.as_str(), hacia, desde))
    })
}

/// Lo que el felpudo mide en el suelo, en px del mapa.
const FELPUDO: Vec2 = Vec2::new(30.0, 18.0);

/// Un felpudo a la puerta de cada casa en la que se entra: así se sabe
/// cuáles son sin tener que ir probando.
fn tender_felpudos(
    mut commands: Commands,
    assets: Res<AssetServer>,
    interiores: Res<Interiores>,
    hojas: Option<Res<Hojas>>,
    mut rejillas: ResMut<Assets<TextureAtlasLayout>>,
    mut hecho: Local<bool>,
) {
    let Some(hojas) = hojas.filter(|_| !*hecho) else {
        return;
    };
    *hecho = true;
    let valle = &hojas.mapas()[crate::hojas::VALLE];
    for p in &valle.datos.puertas {
        if interiores.cuarto(&p.zona).is_none() {
            continue;
        }
        let donde = crate::valle::a_mundo(valle, (p.x, p.y));
        commands.spawn((
            Sprite {
                image: assets.load("arte/valle/piezas/felpudo.png"),
                custom_size: Some(FELPUDO),
                color: Color::WHITE.with_alpha(FELPUDO_DE_LEJOS),
                ..default()
            },
            Transform::from_xyz(donde.x, donde.y, 1.55),
            Felpudo,
            crate::relieve::SeTine,
        ));
    }
    // La hoja que se abre y la luz que sale: una para todas, que va a la
    // puerta por la que se pasa.
    let rejilla = rejillas.add(TextureAtlasLayout::from_grid(
        CUADRO_DE_PUERTA.as_uvec2(),
        CUADROS_DE_PUERTA as u32,
        2,
        None,
        None,
    ));
    commands.spawn((
        Sprite::from_atlas_image(
            assets.load("arte/valle/piezas/puerta.png"),
            TextureAtlas {
                layout: rejilla,
                index: 0,
            },
        ),
        bevy::sprite::Anchor::BOTTOM_CENTER,
        Transform::from_scale(Vec3::splat(ESCALA_DE_PUERTA)),
        Visibility::Hidden,
        crate::relieve::SeTine,
        crate::tercera::DePie,
        PuertaQueSeAbre,
    ));
    commands.spawn((
        Sprite {
            image: assets.load("arte/valle/piezas/luz_de_puerta.png"),
            custom_size: Some(Vec2::new(64.0, 46.0)),
            ..default()
        },
        Transform::default(),
        Visibility::Hidden,
        LuzDeLaPuerta,
    ));
}

#[derive(Component)]
struct Felpudo;

#[derive(Component)]
struct PuertaQueSeAbre;

#[derive(Component)]
struct LuzDeLaPuerta;

/// Cuánto se ve un felpudo a esa distancia del narrador.
fn se_nota(lejos: f32) -> f32 {
    let (desde, hasta) = SE_NOTA_DESDE;
    let cerca = ((desde - lejos) / (desde - hasta)).clamp(0.0, 1.0);
    FELPUDO_DE_LEJOS + (FELPUDO_DE_CERCA - FELPUDO_DE_LEJOS) * cerca
}

fn asomar_felpudos(
    narrador: Query<&Transform, With<Narrador>>,
    mut felpudos: Query<(&Transform, &mut Sprite), With<Felpudo>>,
) {
    let Ok(n) = narrador.single() else {
        return;
    };
    let aqui = n.translation.truncate();
    for (t, mut dibujo) in &mut felpudos {
        let alfa = se_nota(t.translation.truncate().distance(aqui));
        if (dibujo.color.alpha() - alfa).abs() > 0.004 {
            dibujo.color.set_alpha(alfa);
        }
    }
}

/// Abre la hoja mientras se pasa y la cierra cuando ya se ha salido.
fn mover_la_puerta(
    time: Res<Time>,
    hojas: Option<Res<Hojas>>,
    mut interiores: ResMut<Interiores>,
    mut hoja: Query<
        (&mut Sprite, &mut Transform, &mut Visibility),
        (With<PuertaQueSeAbre>, Without<LuzDeLaPuerta>),
    >,
    mut luz: Query<
        (&mut Sprite, &mut Transform, &mut Visibility),
        (With<LuzDeLaPuerta>, Without<PuertaQueSeAbre>),
    >,
) {
    let (Some(hojas), Ok(mut hoja), Ok(mut luz)) = (hojas, hoja.single_mut(), luz.single_mut())
    else {
        return;
    };
    // Dentro de la casa la puerta de la calle se queda como está: al salir se
    // la ve cerrarse detrás.
    let en_la_calle = hojas.actual() == VALLE;
    let abre = interiores.pasa.is_some() || hojas.cambiando() || !en_la_calle;
    let paso = time.delta_secs() / GIRA_LA_HOJA_S;
    if let Some((_, cuanto)) = &mut interiores.puerta {
        *cuanto = (*cuanto + if abre { paso } else { -paso }).clamp(0.0, 1.0);
    }
    if !abre && interiores.puerta.as_ref().is_some_and(|p| p.1 == 0.0) {
        interiores.puerta = None;
    }
    let valle = &hojas.mapas()[VALLE];
    let puesta = interiores.puerta.as_ref().and_then(|(casa, cuanto)| {
        let p = valle.datos.puertas.iter().find(|p| p.zona == *casa)?;
        Some((p, *cuanto))
    });
    let Some((p, cuanto)) = puesta else {
        hoja.2.set_if_neq(Visibility::Hidden);
        luz.2.set_if_neq(Visibility::Hidden);
        return;
    };
    let fuera = (p.x - p.umbral.0, p.y - p.umbral.1);
    let de_canto = fuera.0.abs() > fuera.1.abs();
    let cuadro = (cuanto * (CUADROS_DE_PUERTA - 1) as f32).round() as usize;
    if let Some(atlas) = &mut hoja.0.texture_atlas {
        atlas.index = cuadro + if de_canto { CUADROS_DE_PUERTA } else { 0 };
    }
    hoja.0.flip_x = de_canto && fuera.0 < 0.0;
    // De canto, la hoja nace en el muro y sale hacia la calle.
    let corre = if de_canto {
        fuera.0.signum() * (GRUESO_DEL_MURO + CUADRO_DE_PUERTA.x * ESCALA_DE_PUERTA / 2.0)
    } else {
        0.0
    };
    let umbral = crate::valle::a_mundo(valle, (p.umbral.0 + corre, p.umbral.1));
    hoja.1.translation = umbral.extend(crate::relieve::z_de_pie(p.umbral.1 + 3.0));
    let escalon = crate::valle::a_mundo(
        valle,
        (p.umbral.0 + fuera.0 * 0.7, p.umbral.1 + fuera.1 * 0.7),
    );
    luz.1.translation = escalon.extend(1.56);
    luz.0.color.set_alpha(cuanto * 0.55);
    // La puerta cerrada es la que ya está pintada en la casa.
    hoja.2.set_if_neq(if cuadro == 0 {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    });
    luz.2.set_if_neq(Visibility::Inherited);
}

/// Si se puede entrar en las casas: en el Valle, andando, sin nada abierto.
fn se_anda_por_el_valle(
    vista: &Vista,
    perfil: &crate::grieta::Perfil,
    paneles: &Paneles,
    hojas: &Hojas,
    partida: &Partida,
) -> bool {
    // Que alguien esté hablando no cierra las puertas: se entra y se sale
    // igual, y lo que se dice se sigue leyendo al otro lado.
    *vista == Vista::Valle
        && !perfil.ocupado()
        && !paneles.a_pantalla_limpia()
        && !hojas.cambiando()
        && !crate::hojas::encerrado(partida)
        && !partida.terminada()
}

/// Andando contra la puerta de una casa, se entra; pisando el escalón de
/// dentro, se sale por donde se entró.
fn cruzar_la_puerta(
    time: Res<Time>,
    (vista, perfil, paneles): (Res<Vista>, Res<crate::grieta::Perfil>, Res<Paneles>),
    juego: Res<Juego>,
    mapa: Res<MapaDelValle>,
    mut hojas: ResMut<Hojas>,
    mut interiores: ResMut<Interiores>,
    (mut ademan, mut bitacora): (ResMut<crate::ademanes::Ademan>, ResMut<Bitacora>),
    (reposos, movimiento): (
        Res<crate::reposo::Reposos>,
        Res<crate::interfaz::Movimiento>,
    ),
    mut narrador: Query<(&mut Transform, &mut Figura), With<Narrador>>,
) {
    // Con la mano en la puerta: cuando se abre, se pasa.
    if let Some(mut pasa) = interiores.pasa.take() {
        let antes = pasa.falta.min(PASO_ADENTRO_S);
        pasa.falta -= time.delta_secs();
        if pasa.falta > 0.0 {
            // Al ceder la hoja, un paso hacia dentro.
            if pasa.falta <= PASO_ADENTRO_S
                && let Ok((mut n, _)) = narrador.single_mut()
            {
                let paso = pasa.adentro * ((antes - pasa.falta) / PASO_ADENTRO_S);
                n.translation.x += paso.x;
                n.translation.y += paso.y;
            }
            interiores.pasa = Some(pasa);
        } else {
            ademan.soltar();
            hojas.ir(pasa.hoja, pasa.llega);
        }
        return;
    }
    let sin_gesto = movimiento.reducido || reposos.parado();
    if !se_anda_por_el_valle(&vista, &perfil, &paneles, &hojas, &juego.partida) {
        interiores.empuje = 0.0;
        return;
    }
    let Ok((mut n, mut figura)) = narrador.single_mut() else {
        return;
    };
    let aqui = a_px(&mapa.0, n.translation.truncate());
    let anda = figura.paso().is_some();
    let mut abrir = None;
    // En el regreso son casas de otros: el narrador no entra.
    if hojas.actual() == VALLE && !crate::regreso::es(&juego.partida) {
        let entra = puerta_a_mano(&interiores, &mapa.0, aqui).map(|(cuarto, _, hacia, desde)| {
            // En la pantalla la y sube; en el mapa, baja.
            let rumbo = Vec2::new(figura.rumbo().x, -figura.rumbo().y);
            let (empuja, pisa) = ante_la_puerta(hacia, desde, rumbo);
            let va_a_ella = anda && rumbo.dot(hacia) > 0.25;
            let puerta = (cuarto.casa.clone(), cuarto.llegada, hacia, desde);
            (puerta, anda && empuja, anda && pisa, va_a_ella)
        });
        let (ox, oy) = crate::hojas::ORIGEN_DE_INTERIORES;
        match entra {
            // Recién salido no se vuelve a entrar hasta apartarse de la puerta.
            None => {
                interiores.recien_salido = false;
                interiores.empuje = 0.0;
            }
            // Quien acaba de salir y suelta el paso, o tuerce, ya puede
            // volver a entrar sin tener que alejarse.
            Some((_, _, _, va_a_ella)) if interiores.recien_salido => {
                interiores.empuje = 0.0;
                if interiores.salio_por_la_puerta && !va_a_ella {
                    interiores.recien_salido = false;
                }
            }
            // Pisar el felpudo yendo hacia la puerta es entrar.
            Some((puerta, _, true, _)) => {
                interiores.empuje = 0.0;
                abrir = Some(puerta);
            }
            // Y andar contra la puerta, también.
            Some((puerta, true, _, _)) => {
                interiores.empuje += time.delta_secs();
                if interiores.empuje >= EMPUJE_S {
                    interiores.empuje = 0.0;
                    abrir = Some(puerta);
                }
            }
            _ => interiores.empuje = 0.0,
        }
        if let Some((casa, llegada, hacia, desde)) = abrir {
            let llega = (llegada.0 - ox, llegada.1 - oy);
            if sin_gesto {
                hojas.ir(INTERIORES, llega);
                return;
            }
            let rumbo = Vec2::new(hacia.x, -hacia.y);
            figura.mirar_hacia(rumbo);
            let paso = paso_adentro(hacia, desde);
            let adentro = rumbo * paso.max(0.0);
            // Con pocos cuadros por segundo, de una zancada ya está dentro
            // del muro: se le deja ante la hoja.
            n.translation += (rumbo * paso.min(0.0)).extend(0.0);
            ademan.abrir_la_puerta(&reposos);
            bitacora.suena_la_puerta();
            interiores.puerta = Some((casa, 0.0));
            interiores.pasa = Some(Pasa {
                falta: ABRE_S,
                hoja: INTERIORES,
                llega,
                adentro,
            });
        }
    } else if hojas.actual() == INTERIORES
        && let Some(cuarto) = interiores.cuarto_en(aqui)
        && (cuarto.salida.0 - aqui.0).hypot(cuarto.salida.1 - aqui.1) <= EN_EL_ESCALON
    {
        // De vuelta al Valle, un paso por delante de la puerta de la casa.
        let valle = &hojas.mapas()[VALLE];
        let fuera = valle
            .datos
            .puertas
            .iter()
            .find(|p| p.zona == cuarto.casa)
            .map(|p| {
                (
                    p.x + PASO_AL_SALIR * p.angulo.cos(),
                    p.y + PASO_AL_SALIR * p.angulo.sin(),
                )
            })
            .unwrap_or_else(|| crate::valle::aparicion(valle, Some("casa_narrador")));
        let casa = cuarto.casa.clone();
        interiores.recien_salido = true;
        interiores.salio_por_la_puerta = true;
        if sin_gesto {
            hojas.ir(VALLE, fuera);
            return;
        }
        ademan.abrir_la_puerta(&reposos);
        bitacora.suena_la_puerta();
        interiores.puerta = Some((casa, 1.0));
        interiores.pasa = Some(Pasa {
            falta: SALE_S,
            hoja: VALLE,
            llega: fuera,
            adentro: Vec2::ZERO,
        });
    }
}

/// Lo que hay en el cuarto se anota al mirarlo de cerca, una vez.
fn mirar_de_cerca(
    (vista, perfil, paneles): (Res<Vista>, Res<crate::grieta::Perfil>, Res<Paneles>),
    hojas: Res<Hojas>,
    interiores: Res<Interiores>,
    mapa: Res<MapaDelValle>,
    mut juego: ResMut<Juego>,
    mut bitacora: ResMut<Bitacora>,
    mut ademan: ResMut<crate::ademanes::Ademan>,
    narrador: Query<&Transform, With<Narrador>>,
) {
    if !hojas.bajo_techo()
        || !se_anda_por_el_valle(&vista, &perfil, &paneles, &hojas, &juego.partida)
    {
        return;
    }
    let Ok(n) = narrador.single() else {
        return;
    };
    let aqui = a_px(&mapa.0, n.translation.truncate());
    let Some(cuarto) = interiores.cuarto_en(aqui) else {
        return;
    };
    let cerca = cuarto
        .cosas
        .iter()
        .find(|(_, p)| (p.0 - aqui.0).hypot(p.1 - aqui.1) <= DE_CERCA);
    if let Some((cosa, donde)) = cerca
        && let Some(que) = interiores
            .casas
            .mirar(&cuarto.casa, cosa, &mut juego.partida.mundo)
    {
        bitacora.anotar(que.to_owned());
        ademan.ante(cosa, *donde);
    }
}

/// La hoja del cuaderno que lleva los encargos (su puesto en `vida::HOJAS`).
pub(crate) const HOJA: usize = 4;

/// La hoja «Encargos»: a la izquierda lo que alguien ha pedido y aún no se
/// le ha llevado; a la derecha lo ya cumplido. Tiene hoja propia porque en
/// la de «Oficio», con las manos llenas, se salía por abajo.
pub(crate) fn paginas(
    partida: &Partida,
    interiores: &Interiores,
    oficio: &yssa_core::oficio::Oficio,
) -> (String, String) {
    let materia = |m: &str| {
        oficio
            .materias
            .iter()
            .find(|x| x.id == m)
            .map_or_else(|| m.to_owned(), |x| x.nombre.clone())
    };
    let mut izquierda = format!("{}\n\nMe han pedido", crate::vida::pestanas(HOJA));
    let pendientes = interiores.casas.pendientes(&partida.mundo, materia);
    if pendientes.is_empty() {
        izquierda +=
            "\nNada por ahora. En las casas,\nquien necesita algo lo dice\nsi se le pregunta.";
    }
    for e in pendientes {
        izquierda += &format!("\n· {e}");
    }
    let mut derecha = String::from("Ya llevé");
    let cumplidos = interiores.casas.cumplidos(&partida.mundo, materia);
    if cumplidos.is_empty() {
        derecha += "\nNada todavía.";
    }
    for e in cumplidos {
        derecha += &format!("\n· {e}");
    }
    (izquierda, derecha)
}

/// Lo que `F` haría ahora en esta casa o en este puesto.
pub(crate) fn a_mano<'a>(partida: &Partida, interiores: &'a Interiores) -> Option<Trato<'a>> {
    interiores
        .casas
        .a_mano(&partida.mundo, &partida.mundo.cerca)
}

/// La receta que sale ahora mismo en el banco que el narrador tiene
/// delante, dentro de una casa: con lo que lleva y con lo que sabe.
pub(crate) fn en_el_banco<'a>(
    partida: &Partida,
    interiores: &Interiores,
    oficio: &'a yssa_core::oficio::Oficio,
    vida: &yssa_core::vida::Vida,
    aqui: (f32, f32),
) -> Option<&'a yssa_core::oficio::Receta> {
    let cuarto = interiores.cuarto_en(aqui)?;
    let (cosa, _) = cuarto
        .cosas
        .iter()
        .find(|(_, p)| (p.0 - aqui.0).hypot(p.1 - aqui.1) <= DE_CERCA)?;
    let grado = |m: &yssa_core::guion::Mundo, c: &str| vida.grado(m, c);
    interiores
        .casas
        .se_hace_en(&cuarto.casa, cosa)
        .iter()
        .filter_map(|id| oficio.recetas.iter().find(|r| r.id == *id))
        .find(|r| oficio.falta_para(r, &partida.mundo, &grado).is_none())
}

/// Lo hace: quien pide o agradece lo dice con su voz, lo demás se anota, y
/// pasa un rato.
pub(crate) fn hacer(
    trato: &Trato,
    interiores: &Interiores,
    partida: &mut Partida,
    bitacora: &mut Bitacora,
    dialogo: &mut Dialogo,
) -> Vec<Suceso> {
    let hecho = interiores.casas.hacer(trato, &mut partida.mundo);
    if let Some((quien, texto)) = &hecho.dice {
        dialogo.decir(&crate::valle::nombre(quien), texto);
    }
    if !hecho.nota.is_empty() {
        bitacora.anotar(hecho.nota);
    }
    partida.avanzar(MINUTOS_DE_UN_TRATO * 60.0)
}

/// La casa en la que se duerme.
const SU_CASA: &str = "casa_narrador";
/// Dónde quedan los pies de quien se acuesta y el centro de la manta,
/// contados desde el punto en que se mira la cama de cerca, en px.
const PIES_EN_LA_CAMA: (f32, f32) = (-45.0, 4.0);
const MANTA_EN_LA_CAMA: (f32, f32) = (-44.0, 0.0);
/// Lo que mide la manta sobre el mapa.
const MANTA: Vec2 = Vec2::new(52.0, 44.0);
/// La manta va por encima de quien duerme.
const Z_DE_LA_MANTA: f32 = 2.6;

/// La manta con la que se tapa el narrador mientras duerme.
#[derive(Component)]
struct Manta;

/// Dormir es acostarse: quien se echa a dormir a la puerta de casa o en
/// mitad del cuarto pasa a su cama y se tapa; al volver la luz (o al
/// cortar el sueño) se levanta por el lado de la cama.
fn acostarse(
    mut commands: Commands,
    assets: Res<AssetServer>,
    espera: Res<crate::esperar::Espera>,
    interiores: Res<Interiores>,
    mapa: Res<MapaDelValle>,
    mut hojas: ResMut<Hojas>,
    mut narrador: Query<(&mut Transform, &mut Figura), With<Narrador>>,
    mantas: Query<Entity, With<Manta>>,
    mut acostado: Local<bool>,
) {
    let Some(cama) = interiores.junto_a_su_cama() else {
        return;
    };
    let Ok((mut n, mut figura)) = narrador.single_mut() else {
        return;
    };
    if !espera.durmiendo() {
        if *acostado {
            *acostado = false;
            let pie = crate::valle::a_mundo(&mapa.0, cama);
            n.translation.x = pie.x;
            n.translation.y = pie.y;
        }
        for manta in &mantas {
            commands.entity(manta).despawn();
        }
        return;
    }
    if *acostado || hojas.cambiando() {
        return;
    }
    let aqui = a_px(&mapa.0, n.translation.truncate());
    let junto_a_la_cama = hojas.actual() == INTERIORES
        && interiores
            .cuarto_en(aqui)
            .is_some_and(|c| c.casa == SU_CASA)
        && (cama.0 - aqui.0).hypot(cama.1 - aqui.1) <= DE_CERCA * 1.5;
    if !junto_a_la_cama {
        // De la calle, o del otro lado del cuarto, a la cama, con su aguada.
        let (ox, oy) = crate::hojas::ORIGEN_DE_INTERIORES;
        hojas.ir(INTERIORES, (cama.0 - ox, cama.1 - oy));
        return;
    }
    *acostado = true;
    figura.mirar_de_frente();
    let pies = crate::valle::a_mundo(
        &mapa.0,
        (cama.0 + PIES_EN_LA_CAMA.0, cama.1 + PIES_EN_LA_CAMA.1),
    );
    n.translation.x = pies.x;
    n.translation.y = pies.y;
    let centro = crate::valle::a_mundo(
        &mapa.0,
        (cama.0 + MANTA_EN_LA_CAMA.0, cama.1 + MANTA_EN_LA_CAMA.1),
    );
    commands.spawn((
        Sprite {
            image: assets.load("arte/valle/piezas/manta.png"),
            custom_size: Some(MANTA),
            ..default()
        },
        Transform::from_xyz(centro.x, centro.y, Z_DE_LA_MANTA),
        Manta,
    ));
}

pub struct InterioresPlugin;

impl Plugin for InterioresPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Interiores::cargar()).add_systems(
            Update,
            (
                tender_felpudos,
                asomar_felpudos,
                (cruzar_la_puerta, mover_la_puerta).chain(),
                mirar_de_cerca,
                acostarse,
            ),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hojas() -> Hojas {
        Hojas::nuevas(crate::valle::cargar_mapa())
    }

    #[test]
    fn al_abrir_se_acerca_sin_pasar_del_umbral() {
        let hacia = Vec2::new(0.0, -1.0);
        assert_eq!(paso_adentro(hacia, Vec2::new(0.0, 5.0)), PASO_ADENTRO);
        for y in -30..=30 {
            let desde = Vec2::new(0.0, y as f32);
            let queda = DEL_ESCALON_AL_UMBRAL - desde.dot(hacia) - paso_adentro(hacia, desde);
            assert!(queda >= SIN_PASAR_DEL_UMBRAL);
        }
    }

    #[test]
    fn cada_casa_tiene_su_cuarto_y_cada_cosa_su_sitio() {
        let i = Interiores::cargar();
        let hojas = hojas();
        let dentro = &hojas.mapas()[INTERIORES];
        for casa in &i.casas.casas {
            let cuarto = i
                .cuarto(&casa.id)
                .unwrap_or_else(|| panic!("{} no tiene cuarto", casa.id));
            // Todo lo que se mira en casas.ron está pintado en el cuarto, y al revés.
            let mut en_el_ron: Vec<&str> = casa.cosas.iter().map(|c| c.id.as_str()).collect();
            let mut pintadas: Vec<&str> = cuarto.cosas.iter().map(|(c, _)| c.as_str()).collect();
            en_el_ron.sort_unstable();
            pintadas.sort_unstable();
            assert_eq!(en_el_ron, pintadas, "{}", casa.id);
            // Dentro, la zona se llama como la casa, y todo se pisa.
            let puntos = [cuarto.llegada, cuarto.salida]
                .into_iter()
                .chain(cuarto.sitios.iter().map(|(_, p)| *p))
                .chain(cuarto.cosas.iter().map(|(_, p)| *p));
            for p in puntos {
                assert!(dentro.caminable(p.0, p.1), "{}: {p:?}", casa.id);
                assert_eq!(
                    dentro.zona_en(p.0, p.1).map(|z| z.id.as_str()),
                    Some(casa.id.as_str())
                );
                assert!(cuarto.tiene(p));
            }
            // Quien vive o trabaja aquí tiene dónde ponerse sin pisar a otro.
            let mut ocupados = Vec::new();
            for quien in &casa.de {
                let sitio = cuarto.sitio_de(quien, &ocupados);
                assert!(!ocupados.contains(&sitio), "{}: {quien} sin sitio", casa.id);
                ocupados.push(sitio);
            }
        }
        assert_eq!(i.cuartos.len(), i.casas.casas.len());
    }

    #[test]
    fn de_cada_cuarto_se_llega_andando_a_todo() {
        let i = Interiores::cargar();
        let hojas = hojas();
        let dentro = &hojas.mapas()[INTERIORES];
        for cuarto in &i.cuartos {
            let destinos = [cuarto.salida]
                .into_iter()
                .chain(cuarto.sitios.iter().map(|(_, p)| *p))
                .chain(cuarto.cosas.iter().map(|(_, p)| *p));
            for p in destinos {
                assert!(
                    dentro.camino(cuarto.llegada, p).is_some(),
                    "{}: no se llega a {p:?}",
                    cuarto.casa
                );
            }
        }
    }

    #[test]
    fn un_cuarto_no_se_confunde_con_otro() {
        let i = Interiores::cargar();
        for a in &i.cuartos {
            for b in &i.cuartos {
                if a.casa != b.casa {
                    assert!(!b.tiene(a.llegada) && !b.tiene(a.salida));
                }
            }
            assert_eq!(i.cuarto_en(a.llegada).map(|c| &c.casa), Some(&a.casa));
        }
    }

    #[test]
    fn a_la_puerta_de_una_casa_del_valle_se_puede_entrar() {
        let i = Interiores::cargar();
        let valle = crate::valle::cargar_mapa();
        for casa in &i.casas.casas {
            let p = valle
                .datos
                .puertas
                .iter()
                .find(|p| p.zona == casa.id)
                .unwrap();
            // Delante de la puerta se pisa, y desde ahí se ofrece entrar.
            assert!(
                valle.caminable(p.x, p.y),
                "{}: no se pisa su puerta",
                casa.id
            );
            let (cuarto, nombre, hacia, _) = puerta_a_mano(&i, &valle, (p.x, p.y)).unwrap();
            assert_eq!(cuarto.casa, casa.id);
            assert_eq!(nombre, casa.nombre);
            assert!(hacia.length() > 0.9);
        }
        // Lejos de toda puerta, nada.
        assert!(puerta_a_mano(&i, &valle, (3000.0, 2300.0)).is_none());
    }

    #[test]
    fn se_entra_de_frente_y_no_al_pasar_junto_a_la_casa() {
        // La puerta del comedor: se entra hacia el norte.
        let norte = Vec2::new(0.0, -1.0);
        // De frente, a un paso del escalón y andando hacia la casa: se pisa.
        assert_eq!(
            ante_la_puerta(norte, Vec2::new(3.0, 8.0), norte),
            (true, true)
        );
        // Empujando la hoja desde más atrás: se empuja, aún no se pisa.
        assert_eq!(
            ante_la_puerta(norte, Vec2::new(-6.0, 30.0), norte),
            (true, false)
        );
        // Subiendo junto a la casa, a un lado de la puerta: ni lo uno ni lo otro.
        assert_eq!(
            ante_la_puerta(norte, Vec2::new(36.0, 10.0), norte),
            (false, false)
        );
        // Cruzando el felpudo de lado o saliendo: tampoco.
        assert_eq!(
            ante_la_puerta(norte, Vec2::new(2.0, 4.0), Vec2::X),
            (false, false)
        );
        assert_eq!(
            ante_la_puerta(norte, Vec2::new(2.0, 4.0), -norte),
            (false, false)
        );
    }

    #[test]
    fn los_encargos_y_los_trueques_se_hacen_donde_dicen() {
        let i = Interiores::cargar();
        let hojas = hojas();
        let nombres = hojas.mapas()[VALLE].clone();
        for e in &i.casas.encargos {
            assert!(i.cuarto(&e.casa).is_some(), "{}", e.id);
        }
        for t in &i.casas.trueques {
            assert!(
                i.cuarto(&t.casa).is_some() || nombres.datos.zonas.iter().any(|z| z.id == t.casa),
                "{}",
                t.id
            );
        }
    }
}
