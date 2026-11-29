//! Geografía de F-01: mapa hexagonal que da la vuelta este-oeste (L17-L18),
//! relieve, océano y rocas latentes por celda (L74-L75, L428).

use crate::acta::Acta;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

pub const SIN_VECINO: u32 = u32::MAX;

/// Tipos de roca. Las piedras sueltas se guardan como cantidades latentes (L428).
pub const ROCAS: [&str; 6] = ["pedernal", "granito", "caliza", "arcilla", "pirita", "hierro"];

#[derive(Clone, Serialize, Deserialize)]
pub struct Mapa {
    pub ancho: usize,
    pub alto: usize,
    /// metros; negativo = profundidad del mar
    pub altitud: Vec<f32>,
    pub es_oceano: Vec<bool>,
    /// celda de océano que toca tierra
    pub es_costa: Vec<bool>,
    /// 6 vecinos hexagonales (SIN_VECINO en los polos)
    pub vecinos: Vec<[u32; 6]>,
    /// latitud de cada fila, en radianes (+ norte)
    pub latitud_fila: Vec<f64>,
    /// vecino más bajo (para escurrimiento del agua), o SIN_VECINO si es un hoyo
    pub cuesta_abajo: Vec<u32>,
    pub rocas: Vec<[u32; 6]>,
}

impl Mapa {
    /// Tras un cambio del relieve o del nivel del mar: vuelve a calcular costas y pendientes.
    pub fn recalcular(&mut self) {
        let n = self.altitud.len();
        for i in 0..n {
            self.es_costa[i] = self.es_oceano[i] && self.vecinos[i].iter().any(|&v| v != SIN_VECINO && !self.es_oceano[v as usize]);
            let mut alt = self.altitud[i];
            let mut mejor = SIN_VECINO;
            for &v in &self.vecinos[i] {
                if v != SIN_VECINO && self.altitud[v as usize] < alt {
                    alt = self.altitud[v as usize];
                    mejor = v;
                }
            }
            self.cuesta_abajo[i] = mejor;
        }
    }

    pub fn indice(&self, x: usize, y: usize) -> usize {
        y * self.ancho + x
    }
    pub fn fila(&self, i: usize) -> usize {
        i / self.ancho
    }

    pub fn generar(acta: &Acta) -> Mapa {
        let (w, h) = (acta.ancho, acta.alto);
        let mut rng = ChaCha8Rng::seed_from_u64(acta.semilla ^ 0x7E44A1);

        // Ruido de valor periódico en x (el planeta da la vuelta).
        let octavas: [(usize, f64); 6] = [(3, 1.0), (6, 0.55), (12, 0.30), (24, 0.16), (48, 0.08), (96, 0.04)];
        let mut redes: Vec<(usize, usize, Vec<f64>)> = Vec::new();
        for &(f, _) in &octavas {
            let fy = (f as f64 * (h as f64 * 0.866) / w as f64).ceil() as usize + 2;
            let v: Vec<f64> = (0..f * fy).map(|_| rng.r#gen::<f64>()).collect();
            redes.push((f, fy, v));
        }
        let ruido = |px: f64, py: f64, redes: &Vec<(usize, usize, Vec<f64>)>| -> f64 {
            let mut s = 0.0;
            for (k, (f, fy, v)) in redes.iter().enumerate() {
                let u = px / w as f64 * *f as f64;
                let t = py / w as f64 * *f as f64;
                let (x0, y0) = (u.floor(), t.floor());
                let (dx, dy) = (u - x0, t - y0);
                let suav = |a: f64| a * a * (3.0 - 2.0 * a);
                let (sx, sy) = (suav(dx), suav(dy));
                let xi = |a: i64| (a.rem_euclid(*f as i64)) as usize;
                let yi = |a: i64| (a.clamp(0, *fy as i64 - 1)) as usize;
                let g = |a: i64, b: i64| v[yi(b) * f + xi(a)];
                let (x0, y0) = (x0 as i64, y0 as i64);
                let a = g(x0, y0) * (1.0 - sx) + g(x0 + 1, y0) * sx;
                let b = g(x0, y0 + 1) * (1.0 - sx) + g(x0 + 1, y0 + 1) * sx;
                s += (a * (1.0 - sy) + b * sy) * octavas[k].1;
            }
            s
        };

        let mut bruto = vec![0.0f64; w * h];
        for y in 0..h {
            for x in 0..w {
                let px = x as f64 + if y % 2 == 1 { 0.5 } else { 0.0 };
                let py = y as f64 * 0.866;
                bruto[y * w + x] = ruido(px, py, &redes);
            }
        }

        // Nivel del mar: el percentil que deja exactamente la fracción de océano pedida.
        let mut orden = bruto.clone();
        orden.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let umbral = orden[((w * h) as f64 * acta.fraccion_oceano) as usize];
        let (min, max) = (orden[0], orden[w * h - 1]);

        let mut altitud = vec![0.0f32; w * h];
        let mut es_oceano = vec![false; w * h];
        for i in 0..w * h {
            let v = bruto[i];
            if v < umbral {
                es_oceano[i] = true;
                altitud[i] = (-5000.0 * ((umbral - v) / (umbral - min)).powf(0.7)) as f32 - 20.0;
            } else {
                altitud[i] = (5000.0 * ((v - umbral) / (max - umbral)).powf(1.6)) as f32 + 1.0;
            }
        }

        // Vecinos hexagonales (filas desplazadas, impares corridas a la derecha).
        let mut vecinos = vec![[SIN_VECINO; 6]; w * h];
        for y in 0..h {
            for x in 0..w {
                let impar = y % 2 == 1;
                let offs: [(i64, i64); 6] = if impar {
                    [(0, -1), (1, -1), (-1, 0), (1, 0), (0, 1), (1, 1)]
                } else {
                    [(-1, -1), (0, -1), (-1, 0), (1, 0), (-1, 1), (0, 1)]
                };
                for (k, (dx, dy)) in offs.iter().enumerate() {
                    let ny = y as i64 + dy;
                    if ny < 0 || ny >= h as i64 {
                        continue;
                    }
                    let nx = (x as i64 + dx).rem_euclid(w as i64);
                    vecinos[y * w + x][k] = (ny as usize * w + nx as usize) as u32;
                }
            }
        }

        let es_costa: Vec<bool> = (0..w * h)
            .map(|i| es_oceano[i] && vecinos[i].iter().any(|&n| n != SIN_VECINO && !es_oceano[n as usize]))
            .collect();

        let cuesta_abajo: Vec<u32> = (0..w * h)
            .map(|i| {
                let mut mejor = SIN_VECINO;
                let mut alt = altitud[i];
                for &n in &vecinos[i] {
                    if n != SIN_VECINO && altitud[n as usize] < alt {
                        alt = altitud[n as usize];
                        mejor = n;
                    }
                }
                mejor
            })
            .collect();

        let latitud_fila: Vec<f64> = (0..h)
            // filas de igual área (proyección cilíndrica de Lambert): cada celda representa la misma
            // superficie real, así los polos no quedan agrandados y la proporción de tierra, agua y hielo es fiel
            .map(|y| (1.0 - 2.0 * (y as f64 + 0.5) / h as f64).asin())
            .collect();

        // Rocas latentes: geología simple según relieve y un segundo ruido.
        let mut rocas = vec![[0u32; 6]; w * h];
        for i in 0..w * h {
            let a = altitud[i];
            if a < -200.0 {
                continue; // fondo marino profundo: sin piedras accesibles
            }
            let mut r = [0u32; 6];
            let base = rng.gen_range(20..80);
            if a > 1500.0 {
                r[1] = base * 3; // granito en montañas
                r[5] = rng.gen_range(0..15);
            } else if a > 0.0 && a < 400.0 {
                r[2] = base * 2; // caliza en tierras bajas
                r[3] = rng.gen_range(10..60); // arcilla
                if rng.gen_bool(0.25) {
                    r[0] = rng.gen_range(5..40); // pedernal en la caliza
                }
            } else {
                r[1] = base;
                r[2] = base / 2;
            }
            if rng.gen_bool(0.04) {
                r[4] = rng.gen_range(1..10); // pirita, escasa
            }
            rocas[i] = r;
        }

        Mapa { ancho: w, alto: h, altitud, es_oceano, es_costa, vecinos, latitud_fila, cuesta_abajo, rocas }
    }

    pub fn resumen(&self) -> String {
        let n = self.altitud.len();
        let tierra = self.es_oceano.iter().filter(|&&o| !o).count();
        let costa = self.es_costa.iter().filter(|&&c| c).count();
        let monta = self.altitud.iter().filter(|&&a| a > 2000.0).count();
        let mut tot = [0u64; 6];
        for r in &self.rocas {
            for k in 0..6 {
                tot[k] += r[k] as u64;
            }
        }
        let rocas: Vec<String> = ROCAS.iter().zip(tot.iter()).map(|(n, t)| format!("{n} {t}")).collect();
        format!(
            "celdas {n} | tierra {:.1}% | costa {costa} | montañas >2000 m {monta}\nrocas latentes: {}",
            100.0 * tierra as f64 / n as f64,
            rocas.join(", ")
        )
    }
}
