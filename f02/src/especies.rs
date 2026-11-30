//! Etapa 8a de F-02: ponerle nombre a lo que aparece.
//!
//! No hay lista de órganos ni de animales. Los nombres se arman mirando el cuerpo real: su forma,
//! de qué vive, si se desplaza, y qué hace cada uno de sus tejidos y dónde está.
use crate::cuerpo::*;
use crate::fisiologia::*;
use crate::quimica::*;

#[derive(Clone, PartialEq, Debug)]
pub struct Plan {
    /// 0 vive de la luz, 1 mixto, 2 vive de digerir
    pub come: u8,
    pub movil: bool,
    pub tipos: u8,
    pub cavidad: bool,
    pub forma: &'static str,
}

pub fn plan(c: &Cuerpo, f: &Fenotipo) -> Plan {
    let forma = if f.celulas <= 3 { "grano" }
        else if f.cavidades > 0 { "vejiga" }
        else if f.bolsillos > 0 { "copa" }
        else if f.alto >= 2 * f.ancho { "torre" }
        else if f.ancho >= 3 * f.alto { "tapiz" }
        else if f.celulas * 2 < f.ancho * f.alto { "rama" }
        else { "bloque" };
    let come = if f.capta_luz > 3 * f.digiere { 0 } else if f.digiere > f.capta_luz { 2 } else { 1 };
    Plan { come, movil: f.empuje > f.anclaje && f.velocidad() >= 5, tipos: c.tipos.min(9) as u8, cavidad: f.cavidades > 0, forma }
}

pub const FORMAS: [&str; 7] = ["grano", "vejiga", "copa", "torre", "tapiz", "rama", "bloque"];

impl Plan {
    /// ¿es otro modo de vida, y no solo otra forma?
    pub fn otro_modo(&self, o: &Plan) -> bool {
        self.come != o.come || self.tipos != o.tipos || self.cavidad != o.cavidad
    }
    pub fn describir(&self) -> String {
        let come = ["vive de la luz", "vive de la luz y de digerir", "vive de digerir"][self.come as usize];
        format!("{} {}, {}, {} tejido{}", self.forma, if self.movil { "que se desplaza" } else { "fijo" }, come, self.tipos, if self.tipos == 1 { "" } else { "s" })
    }
    pub fn nombre_grupo(&self) -> String {
        let plural = match self.forma { "tapiz" => "Tapices".to_string(), f => { let mut s = f.to_string(); s[..1].make_ascii_uppercase(); s + "s" } };
        let come = ["de luz", "mixtos", "comedores"][self.come as usize];
        format!("{plural} {come} de {} tejido{}{}", self.tipos, if self.tipos == 1 { "" } else { "s" }, if self.cavidad { " con cavidad" } else { "" })
    }
}

/// Una palabra inventada, siempre la misma para el mismo genoma.
pub fn raiz(adn: &[u8]) -> String {
    let mut h: u64 = 1469598103934665603;
    for &b in adn { h = (h ^ b as u64).wrapping_mul(1099511628211); }
    let (cons, voc) = (["b", "c", "d", "f", "g", "l", "m", "n", "p", "r", "s", "t", "v", "z", "ch", "br", "tr", "pl"], ["a", "e", "i", "o", "u"]);
    let mut s = String::new();
    for _ in 0..(2 + h % 2) {
        s += cons[(h % 18) as usize]; h /= 18;
        s += voc[(h % 5) as usize]; h /= 5;
    }
    s += ["n", "r", "s", "x", "l", ""][(h % 6) as usize];
    s[..1].make_ascii_uppercase();
    s
}

/// Nombre de cada tejido del cuerpo: dónde está y qué hace sobre todo.
pub fn tejidos(c: &Cuerpo) -> Vec<String> {
    let mut v = Vec::new();
    // lo que hace el cuerpo en promedio, para decir en qué se distingue cada tejido
    let mut media = [0i64; N_FUN];
    for cel in &c.celulas { for p in 0..N_FUN { media[p] += cel[p].max(0) as i64; } }
    for p in 0..N_FUN { media[p] /= c.celulas.len().max(1) as i64; }
    for t in 0..c.tipos {
        let (mut n, mut base, mut fuera) = (0, 0, 0);
        let mut suma = [0i64; N_FUN];
        for (k, &(x, y)) in c.pos.iter().enumerate() {
            if c.tipo[k] as usize != t { continue; }
            n += 1;
            if y as usize == LADO - 1 { base += 1; }
            let libre = [(1i32, 0i32), (-1, 0), (0, -1)].iter().any(|(dx, dy)| { let (nx, ny) = (x as i32 + dx, y as i32 + dy); nx < 0 || ny < 0 || nx >= LADO as i32 || c.grilla[ny as usize * LADO + nx as usize] == 0 });
            if libre { fuera += 1; }
            for p in 0..N_FUN { suma[p] += c.celulas[k][p] as i64; }
        }
        if n == 0 { continue; }
        let donde = if fuera * 2 >= n { "exterior" } else if base * 2 >= n { "de la base" } else { "interior" };
        let mut orden: Vec<usize> = (0..N_FUN).collect();
        orden.sort_by_key(|&p| std::cmp::Reverse(suma[p]));
        if c.tipos == 1 {
            v.push(format!("tejido {donde} de {} y {}", NOMBRES_FUN[orden[0]], NOMBRES_FUN[orden[1]]));
        } else {
            // su rasgo propio: la función en que más supera al promedio del cuerpo
            let propio = (0..N_FUN).max_by_key(|&p| suma[p] / n as i64 - media[p]).unwrap_or(0);
            v.push(format!("tejido {donde} de {}, que se distingue por {}", NOMBRES_FUN[orden[0]], NOMBRES_FUN[propio]));
        }
    }
    v
}
