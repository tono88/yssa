//! Las teclas que elige el jugador.
//!
//! El juego entero pregunta por las teclas de siempre (la E mira de cerca,
//! la F hace). Aquí, antes de que nadie las lea, la tecla que se pulsó se
//! cambia por la que hace ese trabajo. Las teclas elegidas son un cambio de
//! sitio entre teclas: nunca dos hacen lo mismo ni una se queda sin nada, y
//! por eso ningún mando del juego se puede perder. Lo que se lee en pantalla
//! («E  mirar de cerca») se cambia igual, a la inversa.
//!
//! Enter, Esc y las flechas no se tocan: con ellas siempre se puede llegar
//! hasta aquí a deshacerlo.

use std::collections::HashMap;

use bevy::input::keyboard::KeyboardInput;
use bevy::prelude::*;

pub struct ControlesPlugin;

impl Plugin for ControlesPlugin {
    fn build(&self, app: &mut App) {
        let elegidas = crate::guardado::opciones()
            .teclas
            .map(|t| Controles::leer(&t))
            .unwrap_or_default();
        app.insert_resource(elegidas)
            .add_systems(
                PreUpdate,
                cambiar_las_teclas.before(bevy::input::InputSystems),
            )
            .add_systems(
                PostUpdate,
                nombrar_las_teclas.before(bevy::ui::UiSystems::Content),
            );
    }
}

/// Lo que se puede cambiar de tecla: qué hace y su tecla de siempre.
pub const MANDOS: [(&str, KeyCode); 12] = [
    ("Arriba", KeyCode::KeyW),
    ("Abajo", KeyCode::KeyS),
    ("Izquierda", KeyCode::KeyA),
    ("Derecha", KeyCode::KeyD),
    ("Mirar y hablar", KeyCode::KeyE),
    ("Hacer", KeyCode::KeyF),
    ("Saltar", KeyCode::Space),
    ("Cuaderno", KeyCode::Tab),
    ("Agenda", KeyCode::KeyC),
    ("Cámara", KeyCode::KeyQ),
    ("Decidir", KeyCode::KeyX),
    ("Pasar el rato", KeyCode::KeyT),
];

/// Las teclas que se pueden elegir y cómo se llaman en pantalla.
const TECLAS: [(KeyCode, &str); 28] = [
    (KeyCode::KeyA, "A"),
    (KeyCode::KeyB, "B"),
    (KeyCode::KeyC, "C"),
    (KeyCode::KeyD, "D"),
    (KeyCode::KeyE, "E"),
    (KeyCode::KeyF, "F"),
    (KeyCode::KeyG, "G"),
    (KeyCode::KeyH, "H"),
    (KeyCode::KeyI, "I"),
    (KeyCode::KeyJ, "J"),
    (KeyCode::KeyK, "K"),
    (KeyCode::KeyL, "L"),
    (KeyCode::KeyM, "M"),
    (KeyCode::KeyN, "N"),
    (KeyCode::KeyO, "O"),
    (KeyCode::KeyP, "P"),
    (KeyCode::KeyQ, "Q"),
    (KeyCode::KeyR, "R"),
    (KeyCode::KeyS, "S"),
    (KeyCode::KeyT, "T"),
    (KeyCode::KeyU, "U"),
    (KeyCode::KeyV, "V"),
    (KeyCode::KeyW, "W"),
    (KeyCode::KeyX, "X"),
    (KeyCode::KeyY, "Y"),
    (KeyCode::KeyZ, "Z"),
    (KeyCode::Space, "Espacio"),
    (KeyCode::Tab, "Tab"),
];

pub fn nombre_de(tecla: KeyCode) -> Option<&'static str> {
    TECLAS.iter().find(|(t, _)| *t == tecla).map(|(_, n)| *n)
}

fn tecla_llamada(nombre: &str) -> Option<KeyCode> {
    TECLAS
        .iter()
        .find(|(_, n)| n.eq_ignore_ascii_case(nombre))
        .map(|(t, _)| *t)
}

/// De la tecla que se pulsa a la que hace el trabajo. Solo se apuntan las
/// que cambian.
#[derive(Resource, Default, Clone, PartialEq, Debug)]
pub struct Controles(HashMap<KeyCode, KeyCode>);

impl Controles {
    /// El trabajo de esta tecla, dicho con la de siempre.
    pub fn hace(&self, pulsada: KeyCode) -> KeyCode {
        self.0.get(&pulsada).copied().unwrap_or(pulsada)
    }

    /// Qué tecla hay que pulsar para el trabajo de `siempre`.
    pub fn tecla_para(&self, siempre: KeyCode) -> KeyCode {
        self.0
            .iter()
            .find(|(_, hace)| **hace == siempre)
            .map(|(pulsada, _)| *pulsada)
            .unwrap_or(siempre)
    }

    /// `nueva` pasa a hacer el trabajo de `siempre`; la que lo hacía se queda
    /// con el de `nueva`. Dice si esa tecla se podía elegir.
    pub fn poner(&mut self, siempre: KeyCode, nueva: KeyCode) -> bool {
        if nombre_de(nueva).is_none() {
            return false;
        }
        let vieja = self.tecla_para(siempre);
        let otro = self.hace(nueva);
        self.0.insert(nueva, siempre);
        self.0.insert(vieja, otro);
        self.0.retain(|pulsada, hace| pulsada != hace);
        true
    }

    pub fn de_fabrica(&self) -> bool {
        self.0.is_empty()
    }

    /// Para guardarlo: `P:E,E:P`.
    pub fn escribir(&self) -> String {
        let mut pares: Vec<String> = self
            .0
            .iter()
            .filter_map(|(a, b)| Some(format!("{}:{}", nombre_de(*a)?, nombre_de(*b)?)))
            .collect();
        pares.sort();
        pares.join(",")
    }

    /// Lo guardado, si sigue siendo un cambio de sitio entero; si alguien lo
    /// tocó a mano y se pierde una tecla, las de siempre.
    fn leer(texto: &str) -> Controles {
        let mut m = HashMap::new();
        for par in texto.split(',').filter(|p| !p.is_empty()) {
            let Some((a, b)) = par
                .split_once(':')
                .and_then(|(a, b)| Some((tecla_llamada(a)?, tecla_llamada(b)?)))
            else {
                return Controles::default();
            };
            m.insert(a, b);
        }
        let hacen: std::collections::HashSet<_> = m.values().copied().collect();
        if m.len() != hacen.len() || !m.keys().all(|k| hacen.contains(k)) {
            return Controles::default();
        }
        Controles(m)
    }

    /// El mismo texto con las teclas elegidas: «E  mirar» pasa a «P  mirar».
    pub fn traducir(&self, texto: &str) -> String {
        if self.de_fabrica() {
            return texto.to_owned();
        }
        // Una pastilla: solo lleva la tecla.
        if let Some(t) = self.grupo(texto) {
            return t;
        }
        let lineas: Vec<String> = texto.split('\n').map(|l| self.linea(l)).collect();
        lineas.join("\n")
    }

    /// Un renglón de pares «tecla  acción», separados por tres espacios o
    /// más, con frases en medio.
    fn linea(&self, linea: &str) -> String {
        let mut sale = String::with_capacity(linea.len());
        let mut resto = linea;
        while !resto.is_empty() {
            let hueco = resto.len() - resto.trim_start_matches(' ').len();
            sale.push_str(&resto[..hueco]);
            resto = &resto[hueco..];
            let fin = resto.find("   ").unwrap_or(resto.len());
            let (par, sigue) = resto.split_at(fin);
            match par
                .split_once("  ")
                .and_then(|(t, accion)| Some((self.grupo(t)?, accion)))
            {
                Some((tecla, accion)) => {
                    sale.push_str(&tecla);
                    sale.push_str("  ");
                    sale.push_str(accion);
                }
                None => sale.push_str(&self.frase(par)),
            }
            resto = sigue;
        }
        sale
    }

    /// Las teclas de un rótulo («E», «W S», «WASD o flechas»), o nada si eso
    /// no son teclas.
    fn grupo(&self, tecla: &str) -> Option<String> {
        let nuevo = |t: KeyCode| nombre_de(self.tecla_para(t)).unwrap_or("?");
        let todas = [KeyCode::KeyW, KeyCode::KeyA, KeyCode::KeyS, KeyCode::KeyD].map(nuevo);
        for (grupo, cola) in [
            ("WASD o flechas", " o flechas"),
            ("WASD, flechas o arrastrar", ", flechas o arrastrar"),
            ("WASD", ""),
        ] {
            if tecla == grupo {
                let juntas = todas.iter().all(|t| t.len() == 1);
                return Some(todas.join(if juntas { "" } else { " " }) + cola);
            }
        }
        let partes: Option<Vec<&str>> = tecla
            .split(' ')
            .map(|p| {
                // Las letras van en mayúscula: «a» es una palabra.
                let es = p.len() > 1 || p.chars().all(|c| c.is_ascii_uppercase());
                tecla_llamada(p).filter(|_| es).map(nuevo)
            })
            .collect();
        partes.map(|p| p.join(" "))
    }

    /// Las teclas nombradas dentro de una frase: «(Tab)», «pulsa F».
    fn frase(&self, frase: &str) -> String {
        let mut sale = frase.to_owned();
        for (antes, despues) in [("(", ")"), ("pulsa ", ""), ("con ", "")] {
            let mut desde = 0;
            while let Some(i) = sale[desde..].find(antes) {
                let i = desde + i + antes.len();
                desde = i;
                let largo = sale[i..]
                    .find(|c: char| !c.is_ascii_alphanumeric())
                    .unwrap_or(sale.len() - i);
                let palabra = &sale[i..i + largo];
                if !sale[i + largo..].starts_with(despues) {
                    continue;
                }
                let es = palabra.starts_with(|c: char| c.is_ascii_uppercase());
                if let Some(t) = self.grupo(palabra).filter(|_| es) {
                    sale.replace_range(i..i + largo, &t);
                    desde = i + t.len();
                }
            }
        }
        sale
    }
}

/// Un texto que ya nombra las teclas elegidas.
#[derive(Component)]
pub(crate) struct TalCual;

/// Cada pulsación, cambiada por la que hace su trabajo.
pub(crate) fn cambiar_las_teclas(
    controles: Res<Controles>,
    mut teclas: MessageMutator<KeyboardInput>,
) {
    for t in teclas.read() {
        t.key_code = controles.hace(t.key_code);
    }
}

/// Los rótulos se escriben con las teclas de siempre y se leen con las
/// elegidas. De cada texto cambiado se recuerda el de verdad, para volver a
/// traducirlo si se eligen otras teclas.
pub(crate) fn nombrar_las_teclas(
    controles: Res<Controles>,
    mut textos: Query<(Entity, &mut Text), Without<TalCual>>,
    mut hechos: Local<HashMap<Entity, (String, String)>>,
) {
    if controles.de_fabrica() && hechos.is_empty() {
        return;
    }
    let otras = controles.is_changed();
    for (e, mut texto) in &mut textos {
        if !otras && !texto.is_changed() {
            continue;
        }
        let escrito = match hechos.get(&e) {
            Some((original, puesto)) if *puesto == texto.0 => {
                if !otras {
                    continue;
                }
                original.clone()
            }
            _ => texto.0.clone(),
        };
        let nuevo = controles.traducir(&escrito);
        if nuevo != texto.0 {
            texto.0.clone_from(&nuevo);
        }
        if nuevo == escrito {
            hechos.remove(&e);
        } else {
            hechos.insert(e, (escrito, nuevo));
        }
    }
    if hechos.len() > 500 {
        hechos.retain(|e, _| textos.contains(*e));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn los_sistemas_no_se_pisan() {
        let mut mundo = World::new();
        IntoSystem::into_system(cambiar_las_teclas).initialize(&mut mundo);
        IntoSystem::into_system(nombrar_las_teclas).initialize(&mut mundo);
    }

    #[test]
    fn cambiar_una_tecla_no_deja_ninguna_sin_trabajo() {
        let mut c = Controles::default();
        assert!(c.poner(KeyCode::KeyE, KeyCode::KeyP));
        assert_eq!(c.hace(KeyCode::KeyP), KeyCode::KeyE);
        assert_eq!(c.hace(KeyCode::KeyE), KeyCode::KeyP);
        // Una que ya hacía otra cosa: se cambian el sitio.
        assert!(c.poner(KeyCode::KeyF, KeyCode::KeyP));
        assert_eq!(c.hace(KeyCode::KeyP), KeyCode::KeyF);
        assert_eq!(c.hace(KeyCode::KeyF), KeyCode::KeyE);
        let hacen: std::collections::HashSet<_> = TECLAS.iter().map(|(t, _)| c.hace(*t)).collect();
        assert_eq!(hacen.len(), TECLAS.len());
        for (_, siempre) in MANDOS {
            assert_eq!(c.hace(c.tecla_para(siempre)), siempre);
        }
        // Devolverlas a su sitio es como no haber tocado nada.
        c.poner(KeyCode::KeyE, KeyCode::KeyE);
        c.poner(KeyCode::KeyF, KeyCode::KeyF);
        assert!(c.de_fabrica(), "{c:?}");
    }

    #[test]
    fn enter_esc_y_las_flechas_no_se_tocan() {
        let mut c = Controles::default();
        for t in [
            KeyCode::Enter,
            KeyCode::Escape,
            KeyCode::ArrowUp,
            KeyCode::F1,
        ] {
            assert!(!c.poner(KeyCode::KeyE, t));
        }
        assert!(c.de_fabrica());
    }

    #[test]
    fn las_teclas_elegidas_se_guardan_y_lo_roto_no_se_usa() {
        let mut c = Controles::default();
        c.poner(KeyCode::Space, KeyCode::KeyJ);
        c.poner(KeyCode::KeyW, KeyCode::KeyI);
        assert_eq!(Controles::leer(&c.escribir()), c);
        for roto in ["E", "E:F", "P:E,E:E", "Enter:E,E:Enter", "ñ:E"] {
            assert!(Controles::leer(roto).de_fabrica(), "{roto}");
        }
    }

    #[test]
    fn los_rotulos_dicen_la_tecla_elegida() {
        let mut c = Controles::default();
        let t = "W S  elegir     E  mirar de cerca     Enter  seguir";
        assert_eq!(c.traducir(t), t);
        c.poner(KeyCode::KeyE, KeyCode::KeyP);
        c.poner(KeyCode::KeyW, KeyCode::KeyI);
        assert_eq!(
            c.traducir(t),
            "I S  elegir     P  mirar de cerca     Enter  seguir"
        );
        assert_eq!(
            c.traducir("WASD o flechas  caminar"),
            "IASD o flechas  caminar"
        );
        assert_eq!(c.traducir("E"), "P");
        assert_eq!(
            c.traducir("Junta fichas (E).\nEsto no vuelve.   E  hacerlo"),
            "Junta fichas (P).\nEsto no vuelve.   P  hacerlo"
        );
        assert_eq!(
            c.traducir("Por la cubierta: pulsa E"),
            "Por la cubierta: pulsa P"
        );
        // Una frase no son teclas.
        for f in ["E Ari dijo que no.", "con Emil", "a", "Entra (Edda)."] {
            assert_eq!(c.traducir(f), f);
        }
    }

    #[test]
    fn el_texto_se_traduce_una_vez_y_se_deshace() {
        let mut app = App::new();
        app.init_resource::<Controles>()
            .add_systems(Update, nombrar_las_teclas);
        let e = app.world_mut().spawn(Text::new("E  mirar")).id();
        let lee = |app: &App| app.world().get::<Text>(e).unwrap().0.clone();
        app.update();
        // La E y la F se cambian el sitio: traducir dos veces lo desharía.
        app.world_mut()
            .resource_mut::<Controles>()
            .poner(KeyCode::KeyE, KeyCode::KeyF);
        for _ in 0..3 {
            app.update();
            assert_eq!(lee(&app), "F  mirar");
        }
        app.insert_resource(Controles::default());
        app.update();
        assert_eq!(lee(&app), "E  mirar");
    }
}
