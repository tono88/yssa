//! La partida de un círculo: el guion puesto a correr sobre el reloj del Valle.
//!
//! El reloj no se detiene nunca y las cinco actividades se cruzan. Los eventos
//! se abren a su hora, con o sin el jugador; si llega al lugar dentro de la
//! ventana, los atiende; si no, pasan sin él y dejan una nota. Nada se elige en
//! un menú: todo depende de dónde está, a qué hora y qué hizo.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::guion::{Cond, Descubrimiento, Efecto, Evento, Guion, Instante, Linea, TipoFallo};

pub use crate::guion::Mundo;

const SEGUNDOS_POR_MINUTO: f64 = 60.0;
const MINUTOS_POR_SEMANA: u64 = 7 * 24 * 60;
/// La marca que deja un lugar donde sentarse a dejar pasar el tiempo.
pub const PASAR_EL_TIEMPO: &str = "pasar_el_tiempo";
/// Lugares de escena que no exigen estar en una zona concreta.
const LUGARES_SIN_ZONA: [&str; 3] = ["mapa", "cualquiera", "sala"];

/// Algo que acaba de ocurrir y que el juego debe mostrar.
#[derive(Debug, Clone, PartialEq)]
pub enum Suceso {
    /// Se abrió un evento: llega su aviso al margen del mapa.
    Aviso {
        evento: String,
    },
    /// El jugador llegó a tiempo.
    Atendido {
        evento: String,
        escena: Option<String>,
    },
    /// El evento pasó sin el jugador.
    Perdido {
        evento: String,
    },
    /// Una escena ocurre alrededor del jugador.
    Escena {
        escena: String,
    },
    Descubrimiento {
        id: String,
    },
    FichaNueva {
        ficha: String,
    },
    /// El jugador se sentó y el reloj corrió hasta el siguiente evento.
    TiempoPasado {
        minutos: u64,
    },
    /// Tiene las fichas que abren el siguiente círculo.
    LlaveLista,
    /// El jugador ató dos fichas que encajan.
    Atadas {
        a: String,
        b: String,
        /// Lo que el narrador escribe al atarlas, si el guion lo trae.
        deduce: Option<String>,
    },
    /// Lo intentó con dos que no encajan (o que ya estaban atadas).
    NoEncajan {
        a: String,
        b: String,
        tipo: TipoFallo,
        /// La respuesta que orienta, sin decir qué ficha es.
        linea: Option<Linea>,
    },
    /// Alguien releyó la ficha que el narrador llevaba a la vista: ya es prueba.
    Releida {
        relectura: String,
    },
    /// Se la enseñó a quien no era: contesta su línea y no cambia nada.
    NoEsParaMi {
        quien: String,
    },
    SemanaCerrada(Balance),
}

/// Lo que pasó sin ti: se guarda para el balance y para el cuaderno.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Nota {
    pub cuando: Instante,
    pub evento: String,
    /// Quién lo cuenta; vacío si el guion no trae nota para este evento.
    pub quien: String,
    pub texto: String,
}

/// Balance de consecuencias al cerrar la semana.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Balance {
    /// Semana que se cierra, contada desde el inicio del círculo.
    pub semana: u32,
    pub atendidos: Vec<String>,
    pub perdidos: Vec<String>,
    pub fichas_nuevas: Vec<String>,
    pub promesas_cumplidas: Vec<String>,
    pub promesas_pendientes: Vec<String>,
    /// Cuánto cambió cada clave de estado durante la semana.
    pub cambios: Vec<(String, i32)>,
    /// Cuánto cambió cada vínculo durante la semana.
    pub vinculos: Vec<(String, i32)>,
    pub notas: Vec<Nota>,
}

/// Una partida en curso, tal como se guarda: todo lo que cambia al jugar y
/// nada del guion, que ya va dentro del juego. Los eventos van por su id y no
/// por su puesto en la lista, para que añadir uno al guion no descoloque las
/// partidas que ya existen.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PartidaGuardada {
    pub circulo: u8,
    semanas: u32,
    segundos: f64,
    minuto: u64,
    mundo: Mundo,
    notas: Vec<Nota>,
    /// Eventos con la ventana abierta y el minuto en que se cierra.
    abiertos: Vec<(String, u64)>,
    ultima_semana: BTreeMap<String, u32>,
    llave_avisada: bool,
    negativas: HashSet<(String, u64)>,
    orden_fichas: Vec<String>,
    fallos_dados: HashMap<TipoFallo, usize>,
    semana: Balance,
    claves_al_abrir: HashMap<String, i32>,
    vinculos_al_abrir: HashMap<String, i32>,
}

impl PartidaGuardada {
    /// El mundo tal como se guardó: de él sale el guion con el que seguir.
    pub fn mundo(&self) -> &Mundo {
        &self.mundo
    }

    /// La semana del círculo en que se quedó, desde 1.
    pub fn semana_en_curso(&self) -> u64 {
        (self.segundos.max(0.0) / (7.0 * 86_400.0)) as u64 + 1
    }
}

#[derive(Debug, Clone)]
struct Abierto {
    indice: usize,
    /// Minuto del círculo en que se cierra la ventana.
    vence: u64,
}

#[derive(Debug, Clone)]
pub struct Partida {
    pub guion: Guion,
    pub mundo: Mundo,
    /// Segundos del Valle transcurridos en este círculo.
    pub segundos: f64,
    /// Todas las notas de lo que pasó sin el jugador.
    pub notas: Vec<Nota>,
    minuto: u64,
    abiertos: Vec<Abierto>,
    /// Última semana en que se disparó cada evento semanal.
    ultima_semana: HashMap<usize, u32>,
    llave_avisada: bool,
    /// A quién se le enseñó ya una ficha que no era para él, y qué día.
    negativas: HashSet<(String, u64)>,
    /// Las fichas en el orden en que entraron al cuaderno.
    orden_fichas: Vec<String>,
    /// Cuántas veces se ha fallado de cada manera, para rotar las respuestas.
    fallos_dados: HashMap<TipoFallo, usize>,
    // Acumulado de la semana en curso, para el balance.
    semana: Balance,
    claves_al_abrir: HashMap<String, i32>,
    vinculos_al_abrir: HashMap<String, i32>,
}

impl Partida {
    /// Empieza el círculo un lunes a la hora dada.
    pub fn nueva(guion: Guion, mundo: Mundo, hora_inicial: u8) -> Partida {
        let minuto = hora_inicial.min(23) as u64 * 60;
        let mut p = Partida {
            claves_al_abrir: mundo.claves.clone(),
            vinculos_al_abrir: mundo.vinculos.clone(),
            guion,
            mundo,
            segundos: minuto as f64 * SEGUNDOS_POR_MINUTO,
            notas: Vec::new(),
            minuto,
            abiertos: Vec::new(),
            ultima_semana: HashMap::new(),
            llave_avisada: false,
            negativas: HashSet::new(),
            orden_fichas: Vec::new(),
            fallos_dados: HashMap::new(),
            semana: Balance::default(),
        };
        p.poner_a_lapiz();
        p.mundo.instante = Some(p.instante());
        p
    }

    /// Empieza el círculo siguiente con el mundo tal como quedó: el
    /// cuaderno, los saberes, los vínculos y todo lo hecho viajan con el
    /// narrador; el calendario empieza de nuevo, un lunes.
    pub fn pasar_a(self, mut siguiente: Guion) -> Partida {
        siguiente.heredar(&self.guion, &self.mundo);
        let mut mundo = self.mundo;
        mundo.en_la_mano = None;
        mundo.quieto_segundos = 0.0;
        mundo.cerca.clear();
        // En ningún sitio todavía: si el círculo empieza donde acabó el
        // otro, hay que llegar para que empiece lo que espera a que llegues.
        mundo.zona = None;
        Partida::nueva(siguiente, mundo, 7)
    }

    /// Si el círculo siguiente ya está abierto y toca pasar a él.
    pub fn abrio_el_siguiente(&self) -> bool {
        self.mundo.circulo_abierto > self.guion.circulo
    }

    /// La partida tal como está, lista para escribirla.
    pub fn guardar(&self) -> PartidaGuardada {
        let id = |i: usize| self.guion.eventos[i].id.clone();
        PartidaGuardada {
            circulo: self.guion.circulo,
            semanas: self.guion.semanas,
            segundos: self.segundos,
            minuto: self.minuto,
            mundo: self.mundo.clone(),
            notas: self.notas.clone(),
            abiertos: self
                .abiertos
                .iter()
                .map(|a| (id(a.indice), a.vence))
                .collect(),
            ultima_semana: self
                .ultima_semana
                .iter()
                .map(|(i, semana)| (id(*i), *semana))
                .collect(),
            llave_avisada: self.llave_avisada,
            negativas: self.negativas.clone(),
            orden_fichas: self.orden_fichas.clone(),
            fallos_dados: self.fallos_dados.clone(),
            semana: self.semana.clone(),
            claves_al_abrir: self.claves_al_abrir.clone(),
            vinculos_al_abrir: self.vinculos_al_abrir.clone(),
        }
    }

    /// Sigue una partida guardada con el guion de hoy. Lo que el guion ya no
    /// tenga (un evento que se quitó) se deja caer sin ruido; lo que no se
    /// puede seguir se devuelve como error, sin tocar nada.
    pub fn retomar(guion: Guion, g: PartidaGuardada) -> Result<Partida, String> {
        if g.circulo != guion.circulo {
            return Err(format!(
                "la partida es del círculo {} y el guion, del {}",
                g.circulo, guion.circulo
            ));
        }
        if !g.segundos.is_finite() || g.segundos < 0.0 {
            return Err("el reloj de la partida no es un número".into());
        }
        let indice = |id: &str| guion.eventos.iter().position(|e| e.id == id);
        let abiertos = g
            .abiertos
            .iter()
            .filter_map(|(id, vence)| {
                Some(Abierto {
                    indice: indice(id)?,
                    vence: *vence,
                })
            })
            .collect();
        let ultima_semana = g
            .ultima_semana
            .iter()
            .filter_map(|(id, semana)| Some((indice(id)?, *semana)))
            .collect();
        let mut p = Partida {
            notas: g.notas,
            segundos: g.segundos,
            minuto: g.minuto,
            abiertos,
            ultima_semana,
            llave_avisada: g.llave_avisada,
            negativas: g.negativas,
            orden_fichas: g.orden_fichas,
            fallos_dados: g.fallos_dados,
            semana: g.semana,
            claves_al_abrir: g.claves_al_abrir,
            vinculos_al_abrir: g.vinculos_al_abrir,
            mundo: g.mundo,
            guion,
        };
        // Las semanas de más que ya se vivieron cuentan.
        p.guion.semanas = p.guion.semanas.max(g.semanas);
        let semana = p.instante().semana;
        p.guion.que_vuelva_lo_que_abre(&p.mundo, semana);
        p.poner_a_lapiz();
        p.mundo.instante = Some(p.instante());
        Ok(p)
    }

    /// La literatura entra a lápiz, salvo la que ya se releyó antes.
    fn poner_a_lapiz(&mut self) {
        let a_lapiz: Vec<String> = self
            .guion
            .de_literatura()
            .filter(|f| !self.mundo.releidas.contains_key(*f))
            .map(str::to_owned)
            .collect();
        self.mundo.a_lapiz.extend(a_lapiz);
    }

    pub fn instante(&self) -> Instante {
        Instante::desde_segundos(self.minuto as f64 * SEGUNDOS_POR_MINUTO)
    }

    /// El instante para enseñar: al acabar el tramo se queda en su último
    /// minuto (domingo, 23:59 de la última semana) en vez de abrir otra.
    pub fn instante_visible(&self) -> Instante {
        let fin = (self.guion.semanas as u64 * MINUTOS_POR_SEMANA).saturating_sub(1);
        Instante::desde_segundos(self.minuto.min(fin) as f64 * SEGUNDOS_POR_MINUTO)
    }

    /// El círculo dura las semanas que dice el guion.
    pub fn terminada(&self) -> bool {
        self.minuto >= self.guion.semanas as u64 * MINUTOS_POR_SEMANA
    }

    /// Eventos con la ventana abierta y los minutos que le quedan a cada uno.
    pub fn eventos_abiertos(&self) -> impl Iterator<Item = (&Evento, u64)> {
        self.abiertos.iter().map(|a| {
            (
                &self.guion.eventos[a.indice],
                a.vence.saturating_sub(self.minuto),
            )
        })
    }

    /// Avanza el reloj del Valle. El tiempo nunca retrocede.
    pub fn avanzar(&mut self, segundos_valle: f64) -> Vec<Suceso> {
        let mut sucesos = Vec::new();
        if !segundos_valle.is_finite() || segundos_valle <= 0.0 {
            return sucesos;
        }
        if self.terminada() {
            return sucesos;
        }
        // El tramo acaba en su última semana: el tiempo que sobra no cuenta,
        // para que el reloj no enseñe una «semana 7 de 6».
        let fin = self.guion.semanas as u64 * MINUTOS_POR_SEMANA;
        self.segundos = (self.segundos + segundos_valle).min(fin as f64 * SEGUNDOS_POR_MINUTO);
        let hasta = (self.segundos / SEGUNDOS_POR_MINUTO).floor() as u64;
        while self.minuto < hasta {
            self.tic(&mut sucesos);
        }
        sucesos
    }

    /// El jugador cambió de zona (o salió de todas, con `None`).
    pub fn mover_a(&mut self, zona: Option<&str>) -> Vec<Suceso> {
        let mut sucesos = Vec::new();
        self.mundo.zona = zona.map(str::to_owned);
        self.reaccionar(&mut sucesos);
        sucesos
    }

    /// El jugador hizo algo en el mundo (`conto_sillas`, `subio_las_terrazas`…).
    pub fn hacer(&mut self, accion: &str) -> Vec<Suceso> {
        let mut sucesos = Vec::new();
        self.mundo.hechos.insert(accion.to_owned());
        self.reaccionar(&mut sucesos);
        sucesos
    }

    /// Descubrimientos al alcance en la zona actual. Primero lo que se hace
    /// una vez; después los asientos, que no se gastan y taparían lo demás;
    /// y al final lo que acaba la historia.
    pub fn al_alcance(&self) -> Vec<&str> {
        let Some(zona) = self.mundo.zona.as_deref() else {
            return Vec::new();
        };
        self.al_alcance_en(zona)
    }

    /// Lo mismo, si se estuviera en esa zona.
    pub fn al_alcance_en(&self, zona: &str) -> Vec<&str> {
        let hora = self.instante().hora.0;
        let mut a_mano: Vec<&Descubrimiento> = self
            .guion
            .descubrimientos
            .iter()
            .filter(|d| d.zona == zona)
            .filter(|d| es_asiento(&d.efectos) || !self.mundo.hechos.contains(&d.id))
            .filter(|d| d.requiere.se_cumple(&self.mundo, &self.guion.llave))
            .filter(|d| !es_asiento(&d.efectos) || a_su_hora(&d.que, hora))
            // Lo que empieza diciendo que es de noche se hace de noche.
            .filter(|d| !d.que.starts_with("De noche") || a_su_hora(&d.que, hora))
            .collect();
        // Y al mercado se va, o se compra algo, cuando hay mercado.
        a_mano.retain(|d| !es_de_mercado(&d.que) || HORAS_DE_MERCADO.contains(&hora));
        a_mano.sort_by_key(|d| (self.es_un_final(&d.id), es_asiento(&d.efectos)));
        a_mano.into_iter().map(|d| d.id.as_str()).collect()
    }

    /// Si hacer eso lleva derecho a un final: de ahí no se vuelve.
    pub fn es_un_final(&self, id: &str) -> bool {
        self.guion.escenas.iter().any(|e| {
            e.cuando == Cond::Hizo(id.to_owned())
                && e.efectos
                    .iter()
                    .any(|x| matches!(x, Efecto::Marcar(m) if m.starts_with("final_")))
        })
    }

    /// Deja correr un rato sin hacer nada. Si quedarse quieto lleva a un
    /// final y todavía hay otra cosa que hacer aquí, el silencio cuenta más
    /// despacio: es una decisión, y hay que poder pensarla.
    pub fn quedarse_quieto(&mut self, segundos: f32) {
        let paso = if self.la_quietud_acaba_aqui() {
            segundos / 3.0
        } else {
            segundos
        };
        self.mundo.quieto_segundos += paso;
    }

    fn la_quietud_acaba_aqui(&self) -> bool {
        let mut finales = self.guion.escenas.iter().filter(|e| {
            !self.mundo.hechos.contains(&e.id)
                && self.mundo.zona.as_deref() == Some(e.lugar.as_str())
                && e.efectos
                    .iter()
                    .any(|x| matches!(x, Efecto::Marcar(m) if m.starts_with("final_")))
                && !e.cuando.se_cumple(&self.mundo, &self.guion.llave)
        });
        finales.any(|e| {
            let mut quieto = self.mundo.clone();
            quieto.quieto_segundos = f32::MAX;
            e.cuando.se_cumple(&quieto, &self.guion.llave)
        }) && !self.al_alcance().is_empty()
    }

    /// Si quien está quieto lo está haciendo porque la historia se lo pide:
    /// la quietud es lo que da, o ya ha dado, una escena de aquí o algo que
    /// hacer.
    pub fn la_quietud_lleva_a_algo(&self) -> bool {
        if self.mundo.quieto_segundos <= 0.0 {
            return false;
        }
        let zona = self.mundo.zona.as_deref();
        let (mut quieto, mut inquieto) = (self.mundo.clone(), self.mundo.clone());
        quieto.quieto_segundos = f32::MAX;
        inquieto.quieto_segundos = 0.0;
        let lo_da_la_quietud = |c: &Cond| {
            c.se_cumple(&quieto, &self.guion.llave) && !c.se_cumple(&inquieto, &self.guion.llave)
        };
        self.guion.escenas.iter().any(|e| {
            !self.mundo.hechos.contains(&e.id)
                && (LUGARES_SIN_ZONA.contains(&e.lugar.as_str()) || zona == Some(e.lugar.as_str()))
                && lo_da_la_quietud(&e.cuando)
        }) || self.guion.descubrimientos.iter().any(|d| {
            !self.mundo.hechos.contains(&d.id)
                && zona == Some(d.zona.as_str())
                && lo_da_la_quietud(&d.requiere)
        })
    }

    /// El jugador se acerca a mirar un descubrimiento que está a su alcance.
    pub fn explorar(&mut self, id: &str) -> Vec<Suceso> {
        let mut sucesos = Vec::new();
        if !self.al_alcance().contains(&id) {
            return sucesos;
        }
        let Some(d) = self.guion.descubrimientos.iter().find(|d| d.id == id) else {
            return sucesos;
        };
        let (mut efectos, ficha) = (d.efectos.clone(), d.da_ficha.clone());
        let sentado = es_asiento(&efectos).then(|| lo_que_dura(&d.que, self.instante().hora));
        efectos.retain(|e| !matches!(e, Efecto::Marcar(m) if m == PASAR_EL_TIEMPO));
        self.mundo.hechos.insert(id.to_owned());
        sucesos.push(Suceso::Descubrimiento { id: id.to_owned() });
        if let Some(f) = ficha {
            self.dar_ficha(&f, &mut sucesos);
        }
        self.aplicar(&efectos, &mut sucesos);
        if let Some(minutos) = sentado {
            self.pasar_el_tiempo(minutos, &mut sucesos);
        }
        self.reaccionar(&mut sucesos);
        sucesos
    }

    /// El jugador ata dos fichas del cuaderno. Solo encajan las que el guion
    /// enlaza con `une_con`; atar las de la llave es lo que la deja lista.
    pub fn atar(&mut self, a: &str, b: &str) -> Vec<Suceso> {
        let mut sucesos = Vec::new();
        let las_tiene = self.mundo.fichas.contains(a) && self.mundo.fichas.contains(b);
        if !las_tiene || !self.guion.se_pueden_atar(a, b) || self.mundo.estan_atadas(a, b) {
            let tipo = self.guion.por_que_no(a, b, &self.mundo);
            let veces = self.fallos_dados.entry(tipo).or_insert(0);
            let linea = self
                .guion
                .fallos
                .iter()
                .find(|f| f.tipo == tipo)
                .filter(|f| !f.lineas.is_empty())
                .map(|f| f.lineas[*veces % f.lineas.len()].clone());
            *veces += 1;
            sucesos.push(Suceso::NoEncajan {
                a: a.to_owned(),
                b: b.to_owned(),
                tipo,
                linea,
            });
            return sucesos;
        }
        self.mundo.ataduras.insert(Mundo::par(a, b));
        sucesos.push(Suceso::Atadas {
            a: a.to_owned(),
            b: b.to_owned(),
            deduce: self.guion.enlace(a, b).map(|e| e.deduce.clone()),
        });
        self.reaccionar(&mut sucesos);
        sucesos
    }

    // --- por dentro -------------------------------------------------------

    /// Un minuto del Valle.
    fn tic(&mut self, sucesos: &mut Vec<Suceso>) {
        self.minuto += 1;
        if self.segundos < self.minuto as f64 * SEGUNDOS_POR_MINUTO {
            self.segundos = self.minuto as f64 * SEGUNDOS_POR_MINUTO;
        }
        let ahora = self.instante();
        self.mundo.instante = Some(ahora);

        if self.minuto.is_multiple_of(MINUTOS_POR_SEMANA) {
            self.cerrar_semana(ahora.semana.saturating_sub(1), sucesos);
            self.guion.que_vuelva_lo_que_abre(&self.mundo, ahora.semana);
        }
        self.abrir_eventos(ahora, sucesos);
        self.reaccionar(sucesos);
        self.vencer_eventos(ahora, sucesos);
    }

    fn abrir_eventos(&mut self, ahora: Instante, sucesos: &mut Vec<Suceso>) {
        for i in 0..self.guion.eventos.len() {
            let e = &self.guion.eventos[i];
            let semanal = matches!(e.disparador, Cond::CadaSemana { .. });
            let ya = if semanal {
                self.ultima_semana.get(&i) == Some(&ahora.semana)
            } else {
                self.mundo.hechos.contains(&e.id)
            };
            if ya || !e.disparador.se_cumple(&self.mundo, &self.guion.llave) {
                continue;
            }
            let id = e.id.clone();
            let vence = self.minuto + e.ventana_min as u64;
            self.ultima_semana.insert(i, ahora.semana);
            self.mundo.hechos.insert(id.clone());
            self.abiertos.push(Abierto { indice: i, vence });
            sucesos.push(Suceso::Aviso { evento: id });
        }
    }

    fn vencer_eventos(&mut self, ahora: Instante, sucesos: &mut Vec<Suceso>) {
        let minuto = self.minuto;
        let (vencidos, siguen): (Vec<_>, Vec<_>) =
            self.abiertos.drain(..).partition(|a| a.vence <= minuto);
        self.abiertos = siguen;
        for a in vencidos {
            let e = &self.guion.eventos[a.indice];
            let (id, efectos) = (e.id.clone(), e.si_no_atiendes.clone());
            // La nota es la voz de un personaje: la variante que toca según las
            // veces que ya se perdió; la última se queda fija.
            let veces = self.notas.iter().filter(|n| n.evento == id).count();
            let linea = e
                .sin_ti
                .get(veces.min(e.sin_ti.len().saturating_sub(1)))
                .or(e.aviso.as_ref());
            let nota = Nota {
                cuando: ahora,
                evento: id.clone(),
                quien: linea.map(|l| l.quien.clone()).unwrap_or_default(),
                texto: linea.map(|l| l.texto.clone()).unwrap_or_default(),
            };
            self.notas.push(nota.clone());
            self.semana.notas.push(nota);
            self.semana.perdidos.push(id.clone());
            sucesos.push(Suceso::Perdido { evento: id });
            self.aplicar(&efectos, sucesos);
        }
    }

    /// Todo lo que se dispara por el estado del mundo, sin que pase el tiempo:
    /// atender eventos abiertos, escenas que se cumplen y la llave del círculo.
    fn reaccionar(&mut self, sucesos: &mut Vec<Suceso>) {
        // Se repite mientras algo cambie: una escena puede cumplir otra.
        for _ in 0..16 {
            let mut cambio = false;

            if let Some(zona) = self.mundo.zona.clone() {
                let (aqui, siguen): (Vec<_>, Vec<_>) = self
                    .abiertos
                    .drain(..)
                    .partition(|a| esta_en(&zona, &self.guion.eventos[a.indice].lugar));
                self.abiertos = siguen;
                for a in aqui {
                    let e = &self.guion.eventos[a.indice];
                    let (id, escena) = (e.id.clone(), e.si_atiendes.clone());
                    self.semana.atendidos.push(id.clone());
                    sucesos.push(Suceso::Atendido {
                        evento: id,
                        escena: escena.clone(),
                    });
                    if let Some(escena) = escena {
                        self.ocurrir(&escena, sucesos);
                    }
                    cambio = true;
                }
            }

            let pendientes: Vec<String> = self
                .guion
                .escenas
                .iter()
                .filter(|e| !self.mundo.hechos.contains(&e.id))
                // Lo que dice alguien a quien aún no se ha presentado.
                .filter(|e| !crate::promesas::espera(&self.mundo, &e.id))
                .filter(|e| {
                    LUGARES_SIN_ZONA.contains(&e.lugar.as_str())
                        || self.mundo.zona.as_deref() == Some(e.lugar.as_str())
                })
                .filter(|e| e.cuando.se_cumple(&self.mundo, &self.guion.llave))
                .map(|e| e.id.clone())
                .collect();
            for id in pendientes {
                sucesos.push(Suceso::Escena { escena: id.clone() });
                self.ocurrir(&id, sucesos);
                cambio = true;
            }

            if self.releer(sucesos) {
                cambio = true;
            }

            if !self.llave_avisada && self.guion.llave.lista(&self.mundo) {
                self.llave_avisada = true;
                sucesos.push(Suceso::LlaveLista);
                cambio = true;
            }
            if !cambio {
                break;
            }
        }
    }

    /// «Releer con otros»: si el narrador lleva una ficha a la vista y tiene
    /// cerca a la persona indicada (y se cumple lo que pida la relectura),
    /// ocurre sola. Si quien está cerca no es el indicado, contesta su línea,
    /// una vez por día.
    fn releer(&mut self, sucesos: &mut Vec<Suceso>) -> bool {
        let Some(ficha) = self.mundo.en_la_mano.clone() else {
            return false;
        };
        let toca = self
            .guion
            .relecturas
            .iter()
            .find(|r| {
                r.ficha == ficha
                    && !self.mundo.hechos.contains(&r.id)
                    && self.mundo.cerca.contains(&r.con)
                    && r.cuando.se_cumple(&self.mundo, &self.guion.llave)
            })
            .cloned();
        if let Some(r) = toca {
            self.mundo.hechos.insert(r.id.clone());
            self.mundo.a_lapiz.remove(&r.ficha);
            self.mundo
                .releidas
                .insert(r.ficha.clone(), r.anotacion.clone());
            self.mundo.en_la_mano = None;
            sucesos.push(Suceso::Releida { relectura: r.id });
            self.aplicar(&r.efectos, sucesos);
            return true;
        }
        // Nadie la puede releer aquí: los que están cerca dicen lo suyo.
        let dia = self.minuto / (24 * 60);
        let mut cerca: Vec<String> = self.mundo.cerca.iter().cloned().collect();
        cerca.sort();
        for quien in cerca {
            let indicado =
                self.guion.relecturas.iter().any(|r| {
                    r.ficha == ficha && r.con == quien && !self.mundo.hechos.contains(&r.id)
                });
            let tiene_linea = self.guion.no_es_para_mi.iter().any(|l| l.quien == quien);
            if !indicado && tiene_linea && self.negativas.insert((quien.clone(), dia)) {
                sucesos.push(Suceso::NoEsParaMi { quien });
            }
        }
        false
    }

    /// Las fichas del cuaderno, de la más reciente a la más antigua. Las que
    /// ya venían en el mundo al empezar van al final, en el orden del guion.
    pub fn fichas_por_recientes(&self) -> Vec<&crate::guion::Ficha> {
        let mut ids: Vec<&str> = self.orden_fichas.iter().rev().map(String::as_str).collect();
        for f in &self.guion.fichas {
            if self.mundo.fichas.contains(&f.id) && !ids.contains(&f.id.as_str()) {
                ids.push(&f.id);
            }
        }
        ids.iter()
            .filter_map(|id| self.guion.fichas.iter().find(|f| f.id == *id))
            .collect()
    }

    /// El narrador saca una ficha del cuaderno y la lleva a la vista (o la
    /// guarda, con `None`). Solo una a la vez.
    pub fn llevar(&mut self, ficha: Option<&str>) -> Vec<Suceso> {
        let mut sucesos = Vec::new();
        self.mundo.en_la_mano = ficha
            .filter(|f| self.mundo.fichas.contains(*f))
            .map(str::to_owned);
        self.reaccionar(&mut sucesos);
        sucesos
    }

    /// Cambió quién está cerca del narrador.
    pub fn acercarse(&mut self, cerca: HashSet<String>) -> Vec<Suceso> {
        let mut sucesos = Vec::new();
        self.mundo.cerca = cerca;
        self.reaccionar(&mut sucesos);
        sucesos
    }

    /// El tramo se acabó sin abrir el círculo siguiente y la temporada
    /// sigue: una semana más, con las citas de cada semana y todo lo ya
    /// anotado. No hay derrota, pero cada semana extra desgasta los vínculos.
    pub fn seguir_otra_semana(&mut self) {
        if !self.terminada() {
            return;
        }
        self.guion.semanas += 1;
        for v in self.mundo.vinculos.values_mut() {
            *v -= 1;
        }
        *self.mundo.claves.entry("semanas_extra".into()).or_insert(0) += 1;
    }

    /// El objetivo visible del cuaderno, en voz del narrador.
    pub fn objetivo(&self) -> Option<&str> {
        self.guion.objetivo(self.cabos_que_faltan())
    }

    /// Cuántas fichas de la llave faltan por dejar listas (atadas y, si son
    /// de literatura, releídas). Las que aún no se tienen también cuentan.
    pub fn cabos_que_faltan(&self) -> usize {
        let l = &self.guion.llave;
        l.fichas_valle
            .iter()
            .chain(&l.fichas_sala)
            .filter(|f| {
                !(self.mundo.fichas.contains(*f)
                    && self.mundo.atada(f)
                    && !self.mundo.a_lapiz.contains(*f))
            })
            .count()
    }

    /// Una escena ocurre: queda vista y se aplican sus efectos.
    fn ocurrir(&mut self, escena: &str, sucesos: &mut Vec<Suceso>) {
        if !self.mundo.hechos.insert(escena.to_owned()) {
            return;
        }
        // La quietud de antes ya se gastó: lo que venga detrás pide la suya.
        self.mundo.quieto_segundos = 0.0;
        let efectos = self
            .guion
            .escenas
            .iter()
            .find(|e| e.id == escena)
            .map(|e| e.efectos.clone())
            .unwrap_or_default();
        self.aplicar(&efectos, sucesos);
    }

    fn dar_ficha(&mut self, ficha: &str, sucesos: &mut Vec<Suceso>) {
        if self.mundo.fichas.insert(ficha.to_owned()) {
            self.orden_fichas.push(ficha.to_owned());
            self.semana.fichas_nuevas.push(ficha.to_owned());
            sucesos.push(Suceso::FichaNueva {
                ficha: ficha.to_owned(),
            });
        }
    }

    fn aplicar(&mut self, efectos: &[Efecto], sucesos: &mut Vec<Suceso>) {
        for efecto in efectos {
            match efecto {
                Efecto::DarFicha(f) => self.dar_ficha(f, sucesos),
                Efecto::Cumplir(id) => {
                    if !self.mundo.promesas_cumplidas.contains(id) {
                        self.semana.promesas_cumplidas.push(id.clone());
                    }
                    efecto.aplicar(&mut self.mundo);
                }
                _ => efecto.aplicar(&mut self.mundo),
            }
        }
        // Sentarse no deja huella: es una orden de dejar correr el reloj.
        if self.mundo.hechos.remove(PASAR_EL_TIEMPO) {
            self.pasar_el_tiempo(MINUTOS_POR_SEMANA, sucesos);
        }
    }

    /// El reloj corre hasta que se abre el siguiente evento, o hasta que se
    /// acaba el rato que se dijo. Las ventanas que ya estaban abiertas siguen
    /// corriendo y pueden perderse mientras tanto.
    fn pasar_el_tiempo(&mut self, minutos: u64, sucesos: &mut Vec<Suceso>) {
        let inicio = self.minuto;
        // Como mucho una semana: sentado también se acaba el domingo.
        let tope = inicio + minutos.min(MINUTOS_POR_SEMANA);
        let mut llego = false;
        while self.minuto < tope && !self.terminada() && !llego {
            let antes = sucesos.len();
            self.tic(sucesos);
            llego = sucesos[antes..]
                .iter()
                .any(|s| matches!(s, Suceso::Aviso { .. }));
        }
        sucesos.push(Suceso::TiempoPasado {
            minutos: self.minuto - inicio,
        });
    }

    fn cerrar_semana(&mut self, semana: u32, sucesos: &mut Vec<Suceso>) {
        let mut balance = std::mem::take(&mut self.semana);
        balance.semana = semana;
        balance.cambios = diferencias(&self.claves_al_abrir, &self.mundo.claves);
        balance.vinculos = diferencias(&self.vinculos_al_abrir, &self.mundo.vinculos);
        balance.promesas_pendientes = {
            let mut p: Vec<String> = self.mundo.promesas.keys().cloned().collect();
            p.sort();
            p
        };
        self.claves_al_abrir = self.mundo.claves.clone();
        self.vinculos_al_abrir = self.mundo.vinculos.clone();
        sucesos.push(Suceso::SemanaCerrada(balance));
    }
}

/// Estar en un rincón de un lugar es estar en el lugar: quien llega a
/// `terreno_base_arbol` ya llegó a la cita del `terreno`.
fn esta_en(zona: &str, lugar: &str) -> bool {
    zona == lugar
        || zona
            .strip_prefix(lugar)
            .is_some_and(|resto| resto.starts_with('_'))
}

fn es_asiento(efectos: &[Efecto]) -> bool {
    efectos
        .iter()
        .any(|e| matches!(e, Efecto::Marcar(m) if m == PASAR_EL_TIEMPO))
}

/// Los minutos que dura un asiento, por lo que dice de sí mismo: el que
/// promete una noche no se lleva la semana. Si no promete nada, hasta lo
/// siguiente que pase.
fn lo_que_dura(que: &str, (h, m): (u8, u8)) -> u64 {
    const DIA: u64 = 24 * 60;
    let ahora = h as u64 * 60 + m as u64;
    let hasta = |hora: u64| match (hora * 60 + DIA - ahora) % DIA {
        // Fuera de su hora no se espera un día entero a que vuelva.
        0 => DIA / 2,
        n => n.min(DIA / 2),
    };
    if que.contains("día entero") {
        DIA
    } else if que.contains("noche") {
        hasta(7)
    } else if que.contains("la mañana") {
        hasta(12)
    } else if que.contains("la tarde") {
        hasta(19)
    } else if que.contains("hasta que terminen") {
        120
    } else {
        MINUTOS_POR_SEMANA
    }
}

/// Las horas en que hay puestos abiertos.
pub(crate) const HORAS_DE_MERCADO: std::ops::Range<u8> = 7..19;

/// Si lo que cuenta un descubrimiento pide que haya mercado.
pub(crate) fn es_de_mercado(que: &str) -> bool {
    que.starts_with("El mercado") || que.starts_with("Un vivero")
}

/// Si un asiento se ofrece a esta hora: el que promete una mañana no se
/// ofrece a las once de la noche.
fn a_su_hora(que: &str, hora: u8) -> bool {
    if que.contains("día entero") {
        true
    } else if que.contains("noche") {
        !(6..17).contains(&hora)
    } else if que.contains("la mañana") {
        (5..12).contains(&hora)
    } else if que.contains("la tarde") {
        (12..19).contains(&hora)
    } else {
        true
    }
}

/// Qué cambió entre dos estados, ordenado por nombre.
fn diferencias(antes: &HashMap<String, i32>, ahora: &HashMap<String, i32>) -> Vec<(String, i32)> {
    let mut d: BTreeMap<&str, i32> = BTreeMap::new();
    for (k, v) in ahora {
        d.insert(k, v - antes.get(k).copied().unwrap_or(0));
    }
    for (k, v) in antes {
        d.entry(k).or_insert(-v);
    }
    d.into_iter()
        .filter(|(_, v)| *v != 0)
        .map(|(k, v)| (k.to_owned(), v))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::guion::{Dia, leer};

    const HORA: f64 = 3600.0;
    const DIA: f64 = 24.0 * HORA;

    const MUESTRA: &str = r#"
    Guion(
        circulo: 0, titulo: "El Valle", pregunta: "¿Qué son?", semanas: 3,
        fichas: [
            Ficha(id: "a", texto: "A.", observador: "N", lugar: "terreno", anio: None, marca: Prueba, une_con: [], fuente: Libro),
            Ficha(id: "b", texto: "B.", observador: "N", lugar: "escuela", anio: None, marca: Prueba, une_con: ["a"], fuente: Libro),
        ],
        escenas: [
            Escena(id: "escuela_a_tiempo", lugar: "escuela", actividad: Vivir, cuando: Hizo("nunca_solo"),
                lineas: [Linea(quien: "ari", texto: "Viniste.", fuente: Libro)],
                efectos: [Marcar("llego_a_tiempo_escuela"), Vinculo("ari", 1), DarFicha("b")], vuelve_a: None),
            Escena(id: "medir", lugar: "terreno", actividad: Vivir, cuando: Hizo("nunca_solo"),
                lineas: [Linea(quien: "ari", texto: "Creció.", fuente: Libro)],
                efectos: [Sumar("nudos_ari", 1), Cumplir("sabado")], vuelve_a: None),
            Escena(id: "mirador", lugar: "mirador", actividad: Observar, cuando: EnZona("mirador"),
                lineas: [Linea(quien: "emil", texto: "Ciento trece.", fuente: Libro)],
                efectos: [DarFicha("a")], vuelve_a: None),
            Escena(id: "reloj_viejo", lugar: "cualquiera", actividad: Deducir, cuando: LlaveLista,
                lineas: [Linea(quien: "emil", texto: "Trae el reloj viejo.", fuente: Libro)],
                efectos: [AbrirCirculo(1)], vuelve_a: None),
        ],
        eventos: [
            Evento(id: "ev_foto", disparador: Momento(semana: 0, dia: Lunes, desde: (16, 0), hasta: (16, 0)),
                actividad: Vivir, aviso: Some(Linea(quien: "clara", texto: "¿Vienes?", fuente: Libro)),
                lugar: "escuela", ventana_min: 30, si_atiendes: Some("escuela_a_tiempo"),
                si_no_atiendes: [Sumar("tardanzas", 1)], interrumpe: false),
            Evento(id: "ev_sabado", disparador: CadaSemana(dia: Sabado, desde: (8, 0), hasta: (12, 0)),
                actividad: Vivir, aviso: None, lugar: "terreno", ventana_min: 240,
                si_atiendes: Some("medir"), si_no_atiendes: [Sumar("nudos_chuecos", 1)], interrumpe: false,
                sin_ti: [
                    Linea(quien: "clara", texto: "Midió solo. El nudo le quedó chueco.", fuente: Nuevo),
                    Linea(quien: "clara", texto: "Segundo nudo sin ti. Ari ya no preguntó.", fuente: Nuevo),
                ]),
        ],
        descubrimientos: [
            Descubrimiento(id: "silla", zona: "casa", que: "La silla de más.", requiere: Siempre,
                da_ficha: None, efectos: [Marcar("pasar_el_tiempo")], fuente: Libro),
            Descubrimiento(id: "porton", zona: "casa", que: "El portón rechina.", requiere: Siempre,
                da_ficha: None, efectos: [Marcar("reparo_el_porton")], fuente: Libro),
        ],
        ramas: [],
        llave: Llave(fichas_valle: ["a"], fichas_sala: ["b"], nota: "", abre: 1),
    )"#;

    fn partida() -> Partida {
        // Lunes a las 7:00.
        Partida::nueva(leer(MUESTRA).unwrap(), Mundo::default(), 7)
    }

    fn hay(sucesos: &[Suceso], s: &Suceso) -> bool {
        sucesos.contains(s)
    }

    /// Ida y vuelta por el texto que se escribe en disco.
    fn guardar_y_retomar(p: &Partida) -> Partida {
        let texto = ron::to_string(&p.guardar()).unwrap();
        Partida::retomar(leer(MUESTRA).unwrap(), ron::from_str(&texto).unwrap()).unwrap()
    }

    #[test]
    fn guardar_en_cualquier_momento_no_cambia_lo_que_viene_despues() {
        // Dos partidas iguales; una se guarda y se retoma en cada paso. Lo
        // que ocurre y el estado final tienen que ser los mismos.
        let mut seguida = partida();
        let mut a_ratos = partida();
        let zonas = [Some("mirador"), None, Some("escuela"), Some("terreno")];
        for paso in 0..170 {
            let zona = zonas[(paso / 7) % zonas.len()];
            let mut espera = seguida.mover_a(zona);
            espera.extend(seguida.avanzar(3.1 * HORA));
            a_ratos = guardar_y_retomar(&a_ratos);
            let mut sale = a_ratos.mover_a(zona);
            a_ratos = guardar_y_retomar(&a_ratos);
            sale.extend(a_ratos.avanzar(3.1 * HORA));
            assert_eq!(espera, sale, "paso {paso}");
            assert_eq!(seguida.guardar(), a_ratos.guardar(), "paso {paso}");
        }
        assert!(seguida.terminada() && a_ratos.terminada());
        // Y las semanas de más también se conservan.
        a_ratos.seguir_otra_semana();
        assert!(!guardar_y_retomar(&a_ratos).terminada());
    }

    #[test]
    fn una_partida_vieja_se_abre_con_un_guion_que_ha_cambiado() {
        let mut p = partida();
        p.avanzar(9.0 * HORA + 600.0); // ev_foto, abierto
        let guardada = p.guardar();
        // Un evento nuevo por delante: los de siempre no se confunden.
        let mut guion = leer(MUESTRA).unwrap();
        let mut nuevo = guion.eventos[1].clone();
        nuevo.id = "ev_nuevo".into();
        guion.eventos.insert(0, nuevo);
        let q = Partida::retomar(guion, guardada.clone()).unwrap();
        assert_eq!(q.eventos_abiertos().next().unwrap().0.id, "ev_foto");
        // Y si el evento abierto ya no existe, no se abre otro en su lugar.
        let mut guion = leer(MUESTRA).unwrap();
        guion.eventos.remove(0);
        let q = Partida::retomar(guion, guardada.clone()).unwrap();
        assert_eq!(q.eventos_abiertos().count(), 0);
        // Lo que no se puede seguir se dice.
        let mut otro = leer(MUESTRA).unwrap();
        otro.circulo = 1;
        assert!(Partida::retomar(otro, guardada).is_err());
    }

    #[test]
    fn el_evento_se_abre_a_su_hora_aunque_no_estes() {
        let mut p = partida();
        assert!(p.avanzar(8.0 * HORA).is_empty()); // 15:00
        let s = p.avanzar(HORA); // 16:00
        assert!(hay(
            &s,
            &Suceso::Aviso {
                evento: "ev_foto".into()
            }
        ));
        let (e, quedan) = p.eventos_abiertos().next().unwrap();
        assert_eq!((e.id.as_str(), quedan), ("ev_foto", 30));
    }

    #[test]
    fn si_no_llegas_pasa_sin_ti_y_deja_una_nota() {
        let mut p = partida();
        let s = p.avanzar(10.0 * HORA); // 17:00
        assert!(hay(
            &s,
            &Suceso::Perdido {
                evento: "ev_foto".into()
            }
        ));
        assert_eq!(p.mundo.claves["tardanzas"], 1);
        assert_eq!(p.notas.len(), 1);
        assert_eq!(p.notas[0].texto, "¿Vienes?");
        assert_eq!(p.notas[0].cuando.hora, (16, 30));
        // Y ya no hay forma de ver esa escena.
        assert!(p.mover_a(Some("escuela")).is_empty());
    }

    #[test]
    fn llegar_a_tiempo_es_estar_ahi_no_elegir_una_opcion() {
        let mut p = partida();
        p.avanzar(9.0 * HORA + 600.0); // 16:10
        let s = p.mover_a(Some("escuela"));
        assert!(hay(
            &s,
            &Suceso::Atendido {
                evento: "ev_foto".into(),
                escena: Some("escuela_a_tiempo".into())
            }
        ));
        assert!(hay(&s, &Suceso::FichaNueva { ficha: "b".into() }));
        assert_eq!(p.mundo.vinculos["ari"], 1);
        assert!(p.mundo.hechos.contains("llego_a_tiempo_escuela"));
        // La ventana se cierra sin castigo.
        let s = p.avanzar(2.0 * HORA);
        assert!(!s.iter().any(|x| matches!(x, Suceso::Perdido { .. })));
        assert!(!p.mundo.claves.contains_key("tardanzas"));
    }

    #[test]
    fn esperar_en_el_lugar_tambien_cuenta() {
        let mut p = partida();
        p.mover_a(Some("escuela"));
        let s = p.avanzar(9.0 * HORA); // llega el aviso con el jugador ya ahí
        assert!(s.iter().any(|x| matches!(x, Suceso::Atendido { .. })));
    }

    #[test]
    fn el_sabado_vuelve_cada_semana() {
        let mut p = partida();
        p.mover_a(Some("terreno"));
        let s = p.avanzar(14.0 * DIA);
        let medidas = s
            .iter()
            .filter(|x| matches!(x, Suceso::Atendido { evento, .. } if evento == "ev_sabado"))
            .count();
        assert_eq!(medidas, 2);
        // La escena del canon solo se vive una vez; el nudo es de la primera.
        assert_eq!(p.mundo.claves["nudos_ari"], 1);
    }

    #[test]
    fn las_escenas_ocurren_donde_estas() {
        let mut p = partida();
        assert!(p.mover_a(Some("terreno")).is_empty());
        let s = p.mover_a(Some("mirador"));
        assert!(hay(
            &s,
            &Suceso::Escena {
                escena: "mirador".into()
            }
        ));
        assert!(hay(&s, &Suceso::FichaNueva { ficha: "a".into() }));
        // No se repite.
        p.mover_a(None);
        assert!(p.mover_a(Some("mirador")).is_empty());
    }

    #[test]
    fn con_la_llave_completa_se_abre_el_siguiente_circulo() {
        let mut p = partida();
        p.mover_a(Some("mirador")); // ficha a
        p.avanzar(9.0 * HORA + 60.0);
        let s = p.mover_a(Some("escuela")); // ficha b
        // Tener las fichas no basta: la llave se arma atándolas.
        assert!(!hay(&s, &Suceso::LlaveLista));
        assert_eq!(p.mundo.circulo_abierto, 0);
        let s = p.atar("b", "a");
        assert!(hay(
            &s,
            &Suceso::Atadas {
                a: "b".into(),
                b: "a".into(),
                deduce: None,
            }
        ));
        assert!(p.mundo.estan_atadas("a", "b"));
        assert!(hay(&s, &Suceso::LlaveLista));
        assert!(hay(
            &s,
            &Suceso::Escena {
                escena: "reloj_viejo".into()
            }
        ));
        assert_eq!(p.mundo.circulo_abierto, 1);
    }

    #[test]
    fn sentarse_deja_correr_el_reloj_hasta_el_siguiente_evento() {
        let mut p = partida();
        p.mover_a(Some("casa"));
        // El asiento va al final: no se gasta y taparía lo demás.
        assert_eq!(p.al_alcance(), ["porton", "silla"]);
        let s = p.explorar("silla");
        // De las 7:00 a las 16:00 del lunes.
        assert!(hay(
            &s,
            &Suceso::Aviso {
                evento: "ev_foto".into()
            }
        ));
        assert!(hay(&s, &Suceso::TiempoPasado { minutos: 9 * 60 }));
        assert_eq!(p.instante().hora, (16, 0));
        // La marca no queda: se puede volver a sentar.
        assert!(!p.mundo.hechos.contains(PASAR_EL_TIEMPO));
        assert!(p.al_alcance().contains(&"silla"));

        // Sentado otra vez, la ventana de la escuela se pierde mientras tanto.
        let s = p.explorar("silla");
        assert!(hay(
            &s,
            &Suceso::Perdido {
                evento: "ev_foto".into()
            }
        ));
        let i = p.instante();
        assert_eq!((i.dia, i.hora), (Dia::Sabado, (8, 0)));
    }

    #[test]
    fn un_asiento_se_ofrece_a_su_hora() {
        let manana = "Sentarse deja pasar la mañana.";
        assert!(a_su_hora(manana, 8) && !a_su_hora(manana, 23));
        let tarde = "Sentarse deja pasar la tarde.";
        assert!(a_su_hora(tarde, 13) && !a_su_hora(tarde, 9));
        let noche = "Quedarse a dormir aquí esta noche.";
        assert!(a_su_hora(noche, 22) && a_su_hora(noche, 2) && !a_su_hora(noche, 10));
        assert!(a_su_hora("La silla de más.", 3));
    }

    #[test]
    fn un_asiento_dura_lo_que_dice() {
        let noche = "Quedarse a dormir aquí esta noche.";
        assert_eq!(lo_que_dura(noche, (22, 0)), 9 * 60);
        assert_eq!(lo_que_dura(noche, (3, 0)), 4 * 60);
        assert_eq!(lo_que_dura("Sentarse deja pasar la mañana.", (8, 30)), 210);
        assert_eq!(lo_que_dura("Sentarse deja pasar la tarde.", (16, 0)), 180);
        // Fuera de su hora, medio día como mucho.
        assert_eq!(lo_que_dura("Sentarse deja pasar la tarde.", (20, 0)), 720);
        assert_eq!(lo_que_dura("La silla de más.", (8, 0)), MINUTOS_POR_SEMANA);
        // Ningún asiento de los guiones se lleva más de un día sin decirlo.
        for n in 0..=6 {
            let ruta = format!(
                "{}/../../assets/guion/circulo_{n}.ron",
                env!("CARGO_MANIFEST_DIR")
            );
            let g = leer(&std::fs::read_to_string(ruta).unwrap()).unwrap();
            for d in g.descubrimientos.iter().filter(|d| es_asiento(&d.efectos)) {
                assert!(
                    lo_que_dura(&d.que, (9, 0)) <= 24 * 60,
                    "{}: {}",
                    d.id,
                    d.que
                );
            }
        }
    }

    #[test]
    fn un_descubrimiento_normal_solo_se_hace_una_vez() {
        let mut p = partida();
        p.mover_a(Some("casa"));
        let s = p.explorar("porton");
        assert!(hay(
            &s,
            &Suceso::Descubrimiento {
                id: "porton".into()
            }
        ));
        assert!(p.mundo.hechos.contains("reparo_el_porton"));
        assert!(!p.al_alcance().contains(&"porton"));
        assert!(p.explorar("porton").is_empty());
        // Y nada se descubre desde lejos.
        p.mover_a(Some("mirador"));
        assert!(p.explorar("silla").is_empty());
    }

    #[test]
    fn el_balance_de_la_semana_cuenta_lo_que_paso_sin_ti() {
        let mut p = partida();
        let s = p.avanzar(7.0 * DIA);
        let balance = s
            .iter()
            .find_map(|x| match x {
                Suceso::SemanaCerrada(b) => Some(b.clone()),
                _ => None,
            })
            .expect("la semana debe cerrarse");
        assert_eq!(balance.semana, 0);
        assert_eq!(balance.perdidos, ["ev_foto", "ev_sabado"]);
        assert!(balance.atendidos.is_empty());
        assert_eq!(
            balance.cambios,
            [
                ("nudos_chuecos".to_string(), 1),
                ("tardanzas".to_string(), 1)
            ]
        );
        assert_eq!(balance.notas.len(), 2);

        // La semana siguiente empieza de cero.
        let s = p.avanzar(7.0 * DIA);
        let b2 = s
            .iter()
            .find_map(|x| match x {
                Suceso::SemanaCerrada(b) => Some(b.clone()),
                _ => None,
            })
            .unwrap();
        assert_eq!(b2.semana, 1);
        assert_eq!(b2.perdidos, ["ev_sabado"]);
        assert_eq!(b2.cambios, [("nudos_chuecos".to_string(), 1)]);

        // La nota la cuenta un personaje, y cambia cada vez que se repite.
        let sabados: Vec<String> = p
            .notas
            .iter()
            .filter(|n| n.evento == "ev_sabado")
            .map(|n| n.texto.clone())
            .collect();
        assert_eq!(
            sabados,
            [
                "Midió solo. El nudo le quedó chueco.",
                "Segundo nudo sin ti. Ari ya no preguntó."
            ]
        );
        p.avanzar(7.0 * DIA);
        let ultima = p.notas.last().unwrap();
        assert_eq!(
            (ultima.quien.as_str(), ultima.texto.as_str()),
            ("clara", sabados[1].as_str())
        );
    }

    #[test]
    fn el_reloj_de_la_partida_no_retrocede() {
        let mut p = partida();
        p.avanzar(HORA);
        let antes = p.segundos;
        assert!(p.avanzar(-HORA).is_empty());
        assert!(p.avanzar(f64::NAN).is_empty());
        assert_eq!(p.segundos, antes);
        assert!(!p.terminada());
        p.avanzar(21.0 * DIA);
        assert!(p.terminada());
    }

    /// Los guiones reales del repositorio corren de principio a fin sin que el
    /// jugador haga nada: el mundo sigue, y todo pasa sin él.
    #[test]
    fn los_guiones_del_repositorio_corren_solos() {
        let carpeta = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/guion");
        let Ok(entradas) = std::fs::read_dir(&carpeta) else {
            return;
        };
        for entrada in entradas.flatten() {
            let ruta = entrada.path();
            if ruta.extension().is_none_or(|e| e != "ron") {
                continue;
            }
            let guion = leer(&std::fs::read_to_string(&ruta).unwrap()).unwrap();
            let semanas = guion.semanas;
            let mut p = Partida::nueva(guion, Mundo::default(), 7);
            let s = p.avanzar(semanas as f64 * 7.0 * DIA);
            assert!(p.terminada(), "{}", ruta.display());
            let cierres = s
                .iter()
                .filter(|x| matches!(x, Suceso::SemanaCerrada(_)))
                .count();
            assert_eq!(cierres as u32, semanas, "{}", ruta.display());
            assert!(!p.notas.is_empty(), "{}", ruta.display());
        }
    }

    #[test]
    fn el_tramo_se_cierra_en_su_final_sin_desbordar() {
        let g = crate::guion::leer(include_str!("../../../assets/guion/circulo_0.ron")).unwrap();
        let semanas = g.semanas;
        let mut p = Partida::nueva(g, Mundo::default(), 7);
        // Una mirada larguísima: mucho más tiempo del que dura el tramo.
        let s = p.avanzar(400.0 * 86_400.0);
        assert!(p.terminada());
        let cierres = s
            .iter()
            .filter(|x| matches!(x, Suceso::SemanaCerrada(_)))
            .count();
        assert_eq!(cierres as u32, semanas);
        assert_eq!(p.instante_visible().semana, semanas - 1);
        // Y ya no pasa nada más.
        assert!(p.avanzar(86_400.0).is_empty());
        assert_eq!(p.instante_visible().semana, semanas - 1);
    }

    #[test]
    fn solo_se_atan_fichas_que_se_tienen_y_que_encajan() {
        let mut p = partida();
        let no = |s: &[Suceso]| matches!(s, [Suceso::NoEncajan { .. }]);
        // Sin tenerlas, nada.
        assert!(no(&p.atar("a", "b")));
        p.mover_a(Some("mirador")); // ficha a
        assert!(no(&p.atar("a", "b")));
        assert!(no(&p.atar("a", "a")));
        p.mundo.fichas.insert("b".into());
        assert!(!no(&p.atar("a", "b")));
        // Dos veces no: ya están atadas.
        assert!(no(&p.atar("b", "a")));
        assert_eq!(p.mundo.ataduras.len(), 1);
        assert_eq!(p.mundo.atadas_a("a").collect::<Vec<_>>(), ["b"]);
    }

    /// La llave de cada círculo se puede armar: cada una de sus fichas tiene
    /// al menos otra con la que encaja.
    #[test]
    fn la_llave_de_cada_guion_se_puede_armar() {
        let carpeta = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/guion");
        for archivo in std::fs::read_dir(carpeta).unwrap() {
            let ruta = archivo.unwrap().path();
            if ruta.extension().is_none_or(|e| e != "ron") {
                continue;
            }
            let g = leer(&std::fs::read_to_string(&ruta).unwrap()).unwrap();
            for f in g.llave.fichas_valle.iter().chain(&g.llave.fichas_sala) {
                let pareja = g.fichas.iter().any(|o| g.se_pueden_atar(f, &o.id));
                assert!(
                    pareja,
                    "{}: la ficha {f} de la llave no encaja con ninguna",
                    ruta.display()
                );
            }
        }
    }

    #[test]
    fn la_literatura_no_cuenta_hasta_que_alguien_la_relee() {
        let g = leer(include_str!("../../../assets/guion/circulo_0.ron")).unwrap();
        let mut p = Partida::nueva(g, Mundo::default(), 7);
        assert!(p.mundo.a_lapiz.contains("algo_muy_largo"));
        // Con todas las fichas y la llave atada, falta releer la de literatura.
        let todas: Vec<String> = p.guion.fichas.iter().map(|f| f.id.clone()).collect();
        p.mundo.fichas.extend(todas.iter().cloned());
        let llave: Vec<String> = p
            .guion
            .llave
            .fichas_valle
            .iter()
            .chain(&p.guion.llave.fichas_sala)
            .cloned()
            .collect();
        for f in &llave {
            if !p.mundo.atada(f) {
                let pareja = todas.iter().find(|o| p.guion.se_pueden_atar(f, o)).unwrap();
                p.atar(f, pareja);
            }
        }
        assert_eq!(p.cabos_que_faltan(), 1);
        assert_eq!(p.mundo.circulo_abierto, 0);

        // Enseñársela a quien no es: contesta su línea, una vez por día.
        p.mover_a(Some("casa_narrador"));
        p.llevar(Some("algo_muy_largo"));
        let clara = || HashSet::from(["clara".to_owned()]);
        let s = p.acercarse(clara());
        assert!(hay(
            &s,
            &Suceso::NoEsParaMi {
                quien: "clara".into()
            }
        ));
        assert!(p.acercarse(clara()).is_empty());
        assert_eq!(p.mundo.en_la_mano.as_deref(), Some("algo_muy_largo"));

        // A Emil, pero fuera del mirador: tampoco.
        let s = p.acercarse(HashSet::from(["emil".to_owned()]));
        assert!(!s.iter().any(|x| matches!(x, Suceso::Releida { .. })));

        // A Emil en el mirador: la relee y ya es prueba.
        let s = p.mover_a(Some("mirador"));
        assert!(hay(
            &s,
            &Suceso::Releida {
                relectura: "rel_algo_muy_largo".into()
            }
        ));
        assert!(!p.mundo.a_lapiz.contains("algo_muy_largo"));
        assert!(p.mundo.releidas.contains_key("algo_muy_largo"));
        assert!(p.mundo.hechos.contains("rel_algo_muy_largo"));
        assert_eq!(p.mundo.en_la_mano, None);
        assert_eq!(p.cabos_que_faltan(), 0);
        assert!(hay(&s, &Suceso::LlaveLista));
        assert_eq!(p.mundo.circulo_abierto, 1);
    }

    #[test]
    fn la_ficha_mas_nueva_va_arriba_en_el_cuaderno() {
        let mut p = partida();
        p.mover_a(Some("mirador")); // ficha a
        p.mundo.fichas.insert("b".into()); // llegó por otra vía
        let ids: Vec<&str> = p
            .fichas_por_recientes()
            .iter()
            .map(|f| f.id.as_str())
            .collect();
        assert_eq!(ids, ["a", "b"]);
        assert_eq!(p.cabos_que_faltan(), 2);
    }

    /// Toda relectura apunta a una ficha de literatura que existe y nombra
    /// una zona, para que la persona indicada pueda esperar allí.
    #[test]
    fn las_relecturas_de_cada_guion_tienen_ficha_y_sitio() {
        let carpeta = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/guion");
        for archivo in std::fs::read_dir(carpeta).unwrap() {
            let ruta = archivo.unwrap().path();
            if ruta.extension().is_none_or(|e| e != "ron") {
                continue;
            }
            let g = leer(&std::fs::read_to_string(&ruta).unwrap()).unwrap();
            for r in &g.relecturas {
                let f = g.fichas.iter().find(|f| f.id == r.ficha);
                assert!(
                    f.is_some_and(|f| f.marca == crate::guion::Marca::Literatura),
                    "{}: {} relee una ficha que no es de literatura",
                    ruta.display(),
                    r.id
                );
            }
        }
    }

    #[test]
    fn el_guion_real_dice_que_se_deduce_y_por_que_no_encaja() {
        let texto = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/guion/circulo_0.ron"
        ))
        .unwrap();
        let guion = crate::guion::leer(&texto).unwrap();
        let e = guion.enlaces[0].clone();
        let mut mundo = Mundo::default();
        mundo
            .fichas
            .extend(guion.fichas.iter().map(|f| f.id.clone()));
        let mut p = Partida::nueva(guion, mundo, 8);
        assert!(p.objetivo().is_some());
        let s = p.atar(&e.a, &e.b);
        assert!(
            matches!(&s[0], Suceso::Atadas { deduce: Some(d), .. } if *d == e.deduce),
            "{s:?}"
        );
        let s = p.atar(&e.b, &e.a);
        assert!(
            matches!(
                &s[0],
                Suceso::NoEncajan {
                    tipo: TipoFallo::YaAtadas,
                    linea: Some(_),
                    ..
                }
            ),
            "{s:?}"
        );
        // Las respuestas rotan.
        let Suceso::NoEncajan { linea: primera, .. } = &s[0] else {
            unreachable!()
        };
        let s2 = p.atar(&e.a, &e.b);
        let Suceso::NoEncajan { linea: segunda, .. } = &s2[0] else {
            unreachable!()
        };
        assert_ne!(primera, segunda);
    }

    #[test]
    fn tras_el_tramo_la_temporada_sigue_y_cuesta_vinculos() {
        let mut p = partida();
        p.mundo.vinculos.insert("clara".into(), 2);
        p.seguir_otra_semana(); // antes de tiempo no hace nada
        assert_eq!(p.mundo.vinculos["clara"], 2);
        p.mover_a(Some("mirador"));
        p.avanzar(60.0 * 24.0 * HORA);
        assert!(p.terminada());
        let (semanas, fichas) = (p.guion.semanas, p.mundo.fichas.clone());
        let clara = p.mundo.vinculos["clara"];
        p.seguir_otra_semana();
        assert!(!p.terminada());
        assert_eq!(p.guion.semanas, semanas + 1);
        assert_eq!(p.mundo.vinculos["clara"], clara - 1);
        assert_eq!(p.mundo.fichas, fichas);
        p.avanzar(8.0 * 24.0 * HORA);
        assert!(p.terminada());
    }
}
