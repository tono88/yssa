//! La demo: la historia de principio a fin, en su orden.
//!
//! Se compila con `--features demo` (la de Nintendo Switch la lleva
//! siempre). Se empieza por el principio o por donde se dejó, y no hay
//! forma de saltar a otro capítulo: ni parámetros de arranque, ni modo de
//! pruebas, ni tramos sueltos. Cada círculo se abre jugando el anterior.

/// ¿Es la demo?
pub(crate) const fn es() -> bool {
    cfg!(any(feature = "demo", target_os = "horizon"))
}

/// Los parámetros de arranque que no mueven de sitio en la historia; los
/// demás no existen en la demo.
const INOFENSIVOS: [&str; 2] = ["guardar", "reposo"];

/// ¿Se atiende este parámetro de arranque?
pub(crate) fn se_atiende(parametro: &str, en_la_demo: bool) -> bool {
    !en_la_demo || INOFENSIVOS.contains(&parametro)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn en_la_demo_no_se_salta_de_capitulo() {
        for p in [
            "circulo",
            "inicio",
            "dia",
            "hora",
            "hechos",
            "fichas",
            "llevo",
            "perfil",
            "tramo",
            "gente",
            "depurar",
            "mirado",
            "cel",
            "encuentro",
            "inercia",
        ] {
            assert!(!se_atiende(p, true), "{p}");
            assert!(se_atiende(p, false), "{p}");
        }
        assert!(se_atiende("guardar", true));
    }
}
