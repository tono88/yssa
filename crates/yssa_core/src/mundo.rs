//! El Valle como mundo por regiones (replanteo del 8 de diciembre).
//!
//! El Valle se recorre como un metroidvania sin combate: regiones unidas
//! por puertas que se abren con lo que el narrador lleva o sabe. A todo eso
//! (instrumentos del taller, saberes que alguien le enseña, fichas que
//! deduce) se le llama aquí **clave**. Algunas regiones se ven desde arriba
//! y otras, las grietas y galerías, de perfil. Al círculo de los árboles
//! solo se pasa desde una **cámara**.
//!
//! Los datos van en `assets/mundo/valle.ron` y los define el guion. Este
//! módulo los lee, los valida y responde a dos preguntas que no pueden
//! fallar nunca: ¿se llega a todo? (`alcance`) y ¿hay algún sitio del que
//! ya no se pueda salir con lo necesario? (`bloqueos_blandos`).

use std::collections::{BTreeSet, HashSet, VecDeque};

use serde::Deserialize;

/// Cómo se ve y se recorre una región.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Default)]
pub enum Vista {
    /// Desde arriba: el Valle abierto.
    #[default]
    Cenital,
    /// De perfil, con plataformas: grietas y galerías.
    Perfil,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Region {
    pub id: String,
    pub nombre: String,
    #[serde(default)]
    pub vista: Vista,
    /// Zonas del mapa pintado que caen en esta región (ids de `zonas.ron`).
    #[serde(default)]
    pub zonas: Vec<String>,
}

/// Qué hace falta para pasar una puerta, coger una clave o usar una cámara.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Default)]
pub enum Requisito {
    #[default]
    Libre,
    Clave(String),
    Todas(Vec<Requisito>),
    Alguna(Vec<Requisito>),
}

impl Requisito {
    pub fn se_cumple(&self, claves: &BTreeSet<String>) -> bool {
        match self {
            Requisito::Libre => true,
            Requisito::Clave(c) => claves.contains(c),
            Requisito::Todas(r) => r.iter().all(|r| r.se_cumple(claves)),
            Requisito::Alguna(r) => r.iter().any(|r| r.se_cumple(claves)),
        }
    }

    fn claves_nombradas<'a>(&'a self, en: &mut Vec<&'a str>) {
        match self {
            Requisito::Libre => {}
            Requisito::Clave(c) => en.push(c),
            Requisito::Todas(r) | Requisito::Alguna(r) => {
                r.iter().for_each(|r| r.claves_nombradas(en));
            }
        }
    }
}

/// Cómo se pasa de una región a otra: decide la transición entre vistas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Default)]
pub enum Paso {
    #[default]
    Camino,
    BocaDeGrieta,
    Escalera,
    Pozo,
    Cuerda,
    Pasarela,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Puerta {
    pub id: String,
    pub de: String,
    pub a: String,
    #[serde(default)]
    pub paso: Paso,
    #[serde(default)]
    pub requiere: Requisito,
    /// Las puertas se pasan en los dos sentidos salvo que se diga que no
    /// (un pozo por el que solo se baja).
    #[serde(default)]
    pub solo_ida: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Tipo {
    /// Algo que se lleva: la lupa, la cinta, la cuerda.
    Instrumento,
    /// Algo que alguien enseña: cómo leer una veta, cómo trepar.
    Saber,
    /// Una ficha deducida en el cuaderno.
    Ficha,
}

/// Algo que abre rutas y dónde se consigue.
#[derive(Debug, Clone, Deserialize)]
pub struct Clave {
    pub id: String,
    pub nombre: String,
    pub tipo: Tipo,
    pub region: String,
    #[serde(default)]
    pub requiere: Requisito,
}

/// Un punto de paso al círculo de los árboles: solo desde aquí se mira.
#[derive(Debug, Clone, Deserialize)]
pub struct Camara {
    pub id: String,
    pub nombre: String,
    pub region: String,
    /// Zona del mapa pintado donde está (id de `zonas.ron`), si la región
    /// tiene varias.
    #[serde(default)]
    pub zona: Option<String>,
    #[serde(default)]
    pub requiere: Requisito,
    /// Hasta qué círculo deja mirar.
    pub circulo: u8,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MundoValle {
    pub inicio: String,
    pub regiones: Vec<Region>,
    pub puertas: Vec<Puerta>,
    #[serde(default)]
    pub claves: Vec<Clave>,
    #[serde(default)]
    pub camaras: Vec<Camara>,
}

pub fn leer(texto: &str) -> Result<MundoValle, ron::error::SpannedError> {
    ron::from_str(texto)
}

/// Lo que se consigue jugando desde un punto de partida.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Alcance {
    pub regiones: BTreeSet<String>,
    pub claves: BTreeSet<String>,
    pub camaras: BTreeSet<String>,
}

impl MundoValle {
    pub fn region(&self, id: &str) -> Option<&Region> {
        self.regiones.iter().find(|r| r.id == id)
    }

    /// La región a la que pertenece una zona del mapa pintado.
    pub fn region_de_zona(&self, zona: &str) -> Option<&Region> {
        self.regiones
            .iter()
            .find(|r| r.zonas.iter().any(|z| z == zona))
    }

    /// ¿Se puede pasar de una región a otra vecina con estas claves?
    pub fn se_pasa(&self, de: &str, a: &str, claves: &BTreeSet<String>) -> bool {
        self.salidas(de, claves).any(|destino| destino == a)
    }

    fn salidas<'a>(
        &'a self,
        de: &'a str,
        claves: &'a BTreeSet<String>,
    ) -> impl Iterator<Item = &'a str> {
        self.puertas.iter().filter_map(move |p| {
            if !p.requiere.se_cumple(claves) {
                None
            } else if p.de == de {
                Some(p.a.as_str())
            } else if p.a == de && !p.solo_ida {
                Some(p.de.as_str())
            } else {
                None
            }
        })
    }

    /// Las cámaras que se pueden usar con estas claves.
    pub fn camaras_abiertas<'a>(
        &'a self,
        claves: &'a BTreeSet<String>,
    ) -> impl Iterator<Item = &'a Camara> {
        self.camaras
            .iter()
            .filter(move |c| c.requiere.se_cumple(claves))
    }

    /// Todo lo que se alcanza desde `desde` llevando `claves`, cogiendo por
    /// el camino cuanto se pueda. Coger nunca perjudica: las claves solo
    /// abren.
    pub fn alcance_desde(&self, desde: &str, claves: &BTreeSet<String>) -> Alcance {
        let mut a = Alcance {
            claves: claves.clone(),
            ..Default::default()
        };
        loop {
            // Regiones a las que se llega con lo que se lleva ahora.
            let mut regiones = BTreeSet::from([desde.to_owned()]);
            let mut cola = VecDeque::from([desde.to_owned()]);
            while let Some(r) = cola.pop_front() {
                for destino in self.salidas(&r, &a.claves) {
                    if regiones.insert(destino.to_owned()) {
                        cola.push_back(destino.to_owned());
                    }
                }
            }
            let antes = a.claves.len();
            for c in &self.claves {
                if regiones.contains(&c.region) && c.requiere.se_cumple(&a.claves) {
                    a.claves.insert(c.id.clone());
                }
            }
            a.regiones = regiones;
            if a.claves.len() == antes {
                break;
            }
        }
        a.camaras = self
            .camaras
            .iter()
            .filter(|c| a.regiones.contains(&c.region) && c.requiere.se_cumple(&a.claves))
            .map(|c| c.id.clone())
            .collect();
        a
    }

    /// Todo lo que se alcanza jugando desde el principio.
    pub fn alcance(&self) -> Alcance {
        self.alcance_desde(&self.inicio, &BTreeSet::new())
    }

    /// Errores de datos: ids repetidos, referencias a lo que no existe y
    /// cosas a las que no se llega nunca.
    pub fn validar(&self) -> Vec<String> {
        let mut errores = Vec::new();
        let mut vistos = HashSet::new();
        let ids = self
            .regiones
            .iter()
            .map(|r| ("región", &r.id))
            .chain(self.puertas.iter().map(|p| ("puerta", &p.id)))
            .chain(self.claves.iter().map(|c| ("clave", &c.id)))
            .chain(self.camaras.iter().map(|c| ("cámara", &c.id)));
        for (que, id) in ids {
            if !vistos.insert((que, id.as_str())) {
                errores.push(format!("{que} repetida: {id}"));
            }
        }
        let hay_region = |id: &str| self.region(id).is_some();
        if !hay_region(&self.inicio) {
            errores.push(format!("el inicio no es una región: {}", self.inicio));
        }
        for p in &self.puertas {
            for r in [&p.de, &p.a] {
                if !hay_region(r) {
                    errores.push(format!(
                        "la puerta {} une una región que no existe: {r}",
                        p.id
                    ));
                }
            }
        }
        let lugares = self
            .claves
            .iter()
            .map(|c| (&c.id, &c.region))
            .chain(self.camaras.iter().map(|c| (&c.id, &c.region)));
        for (id, region) in lugares {
            if !hay_region(region) {
                errores.push(format!("{id} está en una región que no existe: {region}"));
            }
        }
        let requisitos = self
            .puertas
            .iter()
            .map(|p| (&p.id, &p.requiere))
            .chain(self.claves.iter().map(|c| (&c.id, &c.requiere)))
            .chain(self.camaras.iter().map(|c| (&c.id, &c.requiere)));
        for (id, requisito) in requisitos {
            let mut nombradas = Vec::new();
            requisito.claves_nombradas(&mut nombradas);
            for clave in nombradas {
                if !self.claves.iter().any(|c| c.id == clave) {
                    errores.push(format!("{id} pide una clave que no existe: {clave}"));
                }
            }
        }
        if !errores.is_empty() {
            return errores;
        }
        let a = self.alcance();
        for r in &self.regiones {
            if !a.regiones.contains(&r.id) {
                errores.push(format!("no se llega nunca a la región {}", r.id));
            }
        }
        for c in &self.claves {
            if !a.claves.contains(&c.id) {
                errores.push(format!("no se consigue nunca la clave {}", c.id));
            }
        }
        for c in &self.camaras {
            if !a.camaras.contains(&c.id) {
                errores.push(format!("no se llega nunca a la cámara {}", c.id));
            }
        }
        errores.extend(self.bloqueos_blandos());
        errores
    }

    /// Bloqueos blandos: situaciones a las que se llega jugando (una región
    /// y unas claves cogidas en cualquier orden) desde las que ya no se
    /// alcanza todo. Solo pueden nacer de un paso de solo ida.
    pub fn bloqueos_blandos(&self) -> Vec<String> {
        let todo = self.alcance();
        let mut errores = Vec::new();
        let salida = (self.inicio.clone(), BTreeSet::new());
        let mut vistos: HashSet<(String, BTreeSet<String>)> = HashSet::from([salida.clone()]);
        let mut cola = VecDeque::from([salida]);
        // Tope de seguridad: con datos sanos los estados son pocos.
        while let Some((region, claves)) = cola.pop_front() {
            if vistos.len() > 200_000 {
                errores.push("demasiados estados para comprobar los bloqueos".into());
                break;
            }
            if self.alcance_desde(&region, &claves) != todo {
                let llevando: Vec<&str> = claves.iter().map(String::as_str).collect();
                errores.push(format!(
                    "bloqueo blando en {region} llevando [{}]",
                    llevando.join(", ")
                ));
                continue;
            }
            // Solo importan los pasos de solo ida y lo que se coge antes de
            // darlos: moverse por puertas de ida y vuelta no cierra nada.
            let mut siguientes = Vec::new();
            for destino in self.salidas(&region, &claves) {
                siguientes.push((destino.to_owned(), claves.clone()));
            }
            for c in &self.claves {
                if c.region == region && !claves.contains(&c.id) && c.requiere.se_cumple(&claves) {
                    let mut con = claves.clone();
                    con.insert(c.id.clone());
                    siguientes.push((region.clone(), con));
                }
            }
            for estado in siguientes {
                if vistos.insert(estado.clone()) {
                    cola.push_back(estado);
                }
            }
        }
        errores
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VALLE: &str = include_str!("../../../assets/mundo/valle.ron");

    fn claves(ids: &[&str]) -> BTreeSet<String> {
        ids.iter().map(|s| (*s).to_owned()).collect()
    }

    fn pequeno() -> MundoValle {
        leer(
            r#"(
            inicio: "casa",
            regiones: [
                (id: "casa", nombre: "Casa"),
                (id: "grieta", nombre: "Grieta", vista: Perfil),
                (id: "fondo", nombre: "Fondo", vista: Perfil),
            ],
            puertas: [
                (id: "boca", de: "casa", a: "grieta", paso: BocaDeGrieta),
                (id: "pozo", de: "grieta", a: "fondo", paso: Pozo, solo_ida: true),
                (id: "cuerda", de: "fondo", a: "casa", paso: Cuerda, requiere: Clave("cuerda")),
            ],
            claves: [
                (id: "cuerda", nombre: "Cuerda", tipo: Instrumento, region: "grieta"),
            ],
            camaras: [
                (id: "ojo", nombre: "El ojo", region: "fondo", circulo: 1),
            ],
        )"#,
        )
        .unwrap()
    }

    #[test]
    fn los_requisitos_se_combinan() {
        let r = Requisito::Todas(vec![
            Requisito::Clave("lupa".into()),
            Requisito::Alguna(vec![
                Requisito::Clave("cinta".into()),
                Requisito::Clave("trapo".into()),
            ]),
        ]);
        assert!(!r.se_cumple(&claves(&["lupa"])));
        assert!(r.se_cumple(&claves(&["lupa", "trapo"])));
        assert!(Requisito::Libre.se_cumple(&claves(&[])));
    }

    #[test]
    fn un_pozo_sin_cuerda_es_un_bloqueo_blando() {
        // Se puede bajar al fondo sin haber cogido la cuerda: de ahí no se sale.
        let m = pequeno();
        assert_eq!(m.alcance().regiones.len(), 3);
        let bloqueos = m.bloqueos_blandos();
        assert_eq!(bloqueos, vec!["bloqueo blando en fondo llevando []"]);
        // Si el pozo pide la cuerda, ya no hay manera de quedarse abajo.
        let mut sano = m.clone();
        sano.puertas[1].requiere = Requisito::Clave("cuerda".into());
        assert!(sano.validar().is_empty(), "{:?}", sano.validar());
    }

    #[test]
    fn las_puertas_de_solo_ida_no_se_desandan() {
        let m = pequeno();
        let nada = claves(&[]);
        assert!(m.se_pasa("grieta", "fondo", &nada));
        assert!(!m.se_pasa("fondo", "grieta", &nada));
        assert!(m.se_pasa("grieta", "casa", &nada));
        assert!(m.se_pasa("fondo", "casa", &claves(&["cuerda"])));
    }

    #[test]
    fn la_validacion_nombra_lo_que_falta() {
        let mut m = pequeno();
        m.puertas[1].requiere = Requisito::Clave("escalera".into());
        m.camaras[0].region = "cielo".into();
        let errores = m.validar();
        assert!(
            errores.iter().any(|e| e.contains("escalera")),
            "{errores:?}"
        );
        assert!(errores.iter().any(|e| e.contains("cielo")), "{errores:?}");
    }

    #[test]
    fn lo_inalcanzable_es_un_error() {
        let mut m = pequeno();
        m.puertas.remove(0);
        let errores = m.validar();
        assert!(
            errores.iter().any(|e| e.contains("región grieta")),
            "{errores:?}"
        );
        assert!(
            errores.iter().any(|e| e.contains("cámara ojo")),
            "{errores:?}"
        );
    }

    #[test]
    fn el_valle_se_recorre_entero_y_sin_bloqueos() {
        let m = leer(VALLE).unwrap();
        assert!(m.validar().is_empty(), "{:#?}", m.validar());
        // Hay al menos una región de perfil unida al mapa cenital, y una
        // cámara dentro: el primer objetivo jugable del replanteo.
        let perfil: Vec<&Region> = m
            .regiones
            .iter()
            .filter(|r| r.vista == Vista::Perfil)
            .collect();
        assert!(!perfil.is_empty());
        assert!(
            m.camaras
                .iter()
                .any(|c| perfil.iter().any(|r| r.id == c.region))
        );
        // Sin claves no se mira desde todas las cámaras: hay progresión.
        assert!(m.camaras_abiertas(&claves(&[])).count() < m.camaras.len());
    }

    #[test]
    fn las_zonas_del_mapa_pintado_existen_y_tienen_una_sola_region() {
        let m = leer(VALLE).unwrap();
        let mapa =
            crate::mapa::leer_zonas(include_str!("../../../assets/mapas/valle_c0/zonas.ron"))
                .unwrap();
        let mut vistas = HashSet::new();
        for r in &m.regiones {
            for z in &r.zonas {
                assert!(mapa.zonas.iter().any(|zona| &zona.id == z), "{z}");
                assert!(vistas.insert(z), "{z} está en dos regiones");
            }
        }
        for c in &m.camaras {
            if let Some(z) = &c.zona {
                assert_eq!(
                    m.region_de_zona(z).map(|r| &r.id),
                    Some(&c.region),
                    "{}",
                    c.id
                );
            }
        }
    }
}
