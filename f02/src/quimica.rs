//! Etapa 1 de F-02: la química del planeta.
//!
//! ADN de 4 bases -> codones -> 63 aminoácidos y una señal de fin -> proteínas -> funciones.
//! Las tablas (qué propiedades tiene cada aminoácido, qué tramos forman dominios, qué hace cada
//! dominio) salen de la semilla del planeta: aquí está el generador, no las tablas.
//! Regla de oro: variedad enorme pero continua. Secuencias parecidas dan funciones parecidas.
use crate::azar::Azar;

pub const N_AA: usize = 64; // 63 aminoácidos + la señal de fin (índice FIN)
pub const FIN: u8 = 63;
pub const N_PROP: usize = 40; // propiedades de cada aminoácido
pub const N_FUN: usize = 40; // dimensiones de función de una proteína
pub const N_ELEM: usize = 24;
pub const N_DET: usize = 256; // detectores de dominios
pub const VENTANA: usize = 6;
pub const N_FIRMA: usize = 16;

pub const NOMBRES_FUN: [&str; N_FUN] = [
    "rigidez", "elasticidad", "contracción", "conducción de señales", "sensible a la luz", "sensible a sustancias",
    "sensible a la presión", "sensible al calor", "secreción", "adherencia", "densidad", "transparencia",
    "pigmento rojo", "pigmento verde", "pigmento azul", "capta luz para energía", "rompe moléculas", "une moléculas",
    "transporta sustancias", "almacena energía", "fija minerales", "aísla del agua", "aguanta el frío", "aguanta el calor",
    "aguanta la sequedad", "aguanta la radiación", "aguanta la acidez", "lee ADN", "enciende genes", "apaga genes",
    "copia ADN", "repara", "reconoce lo ajeno", "daña membranas", "bloquea señales", "forma canales",
    "produce luz", "produce electricidad", "pegamento entre células", "señal entre células",
];

pub struct Quimica {
    #[allow(dead_code)]
    pub semilla: u64,
    /// propiedades de cada aminoácido, de -1000 a 1000
    pub aa: [[i32; N_PROP]; N_AA],
    /// átomos de cada elemento que contiene cada aminoácido (la materia se conserva)
    pub atomos: [[u8; N_ELEM]; N_AA],
    det: Vec<Detector>,
    firma: [[i32; N_FUN]; N_FIRMA],
    /// proteínas ya plegadas: plegar es caro y casi todos los genes de una cría son los del padre
    /// la misma tabla de los detectores, ordenada por posición y aminoácido: una fila de 256 números
    por_aa: Vec<[i32; N_DET]>,
    memoria: std::cell::RefCell<std::collections::HashMap<Vec<u8>, Proteina, std::hash::BuildHasherDefault<Rapido>>>,
}

struct Detector {
    prop: [[u8; 4]; VENTANA],
    peso: [[i32; 4]; VENTANA],
    umbral: i64,
    techo: i64,
    efecto: [(u8, i32); 3],
    /// lo mismo que prop y peso, ya multiplicado: cuánto aporta cada aminoácido en cada posición
    tabla: [[i32; N_AA]; VENTANA],
    /// lo máximo que pueden sumar las posiciones que siguen a cada una: permite descartar un tramo
    /// sin terminar de mirarlo cuando ya no puede superar el umbral
    resto: [i64; VENTANA],
}

#[derive(Clone, Debug)]
pub struct Proteina {
    pub largo: usize,
    pub funcion: [i32; N_FUN],
    pub firma: [i32; N_FIRMA],
    pub atomos: [u32; N_ELEM],
    pub dominios: u32,
}

impl Quimica {
    /// entradas y bytes aproximados de la memoria de plegado (para medir memoria)
    pub fn memo_info(&self) -> (usize, usize) { let m = self.memoria.borrow(); (m.len(), m.iter().map(|(k, _)| k.capacity() + std::mem::size_of::<Proteina>() + 48).sum()) }
    pub fn memo_vaciar(&self) { self.memoria.borrow_mut().clear(); self.memoria.borrow_mut().shrink_to_fit(); }
    pub fn generar(semilla: u64) -> Self {
        let mut r = Azar::nuevo(semilla);
        // Aminoácidos por familias: los que comparten las dos primeras bases del codón se parecen,
        // así un cambio en la tercera base suele alterar poco (como en el código genético real).
        let mut aa = [[0i32; N_PROP]; N_AA];
        for b1 in 0..4 {
            let mut superfam = [0i32; N_PROP];
            for p in superfam.iter_mut() {
                *p = r.campana(450);
            }
            for b2 in 0..4 {
                let mut centro = [0i32; N_PROP];
                for (p, c) in centro.iter_mut().enumerate() {
                    *c = superfam[p] + r.campana(600);
                }
                for b3 in 0..4 {
                    let i = b1 * 16 + b2 * 4 + b3;
                    for p in 0..N_PROP {
                        aa[i][p] = (centro[p] + r.campana(220)).clamp(-1000, 1000);
                    }
                }
            }
        }
        // Composición en átomos: cuatro elementos comunes siempre, y algunos escasos según el aminoácido.
        let mut atomos = [[0u8; N_ELEM]; N_AA];
        for a in atomos.iter_mut() {
            a[0] = r.entre(2, 9) as u8;
            a[1] = r.entre(3, 14) as u8;
            a[2] = r.entre(1, 4) as u8;
            a[3] = r.entre(1, 4) as u8;
            for e in a.iter_mut().skip(4) {
                if r.prob(1, 9) {
                    *e = r.entre(1, 2) as u8;
                }
            }
        }
        let mut q = Quimica { semilla, aa, atomos, det: Vec::new(), firma: [[0; N_FUN]; N_FIRMA], por_aa: Vec::new(), memoria: Default::default() };
        // Detectores de dominios: cada uno mira tramos de 6 aminoácidos y responde a un patrón de propiedades.
        for _ in 0..N_DET {
            let mut d = Detector { prop: [[0; 4]; VENTANA], peso: [[0; 4]; VENTANA], umbral: 0, techo: 1, efecto: [(0, 0); 3], tabla: [[0; N_AA]; VENTANA], resto: [0; VENTANA] };
            for pos in 0..VENTANA {
                for j in 0..4 {
                    d.prop[pos][j] = r.hasta(N_PROP as u32) as u8;
                    d.peso[pos][j] = r.entre(-8, 8);
                }
            }
            for pos in 0..VENTANA {
                for a in 0..N_AA {
                    d.tabla[pos][a] = (0..4).map(|j| d.peso[pos][j] * q.aa[a][d.prop[pos][j] as usize]).sum();
                }
            }
            // El umbral se calibra con tramos al azar: un dominio es raro. Solo 1 de cada 5.000 tramos
            // lo forma, así que una proteína al azar de 200 aminoácidos tiene cada dominio con un 4%.
            let mut muestras: Vec<i64> = (0..60_000)
                .map(|_| {
                    let v: [u8; VENTANA] = std::array::from_fn(|_| r.hasta(63) as u8);
                    q.puntaje(&d, &v)
                })
                .collect();
            muestras.sort();
            d.umbral = muestras[59_988];
            d.techo = ((d.umbral - muestras[30_000]) / 3).max(1);
            for e in d.efecto.iter_mut() {
                *e = (r.hasta(N_FUN as u32) as u8, r.entre(250, 900) * if r.prob(1, 4) { -1 } else { 1 });
            }
            for pos in (0..VENTANA - 1).rev() {
                d.resto[pos] = d.resto[pos + 1] + *d.tabla[pos + 1].iter().max().unwrap() as i64;
            }
            q.det.push(d);
        }
        for f in q.firma.iter_mut() {
            for v in f.iter_mut() {
                *v = if r.prob(1, 4) { r.entre(-6, 6) } else { 0 };
            }
        }
        q.por_aa = vec![[0; N_DET]; VENTANA * N_AA];
        for (nd, d) in q.det.iter().enumerate() {
            for pos in 0..VENTANA { for a in 0..N_AA { q.por_aa[pos * N_AA + a][nd] = d.tabla[pos][a]; } }
        }
        q
    }

    #[inline]
    fn puntaje(&self, d: &Detector, tramo: &[u8]) -> i64 {
        let mut s = 0i32;
        for pos in 0..VENTANA {
            s += d.tabla[pos][tramo[pos] as usize];
        }
        s as i64
    }

    /// Lee ADN (bases 0..3) desde `inicio` hasta la señal de fin o el final. Devuelve los aminoácidos.
    pub fn traducir(&self, adn: &[u8], inicio: usize) -> Vec<u8> {
        let mut p = Vec::new();
        let mut i = inicio;
        while i + 2 < adn.len() {
            let c = adn[i] * 16 + adn[i + 1] * 4 + adn[i + 2];
            if c == FIN {
                break;
            }
            p.push(c);
            i += 3;
        }
        p
    }

    /// Pliega una cadena de aminoácidos: calcula qué sabe hacer.
    pub fn plegar(&self, sec: &[u8]) -> Proteina {
        if let Some(p) = self.memoria.borrow().get(sec) { return p.clone(); }
        let p = self.plegar_de_cero(sec);
        let mut m = self.memoria.borrow_mut();
        if m.len() >= 40_000 { m.clear(); } // tope de memoria; no cambia ningún resultado
        m.insert(sec.to_vec(), p.clone());
        p
    }

    fn plegar_de_cero(&self, sec: &[u8]) -> Proteina {
        let n = sec.len();
        let mut pr = Proteina { largo: n, funcion: [0; N_FUN], firma: [0; N_FIRMA], atomos: [0; N_ELEM], dominios: 0 };
        if n == 0 {
            return pr;
        }
        // 1. carácter general: el promedio de sus aminoácidos pesa poco
        let mut suma = [0i64; N_PROP];
        for &a in sec {
            for p in 0..N_PROP {
                suma[p] += self.aa[a as usize][p] as i64;
            }
            for e in 0..N_ELEM {
                pr.atomos[e] += self.atomos[a as usize][e] as u32;
            }
        }
        for p in 0..N_FUN {
            pr.funcion[p] = (suma[p] / n as i64 / 4) as i32;
        }
        // 2. dominios: cada detector busca su mejor tramo; el orden de los aminoácidos importa
        if n >= VENTANA {
            // se recorren los tramos una sola vez sumando los 256 detectores a la par: las mismas
            // cuentas que antes, ordenadas para que el procesador las haga de a varias
            let mut mejores = [i32::MIN; N_DET];
            for w in sec.windows(VENTANA) {
                let mut acc = self.por_aa[w[0] as usize];
                for pos in 1..VENTANA {
                    let t = &self.por_aa[pos * N_AA + w[pos] as usize];
                    for k in 0..N_DET { acc[k] += t[k]; }
                }
                for k in 0..N_DET { if acc[k] > mejores[k] { mejores[k] = acc[k]; } }
            }
            for (nd, d) in self.det.iter().enumerate() {
                let mejor = mejores[nd] as i64;
                let act = (mejor - d.umbral).clamp(0, d.techo);
                if act > 0 {
                    pr.dominios += 1;
                    for &(f, v) in &d.efecto {
                        pr.funcion[f as usize] += (v as i64 * act / d.techo) as i32;
                    }
                }
            }
        }
        for f in pr.funcion.iter_mut() {
            *f = (*f).clamp(-3000, 3000);
        }
        // 3. firma de superficie: con quién encaja
        for (k, fila) in self.firma.iter().enumerate() {
            let mut s = 0i64;
            for p in 0..N_FUN {
                s += (fila[p] * pr.funcion[p]) as i64;
            }
            pr.firma[k] = (s / 16) as i32;
        }
        pr
    }

    /// Afinidad entre dos proteínas, de 0 a 1000: encajan cuando sus superficies son complementarias.
    pub fn afinidad(a: &Proteina, b: &Proteina) -> i32 {
        let (mut dif, mut tam) = (0i64, 1i64);
        for k in 0..N_FIRMA {
            dif += ((a.firma[k] + b.firma[k]) as i64).abs();
            tam += (a.firma[k] as i64).abs() + (b.firma[k] as i64).abs();
        }
        (1000 - dif * 1000 / tam).clamp(0, 1000) as i32
    }
}

/// Distancia entre lo que hacen dos proteínas, en tanto por mil del tamaño de la primera.
pub fn cambio(a: &Proteina, b: &Proteina) -> i64 {
    let (mut dif, mut tam) = (0i64, 1i64);
    for p in 0..N_FUN {
        dif += ((a.funcion[p] - b.funcion[p]) as i64).abs();
        tam += (a.funcion[p] as i64).abs();
    }
    dif * 1000 / tam
}

/// Función de dispersión sencilla y veloz para la memoria de proteínas (no decide ningún resultado).
#[derive(Default)]
pub struct Rapido(u64);
impl std::hash::Hasher for Rapido {
    fn finish(&self) -> u64 { self.0 }
    fn write(&mut self, bytes: &[u8]) {
        let mut h = self.0 ^ 0xcbf29ce484222325;
        for trozo in bytes.chunks(8) {
            let mut v = 0u64;
            for (k, &b) in trozo.iter().enumerate() { v |= (b as u64) << (8 * k); }
            h = (h ^ v).wrapping_mul(0x9E3779B97F4A7C15).rotate_left(23);
        }
        self.0 = h;
    }
}
