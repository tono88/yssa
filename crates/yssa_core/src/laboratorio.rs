//! El banco de medir: el círculo de los relojes jugado como laboratorio.
//!
//! En el recinto entra una pieza y fuera queda su gemela. Se deja correr y
//! se comparan: lo de dentro atrasa, pero tan poco que la diferencia solo
//! dice algo cuando pasa de lo que la pieza se va ella sola. Sacarla antes
//! es perder los días; al reloj de cuerda, además, hay que darle cuerda cada
//! día o se para. Para descartar una causa se cambia esa cosa, se deja
//! correr otra vez y se mira si atrasa lo mismo.
//!
//! El banco no inventa hechos: cada pieza y cada cambio cumple una acción
//! que el guion ya trae, y solo se ofrece cuando el guion la ofrece. Lo
//! que corre se guarda en las claves del mundo (`lab_*`).

use serde::Deserialize;

use crate::clima::minutos_de;
use crate::guion::Mundo;
use crate::partida::{Partida, Suceso};

const DIA: u64 = 1440;
/// Lo que cuesta sacar la pieza y comparar, en minutos.
const COMPARAR_MIN: u32 = 30;
/// Y darle cuerda.
const CUERDA_MIN: u32 = 10;
/// Con menos de esto desde la última cuerda, no le hace falta otra.
const CUERDA_RECIENTE: u64 = 6 * 60;
/// Cuántas veces hay que haber dado cuerda a mano para que ya sea
/// costumbre y no haga falta pasar cada día por la lista.
const CUERDAS_DE_COSTUMBRE: i32 = 3;

#[derive(Debug, Clone, Deserialize)]
pub struct Laboratorio {
    /// La zona del mapa donde está el banco.
    pub zona: String,
    /// El hecho del guion que lo abre.
    pub abre: String,
    /// Segundos que atrasa lo de dentro por cada día.
    pub atraso_por_dia: u32,
    /// El hecho del guion que se marca la primera vez que algo se para.
    pub al_pararse: String,
    pub piezas: Vec<Pieza>,
    pub cambios: Vec<Cambio>,
}

/// Lo que se mete en el recinto, con su gemela fuera.
#[derive(Debug, Clone, Deserialize)]
pub struct Pieza {
    pub id: String,
    pub nombre: String,
    pub corto: String,
    /// Minutos que anda con una cuerda, si es de cuerda.
    pub cuerda_min: Option<u64>,
    /// Segundos que se va ella sola: por debajo, la diferencia no dice nada.
    pub se_va_solo: u32,
    /// Si ya se sabe, sin medirlo aquí, que dentro atrasa.
    pub base_sabida: bool,
    /// La acción del guion que cumple su primera lectura clara.
    pub cumple: Option<String>,
    /// Minutos que cuesta montarla.
    pub montar_min: u32,
    /// Lo que se dice cuando la diferencia no pasa de lo suyo.
    pub solo: String,
}

/// Una causa posible: lo que se cambia para ver si atrasa lo mismo.
#[derive(Debug, Clone, Deserialize)]
pub struct Cambio {
    pub id: String,
    /// En infinitivo: «cambiar el cable de alimentación».
    pub nombre: String,
    /// Cómo se dice después: «con el cable cambiado».
    pub con: String,
    /// Lo que se apunta al descartarla.
    pub no_es: String,
    /// Cómo se nombra mientras falta: «el cable».
    pub falta: String,
    /// La acción del guion que cumple.
    pub cumple: String,
    pub minutos: u32,
    /// Si solo tiene sentido con una pieza.
    pub solo_con: Option<String>,
}

/// Lo que el jugador tiene elegido para la próxima prueba.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Eleccion {
    pub pieza: usize,
    /// Los cambios elegidos, un bit por cada uno.
    pub cambios: u32,
}

/// Lo que se puede hacer en el banco.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Accion {
    Pieza(usize),
    Cambio(usize),
    Cerrar,
    Cuerda,
    Sacar,
    /// Quedarse hasta mañana: lo lleva el juego, que es quien hace correr
    /// el tiempo a la vista.
    Velar,
    /// Volver cada día a darle cuerda hasta que la diferencia diga algo.
    /// Se ofrece cuando dar cuerda ya es costumbre; también lo lleva el
    /// juego.
    Seguir,
}

/// Cómo va lo que corre en el recinto.
#[derive(Debug, Clone, PartialEq)]
pub struct Marcha {
    pub pieza: usize,
    pub cambios: u32,
    /// Minutos que lleva corriendo (hasta que se paró, si se paró).
    pub minutos: u64,
    pub parado: bool,
    /// Segundos de diferencia entre lo de dentro y lo de fuera.
    pub atraso: u32,
    /// Lo que la pieza se va ella sola.
    pub se_va_solo: u32,
    /// Minutos de cuerda que le quedan, si lleva cuerda.
    pub cuerda: Option<u64>,
}

impl Marcha {
    /// Si la diferencia ya dice algo.
    pub fn clara(&self) -> bool {
        !self.parado && self.atraso > self.se_va_solo
    }
}

/// Lo que pasó al hacer algo en el banco.
#[derive(Debug, Clone, Default)]
pub struct Hecho {
    /// Lo que se cuenta en pantalla.
    pub texto: String,
    /// Lo que el narrador anota al margen.
    pub notas: Vec<String>,
    /// Lo que pasó en el Valle mientras tanto y lo que el guion contesta.
    pub sucesos: Vec<Suceso>,
}

fn clave(mundo: &Mundo, k: &str) -> i32 {
    mundo.claves.get(k).copied().unwrap_or(0)
}

fn poner(mundo: &mut Mundo, k: &str, v: u64) {
    mundo
        .claves
        .insert(k.to_owned(), v.min(i32::MAX as u64) as i32);
}

fn ahora(partida: &Partida) -> u64 {
    minutos_de(partida.instante())
}

/// Un número pequeño, en letras y en masculino («un», «veintiún»).
fn letras(n: u64) -> String {
    const HASTA_VEINTE: [&str; 21] = [
        "cero",
        "un",
        "dos",
        "tres",
        "cuatro",
        "cinco",
        "seis",
        "siete",
        "ocho",
        "nueve",
        "diez",
        "once",
        "doce",
        "trece",
        "catorce",
        "quince",
        "dieciséis",
        "diecisiete",
        "dieciocho",
        "diecinueve",
        "veinte",
    ];
    const VEINTI: [&str; 9] = [
        "veintiún",
        "veintidós",
        "veintitrés",
        "veinticuatro",
        "veinticinco",
        "veintiséis",
        "veintisiete",
        "veintiocho",
        "veintinueve",
    ];
    const DECENAS: [&str; 7] = [
        "treinta",
        "cuarenta",
        "cincuenta",
        "sesenta",
        "setenta",
        "ochenta",
        "noventa",
    ];
    match n {
        0..=20 => HASTA_VEINTE[n as usize].to_owned(),
        21..=29 => VEINTI[n as usize - 21].to_owned(),
        30..=99 if n.is_multiple_of(10) => DECENAS[n as usize / 10 - 3].to_owned(),
        30..=99 => format!(
            "{} y {}",
            DECENAS[n as usize / 10 - 3],
            HASTA_VEINTE[n as usize % 10]
        ),
        _ => "muchos".to_owned(),
    }
}

/// Una diferencia entre dos relojes, dicha como se dice: al medio minuto.
pub fn lapso(segundos: u32) -> String {
    let medios = (segundos as u64 + 15) / 30;
    match (medios / 2, medios % 2) {
        (0, 0) => "nada que se vea".to_owned(),
        (0, _) => "medio minuto".to_owned(),
        (1, 0) => "un minuto".to_owned(),
        (1, _) => "un minuto y medio".to_owned(),
        (n, 0) => format!("{} minutos", letras(n)),
        (n, _) => format!("{} minutos y medio", letras(n)),
    }
}

/// Un rato largo, dicho en días.
pub fn plazo(minutos: u64) -> String {
    match minutos {
        0..=59 => "un momento".to_owned(),
        60..=719 => "unas horas".to_owned(),
        720..=1199 => "medio día".to_owned(),
        _ => match (minutos + DIA / 2) / DIA {
            1 => "un día".to_owned(),
            n => format!("{} días", letras(n)),
        },
    }
}

/// «a», «a y b», «a, b y c».
fn en_fila(cosas: &[&str]) -> String {
    match cosas {
        [] => String::new(),
        [una] => (*una).to_owned(),
        [varias @ .., ultima] => format!("{} y {ultima}", varias.join(", ")),
    }
}

fn con_mayuscula(s: &str) -> String {
    let mut letras = s.chars();
    match letras.next() {
        Some(primera) => primera.to_uppercase().collect::<String>() + letras.as_str(),
        None => String::new(),
    }
}

impl Laboratorio {
    pub fn leer(texto: &str) -> Result<Laboratorio, String> {
        ron::from_str(texto).map_err(|e| format!("laboratorio.ron: {e}"))
    }

    /// Si una acción del guion se hace en el banco y no con la tecla de
    /// mirar: el juego no la ofrece suelta.
    pub fn es_del_banco(&self, accion: &str) -> bool {
        self.piezas
            .iter()
            .any(|p| p.cumple.as_deref() == Some(accion))
            || self.cambios.iter().any(|c| c.cumple == accion)
    }

    /// Si el banco existe en este círculo y ya se abrió.
    pub fn abierto(&self, partida: &Partida) -> bool {
        partida.mundo.hechos.contains(&self.abre)
            && partida
                .guion
                .descubrimientos
                .iter()
                .any(|d| self.es_del_banco(&d.id))
    }

    /// Si se está delante de él.
    pub fn a_mano(&self, partida: &Partida) -> bool {
        partida.mundo.zona.as_deref() == Some(self.zona.as_str()) && self.abierto(partida)
    }

    /// Lo que corre ahora en el recinto.
    pub fn marcha(&self, partida: &Partida) -> Option<Marcha> {
        let mundo = &partida.mundo;
        let indice = usize::try_from(clave(mundo, "lab_pieza") - 1).ok()?;
        let pieza = self.piezas.get(indice)?;
        let ahora = ahora(partida);
        // Lo que quedó de otro círculo no cuenta.
        let desde = u64::try_from(clave(mundo, "lab_desde")).ok()?;
        if desde > ahora {
            return None;
        }
        let ultima = u64::try_from(clave(mundo, "lab_cuerda")).unwrap_or(desde);
        let se_para = pieza.cuerda_min.map(|c| ultima + c);
        let parado = se_para.is_some_and(|fin| ahora > fin);
        let fin = if parado {
            se_para.unwrap_or(ahora)
        } else {
            ahora
        };
        let minutos = fin.saturating_sub(desde);
        Some(Marcha {
            pieza: indice,
            cambios: clave(mundo, "lab_cambios").max(0) as u32,
            minutos,
            parado,
            atraso: (minutos * self.atraso_por_dia as u64 / DIA) as u32,
            se_va_solo: pieza.se_va_solo,
            cuerda: se_para.map(|fin| fin.saturating_sub(ahora)),
        })
    }

    /// Si esa causa se puede probar ahora: el guion la ofrece y aún no se
    /// descartó.
    fn se_ofrece(&self, partida: &Partida, cambio: &Cambio) -> bool {
        clave(&partida.mundo, &format!("lab_no_{}", cambio.id)) == 0
            && partida.al_alcance().contains(&cambio.cumple.as_str())
    }

    fn casa_con(&self, cambio: &Cambio, pieza: usize) -> bool {
        cambio
            .solo_con
            .as_deref()
            .is_none_or(|id| self.piezas.get(pieza).is_some_and(|p| p.id == id))
    }

    /// Si de esa pieza ya se sabe que dentro atrasa.
    fn con_base(&self, mundo: &Mundo, pieza: &Pieza) -> bool {
        pieza.base_sabida || clave(mundo, &format!("lab_base_{}", pieza.id)) > 0
    }

    /// Lo que se puede hacer ahora, en el orden en que se lee.
    pub fn acciones(&self, partida: &Partida) -> Vec<Accion> {
        match self.marcha(partida) {
            Some(m) if m.parado => vec![Accion::Sacar],
            Some(m) => {
                let mut a = Vec::new();
                if m.cuerda.is_some() {
                    a.push(Accion::Cuerda);
                }
                a.extend([Accion::Sacar, Accion::Velar]);
                if self.seguir_hasta(partida).is_some() {
                    a.push(Accion::Seguir);
                }
                a
            }
            None => {
                let mut a: Vec<Accion> = (0..self.piezas.len()).map(Accion::Pieza).collect();
                a.extend(
                    self.cambios
                        .iter()
                        .enumerate()
                        .filter(|(_, c)| self.se_ofrece(partida, c))
                        .map(|(i, _)| Accion::Cambio(i)),
                );
                a.push(Accion::Cerrar);
                a
            }
        }
    }

    /// Deja la elección en algo que se pueda montar.
    pub fn ajustar(&self, partida: &Partida, eleccion: &mut Eleccion) {
        eleccion.pieza = eleccion.pieza.min(self.piezas.len().saturating_sub(1));
        for (i, c) in self.cambios.iter().enumerate() {
            if !self.se_ofrece(partida, c) || !self.casa_con(c, eleccion.pieza) {
                eleccion.cambios &= !(1 << i);
            }
        }
    }

    fn elegidos(&self, cambios: u32) -> impl Iterator<Item = &Cambio> {
        self.cambios
            .iter()
            .enumerate()
            .filter(move |(i, _)| cambios & (1 << i) != 0)
            .map(|(_, c)| c)
    }

    /// Hace lo que se pide. `Velar` no hace nada aquí.
    pub fn hacer(&self, accion: Accion, partida: &mut Partida, eleccion: &mut Eleccion) -> Hecho {
        match accion {
            Accion::Pieza(i) if i < self.piezas.len() => {
                eleccion.pieza = i;
                self.ajustar(partida, eleccion);
                Hecho::default()
            }
            Accion::Cambio(i) => {
                let Some(c) = self.cambios.get(i) else {
                    return Hecho::default();
                };
                if !self.casa_con(c, eleccion.pieza) {
                    let con = c
                        .solo_con
                        .as_deref()
                        .and_then(|id| self.piezas.iter().find(|p| p.id == id))
                        .map_or("otra pieza", |p| p.corto.as_str());
                    return Hecho {
                        texto: format!("Eso solo se prueba con {con} dentro."),
                        ..Default::default()
                    };
                }
                eleccion.cambios ^= 1 << i;
                self.ajustar(partida, eleccion);
                Hecho::default()
            }
            Accion::Cerrar => self.montar(partida, eleccion),
            Accion::Cuerda => self.dar_cuerda(partida),
            Accion::Sacar => self.sacar(partida),
            _ => Hecho::default(),
        }
    }

    fn montar(&self, partida: &mut Partida, eleccion: &mut Eleccion) -> Hecho {
        self.ajustar(partida, eleccion);
        if self.marcha(partida).is_some() {
            return Hecho::default();
        }
        let Some(pieza) = self.piezas.get(eleccion.pieza) else {
            return Hecho::default();
        };
        let cambios: Vec<&Cambio> = self.elegidos(eleccion.cambios).collect();
        let minutos = pieza.montar_min + cambios.iter().map(|c| c.minutos).sum::<u32>();
        let mut texto = String::new();
        if !cambios.is_empty() {
            let nombres: Vec<&str> = cambios.iter().map(|c| c.nombre.as_str()).collect();
            texto += &format!("Antes: {}. ", en_fila(&nombres));
        }
        texto += &format!(
            "Metes {} en el recinto y dejas a su gemelo fuera, a la vista. Cierras la esclusa.",
            pieza.nombre
        );
        if pieza.cuerda_min.is_some() {
            texto += " Habrá que darle cuerda cada día, a la misma hora que al de fuera.";
        }
        // Lo que tarda en montarse pasa antes de que empiece a correr.
        let sucesos = partida.avanzar(minutos as f64 * 60.0);
        let ahora = ahora(partida);
        let mundo = &mut partida.mundo;
        poner(mundo, "lab_pieza", eleccion.pieza as u64 + 1);
        poner(mundo, "lab_desde", ahora);
        poner(mundo, "lab_cuerda", ahora);
        poner(mundo, "lab_cambios", eleccion.cambios as u64);
        eleccion.cambios = 0;
        Hecho {
            texto,
            notas: Vec::new(),
            sucesos,
        }
    }

    fn dar_cuerda(&self, partida: &mut Partida) -> Hecho {
        let Some(m) = self.marcha(partida) else {
            return Hecho::default();
        };
        if m.parado || m.cuerda.is_none() {
            return Hecho::default();
        }
        let ahora_min = ahora(partida);
        let ultima = u64::try_from(clave(&partida.mundo, "lab_cuerda")).unwrap_or(0);
        if ahora_min.saturating_sub(ultima) < CUERDA_RECIENTE {
            return Hecho {
                texto: "Tiene la cuerda de hoy. Hasta mañana a esta hora no le hace falta.".into(),
                ..Default::default()
            };
        }
        let sucesos = partida.avanzar(CUERDA_MIN as f64 * 60.0);
        let ahora_min = ahora(partida);
        poner(&mut partida.mundo, "lab_cuerda", ahora_min);
        *partida
            .mundo
            .claves
            .entry("lab_cuerdas".into())
            .or_insert(0) += 1;
        Hecho {
            texto:
                "Le das cuerda por el pasamuros, sin abrir el recinto. Luego, a su gemelo de fuera."
                    .into(),
            notas: Vec::new(),
            sucesos,
        }
    }

    /// Saca la pieza y compara. La prueba se acaba aquí, diga algo o no.
    fn sacar(&self, partida: &mut Partida) -> Hecho {
        let Some(m) = self.marcha(partida) else {
            return Hecho::default();
        };
        let pieza = &self.piezas[m.pieza];
        partida.mundo.claves.remove("lab_pieza");
        let mut hecho = Hecho::default();
        let (cuanto, en) = (lapso(m.atraso), plazo(m.minutos));
        if m.parado {
            hecho.texto =
                "Se paró: la cuerda no llegó. Lo que marque ya no vale; hay que empezar otra vez."
                    .into();
            if !partida.mundo.hechos.contains(&self.al_pararse) {
                hecho.sucesos.extend(partida.hacer(&self.al_pararse));
            }
        } else if !m.clara() {
            hecho.texto = format!(
                "{} de diferencia en {en}. {} No dice nada: había que dejarlo más.",
                con_mayuscula(&cuanto),
                pieza.solo
            );
            *partida.mundo.claves.entry("lab_vanas".into()).or_insert(0) += 1;
        } else if m.cambios == 0 {
            hecho.texto = format!(
                "{} de diferencia en {en}. Más de lo que se va solo. Dentro atrasa.",
                con_mayuscula(&cuanto)
            );
            if !self.con_base(&partida.mundo, pieza) {
                hecho
                    .notas
                    .push(format!("Dentro, {} atrasa: {cuanto} en {en}.", pieza.corto));
            }
            poner(&mut partida.mundo, &format!("lab_base_{}", pieza.id), 1);
            if let Some(accion) = &pieza.cumple {
                hecho.sucesos.extend(partida.explorar(accion));
            }
        } else {
            let cambios: Vec<&Cambio> = self.elegidos(m.cambios).collect();
            let con: Vec<&str> = cambios.iter().map(|c| c.con.as_str()).collect();
            if self.con_base(&partida.mundo, pieza) {
                let no_son: Vec<&str> = cambios.iter().map(|c| c.no_es.as_str()).collect();
                hecho.texto = format!(
                    "{} en {en}, {}: lo mismo que sin tocar nada. {}",
                    con_mayuscula(&cuanto),
                    en_fila(&con),
                    no_son.join(" ")
                );
                for c in cambios {
                    poner(&mut partida.mundo, &format!("lab_no_{}", c.id), 1);
                    hecho.notas.push(c.no_es.clone());
                    hecho.sucesos.extend(partida.explorar(&c.cumple));
                }
            } else {
                hecho.texto = format!(
                    "{} en {en}, {}. ¿Lo mismo que sin tocar nada? Con {} no lo he medido sin tocar nada: no tengo con qué comparar.",
                    con_mayuscula(&cuanto),
                    en_fila(&con),
                    pieza.corto
                );
                *partida.mundo.claves.entry("lab_vanas".into()).or_insert(0) += 1;
            }
        }
        hecho
            .sucesos
            .extend(partida.avanzar(COMPARAR_MIN as f64 * 60.0));
        hecho
    }

    /// El minuto del círculo hasta el que se vela: mañana a la hora de la
    /// cuerda, o cuando lo de dentro cumpla otro día.
    pub fn velar_hasta(&self, partida: &Partida) -> Option<u64> {
        let m = self.marcha(partida)?;
        if m.parado {
            return None;
        }
        let ahora = ahora(partida);
        let mundo = &partida.mundo;
        let fin = if m.cuerda.is_some() {
            u64::try_from(clave(mundo, "lab_cuerda")).ok()? + DIA
        } else {
            let desde = u64::try_from(clave(mundo, "lab_desde")).ok()?;
            desde + (m.minutos / DIA + 1) * DIA
        };
        (fin > ahora).then_some(fin)
    }

    /// El minuto del círculo en que la diferencia empezará a decir algo, si
    /// ya se puede dejar de venir a mano: lo que corre lleva cuerda, aún no
    /// dice nada y la cuerda de cada día ya es costumbre.
    pub fn seguir_hasta(&self, partida: &Partida) -> Option<u64> {
        let m = self.marcha(partida)?;
        if m.parado || m.clara() || m.cuerda.is_none() {
            return None;
        }
        if clave(&partida.mundo, "lab_cuerdas") < CUERDAS_DE_COSTUMBRE {
            return None;
        }
        let desde = u64::try_from(clave(&partida.mundo, "lab_desde")).ok()?;
        let hacen_falta = (m.se_va_solo as u64 + 1) * DIA / self.atraso_por_dia.max(1) as u64 + 1;
        Some(desde + hacen_falta)
    }

    /// El rato que va a perder el narrador no gasta cuerda: perder contra lo
    /// que no lo reconoce cuesta horas, no la medición de varios días.
    pub fn perdonar_la_cuerda(&self, partida: &mut Partida, minutos: u32) {
        if !self
            .marcha(partida)
            .is_some_and(|m| m.cuerda.is_some() && !m.parado)
        {
            return;
        }
        if let Some(ultima) = partida.mundo.claves.get_mut("lab_cuerda") {
            *ultima += minutos as i32;
        }
    }

    /// Mientras se vuelve cada día: da la cuerda que toca, a su hora, sin
    /// pasar por la lista. Dice si la dio.
    pub fn cuerda_de_cada_dia(&self, partida: &mut Partida) -> bool {
        let Some(m) = self.marcha(partida) else {
            return false;
        };
        if m.parado || m.cuerda.is_none() {
            return false;
        }
        let ahora = ahora(partida);
        let ultima = u64::try_from(clave(&partida.mundo, "lab_cuerda")).unwrap_or(ahora);
        if ahora < ultima + DIA {
            return false;
        }
        // A la misma hora cada día, aunque el cuadro llegue un poco tarde.
        let dias = (ahora - ultima) / DIA;
        poner(&mut partida.mundo, "lab_cuerda", ultima + dias * DIA);
        true
    }

    /// Las dos páginas del banco. La izquierda deja sitio arriba para el
    /// dibujo de los dos relojes y la regla.
    pub fn hoja(&self, partida: &Partida, eleccion: Eleccion, cursor: usize) -> (String, String) {
        let marcha = self.marcha(partida);
        let mut izquierda = format!("El banco de medir{}", "\n".repeat(HUECO_DEL_DIBUJO + 1));
        match &marcha {
            Some(m) => {
                let pieza = &self.piezas[m.pieza];
                izquierda += &format!("Dentro, {}; fuera, su gemelo.\n", pieza.corto);
                if m.parado {
                    izquierda += &format!("Se paró: llevaba {}.\n", plazo(m.minutos));
                    izquierda += "Lo que marque ya no vale.";
                } else {
                    izquierda += &format!("Corre desde hace {}.\n", plazo(m.minutos));
                    izquierda += &format!("Diferencia: {}.\n", lapso(m.atraso));
                    if m.clara() {
                        izquierda += "Ya es más de lo que se va solo.";
                    } else {
                        izquierda += &format!(
                            "Se va solo hasta {}: aún no dice nada.",
                            lapso(m.se_va_solo)
                        );
                    }
                    match m.cuerda {
                        Some(queda) if queda > DIA => izquierda += "\nCuerda: recién dada.",
                        Some(queda) => {
                            izquierda += &format!("\nCuerda: le queda para {}.", plazo(queda));
                        }
                        None => {}
                    }
                }
                let con: Vec<&str> = self.elegidos(m.cambios).map(|c| c.con.as_str()).collect();
                if !con.is_empty() {
                    izquierda += &format!("\nVa {}.", en_fila(&con));
                }
            }
            None => {
                izquierda += "El recinto está vacío.\n";
                izquierda += "Lo que entra, entra con su gemelo fuera.\n";
                izquierda += "Para descartar una causa: cambiarla,\ndejarlo correr y ver si atrasa lo mismo.";
            }
        }

        let acciones = self.acciones(partida);
        let cursor = cursor.min(acciones.len().saturating_sub(1));
        let mut derecha = String::from("Qué hacer\n");
        for (i, a) in acciones.iter().enumerate() {
            let marca = if i == cursor { "»" } else { "·" };
            let renglon = match a {
                Accion::Pieza(p) => format!(
                    "{} dentro, {}",
                    if *p == eleccion.pieza { "(x)" } else { "( )" },
                    self.piezas[*p].corto
                ),
                Accion::Cambio(c) => format!(
                    "{} {}",
                    if eleccion.cambios & (1 << c) != 0 {
                        "[x]"
                    } else {
                        "[ ]"
                    },
                    self.cambios[*c].nombre
                ),
                Accion::Cerrar => "Cerrar el recinto y dejarlo correr".to_owned(),
                Accion::Cuerda => "Dar cuerda por el pasamuros".to_owned(),
                Accion::Sacar if marcha.as_ref().is_some_and(|m| m.parado) => {
                    "Sacarlo y empezar otra vez".to_owned()
                }
                // Quien ya sacó una vez antes de tiempo lo tiene apuntado.
                Accion::Sacar
                    if clave(&partida.mundo, "lab_vanas") > 0
                        && marcha.as_ref().is_some_and(|m| !m.clara()) =>
                {
                    "Sacarlo ya (aún no dirá nada)".to_owned()
                }
                Accion::Sacar => "Sacarlo y comparar".to_owned(),
                Accion::Velar if marcha.as_ref().is_some_and(|m| m.cuerda.is_some()) => {
                    "Quedarte hasta mañana a esta hora".to_owned()
                }
                Accion::Velar => "Quedarte hasta que cumpla el día".to_owned(),
                Accion::Seguir => "Venir cada día, hasta que diga algo".to_owned(),
            };
            derecha += &format!("{marca} {renglon}\n");
        }

        derecha += "\nLo medido\n";
        let mundo = &partida.mundo;
        let mut medido = false;
        for p in self.piezas.iter().filter(|p| self.con_base(mundo, p)) {
            derecha += &format!("· Dentro, {} atrasa.\n", p.corto);
            medido = true;
        }
        for c in &self.cambios {
            if clave(mundo, &format!("lab_no_{}", c.id)) > 0 {
                derecha += &format!("· {}\n", c.no_es);
                medido = true;
            }
        }
        if !medido {
            derecha += "Nada todavía.\n";
        }
        let faltan: Vec<&str> = self
            .cambios
            .iter()
            .filter(|c| self.se_ofrece(partida, c))
            .map(|c| c.falta.as_str())
            .collect();
        if !faltan.is_empty() {
            derecha += &format!("Falta descartar: {}.", en_fila(&faltan));
        }
        (izquierda, derecha.trim_end().to_owned())
    }
}

/// Renglones que la página izquierda deja en blanco para el dibujo.
pub const HUECO_DEL_DIBUJO: usize = 7;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::guion;

    fn laboratorio() -> Laboratorio {
        Laboratorio::leer(include_str!("../../../assets/progresion/laboratorio.ron")).unwrap()
    }

    fn circulo_1() -> Partida {
        let g = guion::leer(include_str!("../../../assets/guion/circulo_1.ron")).unwrap();
        let mundo = Mundo {
            circulo_abierto: 1,
            ..Default::default()
        };
        Partida::nueva(g, mundo, 7)
    }

    /// En el laboratorio, con el reloj viejo ya pedido.
    fn en_el_banco() -> (Laboratorio, Partida) {
        let lab = laboratorio();
        let mut p = circulo_1();
        assert!(!lab.a_mano(&p));
        p.mover_a(Some("laboratorio"));
        assert!(
            p.mundo.hechos.contains("dos_relojes"),
            "al entrar, Emil pide el reloj viejo"
        );
        assert!(lab.a_mano(&p));
        (lab, p)
    }

    fn un_dia(p: &mut Partida) {
        p.avanzar(DIA as f64 * 60.0);
    }

    #[test]
    fn todo_lo_del_banco_es_una_accion_del_guion_en_su_zona() {
        let lab = laboratorio();
        let p = circulo_1();
        let cumple = lab
            .piezas
            .iter()
            .filter_map(|p| p.cumple.as_deref())
            .chain(lab.cambios.iter().map(|c| c.cumple.as_str()));
        for accion in cumple {
            let d = p
                .guion
                .descubrimientos
                .iter()
                .find(|d| d.id == accion)
                .unwrap_or_else(|| panic!("{accion} no está en el guion"));
            assert_eq!(d.zona, lab.zona, "{accion} se hace en el banco");
        }
        for c in &lab.cambios {
            if let Some(pieza) = &c.solo_con {
                assert!(lab.piezas.iter().any(|p| &p.id == pieza));
            }
        }
        // Y en otro círculo no hay banco.
        let g = guion::leer(include_str!("../../../assets/guion/circulo_0.ron")).unwrap();
        let mut otro = Partida::nueva(g, Mundo::default(), 7);
        otro.mundo.hechos.insert(lab.abre.clone());
        assert!(!lab.abierto(&otro));
    }

    #[test]
    fn diez_dias_de_cuerda_dan_la_lectura_del_libro() {
        let (lab, mut p) = en_el_banco();
        let mut e = Eleccion::default();
        assert_eq!(
            lab.acciones(&p),
            vec![Accion::Pieza(0), Accion::Pieza(1), Accion::Cerrar]
        );
        let h = lab.hacer(Accion::Cerrar, &mut p, &mut e);
        assert!(h.texto.contains("el reloj de cuerda de mi padre"));
        assert_eq!(
            lab.acciones(&p),
            vec![Accion::Cuerda, Accion::Sacar, Accion::Velar]
        );
        // Recién dada, no hace falta otra.
        let h = lab.hacer(Accion::Cuerda, &mut p, &mut e);
        assert!(h.texto.contains("la cuerda de hoy"));
        for dia in 1..=10 {
            let hasta = lab.velar_hasta(&p).expect("se vela hasta mañana");
            assert_eq!(hasta - ahora(&p), DIA);
            un_dia(&mut p);
            let m = lab.marcha(&p).unwrap();
            assert!(!m.parado);
            assert_eq!(m.clara(), dia == 10, "día {dia}");
            let h = lab.hacer(Accion::Cuerda, &mut p, &mut e);
            assert!(h.texto.contains("pasamuros"), "día {dia}");
        }
        assert!(!p.mundo.hechos.contains("dio_cuerda_diez_dias"));
        let h = lab.hacer(Accion::Sacar, &mut p, &mut e);
        assert!(
            h.texto
                .starts_with("Nueve minutos de diferencia en diez días."),
            "{}",
            h.texto
        );
        assert!(p.mundo.hechos.contains("dio_cuerda_diez_dias"));
        // El guion contesta: Emil y los nueve minutos.
        assert!(p.mundo.fichas.contains("reloj_viejo_nueve"));
        assert!(lab.marcha(&p).is_none());
        assert_eq!(h.notas.len(), 1);
    }

    #[test]
    fn a_la_tercera_cuerda_ya_no_hace_falta_pasar_cada_dia_por_la_lista() {
        let (lab, mut p) = en_el_banco();
        let mut e = Eleccion::default();
        lab.hacer(Accion::Cerrar, &mut p, &mut e);
        for dia in 0..3 {
            assert!(
                !lab.acciones(&p).contains(&Accion::Seguir),
                "día {dia}: aún no es costumbre"
            );
            un_dia(&mut p);
            lab.hacer(Accion::Cuerda, &mut p, &mut e);
        }
        assert!(lab.acciones(&p).contains(&Accion::Seguir));
        // El juego hace correr los días y da la cuerda a su hora.
        let fin = lab.seguir_hasta(&p).expect("sabe hasta cuándo");
        while ahora(&p) < fin {
            p.avanzar(75.0 * 60.0);
            lab.cuerda_de_cada_dia(&mut p);
        }
        let m = lab.marcha(&p).expect("sigue corriendo");
        assert!(!m.parado, "con la cuerda de cada día no se para");
        assert!(m.clara(), "se deja justo cuando ya dice algo");
        assert!(!lab.acciones(&p).contains(&Accion::Seguir));
        let h = lab.hacer(Accion::Sacar, &mut p, &mut e);
        assert!(h.texto.contains("Dentro atrasa"), "{}", h.texto);
        assert!(p.mundo.hechos.contains("dio_cuerda_diez_dias"));
    }

    #[test]
    fn quien_ya_saco_antes_de_tiempo_lo_lee_en_la_lista() {
        let (lab, mut p) = en_el_banco();
        let mut e = Eleccion::default();
        lab.hacer(Accion::Cerrar, &mut p, &mut e);
        assert!(lab.hoja(&p, e, 0).1.contains("Sacarlo y comparar"));
        lab.hacer(Accion::Sacar, &mut p, &mut e);
        lab.hacer(Accion::Cerrar, &mut p, &mut e);
        assert!(lab.hoja(&p, e, 0).1.contains("aún no dirá nada"));
    }

    #[test]
    fn sacarlo_antes_no_dice_nada_y_cuesta_los_dias() {
        let (lab, mut p) = en_el_banco();
        let mut e = Eleccion::default();
        lab.hacer(Accion::Cerrar, &mut p, &mut e);
        for _ in 0..3 {
            un_dia(&mut p);
            lab.hacer(Accion::Cuerda, &mut p, &mut e);
        }
        let h = lab.hacer(Accion::Sacar, &mut p, &mut e);
        assert!(h.texto.contains("No dice nada"), "{}", h.texto);
        assert!(h.texto.contains("tres días"), "{}", h.texto);
        assert!(!p.mundo.hechos.contains("dio_cuerda_diez_dias"));
        assert_eq!(clave(&p.mundo, "lab_vanas"), 1);
        // Y se empieza de cero.
        assert!(lab.marcha(&p).is_none());
        assert!(lab.acciones(&p).contains(&Accion::Cerrar));
    }

    #[test]
    fn el_rato_que_se_pierde_no_gasta_cuerda() {
        let (lab, mut p) = en_el_banco();
        let mut e = Eleccion::default();
        // Sin nada en marcha no hay qué perdonar.
        lab.perdonar_la_cuerda(&mut p, 150);
        assert!(!p.mundo.claves.contains_key("lab_cuerda"));
        lab.hacer(Accion::Cerrar, &mut p, &mut e);
        un_dia(&mut p);
        let queda = lab.marcha(&p).unwrap().cuerda;
        for _ in 0..5 {
            lab.perdonar_la_cuerda(&mut p, 150);
            p.avanzar(150.0 * 60.0);
        }
        let m = lab.marcha(&p).unwrap();
        assert!(!m.parado);
        assert_eq!(m.cuerda, queda);
        // Las horas sí se pierden.
        assert_eq!(m.minutos, DIA + 750);
        // Y a un reloj ya parado no lo pone en marcha.
        un_dia(&mut p);
        assert!(lab.marcha(&p).unwrap().parado);
        lab.perdonar_la_cuerda(&mut p, 1500);
        assert!(lab.marcha(&p).unwrap().parado);
    }

    #[test]
    fn sin_cuerda_se_para_y_el_guion_lo_cobra_una_vez() {
        let (lab, mut p) = en_el_banco();
        let mut e = Eleccion::default();
        lab.hacer(Accion::Cerrar, &mut p, &mut e);
        un_dia(&mut p);
        assert!(!lab.marcha(&p).unwrap().parado, "un día largo aguanta");
        un_dia(&mut p);
        let m = lab.marcha(&p).unwrap();
        assert!(m.parado && !m.clara());
        assert_eq!(m.minutos, 1800);
        assert_eq!(lab.acciones(&p), vec![Accion::Sacar]);
        assert_eq!(lab.velar_hasta(&p), None);
        let emil = p.mundo.vinculos.get("emil").copied().unwrap_or(0);
        let h = lab.hacer(Accion::Sacar, &mut p, &mut e);
        assert!(h.texto.starts_with("Se paró"), "{}", h.texto);
        assert!(p.mundo.hechos.contains("reloj_se_paro"));
        assert!(p.mundo.hechos.contains("reloj_parado"), "Emil lo dice");
        assert_eq!(p.mundo.vinculos.get("emil").copied().unwrap_or(0), emil - 1);
        // Otra vez que se pare ya no vuelve a cobrarse.
        lab.hacer(Accion::Cerrar, &mut p, &mut e);
        un_dia(&mut p);
        un_dia(&mut p);
        lab.hacer(Accion::Sacar, &mut p, &mut e);
        assert_eq!(p.mundo.vinculos.get("emil").copied().unwrap_or(0), emil - 1);
    }

    #[test]
    fn una_causa_se_descarta_cambiandola_y_viendo_que_atrasa_lo_mismo() {
        let (lab, mut p) = en_el_banco();
        let mut e = Eleccion::default();
        // Antes de que el guion lo ofrezca no hay nada que cambiar.
        assert!(
            !lab.acciones(&p)
                .iter()
                .any(|a| matches!(a, Accion::Cambio(_)))
        );
        // El oscilador solo, un día: ya se sabía.
        lab.hacer(Accion::Pieza(1), &mut p, &mut e);
        lab.hacer(Accion::Cerrar, &mut p, &mut e);
        assert_eq!(lab.acciones(&p), vec![Accion::Sacar, Accion::Velar]);
        assert_eq!(lab.velar_hasta(&p).unwrap() - ahora(&p), DIA);
        un_dia(&mut p);
        let h = lab.hacer(Accion::Sacar, &mut p, &mut e);
        assert!(h.texto.contains("Dentro atrasa"), "{}", h.texto);
        assert!(
            h.notas.is_empty(),
            "no es nuevo: lo dicen los registros de Emil"
        );

        // Con el cuaderno de Vera llega la cuarta recalibración.
        p.mundo.hechos.insert("cuaderno_de_vera".into());
        assert_eq!(
            lab.acciones(&p),
            vec![
                Accion::Pieza(0),
                Accion::Pieza(1),
                Accion::Cambio(0),
                Accion::Cerrar
            ]
        );
        // Recalibrar es cosa del oscilador.
        e.pieza = 0;
        let h = lab.hacer(Accion::Cambio(0), &mut p, &mut e);
        assert!(h.texto.contains("el oscilador"), "{}", h.texto);
        assert_eq!(e.cambios, 0);
        lab.hacer(Accion::Pieza(1), &mut p, &mut e);
        lab.hacer(Accion::Cambio(0), &mut p, &mut e);
        assert_eq!(e.cambios, 1);
        let antes = ahora(&p);
        lab.hacer(Accion::Cerrar, &mut p, &mut e);
        assert_eq!(ahora(&p) - antes, 180, "montar y recalibrar llevan su rato");
        // Medio día no basta.
        p.avanzar(8.0 * 3600.0);
        assert!(!lab.marcha(&p).unwrap().clara());
        p.avanzar(16.0 * 3600.0);
        assert!(lab.marcha(&p).unwrap().clara());
        let h = lab.hacer(Accion::Sacar, &mut p, &mut e);
        assert!(h.texto.contains("No es la calibración."), "{}", h.texto);
        assert!(p.mundo.hechos.contains("recalibro_cuatro_veces"));
        // Vera hace el promedio y quedan el cable y la humedad.
        assert!(p.mundo.hechos.contains("dos_sesgos"));
        assert_eq!(
            lab.acciones(&p),
            vec![
                Accion::Pieza(0),
                Accion::Pieza(1),
                Accion::Cambio(1),
                Accion::Cambio(2),
                Accion::Cerrar
            ]
        );
        // Las dos a la vez: si atrasa lo mismo, no es ninguna.
        lab.hacer(Accion::Pieza(1), &mut p, &mut e);
        lab.hacer(Accion::Cambio(1), &mut p, &mut e);
        lab.hacer(Accion::Cambio(2), &mut p, &mut e);
        lab.hacer(Accion::Cerrar, &mut p, &mut e);
        un_dia(&mut p);
        let h = lab.hacer(Accion::Sacar, &mut p, &mut e);
        assert!(
            h.texto.contains("No es el cable. No es la humedad."),
            "{}",
            h.texto
        );
        assert!(p.mundo.hechos.contains("reviso_cable"));
        assert!(p.mundo.hechos.contains("reviso_humedad"));
        assert!(
            !lab.acciones(&p)
                .iter()
                .any(|a| matches!(a, Accion::Cambio(_)))
        );
        let (_, derecha) = lab.hoja(&p, e, 0);
        assert!(derecha.contains("· No es el cable."));
        assert!(!derecha.contains("Falta descartar"));
    }

    #[test]
    fn sin_haberlo_medido_sin_tocar_nada_no_hay_con_que_comparar() {
        let (lab, mut p) = en_el_banco();
        let mut e = Eleccion::default();
        p.mundo.hechos.insert("cuaderno_de_vera".into());
        p.mundo.hechos.insert("recalibro_cuatro_veces".into());
        p.mover_a(Some("laboratorio"));
        assert!(p.mundo.hechos.contains("dos_sesgos"));
        // El reloj de cuerda, con la humedad igualada, sin sus diez días.
        lab.hacer(Accion::Cambio(2), &mut p, &mut e);
        assert_eq!(e.cambios, 0b100);
        lab.hacer(Accion::Cerrar, &mut p, &mut e);
        for _ in 0..10 {
            un_dia(&mut p);
            lab.hacer(Accion::Cuerda, &mut p, &mut e);
        }
        let h = lab.hacer(Accion::Sacar, &mut p, &mut e);
        assert!(h.texto.contains("no tengo con qué comparar"), "{}", h.texto);
        assert!(!p.mundo.hechos.contains("reviso_humedad"));
        assert!(!p.mundo.hechos.contains("dio_cuerda_diez_dias"));
    }

    #[test]
    fn las_paginas_del_banco_caben_y_no_llevan_cifras() {
        let (lab, mut p) = en_el_banco();
        let mut e = Eleccion::default();
        let cabe = |(a, b): &(String, String)| {
            for pagina in [a, b] {
                assert!(
                    crate::vida::renglones(pagina) <= crate::vida::RENGLONES_DE_UNA_HOJA,
                    "{pagina}"
                );
                assert!(!pagina.chars().any(|c| c.is_ascii_digit()), "{pagina}");
            }
        };
        let vacio = lab.hoja(&p, e, 0);
        assert!(vacio.0.contains("El recinto está vacío."));
        assert!(vacio.1.contains("» (x) dentro, el reloj de cuerda"));
        // Lo del oscilador ya lo traía Emil.
        assert!(vacio.1.contains("· Dentro, el oscilador atrasa."));
        cabe(&vacio);
        // Con todo ofrecido y todo elegido.
        p.mundo.hechos.insert("cuaderno_de_vera".into());
        p.mundo.hechos.insert("dos_sesgos".into());
        lab.hacer(Accion::Pieza(1), &mut p, &mut e);
        for c in 0..3 {
            lab.hacer(Accion::Cambio(c), &mut p, &mut e);
        }
        let lleno = lab.hoja(&p, e, 3);
        assert!(lleno.1.contains("» [x] cambiar el cable de alimentación"));
        assert!(
            lleno
                .1
                .contains("Falta descartar: la calibración, el cable y la humedad.")
        );
        cabe(&lleno);
        lab.hacer(Accion::Cerrar, &mut p, &mut e);
        un_dia(&mut p);
        let corriendo = lab.hoja(&p, e, 0);
        assert!(corriendo.0.contains("Corre desde hace un día."));
        assert!(corriendo.0.contains("Ya es más de lo que se va solo."));
        assert!(
            corriendo
                .0
                .contains("Va recalibrado otra vez, con el cable")
        );
        cabe(&corriendo);
        lab.hacer(Accion::Sacar, &mut p, &mut e);
        // El de cuerda, a medias y parado.
        lab.hacer(Accion::Pieza(0), &mut p, &mut e);
        lab.hacer(Accion::Cerrar, &mut p, &mut e);
        p.avanzar(20.0 * 3600.0);
        let a_medias = lab.hoja(&p, e, 0);
        assert!(
            a_medias
                .0
                .contains("Se va solo hasta nueve minutos: aún no dice nada.")
        );
        assert!(a_medias.0.contains("Cuerda: le queda para unas horas."));
        assert!(a_medias.1.contains("» Dar cuerda por el pasamuros"));
        cabe(&a_medias);
        un_dia(&mut p);
        let parado = lab.hoja(&p, e, 0);
        assert!(parado.0.contains("Se paró: llevaba un día."));
        assert!(parado.1.contains("» Sacarlo y empezar otra vez"));
        cabe(&parado);
    }

    #[test]
    fn las_diferencias_y_los_plazos_se_dicen_en_letras() {
        assert_eq!(lapso(0), "nada que se vea");
        assert_eq!(lapso(27), "medio minuto");
        assert_eq!(lapso(54), "un minuto");
        assert_eq!(lapso(95), "un minuto y medio");
        assert_eq!(lapso(162), "dos minutos y medio");
        assert_eq!(lapso(540), "nueve minutos");
        assert_eq!(plazo(30), "un momento");
        assert_eq!(plazo(8 * 60), "unas horas");
        assert_eq!(plazo(14 * 60), "medio día");
        assert_eq!(plazo(1440), "un día");
        assert_eq!(plazo(3 * 1440 + 100), "tres días");
        assert_eq!(plazo(10 * 1440), "diez días");
        assert_eq!(plazo(21 * 1440), "veintiún días");
        assert_eq!(plazo(34 * 1440), "treinta y cuatro días");
        assert_eq!(en_fila(&["a", "b", "c"]), "a, b y c");
    }
}
