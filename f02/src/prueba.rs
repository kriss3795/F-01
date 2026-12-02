//! SOLO PARA PRUEBAS DE SENSIBILIDAD: multiplicadores (en milésimas) de constantes que no son leyes.
//! Valen 1000 (sin efecto) salvo que se pida otra cosa con F02_K_<NOMBRE>. No se guardan con el mundo:
//! sirven para ver si el mundo depende de un número puesto a ojo, nunca para el mundo de verdad.
use std::sync::atomic::{AtomicI64, Ordering};

pub const NOMBRES: [&str; 8] = ["LUZCAPTA", "TOPE", "CRECER", "CLIMA", "MALESTAR", "RECONOCE", "SENTIDOS", "MUTACION"];
static K: [AtomicI64; 8] = [AtomicI64::new(1000), AtomicI64::new(1000), AtomicI64::new(1000), AtomicI64::new(1000), AtomicI64::new(1000), AtomicI64::new(1000), AtomicI64::new(1000), AtomicI64::new(1000)];

pub fn leer_entorno() {
    for (i, n) in NOMBRES.iter().enumerate() {
        if let Some(v) = std::env::var(format!("F02_K_{n}")).ok().and_then(|t| t.parse::<i64>().ok()) { K[i].store(v, Ordering::Relaxed); eprintln!("PRUEBA DE SENSIBILIDAD: {n} = {v} por mil"); }
    }
}
/// v escalado por el multiplicador i
#[inline] pub fn k(i: usize, v: i64) -> i64 { let m = K[i].load(Ordering::Relaxed); if m == 1000 { v } else { v * m / 1000 } }
pub const LUZCAPTA: usize = 0; pub const TOPE: usize = 1; pub const CRECER: usize = 2; pub const CLIMA: usize = 3;
pub const MALESTAR: usize = 4; pub const RECONOCE: usize = 5; pub const SENTIDOS: usize = 6; pub const MUTACION: usize = 7;
