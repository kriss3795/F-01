//! Etapa 7a de F-02: un mundo donde los seres viven en el tiempo.
//!
//! La materia es exacta: cada átomo está en el suelo, en restos, en un cuerpo o en la reserva de
//! un ser, y la suma por elemento no cambia nunca. La energía entra por la luz y se gasta viviendo.
use crate::azar::Azar;
use crate::cuerpo::*;
use crate::especies::*;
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
    pub esp: u32,
    tol_frio: i64,
    tol_calor: i64,
    tol_seco: i64,
    /// cuán pegajosas son sus células: dos crías recién soltadas que se tocan pueden fundirse
    pega: i64,
    tope_e: i64,
    /// la cría nace como una sola célula: estos son sus átomos y su energía al nacer
    prop: [u64; N_ELEM],
    e_prop: i64,
}

pub struct Especie {
    pub madre: Option<u32>,
    pub nace: u64,
    pub muere: Option<u64>,
    rep_adn: Vec<u8>,
    rep_cuerpo: Cuerpo,
    pub plan: Plan,
    pub nombre: String,
    pub grupo: u32,
    pub vivos: u32,
    pub tejidos: Vec<String>,
}

pub struct Grupo {
    pub nombre: String,
    pub nace: u64,
    pub de: Option<u32>,
    plan: Plan,
}

pub struct Ser {
    pub f: u32,
    pub x: u16,
    pub y: u16,
    rumbo: u8,
    pub e: i64,
    stock: [u64; N_ELEM],
    /// átomos que ya forman su cuerpo; crece hasta completar los de su genoma
    at: [u64; N_ELEM],
    /// cuánto ha crecido, de 0 a 1000 (1000 = adulto)
    pub frac: i64,
    pub edad: u32,
    sis: Sistema,
    cria: Option<u32>,
    avance: i64,
    premio: i32,
    suelta: bool,
    vivo: bool,
    /// lugares que ha recorrido por su propio empuje
    pub recorrido: u32,
}

#[derive(Default, Clone, Debug)]
pub struct Cuenta {
    pub nacidos: u64,
    pub de_dos_padres: u64,
    pub muertos_hambre: u64,
    pub muertos_edad: u64,
    pub muertos_ataque: u64,
    pub muertos_evento: u64,
    pub tragados: u64,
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
    /// tiempo gastado en leer genomas, desarrollar cuerpos y analizarlos (solo para medir)
    pub reloj: [std::time::Duration; 3],
    /// altura de cada lugar: negativa es profundidad bajo el agua, positiva es tierra
    pub alt: Vec<i16>,
    hielo_hasta: u64,
    polvo_hasta: u64,
    polvo_en: (i64, i64),
    /// cuántas veces más frecuentes son los eventos (1 = normal; solo se sube para probar)
    pub ritmo_eventos: u32,
    pub eventos: Vec<(u64, String)>,
    pub especies: Vec<Especie>,
    /// de 16 tramos sondeados, cuántos deben coincidir para que dos genomas puedan cruzarse (6; se sube solo para probar)
    pub exigencia_cruce: usize,
    pub grupos: Vec<Grupo>,
    /// cosas que aparecen por primera vez en el mundo, con el nombre que se les dio
    pub hitos: Vec<(u64, String)>,
    vistos: std::collections::HashSet<String>,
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
            fichas: Vec::new(), libres: Vec::new(), mapa: HashMap::new(), seres: Vec::new(), r: Azar::nuevo(semilla), dia: 0, cuenta: Cuenta::default(), reloj: Default::default(), alt: vec![-150; w * h], hielo_hasta: 0, polvo_hasta: 0, polvo_en: (0, 0), ritmo_eventos: 1, eventos: Vec::new(), especies: Vec::new(), exigencia_cruce: 6, grupos: Vec::new(), hitos: Vec::new(), vistos: Default::default(), ocup: vec![Vec::new(); w * h] };
        // relieve: unas cuantas elevaciones y fosas al azar sobre un fondo marino
        for _ in 0..14 {
            let (cx, cy, rad) = (m.r.hasta(w as u32) as i64, m.r.hasta(h as u32) as i64, m.r.entre(3, 9) as i64);
            let alto = m.r.entre(150, 520) as i64 * if m.r.prob(3, 5) { 1 } else { -1 };
            for y in 0..h as i64 { for x in 0..w as i64 {
                let dx = (x - cx).abs().min(w as i64 - (x - cx).abs());
                let d2 = dx * dx + (y - cy) * (y - cy);
                if d2 < rad * rad { let c = y as usize * w + x as usize; m.alt[c] = (m.alt[c] as i64 + alto * (rad * rad - d2) / (rad * rad)).clamp(-800, 400) as i16; }
            } }
        }
        let f = m.ficha(fundador.to_vec(), 0).expect("el ser inicial no forma cuerpo");
        m.nueva_especie(f, None);
        let base = m.fichas[f as usize].cuerpo.atomos;
        for c in 0..w * h {
            for e in 0..N_ELEM {
                m.suelo[c][e] = base[e].max(2000) * 10 * m.r.entre(50, 150) as u64 / 100;
            }
        }
        for _ in 0..cuantos {
            let (x, y) = (m.r.hasta(w as u32) as usize, h / 3 + m.r.hasta((h / 3).max(1) as u32) as usize);
            let c = y * w + x;
            if m.alt[c] >= 0 || m.alt[c] < -350 || (0..N_ELEM).any(|e| m.suelo[c][e] < base[e]) { continue; }
            for e in 0..N_ELEM { m.suelo[c][e] -= base[e]; }
            m.nacer(f, x, y, m.fichas[f as usize].tope_e / 2, base);
        }
        m
    }

    fn ficha(&mut self, adn: Vec<u8>, esp: u32) -> Option<u32> {
        if let Some(&i) = self.mapa.get(&adn) { return Some(i); }
        let t0 = std::time::Instant::now();
        let g = leer_genoma(self.q, &adn);
        let t1 = std::time::Instant::now();
        let cuerpo = desarrollar(&g);
        let t2 = std::time::Instant::now();
        self.reloj[0] += t1 - t0; self.reloj[1] += t2 - t1;
        if cuerpo.pos.is_empty() { return None; }
        let fen = analizar(&cuerpo, adn.len());
        let rep = reproduccion(&cuerpo, fen.cavidades);
        let sis = construir(&cuerpo);
        self.reloj[2] += t2.elapsed();
        let n = cuerpo.celulas.len() as i64;
        let media = |i: usize| cuerpo.celulas.iter().map(|c| c[i].max(0) as i64).sum::<i64>() / n;
        let mut prop = cuerpo.atomos;
        for e in 0..N_ELEM { prop[e] /= n as u64; }
        let fi = Ficha { tol_frio: media(22), tol_calor: media(23), tol_seco: media(24) + media(21), pega: media(9) + media(38), tope_e: fen.reserva / 2 + fen.costo * 8, prop, e_prop: fen.costo * 4 / n + 1, genes: g.genes.len(), esp, adn: adn.clone(), cuerpo, fen, rep, sis, refs: 0 };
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

    fn nacer(&mut self, f: u32, x: usize, y: usize, e: i64, at: [u64; N_ELEM]) {
        self.fichas[f as usize].refs += 1;
        let sis = self.fichas[f as usize].sis.clone();
        let rumbo = self.r.hasta(4) as u8;
        let k = self.seres.len();
        self.seres.push(Ser { f, x: x as u16, y: y as u16, rumbo, e, stock: [0; N_ELEM], at, frac: 0, edad: 0, sis, cria: None, avance: 0, premio: 0, suelta: false, vivo: true, recorrido: 0 });
        self.medir(k);
    }

    fn medir(&mut self, i: usize) {
        let obj = &self.fichas[self.seres[i].f as usize].cuerpo.atomos;
        let s = &mut self.seres[i];
        if (0..N_ELEM).all(|e| s.at[e] >= obj[e]) { s.frac = 1000; return; }
        let (a, t): (u128, u128) = (s.at.iter().map(|&v| v as u128).sum(), obj.iter().map(|&v| v as u128).sum());
        s.frac = ((a * 1000 / t.max(1)) as i64).clamp(1, 999);
    }

    /// qué átomos le faltan: para terminar de crecer, o (ya adulto) para la célula que será su cría
    fn falta(&self, i: usize) -> [u64; N_ELEM] {
        let s = &self.seres[i];
        let mut f = [0u64; N_ELEM];
        if s.frac < 1000 {
            let obj = &self.fichas[s.f as usize].cuerpo.atomos;
            for e in 0..N_ELEM { f[e] = obj[e].saturating_sub(s.at[e]); }
        } else {
            let obj = match s.cria { Some(k) => &self.fichas[k as usize].prop, None => &self.fichas[s.f as usize].prop };
            for e in 0..N_ELEM { f[e] = obj[e].saturating_sub(s.stock[e]); }
        }
        f
    }

    fn recibir(&mut self, i: usize, e: usize, t: u64) {
        let s = &mut self.seres[i];
        if s.frac < 1000 { s.at[e] += t } else { s.stock[e] += t }
    }

    pub fn luz(&self, y: usize) -> i64 {
        let (lat, sur, est) = self.clima(y);
        (1600 - lat * 11 / 10 + sur * est * lat / 2500).max(0)
    }
    /// luz que llega al fondo de un lugar: el agua profunda la apaga; el polvo de un impacto, también
    pub fn luz_c(&self, c: usize) -> i64 {
        let mut l = self.luz(c / self.w);
        let a = self.alt[c] as i64;
        if a < 0 { l = l * 1000 / (1000 - a * 2); }
        if self.dia < self.polvo_hasta {
            // la penumbra de un impacto cubre una región, no el mundo entero: siempre queda refugio
            let (x, y) = ((c % self.w) as i64, (c / self.w) as i64);
            let dx = (x - self.polvo_en.0).abs().min(self.w as i64 - (x - self.polvo_en.0).abs());
            if dx * dx + (y - self.polvo_en.1) * (y - self.polvo_en.1) <= 144 { l /= 2; }
        }
        l
    }
    pub fn temp_c(&self, c: usize) -> i64 {
        self.temp(c / self.w) - (self.alt[c] as i64).max(0) / 3 - if self.dia < self.hielo_hasta { 150 } else { 0 }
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
        for s in &self.seres { for e in 0..N_ELEM { t[e] += s.at[e] as u128 + s.stock[e] as u128; } }
        t
    }

    fn morir(&mut self, i: usize) {
        let s = &mut self.seres[i];
        if !s.vivo { return; }
        s.vivo = false;
        let c = s.y as usize * self.w + s.x as usize;
        let fi = &self.fichas[s.f as usize];
        for e in 0..N_ELEM { self.restos[c][e] += s.at[e] + s.stock[e]; s.stock[e] = 0; s.at[e] = 0; }
        self.restos_e[c] += fi.cuerpo.celulas.len() as i64 * 100 * s.frac / 1000 + s.e.max(0);
        for k in 0..N_FIRMA { self.restos_firma[c][k] += fi.cuerpo.firma_material[k] / 1000 * s.frac / 1000; }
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
            capta[c][fe.alto.min(LADO)] += fe.capta_luz * s.frac / 1000;
        }
        let n0 = self.seres.len();
        let mut nacen: Vec<(u32, usize, usize, i64, [u64; N_ELEM])> = Vec::new();
        for i in 0..n0 {
            if !self.seres[i].vivo { continue; }
            let (f, x, y, rumbo) = { let s = &self.seres[i]; (s.f as usize, s.x as usize, s.y as usize, s.rumbo) };
            let c = y * w + x;
            let e0 = self.seres[i].e;
            let frac = self.seres[i].frac;
            // 1. sentir y actuar
            let mut sal = Salidas::default();
            if self.fichas[f].sis.conexiones() > 0 || self.fichas[f].sis.sensores > 0 || self.fichas[f].sis.efectoras > 0 {
                let (ix, iy) = self.vecina(x, y, rumbo + 3);
                let (dx, dy) = self.vecina(x, y, rumbo + 1);
                let (ci, cd) = (iy * w + ix, dy * w + dx);
                let est = [[self.luz_c(ci).min(1600) as i32 * 5 / 8, self.luz_c(cd).min(1600) as i32 * 5 / 8],
                    [(self.restos_e[ci] / 4).clamp(0, 1000) as i32, (self.restos_e[cd] / 4).clamp(0, 1000) as i32],
                    [(self.ocup[ci].len() as i32 * 100).min(1000), (self.ocup[cd].len() as i32 * 100).min(1000)],
                    [self.temp_c(ci).clamp(0, 1000) as i32, self.temp_c(cd).clamp(0, 1000) as i32]];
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
                    s.recorrido += 1;
                }
            }
            // quien no se agarra al fondo puede ser arrastrado por el agua
            let aqui = self.seres[i].y as usize * w + self.seres[i].x as usize;
            if self.alt[aqui] < 0 && self.fichas[f].fen.anclaje == 0 && self.r.prob(1, 50) {
                let d = self.r.hasta(4) as u8;
                let (nx, ny) = self.vecina(self.seres[i].x as usize, self.seres[i].y as usize, d);
                if self.alt[ny * w + nx] < 0 {
                    let s = &mut self.seres[i];
                    s.x = nx as u16; s.y = ny as u16;
                }
            }
            let (x, y) = (self.seres[i].x as usize, self.seres[i].y as usize);
            let c2 = y * w + x;
            // 3. energía: luz (compartida con quienes están en el mismo lugar) y digestión de restos
            let fen = &self.fichas[f].fen;
            let sombra: i64 = (1..=LADO).map(|a| if a >= fen.alto { capta[c][a] } else { capta[c][a] / 4 }).sum();
            let mut gana = fen.capta_luz * frac / 1000 * self.luz_c(c2) / 1000 * 3000 / (3000 + sombra);
            if fen.digiere > 0 && self.restos_e[c2] > 0 {
                let d = (encaje(&self.fichas[f].cuerpo.firma_digestiva, &self.restos_firma[c2]) * 3).min(1000);
                let come = (fen.digiere * frac / 1000 * d / 1000).min(self.restos_e[c2]);
                self.restos_e[c2] -= come;
                gana += come;
                // con la energía vienen los átomos que le faltan
                let falta = self.falta(i);
                for e in 0..N_ELEM {
                    let t = falta[e].min(self.restos[c2][e] / 10);
                    self.restos[c2][e] -= t; self.recibir(i, e, t);
                }
            }
            // 4. atacar: toxinas y pinchos dañan a otro del mismo lugar si su química lo alcanza y su coraza no lo frena
            let fen = &self.fichas[f].fen;
            let arma = (fen.toxina + fen.pinchos) / 4;
            if arma > 0 && fen.digiere > 0 && self.ocup[c].len() > 1 {
                let v = self.ocup[c][self.r.hasta(self.ocup[c].len() as u32) as usize] as usize;
                if v != i && self.seres[v].vivo {
                    let fv = self.seres[v].f as usize;
                    let d = (encaje(&self.fichas[f].cuerpo.firma_digestiva, &self.fichas[fv].cuerpo.firma_material) * 3).min(1000);
                    let dano = arma * d / 1000 - self.fichas[fv].fen.coraza / 4;
                    if dano > 0 {
                        self.seres[v].e -= dano;
                        if self.seres[v].e < 0 { self.morir(v); self.cuenta.muertos_ataque += 1; }
                    }
                }
            }
            // 4b. tragarse entero a otro: solo si cabe (tres veces más chico) y su química y su coraza lo permiten
            let fen = &self.fichas[f].fen;
            let mis_celulas = fen.celulas as i64 * frac;
            if fen.digiere > 0 && mis_celulas >= 3000 && self.ocup[c].len() > 1 {
                let v = self.ocup[c][self.r.hasta(self.ocup[c].len() as u32) as usize] as usize;
                let fv = self.seres[v].f as usize;
                if v != i && self.seres[v].vivo && self.fichas[fv].fen.celulas as i64 * self.seres[v].frac * 3 <= mis_celulas {
                    let d = (encaje(&self.fichas[f].cuerpo.firma_digestiva, &self.fichas[fv].cuerpo.firma_material) * 3).min(1000);
                    if fen.digiere * frac / 1000 * d / 1000 > self.fichas[fv].fen.coraza / 4 + 20 {
                        let cv = self.seres[v].y as usize * w + self.seres[v].x as usize;
                        let botin = ((self.fichas[fv].fen.celulas as i64 * 100 * self.seres[v].frac / 1000 + self.seres[v].e.max(0)) * d / 1000).max(0);
                        self.morir(v);
                        self.cuenta.tragados += 1;
                        let botin = botin.min(self.restos_e[cv]);
                        self.restos_e[cv] -= botin;
                        gana += botin;
                        let falta = self.falta(i);
                        for e in 0..N_ELEM {
                            let t = falta[e].min(self.restos[cv][e] / 2);
                            self.restos[cv][e] -= t; self.recibir(i, e, t);
                        }
                    }
                }
            }
            // 5. gasto: vivir, pensar, moverse, y aguantar frío o calor para los que no está hecho
            let fi = &self.fichas[f];
            let t = self.temp_c(c2);
            // fuera del agua hay que aguantar la sequedad
            let seco = if self.alt[c2] >= 0 { (300 - fi.tol_seco / 4).max(0) } else { 0 };
            let mal = (400 - t - fi.tol_frio / 4).max(0) + (t - 700 - fi.tol_calor / 4).max(0) + seco;
            let gasto = (fi.fen.costo * frac / 1000).max(1) * (1000 + 2 * mal) / 1000 + (sal.gasto + gasto_mov) * frac / 1000;
            let tope = (fi.tope_e * frac / 1000).max(fi.e_prop * 2);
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
            // cuanto más cuerpo tiene, más rápido toma (y crecer cuesta energía: solo crece si le sobra)
            let falta = self.falta(i);
            if frac >= 1000 || self.seres[i].e > tope / 4 {
                for e in 0..N_ELEM {
                    let ritmo = self.seres[i].at[e] / 15 + self.fichas[f].prop[e] / 4 + 1;
                    let t = falta[e].min(ritmo).min(self.suelo[c2][e] / 8);
                    self.suelo[c2][e] -= t; self.recibir(i, e, t);
                }
                if frac < 1000 { self.medir(i); }
            }
            // 7. reproducirse
            if frac >= 1000 && self.seres[i].cria.is_none() && self.seres[i].e > tope / 2 {
                let mut adn = self.fichas[f].adn.clone();
                let fid = self.fichas[f].rep.fidelidad;
                mutar(&mut adn, &mut self.r, fid);
                let esp = self.fichas[f].esp;
                match self.ficha(adn, esp) {
                    Some(k) => { self.fichas[k as usize].refs += 1; self.seres[i].cria = Some(k); }
                    None => { self.seres[i].e -= self.fichas[f].fen.costo; self.cuenta.concepciones_fallidas += 1; }
                }
            }
            if let Some(k) = self.seres[i].cria {
                let (at, e_cria) = (self.fichas[k as usize].prop, self.fichas[k as usize].e_prop);
                let s = &mut self.seres[i];
                if s.e >= e_cria + gasto && (0..N_ELEM).all(|e| s.stock[e] >= at[e]) {
                    for e in 0..N_ELEM { s.stock[e] -= at[e]; }
                    // lo que entrega de más a la cría depende de sus células de reserva
                    let extra = (sal.efecto[5]).min((s.e - e_cria) / 4).max(0);
                    s.e -= e_cria + extra;
                    s.cria = None;
                    nacen.push((k, x, y, e_cria + extra, at));
                }
            }
        }
        // nacimientos y limpieza
        // dos crías recién soltadas que caen en el mismo lugar pueden fundirse en una sola, si se
        // reconocen, son pegajosas y sus genomas aún pueden cruzarse: así nace una cría de dos padres,
        // con la materia y la energía de las dos
        let mut nacen = nacen;
        let mut j = 0;
        while j < nacen.len() {
            let mut m = j + 1;
            while m < nacen.len() {
                let (a, b) = (nacen[j].0 as usize, nacen[m].0 as usize);
                if nacen[j].1 == nacen[m].1 && nacen[j].2 == nacen[m].2 && a != b
                    && self.r.prob(((self.fichas[a].pega + self.fichas[b].pega) / 4).clamp(0, 1000) as u32, 1000)
                    && reconocimiento(&self.fichas[a].cuerpo, &self.fichas[b].cuerpo) >= 500 {
                    if let Some(h) = recombinar(&self.fichas[a].adn, &self.fichas[b].adn, &mut self.r) {
                        let esp = self.fichas[a].esp;
                        if let Some(z) = self.ficha(h, esp) {
                            self.fichas[z as usize].refs += 1;
                            let otro = nacen.remove(m);
                            let uno = &mut nacen[j];
                            let viejo = uno.0;
                            uno.0 = z; uno.3 += otro.3;
                            for e in 0..N_ELEM { uno.4[e] += otro.4[e]; }
                            self.soltar(viejo); self.soltar(otro.0);
                            self.cuenta.de_dos_padres += 1;
                            break;
                        }
                    }
                }
                m += 1;
            }
            j += 1;
        }
        for (k, x, y, e, at) in nacen {
            // la cría sale a la deriva: la mitad de las veces el agua la lleva a un lugar vecino
            let (x, y) = if self.alt[y * self.w + x] < 0 && self.r.prob(1, 2) { let d = self.r.hasta(4) as u8; let (nx, ny) = self.vecina(x, y, d); if self.alt[ny * self.w + nx] < 0 { (nx, ny) } else { (x, y) } } else { (x, y) };
            self.nacer(k, x, y, e, at);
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
        if self.dia % DIAS_ANO == 0 { self.eventos_del_ano(); }
        if self.dia % (5 * DIAS_ANO) == 0 { self.censo(); }
    }

    fn nueva_especie(&mut self, f: u32, madre: Option<u32>) -> u32 {
        let fi = &self.fichas[f as usize];
        let p = plan(&fi.cuerpo, &fi.fen);
        let tej = tejidos(&fi.cuerpo);
        let ano = self.dia / DIAS_ANO;
        // ¿inaugura un modo de vida que su grupo no tenía? Entonces funda un grupo mayor
        // si algún grupo de sus antepasados ya vivía así, pertenece a ese
        let mut hallado = None;
        let mut g = madre.map(|m| self.especies[m as usize].grupo);
        while let Some(k) = g {
            if !p.otro_modo(&self.grupos[k as usize].plan) { hallado = Some(k); break; }
            g = self.grupos[k as usize].de;
        }
        let grupo = match hallado {
            Some(k) => k,
            None => {
                let de = madre.map(|m| self.especies[m as usize].grupo);
                let mut nombre = p.nombre_grupo();
                if self.grupos.iter().any(|g| g.nombre == nombre) { nombre = format!("{nombre} ({})", raiz(&fi.adn)); }
                self.hitos.push((self.dia, format!("año {ano}: nace un grupo nuevo, los {nombre}")));
                self.grupos.push(Grupo { nombre, nace: self.dia, de, plan: p.clone() });
                self.grupos.len() as u32 - 1
            }
        };
        let nombre = raiz(&fi.adn);
        if madre.is_none() {
            self.vistos.insert(format!("una forma nueva: {}", p.describir()));
            for t in &tej { self.vistos.insert(format!("un {t}")); self.hitos.push((self.dia, format!("año {ano}: el primer ser, {nombre}, es un {} con un {t}", p.describir()))); }
        }
        self.especies.push(Especie { madre, nace: self.dia, muere: None, rep_adn: fi.adn.clone(), rep_cuerpo: fi.cuerpo.clone(), plan: p, nombre, grupo, vivos: 0, tejidos: tej });
        let id = self.especies.len() as u32 - 1;
        self.fichas[f as usize].esp = id;
        id
    }

    fn compatible(&self, f: usize, e: usize) -> bool {
        let (fi, es) = (&self.fichas[f], &self.especies[e]);
        reconocimiento(&fi.cuerpo, &es.rep_cuerpo) >= 500 && cruzables(&fi.adn, &es.rep_adn, self.exigencia_cruce)
    }

    /// Cada cinco años: contar las especies, anotar las que se extinguieron y ver si de alguna se
    /// separó un grupo que ya no puede cruzarse con ella. Eso, y nada más, es una especie nueva.
    pub fn censo(&mut self) {
        for e in &mut self.especies { e.vivos = 0; }
        for s in &self.seres { let e = self.fichas[s.f as usize].esp as usize; self.especies[e].vivos += 1; }
        let ano = self.dia / DIAS_ANO;
        for k in 0..self.especies.len() {
            if self.especies[k].vivos == 0 && self.especies[k].muere.is_none() {
                self.especies[k].muere = Some(self.dia);
                let dur = (self.dia - self.especies[k].nace) / DIAS_ANO;
                self.hitos.push((self.dia, format!("año {ano}: se extingue {} tras {dur} años", self.especies[k].nombre)));
            }
        }
        let n = self.seres.len();
        if n == 0 { return; }
        // formas y tejidos nuevos que se han vuelto comunes, aunque sigan siendo la misma especie
        let mut cuenta: HashMap<String, (u32, u32)> = HashMap::new();
        let mut orden: Vec<String> = Vec::new();
        let mut hecho: HashMap<u32, (String, Vec<String>, bool, bool)> = HashMap::new();
        for s in &self.seres {
            let fi = &self.fichas[s.f as usize];
            let d = hecho.entry(s.f).or_insert_with(|| (plan(&fi.cuerpo, &fi.fen).describir(), tejidos(&fi.cuerpo), fi.fen.cavidades > 0, fi.fen.bolsillos > 0));
            let mut claves = vec![format!("una forma nueva: {}", d.0)];
            for t in &d.1 { claves.push(format!("un {t}")); }
            if d.2 { claves.push("una cavidad cerrada dentro del cuerpo".to_string()); }
            if d.3 { claves.push("un bolsillo abierto al exterior".to_string()); }
            if s.recorrido > 0 { claves.push("seres que se desplazan por su propio empuje".to_string()); }
            for k in claves {
                if self.vistos.contains(&k) { continue; }
                let e = cuenta.entry(k.clone()).or_insert_with(|| { orden.push(k); (0, fi.esp) });
                e.0 += 1;
            }
        }
        for k in orden {
            let (c, esp) = cuenta[&k];
            if c >= 25 {
                self.hitos.push((self.dia, format!("año {ano}: se vuelve común {k} ({c} seres, en {})", self.especies[esp as usize].nombre)));
                self.vistos.insert(k);
            }
        }
        let salto = (n / 300).max(1);
        let mut probados = vec![0u32; self.especies.len()];
        let mut fallan: Vec<Vec<u32>> = vec![Vec::new(); self.especies.len()];
        let mut i = 0;
        while i < n {
            let f = self.seres[i].f;
            let e = self.fichas[f as usize].esp as usize;
            probados[e] += 1;
            if !self.compatible(f as usize, e) { fallan[e].push(f); }
            i += salto;
        }
        for e in 0..probados.len() {
            if fallan[e].len() < 8 || fallan[e].len() * 10 < probados[e] as usize { continue; }
            let nueva = self.nueva_especie(fallan[e][0], Some(e as u32)) as usize;
            let mut cuantos = 0;
            for f in 0..self.fichas.len() {
                if self.fichas[f].refs > 0 && self.fichas[f].esp as usize == e && !self.compatible(f, e) && self.compatible(f, nueva) { self.fichas[f].esp = nueva as u32; cuantos += 1; }
            }
            let (a, b) = (self.especies[nueva].nombre.clone(), self.especies[e].nombre.clone());
            let d = self.especies[nueva].plan.describir();
            self.hitos.push((self.dia, format!("año {ano}: {a} se separa de {b} y ya no puede cruzarse con ella ({cuantos} linajes). Es un {d}")));
        }
    }

    /// Mata a todo lo que hay en un radio; su materia queda como restos en el mismo lugar.
    fn arrasar(&mut self, cx: usize, cy: usize, radio: i64) -> u64 {
        let mut n = 0;
        for i in 0..self.seres.len() {
            let (x, y) = (self.seres[i].x as i64, self.seres[i].y as i64);
            let dx = (x - cx as i64).abs().min(self.w as i64 - (x - cx as i64).abs());
            if self.seres[i].vivo && dx * dx + (y - cy as i64) * (y - cy as i64) <= radio * radio { self.morir(i); n += 1; }
        }
        let mut i = 0;
        while i < self.seres.len() {
            if self.seres[i].vivo { i += 1; continue; }
            let s = self.seres.swap_remove(i);
            if let Some(k) = s.cria { self.soltar(k); }
            self.soltar(s.f);
        }
        self.cuenta.muertos_evento += n;
        n
    }

    /// Sucesos que nadie decide: salen del azar del mundo. No crean ni destruyen materia.
    fn eventos_del_ano(&mut self) {
        let (w, h, k) = (self.w, self.h, self.ritmo_eventos);
        let ano = self.dia / DIAS_ANO;
        if self.r.prob(k, 20) {
            let (x, y) = (self.r.hasta(w as u32) as usize, self.r.hasta(h as u32) as usize);
            let n = self.arrasar(x, y, 2);
            for dy in -2i64..=2 { for dx in -2i64..=2 {
                let (nx, ny) = ((x as i64 + dx).rem_euclid(w as i64) as usize, (y as i64 + dy).clamp(0, h as i64 - 1) as usize);
                let sube = 300 - 70 * (dx * dx + dy * dy);
                if sube > 0 { let c = ny * w + nx; self.alt[c] = (self.alt[c] as i64 + sube).min(400) as i16; }
            } }
            self.eventos.push((self.dia, format!("año {ano}: erupción en ({x},{y}); el fondo sube; {n} muertos")));
        }
        if self.r.prob(k, 400) {
            let (x, y) = (self.r.hasta(w as u32) as usize, self.r.hasta(h as u32) as usize);
            let n = self.arrasar(x, y, 6);
            let c = y * w + x;
            self.alt[c] = (self.alt[c] as i64 - 250).max(-800) as i16;
            self.polvo_hasta = self.dia + DIAS_ANO;
            self.polvo_en = (x as i64, y as i64);
            self.eventos.push((self.dia, format!("año {ano}: impacto de un meteorito en ({x},{y}); {n} muertos; un año de penumbra en la región")));
        }
        if self.dia >= self.hielo_hasta && self.r.prob(k, 150) {
            let dura = self.r.entre(20, 40) as u64;
            self.hielo_hasta = self.dia + dura * DIAS_ANO;
            self.eventos.push((self.dia, format!("año {ano}: empieza una glaciación de {dura} años")));
        }
    }
}
