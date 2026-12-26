//! Personajes en reposo (#77): quien está quieto respira y hace sus gestos.
//!
//! Las reglas viven en `yssa_core::reposo`; aquí se cargan las tiras de arte
//! (assets/arte/personajes/<id>/reposo/) y se pinta el fotograma que toca.
//! `?reposo=0` (o YSSA_REPOSO=0) lo deja todo en su primer fotograma, para
//! medir y para quien pida menos movimiento. `?gente=<n>` llena el mapa de
//! gente quieta para medir lo que cuesta.

use bevy::prelude::*;
use bevy::sprite::Anchor;
use std::collections::HashMap;
use yssa_core::reposo::{Anim, Animador, Hoja, Reposo};

/// Desde dónde se ve a quien reposa.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Vista {
    Perfil,
    /// En el mapa, mirando hacia abajo.
    Cenital,
    CenitalArriba,
    CenitalIzquierda,
    CenitalDerecha,
}

impl Vista {
    const TODAS: [Vista; 5] = [
        Vista::Perfil,
        Vista::Cenital,
        Vista::CenitalArriba,
        Vista::CenitalIzquierda,
        Vista::CenitalDerecha,
    ];
    /// Las del mapa, en el orden de las direcciones de la hoja de sprites:
    /// abajo, arriba, izquierda, derecha.
    pub const DEL_MAPA: [Vista; 4] = [
        Vista::Cenital,
        Vista::CenitalArriba,
        Vista::CenitalIzquierda,
        Vista::CenitalDerecha,
    ];

    fn nombre(self) -> &'static str {
        match self {
            Vista::Perfil => "perfil",
            Vista::Cenital => "cenital",
            Vista::CenitalArriba => "cenital_arriba",
            Vista::CenitalIzquierda => "cenital_izquierda",
            Vista::CenitalDerecha => "cenital_derecha",
        }
    }
}

/// En las tiras el narrador mide 256 px; en las capas de perfil, 96
/// (docs/arte/reposo.md).
pub const ESCALA_DE_PERFIL: f32 = 0.375;
/// En el mapa, la misma figura que en la hoja de 64 px: el narrador mide
/// 185 px en su tira cenital y 47,5 en la hoja.
pub const ESCALA_CENITAL: f32 = 47.5 / 185.0;

/// Los archivos de arte, dentro del programa para que la web no los pida.
const HOJAS: [(&str, &str); 10] = [
    (
        "narrador",
        include_str!("../../../assets/arte/personajes/narrador/reposo/reposo.ron"),
    ),
    (
        "clara",
        include_str!("../../../assets/arte/personajes/clara/reposo/reposo.ron"),
    ),
    (
        "ari",
        include_str!("../../../assets/arte/personajes/ari/reposo/reposo.ron"),
    ),
    (
        "joel",
        include_str!("../../../assets/arte/personajes/joel/reposo/reposo.ron"),
    ),
    (
        "edda",
        include_str!("../../../assets/arte/personajes/edda/reposo/reposo.ron"),
    ),
    (
        "orla",
        include_str!("../../../assets/arte/personajes/orla/reposo/reposo.ron"),
    ),
    (
        "mara",
        include_str!("../../../assets/arte/personajes/mara/reposo/reposo.ron"),
    ),
    (
        "ilse",
        include_str!("../../../assets/arte/personajes/ilse/reposo/reposo.ron"),
    ),
    (
        "emil",
        include_str!("../../../assets/arte/personajes/emil/reposo/reposo.ron"),
    ),
    (
        "bruno",
        include_str!("../../../assets/arte/personajes/bruno/reposo/reposo.ron"),
    ),
];

/// Los gestos que el narrador hace cuando se los piden (`ademanes`).
const GESTOS_DEL_NARRADOR: &str =
    include_str!("../../../assets/arte/personajes/narrador/gestos/gestos.ron");
const CARPETA_DE_GESTOS: &str = "arte/personajes/narrador/gestos";

/// Los que buscan antes de llegar: la mano toca más tarde.
const TARDAN_MAS: [&str; 2] = ["accionar", "abrir_puerta"];

/// Las hojas de reposo de todo el elenco que las tiene.
#[derive(Resource)]
pub struct Reposos {
    hojas: HashMap<(&'static str, Vista), Hoja>,
    /// Para que cada cual lleve su semilla.
    cuenta: u64,
    quieto: bool,
}

impl Default for Reposos {
    fn default() -> Self {
        let mut hojas = HashMap::new();
        for (quien, texto) in HOJAS {
            let reposo = Reposo::leer(texto).unwrap_or_else(|e| panic!("reposo de {quien}: {e}"));
            for vista in Vista::TODAS {
                if let Some(hoja) = reposo.hoja(vista.nombre()) {
                    hojas.insert((quien, vista), hoja);
                }
            }
        }
        let gestos = Reposo::leer(GESTOS_DEL_NARRADOR)
            .unwrap_or_else(|e| panic!("gestos del narrador: {e}"));
        for a in gestos.anims {
            let vista = Vista::TODAS.into_iter().find(|v| v.nombre() == a.vista);
            if let Some(hoja) = vista.and_then(|v| hojas.get_mut(&("narrador", v))) {
                hoja.a_pedido.push(a);
            }
        }
        Reposos {
            hojas,
            cuenta: 0,
            // Lo pone al día `animar` con la opción «reducir movimiento».
            quieto: crate::valle::parametro("reposo").as_deref() == Some("0"),
        }
    }
}

impl Reposos {
    fn hoja(&self, quien: &str, vista: Vista) -> Option<(&'static str, &Hoja)> {
        self.hojas
            .iter()
            .find(|((q, v), _)| *q == quien && *v == vista)
            .map(|((q, _), h)| (*q, h))
    }

    /// Cuándo llega la mano y cuánto dura un gesto del narrador, si está
    /// dibujado en todas las vistas.
    pub(crate) fn cuanto_dura_el_gesto(&self, nombre: &str) -> Option<(f32, f32)> {
        let mut tiempos = None;
        for vista in Vista::TODAS {
            let hoja = self.hojas.get(&("narrador", vista))?;
            let a = hoja.tira(hoja.puesto(nombre)?);
            let cuadro = if TARDAN_MAS.contains(&nombre) { 4 } else { 2 };
            let toca = a.dur.iter().take(cuadro).sum();
            tiempos = Some((toca, a.dur.iter().sum()));
        }
        tiempos
    }

    /// Dónde tiene la mano en un gesto, desde los pies, en px del mapa (x a
    /// la derecha, y hacia arriba).
    pub(crate) fn mano(&self, direccion: usize, nombre: &str, t: f32) -> Option<Vec2> {
        let hoja = self
            .hojas
            .get(&("narrador", *Vista::DEL_MAPA.get(direccion)?))?;
        let (x, y) = hoja.tira(hoja.puesto(nombre)?).mano_en(t)?;
        Some(Vec2::new(x, y) * ESCALA_CENITAL)
    }

    /// ¿Se pidió todo quieto (`?reposo=0`)?
    pub fn parado(&self) -> bool {
        self.quieto
    }

    #[cfg(test)]
    pub fn tiene(&self, quien: &str, vista: Vista) -> bool {
        self.hoja(quien, vista).is_some()
    }

    /// Lo que hay que ponerle a una entidad para que `quien` repose en ella:
    /// el dibujo con los pies en el origen de la entidad. `None` si arte no
    /// tiene tiras suyas para esa vista.
    pub fn dibujo(
        &mut self,
        assets: &AssetServer,
        quien: &str,
        vista: Vista,
    ) -> Option<(Sprite, Anchor, EnReposo)> {
        let (quien, _) = self.hoja(quien, vista)?;
        Some(self.montar(
            assets,
            quien,
            vista,
            &format!("arte/personajes/{quien}/reposo"),
        ))
    }

    /// Lo mismo para algo que no es del elenco (el perro de un secreto):
    /// se da su hoja y la carpeta de sus tiras.
    pub fn dibujo_de_hoja(
        &mut self,
        assets: &AssetServer,
        clave: &'static str,
        carpeta: &str,
        hoja: Hoja,
    ) -> (Sprite, Anchor, EnReposo) {
        self.hojas.insert((clave, Vista::Perfil), hoja);
        self.montar(assets, clave, Vista::Perfil, carpeta)
    }

    fn montar(
        &mut self,
        assets: &AssetServer,
        quien: &'static str,
        vista: Vista,
        carpeta: &str,
    ) -> (Sprite, Anchor, EnReposo) {
        self.cuenta += 1;
        let hoja = &self.hojas[&(quien, vista)];
        let tiras = (0..hoja.cuantas())
            .map(|i| {
                let carpeta = if i > hoja.gestos.len() {
                    CARPETA_DE_GESTOS
                } else {
                    carpeta
                };
                assets.load(format!("{carpeta}/{}", hoja.tira(i).archivo))
            })
            .collect::<Vec<Handle<Image>>>();
        let animador = Animador::nuevo(self.cuenta, hoja);
        let (tira, cuadro) = if self.quieto {
            (0, 0)
        } else {
            animador.cuadro(hoja)
        };
        (
            Sprite {
                image: tiras[tira].clone(),
                rect: Some(recorte(hoja, tira, cuadro)),
                ..default()
            },
            ancla(&hoja.base),
            EnReposo {
                quien,
                vista,
                animador,
                tiras,
                puesto: (tira, cuadro),
                pide: None,
            },
        )
    }
}

/// El trozo de la tira que ocupa un fotograma.
fn recorte(hoja: &Hoja, tira: usize, cuadro: usize) -> Rect {
    let a = hoja.tira(tira);
    let x = (cuadro as u32 * a.ancho) as f32;
    Rect::new(x, 0.0, x + a.ancho as f32, a.alto as f32)
}

/// Los pies del dibujo, como ancla del sprite (centro = 0, y hacia arriba).
fn ancla(a: &Anim) -> Anchor {
    Anchor(Vec2::new(
        a.ancla.0 as f32 / a.ancho as f32 - 0.5,
        0.5 - a.ancla.1 as f32 / a.alto as f32,
    ))
}

/// Alguien quieto que respira y hace sus gestos.
#[derive(Component)]
pub struct EnReposo {
    quien: &'static str,
    vista: Vista,
    animador: Animador,
    /// La imagen del bucle de base y la de cada gesto.
    tiras: Vec<Handle<Image>>,
    puesto: (usize, usize),
    pide: Option<usize>,
}

impl EnReposo {
    /// Que haga su gesto propio en cuanto pueda (por ejemplo, al hablar).
    pub fn gesto_propio(&mut self) {
        self.pide = Some(0);
    }
}

/// Uno de los que `?gente=<n>` pone de más.
#[derive(Component)]
pub struct DeRelleno;

/// Cuánta gente de más se pidió con `?gente=<n>` (o YSSA_GENTE).
pub fn gente_pedida() -> usize {
    crate::valle::parametro("gente")
        .and_then(|n| n.parse::<usize>().ok())
        .unwrap_or(0)
        .min(GENTE_MAXIMA)
}
const GENTE_MAXIMA: usize = 2000;

/// Dónde va cada uno de los de relleno: una espiral de girasol alrededor
/// de un centro, para que no se tapen y quepan los que se pidan.
pub fn sitio_de_relleno(i: usize, separacion: f32) -> Vec2 {
    let r = separacion * ((i + 1) as f32).sqrt();
    Vec2::from_angle(i as f32 * 2.399_963) * r
}

fn animar(
    time: Res<Time>,
    movimiento: Res<crate::interfaz::Movimiento>,
    mut reposos: ResMut<Reposos>,
    ademan: Res<crate::ademanes::Ademan>,
    mut gente: Query<(&mut EnReposo, &mut Sprite, &mut Anchor, &ViewVisibility)>,
) {
    // «Reducir movimiento» se puede cambiar en la pausa: al ponerla, todos
    // vuelven al primer cuadro de su postura y se quedan en él.
    if reposos.quieto != movimiento.reducido {
        reposos.quieto = movimiento.reducido;
        if reposos.quieto {
            for (mut r, mut sprite, mut pies, _) in &mut gente {
                let Some(hoja) = reposos.hojas.get(&(r.quien, r.vista)) else {
                    continue;
                };
                if r.puesto != (0, 0) {
                    sprite.image = r.tiras[0].clone();
                    sprite.rect = Some(recorte(hoja, 0, 0));
                    *pies = ancla(&hoja.base);
                    r.puesto = (0, 0);
                }
            }
        }
    }
    if reposos.quieto {
        return;
    }
    let dt = time.delta_secs().min(0.25);
    for (mut r, mut sprite, mut pies, visible) in &mut gente {
        // Al narrador le pueden pedir un gesto en cualquier momento, y
        // entonces su dibujo aparece ya haciéndolo.
        let pedido = ademan.a_la_vista().filter(|_| r.quien == "narrador");
        // Lo que no cae en cuadro no se anima: ni cuesta ni gasta sus
        // gestos (es lo que la cámara vio en el cuadro anterior).
        if !visible.get() && pedido.is_none() {
            continue;
        }
        let Some(hoja) = reposos.hojas.get(&(r.quien, r.vista)) else {
            continue;
        };
        let r = &mut *r;
        if let Some(g) = r.pide.take() {
            r.animador.hacer(hoja, Some(g));
        }
        let pedido = pedido.and_then(|(g, t)| {
            let i = hoja.puesto(g)?;
            Some((i, hoja.tira(i).fotograma(t)))
        });
        let toca = if let Some(cuadro) = pedido {
            r.animador.descansar();
            cuadro
        } else {
            r.animador.avanzar(hoja, dt);
            r.animador.cuadro(hoja)
        };
        if toca != r.puesto {
            if toca.0 != r.puesto.0 {
                sprite.image = r.tiras[toca.0].clone();
                // Cada tira tiene su ancho: los pies no se mueven.
                *pies = ancla(hoja.tira(toca.0));
            }
            sprite.rect = Some(recorte(hoja, toca.0, toca.1));
            r.puesto = toca;
        }
    }
}

pub struct ReposoPlugin;

impl Plugin for ReposoPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Reposos>().add_systems(Update, animar);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn todo_el_elenco_con_hojas_las_tiene_en_las_dos_vistas() {
        let r = Reposos::default();
        for (quien, _) in HOJAS {
            assert!(r.tiene(quien, Vista::Perfil), "{quien}");
            assert!(r.tiene(quien, Vista::Cenital), "{quien}");
        }
        assert!(!r.tiene("nadie", Vista::Cenital));
        // El narrador reposa en el mapa mire adonde mire.
        for vista in Vista::DEL_MAPA {
            assert!(r.tiene("narrador", vista), "{vista:?}");
        }
    }

    #[test]
    fn las_tiras_de_arte_miden_lo_que_dice_su_hoja() {
        let r = Reposos::default();
        for ((quien, _), hoja) in &r.hojas {
            for i in 0..=hoja.gestos.len() {
                let a = hoja.tira(i);
                let ruta = format!(
                    "{}/../../assets/arte/personajes/{quien}/reposo/{}",
                    env!("CARGO_MANIFEST_DIR"),
                    a.archivo
                );
                // El tamaño de un PNG va en su cabecera (IHDR).
                let png = std::fs::read(&ruta).unwrap_or_else(|e| panic!("{ruta}: {e}"));
                let numero = |i: usize| u32::from_be_bytes(png[i..i + 4].try_into().unwrap());
                let (ancho, alto) = (numero(16), numero(20));
                assert_eq!(
                    (ancho, alto),
                    (a.ancho * a.fotogramas as u32, a.alto),
                    "{ruta}"
                );
                // Mismo cuadro y mismos pies que el bucle: se cambia de tira
                // sin que el personaje salte.
                assert_eq!(
                    (a.ancho, a.alto, a.ancla),
                    (hoja.base.ancho, hoja.base.alto, hoja.base.ancla),
                    "{ruta}"
                );
            }
        }
    }

    #[test]
    fn el_ancla_son_los_pies_y_el_recorte_un_fotograma() {
        let r = Reposos::default();
        let (_, hoja) = r.hoja("narrador", Vista::Perfil).unwrap();
        // Pies en (35, 257) de un cuadro de 71×262 (la tira a crayón).
        let a = ancla(&hoja.base);
        assert!(a.0.x.abs() < 0.01 && (a.0.y + 0.4809).abs() < 0.01, "{a:?}");
        assert_eq!(recorte(hoja, 0, 2), Rect::new(142.0, 0.0, 213.0, 262.0));
    }

    #[test]
    fn los_de_relleno_no_se_pisan() {
        let sitios: Vec<Vec2> = (0..300).map(|i| sitio_de_relleno(i, 26.0)).collect();
        for (i, a) in sitios.iter().enumerate() {
            for b in &sitios[i + 1..] {
                assert!(a.distance(*b) > 18.0, "{a} {b}");
            }
        }
    }
}
