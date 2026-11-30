//! Etapa 7a de F-02: un mundo donde los seres viven en el tiempo.
//!
//! La materia es exacta: cada átomo está en el suelo, en restos, en un cuerpo o en la reserva de
//! un ser, y la suma por elemento no cambia nunca. La energía entra por la luz y se gasta viviendo.
use crate::azar::Azar;
use crate::cuerpo::*;
use crate::fisiologia::*;
use crate::herencia::*;
use crate::nervios::*;
use crate::quimica::*;
use std::collections::HashMap;

pub const DIAS_ANO: u64 = 100;

pub struct Ficha {
    pub adn: Vec<u8>,
    pub cuerpo: Cuerpo,
    pub fen: Fenotipo,
    pub rep: Reproduccion,
    sis: Sistema,
    refs: u32,
    pub genes: usize,
    tol_frio: i64,
    tol_calor: i64,
    tope_e: i64,
    e_cria: i64,
    vel: i64,
}

pub struct Ser {
    pub f: u32,
    pub x: u16,
    pub y: u16,
    rumbo: u8,
    pub e: i64,
    stock: [u64; N_ELEM],
    pub edad: u32,
    sis: Sistema,
    cria: Option<u32>,
    avance: i64,
    premio: i32,
    suelta: bool,
    vivo: bool,
}

#[derive(Default, Clone, Debug)]
pub struct Cuenta {
    pub nacidos: u64,
    pub de_dos_padres: u64,
    pub muertos_hambre: u64,
    pub muertos_edad: u64,
    pub muertos_ataque: u64,
    pub concepciones_fallidas: u64,
    pub pasos: u64,
}

pub struct Mundo<'a> {
    q: &'a Quimica,
    pub w: usize,
    pub h: usize,
    suelo: Vec<[u64; N_ELEM]>,
    restos: Vec<[u64; N_ELEM]>,
    restos_e: Vec<i64>,
    restos_firma: Vec<[i64; N_FIRMA]>,
    pub fichas: Vec<Ficha>,
    libres: Vec<u32>,
    mapa: HashMap<Vec<u8>, u32>,
    pub seres: Vec<Ser>,
    r: Azar,
    pub dia: u64,
    pub cuenta: Cuenta,
    ocup: Vec<Vec<u32>>,
}

fn encaje(dig: &[i64; N_FIRMA], mat: &[i64; N_FIRMA]) -> i64 {
    let na = dig.iter().map(|v| v.abs() as i128).sum::<i128>();
    let nb = mat.iter().map(|v| v.abs() as i128).sum::<i128>();
    if na == 0 || nb == 0 { return 0; }
    let (mut dif, mut tam) = (0i128, 1i128);
    for k in 0..N_FIRMA {
        let (a, b) = (dig[k] as i128 * 1000 / na, mat[k] as i128 * 1000 / nb);
        dif += (a + b).abs();
        tam += a.abs() + b.abs();
    }
    (1000 - dif * 1000 / tam).clamp(0, 1000) as i64
}

impl<'a> Mundo<'a> {
    pub fn nuevo(q: &'a Quimica, semilla: u64, w: usize, h: usize, fundador: &[u8], cuantos: usize) -> Self {
        let mut m = Mundo { q, w, h, suelo: vec![[0; N_ELEM]; w * h], restos: vec![[0; N_ELEM]; w * h], restos_e: vec![0; w * h], restos_firma: vec![[0; N_FIRMA]; w * h],
            fichas: Vec::new(), libres: Vec::new(), mapa: HashMap::new(), seres: Vec::new(), r: Azar::nuevo(semilla), dia: 0, cuenta: Cuenta::default(), ocup: vec![Vec::new(); w * h] };
        let f = m.ficha(fundador.to_vec()).expect("el ser inicial no forma cuerpo");
        let base = m.fichas[f as usize].cuerpo.atomos;
        for c in 0..w * h {
            for e in 0..N_ELEM {
                m.suelo[c][e] = base[e].max(2000) * 20 * m.r.entre(50, 150) as u64 / 100;
            }
        }
        for _ in 0..cuantos {
            let (x, y) = (m.r.hasta(w as u32) as usize, h / 3 + m.r.hasta((h / 3).max(1) as u32) as usize);
            let c = y * w + x;
            if (0..N_ELEM).any(|e| m.suelo[c][e] < base[e]) { continue; }
            for e in 0..N_ELEM { m.suelo[c][e] -= base[e]; }
            m.nacer(f, x, y, m.fichas[f as usize].tope_e / 2);
        }
        m
    }

    fn ficha(&mut self, adn: Vec<u8>) -> Option<u32> {
        if let Some(&i) = self.mapa.get(&adn) { return Some(i); }
        let g = leer_genoma(self.q, &adn);
        let cuerpo = desarrollar(&g);
        if cuerpo.pos.is_empty() { return None; }
        let fen = analizar(&cuerpo, adn.len());
        let rep = reproduccion(&cuerpo, fen.cavidades);
        let sis = construir(&cuerpo);
        let n = cuerpo.celulas.len() as i64;
        let media = |i: usize| cuerpo.celulas.iter().map(|c| c[i].max(0) as i64).sum::<i64>() / n;
        let fi = Ficha { tol_frio: media(22), tol_calor: media(23), tope_e: 400 + fen.reserva / 2 + n * 60 + (fen.costo * 4 + 100) * 3 / 2, e_cria: fen.costo * 4 + 100, vel: fen.velocidad(), genes: g.genes.len(), adn: adn.clone(), cuerpo, fen, rep, sis, refs: 0 };
        let i = match self.libres.pop() { Some(i) => { self.fichas[i as usize] = fi; i } None => { self.fichas.push(fi); self.fichas.len() as u32 - 1 } };
        self.mapa.insert(adn, i);
        Some(i)
    }

    fn soltar(&mut self, f: u32) {
        let fi = &mut self.fichas[f as usize];
        fi.refs -= 1;
        if fi.refs == 0 {
            let adn = std::mem::take(&mut fi.adn);
            self.mapa.remove(&adn);
            self.libres.push(f);
        }
    }

    fn nacer(&mut self, f: u32, x: usize, y: usize, e: i64) {
        self.fichas[f as usize].refs += 1;
        let sis = self.fichas[f as usize].sis.clone();
        let rumbo = self.r.hasta(4) as u8;
        self.seres.push(Ser { f, x: x as u16, y: y as u16, rumbo, e, stock: [0; N_ELEM], edad: 0, sis, cria: None, avance: 0, premio: 0, suelta: false, vivo: true });
    }

    pub fn luz(&self, y: usize) -> i64 {
        let (lat, sur, est) = self.clima(y);
        (1600 - lat * 11 / 10 + sur * est * lat / 2500).max(0)
    }
    pub fn temp(&self, y: usize) -> i64 {
        let (lat, sur, est) = self.clima(y);
        800 - lat * 7 / 10 + sur * est * lat / 4000
    }
    /// latitud (0 en el ecuador, 1000 en el polo), hemisferio y estación (-1000 a 1000)
    fn clima(&self, y: usize) -> (i64, i64, i64) {
        let d = 2 * y as i64 + 1 - self.h as i64;
        let fase = (self.dia % DIAS_ANO) as i64 * 4000 / DIAS_ANO as i64; // 0..4000
        let est = if fase < 2000 { fase - 1000 } else { 3000 - fase };
        (d.abs() * 1000 / self.h as i64, d.signum(), est)
    }

    fn vecina(&self, x: usize, y: usize, rumbo: u8) -> (usize, usize) {
        match rumbo % 4 {
            0 => (x, y.saturating_sub(1)),
            1 => ((x + 1) % self.w, y),
            2 => (x, (y + 1).min(self.h - 1)),
            _ => ((x + self.w - 1) % self.w, y),
        }
    }

    /// suma exacta de átomos de cada elemento en todo el mundo
    pub fn materia(&self) -> [u128; N_ELEM] {
        let mut t = [0u128; N_ELEM];
        for c in 0..self.w * self.h { for e in 0..N_ELEM { t[e] += self.suelo[c][e] as u128 + self.restos[c][e] as u128; } }
        for s in &self.seres { let b = &self.fichas[s.f as usize].cuerpo.atomos; for e in 0..N_ELEM { t[e] += b[e] as u128 + s.stock[e] as u128; } }
        t
    }

    fn morir(&mut self, i: usize) {
        let s = &mut self.seres[i];
        if !s.vivo { return; }
        s.vivo = false;
        let c = s.y as usize * self.w + s.x as usize;
        let fi = &self.fichas[s.f as usize];
        for e in 0..N_ELEM { self.restos[c][e] += fi.cuerpo.atomos[e] + s.stock[e]; s.stock[e] = 0; }
        self.restos_e[c] += fi.cuerpo.celulas.len() as i64 * 100 + s.e.max(0);
        for k in 0..N_FIRMA { self.restos_firma[c][k] += fi.cuerpo.firma_material[k] / 1000; }
    }

    pub fn un_dia(&mut self) {
        let (w, h) = (self.w, self.h);
        for o in &mut self.ocup { o.clear(); }
        // luz tomada en cada lugar, separada por la altura de quien la toma: el alto da sombra al bajo
        let mut capta = vec![[0i64; LADO + 1]; w * h];
        for (i, s) in self.seres.iter().enumerate() {
            let c = s.y as usize * w + s.x as usize;
            self.ocup[c].push(i as u32);
            let fe = &self.fichas[s.f as usize].fen;
            capta[c][fe.alto.min(LADO)] += fe.capta_luz;
        }
        let n0 = self.seres.len();
        let mut nacen: Vec<(u32, usize, usize, i64)> = Vec::new();
        for i in 0..n0 {
            if !self.seres[i].vivo { continue; }
            let (f, x, y, rumbo) = { let s = &self.seres[i]; (s.f as usize, s.x as usize, s.y as usize, s.rumbo) };
            let c = y * w + x;
            let e0 = self.seres[i].e;
            // 1. sentir y actuar
            let mut sal = Salidas::default();
            if self.fichas[f].sis.conexiones() > 0 || self.fichas[f].sis.sensores > 0 || self.fichas[f].sis.efectoras > 0 {
                let (ix, iy) = self.vecina(x, y, rumbo + 3);
                let (dx, dy) = self.vecina(x, y, rumbo + 1);
                let (ci, cd) = (iy * w + ix, dy * w + dx);
                let est = [[self.luz(iy).min(1600) as i32 * 5 / 8, self.luz(dy).min(1600) as i32 * 5 / 8],
                    [(self.restos_e[ci] / 4).clamp(0, 1000) as i32, (self.restos_e[cd] / 4).clamp(0, 1000) as i32],
                    [(self.ocup[ci].len() as i32 * 100).min(1000), (self.ocup[cd].len() as i32 * 100).min(1000)],
                    [self.temp(iy).clamp(0, 1000) as i32, self.temp(dy).clamp(0, 1000) as i32]];
                let premio = self.seres[i].premio;
                sal = self.seres[i].sis.paso(&est, premio);
                self.cuenta.pasos += 1;
            }
            // 2. moverse: el empuje sale de células que se contraen; girar, de la diferencia entre lados
            let fen = &self.fichas[f].fen;
            let total = sal.empuje[0] + sal.empuje[1];
            let mut gasto_mov = 0;
            if total > 0 && fen.anclaje <= fen.empuje {
                let s = &mut self.seres[i];
                if sal.giro().abs() * 3 > total { s.rumbo = (s.rumbo + if sal.giro() > 0 { 3 } else { 1 }) % 4; }
                s.avance += total * 100 / (fen.celulas as i64 * 40 + fen.ancho as i64 * 60 + 1);
                gasto_mov = total / 40;
                if s.avance >= 1000 {
                    s.avance -= 1000;
                    let (nx, ny) = (s.x as usize, s.y as usize);
                    let r = s.rumbo;
                    let (nx, ny) = self.vecina(nx, ny, r);
                    let s = &mut self.seres[i];
                    s.x = nx as u16; s.y = ny as u16;
                }
            }
            // quien no se agarra al fondo puede ser arrastrado por el agua
            if self.fichas[f].fen.anclaje == 0 && self.r.prob(1, 50) {
                let d = self.r.hasta(4) as u8;
                let (nx, ny) = self.vecina(self.seres[i].x as usize, self.seres[i].y as usize, d);
                let s = &mut self.seres[i];
                s.x = nx as u16; s.y = ny as u16;
            }
            let (x, y) = (self.seres[i].x as usize, self.seres[i].y as usize);
            let c2 = y * w + x;
            // 3. energía: luz (compartida con quienes están en el mismo lugar) y digestión de restos
            let fen = &self.fichas[f].fen;
            let sombra: i64 = (1..=LADO).map(|a| if a >= fen.alto { capta[c][a] } else { capta[c][a] / 4 }).sum();
            let mut gana = fen.capta_luz * self.luz(y) / 1000 * 3000 / (3000 + sombra);
            if fen.digiere > 0 && self.restos_e[c2] > 0 {
                let d = encaje(&self.fichas[f].cuerpo.firma_digestiva, &self.restos_firma[c2]);
                let come = (fen.digiere * d / 1000).min(self.restos_e[c2]);
                self.restos_e[c2] -= come;
                gana += come;
                // con la energía vienen los átomos que le faltan
                let obj = match self.seres[i].cria { Some(k) => self.fichas[k as usize].cuerpo.atomos, None => self.fichas[f].cuerpo.atomos };
                for e in 0..N_ELEM {
                    let falta = obj[e].saturating_sub(self.seres[i].stock[e]);
                    let t = falta.min(self.restos[c2][e] / 10);
                    self.restos[c2][e] -= t; self.seres[i].stock[e] += t;
                }
            }
            // 4. atacar: toxinas y pinchos dañan a otro del mismo lugar si su química lo alcanza y su coraza no lo frena
            let fen = &self.fichas[f].fen;
            let arma = (fen.toxina + fen.pinchos) / 4;
            if arma > 0 && fen.digiere > 0 && self.ocup[c].len() > 1 {
                let v = self.ocup[c][self.r.hasta(self.ocup[c].len() as u32) as usize] as usize;
                if v != i && self.seres[v].vivo {
                    let fv = self.seres[v].f as usize;
                    let d = encaje(&self.fichas[f].cuerpo.firma_digestiva, &self.fichas[fv].cuerpo.firma_material);
                    let dano = arma * d / 1000 - self.fichas[fv].fen.coraza / 4;
                    if dano > 0 {
                        self.seres[v].e -= dano;
                        if self.seres[v].e < 0 { self.morir(v); self.cuenta.muertos_ataque += 1; }
                    }
                }
            }
            // 5. gasto: vivir, pensar, moverse, y aguantar frío o calor para los que no está hecho
            let fi = &self.fichas[f];
            let t = self.temp(y);
            let mal = (400 - t - fi.tol_frio / 4).max(0) + (t - 700 - fi.tol_calor / 4).max(0);
            let gasto = fi.fen.costo * (1000 + 2 * mal) / 1000 + sal.gasto + gasto_mov;
            let tope = fi.tope_e;
            {
                let s = &mut self.seres[i];
                s.e = (s.e + gana - gasto).min(tope);
                s.premio = (s.e - e0).clamp(-1000, 1000) as i32;
                s.edad += 1;
                s.suelta = sal.efecto[4] > 0;
            }
            if self.seres[i].e < 0 { self.morir(i); self.cuenta.muertos_hambre += 1; continue; }
            if self.r.prob(150 + self.seres[i].edad / 2, 100_000) { self.morir(i); self.cuenta.muertos_edad += 1; continue; }
            // 6. tomar del suelo los átomos que le faltan
            let obj = match self.seres[i].cria { Some(k) => self.fichas[k as usize].cuerpo.atomos, None => self.fichas[f].cuerpo.atomos };
            for e in 0..N_ELEM {
                let falta = obj[e].saturating_sub(self.seres[i].stock[e]);
                let t = falta.min(obj[e] / 15 + 1).min(self.suelo[c2][e] / 8);
                self.suelo[c2][e] -= t; self.seres[i].stock[e] += t;
            }
            // 7. reproducirse
            if self.seres[i].cria.is_none() && self.seres[i].e > tope / 2 {
                let mut adn = self.fichas[f].adn.clone();
                let mut dos = false;
                if self.seres[i].suelta {
                    for k in 0..self.ocup[c].len().min(6) {
                        let o = self.ocup[c][k] as usize;
                        if o == i || !self.seres[o].vivo || !self.seres[o].suelta { continue; }
                        let fo = self.seres[o].f as usize;
                        if reconocimiento(&self.fichas[f].cuerpo, &self.fichas[fo].cuerpo) < 500 { continue; }
                        if let Some(hijo) = recombinar(&self.fichas[f].adn, &self.fichas[fo].adn, &mut self.r) { adn = hijo; dos = true; break; }
                    }
                }
                let fid = self.fichas[f].rep.fidelidad;
                mutar(&mut adn, &mut self.r, fid);
                match self.ficha(adn) {
                    Some(k) => { self.fichas[k as usize].refs += 1; self.seres[i].cria = Some(k); if dos { self.cuenta.de_dos_padres += 1; } }
                    None => { self.seres[i].e -= self.fichas[f].fen.costo; self.cuenta.concepciones_fallidas += 1; }
                }
            }
            if let Some(k) = self.seres[i].cria {
                let (at, e_cria) = (self.fichas[k as usize].cuerpo.atomos, self.fichas[k as usize].e_cria);
                let s = &mut self.seres[i];
                if s.e >= e_cria + gasto && (0..N_ELEM).all(|e| s.stock[e] >= at[e]) {
                    for e in 0..N_ELEM { s.stock[e] -= at[e]; }
                    // lo que entrega de más a la cría depende de sus células de reserva
                    let extra = (sal.efecto[5]).min((s.e - e_cria) / 4).max(0);
                    s.e -= e_cria + extra;
                    s.cria = None;
                    nacen.push((k, x, y, e_cria + extra));
                }
            }
        }
        // nacimientos y limpieza
        for (k, x, y, e) in nacen {
            // la cría sale a la deriva: la mitad de las veces el agua la lleva a un lugar vecino
            let (x, y) = if self.r.prob(1, 2) { let d = self.r.hasta(4) as u8; self.vecina(x, y, d) } else { (x, y) };
            self.nacer(k, x, y, e);
            self.soltar(k); // la referencia que guardaba el padre
            self.cuenta.nacidos += 1;
        }
        let mut i = 0;
        while i < self.seres.len() {
            if self.seres[i].vivo { i += 1; continue; }
            let s = self.seres.swap_remove(i);
            if let Some(k) = s.cria { self.soltar(k); }
            self.soltar(s.f);
        }
        // los restos se deshacen y vuelven al suelo
        for c in 0..w * h {
            for e in 0..N_ELEM { let t = self.restos[c][e] / 50; self.restos[c][e] -= t; self.suelo[c][e] += t; }
            self.restos_e[c] -= self.restos_e[c] / 50;
            for k in 0..N_FIRMA { self.restos_firma[c][k] -= self.restos_firma[c][k] / 50; }
        }
        self.dia += 1;
    }
}
