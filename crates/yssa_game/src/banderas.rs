//! Las banderas de la brigada: estacas con un trapo rojo, como la de la
//! boca, que llevan de la puerta de casa a cada sitio de abajo que aún no
//! se ha pisado. La parte de trepar no se encuentra sola; esto la enseña
//! desde la calle sin poner una flecha en la pantalla. Al bajar la primera
//! vez, alguien las recoge.

use bevy::prelude::*;
use yssa_core::mapa::Mapa;

use crate::grieta::Perfil;
use crate::relieve::{SeTine, z_de_pie};
use crate::valle::{DelMapa, Juego, MapaDelValle, SeDesvanece, a_mundo, salida};

pub struct BanderasPlugin;

impl Plugin for BanderasPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostStartup, plantar)
            .add_systems(Update, recoger);
    }
}

/// Entre estaca y estaca, en px del mapa: desde una se ve la siguiente.
const CADA: f32 = 170.0;
/// Lo que se apartan del camino, para no pisarlas.
const A_UN_LADO: f32 = 30.0;
/// Cerca de la casa no hacen falta, y en la boca ya hay una.
const LEJOS_DE_LOS_CABOS: f32 = 90.0;
/// Dos caminos que van juntos comparten estacas.
const COMPARTEN: f32 = 110.0;

/// Una estaca, con las regiones a las que lleva.
#[derive(Component, Debug, Clone, PartialEq)]
struct Bandera {
    sitio: (f32, f32),
    lleva_a: Vec<String>,
}

fn banderas(mapa: &Mapa, bocas: &[(String, (f32, f32))]) -> Vec<Bandera> {
    let casa = salida(mapa);
    let mut todas: Vec<Bandera> = Vec::new();
    let dista = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).hypot(a.1 - b.1);
    for (region, boca) in bocas {
        let Some(camino) = mapa.camino(casa, *boca) else {
            continue;
        };
        let mut falta = CADA;
        for par in camino.windows(2) {
            let (a, b) = (par[0], par[1]);
            let largo = dista(a, b);
            if largo < 0.01 {
                continue;
            }
            let (ux, uy) = ((b.0 - a.0) / largo, (b.1 - a.1) / largo);
            let mut va = falta;
            while va <= largo {
                let p = (a.0 + ux * va, a.1 + uy * va);
                va += CADA;
                let al_lado = [1.0, -1.0]
                    .map(|l| (p.0 - uy * A_UN_LADO * l, p.1 + ux * A_UN_LADO * l))
                    .into_iter()
                    .find(|(x, y)| mapa.caminable(*x, *y));
                let sitio = al_lado.unwrap_or(p);
                if dista(sitio, casa) < LEJOS_DE_LOS_CABOS
                    || dista(sitio, *boca) < LEJOS_DE_LOS_CABOS
                {
                    continue;
                }
                match todas.iter_mut().find(|t| dista(t.sitio, sitio) < COMPARTEN) {
                    Some(t) if !t.lleva_a.contains(region) => t.lleva_a.push(region.clone()),
                    Some(_) => {}
                    None => todas.push(Bandera {
                        sitio,
                        lleva_a: vec![region.clone()],
                    }),
                }
            }
            falta = va - largo;
        }
    }
    todas
}

fn plantar(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mapa: Res<MapaDelValle>,
    perfil: Res<Perfil>,
) {
    let mapa = &mapa.0;
    let bocas: Vec<_> = perfil
        .bocas()
        .map(|(region, boca)| (region.to_owned(), boca))
        .collect();
    for b in banderas(mapa, &bocas) {
        commands.spawn((
            Sprite::from_image(assets.load("arte/valle/piezas/bandera.png")),
            bevy::sprite::Anchor::BOTTOM_CENTER,
            Transform::from_translation(a_mundo(mapa, b.sitio).extend(z_de_pie(b.sitio.1)))
                .with_scale(Vec3::splat(0.5)),
            crate::tercera::DePie,
            SeDesvanece(1.0),
            SeTine,
            DelMapa,
            b,
        ));
    }
}

/// Las que ya no llevan a ningún sitio nuevo se recogen. Pasa estando
/// abajo o en la portada de otro círculo: nada desaparece a la vista.
fn recoger(mut commands: Commands, juego: Res<Juego>, banderas: Query<(Entity, &Bandera)>) {
    let pisado = |r: &String| {
        juego
            .partida
            .mundo
            .claves
            .contains_key(&format!("bajo_{r}"))
    };
    for (quien, b) in &banderas {
        if b.lleva_a.iter().all(pisado) || juego.partida.guion.circulo > 2 {
            commands.entity(quien).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn las_banderas_llevan_de_casa_a_cada_boca() {
        let mapa = crate::valle::cargar_mapa();
        let bocas: Vec<_> = Perfil::nuevo()
            .bocas()
            .map(|(r, b)| (r.to_owned(), b))
            .collect();
        assert_eq!(bocas.len(), 2);
        let todas = banderas(&mapa, &bocas);
        for (region, boca) in &bocas {
            let suyas: Vec<_> = todas
                .iter()
                .filter(|b| b.lleva_a.contains(region))
                .collect();
            assert!(suyas.len() >= 2, "{region}: {}", suyas.len());
            // Desde casa se ve la primera, desde cada una la siguiente y
            // desde la última, la boca.
            let mut aqui = salida(&mapa);
            let mut quedan = suyas.clone();
            while !quedan.is_empty() {
                let d = |b: &Bandera| (b.sitio.0 - aqui.0).hypot(b.sitio.1 - aqui.1);
                let i = (0..quedan.len())
                    .min_by(|a, b| d(quedan[*a]).total_cmp(&d(quedan[*b])))
                    .unwrap();
                assert!(
                    d(quedan[i]) < CADA * 1.9,
                    "{region}: salto de {}",
                    d(quedan[i])
                );
                aqui = quedan.remove(i).sitio;
            }
            assert!(
                (boca.0 - aqui.0).hypot(boca.1 - aqui.1) < CADA * 1.9,
                "{region}"
            );
        }
        for b in &todas {
            assert!(mapa.caminable(b.sitio.0, b.sitio.1), "{:?}", b.sitio);
        }
    }
}
