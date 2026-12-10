//! La progresión del Valle tal como la escribe el guion
//! (`assets/progresion/valle.ron`): qué habilidades hay y dónde se ganan,
//! qué regiones tiene el Valle, qué abre cada puerta y dónde están las
//! cámaras, que son el único paso al círculo de los árboles.
//!
//! Las condiciones son las mismas del guion (`guion::Cond`). Para las
//! preguntas de mundo (¿se llega a todo?, ¿hay bloqueos blandos?) la
//! progresión se convierte en un `mundo::MundoValle`, donde solo cuentan
//! las habilidades: lo que depende de escenas lo valida ya el guion.

use std::collections::BTreeSet;

use serde::Deserialize;

use crate::guion::Cond;
use crate::mundo::{self, MundoValle, Requisito};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Tipo {
    Instrumento,
    Saber,
}

/// Algo que el narrador lleva o sabe: abre rutas y cambia cómo se observa.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Habilidad")]
pub struct Habilidad {
    pub id: String,
    pub tipo: Tipo,
    /// Quién la da.
    pub de: String,
    /// Dónde se consigue.
    pub zona: String,
    pub se_gana: Cond,
    pub abre: String,
    pub mirada: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Vista {
    Cenital,
    Perfil,
    /// Cenital con interiores de perfil detrás de una boca.
    Mixta,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Umbral {
    Paso,
    /// El único umbral que cambia de vista.
    Boca,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Puerta")]
pub struct Puerta {
    pub id: String,
    /// La región desde la que se entra; si es la propia, la puerta es interior.
    pub de: String,
    pub umbral: Umbral,
    pub abre: Cond,
    /// Lo que el narrador anota cuando no puede pasar.
    pub cerrada_dice: String,
    #[serde(default)]
    pub solo_ida: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Region")]
pub struct Region {
    pub id: String,
    pub vista: Vista,
    pub zonas: Vec<String>,
    pub puertas: Vec<Puerta>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum TipoDeCamara {
    /// Un sitio del Valle donde el tiempo pesa distinto: dentro se camina.
    Natural,
    /// Una máquina: se explora con la mirada.
    Construida,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Camara")]
pub struct Camara {
    pub id: String,
    pub zona: String,
    pub tipo: TipoDeCamara,
    /// Hasta qué círculo deja mirar.
    pub circulo: u8,
    /// Cuántas veces más tiempo pasa fuera mientras se mira.
    pub factor: u32,
    pub se_gana: Cond,
    pub se_ve: String,
    pub puzle: String,
    pub da_ficha: Option<String>,
    pub coste: String,
}

impl Camara {
    /// El nombre que se enseña: el id, con espacios y mayúscula.
    pub fn nombre(&self) -> String {
        let texto = self.id.replace('_', " ");
        let mut letras = texto.chars();
        match letras.next() {
            Some(primera) => primera.to_uppercase().chain(letras).collect(),
            None => texto,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Puzle")]
pub struct Puzle {
    pub id: String,
    pub circulo: u8,
    pub fuente: String,
    pub hace: String,
    pub coste: String,
}

/// El orden que el diseño quiere: sin `habilidad`, lo que nombra `abre`
/// (una región, una puerta o una cámara) tiene que estar cerrado. Si alguien
/// borra un requisito por descuido, la prueba lo dice.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Antes")]
pub struct Antes {
    pub habilidad: String,
    pub abre: String,
}

/// Un requisito que no es una habilidad (un hecho, una ficha, un círculo)
/// y que la puerta o la cámara `abre` debe seguir pidiendo tal cual, sola o
/// dentro de un `Todas`. Lo mantiene el guion.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Pide")]
pub struct Pide {
    pub abre: String,
    pub cond: Cond,
}

/// ¿Pide `en` esa condición, sola o dentro de un `Todas`?
fn contiene(en: &Cond, cond: &Cond) -> bool {
    en == cond
        || match en {
            Cond::Todas(varias) => varias.iter().any(|c| contiene(c, cond)),
            _ => false,
        }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Progresion")]
pub struct Progresion {
    pub habilidades: Vec<Habilidad>,
    pub inicio: String,
    #[serde(default)]
    pub zonas_pendientes_de_mapa: Vec<String>,
    pub regiones: Vec<Region>,
    pub camaras: Vec<Camara>,
    #[serde(default)]
    pub puzles: Vec<Puzle>,
    #[serde(default)]
    pub orden_querido: Vec<Antes>,
    #[serde(default)]
    pub requisitos_queridos: Vec<Pide>,
}

pub fn leer(texto: &str) -> Result<Progresion, ron::error::SpannedError> {
    ron::from_str(texto)
}

/// Lo que una condición pide en habilidades. Lo demás (escenas, fichas,
/// círculos) no cierra rutas para siempre: lo valida el guion.
fn requisito(c: &Cond) -> Requisito {
    match c {
        Cond::Tiene(h) => Requisito::Clave(h.clone()),
        Cond::Todas(varias) => {
            let pedidas: Vec<Requisito> = varias
                .iter()
                .map(requisito)
                .filter(|r| *r != Requisito::Libre)
                .collect();
            match pedidas.len() {
                0 => Requisito::Libre,
                _ => Requisito::Todas(pedidas),
            }
        }
        Cond::Cuando(c) => requisito(c),
        _ => Requisito::Libre,
    }
}

impl Progresion {
    pub fn region(&self, id: &str) -> Option<&Region> {
        self.regiones.iter().find(|r| r.id == id)
    }

    pub fn region_de_zona(&self, zona: &str) -> Option<&Region> {
        self.regiones
            .iter()
            .find(|r| r.zonas.iter().any(|z| z == zona))
    }

    /// La cámara que hay en una zona, si hay alguna.
    pub fn camara_en(&self, zona: &str) -> Option<&Camara> {
        self.camaras.iter().find(|c| c.zona == zona)
    }

    pub fn puerta(&self, id: &str) -> Option<(&Region, &Puerta)> {
        self.regiones
            .iter()
            .find_map(|r| r.puertas.iter().find(|p| p.id == id).map(|p| (r, p)))
    }

    /// El mismo Valle como grafo de regiones y claves, para las pruebas de
    /// alcance y de bloqueos blandos.
    pub fn a_mundo(&self) -> MundoValle {
        let region_de = |zona: &str| {
            self.region_de_zona(zona)
                .map_or_else(|| format!("(sin región: {zona})"), |r| r.id.clone())
        };
        MundoValle {
            inicio: self.inicio.clone(),
            regiones: self
                .regiones
                .iter()
                .map(|r| mundo::Region {
                    id: r.id.clone(),
                    nombre: r.id.clone(),
                    vista: match r.vista {
                        Vista::Perfil => mundo::Vista::Perfil,
                        Vista::Cenital | Vista::Mixta => mundo::Vista::Cenital,
                    },
                    zonas: r.zonas.clone(),
                })
                .collect(),
            puertas: self
                .regiones
                .iter()
                .flat_map(|r| {
                    r.puertas.iter().map(|p| mundo::Puerta {
                        id: p.id.clone(),
                        de: p.de.clone(),
                        a: r.id.clone(),
                        paso: match p.umbral {
                            Umbral::Paso => mundo::Paso::Camino,
                            Umbral::Boca => mundo::Paso::BocaDeGrieta,
                        },
                        requiere: requisito(&p.abre),
                        solo_ida: p.solo_ida,
                    })
                })
                .collect(),
            claves: self
                .habilidades
                .iter()
                .map(|h| mundo::Clave {
                    id: h.id.clone(),
                    nombre: h.id.clone(),
                    tipo: match h.tipo {
                        Tipo::Instrumento => mundo::Tipo::Instrumento,
                        Tipo::Saber => mundo::Tipo::Saber,
                    },
                    region: region_de(&h.zona),
                    requiere: requisito(&h.se_gana),
                })
                .collect(),
            camaras: self
                .camaras
                .iter()
                .map(|c| mundo::Camara {
                    id: c.id.clone(),
                    nombre: c.nombre(),
                    region: region_de(&c.zona),
                    zona: Some(c.zona.clone()),
                    requiere: requisito(&c.se_gana),
                    circulo: c.circulo,
                })
                .collect(),
        }
    }

    /// Errores de datos: los del mundo (ids, referencias, alcance, bloqueos
    /// blandos) y los del orden querido.
    pub fn validar(&self) -> Vec<String> {
        let mundo = self.a_mundo();
        let mut errores = mundo.validar();
        let todas: BTreeSet<String> = self.habilidades.iter().map(|h| h.id.clone()).collect();
        for pide in &self.requisitos_queridos {
            let puerta = self
                .regiones
                .iter()
                .flat_map(|r| &r.puertas)
                .find(|p| p.id == pide.abre)
                .map(|p| &p.abre);
            let camara = self
                .camaras
                .iter()
                .find(|c| c.id == pide.abre)
                .map(|c| &c.se_gana);
            match puerta.or(camara) {
                None => errores.push(format!(
                    "los requisitos queridos nombran algo que no existe: {}",
                    pide.abre
                )),
                Some(abre) if !contiene(abre, &pide.cond) => errores.push(format!(
                    "{} ya no pide {:?}: se borró un requisito querido",
                    pide.abre, pide.cond
                )),
                Some(_) => {}
            }
        }
        for antes in &self.orden_querido {
            if !todas.contains(&antes.habilidad) {
                errores.push(format!(
                    "el orden querido nombra una habilidad que no existe: {}",
                    antes.habilidad
                ));
                continue;
            }
            // Todo lo que se consigue jugando sin esa habilidad.
            let mut sin_ella = mundo.clone();
            sin_ella.claves.retain(|c| c.id != antes.habilidad);
            let alcance = sin_ella.alcance();
            let abierto = if let Some(r) = self.region(&antes.abre) {
                Some(alcance.regiones.contains(&r.id))
            } else if let Some((_, p)) = self.puerta(&antes.abre) {
                Some(requisito(&p.abre).se_cumple(&alcance.claves))
            } else if self.camaras.iter().any(|c| c.id == antes.abre) {
                Some(alcance.camaras.contains(&antes.abre))
            } else {
                None
            };
            match abierto {
                None => errores.push(format!(
                    "el orden querido nombra algo que no existe: {}",
                    antes.abre
                )),
                Some(true) => errores.push(format!(
                    "{} se abre sin {}: falta un requisito",
                    antes.abre, antes.habilidad
                )),
                Some(false) => {}
            }
        }
        errores
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VALLE: &str = include_str!("../../../assets/progresion/valle.ron");

    #[test]
    fn la_progresion_del_guion_se_lee_y_no_tiene_errores() {
        let p = leer(VALLE).unwrap();
        assert!(p.validar().is_empty(), "{:#?}", p.validar());
        assert_eq!(p.camaras.len(), 7);
        // Hay regiones de perfil unidas al Valle por una boca, y una cámara
        // dentro de alguna: el primer objetivo jugable del replanteo.
        let de_perfil: Vec<&Region> = p
            .regiones
            .iter()
            .filter(|r| r.vista == Vista::Perfil)
            .collect();
        assert!(de_perfil.iter().all(|r| {
            r.puertas
                .iter()
                .any(|puerta| puerta.umbral == Umbral::Boca || puerta.de != r.id)
        }));
        assert!(
            p.camaras
                .iter()
                .any(|c| de_perfil.iter().any(|r| r.zonas.contains(&c.zona)))
        );
    }

    #[test]
    fn las_zonas_existen_en_el_mapa_o_estan_apuntadas_como_pendientes() {
        let p = leer(VALLE).unwrap();
        let mapa =
            crate::mapa::leer_zonas(include_str!("../../../assets/mapas/valle_c0/zonas.ron"))
                .unwrap();
        let existe = |z: &str| {
            mapa.zonas.iter().any(|zona| zona.id == z)
                || p.zonas_pendientes_de_mapa.iter().any(|zona| zona == z)
        };
        let mut vistas = std::collections::HashSet::new();
        for r in &p.regiones {
            for z in &r.zonas {
                assert!(existe(z), "{z} no está en el mapa ni pendiente");
                assert!(vistas.insert(z), "{z} está en dos regiones");
            }
        }
        for c in &p.camaras {
            assert!(p.region_de_zona(&c.zona).is_some(), "{}", c.id);
        }
        for h in &p.habilidades {
            assert!(p.region_de_zona(&h.zona).is_some(), "{}", h.id);
        }
    }

    #[test]
    fn hay_progresion_sin_habilidades_no_se_mira_desde_todas_las_camaras() {
        let m = leer(VALLE).unwrap().a_mundo();
        let nada = BTreeSet::new();
        assert!(m.camaras_abiertas(&nada).count() < m.camaras.len());
        // Jugando se consiguen todas las habilidades y todas las cámaras.
        let alcance = m.alcance();
        assert_eq!(alcance.claves.len(), m.claves.len());
        assert_eq!(alcance.camaras.len(), m.camaras.len());
    }

    #[test]
    fn un_requisito_borrado_no_pasa_el_orden_querido() {
        let mut p = leer(VALLE).unwrap();
        assert!(!p.orden_querido.is_empty());
        // Alguien borra por descuido lo que pide la cornisa del borde norte.
        let cornisa = p
            .regiones
            .iter_mut()
            .flat_map(|r| r.puertas.iter_mut())
            .find(|puerta| puerta.id == "cornisa")
            .unwrap();
        cornisa.abre = Cond::Siempre;
        let errores = p.validar();
        assert!(
            errores
                .iter()
                .any(|e| e.contains("borde_norte") && e.contains("rutas_y_cuerdas")),
            "{errores:#?}"
        );
    }

    #[test]
    fn un_requisito_de_hecho_ficha_o_circulo_borrado_no_pasa() {
        let p = leer(VALLE).unwrap();
        assert!(p.requisitos_queridos.len() >= 15);
        assert_eq!(p.validar(), Vec::<String>::new());
        // Cada requisito querido, borrado de su puerta o su cámara, salta.
        for (i, pide) in p.requisitos_queridos.iter().enumerate() {
            let mut q = leer(VALLE).unwrap();
            for puerta in q.regiones.iter_mut().flat_map(|r| r.puertas.iter_mut()) {
                if puerta.id == pide.abre {
                    puerta.abre = Cond::Siempre;
                }
            }
            for camara in &mut q.camaras {
                if camara.id == pide.abre {
                    camara.se_gana = Cond::Siempre;
                }
            }
            assert!(
                q.validar().iter().any(|e| e.contains(&pide.abre)),
                "el requisito {i} ({}) se puede borrar sin que nadie avise",
                pide.abre
            );
        }
        let mut q = leer(VALLE).unwrap();
        q.requisitos_queridos.push(Pide {
            abre: "la_luna".into(),
            cond: Cond::Circulo(1),
        });
        assert!(q.validar().iter().any(|e| e.contains("la_luna")));
    }

    #[test]
    fn el_orden_querido_avisa_de_lo_que_no_existe() {
        let mut p = leer(VALLE).unwrap();
        p.orden_querido.push(Antes {
            habilidad: "lampara".into(),
            abre: "la_luna".into(),
        });
        assert!(p.validar().iter().any(|e| e.contains("la_luna")));
    }

    #[test]
    fn las_camaras_tienen_nombre_legible() {
        let p = leer(VALLE).unwrap();
        let terraza = p.camara_en("grietas_norte").unwrap();
        assert_eq!(terraza.nombre(), "Terraza alta");
        assert_eq!(terraza.tipo, TipoDeCamara::Natural);
    }
}
