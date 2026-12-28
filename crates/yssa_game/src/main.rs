#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! «¿Y si fuéramos árboles?»: prototipo de la cámara por círculos (0 a 2).
//!
//! Teclas:
//! - `0`, `1`, `2`: ir a ese círculo (la cámara se levanta poco a poco).
//! - `3`: vista previa del círculo 3, para ver los rostros.
//! - `←` / `→`: ajuste fino entre círculos.
//! - `Espacio`: pausar el reloj.

mod ademanes;
mod agenda;
mod andar;
mod atajos;
mod auditorio;
mod banco;
mod banderas;
mod boveda;
mod brillo;
mod brote;
mod buscar;
mod camara;
mod capsula;
#[cfg(not(any(target_arch = "wasm32", target_os = "horizon")))]
mod capturas;
mod cel;
mod cinematicas;
mod cinta;
mod circulos;
mod clima;
mod consola;
mod contemplar;
mod controles;
mod demo;
mod desvios;
mod encendido;
mod esperar;
mod fauna;
mod galerias;
mod gente_de_despues;
mod gestos;
mod grieta;
mod guardado;
mod hojas;
mod hud;
mod inercia;
mod interfaz;
mod interiores;
mod mancha;
mod mando;
mod matriz;
mod menu;
mod objetivo;
mod oficio;
mod persona;
mod planos;
mod portada;
mod promesas;
mod puertas;
mod regreso;
mod relieve;
mod reloj;
mod reposo;
mod rostros;
mod sonido;
mod teclas;
mod tercera;
mod terraza;
mod valle;
mod vecindario;
mod vegetacion;
mod viajero;
mod vida;

use bevy::prelude::*;

/// Color del papel: el fondo de la acuarela.
pub const PAPEL: Color = Color::srgb(0.93, 0.88, 0.78);

fn main() {
    #[cfg(target_os = "horizon")]
    consola::arrancar(jugar);
    #[cfg(not(target_os = "horizon"))]
    jugar();
}

fn jugar() {
    let mut app = App::new();
    app.insert_resource(ClearColor(PAPEL))
        .add_plugins(
            consola::ajustar(DefaultPlugins.build())
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "¿Y si fuéramos árboles?".into(),
                        resolution: consola::ventana(),
                        // En la web, el juego ocupa el lienzo de la página.
                        canvas: Some("#yssa".into()),
                        fit_canvas_to_parent: true,
                        ..default()
                    }),
                    ..default()
                })
                // No usamos archivos .meta; sin esto la web los pide y recibe 404.
                .set(AssetPlugin {
                    meta_check: bevy::asset::AssetMetaCheck::Never,
                    ..default()
                }),
        )
        .add_plugins((
            camara::CamaraPlugin,
            reloj::RelojPlugin,
            teclas::TeclasPlugin,
            auditorio::AuditorioPlugin,
            persona::PersonaPlugin,
            hud::HudPlugin,
            valle::VallePlugin,
            viajero::ViajeroPlugin,
        ));
    app.add_plugins((
        circulos::CirculosPlugin,
        (gestos::GestosPlugin, ademanes::AdemanesPlugin),
        tercera::TerceraPlugin,
        planos::PlanosPlugin,
        interiores::InterioresPlugin,
        hojas::HojasPlugin,
        clima::ClimaPlugin,
        esperar::EsperarPlugin,
        banco::BancoPlugin,
        banderas::BanderasPlugin,
        matriz::MatrizPlugin,
        desvios::DesviosPlugin,
        agenda::AgendaPlugin,
        vegetacion::VegetacionPlugin,
        encendido::EncendidoPlugin,
    ));
    app.add_plugins((
        capsula::CapsulaPlugin,
        mancha::ManchaPlugin,
        contemplar::ContemplarPlugin,
        brote::BrotePlugin,
        cinta::CintaPlugin,
        gente_de_despues::GenteDeDespuesPlugin,
        (objetivo::ObjetivoPlugin, buscar::BuscarPlugin),
        fauna::FaunaPlugin,
        inercia::InerciaPlugin,
        promesas::PromesasPlugin,
    ));
    app.add_plugins((
        cel::CelPlugin,
        grieta::GrietaPlugin,
        galerias::GaleriasPlugin,
        boveda::BovedaPlugin,
        terraza::TerrazaPlugin,
        reposo::ReposoPlugin,
        relieve::RelievePlugin,
        vecindario::VecindarioPlugin,
        vida::VidaPlugin,
        oficio::OficioPlugin,
        atajos::AtajosPlugin,
        rostros::RostrosPlugin,
        interfaz::InterfazPlugin,
        guardado::GuardadoPlugin,
        sonido::SonidoPlugin,
    ));
    #[cfg(not(any(target_arch = "wasm32", target_os = "horizon")))]
    if !demo::es() {
        app.add_plugins(capturas::CapturasPlugin);
    }
    app.add_plugins((consola::ConsolaPlugin, mando::MandoPlugin));
    app.add_plugins((
        portada::PortadaPlugin,
        cinematicas::CinematicasPlugin,
        menu::MenuPlugin,
        brillo::BrilloPlugin,
        controles::ControlesPlugin,
    ));
    app.run();
}
