//! Teclas de acción leídas por evento.
//!
//! Con pocos cuadros por segundo, una pulsación corta puede empezar y acabar
//! entre dos cuadros. Aquí se apunta cada pulsación según llega, para que
//! ninguna se pierda: abrir el cuaderno, mirar, atar, pasar una línea.

use bevy::input::ButtonState;
use bevy::input::keyboard::KeyboardInput;
use bevy::prelude::*;

pub struct TeclasPlugin;

impl Plugin for TeclasPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Pulsadas>()
            .add_systems(PreUpdate, leer.after(bevy::input::InputSystems));
    }
}

/// Las teclas que se pulsaron desde el cuadro anterior, en orden.
#[derive(Resource, Default)]
pub struct Pulsadas(Vec<KeyCode>);

impl Pulsadas {
    pub fn una(&self, tecla: KeyCode) -> bool {
        self.0.contains(&tecla)
    }

    pub fn alguna(&self, teclas: &[KeyCode]) -> bool {
        teclas.iter().any(|t| self.una(*t))
    }

    /// Todas, en el orden en que llegaron.
    pub fn todas(&self) -> Vec<KeyCode> {
        self.0.clone()
    }

    /// Se la queda quien la va a entregar después; dice si estaba.
    pub(crate) fn quitar(&mut self, tecla: KeyCode) -> bool {
        let estaba = self.una(tecla);
        self.0.retain(|t| *t != tecla);
        estaba
    }

    /// Entrega una pulsación que se había quedado alguien.
    pub(crate) fn reponer(&mut self, tecla: KeyCode) {
        if !self.una(tecla) {
            self.0.push(tecla);
        }
    }

    /// Como si se acabara de pulsar esa, y solo esa.
    #[cfg(test)]
    pub(crate) fn pulsar(&mut self, tecla: KeyCode) {
        self.0 = vec![tecla];
    }

    /// La pausa se las queda: ninguna llega al mundo.
    pub fn vaciar(&mut self) {
        self.0.clear();
    }

    /// Apunta una pulsación; las repeticiones por mantener la tecla no cuentan.
    fn apuntar(&mut self, tecla: KeyCode, estado: ButtonState, repetida: bool) {
        if estado == ButtonState::Pressed && !repetida {
            self.0.push(tecla);
        }
    }
}

pub fn leer(mut eventos: MessageReader<KeyboardInput>, mut pulsadas: ResMut<Pulsadas>) {
    pulsadas.0.clear();
    for e in eventos.read() {
        pulsadas.apuntar(e.key_code, e.state, e.repeat);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn una_pulsacion_corta_no_se_pierde() {
        let mut p = Pulsadas::default();
        // Pulsar y soltar dentro del mismo cuadro: cuenta igual.
        p.apuntar(KeyCode::Tab, ButtonState::Pressed, false);
        p.apuntar(KeyCode::Tab, ButtonState::Released, false);
        // Mantener una tecla no la pulsa otra vez.
        p.apuntar(KeyCode::KeyE, ButtonState::Pressed, true);
        assert!(p.una(KeyCode::Tab));
        assert!(!p.una(KeyCode::KeyE));
        assert!(p.alguna(&[KeyCode::KeyQ, KeyCode::Tab]));
        assert!(!p.alguna(&[KeyCode::KeyQ, KeyCode::Escape]));
    }
}
