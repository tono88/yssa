//! La matriz de luces: el círculo de la mesa jugado como desciframiento.
//!
//! El narrador habla dibujando. En la matriz caben siete por siete luces;
//! un mensaje son uno o varios destellos, y cada destello es un segundo de
//! ellos: once días abajo. Lo que la matriz enseña se lee por sus rasgos
//! (renglones de luces, un aro, una flecha, una figura de pie) y leerlo no
//! cuesta: mirar cuesta, pensar no.
//!
//! Del otro lado contestan y, después, enseñan: una cosa y, junto a ella,
//! sus signos. El narrador anota en el cuaderno qué cree que dice cada
//! signo, y solo lo sabe cuando se los dice de vuelta, juntos, y asienten.
//! Lo que ya sabe le sirve para leer lo siguiente y, al final, para decir
//! lo que importa en el orden que quiera.
//!
//! La matriz no inventa hechos: lo que se consigue en ella cumple una acción
//! que el guion del círculo ya trae, y solo cuando el guion la ofrece. Lo
//! que se lleva sabido se guarda en las claves del mundo (`mat_*`).

use serde::Deserialize;

use crate::guion::Mundo;
use crate::partida::{Partida, Suceso};

/// Luces por lado.
pub const LADO: usize = 7;
/// Destellos que caben en un mensaje.
pub const DESTELLOS: usize = 6;
/// La clave del guion donde se cuentan los días que pasan abajo.
const DIAS_ABAJO: &str = "dias_abajo";

/// Un destello: siete renglones de siete luces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Cuadro(pub [u8; LADO]);

impl Cuadro {
    /// De siete renglones escritos con `#` (luz) y `.` (a oscuras).
    pub fn de<S: AsRef<str>>(filas: &[S]) -> Result<Cuadro, String> {
        if filas.len() != LADO {
            return Err(format!("un trazo son {LADO} renglones"));
        }
        let mut c = Cuadro::default();
        for (f, fila) in filas.iter().enumerate() {
            let fila = fila.as_ref();
            if fila.chars().count() != LADO {
                return Err(format!("«{fila}» no mide {LADO}"));
            }
            for (k, letra) in fila.chars().enumerate() {
                match letra {
                    '#' => c.poner(f, k, true),
                    '.' => {}
                    otra => return Err(format!("«{otra}» no es ni luz ni sombra")),
                }
            }
        }
        Ok(c)
    }

    pub fn luz(&self, fila: usize, columna: usize) -> bool {
        fila < LADO && columna < LADO && self.0[fila] & (1 << columna) != 0
    }

    pub fn poner(&mut self, fila: usize, columna: usize, encendida: bool) {
        if fila >= LADO || columna >= LADO {
            return;
        }
        if encendida {
            self.0[fila] |= 1 << columna;
        } else {
            self.0[fila] &= !(1 << columna);
        }
    }

    /// Enciende la que estaba apagada y al revés. Dice cómo queda.
    pub fn cambiar(&mut self, fila: usize, columna: usize) -> bool {
        let queda = !self.luz(fila, columna);
        self.poner(fila, columna, queda);
        queda
    }

    pub fn vacio(&self) -> bool {
        self.0.iter().all(|f| *f == 0)
    }

    pub fn cuantas(&self) -> u32 {
        self.0.iter().map(|f| f.count_ones()).sum()
    }

    fn encendidas(&self) -> Vec<(usize, usize)> {
        (0..LADO)
            .flat_map(|f| (0..LADO).map(move |c| (f, c)))
            .filter(|(f, c)| self.luz(*f, *c))
            .collect()
    }
}

/// Hacia dónde apunta una flecha. El objeto plano de ellas queda a la
/// derecha de la matriz.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rumbo {
    Derecha,
    Izquierda,
    Arriba,
    Abajo,
}

/// Cuántos brazos tiene en alto una figura de pie.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Brazos {
    Ninguno,
    Uno,
    Dos,
}

/// Lo que se lee en un destello, por sus rasgos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lectura {
    Vacio,
    /// Renglones de luces seguidas, con uno a oscuras entre ellos.
    Numeros(Vec<u8>),
    Aro,
    Triangulo,
    AroEnAro,
    Flecha(Rumbo),
    Figura(Brazos),
    /// Muchas luces sueltas.
    Muchos,
    /// Uno de los signos de ellas (su puesto en `Matriz::signos`).
    Signo(usize),
    /// Nada de lo anterior: lo que se ve.
    Suelto {
        sueltas: u8,
        cerradas: u8,
        abiertas: u8,
    },
}

/// Las formas que el narrador, una vez dibujadas, guarda en el cuaderno
/// para no repetirlas a mano.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Forma {
    Aro,
    Triangulo,
    AroEnAro,
    Flecha,
    Muchos,
    Guerrero,
}

impl Forma {
    pub const TODAS: [Forma; 6] = [
        Forma::Aro,
        Forma::Triangulo,
        Forma::AroEnAro,
        Forma::Flecha,
        Forma::Muchos,
        Forma::Guerrero,
    ];

    fn clave(self) -> &'static str {
        match self {
            Forma::Aro => "mat_se_aro",
            Forma::Triangulo => "mat_se_triangulo",
            Forma::AroEnAro => "mat_se_aro_en_aro",
            Forma::Flecha => "mat_se_flecha",
            Forma::Muchos => "mat_se_muchos",
            Forma::Guerrero => "mat_se_guerrero",
        }
    }

    pub fn nombre(self) -> &'static str {
        match self {
            Forma::Aro => "un aro",
            Forma::Triangulo => "un triángulo",
            Forma::AroEnAro => "un aro dentro de otro",
            Forma::Flecha => "una flecha hacia su objeto plano",
            Forma::Muchos => "muchos puntos",
            Forma::Guerrero => "el guerrero, con un brazo en alto",
        }
    }

    /// Cómo queda en la matriz, bien dibujada.
    pub fn cuadro(self) -> Cuadro {
        let filas: [&str; LADO] = match self {
            Forma::Aro => [
                ".......", ".#####.", ".#...#.", ".#...#.", ".#...#.", ".#####.", ".......",
            ],
            Forma::Triangulo => [
                ".......", "...#...", "..#.#..", ".#...#.", "#######", ".......", ".......",
            ],
            Forma::AroEnAro => [
                "#######", "#.....#", "#.###.#", "#.#.#.#", "#.###.#", "#.....#", "#######",
            ],
            Forma::Flecha => [
                ".......", ".......", "....#..", ".#####.", "....#..", ".......", ".......",
            ],
            Forma::Muchos => [
                "#..#..#", "..#..#.", "#..#...", "..#..#.", "#...#..", "..#...#", ".#..#..",
            ],
            Forma::Guerrero => [
                "...#.#.", "...#.#.", ".#####.", ".#.#...", "...#...", "..#.#..", ".#...#.",
            ],
        };
        Cuadro::de(&filas).expect("las formas del cuaderno están bien escritas")
    }

    fn de(lectura: &Lectura) -> Option<Forma> {
        Some(match lectura {
            Lectura::Aro => Forma::Aro,
            Lectura::Triangulo => Forma::Triangulo,
            Lectura::AroEnAro => Forma::AroEnAro,
            Lectura::Flecha(Rumbo::Derecha) => Forma::Flecha,
            Lectura::Muchos => Forma::Muchos,
            Lectura::Figura(Brazos::Uno) => Forma::Guerrero,
            _ => return None,
        })
    }
}

// --- leer un destello ----------------------------------------------------------

/// Los grupos de luces que se tocan, también en diagonal.
fn grupos(c: &Cuadro) -> Vec<Vec<(usize, usize)>> {
    let mut visto = [[false; LADO]; LADO];
    let mut grupos = Vec::new();
    for (f, k) in c.encendidas() {
        if visto[f][k] {
            continue;
        }
        let mut grupo = Vec::new();
        let mut cola = vec![(f, k)];
        visto[f][k] = true;
        while let Some((f, k)) = cola.pop() {
            grupo.push((f, k));
            for df in -1i32..=1 {
                for dk in -1i32..=1 {
                    let (nf, nk) = (f as i32 + df, k as i32 + dk);
                    if nf < 0 || nk < 0 {
                        continue;
                    }
                    let (nf, nk) = (nf as usize, nk as usize);
                    if c.luz(nf, nk) && !visto[nf][nk] {
                        visto[nf][nk] = true;
                        cola.push((nf, nk));
                    }
                }
            }
        }
        grupos.push(grupo);
    }
    grupos
}

/// Cuántos huecos a oscuras quedan encerrados por luces (la sombra no pasa
/// en diagonal entre dos luces).
fn huecos(c: &Cuadro) -> usize {
    let mut visto = [[false; LADO]; LADO];
    let inundar = |visto: &mut [[bool; LADO]; LADO], f: usize, k: usize| {
        let mut cola = vec![(f, k)];
        visto[f][k] = true;
        while let Some((f, k)) = cola.pop() {
            for (df, dk) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)] {
                let (nf, nk) = (f as i32 + df, k as i32 + dk);
                if nf < 0 || nk < 0 || nf >= LADO as i32 || nk >= LADO as i32 {
                    continue;
                }
                let (nf, nk) = (nf as usize, nk as usize);
                if !c.luz(nf, nk) && !visto[nf][nk] {
                    visto[nf][nk] = true;
                    cola.push((nf, nk));
                }
            }
        }
    };
    // Lo que toca el borde no está encerrado.
    for i in 0..LADO {
        for (f, k) in [(0, i), (LADO - 1, i), (i, 0), (i, LADO - 1)] {
            if !c.luz(f, k) && !visto[f][k] {
                inundar(&mut visto, f, k);
            }
        }
    }
    let mut huecos = 0;
    for f in 0..LADO {
        for k in 0..LADO {
            if !c.luz(f, k) && !visto[f][k] {
                huecos += 1;
                inundar(&mut visto, f, k);
            }
        }
    }
    huecos
}

/// El recuadro que ocupa un grupo: (arriba, abajo, izquierda, derecha).
fn recuadro(grupo: &[(usize, usize)]) -> (usize, usize, usize, usize) {
    let filas = grupo.iter().map(|p| p.0);
    let columnas = grupo.iter().map(|p| p.1);
    (
        filas.clone().min().unwrap_or(0),
        filas.max().unwrap_or(0),
        columnas.clone().min().unwrap_or(0),
        columnas.max().unwrap_or(0),
    )
}

/// Renglones de luces seguidas, separados por al menos uno a oscuras.
fn numeros(c: &Cuadro) -> Option<Vec<u8>> {
    let mut cuenta = Vec::new();
    let mut anterior_con_luz = false;
    for fila in c.0 {
        if fila == 0 {
            anterior_con_luz = false;
            continue;
        }
        if anterior_con_luz {
            return None;
        }
        // Seguidas: quitando los ceros de la derecha, todo unos.
        let junto = fila >> fila.trailing_zeros();
        if junto & (junto + 1) != 0 {
            return None;
        }
        cuenta.push(fila.count_ones() as u8);
        anterior_con_luz = true;
    }
    (!cuenta.is_empty()).then_some(cuenta)
}

/// Lo que mide cada renglón de un grupo, de arriba abajo.
fn anchos(grupo: &[(usize, usize)]) -> Vec<usize> {
    let (arriba, abajo, ..) = recuadro(grupo);
    (arriba..=abajo)
        .map(|f| {
            let columnas = grupo.iter().filter(|p| p.0 == f).map(|p| p.1);
            match (columnas.clone().min(), columnas.max()) {
                (Some(a), Some(b)) => b - a + 1,
                _ => 0,
            }
        })
        .collect()
}

/// Una figura que se abre de punta a base.
fn es_triangulo(grupo: &[(usize, usize)]) -> bool {
    let a = anchos(grupo);
    let crece = |a: &[usize]| {
        a.len() >= 3
            && a[0] <= 2
            && a.windows(2).all(|w| w[0] <= w[1])
            && a[a.len() - 1] >= a[0] + 3
    };
    let al_reves: Vec<usize> = a.iter().rev().copied().collect();
    crece(&a) || crece(&al_reves)
}

fn flecha(c: &Cuadro) -> Option<Rumbo> {
    let luces = c.encendidas();
    let dentro = |f: i32, k: i32| f >= 0 && k >= 0 && c.luz(f as usize, k as usize);
    for (rumbo, (df, dk)) in [
        (Rumbo::Derecha, (0i32, 1i32)),
        (Rumbo::Izquierda, (0, -1)),
        (Rumbo::Arriba, (-1, 0)),
        (Rumbo::Abajo, (1, 0)),
    ] {
        // A los lados de la vara.
        let (pf, pk) = (dk, df);
        for &(f, k) in &luces {
            let (f, k) = (f as i32, k as i32);
            // La punta: delante no hay nada.
            if dentro(f + df, k + dk) {
                continue;
            }
            let mut vara = 1;
            while dentro(f - df * vara, k - dk * vara) {
                vara += 1;
            }
            let alas = dentro(f - df + pf, k - dk + pk) && dentro(f - df - pf, k - dk - pk);
            if vara < 3 || !alas {
                continue;
            }
            let de_la_flecha = |lf: i32, lk: i32| {
                let (rf, rk) = (lf - f, lk - k);
                // Lo que retrocede desde la punta y lo que se aparta.
                let atras = -(rf * df + rk * dk);
                let lado = (rf * pf + rk * pk).abs();
                (lado == 0 && (0..vara).contains(&atras))
                    || (lado == atras && (1..=2).contains(&lado))
            };
            if luces
                .iter()
                .all(|&(lf, lk)| de_la_flecha(lf as i32, lk as i32))
            {
                return Some(rumbo);
            }
        }
    }
    None
}

/// Una figura de pie: un tronco, dos pies, y lo que tenga en alto.
fn figura(c: &Cuadro, grupo: &[(usize, usize)]) -> Option<Brazos> {
    let (arriba, abajo, izquierda, derecha) = recuadro(grupo);
    if abajo - arriba + 1 < 5 {
        return None;
    }
    // El tronco: la columna con más luces seguidas; si empatan, la del medio.
    let medio = (izquierda + derecha) as f32 / 2.0;
    let mut tronco: Option<(usize, usize)> = None;
    for k in izquierda..=derecha {
        let (mut mejor, mut seguidas) = (0, 0);
        for f in arriba..=abajo {
            seguidas = if c.luz(f, k) { seguidas + 1 } else { 0 };
            mejor = mejor.max(seguidas);
        }
        let gana = match tronco {
            None => true,
            Some((largo, col)) => {
                mejor > largo
                    || (mejor == largo && (k as f32 - medio).abs() < (col as f32 - medio).abs())
            }
        };
        if gana {
            tronco = Some((mejor, k));
        }
    }
    let (largo, tronco) = tronco?;
    if largo < 3 {
        return None;
    }
    let en = |f: usize, lado: std::cmp::Ordering| {
        (0..LADO).any(|k| c.luz(f, k) && k.cmp(&tronco) == lado)
    };
    use std::cmp::Ordering::{Greater, Less};
    // Dos pies, uno a cada lado.
    if !(en(abajo, Less) && en(abajo, Greater)) {
        return None;
    }
    Some(match (en(arriba, Less), en(arriba, Greater)) {
        (true, true) => Brazos::Dos,
        (false, false) => Brazos::Ninguno,
        _ => Brazos::Uno,
    })
}

fn es_primo(n: u8) -> bool {
    n >= 2
        && (2..n)
            .take_while(|d| d * d <= n)
            .all(|d| !n.is_multiple_of(d))
}

fn primo_siguiente(n: u8) -> u8 {
    (n + 1..).find(|m| es_primo(*m)).unwrap_or(n)
}

/// La regla que hay en una cuenta, si hay alguna.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Regla {
    /// Primos seguidos: lo que sigue son los dos siguientes.
    Primos(u8, u8),
    /// De tanto en tanto: lo que sigue.
    Paso(u8),
    Ninguna,
}

pub fn regla(cuenta: &[u8]) -> Regla {
    if cuenta.len() < 3 {
        return Regla::Ninguna;
    }
    if es_primo(cuenta[0]) && cuenta.windows(2).all(|w| primo_siguiente(w[0]) == w[1]) {
        let a = primo_siguiente(cuenta[cuenta.len() - 1]);
        return Regla::Primos(a, primo_siguiente(a));
    }
    let paso = cuenta[1] as i32 - cuenta[0] as i32;
    let sigue = cuenta[cuenta.len() - 1] as i32 + paso;
    if paso != 0
        && cuenta.windows(2).all(|w| w[1] as i32 - w[0] as i32 == paso)
        && (1..=(LADO * LADO) as i32).contains(&sigue)
    {
        return Regla::Paso(sigue as u8);
    }
    Regla::Ninguna
}

// --- los datos -----------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
pub struct Matriz {
    /// La zona del mapa donde está la matriz.
    pub zona: String,
    /// Días que pasan abajo por cada destello mandado.
    pub dias_por_destello: i32,
    /// Y por cada ejemplo más que se pide.
    pub dias_por_ejemplo: i32,
    /// Las acciones del guion que se cumplen en la matriz.
    pub numeros: String,
    pub mas: String,
    pub guerrero: String,
    pub proteger: String,
    pub estudiar: String,
    pub sin_sentido: String,
    /// Los dos signos cuyo orden decide la propuesta.
    pub signo_de_proteger: String,
    pub signo_de_estudiar: String,
    pub signos: Vec<Signo>,
    pub lecciones: Vec<Leccion>,
    #[serde(skip)]
    cuadros: Vec<Cuadro>,
}

/// Un signo de ellas: cómo se traza y qué dice.
#[derive(Debug, Clone, Deserialize)]
pub struct Signo {
    pub id: String,
    pub palabra: String,
    pub trazo: Vec<String>,
}

/// Lo que enseñan de una vez: unas cuantas cosas con sus signos.
#[derive(Debug, Clone, Deserialize)]
pub struct Leccion {
    pub id: String,
    /// Cómo se nombra en el cuaderno: «nombres de cosas».
    pub titulo: String,
    /// El hecho del guion desde el que se enseña.
    pub cuando: String,
    /// Las palabras entre las que el narrador duda.
    pub palabras: Vec<String>,
    pub muestras: Vec<Muestra>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Muestra {
    /// Lo que se ve: una línea del cuaderno.
    pub que: String,
    pub signos: Vec<String>,
}

/// Lo que el narrador tiene en la matriz antes de mandarlo.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Mesa {
    /// El destello que se está dibujando.
    pub lienzo: Cuadro,
    /// Los destellos ya puestos delante de ese.
    pub mensaje: Vec<Cuadro>,
    /// Ya se le avisó de que este mensaje no tiene vuelta.
    avisado: Option<Vec<Cuadro>>,
}

impl Mesa {
    /// Todo lo que saldría al mandarlo.
    pub fn destellos(&self) -> Vec<Cuadro> {
        let mut todo = self.mensaje.clone();
        if !self.lienzo.vacio() {
            todo.push(self.lienzo);
        }
        todo
    }

    pub fn borrar(&mut self) {
        *self = Mesa::default();
    }

    /// Con esos destellos ya puestos.
    pub fn con(mensaje: Vec<Cuadro>) -> Mesa {
        Mesa {
            mensaje,
            ..Default::default()
        }
    }
}

/// Lo que se puede hacer delante de la matriz.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Accion {
    /// Encender y apagar luces: lo lleva el juego.
    Dibujar,
    /// Poner algo ya sabido del cuaderno: lo lleva el juego.
    Sello,
    OtroDestello,
    Mandar,
    Borrar,
    /// Apuntar qué dice cada signo: lo lleva el juego.
    Anotar,
    /// Decirles de vuelta los signos que enseñaron juntos, ya apuntados.
    DeVuelta,
    /// La flecha y los puntos, ya sin dibujarlos.
    OtroEjemplo,
    Dejar,
}

/// Algo del cuaderno que se puede poner en la matriz sin dibujarlo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sello {
    Forma(Forma),
    Signo(usize),
}

/// Lo que se ve en el objeto plano de ellas cuando contestan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Vuelve {
    Cuadro(Cuadro),
    /// Tantas luces, en renglones.
    Luces(u8),
    /// Tres aros, uno dentro de otro: no cabe en la matriz.
    TresAros,
}

/// Lo que pasó al mandar algo.
#[derive(Debug, Clone, Default)]
pub struct Hecho {
    /// Lo que se cuenta en la propia hoja.
    pub texto: String,
    /// Lo que enseña su objeto plano.
    pub vuelve: Vec<Vuelve>,
    /// Lo que el narrador anota al margen.
    pub notas: Vec<String>,
    /// Lo que el guion contesta.
    pub sucesos: Vec<Suceso>,
    /// Días que pasaron abajo: los destellos y lo que cobre el guion.
    pub dias: i32,
}

fn clave(mundo: &Mundo, k: &str) -> i32 {
    mundo.claves.get(k).copied().unwrap_or(0)
}

fn poner(mundo: &mut Mundo, k: &str, v: i32) {
    mundo.claves.insert(k.to_owned(), v);
}

/// Un número pequeño, en letras y en masculino («un», «veintiún»).
fn letras(n: u32) -> String {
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

/// Un número de luces, dicho como se cuenta: «uno», «veintiuno».
fn cuenta(n: u8) -> String {
    match n {
        1 => "uno".to_owned(),
        21 => "veintiuno".to_owned(),
        n if n > 30 && n % 10 == 1 => format!("{}o", letras(n as u32)),
        n => letras(n as u32),
    }
}

/// Lo que ha pasado abajo, dicho como se dice: en días, en meses o en años.
pub fn abajo(dias: i32) -> String {
    match dias {
        i32::MIN..=0 => "nada".to_owned(),
        1 => "un día".to_owned(),
        2..=45 => format!("{} días", letras(dias as u32)),
        46..=75 => "un par de meses".to_owned(),
        76..=319 => format!("unos {} meses", letras((dias as u32 + 15) / 30)),
        320..=455 => "cerca de un año".to_owned(),
        456..=640 => "un año y medio".to_owned(),
        _ => format!("unos {} años", letras((dias as u32 + 182) / 365)),
    }
}

/// «a», «a y b», «a, b y c».
fn en_fila(cosas: &[String]) -> String {
    match cosas {
        [] => String::new(),
        [una] => una.clone(),
        [varias @ .., ultima] => {
            let y = if ultima
                .trim_start_matches(['«', '¿'])
                .starts_with(['i', 'I'])
            {
                "e"
            } else {
                "y"
            };
            format!("{} {y} {ultima}", varias.join(", "))
        }
    }
}

fn plural(n: u8, una: &str, varias: &str) -> String {
    match n {
        1 => una.to_owned(),
        n => format!("{} {varias}", letras(n as u32)),
    }
}

impl Matriz {
    pub fn leer(texto: &str) -> Result<Matriz, String> {
        let mut m: Matriz = ron::from_str(texto).map_err(|e| format!("matriz.ron: {e}"))?;
        m.cuadros = m
            .signos
            .iter()
            .map(|s| Cuadro::de(&s.trazo).map_err(|e| format!("matriz.ron, signo {}: {e}", s.id)))
            .collect::<Result<_, _>>()?;
        for l in &m.lecciones {
            for id in l.muestras.iter().flat_map(|mu| &mu.signos) {
                if m.signo(id).is_none() {
                    return Err(format!(
                        "matriz.ron: la lección {} usa el signo {id}, que no está",
                        l.id
                    ));
                }
            }
        }
        for id in [&m.signo_de_proteger, &m.signo_de_estudiar] {
            if m.signo(id).is_none() {
                return Err(format!("matriz.ron: falta el signo {id}"));
            }
        }
        Ok(m)
    }

    fn signo(&self, id: &str) -> Option<usize> {
        self.signos.iter().position(|s| s.id == id)
    }

    /// El trazo de un signo.
    pub fn trazo(&self, signo: usize) -> Cuadro {
        self.cuadros.get(signo).copied().unwrap_or_default()
    }

    /// Si una acción del guion se hace en la matriz y no con la tecla de
    /// mirar: el juego no la ofrece suelta.
    pub fn es_de_la_matriz(&self, accion: &str) -> bool {
        [
            &self.numeros,
            &self.mas,
            &self.guerrero,
            &self.proteger,
            &self.estudiar,
            &self.sin_sentido,
        ]
        .iter()
        .any(|a| a.as_str() == accion)
    }

    /// Si en este círculo hay matriz.
    pub fn abierta(&self, partida: &Partida) -> bool {
        partida
            .guion
            .descubrimientos
            .iter()
            .any(|d| d.id == self.numeros)
    }

    /// Si se está delante de ella.
    pub fn a_mano(&self, partida: &Partida) -> bool {
        partida.mundo.zona.as_deref() == Some(self.zona.as_str()) && self.abierta(partida)
    }

    // --- leer ---

    /// Lo que se lee en un destello. Leer no cuesta.
    pub fn leer_cuadro(&self, c: &Cuadro) -> Lectura {
        if c.vacio() {
            return Lectura::Vacio;
        }
        if let Some(signo) = self.cuadros.iter().position(|s| s == c) {
            return Lectura::Signo(signo);
        }
        if let Some(cuenta) = numeros(c) {
            return Lectura::Numeros(cuenta);
        }
        let grupos = grupos(c);
        let huecos = huecos(c);
        match (grupos.len(), huecos) {
            (1, 1) if es_triangulo(&grupos[0]) => return Lectura::Triangulo,
            (1, 1) => return Lectura::Aro,
            (2, 2) => {
                let (a, b) = (recuadro(&grupos[0]), recuadro(&grupos[1]));
                let dentro = |de: (usize, usize, usize, usize),
                              en: (usize, usize, usize, usize)| {
                    de.0 > en.0 && de.1 < en.1 && de.2 > en.2 && de.3 < en.3
                };
                if dentro(a, b) || dentro(b, a) {
                    return Lectura::AroEnAro;
                }
            }
            _ => {}
        }
        if let Some(rumbo) = flecha(c) {
            return Lectura::Flecha(rumbo);
        }
        if grupos.len() == 1 && huecos == 0 {
            if let Some(brazos) = figura(c, &grupos[0]) {
                return Lectura::Figura(brazos);
            }
            if es_triangulo(&grupos[0]) && anchos(&grupos[0])[0] == 1 {
                return Lectura::Triangulo;
            }
        }
        // Luces sueltas: ninguna toca a otra por un lado.
        let luces = c.encendidas();
        let suelta = |&(f, k): &(usize, usize)| {
            !(c.luz(f + 1, k)
                || c.luz(f, k + 1)
                || (f > 0 && c.luz(f - 1, k))
                || (k > 0 && c.luz(f, k - 1)))
        };
        if luces.len() >= 5 && luces.iter().all(suelta) {
            return Lectura::Muchos;
        }
        let sueltas = grupos.iter().filter(|g| g.len() == 1).count();
        let figuras = grupos.len() - sueltas;
        let cerradas = huecos.min(figuras);
        Lectura::Suelto {
            sueltas: sueltas as u8,
            cerradas: cerradas as u8,
            abiertas: (figuras - cerradas) as u8,
        }
    }

    /// Cómo se dice lo que se lee.
    pub fn decir(&self, partida: &Partida, lectura: &Lectura) -> String {
        match lectura {
            Lectura::Vacio => "nada".to_owned(),
            Lectura::Numeros(n) => n.iter().map(|n| cuenta(*n)).collect::<Vec<_>>().join(", "),
            Lectura::Aro => "un aro".to_owned(),
            Lectura::Triangulo => "un triángulo".to_owned(),
            Lectura::AroEnAro => "un aro dentro de otro".to_owned(),
            Lectura::Flecha(Rumbo::Derecha) => "una flecha hacia su objeto plano".to_owned(),
            Lectura::Flecha(_) => "una flecha hacia otro lado".to_owned(),
            Lectura::Figura(Brazos::Ninguno) => "una figura de pie".to_owned(),
            Lectura::Figura(Brazos::Uno) => "una figura de pie con un brazo en alto".to_owned(),
            Lectura::Figura(Brazos::Dos) => {
                "una figura de pie con los dos brazos en alto".to_owned()
            }
            Lectura::Muchos => "muchos puntos".to_owned(),
            Lectura::Signo(s) => self.como_lo_leo(partida, *s),
            Lectura::Suelto {
                sueltas,
                cerradas,
                abiertas,
            } => {
                let mut partes = Vec::new();
                if *sueltas > 0 {
                    partes.push(plural(*sueltas, "una luz suelta", "luces sueltas"));
                }
                if *cerradas > 0 {
                    partes.push(plural(*cerradas, "una figura cerrada", "figuras cerradas"));
                }
                if *abiertas > 0 {
                    partes.push(plural(*abiertas, "una figura abierta", "figuras abiertas"));
                }
                en_fila(&partes)
            }
        }
    }

    /// Un signo, como lo lee hoy el narrador: «agua» si lo sabe, «¿agua?»
    /// si lo supone.
    pub fn como_lo_leo(&self, partida: &Partida, signo: usize) -> String {
        if self.fijo(partida, signo) {
            format!("«{}»", self.signos[signo].palabra)
        } else {
            match self.nota(partida, signo) {
                Some(palabra) => format!("«¿{palabra}?»"),
                None => "un signo suyo que no entiendo".to_owned(),
            }
        }
    }

    /// Lo que se lee ahora en la matriz, para el cuaderno.
    pub fn se_lee(&self, partida: &Partida, mesa: &Mesa) -> String {
        let destellos = mesa.destellos();
        if destellos.is_empty() {
            return "La matriz está a oscuras.".to_owned();
        }
        let partes: Vec<String> = destellos
            .iter()
            .map(|c| self.decir(partida, &self.leer_cuadro(c)))
            .collect();
        format!("Se lee: {}.", partes.join("; "))
    }

    // --- las lecciones ---

    /// La lección que enseñó por primera vez un signo.
    fn de_que_leccion(&self, signo: usize) -> Option<usize> {
        let id = &self.signos[signo].id;
        self.lecciones
            .iter()
            .position(|l| l.muestras.iter().any(|m| m.signos.contains(id)))
    }

    /// Los signos que una lección enseña por primera vez.
    pub fn signos_de(&self, leccion: usize) -> Vec<usize> {
        (0..self.signos.len())
            .filter(|s| self.de_que_leccion(*s) == Some(leccion))
            .collect()
    }

    fn enseniada(&self, partida: &Partida, leccion: usize) -> bool {
        self.abierta(partida)
            && partida
                .mundo
                .hechos
                .contains(&self.lecciones[leccion].cuando)
    }

    /// Cuántas muestras de una lección se han visto ya.
    pub fn vistas(&self, partida: &Partida, leccion: usize) -> usize {
        if !self.enseniada(partida, leccion) {
            return 0;
        }
        let l = &self.lecciones[leccion];
        (1 + clave(&partida.mundo, &format!("mat_ve_{}", l.id)).max(0) as usize)
            .min(l.muestras.len())
    }

    /// Las muestras vistas de una lección.
    pub fn muestras(&self, partida: &Partida, leccion: usize) -> &[Muestra] {
        &self.lecciones[leccion].muestras[..self.vistas(partida, leccion)]
    }

    /// Si un signo ya salió en algo de lo enseñado.
    pub fn visto(&self, partida: &Partida, signo: usize) -> bool {
        let id = &self.signos[signo].id;
        (0..self.lecciones.len()).any(|l| {
            self.muestras(partida, l)
                .iter()
                .any(|m| m.signos.contains(id))
        })
    }

    pub fn fijo(&self, partida: &Partida, signo: usize) -> bool {
        clave(
            &partida.mundo,
            &format!("mat_fijo_{}", self.signos[signo].id),
        ) > 0
    }

    /// Las palabras entre las que se duda para un signo.
    pub fn palabras(&self, signo: usize) -> &[String] {
        self.de_que_leccion(signo)
            .map_or(&[], |l| &self.lecciones[l].palabras)
    }

    /// Lo que el narrador tiene apuntado para un signo.
    pub fn nota(&self, partida: &Partida, signo: usize) -> Option<&str> {
        let n = clave(
            &partida.mundo,
            &format!("mat_nota_{}", self.signos[signo].id),
        );
        let n = usize::try_from(n - 1).ok()?;
        self.palabras(signo).get(n).map(String::as_str)
    }

    /// Apunta (o borra) lo que el narrador cree que dice un signo. No cuesta.
    pub fn anotar(&self, partida: &mut Partida, signo: usize, palabra: Option<usize>) {
        if signo >= self.signos.len() || self.fijo(partida, signo) {
            return;
        }
        let k = format!("mat_nota_{}", self.signos[signo].id);
        match palabra.filter(|p| *p < self.palabras(signo).len()) {
            Some(p) => poner(&mut partida.mundo, &k, p as i32 + 1),
            None => {
                partida.mundo.claves.remove(&k);
            }
        }
    }

    /// Si a una acción le faltan todavía palabras suyas: sin sus signos, la
    /// propuesta no se puede decir.
    pub fn falta_aprender(&self, partida: &Partida, accion: &str) -> bool {
        let me_falta = |id: &str| self.signo(id).is_none_or(|s| !self.fijo(partida, s));
        accion == self.proteger
            && (me_falta(&self.signo_de_proteger) || me_falta(&self.signo_de_estudiar))
    }

    /// Los signos vistos que aún no se saben, en el orden en que se enseñaron.
    pub fn por_anotar(&self, partida: &Partida) -> Vec<usize> {
        let mut signos = Vec::new();
        for l in 0..self.lecciones.len() {
            for m in self.muestras(partida, l) {
                for id in &m.signos {
                    let Some(s) = self.signo(id) else { continue };
                    if !self.fijo(partida, s) && !signos.contains(&s) {
                        signos.push(s);
                    }
                }
            }
        }
        signos
    }

    /// La lección que se tiene delante: la primera con algo por saber y,
    /// si se sabe todo, la última enseñada.
    pub fn leccion_actual(&self, partida: &Partida) -> Option<usize> {
        let enseniadas: Vec<usize> = (0..self.lecciones.len())
            .filter(|l| self.enseniada(partida, *l))
            .collect();
        enseniadas
            .iter()
            .copied()
            .find(|l| self.signos_de(*l).iter().any(|s| !self.fijo(partida, *s)))
            .or(enseniadas.last().copied())
    }

    /// Los signos de la lección de delante que faltan por saber, si están
    /// todos apuntados: ya se les pueden decir de vuelta.
    pub fn apuntados(&self, partida: &Partida) -> Option<Vec<usize>> {
        let l = self.leccion_actual(partida)?;
        let faltan: Vec<usize> = self
            .signos_de(l)
            .into_iter()
            .filter(|s| !self.fijo(partida, *s))
            .collect();
        let listos = !faltan.is_empty()
            && faltan
                .iter()
                .all(|s| self.visto(partida, *s) && self.nota(partida, *s).is_some());
        listos.then_some(faltan)
    }

    /// Si a la lección de delante le quedan ejemplos por enseñar.
    fn queda_ejemplo(&self, partida: &Partida) -> Option<usize> {
        self.leccion_actual(partida).filter(|l| {
            self.vistas(partida, *l) < self.lecciones[*l].muestras.len()
                && self.signos_de(*l).iter().any(|s| !self.fijo(partida, *s))
        })
    }

    // --- el cuaderno ---

    /// Si el narrador ya tiene esa forma en el cuaderno.
    pub fn sabe(&self, partida: &Partida, forma: Forma) -> bool {
        clave(&partida.mundo, forma.clave()) > 0
    }

    /// Lo que se puede poner en la matriz sin dibujarlo: las formas ya
    /// dibujadas una vez y los signos que se saben o se suponen.
    pub fn sellos(&self, partida: &Partida) -> Vec<Sello> {
        let formas = Forma::TODAS
            .into_iter()
            .filter(|f| self.sabe(partida, *f))
            .map(Sello::Forma);
        let signos = (0..self.signos.len())
            .filter(|s| {
                self.visto(partida, *s)
                    && (self.fijo(partida, *s) || self.nota(partida, *s).is_some())
            })
            .map(Sello::Signo);
        formas.chain(signos).collect()
    }

    pub fn nombre_del_sello(&self, partida: &Partida, sello: Sello) -> String {
        match sello {
            Sello::Forma(f) => f.nombre().to_owned(),
            Sello::Signo(s) => format!("su signo {}", self.como_lo_leo(partida, s)),
        }
    }

    pub fn cuadro_del_sello(&self, sello: Sello) -> Cuadro {
        match sello {
            Sello::Forma(f) => f.cuadro(),
            Sello::Signo(s) => self.trazo(s),
        }
    }

    // --- hacer ---

    /// Lo que se puede hacer ahora, en el orden en que se lee.
    pub fn acciones(&self, partida: &Partida, mesa: &Mesa) -> Vec<Accion> {
        let mut a = vec![Accion::Dibujar];
        let lleno = mesa.mensaje.len() + 1 >= DESTELLOS;
        if !self.sellos(partida).is_empty() {
            a.push(Accion::Sello);
        }
        if !mesa.lienzo.vacio() && !lleno {
            a.push(Accion::OtroDestello);
        }
        if !mesa.destellos().is_empty() {
            a.extend([Accion::Mandar, Accion::Borrar]);
        }
        if !self.por_anotar(partida).is_empty() {
            a.push(Accion::Anotar);
        }
        if self.apuntados(partida).is_some() {
            a.push(Accion::DeVuelta);
        }
        if partida.mundo.hechos.contains(&self.mas) && self.queda_ejemplo(partida).is_some() {
            a.push(Accion::OtroEjemplo);
        }
        a.push(Accion::Dejar);
        a
    }

    /// Hace lo que se pide. Lo que lleva el juego no hace nada aquí.
    pub fn hacer(&self, accion: Accion, partida: &mut Partida, mesa: &mut Mesa) -> Hecho {
        match accion {
            Accion::OtroDestello => {
                if !mesa.lienzo.vacio() && mesa.mensaje.len() + 1 < DESTELLOS {
                    mesa.mensaje.push(mesa.lienzo);
                    mesa.lienzo = Cuadro::default();
                }
                Hecho::default()
            }
            Accion::Borrar => {
                mesa.borrar();
                Hecho::default()
            }
            Accion::Mandar => self.mandar(partida, mesa),
            Accion::DeVuelta => {
                let Some(signos) = self.apuntados(partida) else {
                    return Hecho::default();
                };
                *mesa = Mesa::con(signos.into_iter().map(|s| self.trazo(s)).collect());
                self.mandar(partida, mesa)
            }
            Accion::OtroEjemplo => {
                mesa.borrar();
                mesa.mensaje.push(Forma::Flecha.cuadro());
                mesa.lienzo = Forma::Muchos.cuadro();
                self.mandar(partida, mesa)
            }
            _ => Hecho::default(),
        }
    }

    /// Pone un sello en el destello que se está dibujando.
    pub fn sellar(&self, mesa: &mut Mesa, sello: Sello) {
        mesa.lienzo = self.cuadro_del_sello(sello);
    }

    fn se_ofrece(&self, partida: &Partida, accion: &str) -> bool {
        partida.al_alcance().contains(&accion)
    }

    /// Manda lo que hay en la matriz. Cada destello cuesta, se entienda o no.
    pub fn mandar(&self, partida: &mut Partida, mesa: &mut Mesa) -> Hecho {
        let destellos = mesa.destellos();
        if destellos.is_empty() {
            return Hecho {
                texto: "La matriz está a oscuras: no hay nada que mandar.".into(),
                ..Default::default()
            };
        }
        let lecturas: Vec<Lectura> = destellos.iter().map(|c| self.leer_cuadro(c)).collect();

        // La propuesta no tiene vuelta: antes de mandarla, se avisa. Avisar
        // no cuesta.
        if let Some(primero) = self.propuesta(partida, &lecturas)
            && mesa.avisado.as_ref() != Some(&destellos)
        {
            mesa.avisado = Some(destellos);
            let (antes, despues) = if primero == self.proteger {
                ("proteger", "estudiar")
            } else {
                ("estudiar", "proteger")
            };
            return Hecho {
                texto: format!(
                    "Todavía no lo mando. Así dicho, va primero {antes} y después {despues}. Lo que vaya primero es lo que harán primero, y de eso no se vuelve. Si es lo que quiero decir, «Mandarlo» una vez más."
                ),
                ..Default::default()
            };
        }

        let dias = self.dias_por_destello * destellos.len() as i32;
        let antes = clave(&partida.mundo, DIAS_ABAJO);
        let mut hecho = Hecho::default();
        *partida.mundo.claves.entry(DIAS_ABAJO.into()).or_insert(0) += dias;
        // Lo que sale bien dibujado una vez se queda en el cuaderno.
        for l in &lecturas {
            if let Some(forma) = Forma::de(l)
                && !self.sabe(partida, forma)
            {
                poner(&mut partida.mundo, forma.clave(), 1);
                hecho
                    .notas
                    .push(format!("Al cuaderno: {}.", forma.nombre()));
            }
        }
        self.contestar(partida, &lecturas, &destellos, &mut hecho);
        hecho.dias = clave(&partida.mundo, DIAS_ABAJO) - antes;
        mesa.borrar();
        hecho
    }

    /// Si el mensaje es la propuesta, cuál de las dos acciones del guion
    /// cumple: la del signo que vaya primero.
    fn propuesta(&self, partida: &Partida, lecturas: &[Lectura]) -> Option<&str> {
        if !(self.se_ofrece(partida, &self.proteger) || self.se_ofrece(partida, &self.estudiar)) {
            return None;
        }
        let mut signos = Vec::new();
        for l in lecturas {
            match l {
                // Solo con signos que ya se saben: no se propone a tientas.
                Lectura::Signo(s) if self.fijo(partida, *s) => signos.push(*s),
                _ => return None,
            }
        }
        let (proteger, estudiar) = (
            self.signo(&self.signo_de_proteger)?,
            self.signo(&self.signo_de_estudiar)?,
        );
        let puesto = |s: usize| signos.iter().position(|x| *x == s);
        let (p, e) = (puesto(proteger)?, puesto(estudiar)?);
        Some(if p < e {
            &self.proteger
        } else {
            &self.estudiar
        })
    }

    fn contestar(
        &self,
        partida: &mut Partida,
        lecturas: &[Lectura],
        destellos: &[Cuadro],
        hecho: &mut Hecho,
    ) {
        // La propuesta, ya avisada.
        if let Some(accion) = self.propuesta(partida, lecturas).map(str::to_owned) {
            hecho.texto = "El procesador lo dice en su lengua, despacio, en ese orden.".into();
            hecho.sucesos = partida.explorar(&accion);
            return;
        }
        match lecturas {
            [Lectura::Numeros(n)] => self.contestar_numeros(partida, n, destellos[0], hecho),
            [Lectura::Aro] | [Lectura::Triangulo] => {
                hecho.vuelve = vec![Vuelve::Cuadro(destellos[0])];
                hecho.texto = format!("Devuelve lo mismo: {}.", self.decir(partida, &lecturas[0]));
            }
            [Lectura::AroEnAro] => {
                hecho.vuelve = vec![Vuelve::TresAros];
                hecho.texto =
                    "Devuelve los dos aros. Y añade otro, más grande, alrededor de los dos.".into();
                poner(&mut partida.mundo, "mat_aros", 1);
                self.numeros_y_formas(partida, hecho);
            }
            [Lectura::Flecha(Rumbo::Derecha), Lectura::Muchos] => self.pedir_mas(partida, hecho),
            [Lectura::Figura(Brazos::Uno)] if self.se_ofrece(partida, &self.guerrero) => {
                hecho.texto =
                    "La figura se queda encendida en la matriz, con su brazo en alto.".into();
                hecho.sucesos = partida.explorar(&self.guerrero);
            }
            _ if lecturas.iter().all(|l| matches!(l, Lectura::Signo(_))) => {
                let signos: Vec<usize> = lecturas
                    .iter()
                    .filter_map(|l| match l {
                        Lectura::Signo(s) => Some(*s),
                        _ => None,
                    })
                    .collect();
                self.decir_de_vuelta(partida, &signos, hecho);
            }
            _ => {
                hecho.texto = format!(
                    "Miran las luces un rato. No contestan. En la matriz había {}.",
                    lecturas
                        .iter()
                        .map(|l| self.decir(partida, l))
                        .collect::<Vec<_>>()
                        .join("; ")
                );
            }
        }
    }

    fn contestar_numeros(
        &self,
        partida: &mut Partida,
        n: &[u8],
        destello: Cuadro,
        hecho: &mut Hecho,
    ) {
        match regla(n) {
            Regla::Primos(a, b) => {
                hecho.vuelve = vec![Vuelve::Luces(a), Vuelve::Luces(b)];
                hecho.texto = format!(
                    "Contesta {}. Después, {}. No solo cuenta: reconoce una regla.",
                    cuenta(a),
                    cuenta(b)
                );
                poner(&mut partida.mundo, "mat_primos", 1);
                self.numeros_y_formas(partida, hecho);
            }
            Regla::Paso(sigue) => {
                hecho.vuelve = vec![Vuelve::Luces(sigue)];
                hecho.texto = format!(
                    "Contesta {}. Sabe seguir una cuenta. ¿Verá una regla que no sea sumar siempre lo mismo?",
                    cuenta(sigue)
                );
            }
            Regla::Ninguna => {
                hecho.vuelve = vec![Vuelve::Cuadro(destello)];
                hecho.texto =
                    "Repite lo mismo, luz por luz, y espera. Ahí no hay ninguna regla que seguir."
                        .into();
            }
        }
    }

    /// Con la regla vista y los aros devueltos, el guion da por hecho el
    /// primer intercambio.
    fn numeros_y_formas(&self, partida: &mut Partida, hecho: &mut Hecho) {
        let mundo = &partida.mundo;
        if clave(mundo, "mat_primos") > 0
            && clave(mundo, "mat_aros") > 0
            && self.se_ofrece(partida, &self.numeros)
        {
            hecho.sucesos.extend(partida.explorar(&self.numeros));
        }
    }

    /// La flecha y los puntos: más.
    fn pedir_mas(&self, partida: &mut Partida, hecho: &mut Hecho) {
        if self.se_ofrece(partida, &self.mas) {
            // La primera vez lo cuenta el guion: se va a buscar con qué.
            hecho.texto = "Una flecha hacia su objeto plano y, después, muchos puntos: más.".into();
            hecho.sucesos = partida.explorar(&self.mas);
            if let Some(l) = self.queda_ejemplo(partida) {
                self.otra_muestra(partida, l, hecho);
            }
            return;
        }
        if !partida.mundo.hechos.contains(&self.mas) {
            hecho.texto =
                "Mira la flecha. Mira su objeto plano. No sabe de qué le pido más.".into();
            return;
        }
        match self.queda_ejemplo(partida) {
            Some(l) => {
                *partida.mundo.claves.entry(DIAS_ABAJO.into()).or_insert(0) +=
                    self.dias_por_ejemplo;
                self.otra_muestra(partida, l, hecho);
            }
            None => {
                hecho.texto =
                    "Pasa hojas, busca, y vuelve a enseñar lo de antes. De eso no hay más.".into();
            }
        }
    }

    fn otra_muestra(&self, partida: &mut Partida, leccion: usize, hecho: &mut Hecho) {
        let l = &self.lecciones[leccion];
        let vistas = self.vistas(partida, leccion);
        let Some(muestra) = l.muestras.get(vistas) else {
            return;
        };
        poner(
            &mut partida.mundo,
            &format!("mat_ve_{}", l.id),
            vistas as i32,
        );
        hecho.vuelve = muestra
            .signos
            .iter()
            .filter_map(|id| self.signo(id))
            .map(|s| Vuelve::Cuadro(self.trazo(s)))
            .collect();
        if !hecho.texto.is_empty() {
            hecho.texto.push(' ');
        }
        hecho.texto += &format!("Enseña otra cosa, con sus signos: {}", muestra.que);
    }

    /// Decirles de vuelta sus signos, con lo que el narrador cree que dicen.
    /// Asienten por grupos: los que se enseñaron juntos se saben juntos.
    fn decir_de_vuelta(&self, partida: &mut Partida, signos: &[usize], hecho: &mut Hecho) {
        hecho.vuelve = signos
            .iter()
            .map(|s| Vuelve::Cuadro(self.trazo(*s)))
            .collect();
        let dudosos: Vec<usize> = signos
            .iter()
            .copied()
            .filter(|s| !self.fijo(partida, *s))
            .collect();
        if dudosos.is_empty() {
            // Todo sabido y sin nada que pedir: palabras sueltas.
            if signos.len() >= 2 && self.se_ofrece(partida, &self.sin_sentido) {
                hecho.texto = "El procesador junta las palabras como puede.".into();
                hecho.sucesos = partida.explorar(&self.sin_sentido);
            } else if signos.len() >= 2 {
                hecho.texto =
                    "Lo leen. Se miran. Son palabras suyas, pero juntas no les dicen nada.".into();
            } else {
                hecho.texto = format!(
                    "Repite {}, despacio, y espera a que siga.",
                    self.como_lo_leo(partida, signos[0])
                );
            }
            return;
        }
        let mut asienten = Vec::new();
        let (mut fallo, mut a_medias) = (false, false);
        for l in 0..self.lecciones.len() {
            let pendientes: Vec<usize> = self
                .signos_de(l)
                .into_iter()
                .filter(|s| !self.fijo(partida, *s))
                .collect();
            if !pendientes.iter().any(|s| dudosos.contains(s)) {
                continue;
            }
            if !pendientes.iter().all(|s| dudosos.contains(s)) {
                a_medias = true;
                continue;
            }
            let bien = pendientes
                .iter()
                .all(|s| self.nota(partida, *s) == Some(self.signos[*s].palabra.as_str()));
            if !bien {
                fallo = true;
                continue;
            }
            for s in pendientes {
                poner(
                    &mut partida.mundo,
                    &format!("mat_fijo_{}", self.signos[s].id),
                    1,
                );
                asienten.push(format!("«{}»", self.signos[s].palabra));
            }
            hecho
                .notas
                .push(format!("Ya sé leer sus {}.", self.lecciones[l].titulo));
        }
        let mut texto =
            String::from("El procesador los dice en voz alta, como yo los tengo apuntados.");
        if !asienten.is_empty() {
            texto += &format!(
                " Asienten, despacio: {}. De esos ya no dudo.",
                en_fila(&asienten)
            );
        }
        if fallo {
            texto += if asienten.is_empty() {
                " La cría se ríe: algo de lo que tengo apuntado no es lo que es."
            } else {
                " A lo demás, la cría se ríe: algo de lo que tengo apuntado no es lo que es."
            };
        }
        if a_medias {
            texto += " Esperan más: los que enseñaron juntos hay que decírselos juntos.";
        }
        hecho.texto = texto;
    }

    // --- la hoja ---

    /// Lo que el guion ofrece ahora y se hace en la matriz, con sus palabras.
    fn lo_que_toca(&self, partida: &Partida) -> Option<String> {
        let alcance = partida.al_alcance();
        let accion = [&self.numeros, &self.mas, &self.guerrero, &self.proteger]
            .into_iter()
            .find(|a| alcance.contains(&a.as_str()))?;
        let que = &partida
            .guion
            .descubrimientos
            .iter()
            .find(|d| &d.id == accion)?
            .que;
        let mut texto = que.clone();
        if accion == &self.proteger
            && alcance.contains(&self.estudiar.as_str())
            && let Some(d) = partida
                .guion
                .descubrimientos
                .iter()
                .find(|d| d.id == self.estudiar)
        {
            texto = format!("{texto}\nO bien: {}", d.que);
        }
        if self.falta_aprender(partida, accion) {
            return Some(
                "Nora y Ada discuten qué hacer con nosotros. Tengo algo que proponer, y todavía no sé leer las palabras que usan. Primero, eso."
                    .to_owned(),
            );
        }
        Some(texto)
    }

    /// La página izquierda, renglón a renglón: el título, el hueco de la
    /// matriz, lo que enseñan (cada muestra en su renglón y, debajo, uno en
    /// blanco donde el juego dibuja sus signos) y, al pie, lo que se lee
    /// ahora en la matriz.
    pub fn pagina_izquierda(&self, partida: &Partida, mesa: &Mesa) -> String {
        let mut renglones = vec![String::new(); RENGLON_DE_LO_QUE_SE_LEE];
        renglones[0] = "La matriz de luces".to_owned();
        if let Some((titulo, muestras)) = self.lo_enseniado(partida) {
            renglones[RENGLON_DE_LO_ENSENIADO] = titulo;
            for (i, m) in muestras.iter().take(MUESTRAS_A_LA_VISTA).enumerate() {
                renglones[RENGLON_DE_LO_ENSENIADO + 1 + 2 * i] = m.que.clone();
            }
        }
        format!("{}\n{}", renglones.join("\n"), self.se_lee(partida, mesa))
    }

    /// Los renglones de lo enseñado: el título y, por cada muestra vista,
    /// lo que se vio. Debajo de cada uno el juego dibuja sus signos.
    pub fn lo_enseniado(&self, partida: &Partida) -> Option<(String, &[Muestra])> {
        let l = self.leccion_actual(partida)?;
        Some((
            format!("Lo que enseñan: {}", self.lecciones[l].titulo),
            self.muestras(partida, l),
        ))
    }

    /// La página derecha en el menú: qué hacer, lo que toca y lo último
    /// que pasó.
    pub fn pagina_del_menu(
        &self,
        partida: &Partida,
        mesa: &Mesa,
        cursor: usize,
        aviso: &str,
    ) -> String {
        let acciones = self.acciones(partida, mesa);
        let cursor = cursor.min(acciones.len().saturating_sub(1));
        let mut s = String::from("Qué hacer\n");
        for (i, a) in acciones.iter().enumerate() {
            let marca = if i == cursor { "»" } else { "·" };
            let renglon = match a {
                Accion::Dibujar => "Dibujar con luces",
                Accion::Sello => "Poner algo del cuaderno",
                Accion::OtroDestello => "Guardar este destello y empezar otro",
                Accion::Mandar => "Mandarlo",
                Accion::Borrar => "Apagar la matriz",
                Accion::Anotar => "Apuntar qué dice cada signo",
                Accion::DeVuelta => "Decirles de vuelta sus signos",
                Accion::OtroEjemplo => "Pedir otro ejemplo (flecha y puntos)",
                Accion::Dejar => "Dejar la matriz",
            };
            s += &format!("{marca} {renglon}\n");
        }
        s.push('\n');
        if aviso.is_empty() {
            match self.lo_que_toca(partida) {
                Some(que) => s += &que,
                None if self.apuntados(partida).is_some() => {
                    s += "Tengo apuntados todos estos. Si se los digo de vuelta, sabré si acierto.";
                }
                None if !self.por_anotar(partida).is_empty() => {
                    s += "Hay signos suyos que no sé leer. Compararlos con lo que enseñan, y apuntar qué dice cada uno.";
                }
                None => s += "Nadie espera nada de la matriz ahora mismo.",
            }
        } else {
            s += aviso;
        }
        let dias = clave(&partida.mundo, DIAS_ABAJO);
        if dias > 0 {
            s += &format!("\n\nAbajo ya van {}.", abajo(dias));
        }
        s
    }

    /// La página derecha mientras se dibuja.
    pub fn pagina_de_dibujar(&self) -> String {
        "Dibujar con luces\n\nCada luz se enciende o se apaga donde está el cursor. Con la tecla apretada, se pinta al pasar.\n\nNo hace falta que sea exacto: se lee por lo que parece. Renglones de luces seguidas, con uno a oscuras entre ellos, son una cuenta.\n\nMirar lo dibujado no cuesta. Mandarlo, sí.".to_owned()
    }

    /// La página derecha al elegir un sello.
    pub fn pagina_de_sellos(&self, partida: &Partida, cursor: usize) -> String {
        let sellos = self.sellos(partida);
        let cursor = cursor.min(sellos.len().saturating_sub(1));
        let mut s = String::from("Del cuaderno\n");
        for (i, sello) in sellos.iter().enumerate() {
            let marca = if i == cursor { "»" } else { "·" };
            s += &format!("{marca} {}\n", self.nombre_del_sello(partida, *sello));
        }
        s
    }

    /// La página derecha al anotar: el signo elegido y las palabras entre
    /// las que se duda.
    pub fn pagina_de_anotar(&self, partida: &Partida, signo: usize, cursor: usize) -> String {
        let palabras = self.palabras(signo);
        let mut s = String::from("¿Qué dice este signo?\n");
        let puesta = self.nota(partida, signo);
        for (i, p) in palabras.iter().enumerate() {
            let marca = if i == cursor { "»" } else { "·" };
            let ya = if puesta == Some(p.as_str()) {
                "  (apuntado)"
            } else {
                ""
            };
            s += &format!("{marca} {p}{ya}\n");
        }
        let marca = if cursor >= palabras.len() { "»" } else { "·" };
        s += &format!("{marca} no lo sé todavía\n");
        s += "\nApuntar no cuesta, y se puede cambiar. Saberlo es otra cosa: hay que decírselos de vuelta, juntos los que enseñaron juntos, y ver si asienten.";
        s
    }
}

/// Renglones que la página izquierda deja en blanco para la matriz.
pub const HUECO_DEL_DIBUJO: usize = 6;
/// El renglón donde se nombra lo que enseñan; debajo, dos por muestra.
pub const RENGLON_DE_LO_ENSENIADO: usize = HUECO_DEL_DIBUJO + 1;
/// Las muestras que caben a la vista.
pub const MUESTRAS_A_LA_VISTA: usize = 3;
/// El renglón donde se dice lo que se lee en la matriz.
pub const RENGLON_DE_LO_QUE_SE_LEE: usize = RENGLON_DE_LO_ENSENIADO + 1 + 2 * MUESTRAS_A_LA_VISTA;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::guion;

    fn matriz() -> Matriz {
        Matriz::leer(include_str!("../../../assets/progresion/matriz.ron")).unwrap()
    }

    /// Dentro de la cápsula, recién empezado el círculo.
    fn circulo_4() -> Partida {
        let g = guion::leer(include_str!("../../../assets/guion/circulo_4.ron")).unwrap();
        let mundo = Mundo {
            circulo_abierto: 4,
            ..Default::default()
        };
        let mut p = Partida::nueva(g, mundo, 7);
        p.mover_a(Some("capsula"));
        p
    }

    fn mandar(m: &Matriz, p: &mut Partida, destellos: &[Cuadro]) -> Hecho {
        let mut mesa = Mesa::con(destellos.to_vec());
        m.mandar(p, &mut mesa)
    }

    fn cuadro(filas: [&str; LADO]) -> Cuadro {
        Cuadro::de(&filas).unwrap()
    }

    fn primos() -> Cuadro {
        cuadro([
            "##.....", ".......", "###....", ".......", "#####..", ".......", "#######",
        ])
    }

    fn signo(m: &Matriz, id: &str) -> usize {
        m.signo(id).unwrap_or_else(|| panic!("falta el signo {id}"))
    }

    /// Apunta bien todos los signos de una lección y los dice de vuelta.
    fn aprender(m: &Matriz, p: &mut Partida, leccion: &str) -> Hecho {
        let l = m.lecciones.iter().position(|l| l.id == leccion).unwrap();
        let signos = m.signos_de(l);
        for s in &signos {
            let palabra = m
                .palabras(*s)
                .iter()
                .position(|w| *w == m.signos[*s].palabra);
            assert!(
                palabra.is_some(),
                "{} no está entre las palabras",
                m.signos[*s].palabra
            );
            m.anotar(p, *s, palabra);
        }
        let destellos: Vec<Cuadro> = signos.iter().map(|s| m.trazo(*s)).collect();
        mandar(m, p, &destellos)
    }

    /// Hace con la tecla de mirar todo lo que el guion ofrece y no es de la
    /// matriz, sin tocar lo que cierra caminos.
    fn lo_demas(m: &Matriz, p: &mut Partida) {
        const NO: [&str; 3] = [
            "irene_se_apoya",
            "volvio_a_los_veinte_minutos",
            "miro_hacia_la_ventana",
        ];
        for _ in 0..40 {
            let mut hizo = false;
            for zona in ["capsula", "sala"] {
                p.mover_a(Some(zona));
                let alcance: Vec<String> = p
                    .al_alcance()
                    .into_iter()
                    .filter(|a| !m.es_de_la_matriz(a) && !NO.contains(a))
                    .map(str::to_owned)
                    .collect();
                for a in alcance {
                    hizo |= !p.explorar(&a).is_empty();
                }
            }
            p.mover_a(Some("capsula"));
            if !hizo {
                break;
            }
        }
    }

    #[test]
    fn todo_lo_de_la_matriz_es_una_accion_del_guion_en_su_zona() {
        let m = matriz();
        let p = circulo_4();
        for accion in [
            &m.numeros,
            &m.mas,
            &m.guerrero,
            &m.proteger,
            &m.estudiar,
            &m.sin_sentido,
        ] {
            let d = p
                .guion
                .descubrimientos
                .iter()
                .find(|d| &d.id == accion)
                .unwrap_or_else(|| panic!("{accion} no está en el guion"));
            assert_eq!(d.zona, m.zona, "{accion} se hace en la matriz");
            assert!(m.es_de_la_matriz(accion));
        }
        assert!(!m.es_de_la_matriz("el_trapo"));
        // Cada lección empieza en una escena que el guion trae.
        for l in &m.lecciones {
            assert!(
                p.guion.escenas.iter().any(|e| e.id == l.cuando),
                "{} no es una escena del círculo",
                l.cuando
            );
        }
        assert!(m.a_mano(&p));
        // Y en otro círculo no hay matriz.
        let g = guion::leer(include_str!("../../../assets/guion/circulo_3.ron")).unwrap();
        let mut otro = Partida::nueva(g, Mundo::default(), 7);
        otro.mover_a(Some("capsula"));
        assert!(!m.a_mano(&otro));
    }

    #[test]
    fn los_signos_son_distintos_y_cada_uno_tiene_su_leccion() {
        let m = matriz();
        for (i, a) in m.cuadros.iter().enumerate() {
            assert!(!a.vacio());
            for (j, b) in m.cuadros.iter().enumerate().skip(i + 1) {
                assert_ne!(
                    a, b,
                    "{} y {} se trazan igual",
                    m.signos[i].id, m.signos[j].id
                );
            }
            // Ninguno se confunde con una forma del cuaderno.
            for f in Forma::TODAS {
                assert_ne!(*a, f.cuadro(), "{}", m.signos[i].id);
            }
            let l = m
                .de_que_leccion(i)
                .unwrap_or_else(|| panic!("{} no se enseña", m.signos[i].id));
            assert!(
                m.lecciones[l].palabras.contains(&m.signos[i].palabra),
                "«{}» no está entre las palabras de {}",
                m.signos[i].palabra,
                m.lecciones[l].id
            );
        }
        for l in &m.lecciones {
            assert!(
                (2..=MUESTRAS_A_LA_VISTA).contains(&l.muestras.len()),
                "{}",
                l.id
            );
            // Entre las palabras hay alguna de más: no vale descartar.
            let propias = m.signos_de(m.lecciones.iter().position(|x| x.id == l.id).unwrap());
            assert!(l.palabras.len() > propias.len(), "{}", l.id);
            for mu in &l.muestras {
                assert!(
                    mu.que.chars().count() <= 44,
                    "no cabe en un renglón: {}",
                    mu.que
                );
                assert!((1..=4).contains(&mu.signos.len()), "{}", mu.que);
            }
        }
    }

    #[test]
    fn las_muestras_bastan_para_deducir_cada_leccion() {
        // Con todas las muestras a la vista (y lo ya sabido de lecciones
        // anteriores), cada signo propio se distingue de los demás por las
        // muestras en que sale.
        let m = matriz();
        for (l, leccion) in m.lecciones.iter().enumerate() {
            let propios = m.signos_de(l);
            let huella = |s: usize| -> Vec<usize> {
                leccion
                    .muestras
                    .iter()
                    .map(|mu| mu.signos.iter().filter(|id| **id == m.signos[s].id).count())
                    .collect()
            };
            for (i, a) in propios.iter().enumerate() {
                for b in propios.iter().skip(i + 1) {
                    assert_ne!(
                        huella(*a),
                        huella(*b),
                        "{} y {} salen siempre juntos en {}",
                        m.signos[*a].id,
                        m.signos[*b].id,
                        leccion.id
                    );
                }
            }
        }
    }

    #[test]
    fn las_formas_del_cuaderno_se_leen_como_lo_que_son() {
        let m = matriz();
        let lee = |f: Forma| m.leer_cuadro(&f.cuadro());
        assert_eq!(lee(Forma::Aro), Lectura::Aro);
        assert_eq!(lee(Forma::Triangulo), Lectura::Triangulo);
        assert_eq!(lee(Forma::AroEnAro), Lectura::AroEnAro);
        assert_eq!(lee(Forma::Flecha), Lectura::Flecha(Rumbo::Derecha));
        assert_eq!(lee(Forma::Muchos), Lectura::Muchos);
        assert_eq!(lee(Forma::Guerrero), Lectura::Figura(Brazos::Uno));
        for f in Forma::TODAS {
            assert_eq!(Forma::de(&lee(f)), Some(f));
        }
        assert_eq!(m.leer_cuadro(&Cuadro::default()), Lectura::Vacio);
        for (i, c) in m.cuadros.iter().enumerate() {
            assert_eq!(m.leer_cuadro(c), Lectura::Signo(i));
        }
    }

    #[test]
    fn se_lee_por_rasgos_y_no_luz_por_luz() {
        let m = matriz();
        let lee = |filas: [&str; LADO]| m.leer_cuadro(&cuadro(filas));
        // La cuenta: da igual dónde empiece cada renglón.
        assert_eq!(m.leer_cuadro(&primos()), Lectura::Numeros(vec![2, 3, 5, 7]));
        assert_eq!(
            lee([
                ".......", "..#....", ".......", "...##..", ".......", ".###...", "......."
            ]),
            Lectura::Numeros(vec![1, 2, 3])
        );
        // Renglones pegados, o con un hueco dentro, ya no son una cuenta.
        assert!(!matches!(
            lee([
                "##.....", "###....", ".......", ".......", ".......", ".......", "......."
            ]),
            Lectura::Numeros(_)
        ));
        assert!(!matches!(
            lee([
                "#.#....", ".......", ".......", ".......", ".......", ".......", "......."
            ]),
            Lectura::Numeros(_)
        ));
        // Un aro pequeño, uno en rombo y uno grande son un aro.
        assert_eq!(
            lee([
                ".......", ".......", "..###..", "..#.#..", "..###..", ".......", "......."
            ]),
            Lectura::Aro
        );
        assert_eq!(
            lee([
                "...#...", "..#.#..", ".#...#.", "#.....#", ".#...#.", "..#.#..", "...#..."
            ]),
            Lectura::Aro
        );
        // Un aro sin cerrar no lo es.
        assert!(!matches!(
            lee([
                ".......", ".###...", ".#...#.", ".#...#.", ".#...#.", ".#####.", "......."
            ]),
            Lectura::Aro
        ));
        // Un triángulo relleno o hueco, y uno boca abajo.
        assert_eq!(
            lee([
                "...#...", "..###..", ".#####.", "#######", ".......", ".......", "......."
            ]),
            Lectura::Triangulo
        );
        assert_eq!(
            lee([
                ".......", "#######", ".#...#.", "..#.#..", "...#...", ".......", "......."
            ]),
            Lectura::Triangulo
        );
        // Una luz dentro de un aro no es un aro dentro de otro.
        assert!(!matches!(
            lee([
                "#######", "#.....#", "#.....#", "#..#..#", "#.....#", "#.....#", "#######"
            ]),
            Lectura::AroEnAro
        ));
        // Flechas: más corta, y hacia otros lados.
        assert_eq!(
            lee([
                ".......", "..#....", "...#...", ".####..", "...#...", "..#....", "......."
            ]),
            Lectura::Flecha(Rumbo::Derecha)
        );
        assert_eq!(
            lee([
                ".......", ".......", "..#....", ".#####.", "..#....", ".......", "......."
            ]),
            Lectura::Flecha(Rumbo::Izquierda)
        );
        assert_eq!(
            lee([
                "...#...", "..###..", "...#...", "...#...", "...#...", ".......", "......."
            ]),
            Lectura::Flecha(Rumbo::Arriba)
        );
        // Figuras: otro guerrero, con el otro brazo; con los dos; con ninguno.
        assert_eq!(
            lee([
                "#..#...", "#..#...", "#####..", "...#.#.", "...#...", "..#.#..", "..#.#.."
            ]),
            Lectura::Figura(Brazos::Uno)
        );
        assert_eq!(
            lee([
                "#..#..#", "#..#..#", "#######", "...#...", "...#...", "..#.#..", ".#...#."
            ]),
            Lectura::Figura(Brazos::Dos)
        );
        assert_eq!(
            lee([
                "...#...", "...#...", ".#####.", ".#.#.#.", "...#...", "..#.#..", ".#...#."
            ]),
            Lectura::Figura(Brazos::Ninguno)
        );
        // Y lo que no es nada, se dice como se ve.
        let p = circulo_4();
        let raro = lee([
            "#......", "..#....", ".......", "...##..", "...#...", ".......", "#......",
        ]);
        assert_eq!(
            m.decir(&p, &raro),
            "tres luces sueltas y una figura abierta"
        );
    }

    #[test]
    fn reglas_de_una_cuenta() {
        assert_eq!(regla(&[2, 3, 5, 7]), Regla::Primos(11, 13));
        assert_eq!(regla(&[3, 5, 7]), Regla::Primos(11, 13));
        assert_eq!(regla(&[2, 3, 5]), Regla::Primos(7, 11));
        assert_eq!(regla(&[1, 2, 3]), Regla::Paso(4));
        assert_eq!(regla(&[2, 4, 6]), Regla::Paso(8));
        assert_eq!(regla(&[7, 5, 3]), Regla::Paso(1));
        assert_eq!(regla(&[2, 3]), Regla::Ninguna);
        assert_eq!(regla(&[1, 4, 2]), Regla::Ninguna);
        assert_eq!(regla(&[3, 3, 3]), Regla::Ninguna);
    }

    #[test]
    fn los_numeros_y_las_formas_cumplen_lo_que_el_guion_pedia() {
        let m = matriz();
        let mut p = circulo_4();
        assert!(p.al_alcance().contains(&"numeros_y_formas"));
        let antes = clave(&p.mundo, DIAS_ABAJO);
        // Contar no basta.
        let h = mandar(
            &m,
            &mut p,
            &[cuadro([
                "#......", ".......", "##.....", ".......", "###....", ".......", ".......",
            ])],
        );
        assert_eq!(h.vuelve, vec![Vuelve::Luces(4)]);
        assert!(h.texto.starts_with("Contesta cuatro."), "{}", h.texto);
        assert_eq!(clave(&p.mundo, DIAS_ABAJO), antes + m.dias_por_destello);
        // Los primos, sí; pero falta la figura.
        let h = mandar(&m, &mut p, &[primos()]);
        assert_eq!(h.vuelve, vec![Vuelve::Luces(11), Vuelve::Luces(13)]);
        assert!(
            h.texto.starts_with("Contesta once. Después, trece."),
            "{}",
            h.texto
        );
        assert!(h.sucesos.is_empty());
        assert!(!p.mundo.hechos.contains("numeros_y_formas"));
        // Un aro solo vuelve igual.
        let h = mandar(&m, &mut p, &[Forma::Aro.cuadro()]);
        assert_eq!(h.vuelve, vec![Vuelve::Cuadro(Forma::Aro.cuadro())]);
        assert_eq!(h.notas, vec!["Al cuaderno: un aro.".to_owned()]);
        // El aro dentro del aro: ella añade el tercero, y el guion sigue.
        let h = mandar(&m, &mut p, &[Forma::AroEnAro.cuadro()]);
        assert_eq!(h.vuelve, vec![Vuelve::TresAros]);
        assert!(p.mundo.hechos.contains("numeros_y_formas"));
        assert!(p.mundo.fichas.contains("un_tercer_circulo"));
        assert!(p.mundo.hechos.contains("ensenando_nombres"));
        assert!(
            h.sucesos
                .iter()
                .any(|s| matches!(s, Suceso::Escena { escena } if escena == "pregunta_si_hay_mas"))
        );
        // Lo ya dibujado queda en el cuaderno.
        assert!(m.sellos(&p).contains(&Sello::Forma(Forma::AroEnAro)));
        assert!(!m.sellos(&p).contains(&Sello::Forma(Forma::Flecha)));
    }

    #[test]
    fn pedir_mas_es_una_flecha_y_muchos_puntos() {
        let m = matriz();
        let mut p = circulo_4();
        let pedir = [Forma::Flecha.cuadro(), Forma::Muchos.cuadro()];
        // Antes de que enseñe nada, no sabe de qué.
        let h = mandar(&m, &mut p, &pedir);
        assert!(h.sucesos.is_empty(), "{}", h.texto);
        assert!(m.lo_enseniado(&p).is_none());
        mandar(&m, &mut p, &[primos()]);
        mandar(&m, &mut p, &[Forma::AroEnAro.cuadro()]);
        // Ya enseña: una muestra a la vista.
        let (titulo, muestras) = m.lo_enseniado(&p).unwrap();
        assert!(titulo.contains("nombres de cosas"), "{titulo}");
        assert_eq!(muestras.len(), 1);
        assert!(
            !m.acciones(&p, &Mesa::default())
                .contains(&Accion::OtroEjemplo)
        );
        // La flecha hacia otro lado no pide nada.
        let izquierda = cuadro([
            ".......", ".......", "..#....", ".#####.", "..#....", ".......", ".......",
        ]);
        let h = mandar(&m, &mut p, &[izquierda, Forma::Muchos.cuadro()]);
        assert!(h.sucesos.is_empty());
        assert!(!p.mundo.hechos.contains("pidio_mas_ejemplos"));
        // La primera vez lo cuenta el guion y trae otra muestra. Se dice todo
        // lo que pasó abajo: los destellos y la ausencia del guion.
        let antes = clave(&p.mundo, DIAS_ABAJO);
        let h = mandar(&m, &mut p, &pedir);
        assert!(p.mundo.hechos.contains("pidio_mas_ejemplos"));
        assert!(p.mundo.hechos.contains("cuarenta_segundos"));
        assert_eq!(m.lo_enseniado(&p).unwrap().1.len(), 2);
        assert_eq!(clave(&p.mundo, DIAS_ABAJO), antes + h.dias);
        assert_eq!(abajo(h.dias), "un año y medio");
        // Después ya es un gesto sabido, y cada ejemplo cuesta.
        let mut mesa = Mesa::default();
        assert!(m.acciones(&p, &mesa).contains(&Accion::OtroEjemplo));
        let antes = clave(&p.mundo, DIAS_ABAJO);
        let h = m.hacer(Accion::OtroEjemplo, &mut p, &mut mesa);
        assert_eq!(m.lo_enseniado(&p).unwrap().1.len(), 3);
        assert_eq!(h.dias, 2 * m.dias_por_destello + m.dias_por_ejemplo);
        assert_eq!(clave(&p.mundo, DIAS_ABAJO), antes + h.dias);
        assert!(h.texto.contains(&m.lecciones[0].muestras[2].que));
        // Y cuando no quedan, no se ofrece.
        assert!(!m.acciones(&p, &mesa).contains(&Accion::OtroEjemplo));
    }

    #[test]
    fn los_signos_se_apuntan_gratis_y_se_saben_al_decirlos_juntos() {
        let m = matriz();
        let mut p = circulo_4();
        mandar(&m, &mut p, &[primos()]);
        mandar(&m, &mut p, &[Forma::AroEnAro.cuadro()]);
        let (arbol, agua, animal) = (signo(&m, "arbol"), signo(&m, "agua"), signo(&m, "animal"));
        // Solo se ven los de la primera muestra.
        assert_eq!(m.por_anotar(&p), vec![arbol, agua]);
        assert!(m.sellos(&p).iter().all(|s| matches!(s, Sello::Forma(_))));
        let palabra = |s: usize, w: &str| m.palabras(s).iter().position(|x| x == w);
        // Apuntar no cuesta y se puede cambiar.
        let dias = clave(&p.mundo, DIAS_ABAJO);
        m.anotar(&mut p, arbol, palabra(arbol, "agua"));
        assert_eq!(m.nota(&p, arbol), Some("agua"));
        assert_eq!(m.como_lo_leo(&p, arbol), "«¿agua?»");
        m.anotar(&mut p, agua, palabra(agua, "árbol"));
        assert_eq!(clave(&p.mundo, DIAS_ABAJO), dias);
        assert!(m.sellos(&p).contains(&Sello::Signo(arbol)));
        // Decir dos de tres: esperan más.
        let h = mandar(&m, &mut p, &[m.trazo(arbol), m.trazo(agua)]);
        assert!(h.texto.contains("juntos"), "{}", h.texto);
        assert!(!m.fijo(&p, arbol));
        // Pedir más y decir los tres, pero mal apuntados: no asienten.
        mandar(
            &m,
            &mut p,
            &[Forma::Flecha.cuadro(), Forma::Muchos.cuadro()],
        );
        assert_eq!(m.por_anotar(&p), vec![arbol, agua, animal]);
        m.anotar(&mut p, animal, palabra(animal, "animal"));
        let todos = [m.trazo(arbol), m.trazo(agua), m.trazo(animal)];
        let h = mandar(&m, &mut p, &todos);
        assert!(h.texto.contains("se ríe"), "{}", h.texto);
        assert!(!m.fijo(&p, animal), "o todos o ninguno");
        // Bien apuntados: asienten y ya se saben.
        m.anotar(&mut p, arbol, palabra(arbol, "árbol"));
        m.anotar(&mut p, agua, palabra(agua, "agua"));
        // Con todo apuntado se dicen de vuelta de una vez, sin dibujarlos.
        let mut mesa = Mesa::default();
        assert!(m.acciones(&p, &mesa).contains(&Accion::DeVuelta));
        let h = m.hacer(Accion::DeVuelta, &mut p, &mut mesa);
        assert_eq!(h.dias, 3 * m.dias_por_destello);
        assert!(
            h.texto.contains("«árbol», «agua» y «animal»"),
            "{}",
            h.texto
        );
        assert_eq!(h.notas, vec!["Ya sé leer sus nombres de cosas.".to_owned()]);
        assert!(m.fijo(&p, arbol) && m.fijo(&p, agua) && m.fijo(&p, animal));
        assert_eq!(m.como_lo_leo(&p, agua), "«agua»");
        assert!(m.por_anotar(&p).is_empty());
        // Lo sabido ya no se puede desapuntar.
        m.anotar(&mut p, agua, None);
        assert_eq!(m.como_lo_leo(&p, agua), "«agua»");
        assert!(!m.acciones(&p, &Mesa::default()).contains(&Accion::Anotar));
    }

    /// Lleva la partida hasta que Ada y Nora discuten, con todo aprendido.
    fn hasta_la_propuesta(m: &Matriz) -> Partida {
        let mut p = circulo_4();
        mandar(m, &mut p, &[primos()]);
        mandar(m, &mut p, &[Forma::AroEnAro.cuadro()]);
        mandar(m, &mut p, &[Forma::Flecha.cuadro(), Forma::Muchos.cuadro()]);
        assert!(aprender(m, &mut p, "cosas").texto.contains("Asienten"));
        lo_demas(m, &mut p);
        // La cría saluda; se le contesta con el guerrero.
        assert!(p.al_alcance().contains(&"dibujo_el_guerrero"));
        let h = mandar(m, &mut p, &[Forma::Guerrero.cuadro()]);
        assert!(
            p.mundo.hechos.contains("postura_del_guerrero"),
            "{}",
            h.texto
        );
        lo_demas(m, &mut p);
        assert!(
            p.mundo.hechos.contains("lo_que_ada_quiere"),
            "{:?}",
            p.al_alcance()
        );
        for l in ["nombres", "cartel", "discusion"] {
            let h = aprender(m, &mut p, l);
            assert!(h.texto.contains("Asienten"), "{l}: {}", h.texto);
        }
        p
    }

    #[test]
    fn la_propuesta_se_dice_con_sus_signos_y_el_orden_decide() {
        let m = matriz();
        let base = hasta_la_propuesta(&m);
        let sin_aprender = Partida::nueva(base.guion.clone(), Default::default(), 7);
        assert!(m.falta_aprender(&sin_aprender, "propuesta_proteger_primero"));
        assert!(!m.falta_aprender(&base, "propuesta_proteger_primero"));
        let (proteger, estudiar) = (signo(&m, "proteger"), signo(&m, "estudiar"));
        let (no, tocar) = (signo(&m, "no"), signo(&m, "tocar"));
        assert!(base.al_alcance().contains(&"propuesta_proteger_primero"));
        assert!(m.lo_que_toca(&base).unwrap().contains("O bien:"));

        // Proteger primero.
        let mut p = base.clone();
        let mut mesa = Mesa::con(vec![
            m.trazo(proteger),
            m.trazo(no),
            m.trazo(tocar),
            m.trazo(estudiar),
        ]);
        let dias = clave(&p.mundo, DIAS_ABAJO);
        let h = m.mandar(&mut p, &mut mesa);
        assert!(
            h.texto.contains("primero proteger y después estudiar"),
            "{}",
            h.texto
        );
        assert!(h.sucesos.is_empty());
        assert_eq!(clave(&p.mundo, DIAS_ABAJO), dias, "avisar no cuesta");
        assert_eq!(mesa.mensaje.len(), 4, "el mensaje sigue en la matriz");
        // Mandado otra vez, va, y se dice todo lo que cuesta.
        let h = m.mandar(&mut p, &mut mesa);
        assert_eq!(clave(&p.mundo, DIAS_ABAJO), dias + h.dias);
        assert!(p.mundo.hechos.contains("propuesta_proteger_primero"));
        assert!(p.mundo.hechos.contains("primero_proteger"));
        assert!(!p.mundo.hechos.contains("final_sobre_nosotros"));

        // Estudiar primero: el otro camino, también avisado.
        let mut p = base.clone();
        let mut mesa = Mesa::con(vec![m.trazo(estudiar), m.trazo(proteger)]);
        let h = m.mandar(&mut p, &mut mesa);
        assert!(
            h.texto.contains("primero estudiar y después proteger"),
            "{}",
            h.texto
        );
        assert!(!p.mundo.hechos.contains("propuesta_estudiar_primero"));
        // Si cambia el mensaje, se avisa de nuevo.
        mesa.mensaje = vec![m.trazo(proteger), m.trazo(estudiar)];
        let h = m.mandar(&mut p, &mut mesa);
        assert!(h.texto.contains("primero proteger"), "{}", h.texto);
        mesa.mensaje = vec![m.trazo(estudiar), m.trazo(proteger)];
        m.mandar(&mut p, &mut mesa);
        m.mandar(&mut p, &mut mesa);
        assert!(p.mundo.hechos.contains("propuesta_estudiar_primero"));
        assert!(p.mundo.hechos.contains("final_sobre_nosotros"));
    }

    #[test]
    fn sin_saber_los_signos_no_se_propone_a_tientas() {
        let m = matriz();
        let mut p = hasta_la_propuesta(&m);
        // Como si no los hubiera confirmado todavía.
        p.mundo.claves.remove("mat_fijo_proteger");
        p.mundo.claves.remove("mat_fijo_estudiar");
        let (proteger, estudiar) = (signo(&m, "proteger"), signo(&m, "estudiar"));
        let h = mandar(&m, &mut p, &[m.trazo(estudiar), m.trazo(proteger)]);
        // Los dice de vuelta, asienten, y nada más.
        assert!(h.texto.contains("Asienten"), "{}", h.texto);
        assert!(!p.mundo.hechos.contains("propuesta_estudiar_primero"));
        assert!(!p.mundo.hechos.contains("propuesta_proteger_primero"));
    }

    #[test]
    fn palabras_sueltas_sin_sentido_hacen_reir_a_la_cria() {
        let m = matriz();
        let mut p = hasta_la_propuesta(&m);
        assert!(p.al_alcance().contains(&"pregunto_por_que"));
        let (agua, no) = (signo(&m, "agua"), signo(&m, "no"));
        mandar(&m, &mut p, &[m.trazo(agua), m.trazo(no)]);
        assert!(p.mundo.hechos.contains("pregunto_por_que"));
        // La segunda vez ya no es un hecho nuevo.
        let h = mandar(&m, &mut p, &[m.trazo(agua), m.trazo(no)]);
        assert!(h.sucesos.is_empty());
        assert!(h.texto.contains("no les dicen nada"), "{}", h.texto);
    }

    #[test]
    fn lo_que_pasa_abajo_se_dice_en_palabras() {
        assert_eq!(abajo(0), "nada");
        assert_eq!(abajo(11), "once días");
        assert_eq!(abajo(22), "veintidós días");
        assert_eq!(abajo(60), "un par de meses");
        assert_eq!(abajo(200), "unos siete meses");
        assert_eq!(abajo(365), "cerca de un año");
        assert_eq!(abajo(600), "un año y medio");
        assert_eq!(abajo(1100), "unos tres años");
        assert_eq!(cuenta(1), "uno");
        assert_eq!(cuenta(11), "once");
        assert_eq!(cuenta(21), "veintiuno");
        assert_eq!(cuenta(31), "treinta y uno");
        assert_eq!(
            en_fila(&["«Ada»".into(), "«Irene»".into()]),
            "«Ada» e «Irene»"
        );
    }

    #[test]
    fn la_hoja_dice_que_hacer_que_toca_y_que_se_lee() {
        let m = matriz();
        let mut p = circulo_4();
        let mut mesa = Mesa::default();
        let izquierda = m.pagina_izquierda(&p, &mesa);
        assert!(izquierda.starts_with("La matriz de luces\n"));
        assert!(izquierda.ends_with("La matriz está a oscuras."));
        let derecha = m.pagina_del_menu(&p, &mesa, 0, "");
        assert!(
            derecha.starts_with("Qué hacer\n» Dibujar con luces\n· Dejar la matriz\n"),
            "{derecha}"
        );
        // Lo que toca, con las palabras del guion.
        assert!(derecha.contains("los primos"), "{derecha}");
        // Con algo dibujado se puede mandar, y se lee sin mandarlo.
        mesa.lienzo = primos();
        assert_eq!(
            m.acciones(&p, &mesa),
            vec![
                Accion::Dibujar,
                Accion::OtroDestello,
                Accion::Mandar,
                Accion::Borrar,
                Accion::Dejar
            ]
        );
        assert!(
            m.pagina_izquierda(&p, &mesa)
                .ends_with("Se lee: dos, tres, cinco, siete.")
        );
        m.hacer(Accion::OtroDestello, &mut p, &mut mesa);
        assert!(mesa.lienzo.vacio() && mesa.mensaje.len() == 1);
        mesa.lienzo = Forma::Aro.cuadro();
        assert!(
            m.se_lee(&p, &mesa)
                .ends_with("dos, tres, cinco, siete; un aro.")
        );
        // Lo último que pasó se lee en el sitio de lo que toca.
        let h = m.hacer(Accion::Mandar, &mut p, &mut mesa);
        assert!(mesa.destellos().is_empty());
        let derecha = m.pagina_del_menu(&p, &mesa, 0, &h.texto);
        assert!(derecha.contains("No contestan"), "{derecha}");
        assert!(
            derecha.ends_with("Abajo ya van veintidós días."),
            "{derecha}"
        );
        // No caben más destellos de la cuenta.
        for _ in 0..DESTELLOS + 2 {
            mesa.lienzo = Forma::Aro.cuadro();
            m.hacer(Accion::OtroDestello, &mut p, &mut mesa);
        }
        assert_eq!(mesa.destellos().len(), DESTELLOS);
    }
}
