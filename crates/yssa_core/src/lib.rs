//! Lógica de «¿Y si fuéramos árboles?» sin dependencias del motor.
//!
//! Todo lo que se pueda decidir sin dibujar vive aquí, para probarlo con
//! `cargo test` sin abrir una ventana.

pub mod ademanes;
pub mod agenda;
pub mod brote;
pub mod casas;
pub mod circulo;
pub mod clima;
pub mod contemplacion;
pub mod encendido;
pub mod fauna;
pub mod guion;
pub mod inercia;
pub mod interfaz;
pub mod laboratorio;
pub mod luz;
pub mod mapa;
pub mod matriz;
pub mod mundo;
pub mod objetivo;
pub mod observacion;
pub mod oficio;
pub mod partida;
pub mod percepcion;
pub mod perfil;
pub mod pista;
pub mod progresion;
pub mod promesas;
pub mod ratos;
pub mod relieve;
pub mod reloj;
pub mod reposo;
pub mod rutina;
pub mod trapo;
pub mod vida;

pub use circulo::{Circulo, Parametros};
pub use reloj::RelojDoble;
