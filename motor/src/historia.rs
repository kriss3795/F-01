//! Historia visual del planeta para el visor: cuadros del mapa a media resolución.
//! Para correr meses sin llenar la memoria, la historia se adelgaza sola:
//! lo reciente queda detallado y lo antiguo cada vez más espaciado (L432-L436).

use crate::bitacora::Bitacora;
use crate::mundo::Mundo;
use base64::Engine;
use serde::{Deserialize, Serialize};
use std::io::Write;

#[derive(Clone, Serialize, Deserialize)]
pub struct Cuadro {
    /// [día, T media, ozono, CO2 ppm, tierra con vida, biomasa, linajes vivos]
    pub stats: [f64; 8],
    pub temp: Vec<u8>,
    pub vida: Vec<u8>,
    /// densidad de animales
    pub animales: Vec<u8>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Historia {
    pub w: usize,
    pub h: usize,
    pub relieve: Vec<u8>,
    pub cuadros: Vec<Cuadro>,
    pub maximo: usize,
}

const BLOQUE: [(usize, usize); 4] = [(0, 0), (1, 0), (0, 1), (1, 1)];

impl Historia {
    pub fn nueva(m: &Mundo, maximo: usize) -> Historia {
        let (w, h) = (m.mapa.ancho / 2, m.mapa.alto / 2);
        let mut relieve = Vec::with_capacity(w * h);
        for y in 0..h {
            for x in 0..w {
                let mut alt = 0.0f32;
                let mut oc = 0;
                for (dx, dy) in BLOQUE {
                    let i = m.mapa.indice(2 * x + dx, 2 * y + dy);
                    alt += m.mapa.altitud[i];
                    if m.mapa.es_oceano[i] {
                        oc += 1;
                    }
                }
                alt /= 4.0;
                relieve.push(if oc >= 2 {
                    (127.0 + alt / 5000.0 * 127.0).clamp(0.0, 127.0) as u8
                } else {
                    (128.0 + alt / 5000.0 * 127.0).clamp(128.0, 255.0) as u8
                });
            }
        }
        Historia { w, h, relieve, cuadros: Vec::new(), maximo }
    }

    pub fn capturar(&mut self, m: &Mundo, tierra: usize) {
        let (w, h) = (self.w, self.h);
        let mut temp = Vec::with_capacity(w * h);
        let mut vida = Vec::with_capacity(w * h);
        for y in 0..h {
            for x in 0..w {
                let (mut t, mut b, mut hielo) = (0.0, 0i64, 0);
                for (dx, dy) in BLOQUE {
                    let i = m.mapa.indice(2 * x + dx, 2 * y + dy);
                    t += m.temp_local(i);
                    b += m.linajes[i].iter().map(|l| l.bio).sum::<i64>();
                    if m.hielo[i] || m.nieve[i] > 50 {
                        hielo += 1;
                    }
                }
                let tb = (((t / 4.0) + 40.0) * 1.5).clamp(0.0, 127.0) as u8;
                temp.push(tb | if hielo >= 2 { 128 } else { 0 });
                vida.push((40.0 * (1.0 + b as f64 / 40.0).ln()).clamp(0.0, 255.0) as u8);
            }
        }
        let n = m.temp.len();
        let (mut tg, mut wt) = (0.0, 0.0);
        for i in 0..n {
            let c = m.mapa.latitud_fila[m.mapa.fila(i)].cos();
            tg += m.temp_local(i) * c;
            wt += c;
        }
        let bio: i64 = m.linajes.iter().flatten().map(|l| l.bio).sum();
        let mut ids: Vec<u64> = m.linajes.iter().flatten().map(|l| l.id).collect();
        ids.sort_unstable();
        ids.dedup();
        let mut cuenta = vec![0u32; w * h];
        for a in &m.animales {
            let c = m.celda_de(a.x, a.y);
            let (cx, cy) = ((c % m.mapa.ancho) / 2, (c / m.mapa.ancho) / 2);
            cuenta[cy.min(h - 1) * w + cx.min(w - 1)] += 1;
        }
        let animales: Vec<u8> = cuenta.iter().map(|&n| (60.0 * (1.0 + n as f64).ln()).min(255.0) as u8).collect();
        self.cuadros.push(Cuadro {
            stats: [m.dia as f64, tg / wt, m.ozono, m.co2_ppm(), tierra as f64, bio as f64, ids.len() as f64, m.animales.len() as f64],
            temp,
            vida,
            animales,
        });
        if self.cuadros.len() > self.maximo {
            self.adelgazar();
        }
    }

    /// Elimina uno de cada dos cuadros en la mitad más antigua.
    fn adelgazar(&mut self) {
        let mitad = self.cuadros.len() / 2;
        let viejos: Vec<Cuadro> = self.cuadros.drain(..mitad).enumerate().filter(|(k, _)| k % 2 == 0).map(|(_, c)| c).collect();
        let mut nuevos = viejos;
        nuevos.append(&mut self.cuadros);
        self.cuadros = nuevos;
    }

    /// Escribe el archivo que lee el visor (de forma atómica: primero a un temporal).
    pub fn exportar(&self, m: &Mundo, bit: &Bitacora, ruta: &str) -> std::io::Result<usize> {
        let b64 = base64::engine::general_purpose::STANDARD;
        let mut crudo = Vec::with_capacity(self.cuadros.len() * self.w * self.h * 2);
        for c in &self.cuadros {
            crudo.extend_from_slice(&c.temp);
            crudo.extend_from_slice(&c.vida);
            crudo.extend_from_slice(&c.animales);
        }
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::new(6));
        gz.write_all(&crudo)?;
        let comprimido = gz.finish()?;
        let stats: Vec<String> = self
            .cuadros
            .iter()
            .map(|c| {
                let s = c.stats;
                format!("[{},{:.2},{:.3},{:.0},{},{},{},{}]", s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7])
            })
            .collect();
        let json = format!(
            "{{\"capas\":3,\"nombre\":{},\"semilla\":{},\"w\":{},\"h\":{},\"dias_por_anio\":{},\"generado\":{},\"dia_actual\":{},\"relieve\":\"{}\",\"cuadros\":\"{}\",\"stats\":[{}],\"bitacora\":{}}}",
            serde_json::to_string(&m.acta.nombre).unwrap(),
            m.acta.semilla,
            self.w,
            self.h,
            m.acta.dias_por_anio,
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0),
            m.dia,
            b64.encode(&self.relieve),
            b64.encode(&comprimido),
            stats.join(","),
            serde_json::to_string(&bit.eventos).unwrap()
        );
        let tmp = format!("{ruta}.tmp");
        std::fs::write(&tmp, json.as_bytes())?;
        std::fs::rename(&tmp, ruta)?;
        Ok(json.len())
    }
}
