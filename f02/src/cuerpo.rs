//! Etapas 2 y 3 de F-02: genes, interruptores y desarrollo del cuerpo.
//!
//! El genoma es ADN. Un gen empieza donde aparece un promotor; trae un nivel base, un sitio de
//! regulación y la proteína. Las proteínas que "encienden" o "apagan" genes se pegan a los sitios
//! con los que encajan: eso forma la red de interruptores. El cuerpo crece desde una célula en una
//! grilla; cada célula corre la misma red, pero recibe señales distintas de sus vecinas y de su
//! posición física (superficie o interior). Un tipo de célula es un patrón estable de genes
//! encendidos: no hay lista de tipos.
use crate::quimica::*;

pub const PROMOTOR: [u8; 3] = [0, 3, 0];
pub const LADO: usize = 24;
pub const MAX_CELULAS: usize = 220;
pub const MAX_GENES: usize = 160;
const F_ENCIENDE: usize = 28;
const F_APAGA: usize = 29;
const F_COPIA: usize = 30;
const F_PEGA: usize = 38;
const F_SENAL: usize = 39;

pub struct Gen {
    pub base: i32,
    pub sitio: Proteina,
    pub prot: Proteina,
}

pub struct Genoma {
    pub genes: Vec<Gen>,
    /// red de interruptores: (gen regulador, gen regulado, peso con signo)
    pub red: Vec<(u16, u16, i32)>,
    /// señales entre células: (gen que emite, gen regulado, peso)
    pub senales: Vec<(u16, u16, i32)>,
    /// efecto sobre cada gen de tres claves físicas: tocar el exterior, estar rodeada, apoyarse en el fondo
    pub fisico: Vec<[i32; 3]>,
}

pub fn leer_genoma(q: &Quimica, adn: &[u8]) -> Genoma {
    let mut genes = Vec::new();
    let mut i = 0;
    while i + 3 + 18 < adn.len() && genes.len() < MAX_GENES {
        if adn[i..i + 3] == PROMOTOR {
            let cabeza = q.traducir(adn, i + 3);
            if cabeza.len() >= 6 + 12 {
                let sitio = q.plegar(&cabeza[..6]);
                let prot = q.plegar(&cabeza[6..]);
                let base = (q.aa[cabeza[0] as usize][0] + q.aa[cabeza[1] as usize][1]) / 4 + 150;
                i += 3 + cabeza.len() * 3;
                genes.push(Gen { base, sitio, prot });
                continue;
            }
        }
        i += 1;
    }
    let (mut red, mut senales, mut fisico) = (Vec::new(), Vec::new(), Vec::new());
    for (j, g) in genes.iter().enumerate() {
        let fuerza = g.prot.funcion[F_ENCIENDE].max(0) - g.prot.funcion[F_APAGA].max(0);
        let senal = g.prot.funcion[F_SENAL];
        for (k, h) in genes.iter().enumerate() {
            // toda proteína regula un poco a los genes con cuyo sitio encaja; cuanto mejor encaja, más
            let af = Quimica::afinidad(&g.prot, &h.sitio) - 300;
            if af > 0 {
                if fuerza.abs() >= 60 {
                    red.push((j as u16, k as u16, (fuerza as i64 * af as i64 / 250) as i32));
                }
                if senal >= 60 {
                    senales.push((j as u16, k as u16, (senal as i64 * af as i64 / 250) as i32));
                }
            }
        }
        // dos claves físicas reales del embrión: tocar el exterior o estar rodeada
        let escala = g.sitio.firma.iter().map(|v| v.abs()).max().unwrap_or(0) as i64 + 1;
        fisico.push([(g.sitio.firma[0] as i64 * 500 / escala) as i32, (g.sitio.firma[2] as i64 * 500 / escala) as i32, (g.sitio.firma[4] as i64 * 500 / escala) as i32]);
    }
    Genoma { genes, red, senales, fisico }
}

#[derive(Clone)]
pub struct Cuerpo {
    /// grilla LADO x LADO: índice de célula + 1, o 0 si está vacío
    pub grilla: Vec<u16>,
    /// función de cada célula (lo que sus proteínas saben hacer, pesado por cuánto las fabrica)
    pub celulas: Vec<[i32; N_FUN]>,
    pub pos: Vec<(u8, u8)>,
    pub tipo: Vec<u8>,
    pub tipos: usize,
}

const VEC: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

pub fn desarrollar(g: &Genoma) -> Cuerpo {
    let n = g.genes.len();
    let mut grilla = vec![0u16; LADO * LADO];
    // La grilla es un corte vertical del cuerpo: abajo está el fondo, donde el ser se apoya.
    let mut pos: Vec<(u8, u8)> = vec![(LADO as u8 / 2, LADO as u8 - 1)];
    let mut viva: Vec<bool> = vec![true];
    let mut expr: Vec<Vec<i32>> = vec![g.genes.iter().map(|x| x.base.clamp(0, 1000)).collect()];
    grilla[(LADO - 1) * LADO + LADO / 2] = 1;
    // ciclo celular: la maquinaria de copia se acumula; con más, la célula se divide más seguido
    let mut ciclo: Vec<i64> = vec![0];
    // señales que se difunden por el cuerpo (morfógenos): un campo por cada gen que emite señal
    let mut emisores: Vec<u16> = g.senales.iter().map(|s| s.0).collect();
    emisores.sort();
    emisores.dedup();
    emisores.truncate(24);
    let mut campos: Vec<Vec<i32>> = vec![vec![0; LADO * LADO]; emisores.len()];
    let en = |x: i32, y: i32| x >= 0 && y >= 0 && (x as usize) < LADO && (y as usize) < LADO;
    let fun = |e: &Vec<i32>, f: usize| -> i64 { (0..n).map(|k| e[k] as i64 * g.genes[k].prot.funcion[f] as i64).sum::<i64>() / 1000 };
    for paso in 0..40 {
        // 1. las señales se producen, se difunden y se gastan
        for (s, &j) in emisores.iter().enumerate() {
            for c in 0..pos.len() {
                if viva[c] {
                    campos[s][pos[c].1 as usize * LADO + pos[c].0 as usize] += expr[c][j as usize] / 3;
                }
            }
            for _ in 0..2 {
                let v = campos[s].clone();
                for y in 0..LADO {
                    for x in 0..LADO {
                        let mut suma = v[y * LADO + x] * 4;
                        for (dx, dy) in VEC {
                            if en(x as i32 + dx, y as i32 + dy) {
                                suma += v[(y as i32 + dy) as usize * LADO + (x as i32 + dx) as usize];
                            }
                        }
                        campos[s][y * LADO + x] = suma / 8 * 7 / 8;
                    }
                }
            }
        }
        // 2. cada célula actualiza sus genes según sus propios interruptores, las señales que le
        //    llegan y tres claves físicas: tocar el exterior, estar rodeada, apoyarse en el fondo
        let viejo = expr.clone();
        for c in 0..pos.len() {
            if !viva[c] {
                continue;
            }
            let (x, y) = (pos[c].0 as i32, pos[c].1 as i32);
            let ocupados = VEC.iter().filter(|(dx, dy)| en(x + dx, y + dy) && grilla[(y + dy) as usize * LADO + (x + dx) as usize] != 0).count();
            let clave = [if ocupados < 4 { 1000i64 } else { 0 }, if ocupados == 4 { 1000 } else { 0 }, if y as usize == LADO - 1 { 1000 } else { 0 }];
            let mut entra: Vec<i64> = (0..n).map(|k| g.genes[k].base as i64 + (0..3).map(|q| g.fisico[k][q] as i64 * clave[q]).sum::<i64>() / 1000).collect();
            for &(j, k, w) in &g.red {
                entra[k as usize] += w as i64 * viejo[c][j as usize] as i64 / 1000;
            }
            for &(j, k, w) in &g.senales {
                if let Ok(s) = emisores.binary_search(&j) {
                    entra[k as usize] += w as i64 * campos[s][y as usize * LADO + x as usize].min(1000) as i64 / 1000;
                }
            }
            for k in 0..n {
                expr[c][k] = ((viejo[c][k] as i64 + entra[k].clamp(0, 1000)) / 2) as i32;
            }
        }
        if paso >= 34 {
            continue;
        }
        // 3. muerte programada: una célula interior que fabrica mucho de lo que daña membranas se
        //    deshace y deja un hueco. Así se esculpen cavidades.
        for c in 0..pos.len() {
            if viva[c] && pos.len() > 6 && fun(&expr[c], 33) > 500 {
                let (x, y) = (pos[c].0 as i32, pos[c].1 as i32);
                let rodeada = VEC.iter().all(|(dx, dy)| en(x + dx, y + dy) && grilla[(y + dy) as usize * LADO + (x + dx) as usize] != 0);
                if rodeada {
                    viva[c] = false;
                    grilla[y as usize * LADO + x as usize] = 0;
                }
            }
        }
        // 4. división: hacia dónde crece depende del pegamento entre células y de las señales
        let cuantas = pos.len();
        for c in 0..cuantas {
            if !viva[c] || viva.iter().filter(|&&v| v).count() >= MAX_CELULAS || pos.len() >= 600 {
                continue;
            }
            ciclo[c] += fun(&expr[c], F_COPIA).max(0);
            if ciclo[c] < 400 {
                continue;
            }
            let pega = fun(&expr[c], F_PEGA);
            let tropismo = fun(&expr[c], 5) / 40;
            let (x, y) = (pos[c].0 as i32, pos[c].1 as i32);
            let aqui: i64 = campos.iter().map(|f| f[y as usize * LADO + x as usize] as i64).sum();
            let mut mejor: Option<(i64, i32, i32)> = None;
            for (dx, dy) in VEC {
                let (nx, ny) = (x + dx, y + dy);
                if !en(nx, ny) || grilla[ny as usize * LADO + nx as usize] != 0 {
                    continue;
                }
                let apoyo = VEC.iter().filter(|(ex, ey)| en(nx + ex, ny + ey) && grilla[(ny + ey) as usize * LADO + (nx + ex) as usize] != 0).count() as i64;
                let alla: i64 = campos.iter().map(|f| f[ny as usize * LADO + nx as usize] as i64).sum();
                let nota = pega.clamp(-300, 300) * apoyo + tropismo * (alla - aqui) / 10;
                if mejor.map_or(true, |m| nota > m.0) {
                    mejor = Some((nota, nx, ny));
                }
            }
            if let Some((_, nx, ny)) = mejor {
                pos.push((nx as u8, ny as u8));
                viva.push(true);
                expr.push(expr[c].clone());
                ciclo[c] = 0;
                ciclo.push(0);
                grilla[ny as usize * LADO + nx as usize] = pos.len() as u16;
            }
        }
    }
    // se descartan las células muertas y se renumera
    let mut nuevo_indice = vec![0u16; pos.len()];
    let (mut pos2, mut expr2) = (Vec::new(), Vec::new());
    for c in 0..pos.len() {
        if viva[c] {
            pos2.push(pos[c]);
            expr2.push(std::mem::take(&mut expr[c]));
            nuevo_indice[c] = pos2.len() as u16;
        }
    }
    for v in grilla.iter_mut() {
        if *v != 0 {
            *v = nuevo_indice[*v as usize - 1];
        }
    }
    let (pos, expr) = (pos2, expr2);
    let mut celulas = Vec::with_capacity(pos.len());
    let mut tipo = Vec::with_capacity(pos.len());
    // dos células son del mismo tipo si lo que hacen se parece (menos de un 30% de diferencia)
    let mut vistos: Vec<[i32; N_FUN]> = Vec::new();
    for e in &expr {
        let mut f = [0i64; N_FUN];
        for k in 0..n {
            if e[k] > 0 {
                for p in 0..N_FUN {
                    f[p] += e[k] as i64 * g.genes[k].prot.funcion[p] as i64;
                }
            }
        }
        let mut fc = [0i32; N_FUN];
        for p in 0..N_FUN {
            fc[p] = (f[p] / 1000).clamp(-30000, 30000) as i32;
        }
        let igual = |a: &[i32; N_FUN], b: &[i32; N_FUN]| {
            let (mut d, mut t) = (0i64, 1i64);
            for p in 0..N_FUN { d += (a[p] - b[p]).abs() as i64; t += a[p].abs() as i64 + b[p].abs() as i64; }
            d * 10 < t * 2
        };
        let t = vistos.iter().position(|v| igual(v, &fc)).unwrap_or_else(|| { vistos.push(fc); vistos.len() - 1 });
        celulas.push(fc);
        tipo.push(t as u8);
    }
    Cuerpo { grilla, celulas, pos, tipo, tipos: vistos.len() }
}

impl Cuerpo {
    pub fn dibujo(&self) -> String {
        let (mut x0, mut x1, mut y0, mut y1) = (LADO, 0, LADO, 0);
        for &(x, y) in &self.pos {
            x0 = x0.min(x as usize); x1 = x1.max(x as usize); y0 = y0.min(y as usize); y1 = y1.max(y as usize);
        }
        let mut s = String::new();
        for y in y0..=y1 {
            s.push_str("    ");
            for x in x0..=x1 {
                let c = self.grilla[y * LADO + x];
                s.push(if c == 0 { '·' } else { (b'A' + self.tipo[c as usize - 1] % 26) as char });
            }
            s.push('\n');
        }
        s
    }
    /// parecido entre dos cuerpos, de 0 a 1000: mismas casillas ocupadas y mismo tipo de célula
    pub fn parecido(&self, o: &Cuerpo) -> i32 {
        let (mut igual, mut total) = (0, 0);
        for k in 0..LADO * LADO {
            let (a, b) = (self.grilla[k], o.grilla[k]);
            if a != 0 || b != 0 {
                total += 2;
                if a != 0 && b != 0 {
                    igual += 1;
                    let (fa, fb) = (&self.celulas[a as usize - 1], &o.celulas[b as usize - 1]);
                    let (mut d, mut t) = (0i64, 1i64);
                    for p in 0..N_FUN { d += (fa[p] - fb[p]).abs() as i64; t += fa[p].abs() as i64 + fb[p].abs() as i64; }
                    if d * 5 < t { igual += 1; }
                }
            }
        }
        if total == 0 { 1000 } else { igual * 1000 / total }
    }
}
