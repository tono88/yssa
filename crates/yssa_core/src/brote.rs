//! El brote del patio: el último círculo jugado como un paseo con algo que
//! cuidar.
//!
//! El narrador vuelve doscientos veinte años tarde y siembra un brote entre
//! las piedras de su patio, donde drena mal. Aquí están las reglas de ese
//! brote: la tierra se seca con el aire seco y se encharca cuando gotea la
//! condensación (en el Valle no llueve); se riega, o se aparta una piedra
//! para que corra el agua; y los sábados se mide con el cordel. Si el
//! narrador no está ese sábado, mide Elin y lo deja apuntado en el muro.
//!
//! No inventa hechos: el brote existe cuando el guion lo siembra, no se
//! muere y no abre ni cierra nada. Cuidarlo cambia cuánto crece, que es lo
//! único que se puede saber de él. Lo que se guarda va en las claves del
//! mundo (`br_*`), y la tierra se pone al día a partir del clima, que sale
//! del instante: una partida retomada encuentra el brote como lo dejó.

use serde::Deserialize;

use crate::clima::{Tiempo, clima, minutos_de};
use crate::guion::{Dia, Instante, Mundo};
use crate::partida::{Partida, Suceso};

const HORA: u64 = 60;
const DIA: u64 = 1440;
const SEMANA: u64 = 7 * DIA;
/// Las semanas que caben en las claves: de sobra para un círculo.
const SEMANAS_MAX: u64 = 12;

#[derive(Debug, Clone, Deserialize)]
pub struct Brote {
    pub zona: String,
    pub sembrado: String,
    pub cordel: String,
    /// Dónde se hace cada cosa, en px de la hoja: el brote, la piedra que se
    /// aparta, el cordel tendido y el banco contra el muro.
    pub sitio: (i32, i32),
    /// Los radios del corro de piedras: ahí dentro no se pisa.
    pub corro: (i32, i32),
    pub piedra: (i32, i32),
    pub tendido: (i32, i32),
    pub banco: (i32, i32),
    pub alcance: i32,
    pub agua_al_sembrar: i32,
    pub seca: i32,
    pub encharcada: i32,
    pub se_seca: i32,
    pub se_seca_en_seco: i32,
    pub gotea: i32,
    pub gotea_alta: i32,
    pub drena_mal: i32,
    pub drena_abierto: i32,
    pub regada: i32,
    pub regar_min: u32,
    pub piedra_min: u32,
    pub medir_min: u32,
    pub crece_bien: i32,
    pub crece_regular: i32,
    pub crece_mal: i32,
    pub sabado_desde: u8,
    pub sabado_hasta: u8,
}

/// Cómo está la tierra.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tierra {
    Seca,
    Bien,
    Encharcada,
}

/// Lo que se puede hacer junto al brote.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cuidado {
    Regar,
    /// Apartar una piedra para que corra el agua, o volver a ponerla.
    Piedra,
    /// Medir con el cordel: los sábados. El nudo lo hace Elin.
    Medir,
    /// Sentarse en el banco hasta el sábado.
    Esperar,
}

/// Una raya del muro: lo que medía un sábado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Raya {
    pub semana: u32,
    /// En milésimas de dedo.
    pub alto: i32,
    /// Si la midió Elin sola porque el narrador no estaba.
    pub sin_ti: bool,
}

/// Cómo está el brote ahora, para pintarlo y contarlo.
#[derive(Debug, Clone, PartialEq)]
pub struct Estado {
    pub agua: i32,
    pub tierra: Tierra,
    pub piedra_apartada: bool,
    /// En milésimas de dedo desde que se sembró.
    pub alto: i32,
    pub rayas: Vec<Raya>,
    /// Cuántas hojas se le ven: va de dos en dos con lo que crece.
    pub hojas: u8,
}

/// Lo que pasó al cuidar.
#[derive(Debug, Clone, Default)]
pub struct Hecho {
    /// Lo que se cuenta en pantalla.
    pub texto: String,
    /// Lo que el narrador anota al margen.
    pub notas: Vec<String>,
    /// Lo que pasó en el Valle mientras tanto.
    pub sucesos: Vec<Suceso>,
    /// Si de verdad se hizo (para que se vea en el personaje).
    pub hecho: bool,
}

fn clave(mundo: &Mundo, k: &str) -> i32 {
    mundo.claves.get(k).copied().unwrap_or(0)
}

fn poner(mundo: &mut Mundo, k: &str, v: i64) {
    mundo.claves.insert(
        k.to_owned(),
        v.clamp(i32::MIN as i64, i32::MAX as i64) as i32,
    );
}

fn instante_de(minutos: u64) -> Instante {
    Instante::desde_segundos(minutos as f64 * 60.0)
}

/// Lo que ha crecido, dicho con la mano: nadie lo mide en cifras.
pub fn cuanto(milesimas: i32) -> &'static str {
    match milesimas {
        i32::MIN..=99 => "nada que se vea",
        100..=299 => "el grueso del cordel",
        300..=699 => "medio dedo",
        700..=1249 => "un dedo",
        1250..=1749 => "un dedo y medio",
        1750..=2499 => "dos dedos",
        2500..=3499 => "tres dedos",
        3500..=4499 => "cuatro dedos",
        4500..=5999 => "cinco dedos",
        _ => "más de lo que tapa una mano",
    }
}

/// Los nudos que trae el cordel de antes: diecisiete, y el que hizo Elin el
/// día de sembrar.
const NUDOS_DE_ANTES: usize = 18;
/// Lo que mide medio cordel tendido, en px de la hoja.
const MEDIO_CORDEL: f32 = 90.0;
/// Cuántas veces hay que haberlo cuidado a mano para que ya sea costumbre.
const CUIDADOS_DE_COSTUMBRE: i32 = 3;

/// Los nudos del cordel, en palabras.
fn nudos_en_letras(n: usize) -> &'static str {
    const DESDE: [&str; 8] = [
        "Dieciocho",
        "Diecinueve",
        "Veinte",
        "Veintiún",
        "Veintidós",
        "Veintitrés",
        "Veinticuatro",
        "Veinticinco",
    ];
    DESDE
        .get(n.saturating_sub(NUDOS_DE_ANTES))
        .copied()
        .unwrap_or("Muchos")
}

impl Brote {
    pub fn leer(texto: &str) -> Result<Brote, String> {
        ron::from_str(texto).map_err(|e| format!("brote.ron: {e}"))
    }

    /// Si ya hay brote en el patio.
    pub fn sembrado(&self, mundo: &Mundo) -> bool {
        mundo.hechos.contains(&self.sembrado)
    }

    fn tierra_con(&self, agua: i32) -> Tierra {
        if agua < self.seca {
            Tierra::Seca
        } else if agua > self.encharcada {
            Tierra::Encharcada
        } else {
            Tierra::Bien
        }
    }

    /// Lo que crece en una hora con ese agua.
    fn crece_con(&self, agua: i32) -> i32 {
        let margen = (self.encharcada - self.seca) / 6;
        match self.tierra_con(agua) {
            Tierra::Seca | Tierra::Encharcada => self.crece_mal,
            Tierra::Bien if agua < self.seca + margen || agua > self.encharcada - margen => {
                self.crece_regular
            }
            Tierra::Bien => self.crece_bien,
        }
    }

    /// Si a ese minuto del círculo es sábado a la hora de medir.
    fn hora_de_medir(&self, minutos: u64) -> bool {
        let i = instante_de(minutos);
        i.dia == Dia::Sabado && (self.sabado_desde..self.sabado_hasta).contains(&i.hora.0)
    }

    /// Pone la tierra y el brote al día: hora a hora desde la última vez
    /// que se miró, con el clima que hizo. Devuelve lo que el narrador
    /// anota si algo cambió sin él (un sábado que midió Elin).
    pub fn poner_al_dia(&self, partida: &mut Partida) -> Vec<String> {
        let ahora = minutos_de(partida.instante());
        let mundo = &mut partida.mundo;
        if !self.sembrado(mundo) {
            return Vec::new();
        }
        let mut notas = Vec::new();
        // Recién sembrado, o lo que quedó de otro círculo.
        let visto = clave(mundo, "br_visto");
        if visto <= 0 || visto as u64 > ahora + 1 {
            for k in mundo
                .claves
                .keys()
                .filter(|k| k.starts_with("br_"))
                .cloned()
                .collect::<Vec<_>>()
            {
                mundo.claves.remove(&k);
            }
            poner(mundo, "br_visto", ahora as i64 + 1);
            poner(mundo, "br_agua", self.agua_al_sembrar as i64);
            return notas;
        }
        // La clave guarda el minuto más uno, para que el cero sea «nunca».
        let mut t = visto as u64 - 1;
        let mut agua = clave(mundo, "br_agua");
        let mut alto = clave(mundo, "br_alto");
        let abierto = clave(mundo, "br_piedra") > 0;
        while t + HORA <= ahora {
            let c = clima(instante_de(t));
            agua += match c.tiempo {
                Tiempo::Alta => self.gotea_alta,
                Tiempo::Gotea => self.gotea,
                Tiempo::Seco => -self.se_seca_en_seco,
                _ => -self.se_seca,
            };
            if agua > self.encharcada {
                let corre = if abierto {
                    self.drena_abierto
                } else {
                    self.drena_mal
                };
                agua = (agua - corre).max(self.encharcada);
            }
            agua = agua.clamp(0, 1000);
            alto += self.crece_con(agua);
            t += HORA;
            // Se acaba la hora de medir de un sábado y nadie midió con el
            // cordel: mide Elin y lo deja en el muro.
            let semana = t / SEMANA;
            if semana < SEMANAS_MAX
                && instante_de(t).dia == Dia::Sabado
                && instante_de(t).hora.0 == self.sabado_hasta
                && clave(mundo, &format!("br_raya_{semana}")) == 0
                && mundo.hechos.contains(&self.cordel)
            {
                // Más uno, para que una raya a ras de suelo no sea «nunca».
                poner(mundo, &format!("br_raya_{semana}"), -(alto as i64 + 1));
                notas
                    .push("En el muro del patio hay una raya nueva, con fecha. Midió Elin.".into());
            }
        }
        poner(mundo, "br_visto", t as i64 + 1);
        poner(mundo, "br_agua", agua as i64);
        poner(mundo, "br_alto", alto as i64);
        notas
    }

    /// Cómo está ahora. Antes de sembrar no hay nada que contar.
    pub fn estado(&self, mundo: &Mundo) -> Option<Estado> {
        if !self.sembrado(mundo) || clave(mundo, "br_visto") <= 0 {
            return None;
        }
        let agua = clave(mundo, "br_agua");
        let alto = clave(mundo, "br_alto");
        let rayas = (0..SEMANAS_MAX as u32)
            .filter_map(|semana| {
                let v = clave(mundo, &format!("br_raya_{semana}"));
                (v != 0).then_some(Raya {
                    semana,
                    alto: v.abs() - 1,
                    sin_ti: v < 0,
                })
            })
            .collect();
        Some(Estado {
            agua,
            tierra: self.tierra_con(agua),
            piedra_apartada: clave(mundo, "br_piedra") > 0,
            alto,
            rayas,
            hojas: (2 + 2 * (alto / 700)).clamp(2, 12) as u8,
        })
    }

    /// Si se está en el patio con el brote sembrado.
    pub fn en_el_patio(&self, partida: &Partida) -> bool {
        partida.mundo.zona.as_deref() == Some(self.zona.as_str()) && self.sembrado(&partida.mundo)
    }

    /// Dónde se hace un cuidado, en px de la hoja.
    pub fn sitio_de(&self, cuidado: Cuidado) -> (f32, f32) {
        let (x, y) = match cuidado {
            // Delante del corro, del lado de la calle.
            Cuidado::Regar => (self.sitio.0, self.sitio.1 + self.corro.1 + 20),
            Cuidado::Piedra => self.piedra,
            Cuidado::Medir => self.tendido,
            Cuidado::Esperar => self.banco,
        };
        (x as f32, y as f32)
    }

    /// El cuidado que se tiene a mano desde un punto de la hoja: el del
    /// sitio más cercano, de los que ahora tocan. No hay lista de la que
    /// elegir: cada cosa se hace donde está.
    pub fn a_mano(&self, partida: &Partida, local: (f32, f32)) -> Option<Cuidado> {
        if partida.mundo.zona.as_deref() != Some(self.zona.as_str()) {
            return None;
        }
        let lejos = |c: Cuidado| {
            let (x, y) = self.sitio_de(c);
            // El cordel vale de punta a punta, no solo por en medio.
            let dx = match c {
                Cuidado::Medir => ((local.0 - x).abs() - MEDIO_CORDEL).max(0.0),
                _ => local.0 - x,
            };
            dx.hypot(local.1 - y)
        };
        // Se riega desde cualquier lado del corro; lo demás tiene su sitio,
        // y va antes.
        let junto_al_corro = {
            let (cx, cy) = (self.sitio.0 as f32, self.sitio.1 as f32);
            let (rx, ry) = (self.corro.0 as f32, self.corro.1 as f32);
            let de = |holgura: f32| {
                ((local.0 - cx) / (rx + holgura)).hypot((local.1 - cy) / (ry + holgura))
            };
            de(self.alcance as f32 * 0.8) <= 1.0
        };
        self.cuidados(partida)
            .into_iter()
            .filter(|c| *c != Cuidado::Regar)
            .map(|c| (c, lejos(c)))
            .filter(|(_, d)| *d <= self.alcance as f32)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(c, _)| c)
            .or_else(|| (junto_al_corro && self.sembrado(&partida.mundo)).then_some(Cuidado::Regar))
    }

    /// Los nudos que tiene el cordel: los de antes y uno por cada sábado
    /// que se midió con él.
    pub fn nudos(&self, mundo: &Mundo) -> usize {
        if !mundo.hechos.contains(&self.cordel) {
            return 0;
        }
        NUDOS_DE_ANTES
            + self
                .estado(mundo)
                .map_or(0, |e| e.rayas.iter().filter(|r| !r.sin_ti).count())
    }

    /// Si cuidarlo ya es costumbre: entonces el narrador lo hace solo
    /// mientras espera al sábado.
    pub fn de_costumbre(&self, mundo: &Mundo) -> bool {
        clave(mundo, "br_cuidados") >= CUIDADOS_DE_COSTUMBRE
    }

    /// El minuto del círculo en que se puede medir la próxima vez, si queda
    /// alguna y no es ya.
    pub fn el_proximo_sabado(&self, partida: &Partida) -> Option<u64> {
        if !partida.mundo.hechos.contains(&self.cordel) || self.se_puede_medir(partida) {
            return None;
        }
        let ahora = minutos_de(partida.instante());
        let fin = partida.guion.semanas as u64 * SEMANA;
        (0..SEMANAS_MAX)
            .map(|s| {
                s * SEMANA + Dia::Sabado.indice() as u64 * DIA + self.sabado_desde as u64 * HORA
            })
            .find(|m| *m > ahora && *m < fin)
    }

    /// Lo que el narrador hace sin que se lo pidan mientras espera, si ya
    /// es costumbre: lo que la tierra pida.
    pub fn cuidar_de_costumbre(&self, partida: &mut Partida) -> Hecho {
        let notas = self.poner_al_dia(partida);
        let pide = self
            .estado(&partida.mundo)
            .filter(|_| self.de_costumbre(&partida.mundo))
            .and_then(|e| match e.tierra {
                Tierra::Seca => Some(Cuidado::Regar),
                Tierra::Encharcada if !e.piedra_apartada => Some(Cuidado::Piedra),
                Tierra::Bien if e.piedra_apartada && e.agua < (self.seca + self.encharcada) / 2 => {
                    Some(Cuidado::Piedra)
                }
                _ => None,
            });
        let mut hecho = pide.map_or(Hecho::default(), |c| self.cuidar(c, partida));
        hecho.notas.splice(0..0, notas);
        hecho
    }

    /// Si ahora se puede medir: sábado, a su hora, con el cordel ya
    /// anudado una vez por Elin, y sin raya de esta semana.
    pub fn se_puede_medir(&self, partida: &Partida) -> bool {
        let ahora = minutos_de(partida.instante());
        let semana = ahora / SEMANA;
        partida.mundo.hechos.contains(&self.cordel)
            && self.hora_de_medir(ahora)
            && semana < SEMANAS_MAX
            && clave(&partida.mundo, &format!("br_raya_{semana}")) == 0
    }

    /// Lo que se ofrece ahora junto al brote, en el orden en que se lee.
    /// La piedra solo se ofrece cuando ya se ha visto la tierra encharcada
    /// (o ya está apartada): antes no hay por qué pensar en ella.
    pub fn cuidados(&self, partida: &Partida) -> Vec<Cuidado> {
        let Some(e) = self.estado(&partida.mundo) else {
            return Vec::new();
        };
        let mut c = Vec::new();
        if self.se_puede_medir(partida) {
            c.push(Cuidado::Medir);
        }
        c.push(Cuidado::Regar);
        if e.piedra_apartada
            || e.tierra == Tierra::Encharcada
            || clave(&partida.mundo, "br_vio_charco") > 0
        {
            c.push(Cuidado::Piedra);
        }
        if self.el_proximo_sabado(partida).is_some() {
            c.push(Cuidado::Esperar);
        }
        c
    }

    /// Cómo se nombra un cuidado ahora.
    pub fn nombre(&self, cuidado: Cuidado, mundo: &Mundo) -> &'static str {
        match cuidado {
            Cuidado::Regar => "Regar el brote",
            Cuidado::Piedra if clave(mundo, "br_piedra") > 0 => "Volver a poner la piedra",
            Cuidado::Piedra => "Apartar una piedra para que corra el agua",
            Cuidado::Medir => "Medir el brote con el cordel",
            Cuidado::Esperar if self.de_costumbre(mundo) => {
                "Esperar al sábado, cuidándolo cada día"
            }
            Cuidado::Esperar => "Sentarte a esperar al sábado",
        }
    }

    /// Lo que se ve de la tierra, en una frase: lo que hay que saber leer.
    pub fn se_ve(&self, mundo: &Mundo) -> String {
        let Some(e) = self.estado(mundo) else {
            return String::new();
        };
        let tierra = match e.tierra {
            Tierra::Seca => "La tierra está clara y suelta: seca.",
            Tierra::Encharcada if e.piedra_apartada => {
                "Hay agua entre las piedras, y corre por donde falta una."
            }
            Tierra::Encharcada => "Hay agua parada entre las piedras.",
            Tierra::Bien if e.agua > (self.seca + self.encharcada) / 2 => {
                "La tierra está oscura: húmeda."
            }
            Tierra::Bien => "La tierra está fresca, ni clara ni oscura.",
        };
        tierra.to_owned()
    }

    /// Hace un cuidado (`Esperar` no: lo lleva el juego, que es quien hace
    /// correr el tiempo a la vista). Antes pone el brote al día.
    pub fn cuidar(&self, cuidado: Cuidado, partida: &mut Partida) -> Hecho {
        let mut hecho = Hecho {
            notas: self.poner_al_dia(partida),
            ..Default::default()
        };
        let Some(e) = self.estado(&partida.mundo) else {
            return hecho;
        };
        if !self.cuidados(partida).contains(&cuidado) {
            return hecho;
        }
        let minutos = match cuidado {
            Cuidado::Regar => {
                if e.tierra == Tierra::Encharcada {
                    hecho.texto =
                        "Ya hay agua parada entre las piedras. Más no le hace falta.".into();
                    return hecho;
                }
                let agua = (e.agua + self.regada).min(1000);
                poner(&mut partida.mundo, "br_agua", agua as i64);
                hecho.texto = match self.tierra_con(agua) {
                    Tierra::Encharcada => {
                        "Lo riegas. El agua se queda entre las piedras: era de más.".into()
                    }
                    _ if e.tierra == Tierra::Seca => {
                        "Lo riegas. La tierra se oscurece y se bebe el agua.".into()
                    }
                    _ => "Lo riegas. La tierra se oscurece.".into(),
                };
                self.regar_min
            }
            Cuidado::Piedra => {
                let apartada = !e.piedra_apartada;
                poner(&mut partida.mundo, "br_piedra", apartada as i64);
                hecho.texto = if apartada {
                    "Apartas una piedra del corro. Por el hueco, el agua encuentra por dónde irse."
                        .into()
                } else {
                    "Vuelves a poner la piedra en su sitio. El corro queda cerrado, como estaba."
                        .into()
                };
                self.piedra_min
            }
            Cuidado::Medir => {
                let semana = minutos_de(partida.instante()) / SEMANA;
                let ultima = e.rayas.last().copied();
                poner(
                    &mut partida.mundo,
                    &format!("br_raya_{semana}"),
                    e.alto as i64 + 1,
                );
                let crecio = e.alto - ultima.map_or(0, |r| r.alto);
                hecho.texto = match ultima {
                    None => format!(
                        "Extiendes el cordel junto al brote. Desde que lo sembraste: {}.",
                        cuanto(crecio)
                    ),
                    Some(r) if r.sin_ti => format!(
                        "Extiendes el cordel. Desde la raya que Elin dejó en el muro: {}.",
                        cuanto(crecio)
                    ),
                    Some(_) => format!(
                        "Extiendes el cordel. Desde el último nudo: {}.",
                        cuanto(crecio)
                    ),
                };
                // Cada sábado dice lo suyo: si creció más o menos que la
                // otra vez, y si hay hojas que no estaban.
                if let [.., a, b] = e.rayas.as_slice() {
                    let antes = b.alto - a.alto;
                    if crecio > antes * 5 / 4 {
                        hecho.texto += " Más que la otra vez.";
                    } else if crecio * 5 / 4 < antes {
                        hecho.texto += " Menos que la otra vez.";
                    }
                }
                let hojas_antes = clave(&partida.mundo, "br_hojas").max(2);
                if i32::from(e.hojas) > hojas_antes {
                    hecho.texto += " Hay hojas que no estaban.";
                }
                poner(&mut partida.mundo, "br_hojas", e.hojas as i64);
                hecho.texto += &format!(
                    " Elin hace el nudo. {}.",
                    nudos_en_letras(self.nudos(&partida.mundo))
                );
                hecho.notas.push(format!(
                    "El brote, desde que se sembró: {}.",
                    cuanto(e.alto)
                ));
                self.medir_min
            }
            Cuidado::Esperar => return hecho,
        };
        hecho.hecho = true;
        if self.tierra_con(clave(&partida.mundo, "br_agua")) == Tierra::Encharcada {
            poner(&mut partida.mundo, "br_vio_charco", 1);
        }
        if cuidado != Cuidado::Medir {
            *partida
                .mundo
                .claves
                .entry("br_cuidados".into())
                .or_insert(0) += 1;
        }
        hecho.sucesos = partida.avanzar(minutos as f64 * 60.0);
        hecho.notas.extend(self.poner_al_dia(partida));
        hecho
    }

    /// Anota que ya se vio el charco: desde entonces se ofrece la piedra.
    pub fn mirar(&self, partida: &mut Partida) {
        if self
            .estado(&partida.mundo)
            .is_some_and(|e| e.tierra == Tierra::Encharcada)
            && clave(&partida.mundo, "br_vio_charco") == 0
        {
            poner(&mut partida.mundo, "br_vio_charco", 1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::guion;

    const RON: &str = include_str!("../../../assets/progresion/brote.ron");
    const CIRCULO_6: &str = include_str!("../../../assets/guion/circulo_6.ron");

    fn brote() -> Brote {
        Brote::leer(RON).unwrap()
    }

    fn partida() -> Partida {
        Partida::nueva(guion::leer(CIRCULO_6).unwrap(), Mundo::default(), 7)
    }

    fn sembrada() -> (Brote, Partida) {
        let b = brote();
        let mut p = partida();
        p.mundo.hechos.insert(b.sembrado.clone());
        p.mundo.hechos.insert(b.cordel.clone());
        b.poner_al_dia(&mut p);
        (b, p)
    }

    fn pasan_dias(b: &Brote, p: &mut Partida, dias: f64) -> Vec<String> {
        p.avanzar(dias * 86_400.0);
        b.poner_al_dia(p)
    }

    #[test]
    fn el_brote_no_inventa_hechos() {
        let b = brote();
        let g = guion::leer(CIRCULO_6).unwrap();
        // Lo que lo siembra y el cordel son cosas que el guion ya trae.
        assert!(g.descubrimientos.iter().any(|d| d.id == b.sembrado));
        assert!(g.escenas.iter().any(|e| e.id == b.cordel));
        // Y está donde el guion lo pone.
        assert!(
            g.descubrimientos
                .iter()
                .any(|d| d.id == b.sembrado && d.zona == b.zona)
        );
        // Cuidarlo no marca nada del guion.
        let (b, mut p) = sembrada();
        let antes = p.mundo.hechos.clone();
        b.cuidar(Cuidado::Regar, &mut p);
        b.cuidar(Cuidado::Piedra, &mut p);
        assert_eq!(p.mundo.hechos, antes);
        assert!(p.mundo.fichas.is_empty());
    }

    #[test]
    fn antes_de_sembrar_no_hay_nada_que_cuidar() {
        let b = brote();
        let mut p = partida();
        assert!(b.poner_al_dia(&mut p).is_empty());
        assert!(b.estado(&p.mundo).is_none());
        assert!(b.cuidados(&p).is_empty());
        assert!(!b.cuidar(Cuidado::Regar, &mut p).hecho);
        assert!(p.mundo.claves.keys().all(|k| !k.starts_with("br_")));
    }

    #[test]
    fn nunca_se_muere_y_siempre_crece_algo() {
        // Sin tocarlo en todo el círculo: crece, poco.
        let (b, mut p) = sembrada();
        let mut antes = 0;
        for _ in 0..40 {
            pasan_dias(&b, &mut p, 1.0);
            let e = b.estado(&p.mundo).unwrap();
            assert!(e.alto > antes);
            assert!((0..=1000).contains(&e.agua));
            antes = e.alto;
        }
    }

    #[test]
    fn cuidarlo_bien_se_nota_en_lo_que_crece() {
        let (b, mut dejado) = sembrada();
        let (_, mut cuidado) = sembrada();
        for _ in 0..28 {
            pasan_dias(&b, &mut dejado, 1.0);
            pasan_dias(&b, &mut cuidado, 1.0);
            // Quien lo cuida lee la tierra y hace lo que pide.
            let e = b.estado(&cuidado.mundo).unwrap();
            match e.tierra {
                Tierra::Seca => {
                    assert!(b.cuidar(Cuidado::Regar, &mut cuidado).hecho);
                }
                Tierra::Encharcada if !e.piedra_apartada => {
                    assert!(b.cuidar(Cuidado::Piedra, &mut cuidado).hecho);
                }
                Tierra::Bien if e.piedra_apartada => {
                    b.cuidar(Cuidado::Piedra, &mut cuidado);
                }
                _ => {}
            }
        }
        let (d, c) = (
            b.estado(&dejado.mundo).unwrap().alto,
            b.estado(&cuidado.mundo).unwrap().alto,
        );
        assert!(c as f32 > d as f32 * 1.25, "cuidado {c}, dejado {d}");
        // Y las dos cosas pasan en un círculo: se seca y se encharca.
        let (_, mut p) = sembrada();
        let (mut seca, mut charco) = (false, false);
        for _ in 0..(6 * 7 * 4) {
            pasan_dias(&b, &mut p, 0.25);
            match b.estado(&p.mundo).unwrap().tierra {
                Tierra::Seca => seca = true,
                Tierra::Encharcada => charco = true,
                Tierra::Bien => {}
            }
        }
        assert!(seca && charco, "seca {seca}, charco {charco}");
    }

    #[test]
    fn regar_de_mas_encharca_y_la_piedra_lo_arregla() {
        let (b, mut p) = sembrada();
        assert_eq!(b.cuidados(&p), vec![Cuidado::Regar, Cuidado::Esperar]);
        let primera = b.cuidar(Cuidado::Regar, &mut p);
        assert!(primera.hecho && primera.texto.contains("era de más"));
        assert_eq!(b.estado(&p.mundo).unwrap().tierra, Tierra::Encharcada);
        // Ya encharcado, regar otra vez no hace nada y no cuesta tiempo.
        let minuto = minutos_de(p.instante());
        let otra = b.cuidar(Cuidado::Regar, &mut p);
        assert!(!otra.hecho && !otra.texto.is_empty());
        assert_eq!(minutos_de(p.instante()), minuto);
        // Ahora se ofrece la piedra, y con ella apartada el agua corre.
        assert!(b.cuidados(&p).contains(&Cuidado::Piedra));
        let mut cerrado = p.clone();
        assert!(b.cuidar(Cuidado::Piedra, &mut p).hecho);
        assert!(b.estado(&p.mundo).unwrap().piedra_apartada);
        assert_eq!(
            b.nombre(Cuidado::Piedra, &p.mundo),
            "Volver a poner la piedra"
        );
        pasan_dias(&b, &mut p, 0.4);
        pasan_dias(&b, &mut cerrado, 0.4);
        assert!(b.estado(&p.mundo).unwrap().agua < b.estado(&cerrado.mundo).unwrap().agua);
        // La piedra se sigue ofreciendo para volver a ponerla.
        assert!(b.cuidados(&p).contains(&Cuidado::Piedra));
    }

    #[test]
    fn los_sabados_se_mide_y_si_no_estas_mide_elin() {
        let (b, mut p) = sembrada();
        // Lunes: no se mide.
        assert!(!b.se_puede_medir(&p));
        // Sábado a las diez.
        p.avanzar((5.0 * 24.0 + 3.0) * 3600.0);
        b.poner_al_dia(&mut p);
        assert_eq!(p.instante().dia, Dia::Sabado);
        assert!(b.se_puede_medir(&p));
        assert_eq!(b.cuidados(&p)[0], Cuidado::Medir);
        let h = b.cuidar(Cuidado::Medir, &mut p);
        assert!(h.hecho && h.texto.contains("Desde que lo sembraste"));
        // Una vez por sábado.
        assert!(!b.se_puede_medir(&p));
        let rayas = b.estado(&p.mundo).unwrap().rayas;
        assert_eq!(rayas.len(), 1);
        assert!(!rayas[0].sin_ti && rayas[0].semana == 0);
        // El sábado siguiente no va: la raya es de Elin, y se anota.
        let notas = pasan_dias(&b, &mut p, 7.5);
        assert!(notas.iter().any(|n| n.contains("Midió Elin")));
        let rayas = b.estado(&p.mundo).unwrap().rayas;
        assert_eq!(rayas.len(), 2);
        assert!(rayas[1].sin_ti && rayas[1].alto > rayas[0].alto);
        // Y el otro sí: se compara con la última raya, sea de quien sea.
        p.avanzar(6.0 * 86_400.0);
        b.poner_al_dia(&mut p);
        while !b.se_puede_medir(&p) {
            p.avanzar(3600.0);
            b.poner_al_dia(&mut p);
        }
        let h = b.cuidar(Cuidado::Medir, &mut p);
        assert!(h.texto.contains("raya que Elin dejó en el muro"));
        assert_eq!(b.nudos(&p.mundo), 20);
        assert!(h.texto.contains("Elin hace el nudo. Veinte."));
        assert_eq!(b.estado(&p.mundo).unwrap().rayas.len(), 3);
    }

    #[test]
    fn sin_cordel_no_hay_rayas() {
        let b = brote();
        let mut p = partida();
        p.mundo.hechos.insert(b.sembrado.clone());
        b.poner_al_dia(&mut p);
        let notas = pasan_dias(&b, &mut p, 14.0);
        assert!(notas.is_empty());
        assert!(b.estado(&p.mundo).unwrap().rayas.is_empty());
        assert!(!b.cuidados(&p).contains(&Cuidado::Medir));
    }

    #[test]
    fn retomar_la_partida_no_cambia_el_brote() {
        // Ponerlo al día de una vez o a trozos da lo mismo.
        let (b, mut de_una) = sembrada();
        let (_, mut a_trozos) = sembrada();
        pasan_dias(&b, &mut de_una, 9.0);
        for _ in 0..36 {
            pasan_dias(&b, &mut a_trozos, 0.25);
        }
        assert_eq!(b.estado(&de_una.mundo), b.estado(&a_trozos.mundo));
        // Y ponerlo al día dos veces seguidas no lo mueve.
        let antes = b.estado(&de_una.mundo);
        b.poner_al_dia(&mut de_una);
        assert_eq!(b.estado(&de_una.mundo), antes);
    }

    #[test]
    fn lo_que_crece_se_dice_con_la_mano_y_salen_hojas() {
        assert_eq!(cuanto(0), "nada que se vea");
        assert_eq!(cuanto(1000), "un dedo");
        assert_eq!(cuanto(5000), "cinco dedos");
        let (b, mut p) = sembrada();
        assert_eq!(b.estado(&p.mundo).unwrap().hojas, 2);
        pasan_dias(&b, &mut p, 30.0);
        let e = b.estado(&p.mundo).unwrap();
        assert!(e.hojas > 2 && e.hojas <= 12);
        assert!(!b.se_ve(&p.mundo).is_empty());
    }

    #[test]
    fn cada_cosa_se_hace_donde_esta() {
        let (b, mut p) = sembrada();
        let en = |b: &Brote, c| b.sitio_de(c);
        // Fuera del patio no hay nada a mano, aunque los números casen.
        assert_eq!(b.a_mano(&p, en(&b, Cuidado::Regar)), None);
        p.mover_a(Some("patio_del_viajero"));
        assert_eq!(b.a_mano(&p, en(&b, Cuidado::Regar)), Some(Cuidado::Regar));
        // En el banco se espera; lejos de todo, nada.
        assert_eq!(
            b.a_mano(&p, en(&b, Cuidado::Esperar)),
            Some(Cuidado::Esperar)
        );
        assert_eq!(b.a_mano(&p, (1260.0, 660.0)), None);
        // La piedra, cuando ya se vio el agua parada.
        assert_ne!(b.a_mano(&p, en(&b, Cuidado::Piedra)), Some(Cuidado::Piedra));
        b.cuidar(Cuidado::Regar, &mut p);
        assert_eq!(b.a_mano(&p, en(&b, Cuidado::Piedra)), Some(Cuidado::Piedra));
    }

    #[test]
    fn se_espera_al_sabado_y_de_costumbre_se_cuida_solo() {
        let (b, mut p) = sembrada();
        let sabado = b.el_proximo_sabado(&p).unwrap();
        assert_eq!(instante_de(sabado).dia, Dia::Sabado);
        assert_eq!(instante_de(sabado).hora, (8, 0));
        // Sin costumbre no hace nada solo.
        p.mundo.claves.insert("br_agua".into(), 0);
        assert!(!b.cuidar_de_costumbre(&mut p).hecho);
        // Tras cuidarlo tres veces a mano, sí: lo que la tierra pida.
        p.mundo.claves.insert("br_cuidados".into(), 3);
        assert!(b.de_costumbre(&p.mundo));
        assert!(b.cuidar_de_costumbre(&mut p).hecho);
        assert_eq!(b.estado(&p.mundo).unwrap().tierra, Tierra::Bien);
        // Y con la tierra bien, nada.
        assert!(!b.cuidar_de_costumbre(&mut p).hecho);
        // A la hora de medir no hay por qué esperar.
        let faltan = sabado - minutos_de(p.instante());
        p.avanzar(faltan as f64 * 60.0);
        b.poner_al_dia(&mut p);
        assert!(b.se_puede_medir(&p));
        assert_eq!(b.el_proximo_sabado(&p), None);
        // Cuando ya no quedan sábados, tampoco se ofrece.
        p.avanzar(6.0 * 7.0 * 86_400.0);
        assert_eq!(b.el_proximo_sabado(&p), None);
    }

    #[test]
    fn una_semana_bien_cuidada_es_un_dedo_y_no_mucho_mas() {
        // «No va a haber crecido mucho.»
        let b = brote();
        let semana = b.crece_bien * 24 * 7;
        assert_eq!(cuanto(semana), "un dedo");
        assert!(cuanto(b.crece_mal * 24 * 7) != "nada que se vea");
    }
}
