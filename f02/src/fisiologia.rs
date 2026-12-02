//! Etapa 4 de F-02: del cuerpo a lo que ese cuerpo puede hacer.
//!
//! No hay órganos con nombre. Se mira el cuerpo real: qué células tocan el exterior, cuáles forman
//! un bolsillo donde se retiene comida, hasta dónde llegan los nutrientes por dentro, cuánto
//! músculo hay y contra qué se apoya. De ahí sale cuánta energía capta, cuánto gasta, si se mueve,
//! cómo se defiende y qué siente.
use crate::cuerpo::*;

pub const F_RIGIDEZ: usize = 0;
pub const F_CONTRAE: usize = 2;
pub const F_NERVIO: usize = 3;
pub const F_SECRETA: usize = 8;
pub const F_ADHIERE: usize = 9;
pub const F_LUZ: usize = 15;
pub const F_ROMPE: usize = 16;
pub const F_TRANSPORTA: usize = 18;
pub const F_ALMACENA: usize = 19;
pub const F_TOXINA: usize = 33;

#[derive(Clone, Debug, Default)]
pub struct Fenotipo {
    pub celulas: usize,
    /// células a las que no les llega alimento ni oxígeno: peso muerto
    pub asfixiadas: usize,
    pub superficie: usize,
    /// por célula: 0 no da al exterior, 1 da al exterior, 2 da a un bolsillo
    pub expuesta: Vec<u8>,
    /// caras de célula que dan al agua: por ahí se pierde (cuanto más chico el cuerpo, más cara por célula)
    pub caras: usize,
    pub bolsillos: usize,
    pub cavidades: usize,
    /// energía que puede captar de la luz y digiriendo, por día, en condiciones de referencia
    pub capta_luz: i64,
    pub digiere: i64,
    pub costo: i64,
    /// intestino: cuánto rompen moléculas las células que dan a un bolsillo o a una cavidad cerrada
    pub intestino: i64,
    /// buche: cuántos huecos de bolsillo y de cavidad tiene para meter lo que traga
    pub buche: usize,
    /// las partes del costo: por existir cada célula y cargar el genoma, por lo que fabrican, y por las caras al agua
    pub costo_celulas: i64,
    pub costo_fabricar: i64,
    pub costo_caras: i64,
    pub empuje: i64,
    pub anclaje: i64,
    pub coraza: i64,
    pub toxina: i64,
    /// canales en la superficie: lo que permite sacarle sustancia a otro cuerpo vivo sin matarlo
    pub chupa: i64,
    /// lo que sus células de superficie sueltan hacia afuera (secreción): lo que un huésped pegado puede dar
    pub secrecion: i64,
    /// reconocimiento de lo ajeno en la superficie (media por célula expuesta): defensa contra quien se pega a chupar
    pub defensa: i64,
    pub pinchos: i64,
    pub reserva: i64,
    /// rigidez de todo el cuerpo, con tope por célula: lo que puede sostener altura
    pub aguante: i64,
    /// células por distancia de reparto a la superficie: 0, 1 a 3 (con transporte), 4 a 7, 8 o más
    pub por_dist: [u32; 4],
    pub nervio: i64,
    pub sentidos: [i64; 4],
    /// ancho y alto del cuerpo, y cuán simétrico es de izquierda a derecha (0 a 1000)
    pub ancho: usize,
    pub alto: usize,
    pub simetria: i32,
}

impl Fenotipo {
    pub fn balance(&self) -> i64 {
        self.capta_luz + self.digiere - self.costo
    }
    pub fn viable(&self) -> bool {
        self.celulas >= 4 && self.asfixiadas * 10 <= self.celulas * 3 && self.balance() > 0
    }
    pub fn velocidad(&self) -> i64 {
        if self.anclaje > self.empuje { 0 } else { self.empuje * 100 / (self.celulas as i64 * 40 + self.ancho as i64 * 60 + 1) }
    }
    pub fn modo(&self) -> &'static str {
        let movil = self.velocidad() > 20;
        match (self.capta_luz > self.digiere * 2, self.digiere > self.capta_luz * 2, movil) {
            (true, _, false) => "vive de la luz, fijo",
            (true, _, true) => "vive de la luz, se mueve",
            (_, true, false) => "digiere lo que le llega, fijo",
            (_, true, true) => "digiere y se desplaza",
            (_, _, false) => "mixto, fijo",
            (_, _, true) => "mixto, se mueve",
        }
    }
}

const VEC: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

/// Rendimiento con tope: una célula tiene un tamaño finito, y doblar una proteína no dobla lo que rinde.
/// Ley REPARTO del mundo (0 = apagada): distancia de reparto a la que una célula interior rinde la mitad.
/// El mundo la fija antes de analizar cuerpos.
pub static REPARTO: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);
/// Ley INUTIL del mundo (0 = apagada): cuánto más cuesta a una célula de dentro fabricar maquinaria que solo
/// sirve en la superficie (captar luz, sentidos, toxina, canales, pigmentos), en milésimas por toda su maquinaria.
pub static INUTIL: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);

fn tope(p: i64, maximo: i64, mitad: i64) -> i64 {
    maximo * p / (p + mitad)
}

/// `largo_adn`: cada célula carga y copia el genoma entero, y eso cuesta.
pub fn analizar(c: &Cuerpo, largo_adn: usize) -> Fenotipo {
    let mut f = Fenotipo { celulas: c.pos.len(), ..Default::default() };
    if c.pos.is_empty() {
        return f;
    }
    let n = LADO * LADO;
    let en = |x: i32, y: i32| x >= 0 && y >= 0 && (x as usize) < LADO && (y as usize) < LADO;
    // 1. qué huecos son exterior (alcanzables desde el borde; el fondo no cuenta) y cuáles son cavidades
    let mut fuera = vec![false; n];
    let mut cola: Vec<usize> = Vec::new();
    for k in 0..LADO {
        for &i in &[k, k * LADO, k * LADO + LADO - 1] {
            if c.grilla[i] == 0 && !fuera[i] {
                fuera[i] = true;
                cola.push(i);
            }
        }
    }
    while let Some(i) = cola.pop() {
        let (x, y) = ((i % LADO) as i32, (i / LADO) as i32);
        for (dx, dy) in VEC {
            if en(x + dx, y + dy) {
                let j = (y + dy) as usize * LADO + (x + dx) as usize;
                if c.grilla[j] == 0 && !fuera[j] {
                    fuera[j] = true;
                    cola.push(j);
                }
            }
        }
    }
    let vecinos_cuerpo = |i: usize| -> usize {
        let (x, y) = ((i % LADO) as i32, (i / LADO) as i32);
        VEC.iter().filter(|(dx, dy)| en(x + dx, y + dy) && c.grilla[(y + dy) as usize * LADO + (x + dx) as usize] != 0).count()
    };
    let (mut x0, mut x1, mut y0, mut y1) = (LADO, 0, LADO, 0);
    for &(x, y) in &c.pos {
        x0 = x0.min(x as usize); x1 = x1.max(x as usize); y0 = y0.min(y as usize); y1 = y1.max(y as usize);
    }
    f.ancho = x1 - x0 + 1;
    f.alto = y1 - y0 + 1;
    for i in 0..n {
        if c.grilla[i] == 0 && !fuera[i] {
            f.cavidades += 1;
        }
    }
    // 2. reparto interno: el alimento entra por la superficie y avanza; el tejido que transporta lo lleva lejos
    let mut dist = vec![i32::MAX; c.pos.len()];
    let mut expuesta = vec![0u8; c.pos.len()]; // 1 = toca el exterior, 2 = da a un bolsillo
    let mut frente: Vec<usize> = Vec::new();
    for (k, &(x, y)) in c.pos.iter().enumerate() {
        for (dx, dy) in VEC {
            let (nx, ny) = (x as i32 + dx, y as i32 + dy);
            if en(nx, ny) {
                let j = ny as usize * LADO + nx as usize;
                if c.grilla[j] == 0 && fuera[j] {
                    expuesta[k] = expuesta[k].max(if vecinos_cuerpo(j) >= 3 { 2 } else { 1 });
                    f.caras += 1;
                }
            } else if ny < LADO as i32 {
                f.caras += 1; // borde de la grilla que no es el fondo
                expuesta[k] = expuesta[k].max(1);
            }
        }
        if expuesta[k] > 0 {
            dist[k] = 0;
            frente.push(k);
            f.superficie += 1;
            if expuesta[k] == 2 { f.bolsillos += 1; }
        }
    }
    while !frente.is_empty() {
        let mut sig = Vec::new();
        for &k in &frente {
            let (x, y) = c.pos[k];
            for (dx, dy) in VEC {
                let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                if !en(nx, ny) { continue; }
                let o = c.grilla[ny as usize * LADO + nx as usize];
                if o == 0 { continue; }
                let o = o as usize - 1;
                let paso = if c.celulas[o][F_TRANSPORTA] > 100 || c.celulas[k][F_TRANSPORTA] > 100 { 1 } else { 4 };
                if dist[k] + paso < dist[o] {
                    dist[o] = dist[k] + paso;
                    sig.push(o);
                }
            }
        }
        frente = sig;
    }
    // 3. qué aporta cada célula viva
    let (mut coraza, mut izq, mut der) = (0i64, 0i64, 0i64);
    let centro2 = (x0 + x1) as i32;
    for (k, cel) in c.celulas.iter().enumerate() {
        let p = |i: usize| cel[i].max(0) as i64;
        f.costo_celulas += 15 + largo_adn as i64 / 600;
        let total_fab = cel.iter().map(|v| v.abs() as i64).sum::<i64>();
        let inu = INUTIL.load(std::sync::atomic::Ordering::Relaxed);
        // dentro del cuerpo, lo que solo sirve de cara al exterior se fabrica para nada y estorba
        let fab = if inu > 0 && expuesta[k] == 0 {
            let solo_fuera: i64 = [4usize, 5, 6, 7, 12, 13, 14, 15, 33, 35].iter().map(|&i| cel[i].max(0) as i64).sum();
            total_fab / 200 * (1000 + inu * solo_fuera / total_fab.max(1)) / 1000
        } else { total_fab / 200 };
        f.costo_fabricar += fab;
        f.costo += 15 + largo_adn as i64 / 600 + fab;
        f.por_dist[match dist[k] { 0 => 0, 1..=3 => 1, 4..=7 => 2, _ => 3 }] += 1;
        if dist[k] > 8 {
            f.asfixiadas += 1;
            continue;
        }
        let (x, y) = c.pos[k];
        // ¿da a una cavidad cerrada? (un hueco vecino al que no se llega desde fuera)
        let a_cavidad = VEC.iter().any(|(dx, dy)| { let (nx, ny) = (x as i32 + dx, y as i32 + dy); en(nx, ny) && c.grilla[ny as usize * LADO + nx as usize] == 0 && !fuera[ny as usize * LADO + nx as usize] });
        if expuesta[k] == 2 || a_cavidad { f.intestino += tope(p(F_ROMPE), 1600, 600); }
        if expuesta[k] > 0 {
            f.capta_luz += tope(p(F_LUZ), crate::prueba::k(crate::prueba::LUZCAPTA, 600), 1000);
            f.digiere += tope(p(F_ROMPE), 1600, 600) * (1000 + tope(p(F_SECRETA), 1000, 1000)) / 1000 * expuesta[k] as i64 / 8;
            coraza += p(F_RIGIDEZ);
            f.toxina += p(F_TOXINA);
            f.chupa += tope(p(35), 1000, 1000);
            f.secrecion += tope(p(F_SECRETA), 1000, 1000);
            f.defensa += p(32);
            for s in 0..4 { f.sentidos[s] += p(4 + s); }
            let propios = VEC.iter().filter(|(dx, dy)| en(x as i32 + dx, y as i32 + dy) && c.grilla[(y as i32 + dy) as usize * LADO + (x as i32 + dx) as usize] != 0).count();
            if propios <= 1 { f.pinchos += p(F_RIGIDEZ); }
        }
        // lo que una célula de dentro aporta depende de que le llegue alimento: lejos y sin transporte, rinde menos
        let r = REPARTO.load(std::sync::atomic::Ordering::Relaxed);
        let llega = |v: i64| if r > 0 && dist[k] > 0 { v * r / (r + dist[k] as i64) } else { v };
        f.empuje += llega(tope(p(F_CONTRAE), 3000, 1000));
        f.reserva += llega(p(F_ALMACENA));
        f.aguante += llega(tope(p(F_RIGIDEZ), 1000, 1000));
        f.nervio += llega(p(F_NERVIO));
        if y as usize == LADO - 1 { f.anclaje += llega(p(F_ADHIERE) * 2); }
        let lado = 2 * x as i32 - centro2;
        let peso = cel.iter().map(|v| v.abs() as i64).sum::<i64>();
        if lado < 0 { izq += peso } else if lado > 0 { der += peso }
    }
    f.costo += f.caras as i64 * 12;
    f.costo_caras = f.caras as i64 * 12;
    f.coraza = coraza / f.superficie.max(1) as i64;
    f.defensa /= f.superficie.max(1) as i64;
    f.expuesta = expuesta;
    f.buche = f.cavidades + (0..n).filter(|&i| c.grilla[i] == 0 && fuera[i] && vecinos_cuerpo(i) >= 3).count();
    f.simetria = (1000 - (izq - der).abs() * 1000 / (izq + der + 1)) as i32;
    f
}
