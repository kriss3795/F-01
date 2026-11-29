//! Grabación para el visor tipo juego: un día completo de TODOS los animales del planeta,
//! más el terreno. El visor la reproduce para navegar el mundo y ver a los animales
//! moverse, comer, pelear y reproducirse. Grabar no altera el mundo (L16).

use crate::animales::{ALTO_CELDA, ANCHO_CELDA};
use crate::bitacora::Bitacora;
use crate::mundo::Mundo;
use base64::Engine;
use std::collections::HashMap;
use std::io::Write;

#[derive(Clone, Default)]
pub struct Grabacion {
    /// cada cuántos ticks se toma una muestra
    pub cada: u64,
    /// si hay demasiados animales, se graba uno de cada `uno_de` para no saturar el servidor ni el teléfono
    pub uno_de: u64,
    indices: HashMap<u64, u16>,
    tabla: Vec<String>,
    frames: Vec<u8>,
    n_frames: u32,
}

fn gz_b64(datos: &[u8]) -> std::io::Result<String> {
    let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::new(6));
    gz.write_all(datos)?;
    Ok(base64::engine::general_purpose::STANDARD.encode(gz.finish()?))
}

impl Mundo {
    pub fn preparar_grabacion(&mut self) {
        // presupuesto de unos 0,9 MB sin comprimir: con más animales, menos muestras por día
        let total = self.animales.len().max(1) as u64;
        let uno_de = total.div_ceil(6_000);
        let n = total / uno_de + 1;
        let muestras = (900_000 / (n * 8)).clamp(20, 150);
        let cada = (self.acta.ticks_por_dia / muestras).max(1);
        self.grabacion = Some(Grabacion { cada, uno_de, ..Grabacion::default() });
    }

    /// Se llama dentro del día, cada `cada` ticks.
    pub(crate) fn registrar_escenas(&mut self) {
        let Some(mut g) = self.grabacion.take() else { return };
        let pos = g.frames.len();
        g.frames.extend_from_slice(&[0, 0]);
        let mut n: u16 = 0;
        for a in &self.animales {
            if a.id % g.uno_de != 0 {
                continue;
            }
            let idx = match g.indices.get(&a.id) {
                Some(&i) => i,
                None => {
                    if g.tabla.len() >= 65_000 {
                        continue;
                    }
                    let i = g.tabla.len() as u16;
                    g.indices.insert(a.id, i);
                    g.tabla.push(format!(
                        "[{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},[{}],[{}],{},{}]",
                        a.id, a.g.color[0], a.g.color[1], a.g.color[2], a.generacion, a.nacido,
                        a.g.total_neuronas(), a.g.conexiones.iter().filter(|c| c.activa).count(),
                        (a.g.sexual * 100.0) as u32, (a.g.dig_carne * 100.0) as u32, (a.g.tamano * 100.0) as u32,
                        (a.largo() * 100.0) as u32, (a.reserva as f32 / a.cuerpo.max(1) as f32 * 100.0) as u32,
                        (a.g.coraza * 100.0) as u32, (a.g.arma * 100.0) as u32, (a.g.terrestre * 100.0) as u32,
                        (a.g.musculo * 100.0) as u32, (a.g.olfato * 100.0) as u32, (a.g.aprendizaje * 1000.0) as u32,
                        a.g.partes.iter().map(|p| format!("[{},{},{}]", p.tipo, (p.tam * 100.0) as u32, (p.pos * 100.0) as u32)).collect::<Vec<_>>().join(","),
                        a.g.rasgo.iter().map(|v| ((v * 100.0) as u32).to_string()).collect::<Vec<_>>().join(","),
                        if a.infeccion > 0 { 1 } else { 0 }, a.sexo
                    ));
                    i
                }
            };
            g.frames.extend_from_slice(&idx.to_le_bytes());
            g.frames.extend_from_slice(&((a.x * 16.0) as u16).to_le_bytes());
            g.frames.extend_from_slice(&((a.y * 16.0) as u16).to_le_bytes());
            g.frames.push((a.dir.rem_euclid(6.2832) / 6.2832 * 256.0) as u8);
            // bit 32 = es un huevo
            g.frames.push((a.accion & !32) | if a.huevo > 0 { 32 } else { 0 });
            n += 1;
            if n == u16::MAX {
                break;
            }
        }
        g.frames[pos..pos + 2].copy_from_slice(&n.to_le_bytes());
        g.n_frames += 1;
        for a in self.animales.iter_mut() {
            a.accion = 0;
        }
        self.grabacion = Some(g);
    }

    /// Escribe el archivo que lee el visor tipo juego.
    pub fn exportar_escenas(&mut self, bit: &Bitacora, ruta: &str) -> std::io::Result<usize> {
        let Some(g) = self.grabacion.take() else { return Ok(0) };
        let n = self.temp.len();
        // terreno del planeta completo: relieve, vida vegetal y tipo de celda
        let mut terreno = Vec::with_capacity(n * 3);
        for i in 0..n {
            let alt = self.mapa.altitud[i];
            terreno.push(if self.mapa.es_oceano[i] {
                (127.0 + alt / 5000.0 * 127.0).clamp(0.0, 127.0) as u8
            } else {
                (128.0 + alt / 5000.0 * 127.0).clamp(128.0, 255.0) as u8
            });
        }
        for i in 0..n {
            let bio: i64 = self.linajes[i].iter().map(|l| l.bio).sum();
            terreno.push((40.0 * (1.0 + bio as f64 / 10.0).ln()).clamp(0.0, 255.0) as u8);
        }
        for i in 0..n {
            let tipo = if self.mapa.es_oceano[i] { 0 } else if self.agua[i] > 3_000 { 2 } else { 1 };
            terreno.push(tipo | if self.hielo[i] || self.nieve[i] > 50 { 4 } else { 0 });
        }
        let desde = bit.eventos.len().saturating_sub(40);
        let json = format!(
            "{{\"nombre\":{},\"dia\":{},\"dpa\":{},\"tpd\":{},\"cada\":{},\"uno_de\":{},\"ancho\":{},\"alto\":{},\"celda\":[{},{}],\"animales\":{},\"generacion\":{},\"prehistoria\":{},\"hay_animales\":{},\"generado\":{},\"bitacora\":{},\"terreno\":\"{}\",\"tabla\":[{}],\"n_frames\":{},\"frames\":\"{}\"}}",
            serde_json::to_string(&self.acta.nombre).unwrap(),
            self.dia,
            self.acta.dias_por_anio,
            self.acta.ticks_por_dia,
            g.cada,
            g.uno_de,
            self.mapa.ancho,
            self.mapa.alto,
            ANCHO_CELDA,
            ALTO_CELDA,
            self.animales.len(),
            self.max_generacion,
            self.acta.anios_prehistoria,
            self.dia_uno.is_some(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0),
            serde_json::to_string(&bit.eventos[desde..]).unwrap(),
            gz_b64(&terreno)?,
            g.tabla.join(","),
            g.n_frames,
            gz_b64(&g.frames)?
        );
        let tmp = format!("{ruta}.tmp");
        std::fs::write(&tmp, json.as_bytes())?;
        std::fs::rename(&tmp, ruta)?;
        Ok(json.len())
    }
}
