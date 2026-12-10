//! Las galerías viejas: lo que esta región de perfil tiene de suyo.
//!
//! La escena, el andar y la boca son de `grieta`. Aquí van el agua del nivel
//! inundado (sube hasta la mancha de la pared y baja con la bomba vieja), la
//! balsa de Mara, la oscuridad sin lámpara y el saber de Mara: «mira la
//! pared, no el agua». Reglas de la demo «La mano ocre», sobre el dibujo y
//! las medidas de arte.

use bevy::prelude::*;
use yssa_core::perfil::{Agua, Balsa, Bomba, Cuerpo};

use crate::grieta::{DeRegion, GALERIAS, Perfil};
use crate::valle::{Bitacora, Dialogo, Juego};

pub struct GaleriasPlugin;

impl Plugin for GaleriasPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Galerias>()
            .add_systems(Startup, crear.after(crate::grieta::crear))
            .add_systems(
                Update,
                (reglas, dibujar)
                    .chain()
                    .after(crate::grieta::Paso::Mover)
                    .before(crate::grieta::Paso::Dibujar),
            );
    }
}

/// Lo que tarda el agua en subir o bajar del todo, en segundos.
const TARDA_EL_AGUA: f32 = 8.0;
/// Lo que tarda la balsa en cruzar, en segundos.
const TARDA_LA_BALSA: f32 = 5.0;
/// Sin lámpara no se pasa de aquí en la galería de arriba (px del dibujo).
const HASTA_DONDE_SE_VE: f32 = 560.0;
/// Dónde espera Mara, en la orilla de la bomba (los pies).
const MARA: (f32, f32) = (640.0, 46.0);
/// El saber que da Mara y los que hay que traer.
pub const LEER_EL_AGUA: &str = "leer_el_agua";
const LAMPARA: &str = "lampara";
/// Empaparse cuesta medio día junto a la bomba.
const DIAS_DE_SECARSE: f64 = 0.5;

#[derive(Resource)]
pub struct Galerias {
    /// El nivel del agua, de 0 (baja) a 1 (alta, hasta la mancha).
    pub agua: f32,
    meta: f32,
    /// Dónde está la balsa a lo largo del agua, de 0 (orilla de la bomba) a
    /// 1 (orilla de la cámara), y adónde va.
    balsa: f32,
    balsa_meta: f32,
    /// El narrador va en la balsa.
    a_bordo: bool,
    /// Veces que ha vuelto de la bóveda: desde la primera, el agua está
    /// alta y Mara ha traído la balsa.
    pub visitas: u32,
    sin_luz_dicho: bool,
    bomba_dicho: bool,
}

impl Default for Galerias {
    fn default() -> Self {
        Galerias {
            agua: 1.0,
            meta: 1.0,
            balsa: 0.25,
            balsa_meta: 0.25,
            a_bordo: false,
            visitas: 0,
            sin_luz_dicho: false,
            bomba_dicho: false,
        }
    }
}

/// Lo que se puede hacer con E en las galerías, según dónde se esté.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gesto {
    AprenderDeMara,
    HablarConMara,
    Bomba,
    BombaSinSaber,
    Cruzar,
}

impl Gesto {
    pub fn pista(self, agua_alta: bool) -> &'static str {
        match self {
            Gesto::AprenderDeMara | Gesto::HablarConMara => "E  hablar con Mara",
            Gesto::Bomba if agua_alta => "E  bajar el agua con la bomba vieja",
            Gesto::Bomba => "E  subir el agua con la bomba vieja",
            Gesto::BombaSinSaber => "E  mirar la bomba vieja",
            Gesto::Cruzar => "E  cruzar en la balsa",
        }
    }
}

/// El tramo de agua que recorre la balsa: los centros en cada orilla.
fn recorrido(agua: &Agua, balsa: &Balsa) -> (f32, f32) {
    let medio = balsa.ancho / 2.0 + 6.0;
    (agua.x0 + medio, agua.x1 - medio)
}

fn centro_de_la_balsa(agua: &Agua, balsa: &Balsa, t: f32) -> f32 {
    let (de, a) = recorrido(agua, balsa);
    de + (a - de) * t.clamp(0.0, 1.0)
}

/// Dónde deja la balsa a quien cruza: un paso más allá del agua.
fn orilla(agua: &Agua, t: f32) -> f32 {
    if t < 0.5 {
        agua.x0 - 30.0
    } else {
        agua.x1 + 30.0
    }
}

impl Galerias {
    fn agua_alta(&self) -> bool {
        self.meta >= 0.5
    }

    /// ¿Qué hace E aquí? `sabe` es si el narrador ya lee el agua.
    pub fn gesto(
        &self,
        c: &Cuerpo,
        agua: &Agua,
        bomba: &Bomba,
        _balsa: &Balsa,
        sabe: bool,
    ) -> Option<Gesto> {
        if !c.en_suelo || self.a_bordo {
            return None;
        }
        let junto_a =
            |x: f32, y: f32, alcance: f32| (c.x - x).abs() <= alcance && (c.y - y).abs() <= 24.0;
        // La balsa se toma desde la orilla en la que está amarrada, con el
        // agua alta y quieta. Mara la trae tras la primera visita.
        let amarrada = self.balsa == self.balsa_meta && (self.balsa == 0.0 || self.balsa == 1.0);
        if self.visitas > 0
            && self.agua >= 1.0
            && amarrada
            && junto_a(orilla(agua, self.balsa), bomba.y, 46.0)
        {
            return Some(Gesto::Cruzar);
        }
        if junto_a(bomba.x, bomba.y, 34.0) {
            return Some(if sabe {
                Gesto::Bomba
            } else {
                Gesto::BombaSinSaber
            });
        }
        if junto_a(MARA.0, MARA.1, 60.0) {
            return Some(if sabe {
                Gesto::HablarConMara
            } else {
                Gesto::AprenderDeMara
            });
        }
        None
    }

    /// Pasa el tiempo: el agua va a su nivel y la balsa a su orilla.
    /// Devuelve si la balsa acaba de llegar con el narrador a bordo.
    fn pasar(&mut self, dt: f32) -> bool {
        let paso = dt / TARDA_EL_AGUA;
        self.agua = if self.agua < self.meta {
            (self.agua + paso).min(self.meta)
        } else {
            (self.agua - paso).max(self.meta)
        };
        let paso = dt / TARDA_LA_BALSA;
        self.balsa = if self.balsa < self.balsa_meta {
            (self.balsa + paso).min(self.balsa_meta)
        } else {
            (self.balsa - paso).max(self.balsa_meta)
        };
        if self.a_bordo && self.balsa == self.balsa_meta {
            self.a_bordo = false;
            return true;
        }
        false
    }

    /// Al volver de la bóveda: empezó la condensación, el agua subió hasta
    /// la mancha y Mara trajo la balsa a la orilla de la cámara.
    #[allow(dead_code)] // lo llama la bóveda en cuanto exista
    pub fn volver_de_la_boveda(&mut self) -> bool {
        self.visitas += 1;
        self.agua = 1.0;
        self.meta = 1.0;
        self.balsa = 1.0;
        self.balsa_meta = 1.0;
        self.a_bordo = false;
        self.visitas == 1
    }

    /// Para las pruebas: el estado como JSON.
    pub fn estado(&self) -> String {
        format!(
            r#"{{"agua":{:.2},"balsa":{:.2},"a_bordo":{},"visitas":{}}}"#,
            self.agua, self.balsa, self.a_bordo, self.visitas
        )
    }
}

fn reglas(
    time: Res<Time>,
    pulsadas: Res<crate::teclas::Pulsadas>,
    mut perfil: ResMut<Perfil>,
    mut galerias: ResMut<Galerias>,
    mut juego: ResMut<Juego>,
    mut bitacora: ResMut<Bitacora>,
    mut dialogo: ResMut<Dialogo>,
    depurar: Res<crate::valle::Depurar>,
) {
    perfil.pista_de_region = None;
    if !perfil.activo || perfil.en_camara || perfil.cual() != GALERIAS {
        return;
    }
    let e = &perfil.escenario;
    let (Some(agua), Some(bomba), Some(balsa)) = (e.agua, e.bomba, e.balsa) else {
        return;
    };
    let andar = e.andar;
    let suelo_de_arriba = e.nivel.cuerdas.first().map(|c| c.abajo);
    let llega = galerias.pasar(time.delta_secs().min(0.1));
    if llega {
        let x = orilla(&agua, galerias.balsa);
        perfil.llevar_a(x, bomba.y);
    }
    // En la balsa: el narrador va con ella, de pie sobre los troncos.
    if galerias.a_bordo {
        let x = centro_de_la_balsa(&agua, &balsa, galerias.balsa);
        perfil.llevar_a(x, agua.superficie(galerias.agua) + 6.0);
        return;
    }
    let habilidades = &juego.partida.mundo.habilidades;
    let sabe = habilidades.contains(LEER_EL_AGUA);
    // Sin luz no se pasa de la entrada.
    if !habilidades.contains(LAMPARA)
        && !depurar.0
        && perfil.cuerpo.x > HASTA_DONDE_SE_VE
        && suelo_de_arriba.is_some_and(|y| (perfil.cuerpo.y - y).abs() < 60.0)
    {
        perfil.cuerpo.x = HASTA_DONDE_SE_VE;
        perfil.cuerpo.vx = 0.0;
        if !galerias.sin_luz_dicho {
            galerias.sin_luz_dicho = true;
            dialogo.decir("Narrador", "No veo nada. Sin luz no paso de aquí.");
        }
    }
    // El agua alta cubre: se sale empapado, junto a la bomba.
    if agua.cubre(&perfil.cuerpo, &andar, galerias.agua) {
        perfil.llevar_a(bomba.x - 70.0, bomba.y);
        juego.partida.avanzar(DIAS_DE_SECARSE * 86_400.0);
        bitacora.anotar("El agua me cubrió. Medio día secándome junto a la bomba.".into());
        dialogo.decir("Narrador", "Me empapé hasta el cuello.");
        if !sabe {
            dialogo.decir("Mara", "Bajo el agua no se pasa. Sécate y ven.");
        }
        return;
    }
    let gesto = galerias.gesto(&perfil.cuerpo, &agua, &bomba, &balsa, sabe);
    perfil.pista_de_region = gesto.map(|g| g.pista(galerias.agua_alta()));
    if !pulsadas.una(KeyCode::KeyE) {
        return;
    }
    match gesto {
        Some(Gesto::AprenderDeMara) => {
            juego
                .partida
                .mundo
                .habilidades
                .insert(LEER_EL_AGUA.to_owned());
            dialogo.decir(
                "Mara",
                "Mira la pared, no el agua. La mancha dice hasta dónde sube. La bomba vieja todavía obedece.",
            );
            bitacora.anotar(
                "Saber de Mara: leer el agua. La mancha de la pared marca hasta dónde sube; la bomba vieja la sube y la baja.".into(),
            );
        }
        Some(Gesto::HablarConMara) => {
            let linea = if galerias.visitas > 0 {
                "Empezó la condensación. La balsa cruza: súbete y empuja."
            } else if galerias.agua_alta() {
                "Dale a la bomba y espera a que baje. Lo que tarda, lo dice la mancha."
            } else {
                "Ya baja. Cruza cuando no te pase de la rodilla."
            };
            dialogo.decir("Mara", linea);
        }
        Some(Gesto::Bomba) => {
            galerias.meta = if galerias.agua_alta() { 0.0 } else { 1.0 };
        }
        Some(Gesto::BombaSinSaber) => {
            if !galerias.bomba_dicho {
                galerias.bomba_dicho = true;
                bitacora.anotar(
                    "Una bomba vieja. No sé cuándo sube el agua ni cuándo baja: no la toco.".into(),
                );
            }
            dialogo.decir("Narrador", "No sé leer esta agua. Alguien de aquí sabrá.");
        }
        Some(Gesto::Cruzar) => {
            galerias.a_bordo = true;
            galerias.balsa_meta = if galerias.balsa < 0.5 { 1.0 } else { 0.0 };
        }
        None => {}
    }
}

// --- lo que se ve ------------------------------------------------------------

#[derive(Component)]
struct AguaAlta;
#[derive(Component)]
struct AguaBaja;
#[derive(Component)]
struct Palanca;
#[derive(Component)]
struct BalsaDeMara;
#[derive(Component)]
struct ManoDeLaCamara;

fn crear(
    mut commands: Commands,
    assets: Res<AssetServer>,
    perfil: Res<Perfil>,
    mut reposos: ResMut<crate::reposo::Reposos>,
    grupos: Query<(Entity, &DeRegion)>,
) {
    let Some((grupo, _)) = grupos.iter().find(|(_, r)| r.0 == GALERIAS) else {
        return;
    };
    let capa = |nombre: &str| {
        Sprite::from_image(assets.load(format!("arte/valle/galerias_viejas/{nombre}.png")))
    };
    let e = perfil.escenario_de(GALERIAS);
    commands.entity(grupo).with_children(|n| {
        n.spawn((
            capa("capa_2e_agua_baja"),
            Transform::from_xyz(0.0, 0.0, 2.3),
            AguaBaja,
        ));
        n.spawn((
            capa("capa_2e_agua_alta"),
            Transform::from_xyz(0.0, 0.0, 2.31),
            AguaAlta,
        ));
        n.spawn((
            capa("capa_2f_bomba_palanca"),
            Transform::from_xyz(0.0, 0.0, 2.2),
            Palanca,
        ));
        n.spawn((
            capa("capa_2g_balsa"),
            Transform::from_xyz(0.0, 0.0, 2.4),
            BalsaDeMara,
        ));
        n.spawn((
            capa("capa_2h_mano_camara"),
            Transform::from_xyz(0.0, 0.0, 2.15),
            ManoDeLaCamara,
        ));
        // Mara, en la orilla de la bomba, mirando hacia quien llega.
        if let Some((mut dibujo, ancla, reposo)) =
            reposos.dibujo(&assets, "mara", crate::reposo::Vista::Perfil)
        {
            dibujo.flip_x = true;
            n.spawn((
                dibujo,
                ancla,
                reposo,
                Transform::from_xyz(MARA.0 - e.ancho / 2.0, MARA.1 - e.alto / 2.0, 2.9)
                    .with_scale(Vec3::splat(crate::reposo::ESCALA_DE_PERFIL)),
            ));
        }
    });
}

/// La palanca está dibujada vertical en una capa del tamaño del dibujo:
/// para girarla sobre su eje hay que mover la capa entera.
fn girada_sobre(eje: Vec2, angulo: f32, z: f32) -> Transform {
    let giro = Quat::from_rotation_z(angulo);
    let movido = giro * eje.extend(0.0);
    Transform {
        translation: Vec3::new(eje.x - movido.x, eje.y - movido.y, z),
        rotation: giro,
        ..default()
    }
}

fn dibujar(
    time: Res<Time>,
    perfil: Res<Perfil>,
    galerias: Res<Galerias>,
    movimiento: Res<crate::interfaz::Movimiento>,
    mut alta: Query<&mut Sprite, (With<AguaAlta>, Without<AguaBaja>, Without<ManoDeLaCamara>)>,
    mut baja: Query<&mut Sprite, (With<AguaBaja>, Without<AguaAlta>, Without<ManoDeLaCamara>)>,
    mut mano: Query<&mut Sprite, (With<ManoDeLaCamara>, Without<AguaAlta>, Without<AguaBaja>)>,
    mut palanca: Query<&mut Transform, (With<Palanca>, Without<BalsaDeMara>)>,
    mut balsa_dibujo: Query<&mut Transform, (With<BalsaDeMara>, Without<Palanca>)>,
) {
    if !perfil.activo || perfil.cual() != GALERIAS {
        return;
    }
    let e = &perfil.escenario;
    let (Some(agua), Some(bomba), Some(balsa)) = (e.agua, e.bomba, e.balsa) else {
        return;
    };
    // El agua pasa de un dibujo al otro.
    if let Ok(mut s) = alta.single_mut() {
        s.color.set_alpha(galerias.agua);
    }
    if let Ok(mut s) = baja.single_mut() {
        s.color.set_alpha(1.0 - galerias.agua * 0.999);
    }
    // La palanca: −0,9 rad con el agua baja y +0,9 con la alta (medidas de
    // arte, con la y de la imagen hacia abajo: aquí cambia el signo).
    if let Ok(mut t) = palanca.single_mut() {
        let eje = Vec2::new(bomba.eje.0 - e.ancho / 2.0, bomba.eje.1 - e.alto / 2.0);
        *t = girada_sobre(eje, -(galerias.agua * 1.8 - 0.9), 2.2);
    }
    // La balsa está dibujada amarrada sobre el agua alta: se mueve a lo
    // largo y baja con el agua.
    if let Ok(mut t) = balsa_dibujo.single_mut() {
        t.translation.x = centro_de_la_balsa(&agua, &balsa, galerias.balsa) - balsa.x;
        t.translation.y = agua.superficie(galerias.agua) - agua.alta;
    }
    // La mano ocre junto a la cámara late como señal.
    if let Ok(mut s) = mano.single_mut() {
        let late = if movimiento.reducido {
            1.0
        } else {
            0.8 + 0.2 * (time.elapsed_secs() * 2.2).sin()
        };
        s.color.set_alpha(late);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use yssa_core::perfil::leer_escenario;

    fn piezas() -> (Agua, Bomba, Balsa) {
        let e = leer_escenario(include_str!("../../../assets/mundo/galerias_viejas.ron")).unwrap();
        (e.agua.unwrap(), e.bomba.unwrap(), e.balsa.unwrap())
    }

    fn de_pie(x: f32, y: f32) -> Cuerpo {
        let mut c = Cuerpo::en(x, y);
        c.en_suelo = true;
        c
    }

    #[test]
    fn mara_ensena_y_solo_entonces_obedece_la_bomba() {
        let (agua, bomba, balsa) = piezas();
        let g = Galerias::default();
        let junto_a_mara = de_pie(MARA.0 + 20.0, MARA.1);
        let junto_a_la_bomba = de_pie(bomba.x, bomba.y);
        assert_eq!(
            g.gesto(&junto_a_mara, &agua, &bomba, &balsa, false),
            Some(Gesto::AprenderDeMara)
        );
        assert_eq!(
            g.gesto(&junto_a_la_bomba, &agua, &bomba, &balsa, false),
            Some(Gesto::BombaSinSaber)
        );
        assert_eq!(
            g.gesto(&junto_a_la_bomba, &agua, &bomba, &balsa, true),
            Some(Gesto::Bomba)
        );
        // Mara y la bomba no se pisan el gesto.
        assert!((MARA.0 - bomba.x).abs() > 34.0 + 60.0);
        // En el aire no hay gesto.
        let mut saltando = junto_a_la_bomba;
        saltando.en_suelo = false;
        assert_eq!(g.gesto(&saltando, &agua, &bomba, &balsa, true), None);
    }

    #[test]
    fn el_agua_baja_con_la_bomba_y_tarda() {
        let mut g = Galerias::default();
        assert!(g.agua_alta());
        g.meta = 0.0;
        g.pasar(TARDA_EL_AGUA / 2.0);
        assert!((g.agua - 0.5).abs() < 1e-4);
        g.pasar(TARDA_EL_AGUA);
        assert_eq!(g.agua, 0.0);
        assert!(!g.agua_alta());
    }

    #[test]
    fn la_balsa_solo_cruza_tras_la_primera_visita_y_con_el_agua_alta() {
        let (agua, bomba, balsa) = piezas();
        let mut g = Galerias::default();
        let en_la_orilla_de_la_camara = de_pie(orilla(&agua, 1.0), bomba.y);
        assert_eq!(
            g.gesto(&en_la_orilla_de_la_camara, &agua, &bomba, &balsa, true),
            None,
            "antes de la primera visita la balsa está amarrada en medio"
        );
        assert!(g.volver_de_la_boveda(), "la primera vuelta se cuenta");
        assert_eq!(
            g.gesto(&en_la_orilla_de_la_camara, &agua, &bomba, &balsa, true),
            Some(Gesto::Cruzar)
        );
        // Cruza con el narrador a bordo y lo deja en la otra orilla.
        g.a_bordo = true;
        g.balsa_meta = 0.0;
        assert!(!g.pasar(TARDA_LA_BALSA / 2.0));
        assert!(g.pasar(TARDA_LA_BALSA));
        assert!(!g.a_bordo);
        assert!(orilla(&agua, g.balsa) < agua.x0);
        assert!(
            !g.volver_de_la_boveda(),
            "las siguientes ya no son la primera"
        );
    }

    #[test]
    fn la_balsa_no_se_sale_del_agua() {
        let (agua, _, balsa) = piezas();
        for t in [0.0, 0.5, 1.0] {
            let x = centro_de_la_balsa(&agua, &balsa, t);
            assert!(x - balsa.ancho / 2.0 > agua.x0 && x + balsa.ancho / 2.0 < agua.x1);
        }
    }

    #[test]
    fn la_palanca_gira_sin_soltarse_de_su_eje() {
        let eje = Vec2::new(-176.0, -422.0);
        for angulo in [-0.9_f32, 0.0, 0.9] {
            let t = girada_sobre(eje, angulo, 2.2);
            let donde = t.transform_point(eje.extend(0.0));
            assert!((donde.truncate() - eje).length() < 1e-3, "{donde}");
        }
    }
}
