//! Etapa 5 de F-02: herencia. Cómo cambia el ADN al copiarse y cómo se mezclan dos genomas.
//!
//! Nada aquí sabe de genes ni de órganos: son accidentes sobre una cadena de bases. Que un
//! accidente duplique un gen entero o parta uno por la mitad es cuestión de dónde cae.
use crate::azar::Azar;
use crate::cuerpo::*;
use crate::quimica::*;

pub const MAX_ADN: usize = 60_000;
pub const NOMBRES_CAMBIO: [&str; 8] = ["base cambiada", "inserción corta", "borrado corto", "tramo duplicado", "tramo perdido", "tramo invertido", "tramo trasladado", "genoma duplicado"];

/// Copia con errores. `fidelidad` sale del propio ser (cuánto copia y repara su ADN): la tasa de
/// mutación también evoluciona. Devuelve cuántos cambios de cada clase hubo.
/// `ritmo`: 1000 es lo normal; es la perilla con que Kriss puede acelerar o frenar las mutaciones.
pub fn mutar(adn: &mut Vec<u8>, r: &mut Azar, fidelidad: i64, ritmo: u64) -> [u32; 8] {
    let mut n = [0u32; 8];
    let freno = 1000 + fidelidad.clamp(0, 9000) as u64; // 1000 = sin maquinaria de copia fiel
    // bases cambiadas: unas 300 por millón de bases sin maquinaria
    let esperado = adn.len() as u64 * 300 * 1000 / freno * ritmo / 1000; // en millonésimas
    let mut puntos = (esperado / 1_000_000) as u32;
    if r.prob((esperado % 1_000_000) as u32, 1_000_000) { puntos += 1; }
    let puntos = r.hasta(2 * puntos + 1);
    for _ in 0..puntos {
        if adn.is_empty() { break; }
        let k = r.hasta(adn.len() as u32) as usize;
        adn[k] = (adn[k] + 1 + r.hasta(3) as u8) % 4;
        n[0] += 1;
    }
    let pasa = |r: &mut Azar, por_diez_mil: u64| r.prob((por_diez_mil * 1000 / freno * ritmo / 1000).min(10_000) as u32, 10_000);
    let tramo = |r: &mut Azar, largo: usize| -> (usize, usize) {
        let a = r.hasta(largo as u32) as usize;
        (a, (a + r.entre(60, 900) as usize).min(largo))
    };
    if pasa(r, 300) && adn.len() + 6 < MAX_ADN {
        let k = r.hasta(adn.len() as u32 + 1) as usize;
        for _ in 0..r.entre(1, 6) { adn.insert(k, r.hasta(4) as u8); }
        n[1] += 1;
    }
    if pasa(r, 300) && adn.len() > 200 {
        let k = r.hasta(adn.len() as u32 - 6) as usize;
        let m = r.entre(1, 6) as usize;
        adn.drain(k..k + m);
        n[2] += 1;
    }
    if pasa(r, 200) && adn.len() > 100 {
        let (a, b) = tramo(r, adn.len());
        if adn.len() + (b - a) <= MAX_ADN {
            let copia: Vec<u8> = adn[a..b].to_vec();
            let donde = if r.prob(1, 2) { b } else { r.hasta(adn.len() as u32 + 1) as usize };
            adn.splice(donde..donde, copia);
            n[3] += 1;
        }
    }
    if pasa(r, 150) && adn.len() > 2000 {
        let (a, b) = tramo(r, adn.len());
        adn.drain(a..b);
        n[4] += 1;
    }
    if pasa(r, 80) && adn.len() > 100 {
        let (a, b) = tramo(r, adn.len());
        adn[a..b].reverse();
        for x in &mut adn[a..b] { *x = 3 - *x; } // la otra hebra, leída al revés
        n[5] += 1;
    }
    if pasa(r, 80) && adn.len() > 100 {
        let (a, b) = tramo(r, adn.len());
        let trozo: Vec<u8> = adn.drain(a..b).collect();
        let donde = r.hasta(adn.len() as u32 + 1) as usize;
        adn.splice(donde..donde, trozo);
        n[6] += 1;
    }
    if pasa(r, 3) && adn.len() * 2 <= MAX_ADN {
        let copia = adn.clone();
        adn.extend(copia);
        n[7] += 1;
    }
    n
}

const SEMILLA_CRUCE: usize = 14;

/// Busca en `y` el mismo tramo que hay en `x` a partir de `i`, cerca de donde debería estar.
fn homologo(x: &[u8], i: usize, y: &[u8]) -> Option<usize> {
    if i + SEMILLA_CRUCE > x.len() || y.len() < SEMILLA_CRUCE { return None; }
    let clave = &x[i..i + SEMILLA_CRUCE];
    let centro = i * y.len() / x.len().max(1);
    let (desde, hasta) = (centro.saturating_sub(1500), (centro + 1500).min(y.len() - SEMILLA_CRUCE));
    let mut mejor: Option<usize> = None;
    for j in desde..=hasta {
        if &y[j..j + SEMILLA_CRUCE] == clave && mejor.map_or(true, |m| j.abs_diff(centro) < m.abs_diff(centro)) {
            mejor = Some(j);
        }
    }
    mejor
}

/// ¿Quedan en los dos genomas suficientes tramos iguales como para cruzarse? Sin azar.
pub fn cruzables(a: &[u8], b: &[u8], minimo: usize) -> bool {
    if a.len() < 100 || b.len() < 100 { return false; }
    (1..=16).filter(|k| homologo(a, k * (a.len() - SEMILLA_CRUCE) / 17, b).is_some()).count() >= minimo
}

/// Mezcla dos genomas cruzándolos donde sus secuencias coinciden. Si se han vuelto tan distintos
/// que ya no hay dónde cruzar, no hay cría: la barrera entre especies no está escrita en ninguna
/// parte, sale de cuánto se han separado.
pub fn recombinar(a: &[u8], b: &[u8], r: &mut Azar) -> Option<Vec<u8>> {
    if a.len() < 100 || b.len() < 100 { return None; }
    for _ in 0..8 {
        let i = r.hasta((a.len() - SEMILLA_CRUCE) as u32) as usize;
        let Some(j) = homologo(a, i, b) else { continue };
        let mut hijo: Vec<u8> = a[..i].to_vec();
        // un segundo cruce devuelve la lectura al primer genoma
        for _ in 0..4 {
            if j + SEMILLA_CRUCE + 1 >= b.len() { break; }
            let j2 = j + 1 + r.hasta((b.len() - SEMILLA_CRUCE - j - 1) as u32) as usize;
            if let Some(i2) = homologo(b, j2, a) {
                if i2 > i {
                    hijo.extend_from_slice(&b[j..j2]);
                    hijo.extend_from_slice(&a[i2..]);
                    return (hijo.len() <= MAX_ADN).then_some(hijo);
                }
            }
        }
        hijo.extend_from_slice(&b[j..]);
        return (hijo.len() <= MAX_ADN).then_some(hijo);
    }
    None
}

/// Lo que el cuerpo aporta a reproducirse. No hay modos (ni "ovíparo" ni "vivíparo"): hay
/// cantidades continuas que salen de las proteínas, y actos básicos que el mundo permite a todos.
#[derive(Clone, Debug, Default)]
#[allow(dead_code)] // reserva, cohesión, retener y señales aún no se usan en el mundo (ver ESTADO.md)
pub struct Reproduccion {
    /// cuánto copia y repara su ADN (frena las mutaciones)
    pub fidelidad: i64,
    /// reserva que puede entregar a cada cría
    pub reserva: i64,
    /// cuán unidas están sus células: con poca unión, un trozo desprendido es una cría
    pub cohesion: i64,
    /// tiene un hueco interior donde retener a la cría
    pub puede_retener: bool,
    /// señales que emite hacia fuera: color, luz propia, electricidad, sustancias
    pub emite: [i64; 4],
}

pub fn reproduccion(c: &Cuerpo, cavidades: usize) -> Reproduccion {
    let n = c.celulas.len().max(1) as i64;
    let s = |i: usize| c.celulas.iter().map(|f| f[i].max(0) as i64).sum::<i64>();
    Reproduccion {
        fidelidad: (s(30) + s(31)) / n,
        reserva: s(19),
        cohesion: s(38) / n,
        puede_retener: cavidades > 0,
        emite: [(s(12) + s(13) + s(14)) / n, s(36) / n, s(37) / n, s(8) / n],
    }
}

/// ¿Se reconocen las células reproductoras de dos seres? De 0 a 1000. Sale de las proteínas con
/// las que cada uno reconoce lo ajeno; un ser sin ellas no rechaza nada.
pub fn reconocimiento(a: &Cuerpo, b: &Cuerpo) -> i32 {
    let na = a.firma_reconoce.iter().map(|v| v.abs() as i128).sum::<i128>();
    let nb = b.firma_reconoce.iter().map(|v| v.abs() as i128).sum::<i128>();
    if na == 0 || nb == 0 { return 1000; }
    let (mut dif, mut tam) = (0i128, 1i128);
    for q in 0..N_FIRMA {
        let (x, y) = (a.firma_reconoce[q] as i128 * 1000 / na, b.firma_reconoce[q] as i128 * 1000 / nb);
        dif += (x - y).abs();
        tam += x.abs() + y.abs();
    }
    (1000 - dif * 1000 / tam).clamp(0, 1000) as i32
}

/// ¿Reconoce `a` a `b` como de los suyos? Solo si ambos tienen con qué reconocerse y coinciden mucho.
/// Un ser sin esas proteínas no distingue: se come también a sus parientes.
pub fn es_propio(a: &Cuerpo, b: &Cuerpo) -> bool {
    let sin = |c: &Cuerpo| c.firma_reconoce.iter().all(|&v| v == 0);
    !sin(a) && !sin(b) && reconocimiento(a, b) >= (crate::prueba::k(crate::prueba::RECONOCE, 700) as i32)
}


/// ADN guardado de a cuatro bases por byte: un genoma de 20.000 bases ocupa 5 KB en vez de 20.
/// Se desempaca solo al usarlo (al concebir, al comparar especies); el mundo no cambia.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Adn { n: u32, b: Vec<u8> }
impl Adn {
    pub fn nuevo(v: &[u8]) -> Adn {
        let mut b = Vec::with_capacity((v.len() + 3) / 4);
        for t in v.chunks(4) { let mut x = 0u8; for (k, &y) in t.iter().enumerate() { x |= (y & 3) << (2 * k); } b.push(x); }
        Adn { n: v.len() as u32, b }
    }
    /// desde bytes ya empacados (mismo orden que el archivo del mundo)
    pub fn de_empacado(n: usize, b: &[u8]) -> Adn { Adn { n: n as u32, b: b.to_vec() } }
    pub fn len(&self) -> usize { self.n as usize }
    pub fn is_empty(&self) -> bool { self.n == 0 }
    pub fn capacity(&self) -> usize { self.b.capacity() }
    pub fn base(&self, k: usize) -> u8 { (self.b[k / 4] >> (2 * (k % 4))) & 3 }
    pub fn iter(&self) -> impl Iterator<Item = u8> + '_ { (0..self.len()).map(move |k| self.base(k)) }
    pub fn bases(&self) -> Vec<u8> { self.iter().collect() }
    /// igual a un ADN sin empacar
    pub fn igual(&self, v: &[u8]) -> bool { v.len() == self.len() && *self == Adn::nuevo(v) }
}
