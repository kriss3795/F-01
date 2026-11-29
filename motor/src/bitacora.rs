//! Narrador automático (Cap. 17): detectores que solo leen el mundo y anotan sucesos.
//! Nunca alteran nada (L279).

use crate::mundo::Mundo;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Evento {
    pub dia: u64,
    pub tipo: String,
    pub titulo: String,
    pub texto: String,
    /// [latitud, longitud] en grados
    pub lugar: Option<[f64; 2]>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Bitacora {
    pub eventos: Vec<Evento>,
    hechos: BTreeSet<String>,
    max_lagos: usize,
    /// días seguidos con vida por celda (distingue vida establecida de semillas de paso)
    dias_vivo: Vec<u16>,
    pub tierra_establecida: usize,
}

impl Bitacora {
    fn anotar(&mut self, m: &Mundo, clave: &str, tipo: &str, titulo: &str, texto: &str, celda: Option<usize>) {
        if !self.hechos.insert(clave.to_string()) {
            return;
        }
        let lugar = celda.map(|i| {
            let y = m.mapa.fila(i);
            let x = i % m.mapa.ancho;
            [m.mapa.latitud_fila[y].to_degrees(), (x as f64 + 0.5) / m.mapa.ancho as f64 * 360.0 - 180.0]
        });
        self.eventos.push(Evento { dia: m.dia, tipo: tipo.into(), titulo: titulo.into(), texto: texto.into(), lugar });
        println!("  ★ Año {} día {}: {}", m.anio(), m.dia % m.acta.dias_por_anio, titulo);
    }

    pub fn revisar(&mut self, m: &Mundo) {
        let n = m.temp.len();
        // sucesos naturales del día (erupciones, meteoritos, terremotos...)
        for s in &m.sucesos {
            let lugar = s.celda.map(|i| {
                let y = m.mapa.fila(i);
                let x = i % m.mapa.ancho;
                [m.mapa.latitud_fila[y].to_degrees(), (x as f64 + 0.5) / m.mapa.ancho as f64 * 360.0 - 180.0]
            });
            self.eventos.push(Evento { dia: s.dia, tipo: s.tipo.clone(), titulo: s.titulo.clone(), texto: s.texto.clone(), lugar });
            println!("  ★ Año {} día {}: {}", m.anio(), m.dia % m.acta.dias_por_anio, s.titulo);
        }
        // para correr años sin llenarse: de los sucesos menores antiguos se conserva solo una parte
        if self.eventos.len() > 1500 {
            let corte = self.eventos.len() - 500;
            let mut k = 0;
            self.eventos.retain(|e| {
                k += 1;
                k > corte || !matches!(e.tipo.as_str(), "ciclon" | "terremoto" | "clima" | "volcan") || e.titulo.starts_with("Super") || e.titulo.starts_with("Gran e")
            });
        }
        if m.dia == 1 {
            self.anotar(m, "nace", "origen", &format!("Nace el planeta {}", m.acta.nombre),
                "Un océano tibio con microalgas y tapetes microbianos en las costas. La tierra firme está desnuda y la capa de ozono es débil.", None);
        }
        for (p, txt) in [(25, "un cuarto de"), (50, "la mitad de"), (75, "tres cuartos de"), (90, "casi toda")] {
            if m.ozono * 100.0 >= p as f64 {
                self.anotar(m, &format!("ozono{p}"), "atmosfera", &format!("La capa de ozono llega al {p}%"),
                    &format!("El ozono ya bloquea {txt} la radiación que bloquearía en su máximo. La tierra firme se vuelve menos hostil."), None);
            }
        }
        if m.dia % 5 != 0 {
            return;
        }
        if self.dias_vivo.len() != n {
            self.dias_vivo = vec![0; n];
        }
        let mut tierra = Vec::new();
        let mut lagos = Vec::new();
        for i in 0..n {
            if m.mapa.es_oceano[i] {
                continue;
            }
            let b: i64 = m.linajes[i].iter().map(|l| l.bio).sum();
            self.dias_vivo[i] = if b > 20 { self.dias_vivo[i].saturating_add(5) } else { 0 };
            let establecida = self.dias_vivo[i] >= 50;
            if m.agua[i] > 3_000 {
                lagos.push(i);
                if establecida {
                    self.anotar(m, "lago_vida", "vida", "Primera vida en agua dulce",
                        "Un linaje de algas se establece en un lago tierra adentro, lejos de la sal del mar.", Some(i));
                }
            } else if establecida {
                tierra.push(i);
            }
        }
        self.tierra_establecida = tierra.len();
        if let Some(&i) = tierra.first() {
            self.anotar(m, "tierra1", "hito", "La vida sale del mar",
                "Por primera vez, un tapete de algas se establece en tierra firme y sobrevive más de 50 días. Antes, las semillas que el mar dejaba en la orilla morían por la radiación ultravioleta.", Some(i));
        }
        for k in [10usize, 100, 1000, 5000, 15000] {
            if tierra.len() >= k {
                self.anotar(m, &format!("tierra{k}x"), "vida", &format!("{k} territorios de tierra firme con vida"),
                    "Las algas terrestres siguen avanzando desde las costas hacia el interior.", tierra.last().copied());
            }
        }
        if self.max_lagos == 0 && !lagos.is_empty() {
            self.anotar(m, "lago1", "geografia", "Se forma el primer lago",
                "La lluvia se acumula en una cuenca cerrada y nace un lago de agua dulce.", lagos.first().copied());
        }
        self.max_lagos = self.max_lagos.max(lagos.len());

        for (i, ls) in m.linajes.iter().enumerate() {
            for l in ls {
                if l.bio < 30 {
                    continue;
                }
                let g = &l.g;
                if g.desecacion >= 0.45 {
                    self.anotar(m, "deseca", "evolucion", "Evoluciona un alga resistente a la sequía",
                        &format!("Un linaje tolera la desecación casi el doble que los tapetes originales (índice {:.2}). Es la llave para colonizar tierra adentro.", g.desecacion), Some(i));
                }
                if g.desecacion >= 0.8 {
                    self.anotar(m, "deseca2", "evolucion", "Aparece un alga de tierra seca",
                        &format!("Un linaje ya casi no depende del agua (índice de desecación {:.2}).", g.desecacion), Some(i));
                }
                if g.marino <= 0.35 {
                    self.anotar(m, "dulce", "evolucion", "Evoluciona tolerancia al agua dulce",
                        &format!("Un linaje pierde la dependencia de la sal (índice marino {:.2}).", g.marino), Some(i));
                }
                if g.t_opt <= 10.0 {
                    self.anotar(m, "frio", "evolucion", "Evoluciona un alga de aguas frías",
                        &format!("Un linaje crece mejor a {:.1} °C, 10 grados menos que el ancestro.", g.t_opt), Some(i));
                }
                if g.t_opt >= 30.0 {
                    self.anotar(m, "calor", "evolucion", "Evoluciona un alga de aguas cálidas",
                        &format!("Un linaje crece mejor a {:.1} °C.", g.t_opt), Some(i));
                }
                if g.uv >= 0.4 {
                    self.anotar(m, "uv", "evolucion", "Evoluciona protección contra el sol",
                        &format!("Un linaje desarrolla pigmentos que resisten la radiación ultravioleta (índice {:.2}).", g.uv), Some(i));
                }
                if g.fija_n >= 0.6 {
                    self.anotar(m, "nitro", "evolucion", "Evoluciona un gran fijador de nitrógeno",
                        "Un linaje toma nitrógeno directamente del aire y fertiliza su entorno.", Some(i));
                }
                if g.mutacion >= 0.05 {
                    self.anotar(m, "mutador", "evolucion", "Aparece un linaje mutador",
                        &format!("Un linaje muta {:.0} veces más rápido que el ancestro: más variación, pero más errores.", g.mutacion / 0.01), Some(i));
                }
            }
        }
        if m.dia > 100 && !m.linajes.iter().flatten().any(|l| l.id == 0) {
            self.anotar(m, "fin_ancestro", "extincion", "Se extingue el linaje ancestral",
                "Ya no queda ninguna microalga idéntica a las del Día 1: todas las vivas son descendientes modificadas.", None);
        }
        let anio_marca = if m.anio() < 100 { 10 } else if m.anio() < 1000 { 100 } else { 1000 };
        if m.dia % (anio_marca * m.acta.dias_por_anio) == 0 {
            let mut v: Vec<u64> = m.linajes.iter().flatten().map(|l| l.id).collect();
            v.sort_unstable();
            v.dedup();
            self.anotar(m, &format!("resumen{}", m.anio()), "resumen", &format!("Resumen del año {}", m.anio()),
                &format!("{} linajes vivos, {} territorios de tierra con vida, ozono {:.0}%, CO2 {:.0} ppm, O2 {:.2}%.",
                    v.len(), tierra.len(), m.ozono * 100.0, m.co2_ppm(), m.o2_frac() * 100.0), None);
        }
    }
}
