//! Por dónde seguir, dicho solo con un sitio: lo que la agenda necesita de
//! `objetivo`, que es quien sabe el siguiente paso, con su fecha y sus
//! palabras.

use crate::objetivo::Paso;
use crate::partida::Partida;

/// Lo siguiente que hay a mano.
#[derive(Debug, Clone, PartialEq)]
pub enum Pista<'a> {
    /// Hay algo que hacer en esta zona del mapa.
    Lugar(&'a str),
    /// Una ficha a lápiz espera a quien la relea: lo que el narrador anotó
    /// al pie, y la zona que pide la relectura, si pide alguna.
    Releer(&'a str, Option<&'a str>),
    /// Hay una ficha que atar en el cuaderno.
    Atar,
}

/// Lo que ya se puede hacer; lo que espera su día no es una pista.
fn ya(paso: Paso<'_>) -> Option<Pista<'_>> {
    match paso {
        Paso::Hacer { lugar, espera, .. } => (espera == 0).then_some(Pista::Lugar(lugar)),
        Paso::Releer(r) => Some(Pista::Releer(&r.pista, r.cuando.zona_pedida())),
        Paso::Atar(_) => Some(Pista::Atar),
    }
}

impl Partida {
    /// El sitio del primer paso que se puede dar ya hacia un hecho del
    /// guion. `None` si ya ocurrió o si todavía hay que esperar.
    pub fn paso_hacia(&self, hecho: &str) -> Option<&str> {
        match self.siguiente_hacia(hecho, &|_| None).and_then(ya)? {
            Pista::Lugar(lugar) => Some(lugar),
            _ => None,
        }
    }

    /// Por dónde seguir hacia lo que abre el círculo siguiente, sin contar
    /// las puertas cerradas del mapa.
    pub fn pista(&self) -> Option<Pista<'_>> {
        self.siguiente(&|_| None).and_then(ya)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::guion::Mundo;

    fn circulo_0() -> Partida {
        let texto = include_str!("../../../assets/guion/circulo_0.ron");
        Partida::nueva(crate::guion::leer(texto).unwrap(), Mundo::default(), 7)
    }

    #[test]
    fn la_pista_solo_lleva_a_donde_ya_pasa_algo() {
        let mut p = circulo_0();
        assert_eq!(p.pista(), Some(Pista::Lugar("archivo")));
        // La siembra es el sábado: el lunes no es una pista.
        assert_eq!(p.paso_hacia("terreno_sembrar"), None);
        p.avanzar((5 * 24 + 2) as f64 * 3600.0);
        assert_eq!(p.paso_hacia("terreno_sembrar"), Some("terreno"));
    }

    #[test]
    fn con_las_fichas_en_la_mano_falta_atar_y_releer() {
        let mut p = circulo_0();
        let llave = p.guion.llave.clone();
        for f in llave.fichas_valle.iter().chain(&llave.fichas_sala) {
            p.mundo.fichas.insert(f.clone());
        }
        assert_eq!(p.pista(), Some(Pista::Atar));
        for f in &llave.fichas_valle {
            p.mundo.ataduras.insert((f.clone(), "otra".into()));
        }
        assert!(matches!(p.pista(), Some(Pista::Releer(texto, _)) if !texto.is_empty()));
    }
}
