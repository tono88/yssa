//! Las hojas aparte: el borde poniente, la meseta con la cápsula y el Valle
//! de mucho después. Cada una es un mapa como el del Valle, pintado por
//! arte (`assets/mapas/<hoja>/`, que prepara `tools/hoja_a_juego.py`), y
//! está lejos de las demás: se pasa de una a otra por un sitio concreto
//! (el puente de tablones, el montacargas) y el papel se lava un momento.
//!
//! El mapa en el que se anda es siempre `MapaDelValle`: al pasar se cambia
//! por el de la hoja nueva, y todo lo que mira el mapa (zonas, muros,
//! caminos de la gente) sigue valiendo sin saber de hojas.

use bevy::prelude::*;
use yssa_core::casas::casa_de;
use yssa_core::guion::Cond;
use yssa_core::mapa::{self, Mapa};
use yssa_core::partida::Partida;

use crate::circulos::{Colocar, Trama, ULTIMO};
use crate::valle::{
    Bitacora, DelMapa, Dialogo, Juego, MapaDelValle, Narrador, Paneles, ProgresionDelValle, Vista,
    a_mundo, a_px,
};

pub(crate) const VALLE: usize = 0;
const PONIENTE: usize = 1;
pub(crate) const MESETA: usize = 2;
pub(crate) const REGRESO: usize = 3;
/// Las casas por dentro: todos los cuartos en una hoja (`interiores.rs`).
pub(crate) const INTERIORES: usize = 4;

/// La esquina de la hoja de interiores, en px.
pub(crate) const ORIGEN_DE_INTERIORES: (f32, f32) = (40_000.0, 0.0);

/// Lo que va dentro del ejecutable de cada hoja aparte, y dónde se pone.
struct DeHoja {
    carpeta: &'static str,
    zonas: &'static str,
    rejilla: &'static [u8],
    /// Su esquina, en px: lejos de las demás.
    origen: (f32, f32),
}

const APARTE: [DeHoja; 4] = [
    DeHoja {
        carpeta: "poniente",
        zonas: include_str!("../../../assets/mapas/poniente/zonas.ron"),
        rejilla: include_bytes!("../../../assets/mapas/poniente/rejilla.bin"),
        origen: (10_000.0, 0.0),
    },
    DeHoja {
        carpeta: "meseta",
        zonas: include_str!("../../../assets/mapas/meseta/zonas.ron"),
        rejilla: include_bytes!("../../../assets/mapas/meseta/rejilla.bin"),
        origen: (20_000.0, 0.0),
    },
    DeHoja {
        carpeta: "regreso",
        zonas: include_str!("../../../assets/mapas/regreso/zonas.ron"),
        rejilla: include_bytes!("../../../assets/mapas/regreso/rejilla.bin"),
        origen: (30_000.0, 0.0),
    },
    DeHoja {
        carpeta: "interiores",
        zonas: include_str!("../../../assets/mapas/interiores/zonas.ron"),
        rejilla: include_bytes!("../../../assets/mapas/interiores/rejilla.bin"),
        origen: ORIGEN_DE_INTERIORES,
    },
];

/// Lugares del guion que no son un sitio del mapa, con el nombre que se
/// les da en las notas.
const SIN_SITIO: [(&str, &str); 3] = [
    ("sala", "Afuera"),
    ("mapa", "El Valle"),
    ("cualquiera", "Donde estés"),
];

/// Un punto de una hoja al aire libre, en los px en que se anda por el
/// juego, para quien no tiene las hojas a mano.
pub(crate) fn a_px_del_juego(hoja: usize, (x, y): (f32, f32)) -> (f32, f32) {
    let o = hoja
        .checked_sub(1)
        .and_then(|i| APARTE.get(i))
        .map_or((0.0, 0.0), |h| h.origen);
    (x + o.0, y + o.1)
}

/// La cápsula, en px de la hoja de la meseta: centro y radio de lo que se
/// pisa dentro (los mismos de `tools/hoja_a_juego.py`).
const CAPSULA: (f32, f32, f32) = (1480.0, 640.0, 66.0);

/// Un sitio por el que se pasa de una hoja a otra andando.
struct Paso {
    de: usize,
    /// Dónde se pisa para pasar, en px de su hoja, y a qué distancia vale.
    en: (f32, f32),
    radio: f32,
    /// Cuánto se alarga hacia arriba y hacia abajo: a la orilla de una hoja
    /// se pasa por toda la orilla, no solo por donde acaba el camino.
    orilla: f32,
    a: usize,
    /// Dónde se aparece al otro lado, en px de la hoja de llegada.
    sale: (f32, f32),
    /// Lo que se anota al acercarse.
    dice: &'static str,
    /// Por dónde se dice que se va.
    por: &'static str,
    /// La puerta de `assets/progresion/valle.ron` que lo abre, si la hay.
    puerta: Option<&'static str>,
    /// En qué círculos existe.
    desde: u8,
    hasta: u8,
}

impl Paso {
    /// A qué distancia queda `px` de este paso, que se pisa en `en`.
    fn lejos(&self, en: (f32, f32), px: (f32, f32)) -> f32 {
        let alto = ((px.1 - en.1).abs() - self.orilla).max(0.0);
        (px.0 - en.0).hypot(alto)
    }

    fn existe(&self, circulo: u8) -> bool {
        (self.desde..=self.hasta).contains(&circulo)
    }
}

const PASOS: [Paso; 8] = [
    Paso {
        de: VALLE,
        en: (10.0, 2108.0),
        radio: 44.0,
        orilla: 0.0,
        a: PONIENTE,
        sale: (1950.0, 648.0),
        dice: "El puente de tablones. Al otro lado, el borde poniente.",
        por: "por el puente de tablones, junto a la carpintería",
        puerta: Some("puente_de_la_carpinteria"),
        desde: 0,
        hasta: 2,
    },
    Paso {
        de: PONIENTE,
        en: (2040.0, 648.0),
        radio: 40.0,
        orilla: 0.0,
        a: VALLE,
        sale: (96.0, 2108.0),
        dice: "El puente de tablones, de vuelta al Valle.",
        por: "por el puente de tablones",
        puerta: None,
        desde: 0,
        hasta: 2,
    },
    Paso {
        de: VALLE,
        en: (770.0, 1956.0),
        radio: 13.0,
        orilla: 0.0,
        a: MESETA,
        sale: (310.0, 660.0),
        dice: "El montacargas sube a la meseta.",
        por: "por el montacargas del instituto",
        puerta: Some("montacargas"),
        desde: 0,
        hasta: 2,
    },
    Paso {
        de: MESETA,
        en: (226.0, 660.0),
        radio: 34.0,
        orilla: 0.0,
        a: VALLE,
        sale: (708.0, 1962.0),
        dice: "El montacargas baja al instituto.",
        por: "por el montacargas",
        puerta: None,
        desde: 0,
        hasta: 2,
    },
    Paso {
        de: MESETA,
        en: (226.0, 660.0),
        radio: 34.0,
        orilla: 0.0,
        a: REGRESO,
        sale: (96.0, 258.0),
        dice: "Por aquí se baja al Valle.",
        por: "por el camino que baja",
        puerta: None,
        desde: ULTIMO,
        hasta: ULTIMO,
    },
    Paso {
        de: REGRESO,
        en: (18.0, 258.0),
        radio: 38.0,
        orilla: 0.0,
        a: MESETA,
        sale: (310.0, 660.0),
        dice: "Por aquí se sube a la meseta.",
        por: "por el camino que sube",
        puerta: None,
        desde: ULTIMO,
        hasta: ULTIMO,
    },
    // El patio está «a dos calles de donde estuvo la carpintería»: la calle
    // de abajo sale al Valle por donde estaba el puente de tablones.
    Paso {
        de: REGRESO,
        en: (2030.0, 731.0),
        radio: 34.0,
        orilla: 200.0,
        a: VALLE,
        sale: (204.0, 2108.0),
        dice: "La calle sigue hacia donde estuvo la carpintería.",
        por: "por la calle de la carpintería",
        puerta: None,
        desde: ULTIMO,
        hasta: ULTIMO,
    },
    Paso {
        de: VALLE,
        en: (10.0, 2108.0),
        radio: 44.0,
        orilla: 0.0,
        a: REGRESO,
        sale: (1930.0, 731.0),
        dice: "Por aquí se va a tu patio.",
        por: "por la calle de tu patio",
        puerta: None,
        desde: ULTIMO,
        hasta: ULTIMO,
    },
];

/// A qué distancia de un paso se anota que está ahí.
const SE_ANUNCIA_A: f32 = 110.0;
/// Lo que tarda el papel en lavarse y en volver, en segundos.
const LAVADO_S: f32 = 0.45;

/// El cambio de hoja en marcha.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Cambio {
    a: usize,
    /// Dónde se aparece, en px (ya con el origen de su hoja).
    sale: (f32, f32),
    t: f32,
    hecho: bool,
}

#[derive(Resource)]
pub(crate) struct Hojas {
    mapas: Vec<Mapa>,
    actual: usize,
    cambio: Option<Cambio>,
    /// Las hojas que ya tienen su dibujo puesto.
    pintadas: [bool; 5],
    /// El último paso que se anotó, para no repetirlo a cada cuadro.
    anunciado: Option<usize>,
    /// Dentro de la cápsula, mirando lo de fuera en vez de los instrumentos.
    mira_afuera: bool,
    /// Recién llegado por un paso, con las teclas de andar aún apretadas:
    /// hasta que se sueltan no se anda, para no volverse sin querer.
    sin_soltar: bool,
    /// Lo mismo, pedido de antemano para el cambio de hoja que está en curso.
    al_llegar_suelta: bool,
}

impl Hojas {
    pub(crate) fn nuevas(valle: Mapa) -> Hojas {
        let mut mapas = vec![valle];
        for h in &APARTE {
            let datos = mapa::leer_zonas(h.zonas)
                .unwrap_or_else(|e| panic!("assets/mapas/{}/zonas.ron: {e}", h.carpeta));
            let hoja = Mapa::nuevo(datos, Vec::new(), 8, h.rejilla.to_vec())
                .unwrap_or_else(|e| panic!("assets/mapas/{}/rejilla.bin: {e}", h.carpeta));
            mapas.push(hoja.desplazado(h.origen.0, h.origen.1));
        }
        // Cada hoja sabe cómo se llaman los lugares de las otras.
        let nombres: Vec<(String, String)> = mapas
            .iter()
            .flat_map(|m| m.datos.zonas.iter())
            .map(|z| (z.id.clone(), z.nombre.clone()))
            .chain(
                SIN_SITIO
                    .iter()
                    .map(|(a, b)| (a.to_string(), b.to_string())),
            )
            .collect();
        for m in &mut mapas {
            for (id, nombre) in &nombres {
                m.nombrar_de_fuera(id, nombre);
            }
        }
        Hojas {
            mapas,
            actual: VALLE,
            cambio: None,
            pintadas: [true, false, false, false, false],
            anunciado: None,
            mira_afuera: false,
            sin_soltar: false,
            al_llegar_suelta: false,
        }
    }

    /// La hoja en la que está el narrador.
    pub(crate) fn actual(&self) -> usize {
        self.actual
    }

    pub(crate) fn en_el_valle(&self) -> bool {
        self.actual == VALLE
    }

    /// En pleno lavado del papel: nadie se mueve.
    pub(crate) fn cambiando(&self) -> bool {
        self.cambio.is_some()
    }

    /// Si hay que soltar las teclas de andar antes de seguir andando.
    pub(crate) fn sin_soltar(&self) -> bool {
        self.sin_soltar
    }

    /// En la otra hoja no se sigue andando hasta soltar las teclas.
    pub(crate) fn que_suelte_al_llegar(&mut self) {
        self.al_llegar_suelta = true;
    }

    pub(crate) fn solto(&mut self) {
        self.sin_soltar = false;
    }

    pub(crate) fn mira_afuera(&self) -> bool {
        self.mira_afuera
    }

    /// Deja de mirar afuera (al echar a andar).
    pub(crate) fn volver_adentro(&mut self) {
        self.mira_afuera = false;
    }

    /// Bajo techo: dentro de una casa no hay cielo ni matas.
    pub(crate) fn bajo_techo(&self) -> bool {
        self.actual == INTERIORES
    }

    /// Si el narrador está donde el tiempo le toca: ni en una casa ni en la
    /// cápsula cerrada.
    pub(crate) fn a_la_intemperie(&self, partida: &Partida) -> bool {
        !self.bajo_techo() && !encerrado(partida)
    }

    /// Si se está viendo la cápsula cerrada desde arriba.
    pub(crate) fn capsula_a_la_vista(&self, partida: &Partida) -> bool {
        self.actual == MESETA && encerrado(partida)
    }

    /// Empieza el cambio a otra hoja, para aparecer en un punto suyo (en px
    /// de esa hoja). Si ya hay un cambio en marcha, no hace nada.
    pub(crate) fn ir(&mut self, a: usize, local: (f32, f32)) {
        if self.cambio.is_none() {
            self.cambio = Some(Cambio {
                a,
                sale: self.px(a, local),
                t: 0.0,
                hecho: false,
            });
        }
    }

    /// Lo mismo, sin viaje: de un cuadro al siguiente y sin velo, para cuando
    /// otra cosa tapa la pantalla.
    pub(crate) fn ir_ya(&mut self, a: usize, local: (f32, f32)) {
        self.cambio = Some(Cambio {
            a,
            sale: self.px(a, local),
            t: 2.0,
            hecho: false,
        });
    }

    /// Dónde queda una zona al aire libre: su hoja y su centro, en px del
    /// juego.
    pub(crate) fn sitio_de(&self, zona: &str) -> Option<(usize, (f32, f32))> {
        let hasta = self.mapas.len().min(INTERIORES);
        self.mapas[..hasta].iter().enumerate().find_map(|(i, m)| {
            let z = m.datos.zonas.iter().find(|z| z.id == zona)?;
            Some((i, z.forma.centro().unwrap_or(m.centro())))
        })
    }

    /// Si se está dentro de la casa en la que queda `zona`, su centro ahí.
    pub(crate) fn en_esta_casa(&self, estoy: Option<&str>, zona: &str) -> Option<(f32, f32)> {
        if !self.bajo_techo() || casa_de(estoy?) != casa_de(zona) {
            return None;
        }
        let zonas = &self.mapas[INTERIORES].datos.zonas;
        zonas.iter().find(|z| z.id == zona)?.forma.centro()
    }

    /// Hacia dónde andar para llegar a una zona desde la hoja en que se
    /// está: a ella misma o al paso que lleva a la suya, que se nombra.
    /// Bajo techo no se sabe.
    pub(crate) fn camino_a(
        &self,
        zona: &str,
        circulo: u8,
    ) -> Option<((f32, f32), Option<&'static str>)> {
        if self.bajo_techo() {
            return None;
        }
        let (hoja, centro) = self.sitio_de(zona)?;
        if hoja == self.actual {
            // A lo que está dentro de una casa se va por su puerta.
            let casa = casa_de(zona);
            let puerta = self.mapas[hoja].puerta_de(casa).filter(|_| casa != zona);
            let centro = puerta.map_or(centro, |p| (p.x, p.y));
            return Some((centro, None));
        }
        let paso = self.salida_hacia(circulo, zona)?;
        Some((self.px(paso.de, paso.en), Some(paso.por)))
    }

    /// Dónde aparecer para estar en una zona al aire libre: un punto suyo
    /// que se pise y que quede lejos de cualquier paso a otra hoja. Quien
    /// llega por la agenda no se sube sin querer al montacargas.
    pub(crate) fn llegada_a(&self, zona: &str) -> Option<(usize, (f32, f32))> {
        // El sótano es una boca pequeña con el montacargas dentro: no hay
        // sitio para apartarse más.
        const HOLGURA: f32 = 12.0;
        let (hoja, centro) = self.sitio_de(zona)?;
        let mapa = &self.mapas[hoja];
        let vale = |(x, y): (f32, f32)| {
            mapa.caminable(x, y)
                && mapa.zona_en(x, y).is_some_and(|z| z.id == zona)
                && PASOS.iter().filter(|p| p.de == hoja).all(|p| {
                    let en = self.px(p.de, p.en);
                    p.lejos(en, (x, y)) > p.radio + HOLGURA
                })
        };
        let cerca = (0..=40).flat_map(|anillo| {
            let r = anillo as f32 * 6.0;
            (0..8).map(move |k| {
                let a = k as f32 * std::f32::consts::FRAC_PI_4;
                (centro.0 + a.cos() * r, centro.1 + a.sin() * r)
            })
        });
        Some((hoja, cerca.into_iter().find(|c| vale(*c)).unwrap_or(centro)))
    }

    /// Como `ir`, pero a un punto dado ya en px del juego.
    pub(crate) fn ir_a_px(&mut self, a: usize, px: (f32, f32)) {
        if self.cambio.is_none() {
            self.cambio = Some(Cambio {
                a,
                sale: px,
                t: 0.0,
                hecho: false,
            });
        }
    }

    /// Por dónde se sale de esta hoja hacia la de una zona: el sitio que se
    /// pisa, en px del juego. `None` si la zona es de aquí o no se llega.
    pub(crate) fn paso_hacia(&self, circulo: u8, zona: &str) -> Option<(f32, f32)> {
        self.salida_hacia(circulo, zona)
            .map(|p| self.px(p.de, p.en))
    }

    fn salida_hacia(&self, circulo: u8, zona: &str) -> Option<&'static Paso> {
        let (meta, _) = self.sitio_de(zona)?;
        // De la hoja de la zona hacia atrás, hasta dar con esta.
        let mut vistas = vec![meta];
        let mut i = 0;
        while let Some(&hoja) = vistas.get(i) {
            for p in PASOS.iter().filter(|p| p.a == hoja && p.existe(circulo)) {
                if p.de == self.actual && meta != self.actual {
                    return Some(p);
                }
                if !vistas.contains(&p.de) {
                    vistas.push(p.de);
                }
            }
            i += 1;
        }
        None
    }

    /// Un punto de una hoja, en los px en que se anda por el juego.
    pub(crate) fn px(&self, hoja: usize, local: (f32, f32)) -> (f32, f32) {
        let o = self.mapas[hoja].origen();
        (local.0 + o.0, local.1 + o.1)
    }

    /// La hoja en la que cae un punto.
    fn hoja_de(&self, px: (f32, f32)) -> Option<usize> {
        self.mapas.iter().position(|m| m.contiene(px.0, px.1))
    }

    /// Pone como mapa el de la hoja en la que cae un punto (al retomar una
    /// partida guardada lejos del Valle).
    pub(crate) fn situar(&mut self, mapa: &mut MapaDelValle, px: (f32, f32)) {
        if let Some(hoja) = self.hoja_de(px)
            && hoja != self.actual
        {
            self.actual = hoja;
            mapa.0 = self.mapas[hoja].clone();
        }
    }

    /// El centro de la cápsula, en px.
    fn capsula(&self) -> (f32, f32) {
        self.px(MESETA, (CAPSULA.0, CAPSULA.1))
    }

    /// Si un punto está dentro de la cápsula.
    pub(crate) fn dentro_de_la_capsula(&self, px: (f32, f32)) -> bool {
        let c = self.capsula();
        (px.0 - c.0).hypot(px.1 - c.1) <= CAPSULA.2
    }

    /// El mapa de todas las hojas, para plantarlas.
    pub(crate) fn mapas(&self) -> &[Mapa] {
        &self.mapas
    }
}

/// Mientras la cápsula está cerrada, el narrador no sale de ella: desde
/// que entra, al final del círculo 2, hasta que vuelve, en el último.
pub(crate) fn encerrado(partida: &Partida) -> bool {
    match partida.guion.circulo {
        2 => partida.mundo.hechos.contains("entro_en_la_capsula"),
        3..=5 => true,
        _ => false,
    }
}

/// La cápsula por dentro, vista desde arriba: tapa la meseta mientras está
/// cerrada.
#[derive(Component)]
struct CapsulaPorDentro;

/// Lo que mide el dibujo en el mapa: el suelo que se pisa y la pared.
pub(crate) const LADO_DE_LA_CAPSULA: f32 = CAPSULA.2 * 880.0 / 264.0;

/// La penumbra que rodea la cápsula tapa todo lo de la meseta…
const Z_DE_LA_PENUMBRA: f32 = 9.0;
/// …menos a quien está dentro, que va por delante con su sombra.
pub(crate) const Z_DENTRO_DE_LA_CAPSULA: f32 = Z_DE_LA_PENUMBRA + 1.0;

fn cerrar_la_capsula(
    hojas: Res<Hojas>,
    juego: Res<Juego>,
    mut dibujo: Query<&mut Visibility, With<CapsulaPorDentro>>,
) {
    let se_ve = hojas.capsula_a_la_vista(&juego.partida);
    for mut v in &mut dibujo {
        v.set_if_neq(if se_ve {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

/// Si un paso está abierto: su puerta de la progresión, si la tiene.
fn abierto(paso: &Paso, partida: &Partida, progresion: &ProgresionDelValle) -> Result<(), String> {
    let Some(id) = paso.puerta else {
        return Ok(());
    };
    match progresion.0.puerta(id) {
        Some((_, p)) if !p.abre.se_cumple(&partida.mundo, &partida.guion.llave) => {
            Err(p.cerrada_dice.clone())
        }
        _ => Ok(()),
    }
}

/// El paso que hay junto a un punto, y a qué distancia.
fn paso_cerca(hojas: &Hojas, circulo: u8, px: (f32, f32)) -> Option<(usize, f32)> {
    PASOS
        .iter()
        .enumerate()
        .filter(|(_, p)| p.de == hojas.actual && p.existe(circulo))
        .map(|(i, p)| {
            let en = hojas.px(p.de, p.en);
            (i, p.lejos(en, px))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

/// La pintura del suelo de una hoja, para quien la levanta del papel.
pub(crate) fn pintura_de(hoja: usize) -> String {
    match hoja.checked_sub(1).and_then(|i| APARTE.get(i)) {
        Some(de) => format!("mapas/{}/fondo.png", de.carpeta),
        None => "mapas/valle_c0/suelo.png".to_owned(),
    }
}

/// Las capas pintadas de una hoja aparte.
fn pintar(commands: &mut Commands, assets: &AssetServer, hojas: &Hojas, hoja: usize) {
    let Some(de) = hoja.checked_sub(1).and_then(|i| APARTE.get(i)) else {
        return;
    };
    // Los cuartos se pintan de uno en uno, al entrar (`interiores`).
    if hoja == INTERIORES {
        return;
    }
    let mapa = &hojas.mapas[hoja];
    let tamano = Vec2::new(mapa.datos.tamano.0 as f32, mapa.datos.tamano.1 as f32);
    let centro = a_mundo(mapa, mapa.centro());
    let capa = |archivo: &str| Sprite {
        image: assets.load(format!("mapas/{}/{archivo}.png", de.carpeta)),
        custom_size: Some(tamano),
        ..default()
    };
    commands.spawn((
        capa("fondo"),
        Transform::from_translation(centro.extend(0.0)),
        crate::relieve::SeTine,
        DelMapa,
    ));
    commands.spawn((
        capa("etiquetas"),
        Transform::from_translation(centro.extend(4.0)),
        crate::valle::SeDesvanece(1.0),
        crate::valle::Etiquetas,
        DelMapa,
    ));
}

/// El velo de papel que tapa el cambio de hoja.
#[derive(Component)]
pub(crate) struct Velo;

fn preparar(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mapa: Res<MapaDelValle>,
    oficio: Res<crate::oficio::OficioDelValle>,
) {
    let hojas = Hojas::nuevas(mapa.0.clone());
    // Lo que crece en las hojas aparte se planta ya: son los mismos dibujos.
    let dibujos = crate::vegetacion::hoja_de_dibujos(&assets);
    for hoja in &hojas.mapas()[1..INTERIORES] {
        crate::vegetacion::plantar(&mut commands, &dibujos, hoja, &oficio.0);
    }
    let mut hojas = hojas;
    // El suelo y la pared, bajo los pies; la penumbra de alrededor, por
    // encima de todo lo que crece y vuela en la meseta.
    let c = a_mundo(&hojas.mapas[MESETA], hojas.capsula());
    for (dibujo, lado, z) in [
        ("capsula_dentro", LADO_DE_LA_CAPSULA, 0.5),
        ("capsula_fuera", 1400.0, Z_DE_LA_PENUMBRA),
    ] {
        commands.spawn((
            Sprite {
                image: assets.load(format!("arte/valle/piezas/{dibujo}.png")),
                custom_size: Some(Vec2::splat(lado)),
                ..default()
            },
            Transform::from_translation(c.extend(z)),
            Visibility::Hidden,
            CapsulaPorDentro,
        ));
    }
    // `?inicio=<zona>` también vale para los lugares de las hojas aparte; y
    // `?inicio=dentro_<casa>`, para empezar bajo techo, junto a la puerta.
    let pedido = crate::valle::inicio_pedido();
    let dentro = pedido.as_deref().and_then(|z| z.strip_prefix("dentro_"));
    let bajo_techo = dentro.and_then(|casa| {
        let cuartos = crate::interiores::Interiores::cargar();
        Some((INTERIORES, cuartos.cuarto(casa)?.llegada))
    });
    let aparte = pedido.as_deref().and_then(|zona| {
        let hasta = hojas.mapas.len().min(INTERIORES);
        hojas.mapas[..hasta]
            .iter()
            .enumerate()
            .skip(1)
            .find_map(|(i, m)| {
                let z = m.datos.zonas.iter().find(|z| z.id == zona)?;
                Some((i, z.forma.centro().unwrap_or(m.centro())))
            })
    });
    if let Some((hoja, centro)) = bajo_techo.or(aparte) {
        hojas.cambio = Some(Cambio {
            a: hoja,
            sale: centro,
            t: 0.9,
            hecho: false,
        });
    }
    commands.insert_resource(hojas);
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        BackgroundColor(crate::valle::PAPEL_MAPA.with_alpha(0.0)),
        GlobalZIndex(40),
        Visibility::Hidden,
        Velo,
    ));
}

/// Andando se llega a un paso: se anota al acercarse y, si está abierto,
/// al pisarlo empieza el cambio.
fn llegar_a_un_paso(
    vista: Res<Vista>,
    perfil: Res<crate::grieta::Perfil>,
    paneles: Res<Paneles>,
    juego: Res<Juego>,
    progresion: Res<ProgresionDelValle>,
    mapa: Res<MapaDelValle>,
    mut hojas: ResMut<Hojas>,
    mut bitacora: ResMut<Bitacora>,
    narrador: Query<&Transform, With<Narrador>>,
) {
    if *vista != Vista::Valle
        || perfil.ocupado()
        || paneles.a_pantalla_limpia()
        || hojas.cambio.is_some()
        || encerrado(&juego.partida)
    {
        return;
    }
    let Ok(n) = narrador.single() else {
        return;
    };
    let aqui = a_px(&mapa.0, n.translation.truncate());
    let cerca = paso_cerca(&hojas, juego.partida.guion.circulo, aqui)
        .filter(|(_, lejos)| *lejos <= SE_ANUNCIA_A);
    let Some((cual, lejos)) = cerca else {
        hojas.anunciado = None;
        return;
    };
    let paso = &PASOS[cual];
    let abierto = abierto(paso, &juego.partida, &progresion);
    if hojas.anunciado != Some(cual) {
        hojas.anunciado = Some(cual);
        bitacora.anotar(match &abierto {
            Ok(()) => paso.dice.to_string(),
            Err(cerrada) if cerrada.is_empty() => paso.dice.to_string(),
            Err(cerrada) => cerrada.clone(),
        });
    }
    if lejos <= paso.radio && abierto.is_ok() {
        let sale = hojas.px(paso.a, paso.sale);
        hojas.cambio = Some(Cambio {
            a: paso.a,
            sale,
            t: 0.0,
            hecho: false,
        });
    }
}

/// Lava el papel, cambia de hoja con el velo echado y lo retira.
pub(crate) fn cambiar_de_hoja(
    time: Res<Time>,
    assets: Res<AssetServer>,
    movimiento: Res<crate::interfaz::Movimiento>,
    mut commands: Commands,
    mut hojas: ResMut<Hojas>,
    mut mapa: ResMut<MapaDelValle>,
    mut juego: ResMut<Juego>,
    mut narrador: Query<&mut Transform, With<Narrador>>,
    mut velo: Query<(&mut BackgroundColor, &mut Visibility), With<Velo>>,
) {
    // La hoja en la que se está tiene que estar pintada, se haya llegado por
    // un paso o al retomar una partida guardada en ella.
    let actual = hojas.actual;
    if !hojas.pintadas[actual] {
        hojas.pintadas[actual] = true;
        pintar(&mut commands, &assets, &hojas, actual);
    }
    let Some(mut cambio) = hojas.cambio else {
        return;
    };
    let paso = if movimiento.reducido {
        // Sin viaje: el cambio es de un cuadro al siguiente.
        1.0
    } else {
        time.delta_secs().min(0.1) / LAVADO_S
    };
    cambio.t += paso;
    if cambio.t >= 1.0 && !cambio.hecho {
        cambio.hecho = true;
        // Por la puerta de una casa se sigue andando, salvo que ese andar
        // lo vuelva a meter; por un paso, no.
        let suelta = std::mem::take(&mut hojas.al_llegar_suelta);
        hojas.sin_soltar = suelta || (cambio.a != INTERIORES && hojas.actual != INTERIORES);
        hojas.actual = cambio.a;
        hojas.anunciado = None;
        mapa.0 = hojas.mapas[cambio.a].clone();
        let (x, y) = mapa.0.caminable_cerca(cambio.sale.0, cambio.sale.1);
        if let Ok(mut n) = narrador.single_mut() {
            let donde = a_mundo(&mapa.0, (x, y));
            n.translation.x = donde.x;
            n.translation.y = donde.y;
        }
        // La zona de antes ya no vale: la dirá el primer paso.
        juego.partida.mundo.quieto_segundos = 0.0;
    }
    let alfa = if cambio.t < 1.0 {
        cambio.t
    } else {
        (2.0 - cambio.t).max(0.0)
    };
    if let Ok((mut color, mut visible)) = velo.single_mut() {
        color.0 = crate::valle::PAPEL_MAPA.with_alpha(alfa.clamp(0.0, 1.0));
        visible.set_if_neq(if alfa > 0.0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    hojas.cambio = (cambio.t < 2.0).then_some(cambio);
}

/// Lo que pide la trama al empezar un círculo, y la cápsula cerrada: quien
/// debe estar dentro, está dentro.
fn poner_donde_toca(
    juego: Res<Juego>,
    mapa: Res<MapaDelValle>,
    mut trama: ResMut<Trama>,
    mut hojas: ResMut<Hojas>,
    narrador: Query<&Transform, With<Narrador>>,
) {
    if hojas.cambio.is_some() {
        return;
    }
    let Ok(n) = narrador.single() else {
        return;
    };
    let aqui = a_px(&mapa.0, n.translation.truncate());
    let ir = |hojas: &mut Hojas, a: usize, sale: (f32, f32)| {
        hojas.cambio = Some(Cambio {
            a,
            sale,
            t: 0.0,
            hecho: false,
        });
    };
    match trama.colocar.take() {
        Some(Colocar::EnCasa) => {
            let casa = crate::valle::aparicion(&hojas.mapas[VALLE], Some("casa_narrador"));
            ir(&mut hojas, VALLE, casa);
            return;
        }
        Some(Colocar::EnLaCapsula) if !hojas.dentro_de_la_capsula(aqui) => {
            let dentro = hojas.capsula();
            ir(&mut hojas, MESETA, dentro);
            return;
        }
        _ => {}
    }
    if encerrado(&juego.partida) && !hojas.dentro_de_la_capsula(aqui) {
        let dentro = hojas.capsula();
        ir(&mut hojas, MESETA, dentro);
    }
}

/// Dentro de la cápsula, la Q alterna entre los instrumentos y lo de fuera.
fn mirar_afuera(
    pulsadas: Res<crate::teclas::Pulsadas>,
    vista: Res<Vista>,
    paneles: Res<Paneles>,
    dialogo: Res<Dialogo>,
    mapa: Res<MapaDelValle>,
    juego: Res<Juego>,
    mut hojas: ResMut<Hojas>,
    mut bitacora: ResMut<Bitacora>,
    narrador: Query<&Transform, With<Narrador>>,
    perfil: Res<crate::grieta::Perfil>,
) {
    // En primera persona la portilla está siempre delante (`capsula`).
    if perfil.en_capsula {
        return;
    }
    if *vista != Vista::Valle || paneles.a_pantalla_limpia() || hojas.cambio.is_some() {
        return;
    }
    let dentro = hojas.actual == MESETA
        && encerrado(&juego.partida)
        && narrador
            .single()
            .is_ok_and(|n| hojas.dentro_de_la_capsula(a_px(&mapa.0, n.translation.truncate())));
    if !dentro {
        if hojas.mira_afuera {
            hojas.mira_afuera = false;
        }
        return;
    }
    if pulsadas.una(KeyCode::KeyQ) && dialogo.vacio() {
        hojas.mira_afuera = !hojas.mira_afuera;
        bitacora.anotar(
            if hojas.mira_afuera {
                "Te acercas a la cubierta y miras lo de fuera."
            } else {
                "Vuelves a los instrumentos."
            }
            .into(),
        );
    }
}

/// A quién pide el guion tener cerca aquí y ahora, de entre los que no
/// tienen dibujo en el mapa: están, aunque no se les vea.
pub(crate) fn presentes_sin_dibujo(partida: &Partida, con_dibujo: &[&str]) -> Vec<String> {
    let Some(zona) = partida.mundo.zona.as_deref() else {
        return Vec::new();
    };
    let mundo = &partida.mundo;
    let aqui = |c: &Cond| c.zona_pedida().is_none_or(|z| z == zona);
    let mut pedidos: Vec<&str> = Vec::new();
    for e in &partida.guion.escenas {
        let es_de_aqui = e.lugar == zona || e.cuando.zona_pedida() == Some(zona);
        if es_de_aqui && !mundo.hechos.contains(&e.id) {
            pedidos.extend(e.cuando.pide_cerca());
        }
    }
    for d in &partida.guion.descubrimientos {
        if d.zona == zona && !mundo.hechos.contains(&d.id) {
            pedidos.extend(d.requiere.pide_cerca());
        }
    }
    for r in &partida.guion.relecturas {
        // En el regreso ya no está quien las iba a releer.
        if crate::regreso::vive(partida, &r.con)
            && mundo.en_la_mano.as_deref() == Some(r.ficha.as_str())
            && !mundo.hechos.contains(&r.id)
            && aqui(&r.cuando)
        {
            pedidos.extend(r.cuando.pide_cerca());
            pedidos.push(&r.con);
        }
    }
    let mut quienes: Vec<String> = Vec::new();
    for q in pedidos {
        if !con_dibujo.contains(&q) && !quienes.iter().any(|x| x == q) {
            quienes.push(q.to_owned());
        }
    }
    quienes
}

/// A quién espera una escena de la zona del narrador para empezar: todo lo
/// demás que pide ya se cumple y solo falta que esa persona esté cerca. Su
/// rutina puede no traerla nunca por aquí, así que viene ella.
pub(crate) fn solo_falta_que_venga(partida: &Partida) -> Vec<&str> {
    let mundo = &partida.mundo;
    let Some(zona) = mundo.zona.as_deref() else {
        return Vec::new();
    };
    let mut quienes: Vec<&str> = Vec::new();
    for e in &partida.guion.escenas {
        let pide = e.cuando.pide_cerca();
        if pide.is_empty()
            || mundo.hechos.contains(&e.id)
            || (e.lugar != zona && e.cuando.zona_pedida() != Some(zona))
        {
            continue;
        }
        let mut con_ella = mundo.clone();
        con_ella.cerca.extend(pide.iter().map(|q| q.to_string()));
        if e.cuando.se_cumple(&con_ella, &partida.guion.llave) {
            quienes.extend(pide);
        }
    }
    quienes
}

pub struct HojasPlugin;

impl Plugin for HojasPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, preparar).add_systems(
            Update,
            (
                poner_donde_toca,
                llegar_a_un_paso,
                cambiar_de_hoja,
                mirar_afuera,
                cerrar_la_capsula,
            )
                .chain()
                .run_if(resource_exists::<Hojas>),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use yssa_core::guion::Mundo;

    fn hojas() -> Hojas {
        Hojas::nuevas(crate::valle::cargar_mapa())
    }

    #[test]
    fn cada_paso_se_pisa_y_sale_a_suelo_firme() {
        let h = hojas();
        for (i, p) in PASOS.iter().enumerate() {
            let en = h.px(p.de, p.en);
            let sale = h.px(p.a, p.sale);
            assert!(h.mapas[p.de].caminable(en.0, en.1), "paso {i}: no se pisa");
            assert!(
                h.mapas[p.a].caminable(sale.0, sale.1),
                "paso {i}: sale a un muro"
            );
            assert_eq!(h.hoja_de(en), Some(p.de));
            assert_eq!(h.hoja_de(sale), Some(p.a));
            // Al salir no se vuelve a pasar sin querer.
            let vuelta = PASOS
                .iter()
                .filter(|v| v.de == p.a && v.a == p.de && v.existe(p.desde))
                .map(|v| h.px(v.de, v.en))
                .map(|v| (v.0 - sale.0).hypot(v.1 - sale.1))
                .fold(f32::MAX, f32::min);
            assert!(vuelta > 50.0, "paso {i}: sale encima del paso de vuelta");
            // Y desde donde se sale se puede andar hasta el paso de vuelta.
            if let Some(v) = PASOS
                .iter()
                .find(|v| v.de == p.a && v.a == p.de && v.existe(p.desde))
            {
                assert!(h.mapas[p.a].conectados(sale, h.px(v.de, v.en)), "paso {i}");
            }
        }
    }

    #[test]
    fn en_el_regreso_se_llega_a_pie_a_todo_lo_del_guion() {
        let mut h = hojas();
        let g = crate::circulos::guion_de(ULTIMO, &Mundo::default());
        let lugares = g
            .descubrimientos
            .iter()
            .map(|d| d.zona.as_str())
            .chain(g.escenas.iter().map(|e| e.lugar.as_str()));
        for zona in lugares {
            let Some((meta, _)) = h.sitio_de(zona) else {
                assert!(SIN_SITIO.iter().any(|(id, _)| *id == zona), "{zona}");
                continue;
            };
            // Desde la cápsula, de paso en paso.
            h.actual = MESETA;
            let mut donde = h.capsula();
            for _ in 0..PASOS.len() {
                let Some(en) = h.paso_hacia(ULTIMO, zona) else {
                    break;
                };
                assert!(
                    h.mapas[h.actual].conectados(donde, en),
                    "«{zona}»: no se llega al paso de la hoja {}",
                    h.actual
                );
                let (cual, lejos) = paso_cerca(&h, ULTIMO, en).unwrap();
                assert_eq!(lejos, 0.0);
                donde = h.px(PASOS[cual].a, PASOS[cual].sale);
                h.actual = PASOS[cual].a;
            }
            assert_eq!(h.actual, meta, "«{zona}»: no hay camino");
            let mapa = &h.mapas[meta];
            let (x, y) = h.llegada_a(zona).unwrap().1;
            let (x, y) = mapa.caminable_cerca(x, y);
            assert!(mapa.conectados(donde, (x, y)), "«{zona}»: no se llega");
        }
    }

    #[test]
    fn las_puertas_de_los_pasos_existen_en_la_progresion() {
        let progresion =
            ProgresionDelValle(yssa_core::progresion::leer(crate::valle::PROGRESION_RON).unwrap());
        let partida = Partida::nueva(
            crate::circulos::guion_de(0, &Mundo::default()),
            Mundo::default(),
            7,
        );
        for p in &PASOS {
            if let Some(id) = p.puerta {
                assert!(progresion.0.puerta(id).is_some(), "{id}");
                // Al empezar, cerradas, y dicen por qué.
                let cerrada = abierto(p, &partida, &progresion).unwrap_err();
                assert!(!cerrada.is_empty());
            } else {
                assert!(abierto(p, &partida, &progresion).is_ok());
            }
        }
    }

    #[test]
    fn quien_llega_por_la_agenda_cae_en_su_zona_y_no_pisa_ningun_paso() {
        let h = hojas();
        let mundo = Mundo::default();
        // Todos los sitios de los círculos con agenda y laboratorio.
        for n in 1..=2 {
            let g = crate::circulos::guion_de(n, &mundo);
            let lugares = g
                .descubrimientos
                .iter()
                .map(|d| &d.zona)
                .chain(g.eventos.iter().map(|e| &e.lugar));
            for lugar in lugares {
                let Some((hoja, llega)) = h.llegada_a(lugar) else {
                    continue;
                };
                let mapa = &h.mapas[hoja];
                for p in PASOS.iter().filter(|p| p.de == hoja) {
                    let en = h.px(p.de, p.en);
                    let lejos = (llega.0 - en.0).hypot(llega.1 - en.1);
                    assert!(
                        lejos > p.radio + 10.0,
                        "{lugar}: se llega a {lejos:.0} px de «{}»",
                        p.dice
                    );
                }
                // Si la zona tiene algún sitio que se pise, se cae en ella.
                if mapa.caminable(llega.0, llega.1) {
                    let en = mapa.zona_en(llega.0, llega.1).map(|z| z.id.as_str());
                    assert_eq!(en, Some(lugar.as_str()), "{lugar}: se llega a otra zona");
                }
            }
        }
        let (hoja, sotano) = h.llegada_a("sotano").expect("el sótano");
        let mapa = &h.mapas[hoja];
        assert!(mapa.caminable(sotano.0, sotano.1));
        assert_eq!(
            mapa.zona_en(sotano.0, sotano.1).map(|z| z.id.as_str()),
            Some("sotano")
        );
    }

    #[test]
    fn todo_lugar_del_guion_esta_en_alguna_hoja() {
        let h = hojas();
        let mundo = Mundo::default();
        for n in 0..=ULTIMO {
            let g = crate::circulos::guion_de(n, &mundo);
            let lugares = g
                .descubrimientos
                .iter()
                .map(|d| &d.zona)
                .chain(g.escenas.iter().map(|e| &e.lugar))
                .chain(g.eventos.iter().map(|e| &e.lugar));
            for lugar in lugares {
                let esta = h
                    .mapas
                    .iter()
                    .any(|m| m.datos.zonas.iter().any(|z| &z.id == lugar))
                    || SIN_SITIO.iter().any(|(id, _)| id == lugar);
                assert!(esta, "círculo {n}: «{lugar}» no está en ninguna hoja");
            }
        }
        // Y desde cualquier hoja se sabe nombrar los lugares de las otras.
        assert_eq!(h.mapas[VALLE].nombre_de_zona("hospital"), "Hospital");
        assert_eq!(h.mapas[MESETA].nombre_de_zona("sala"), "Afuera");
    }

    #[test]
    fn la_capsula_se_pisa_por_dentro_y_tiene_su_zona() {
        let h = hojas();
        let c = h.capsula();
        let m = &h.mapas[MESETA];
        assert!(m.caminable(c.0, c.1));
        assert_eq!(m.zona_en(c.0, c.1).map(|z| z.id.as_str()), Some("capsula"));
        assert!(h.dentro_de_la_capsula(c));
        assert!(!h.dentro_de_la_capsula((c.0 - 200.0, c.1)));
        // Se entra por la escotilla, andando desde el montacargas.
        assert!(m.conectados(h.px(MESETA, (310.0, 660.0)), c));
        // Fuera del cerco, la meseta.
        let fuera = h.px(MESETA, (900.0, 640.0));
        assert_eq!(
            m.zona_en(fuera.0, fuera.1).map(|z| z.id.as_str()),
            Some("meseta")
        );
    }

    #[test]
    fn en_la_capsula_cerrada_no_gotea_ni_corre_aire() {
        let h = hojas();
        let g = crate::circulos::guion_de(2, &Default::default());
        let mut p = Partida::nueva(g, Default::default(), 7);
        assert!(h.a_la_intemperie(&p));
        p.mundo.hechos.insert("entro_en_la_capsula".into());
        assert!(!h.a_la_intemperie(&p));
    }

    #[test]
    fn dentro_de_la_capsula_no_crece_nada() {
        let h = hojas();
        let c = h.capsula();
        let oficio = crate::oficio::OficioDelValle::default().0;
        for p in crate::vegetacion::sembrar(&h.mapas[MESETA], &oficio) {
            let lejos = (p.sitio.0 - c.0).hypot(p.sitio.1 - c.1);
            assert!(lejos > LADO_DE_LA_CAPSULA / 2.0, "{} dentro", p.dibujo);
        }
    }

    #[test]
    fn la_capsula_se_cierra_cuando_toca() {
        let mundo = Mundo::default();
        let en = |n: u8| Partida::nueva(crate::circulos::guion_de(n, &mundo), Mundo::default(), 7);
        assert!(!encerrado(&en(0)));
        let mut dos = en(2);
        assert!(!encerrado(&dos));
        dos.mundo.hechos.insert("entro_en_la_capsula".into());
        assert!(encerrado(&dos));
        assert!(encerrado(&en(3)) && encerrado(&en(5)));
        assert!(!encerrado(&en(6)));
    }

    #[test]
    fn quien_no_tiene_dibujo_esta_cuando_el_guion_lo_pide() {
        let mundo = Mundo::default();
        let mut p = Partida::nueva(crate::circulos::guion_de(1, &mundo), Mundo::default(), 7);
        let con_dibujo = crate::valle::ELENCO_CON_REPOSO;
        // En algún sitio del círculo 1 hace falta alguien sin dibujo.
        let zonas: Vec<String> = p
            .guion
            .escenas
            .iter()
            .map(|e| e.lugar.clone())
            .chain(p.guion.descubrimientos.iter().map(|d| d.zona.clone()))
            .collect();
        let mut alguien = false;
        for z in zonas {
            p.mover_a(Some(&z));
            let presentes = presentes_sin_dibujo(&p, &con_dibujo);
            assert!(presentes.iter().all(|q| !con_dibujo.contains(&q.as_str())));
            alguien |= !presentes.is_empty();
        }
        assert!(alguien);
    }
}
