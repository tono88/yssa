//! Lógica de «¿Y si fuéramos árboles?» sin dependencias del motor.
//!
//! Todo lo que se pueda decidir sin dibujar vive aquí, para probarlo con
//! `cargo test` sin abrir una ventana.

pub mod circulo;
pub mod guion;
pub mod interfaz;
pub mod luz;
pub mod mapa;
pub mod mundo;
pub mod partida;
pub mod percepcion;
pub mod perfil;
pub mod progresion;
pub mod relieve;
pub mod reloj;
pub mod reposo;
pub mod rutina;
pub mod trapo;
pub mod vida;

pub use circulo::{Circulo, Parametros};
pub use reloj::RelojDoble;
