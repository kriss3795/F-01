//! Etapa 6 de F-02: del cuerpo a la conducta.
//!
//! No hay cerebro dibujado. Cada célula que siente, conduce o actúa es un nodo; las conexiones
//! salen de qué células se tocan (y, entre células conductoras, de las que quedan cerca) y de sus
//! proteínas. Un ser sin tejido conductor igual responde: sus células se pasan señales químicas
//! de vecina a vecina, más débiles. Lo aprendido en vida vive en `plastico`, que nace en cero en
//! cada ser y jamás se copia a la cría: selección natural, no Lamarck.
use crate::cuerpo::*;

const UMBRAL: i32 = 10;
/// Solo para pruebas de control: construir los sistemas como si ningún tejido condujera señales.
pub static SIN_CONDUCCION: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// SOLO PRUEBAS: el tejido conductor conserva sus conexiones (alcance y fuerza) pero su señal llega tarde, como la química
pub static CONDUCCION_LENTA: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// lo que una célula puede hacer hacia fuera: contraer, secretar, dar luz, dar electricidad,
/// soltar células reproductoras, entregar reserva, agarrarse
pub const N_EFECTO: usize = 7;
const F_EFECTO: [usize; N_EFECTO] = [2, 8, 36, 37, 30, 19, 9];
pub const NOMBRES_EFECTO: [&str; N_EFECTO] = ["contraer", "secretar", "dar luz", "dar electricidad", "soltar células reproductoras", "entregar reserva", "agarrarse"];

/// Un poco de una proteína ya hace bastante y mucho no hace infinito: rendimiento con tope.
fn rinde(p: i32, maximo: i64) -> i32 {
    (maximo * p as i64 / (p as i64 + 300)) as i32
}

#[derive(Clone, Default)]
struct Nodo {
    sens: [i32; 4],
    /// -1 izquierda, 0 centro, 1 derecha
    lado: i8,
    efecto: [i32; N_EFECTO],
    marcapasos: i32,
    plasticidad: i32,
}

#[derive(Clone, Default)]
pub struct Sistema {
    nodos: Vec<Nodo>,
    /// (de, a, peso heredado)
    aristas: Vec<(u16, u16, i32)>,
    /// por conexión: sale de una célula conductora, así que llega en el mismo instante; las demás
    /// son señales químicas entre vecinas y llegan al instante siguiente
    rapidas: Vec<bool>,
    act: Vec<i32>,
    /// lo aprendido en vida, en milésimas de peso: empieza en cero y no se hereda
    pub plastico: Vec<i32>,
    pub sensores: usize,
    pub conductoras: usize,
    pub efectoras: usize,
    /// espacio de trabajo reutilizado en cada instante (no es estado: no se guarda)
    borrador: [Vec<i64>; 2],
    previo: Vec<i32>,
    pub hay_rapidas: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Salidas {
    /// empuje hecho por el lado izquierdo y por el derecho
    pub empuje: [i64; 2],
    pub efecto: [i64; N_EFECTO],
    /// energía gastada en actividad en este instante
    pub gasto: i64,
    /// lo que las células contráctiles hicieron en total, coordinadas o no (es lo que cuesta)
    pub esfuerzo: i64,
}

impl Salidas {
    pub fn giro(&self) -> i64 {
        self.empuje[1] - self.empuje[0]
    }
}

/// `expuesta`: qué células dan al exterior, tal como lo calcula la fisiología (una sola definición).
pub fn construir(c: &Cuerpo, expuesta: &[u8]) -> Sistema {
    let sin = SIN_CONDUCCION.load(std::sync::atomic::Ordering::Relaxed);
    let (mut x0, mut x1) = (LADO as i32, 0i32);
    for &(x, _) in &c.pos { x0 = x0.min(x as i32); x1 = x1.max(x as i32); }
    let mut indice = vec![u16::MAX; c.pos.len()];
    let mut nodos: Vec<Nodo> = Vec::new();
    let mut de_celula: Vec<usize> = Vec::new();
    let (mut sensores, mut conductoras, mut efectoras) = (0, 0, 0);
    for (k, f) in c.celulas.iter().enumerate() {
        let x = c.pos[k].0 as i32;
        let expuesta = expuesta.get(k).map_or(false, |&v| v > 0);
        let mut sens = [0i32; 4];
        if expuesta { for s in 0..4 { if f[4 + s] > UMBRAL { sens[s] = rinde(f[4 + s], 1000); } } }
        let mut efecto = [0i32; N_EFECTO];
        for e in 0..N_EFECTO { if f[F_EFECTO[e]] > UMBRAL { efecto[e] = rinde(f[F_EFECTO[e]], 2000); } }
        let conduce = f[3] > UMBRAL && !sin;
        let (es_s, es_e) = (sens.iter().any(|&v| v > 0), efecto.iter().any(|&v| v > 0));
        if !(es_s || es_e || conduce) { continue; }
        sensores += es_s as usize; conductoras += conduce as usize; efectoras += es_e as usize;
        indice[k] = nodos.len() as u16;
        de_celula.push(k);
        let d = 2 * x - (x0 + x1);
        nodos.push(Nodo { sens, lado: d.signum() as i8, efecto, marcapasos: f[37].max(0) / 4, plasticidad: f[17].clamp(0, 2000) });
    }
    let mut aristas = Vec::new();
    let mut rapidas = Vec::new();
    for (a, &ka) in de_celula.iter().enumerate() {
        let fa = &c.celulas[ka];
        // con tope, como todo lo demás: un poco de proteína ya comunica (antes los pesos salían casi en cero)
        let emite = rinde(fa[39].max(0) + if sin { 0 } else { fa[3].max(0) }, 2000) as i64;
        if emite == 0 { continue; }
        let signo = if fa[34] > fa[39] { -1 } else { 1 };
        let conduce_a = fa[3] > UMBRAL && !sin;
        for (b, &kb) in de_celula.iter().enumerate() {
            if a == b { continue; }
            let fb = &c.celulas[kb];
            let dist = (c.pos[ka].0 as i32 - c.pos[kb].0 as i32).abs() + (c.pos[ka].1 as i32 - c.pos[kb].1 as i32).abs();
            let conduce_b = fb[3] > UMBRAL && !sin;
            // vecinas se tocan; dos células conductoras alcanzan un poco más lejos
            let alcance = if conduce_a && conduce_b { 3 } else { 1 };
            if dist > alcance { continue; }
            let recibe = 300 + rinde(fb[35].max(0), 2000) as i64;
            let mut w = signo * emite * recibe / 1000;
            if !conduce_a { w /= 4; } // señal química de célula a célula: lenta y débil
            if w != 0 { aristas.push((a as u16, b as u16, w.clamp(-1500, 1500) as i32)); rapidas.push(conduce_a && !CONDUCCION_LENTA.load(std::sync::atomic::Ordering::Relaxed)); }
        }
    }
    let (n, m) = (nodos.len(), aristas.len());
    let hay_rapidas = rapidas.iter().any(|&r| r);
    Sistema { nodos, aristas, rapidas, act: vec![0; n], plastico: vec![0; m], sensores, conductoras, efectoras, borrador: [vec![0; n], vec![0; n]], previo: vec![0; n], hay_rapidas }
}

impl Sistema {
    pub fn conexiones(&self) -> usize { self.aristas.len() }
    /// para medir: (¿tiene nodos que aprenden?, suma de |lo aprendido| en pesos, suma de |pesos heredados|)
    pub fn aprendizaje(&self) -> (bool, i64, i64) { (self.nodos.iter().any(|n| n.plasticidad > 0), self.plastico.iter().map(|&p| (p as i64).abs() / 1000).sum(), self.aristas.iter().map(|a| (a.2 as i64).abs()).sum()) }
    /// bytes aproximados que ocupa (para medir memoria)
    pub fn tamano(&self) -> usize { self.nodos.capacity() * std::mem::size_of::<Nodo>() + self.aristas.capacity() * 8 + self.rapidas.capacity() + (self.act.capacity() + self.plastico.capacity() + self.previo.capacity()) * 4 + (self.borrador[0].capacity() + self.borrador[1].capacity()) * 8 }
    /// actividad de cada nodo en este instante (para guardar el mundo)
    pub fn actividad(&self) -> &[i32] { &self.act }
    /// repone actividad y aprendizaje al cargar un mundo guardado
    pub fn reponer(&mut self, act: &[i32], plastico: &[i32]) -> bool {
        if act.len() != self.act.len() || plastico.len() != self.plastico.len() { return false; }
        self.act.copy_from_slice(act); self.plastico.copy_from_slice(plastico); true
    }
    pub fn calmar(&mut self) { for a in &mut self.act { *a = 0; } }

    /// Un instante. `estimulo[sentido][lado]`: luz, sustancias, presión y calor, a izquierda y derecha.
    /// `recompensa`: cómo le fue desde el instante anterior (energía ganada o perdida), de -1000 a 1000.
    pub fn paso(&mut self, estimulo: &[[i32; 2]; 4], recompensa: i32) -> Salidas {
        let n = self.nodos.len();
        let mut entra = std::mem::take(&mut self.borrador[0]);
        let mut total = std::mem::take(&mut self.borrador[1]);
        let mut previo = std::mem::take(&mut self.previo);
        for (k, nd) in self.nodos.iter().enumerate() {
            let mut e = nd.marcapasos as i64;
            for s in 0..4 {
                if nd.sens[s] > 0 {
                    let est = match nd.lado { -1 => estimulo[s][0], 1 => estimulo[s][1], _ => (estimulo[s][0] + estimulo[s][1]) / 2 };
                    e += est as i64 * nd.sens[s] as i64 / 1000;
                }
            }
            entra[k] = e;
        }
        // señales químicas: lo que la vecina hacía en el instante anterior
        for (i, &(a, b, w)) in self.aristas.iter().enumerate() {
            if !self.rapidas[i] { entra[b as usize] += (w + self.plastico[i] / 1000) as i64 * self.act[a as usize] as i64 / 1000; }
        }
        previo.copy_from_slice(&self.act);
        for k in 0..n {
            self.act[k] = ((previo[k] as i64 + entra[k].clamp(-1000, 1000)) / 2) as i32;
        }
        // señales conducidas: lo que la célula conductora hace AHORA, y alcanzan a dar dos relevos
        if self.hay_rapidas {
            for _ in 0..2 {
                total.copy_from_slice(&entra);
                for (i, &(a, b, w)) in self.aristas.iter().enumerate() {
                    if self.rapidas[i] { total[b as usize] += (w + self.plastico[i] / 1000) as i64 * self.act[a as usize] as i64 / 1000; }
                }
                for k in 0..n {
                    self.act[k] = ((previo[k] as i64 + total[k].clamp(-1000, 1000)) / 2) as i32;
                }
            }
        }
        // aprender: una conexión que estuvo activa justo antes de que le fuera bien se refuerza
        if recompensa != 0 {
            for (i, &(a, b, _)) in self.aristas.iter().enumerate() {
                let pl = self.nodos[b as usize].plasticidad as i64;
                if pl == 0 { continue; }
                // una sola división al final: dividir en dos pasos redondeaba casi todo a cero
                // lo aprendido se lleva en milésimas, para que los cambios pequeños se acumulen en vez de perderse
                let d = pl * previo[a as usize] as i64 * self.act[b as usize] as i64 * recompensa as i64 / 4_000_000;
                self.plastico[i] = (self.plastico[i] as i64 + d).clamp(-800_000, 800_000) as i32;
            }
        }
        let mut s = Salidas::default();
        // nadar exige que las células contráctiles actúen parejas: si unas tiran mucho y otras nada, se
        // estorban. Coherencia = (suma)² / (cuántas × suma de cuadrados): 1 si todas hacen lo mismo.
        let (mut cuantas, mut suma, mut cuadrados) = (0i64, 0i64, 0i64);
        for (k, nd) in self.nodos.iter().enumerate() {
            if nd.efecto[0] > 0 {
                let v = self.act[k].max(0) as i64 * nd.efecto[0] as i64 / 1000;
                cuantas += 1; suma += v; cuadrados += v * v;
            }
        }
        let coherencia = if cuadrados > 0 { suma * suma * 1000 / (cuantas * cuadrados) } else { 0 };
        s.esfuerzo = suma;
        for (k, nd) in self.nodos.iter().enumerate() {
            let a = self.act[k].max(0) as i64;
            if a == 0 { continue; }
            s.gasto += a / 50;
            for e in 0..N_EFECTO {
                let v = a * nd.efecto[e] as i64 / 1000;
                s.efecto[e] += v;
                if e == 0 {
                    match nd.lado { -1 => s.empuje[0] += v, 1 => s.empuje[1] += v, _ => { s.empuje[0] += v / 2; s.empuje[1] += v / 2; } }
                }
            }
        }
        // descoordinadas rinden la mitad; bien coordinadas, todo
        self.borrador = [entra, total];
        self.previo = previo;
        s.empuje[0] = s.empuje[0] * (500 + coherencia / 2) / 1000;
        s.empuje[1] = s.empuje[1] * (500 + coherencia / 2) / 1000;
        s
    }
}

/// Prueba de conducta: ¿gira hacia el lado de donde viene el estímulo? Devuelve el peor de los dos lados.
pub fn prueba_giro(s: &mut Sistema, sentido: usize) -> i64 {
    let mut puntos = [0i64; 2];
    for lado in 0..2 {
        s.calmar();
        let mut e = [[0i32; 2]; 4];
        e[sentido][lado] = 1000;
        let mut g = 0;
        for _ in 0..6 { g = s.paso(&e, 0).giro(); }
        puntos[lado] = if lado == 1 { g } else { -g };
    }
    puntos[0].min(puntos[1]).clamp(-4000, 4000)
}
