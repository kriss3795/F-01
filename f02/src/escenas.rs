//! Grabación para el visor tipo juego: dónde está cada ser, día a día, durante los últimos días.
//! Solo LEE el mundo: grabar no cambia nada de lo que pasa en él.
use crate::mundo::*;
use std::collections::{HashMap, VecDeque};
use std::fmt::Write as _;
use std::path::Path;

/// días que guarda la grabación (el visor los repite en bucle, como en F-01)
const DIAS: usize = 12;
/// seres por día como máximo: con más, se graba uno de cada tantos (siempre los mismos)
const TOPE: usize = 6000;

struct Info {
    cuerpo: u32,
    frac: i64,
    edad: u32,
    e_pct: u8,
    pegado: u64,
    recorrido: u32,
    crias: u32,
}

#[derive(Default)]
pub struct Grabacion {
    cuadros: VecDeque<(u64, Vec<(u64, u8, u8, u8, u8)>)>,
    info: HashMap<u64, Info>,
    cuerpos: Vec<String>,
    cuerpo_de: HashMap<String, u32>,
    uno_de: u64,
}

fn base64(d: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(d.len() * 4 / 3 + 4);
    for t in d.chunks(3) {
        let b = [t[0], *t.get(1).unwrap_or(&0), *t.get(2).unwrap_or(&0)];
        let n = (b[0] as u32) << 16 | (b[1] as u32) << 8 | b[2] as u32;
        s.push(A[(n >> 18) as usize & 63] as char);
        s.push(A[(n >> 12) as usize & 63] as char);
        s.push(if t.len() > 1 { A[(n >> 6) as usize & 63] as char } else { '=' });
        s.push(if t.len() > 2 { A[n as usize & 63] as char } else { '=' });
    }
    s
}

/// El cuerpo real de una ficha, célula por célula: posición en la grilla del cuerpo, sus tres pigmentos
/// (rojo, verde, azul) y la función que más hace. También de qué vive y si se desplaza.
fn cuerpo_txt(m: &Mundo, f: u32) -> String {
    let fi = &m.fichas[f as usize];
    let c = &fi.cuerpo;
    let mut s = format!("[{},{},{},{},[", fi.esp, fi.fen.capta_luz, fi.fen.digiere, (fi.fen.empuje > 0) as u8);
    for (k, &(x, y)) in c.pos.iter().enumerate() {
        let cel = &c.celulas[k];
        let mejor = (0..cel.len()).max_by_key(|&p| cel[p]).unwrap_or(0);
        let _ = write!(s, "{}[{x},{y},{},{},{},{mejor}]", if k > 0 { "," } else { "" }, cel[12].max(0), cel[13].max(0), cel[14].max(0));
    }
    s + "]]"
}

impl Grabacion {
    /// Se llama una vez por día del mundo, después de vivirlo.
    pub fn registrar(&mut self, m: &Mundo) {
        let n = m.seres.len();
        let uno_de = (n.div_ceil(TOPE)).max(1) as u64;
        // el muestreo solo cambia si la población cambió mucho, para que no salten seres de un día a otro
        if self.uno_de == 0 || uno_de > self.uno_de || uno_de * 2 < self.uno_de { self.uno_de = uno_de; }
        let mut cuadro = Vec::with_capacity(n / self.uno_de as usize + 1);
        for s in &m.seres {
            if s.id % self.uno_de != 0 { continue; }
            let fi = &m.fichas[s.f as usize];
            let e_pct = (s.e.max(0) * 100 / fi.tope_e.max(1)).min(100) as u8;
            let mut marcas = 0u8;
            if s.rapidez > 0 { marcas |= 1; }
            if s.pegado != 0 { marcas |= 2; }
            if s.frac >= 1000 { marcas |= 4; }
            match self.info.get_mut(&s.id) {
                Some(i) => {
                    if s.crias > i.crias { marcas |= 8; }
                    if s.recorrido > i.recorrido { marcas |= 1; }
                    i.frac = s.frac; i.edad = s.edad; i.e_pct = e_pct; i.pegado = s.pegado; i.recorrido = s.recorrido; i.crias = s.crias;
                }
                None => {
                    let t = cuerpo_txt(m, s.f);
                    let k = match self.cuerpo_de.get(&t) {
                        Some(&k) => k,
                        None => { let k = self.cuerpos.len() as u32; self.cuerpo_de.insert(t.clone(), k); self.cuerpos.push(t); k }
                    };
                    self.info.insert(s.id, Info { cuerpo: k, frac: s.frac, edad: s.edad, e_pct, pegado: s.pegado, recorrido: s.recorrido, crias: s.crias });
                }
            }
            cuadro.push((s.id, s.x as u8, s.y as u8, s.rumbo(), marcas));
            if cuadro.len() >= 2 * TOPE { break; }
        }
        self.cuadros.push_back((m.dia, cuadro));
        while self.cuadros.len() > DIAS { self.cuadros.pop_front(); }
        // se olvida a quien ya no aparece en ningún día guardado
        if m.dia % DIAS as u64 == 0 {
            let mut vistos = std::collections::HashSet::new();
            for (_, c) in &self.cuadros { for e in c { vistos.insert(e.0); } }
            self.info.retain(|id, _| vistos.contains(id));
            if self.cuerpos.len() > 20_000 {
                // demasiados cuerpos guardados: se rehace la lista con los que siguen en uso
                let usados: std::collections::HashSet<u32> = self.info.values().map(|i| i.cuerpo).collect();
                let mut nuevo: HashMap<u32, u32> = HashMap::new();
                let (mut cs, mut cd) = (Vec::new(), HashMap::new());
                for (k, t) in self.cuerpos.iter().enumerate() {
                    if usados.contains(&(k as u32)) { nuevo.insert(k as u32, cs.len() as u32); cd.insert(t.clone(), cs.len() as u32); cs.push(t.clone()); }
                }
                for i in self.info.values_mut() { i.cuerpo = nuevo[&i.cuerpo]; }
                self.cuerpos = cs; self.cuerpo_de = cd;
            }
        }
    }

    /// Escribe escenas.json para el visor.
    pub fn exportar(&self, m: &Mundo, carpeta: &Path) -> std::io::Result<()> {
        if self.cuadros.is_empty() { return Ok(()); }
        // tabla de seres que aparecen en los días guardados
        let mut idx: HashMap<u64, u16> = HashMap::new();
        let mut orden: Vec<u64> = Vec::new();
        for (_, c) in &self.cuadros { for e in c { if !idx.contains_key(&e.0) && orden.len() < 65_000 { idx.insert(e.0, orden.len() as u16); orden.push(e.0); } } }
        let mut usados: Vec<u32> = orden.iter().filter_map(|id| self.info.get(id).map(|i| i.cuerpo)).collect();
        usados.sort(); usados.dedup();
        let cuerpo_n: HashMap<u32, usize> = usados.iter().enumerate().map(|(k, &c)| (c, k)).collect();
        let mut j = format!("{{\"mundo\":\"F-02\",\"w\":{},\"h\":{},\"dpa\":{},\"dia\":{},\"seres\":{},\"uno_de\":{},\"altura\":[", m.w, m.h, DIAS_ANO, m.dia, m.seres.len(), self.uno_de);
        for c in 0..m.w * m.h { let _ = write!(j, "{}{}", if c > 0 { "," } else { "" }, m.altura(c)); }
        j += "],\"luz\":[";
        for c in 0..m.w * m.h { let _ = write!(j, "{}{}", if c > 0 { "," } else { "" }, m.luz_c(c)); }
        j += "],\"especies\":[";
        for (k, e) in m.especies.iter().enumerate() {
            let _ = write!(j, "{}[{},{},{}]", if k > 0 { "," } else { "" }, js(&e.nombre), e.grupo, js(&e.plan.describir()));
        }
        j += "],\"grupos\":[";
        for (k, g) in m.grupos.iter().enumerate() { let _ = write!(j, "{}{}", if k > 0 { "," } else { "" }, js(&g.nombre)); }
        j += "],\"cuerpos\":[";
        for (k, &c) in usados.iter().enumerate() { let _ = write!(j, "{}{}", if k > 0 { "," } else { "" }, self.cuerpos[c as usize]); }
        // por ser: [número, cuerpo, crecido (0-1000), edad en días, energía %, al que va pegado (índice o -1), lugares recorridos]
        j += "],\"tabla\":[";
        for (k, id) in orden.iter().enumerate() {
            let i = &self.info[id];
            let peg = if i.pegado == 0 { -1 } else { idx.get(&i.pegado).map_or(-1, |&v| v as i64) };
            let _ = write!(j, "{}[{id},{},{},{},{},{peg},{}]", if k > 0 { "," } else { "" }, cuerpo_n[&i.cuerpo], i.frac, i.edad, i.e_pct, i.recorrido);
        }
        // cada día: cuántos, y por ser: índice (2 bytes), lugar x, lugar y, rumbo, marcas
        // marcas: 1 se movió, 2 va pegado a otro, 4 adulto, 8 tuvo cría ese día
        let mut b: Vec<u8> = Vec::new();
        for (_, c) in &self.cuadros {
            let n = c.iter().filter(|e| idx.contains_key(&e.0)).count() as u16;
            b.extend_from_slice(&n.to_le_bytes());
            for e in c { if let Some(&k) = idx.get(&e.0) { b.extend_from_slice(&k.to_le_bytes()); b.extend_from_slice(&[e.1, e.2, e.3, e.4]); } }
        }
        let _ = write!(j, "],\"desde\":{},\"n\":{},\"cuadros\":\"{}\"}}", self.cuadros[0].0, self.cuadros.len(), base64(&b));
        let tmp = carpeta.join("escenas.json.tmp");
        std::fs::write(&tmp, j.as_bytes())?;
        std::fs::rename(tmp, carpeta.join("escenas.json"))
    }
}

fn js(t: &str) -> String {
    let mut o = String::from("\"");
    for c in t.chars() { match c { '"' => o += "\\\"", '\\' => o += "\\\\", '\n' => o += "\\n", c => o.push(c) } }
    o + "\""
}
