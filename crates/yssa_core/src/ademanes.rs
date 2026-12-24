//! Los ademanes del narrador: qué gesto le va a cada sitio, a cada tiempo y
//! a cada cosa que toca (`assets/progresion/gestos.ron`). Aquí solo se elige;
//! quien los dibuja y los intercala es el juego.

use serde::Deserialize;

use crate::clima::Tiempo;

/// Lo que se hace en unas zonas.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Sitio {
    pub zonas: Vec<String>,
    pub al_llegar: String,
    pub quieto: Vec<String>,
}

/// Un tablero al que hay que acercarse antes de usarlo.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Puesto {
    pub id: String,
    pub hoja: usize,
    /// Dónde se pone, en px de su hoja.
    pub pisa: (f32, f32),
    /// Lo que queda enfrente.
    pub mira: (f32, f32),
    pub gesto: String,
    /// Lo que se mira y pide acercarse a él, si lo nombra el texto.
    #[serde(default)]
    pub palabras: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Ademanes {
    pub sitios: Vec<Sitio>,
    pub donde_sea: Vec<String>,
    pub gotea: Vec<String>,
    pub aire: Vec<String>,
    pub bruma: Vec<String>,
    pub seco: Vec<String>,
    pub de_noche: Vec<String>,
    pub cosas: Vec<(Vec<String>, String)>,
    pub costumbres: Vec<(String, String)>,
    pub palabras: Vec<(Vec<String>, String)>,
    pub puestos: Vec<Puesto>,
}

/// Lo que hay alrededor de quien está quieto.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Alrededor<'a> {
    pub zona: Option<&'a str>,
    /// El tiempo que hace, si le da a él (bajo techo, no).
    pub tiempo: Option<Tiempo>,
    pub de_noche: bool,
}

/// El gesto de lo que no dice otra cosa: la mano encima.
pub const TOCAR: &str = "tocar";

impl Ademanes {
    pub fn leer(texto: &str) -> Result<Self, String> {
        ron::from_str(texto).map_err(|e| e.to_string())
    }

    fn sitio(&self, zona: &str) -> Option<&Sitio> {
        self.sitios
            .iter()
            .find(|s| s.zonas.iter().any(|z| z == zona))
    }

    /// Lo que hace al pararse por primera vez en un sitio.
    pub fn al_llegar(&self, zona: &str) -> Option<&str> {
        self.sitio(zona).map(|s| s.al_llegar.as_str())
    }

    /// Lo que puede hacer ahora mismo quien está quieto: lo de su sitio y,
    /// al aire libre, lo que pidan el tiempo y la noche.
    pub fn quieto(&self, a: Alrededor) -> Vec<&str> {
        let del_sitio = a
            .zona
            .and_then(|z| self.sitio(z))
            .map_or(&self.donde_sea, |s| &s.quieto);
        let del_tiempo: &[String] = match a.tiempo {
            Some(Tiempo::Gotea | Tiempo::Alta) => &self.gotea,
            Some(Tiempo::Aire) => &self.aire,
            Some(Tiempo::Bruma) => &self.bruma,
            Some(Tiempo::Seco) => &self.seco,
            Some(Tiempo::Templado) | None => &[],
        };
        let de_noche: &[String] = if a.de_noche && a.tiempo.is_some() {
            &self.de_noche
        } else {
            &[]
        };
        let mut salen: Vec<&str> = Vec::new();
        for g in del_sitio.iter().chain(del_tiempo).chain(de_noche) {
            if !salen.contains(&g.as_str()) {
                salen.push(g);
            }
        }
        salen
    }

    /// Uno de los que puede hacer, con un número al azar, que no sea el que
    /// acaba de hacer.
    pub fn elegir<'a>(&'a self, a: Alrededor, azar: u32, el_ultimo: &str) -> Option<&'a str> {
        let mut salen = self.quieto(a);
        if salen.len() > 1 {
            salen.retain(|g| *g != el_ultimo);
        }
        let n = salen.len().max(1);
        salen.get(azar as usize % n).copied()
    }

    /// Ante una cosa de una casa.
    pub fn ante(&self, cosa: &str) -> &str {
        self.cosas
            .iter()
            .find(|(ids, _)| ids.iter().any(|c| c == cosa))
            .map_or(TOCAR, |(_, g)| g)
    }

    pub fn de_costumbre(&self, costumbre: &str) -> &str {
        self.costumbres
            .iter()
            .find(|(c, _)| c == costumbre)
            .map_or(TOCAR, |(_, g)| g)
    }

    /// Lo que pide algo que se mira, por cómo lo cuenta el guion.
    pub fn de_lo_que_dice(&self, texto: &str) -> &str {
        let texto = texto.to_lowercase();
        self.palabras
            .iter()
            .find(|(ps, _)| ps.iter().any(|p| texto.contains(p.as_str())))
            .map_or(TOCAR, |(_, g)| g)
    }

    pub fn puesto(&self, id: &str) -> Option<&Puesto> {
        self.puestos.iter().find(|p| p.id == id)
    }

    /// El puesto de esta hoja del que habla algo que se mira, si habla de uno.
    pub fn puesto_de_lo_que_dice(&self, hoja: usize, texto: &str) -> Option<&Puesto> {
        let texto = texto.to_lowercase();
        self.puestos
            .iter()
            .filter(|p| p.hoja == hoja)
            .find(|p| p.palabras.iter().any(|w| texto.contains(w.as_str())))
    }

    /// Todos los gestos que nombra, para comprobar que existen.
    pub fn nombrados(&self) -> impl Iterator<Item = &str> {
        self.sitios
            .iter()
            .flat_map(|s| s.quieto.iter().chain([&s.al_llegar]))
            .chain(&self.donde_sea)
            .chain(&self.gotea)
            .chain(&self.aire)
            .chain(&self.bruma)
            .chain(&self.seco)
            .chain(&self.de_noche)
            .chain(self.cosas.iter().map(|(_, g)| g))
            .chain(self.costumbres.iter().map(|(_, g)| g))
            .chain(self.palabras.iter().map(|(_, g)| g))
            .chain(self.puestos.iter().map(|p| &p.gesto))
            .map(String::as_str)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn del_juego() -> Ademanes {
        Ademanes::leer(include_str!("../../../assets/progresion/gestos.ron")).unwrap()
    }

    #[test]
    fn cada_sitio_tiene_lo_suyo_y_nunca_se_repite_seguido() {
        let a = del_juego();
        let aqui = Alrededor {
            zona: Some("mirador"),
            tiempo: None,
            de_noche: false,
        };
        assert_eq!(a.al_llegar("mirador"), Some("mirar_arriba"));
        let mut ultimo = String::new();
        for azar in 0..40 {
            let g = a.elegir(aqui, azar * 7 + 3, &ultimo).unwrap();
            assert_ne!(g, ultimo);
            ultimo = g.to_owned();
        }
        // Una zona sin nada escrito también tiene gestos.
        assert_eq!(a.al_llegar("ninguna_parte"), None);
        assert!(
            a.quieto(Alrededor {
                zona: Some("ninguna_parte"),
                ..aqui
            })
            .len()
                >= 3
        );
    }

    #[test]
    fn el_tiempo_solo_se_nota_al_raso() {
        let a = del_juego();
        let dentro = Alrededor {
            zona: Some("taller"),
            tiempo: None,
            de_noche: true,
        };
        assert!(!a.quieto(dentro).contains(&"abrigarse"));
        let fuera = Alrededor {
            zona: Some("plaza_mayor"),
            tiempo: Some(Tiempo::Gotea),
            de_noche: false,
        };
        assert!(a.quieto(fuera).contains(&"abrigarse"));
    }

    #[test]
    fn lo_que_se_mira_pide_su_gesto() {
        let a = del_juego();
        for (dice, gesto) in [
            (
                "Dibujar las bandas del gran árbol en dos estaciones y compararlas.",
                "anotar",
            ),
            (
                "El portón rechina. Repararlo toma cuarenta minutos.",
                "abrir_puerta",
            ),
            (
                "La consola parpadea. Revisar el canal con Emil.",
                "accionar",
            ),
            (
                "Una silla libre junto a la señora de la taza. Sentarse deja pasar la mañana.",
                "acomodarse",
            ),
            ("Una cúpula rosa con cuatro agujeros.", "tocar"),
        ] {
            assert_eq!(a.de_lo_que_dice(dice), gesto, "{dice}");
        }
        assert_eq!(a.ante("fogon"), "abrigarse");
        assert_eq!(a.ante("cosa_nueva"), TOCAR);
        assert_eq!(a.de_costumbre("luz"), "anotar");
    }

    #[test]
    fn hay_muchos_y_los_puestos_estan() {
        let a = del_juego();
        let distintos: std::collections::BTreeSet<&str> = a.nombrados().collect();
        assert!(distintos.len() >= 15, "{distintos:?}");
        for id in [
            "banco_de_medir",
            "matriz_de_luces",
            "control_de_retorno",
            "consola",
        ] {
            assert!(a.puesto(id).is_some(), "{id}");
        }
    }
}
