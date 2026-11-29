//! El mundo F-01: clima, química y productores (fase 1, sin animales).
//! Toda la masa (P, N, C, agua) se maneja con enteros para que el auditor
//! pueda verificar conservación exacta (L33-L36, L329, L375).

use crate::acta::Acta;
use crate::animales::{Animal, Contadores};
use crate::mapa::{Mapa, SIN_VECINO};
use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Proporción de Redfield: por cada unidad de P en biomasa hay 106 de C y 16 de N.
pub const C_POR_P: i64 = 106;
pub const N_POR_P: i64 = 16;
const CAP_SUELO: i64 = 1_000;
const UMBRAL_LAGO: i64 = 3_000;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GenProductor {
    pub t_opt: f32,
    pub t_ancho: f32,
    /// 1 = marino, 0 = agua dulce
    pub marino: f32,
    /// tolerancia a la desecación (necesaria en tierra firme)
    pub desecacion: f32,
    /// resistencia a la radiación ultravioleta
    pub uv: f32,
    pub crecimiento: f32,
    /// capacidad de fijar nitrógeno del aire (L390)
    pub fija_n: f32,
    /// tasa de mutación heredable (L136)
    pub mutacion: f32,
    /// tejido leñoso: en tierra permite crecer alto y ganar la luz, a cambio de crecer más lento
    #[serde(default)]
    pub lenoso: f32,
    /// 0 = vive de la luz (alga o planta); 1 = vive de materia muerta (hongo o descomponedor)
    #[serde(default)]
    pub saprofito: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Linaje {
    pub id: u64,
    /// biomasa en unidades de fósforo
    pub bio: i64,
    pub g: GenProductor,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Suceso {
    pub dia: u64,
    pub tipo: String,
    pub titulo: String,
    pub texto: String,
    pub celda: Option<usize>,
}

#[derive(Clone, Copy, Serialize, Deserialize, Default, Debug, PartialEq)]
pub struct Totales {
    pub p: i64,
    pub n: i64,
    pub c: i64,
    /// O2 menos carbono reducido: la fotosíntesis suma a ambos, la respiración resta a ambos
    pub o: i64,
    pub agua: i64,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Mundo {
    pub acta: Acta,
    pub mapa: Mapa,
    pub dia: u64,
    pub tick: u64,
    pub rng: ChaCha8Rng,

    // Clima
    pub temp: Vec<f32>,
    pub hielo: Vec<bool>,
    pub vapor: Vec<i64>,
    pub agua: Vec<i64>,
    pub nieve: Vec<i64>,
    pub lluvia_anual: Vec<i64>,

    // Química
    pub p_disp: Vec<i64>,
    pub n_disp: Vec<i64>,
    pub p_prof: Vec<i64>,
    pub n_prof: Vec<i64>,
    pub p_roca: Vec<i64>,
    pub org: Vec<i64>,

    // Vida
    pub linajes: Vec<Vec<Linaje>>,
    pub proximo_id: u64,
    /// genealogía podada (L432): solo ancestros de linajes vivos
    pub padres: BTreeMap<u64, u64>,
    pub linajes_extintos_sin_descendencia: u64,

    // Depósitos globales
    pub co2: i64,
    pub o2: i64,
    pub n2: i64,
    pub oceano_agua: i64,
    pub interior_p: i64,
    pub c_enterrado: i64,
    pub c_carbonato: i64,
    pub ozono: f64,
    pub indice_meteorizacion_ref: f64,

    pub totales_iniciales: Totales,

    // Fase 2: animales
    pub animales: Vec<Animal>,
    pub proximo_animal: u64,
    pub innovacion: u32,
    pub contadores: Contadores,
    pub max_generacion: u32,
    pub ultima_caza: Option<(u64, usize, f32)>,
    pub ultimo_objeto: Option<usize>,
    /// cepas de patógenos que han existido (Cap. 13)
    pub cepas: Vec<crate::animales::Cepa>,
    pub cepas_extintas: u64,
    /// veces que el auditor encontró materia que no cuadra (debe ser siempre 0)
    pub alertas_auditor: u64,
    /// nivel del mar en metros respecto del inicial: baja cuando crece el hielo y sube cuando se derrite
    #[serde(default)]
    pub nivel_mar: f32,
    #[serde(default)]
    pub hielo_ref: Option<f32>,
    #[serde(default)]
    pub tierra_ref: Option<f32>,
    /// cambios de costa aún no contados en la bitácora: (emergidos, inundados)
    #[serde(default)]
    pub costa_pendiente: (u64, u64),
    #[serde(default)]
    pub incendios: u64,
    #[serde(default)]
    pub celdas_emergidas: u64,
    #[serde(default)]
    pub celdas_inundadas: u64,
    /// actos divinos ya aplicados (para no repetirlos)
    pub actos_aplicados: BTreeSet<u64>,
    /// día en que aparecieron los platelmintos (Día 1 de la vida animal)
    pub dia_uno: Option<u64>,

    // Eventos naturales
    /// polvo y ceniza en la atmósfera: fracción de luz solar bloqueada
    pub aerosol: f64,
    pub nino: f64,
    pub nino_dias: u32,
    /// sucesos naturales del día en curso (los lee la bitácora)
    pub sucesos: Vec<Suceso>,
    /// grabación en curso para el visor (no forma parte del estado)
    #[serde(skip)]
    pub grabacion: Option<crate::escenas::Grabacion>,
}

fn sat(t: f64) -> f64 {
    (0.0622 * (t - 15.0)).exp()
}

/// Redondeo estocástico determinista: conserva cantidades fraccionarias en promedio.
pub fn redondear_pub(x: f64, rng: &mut ChaCha8Rng) -> i64 {
    redondear(x, rng)
}

fn redondear(x: f64, rng: &mut ChaCha8Rng) -> i64 {
    if x <= 0.0 {
        return 0;
    }
    let f = x.floor();
    f as i64 + if rng.r#gen::<f64>() < x - f { 1 } else { 0 }
}

impl Mundo {
    pub fn crear(acta: Acta) -> Mundo {
        let mapa = Mapa::generar(&acta);
        let n = acta.celdas();
        let mut rng = ChaCha8Rng::seed_from_u64(acta.semilla);
        let aire = acta.aire_total as f64;

        let mut m = Mundo {
            dia: 0,
            tick: 0,
            temp: vec![0.0; n],
            hielo: vec![false; n],
            vapor: vec![200; n],
            agua: vec![0; n],
            nieve: vec![0; n],
            lluvia_anual: vec![0; n],
            p_disp: vec![0; n],
            n_disp: vec![0; n],
            p_prof: vec![0; n],
            n_prof: vec![0; n],
            p_roca: vec![0; n],
            org: vec![0; n],
            linajes: vec![Vec::new(); n],
            proximo_id: 0,
            padres: BTreeMap::new(),
            linajes_extintos_sin_descendencia: 0,
            co2: (acta.co2_inicial_ppm * 1e-6 * aire) as i64,
            o2: (acta.o2_inicial * aire) as i64,
            n2: (0.78 * aire) as i64,
            oceano_agua: 1_000_000_000_000,
            interior_p: 0,
            c_enterrado: 0,
            c_carbonato: 100_000_000_000_000,
            ozono: acta.ozono_inicial,
            indice_meteorizacion_ref: 0.0,
            totales_iniciales: Totales::default(),
            animales: Vec::new(),
            proximo_animal: 0,
            innovacion: 0,
            contadores: Contadores::default(),
            max_generacion: 0,
            ultima_caza: None,
            ultimo_objeto: None,
            cepas: Vec::new(),
            cepas_extintas: 0,
            alertas_auditor: 0,
            nivel_mar: 0.0,
            hielo_ref: None,
            tierra_ref: None,
            costa_pendiente: (0, 0),
            incendios: 0,
            celdas_emergidas: 0,
            celdas_inundadas: 0,
            actos_aplicados: BTreeSet::new(),
            dia_uno: None,
            aerosol: 0.0,
            nino: 0.0,
            nino_dias: 0,
            sucesos: Vec::new(),
            grabacion: None,
            rng: ChaCha8Rng::seed_from_u64(0),
            mapa,
            acta,
        };

        for i in 0..n {
            let lat = m.mapa.latitud_fila[m.mapa.fila(i)];
            m.temp[i] = (28.0 - 45.0 * lat.sin().powi(2)) as f32;
            if m.mapa.es_oceano[i] {
                m.p_prof[i] = m.acta.p_profundo_por_celda;
                m.n_prof[i] = m.acta.p_profundo_por_celda * N_POR_P;
                m.p_disp[i] = m.acta.p_superficie_por_celda;
                m.n_disp[i] = m.acta.p_superficie_por_celda * N_POR_P;
            } else {
                m.p_roca[i] = m.acta.p_roca_por_celda;
                m.p_suelo_inicial(i);
                m.agua[i] = CAP_SUELO / 2;
            }
        }

        // A6: microalgas en todas las aguas; tapetes microbianos en las costas.
        let microalga = GenProductor {
            t_opt: 20.0, t_ancho: 8.0, marino: 1.0, desecacion: 0.0, uv: 0.1,
            crecimiento: 0.25, fija_n: 0.05, mutacion: m.acta.tasa_mutacion_productores as f32,
            lenoso: 0.0, saprofito: 0.0,
        };
        let tapete = GenProductor { desecacion: 0.25, uv: 0.3, fija_n: 0.3, crecimiento: 0.18, ..microalga.clone() };
        // descomponedores: viven de la materia muerta. También evolucionan (pueden dar hongos).
        let hongo = GenProductor { saprofito: 1.0, desecacion: 0.2, uv: 0.2, fija_n: 0.0, crecimiento: 0.25, ..microalga.clone() };
        let id_hongo = m.nuevo_id(u64::MAX);
        let id_alga = m.nuevo_id(u64::MAX);
        let id_tapete = m.nuevo_id(u64::MAX);
        for i in 0..n {
            if m.mapa.es_oceano[i] {
                let b = 300.min(m.p_disp[i]);
                m.p_disp[i] -= b;
                m.n_disp[i] -= b * N_POR_P;
                m.linajes[i].push(Linaje { id: id_alga, bio: b, g: microalga.clone() });
                let bh = 60.min(m.p_disp[i]);
                m.p_disp[i] -= bh;
                m.n_disp[i] -= bh * N_POR_P;
                m.linajes[i].push(Linaje { id: id_hongo, bio: bh, g: hongo.clone() });
                if m.mapa.es_costa[i] {
                    let b2 = 300.min(m.p_disp[i]);
                    m.p_disp[i] -= b2;
                    m.n_disp[i] -= b2 * N_POR_P;
                    m.linajes[i].push(Linaje { id: id_tapete, bio: b2, g: tapete.clone() });
                }
            }
        }
        // La biomasa inicial sale del CO2 del aire y libera O2.
        let bio: i64 = m.linajes.iter().flatten().map(|l| l.bio).sum();
        m.co2 -= bio * C_POR_P;
        m.o2 += bio * C_POR_P;

        // Referencia del termostato de CO2: meteorización a 15 °C con suelo medio.
        m.indice_meteorizacion_ref = (0..n).filter(|&i| !m.mapa.es_oceano[i]).count() as f64 * 0.5;

        m.rng = ChaCha8Rng::seed_from_u64(m.acta.semilla.wrapping_add(1));
        let _ = rng.r#gen::<u8>();
        m.totales_iniciales = m.totales();
        m
    }

    fn p_suelo_inicial(&mut self, i: usize) {
        self.p_disp[i] = self.acta.p_suelo_por_celda;
        self.n_disp[i] = self.acta.p_suelo_por_celda * N_POR_P;
    }

    fn nuevo_id(&mut self, padre: u64) -> u64 {
        let id = self.proximo_id;
        self.proximo_id += 1;
        self.padres.insert(id, padre);
        id
    }

    pub fn temp_local(&self, i: usize) -> f64 {
        let a = self.mapa.altitud[i].max(0.0) as f64;
        self.temp[i] as f64 - 0.0065 * a
    }

    fn es_acuatico(&self, i: usize) -> Option<f32> {
        if self.mapa.es_oceano[i] {
            Some(1.0)
        } else if self.agua[i] > UMBRAL_LAGO {
            Some(0.0)
        } else {
            None
        }
    }

    pub fn anio(&self) -> u64 {
        self.dia / self.acta.dias_por_anio
    }

    fn declinacion(&self) -> f64 {
        let t = (self.dia % self.acta.dias_por_anio) as f64 / self.acta.dias_por_anio as f64;
        // ciclos orbitales lentos (como los de Milankovitch, acelerados): la inclinación del eje oscila
        let anios = self.dia as f64 / self.acta.dias_por_anio as f64;
        let inclinacion = self.acta.inclinacion_eje_grados + 1.2 * (2.0 * std::f64::consts::PI * anios / 410.0).sin();
        inclinacion.to_radians() * (2.0 * std::f64::consts::PI * t).sin()
    }

    /// Insolación media diaria por fila (W/m²).
    fn insolacion_filas(&self) -> Vec<f64> {
        let d = self.declinacion();
        // la órbita se alarga y se acorta: la energía que llega cambia un poco, con períodos largos
        let anios = self.dia as f64 / self.acta.dias_por_anio as f64;
        let tau = 2.0 * std::f64::consts::PI;
        let orbita = 1.0 + 0.004 * (tau * anios / 1000.0).sin() + 0.003 * (tau * anios / 230.0).sin();
        let s0 = 1361.0 * self.acta.brillo_sol * orbita * (1.0 - self.aerosol);
        self.mapa
            .latitud_fila
            .iter()
            .map(|&phi| {
                let x = (-phi.tan() * d.tan()).clamp(-1.0, 1.0);
                let h0 = x.acos();
                (s0 / std::f64::consts::PI * (h0 * phi.sin() * d.sin() + phi.cos() * d.cos() * h0.sin())).max(0.0)
            })
            .collect()
    }

    pub fn co2_ppm(&self) -> f64 {
        self.co2 as f64 / self.acta.aire_total as f64 * 1e6
    }
    pub fn o2_frac(&self) -> f64 {
        self.o2 as f64 / self.acta.aire_total as f64
    }

    /// Avanza un día completo del mundo.
    pub fn paso_dia(&mut self) {
        self.sucesos.clear();
        let q = self.insolacion_filas();
        for _ in 0..self.acta.pasos_clima_por_dia {
            self.paso_temperatura(&q);
            self.paso_agua();
        }
        self.paso_productores(&q);
        if self.dia_uno.is_none() && self.anio() >= self.acta.anios_prehistoria && self.acta.platelmintos > 0 {
            self.sembrar_platelmintos(self.acta.platelmintos, 10);
            // A7: unas pocas cepas simples de patógenos
            for k in 0..3u8 {
                self.cepas.push(crate::animales::Cepa { firma: [0, k % 2, 0, k / 2], virulencia: 0.08 + 0.06 * k as f32, transmision: 0.5 });
            }
            for k in 0..self.animales.len() {
                if k % 50 == 0 {
                    self.animales[k].infeccion = (k / 50 % 3) as u16 + 1;
                }
            }
            self.dia_uno = Some(self.dia);
        }
        self.paso_animales(&q);
        self.paso_quimica();
        self.paso_geologia();
        self.dia += 1;
        if self.acta.frecuencia_eventos > 0.0 {
            self.paso_eventos();
        }
        self.tick += self.acta.ticks_por_dia;
        if self.dia % self.acta.dias_por_anio == 0 {
            self.lluvia_anual.iter_mut().for_each(|x| *x = 0);
            self.podar_genealogia();
            self.podar_cepas();
            self.geologia_anual();
            // el auditor revisa la conservación de la materia cada año (L329)
            let fallas = self.auditar();
            if !fallas.is_empty() {
                self.alertas_auditor += 1;
                self.sucesos.push(Suceso { dia: self.dia, tipo: "alerta".into(), titulo: "Alerta del auditor: posible vacío en las leyes".into(), texto: format!("La materia del planeta no cuadra: {}. Algo creó o destruyó materia sin explicación física.", fallas.join("; ")), celda: None });
            }
        }
    }

    fn paso_temperatura(&mut self, q: &[f64]) {
        let a = &self.acta;
        let dt = 1.0 / (a.dias_por_anio * a.pasos_clima_por_dia) as f64;
        let forzamiento = 5.35 * (self.co2_ppm().max(1.0) / 280.0).ln();
        let n = self.temp.len();
        // media global ponderada por área (cos de la latitud)
        let (mut suma, mut peso) = (0.0, 0.0);
        for i in 0..n {
            let w = 1.0; // todas las celdas tienen la misma área
            suma += self.temp[i] as f64 * w;
            peso += w;
        }
        let tg = suma / peso;
        let mut nueva = self.temp.clone();
        for i in 0..n {
            let t = self.temp[i] as f64;
            let oceano = self.mapa.es_oceano[i];
            let hielo = if oceano { t < -2.0 } else { self.nieve[i] > 50 };
            self.hielo[i] = hielo;
            let alb = if hielo { a.albedo_hielo } else { a.albedo_normal };
            let mut vec_dif = 0.0;
            for &v in &self.mapa.vecinos[i] {
                if v != SIN_VECINO {
                    vec_dif += self.temp[v as usize] as f64 - t;
                }
            }
            let flujo = q[self.mapa.fila(i)] * (1.0 - alb) - (a.olr_a + a.olr_b * t - forzamiento)
                + a.transporte_calor * (tg - t)
                + a.difusion_local * vec_dif;
            let cap = if oceano { a.capacidad_oceano } else { a.capacidad_tierra };
            nueva[i] = (t + dt * flujo / cap) as f32;
        }
        self.temp = nueva;
    }

    fn paso_agua(&mut self) {
        let n = self.temp.len();
        let mut nuevo_vapor = vec![0i64; n];
        // evaporación + transporte por viento + difusión
        for i in 0..n {
            let tl = self.temp_local(i);
            if self.mapa.es_oceano[i] {
                if !self.hielo[i] {
                    let e = (40.0 * sat(tl)) as i64;
                    let e = e.min(self.oceano_agua);
                    self.oceano_agua -= e;
                    self.vapor[i] += e;
                }
            } else if tl > 0.0 {
                let e = ((20.0 * sat(tl)) * self.agua[i] as f64 / CAP_SUELO as f64) as i64;
                let e = e.min(self.agua[i]);
                self.agua[i] -= e;
                self.vapor[i] += e;
            }
            let lat = self.mapa.latitud_fila[self.mapa.fila(i)].to_degrees().abs();
            // alisios y vientos polares soplan hacia el oeste; los del oeste, hacia el este
            let destino = if (30.0..60.0).contains(&lat) { 3 } else { 2 };
            let v = self.vapor[i];
            let viento = v / 5;
            let dif = v / 50;
            let mut resto = v - viento;
            nuevo_vapor[self.mapa.vecinos[i][destino] as usize] += viento;
            for &vc in &self.mapa.vecinos[i] {
                if vc != SIN_VECINO {
                    nuevo_vapor[vc as usize] += dif;
                    resto -= dif;
                }
            }
            nuevo_vapor[i] += resto;
        }
        self.vapor = nuevo_vapor;

        // lluvia, nieve y deshielo
        let mut entrada = vec![0i64; n];
        for i in 0..n {
            let tl = self.temp_local(i);
            let cap = (400.0 * sat(tl)) as i64;
            let mut lluvia = self.vapor[i] / 33;
            if self.vapor[i] - lluvia > cap {
                lluvia = self.vapor[i] - cap;
            }
            self.vapor[i] -= lluvia;
            self.lluvia_anual[i] += lluvia;
            if self.mapa.es_oceano[i] {
                self.oceano_agua += lluvia;
            } else if tl < 0.0 {
                self.nieve[i] += lluvia;
            } else {
                self.agua[i] += lluvia;
            }
            if !self.mapa.es_oceano[i] && tl > 0.0 && self.nieve[i] > 0 {
                let d = ((5.0 * tl) as i64).min(self.nieve[i]);
                self.nieve[i] -= d;
                self.agua[i] += d;
            }
            // escurrimiento cuesta abajo, arrastrando nutrientes disueltos
            if !self.mapa.es_oceano[i] && self.agua[i] > CAP_SUELO {
                let abajo = self.mapa.cuesta_abajo[i];
                let limite = if abajo == SIN_VECINO { 20_000 } else { CAP_SUELO };
                if self.agua[i] > limite {
                    let destino = if abajo == SIN_VECINO { self.vecino_mas_bajo_cualquiera(i) } else { abajo as usize };
                    let sale = (self.agua[i] - limite) / 2;
                    let frac = sale as f64 / self.agua[i] as f64 * 0.1;
                    let lp = (self.p_disp[i] as f64 * frac) as i64;
                    let ln = (self.n_disp[i] as f64 * frac) as i64;
                    self.agua[i] -= sale;
                    self.p_disp[i] -= lp;
                    self.n_disp[i] -= ln;
                    self.p_disp[destino] += lp;
                    self.n_disp[destino] += ln;
                    if self.mapa.es_oceano[destino] {
                        self.oceano_agua += sale;
                    } else {
                        entrada[destino] += sale;
                    }
                }
            }
        }
        for i in 0..n {
            self.agua[i] += entrada[i];
        }
    }

    fn vecino_mas_bajo_cualquiera(&self, i: usize) -> usize {
        let mut mejor = i;
        let mut alt = f32::MAX;
        for &v in &self.mapa.vecinos[i] {
            if v != SIN_VECINO && self.mapa.altitud[v as usize] < alt {
                alt = self.mapa.altitud[v as usize];
                mejor = v as usize;
            }
        }
        mejor
    }

    fn paso_productores(&mut self, q: &[f64]) {
        let n = self.temp.len();
        let mut eventos: Vec<(usize, Linaje)> = Vec::new();
        let max_lin = self.acta.max_linajes_por_celda;
        for i in 0..n {
            if self.linajes[i].is_empty() {
                continue;
            }
            let tl = self.temp_local(i);
            let fila = self.mapa.fila(i);
            let mut luz = q[fila] * 0.7 / 250.0;
            if self.hielo[i] {
                luz *= 0.1;
            }
            let f_luz = luz / (luz + 0.3);
            let acuatico = self.es_acuatico(i);
            let humedad = (self.agua[i] as f64 / CAP_SUELO as f64).min(1.0);
            let expuesto_uv = acuatico.is_none() || self.mapa.es_costa[i];
            let total: i64 = self.linajes[i].iter().map(|l| l.bio).sum();
            // solo lo que vive de la luz hace sombra; en tierra, lo leñoso crece alto y recibe menos sombra
            let verde: f64 = self.linajes[i].iter().map(|l| l.bio as f64 * (1.0 - l.g.saprofito as f64)).sum();
            let altura_media = if verde > 0.0 { self.linajes[i].iter().map(|l| l.bio as f64 * (1.0 - l.g.saprofito as f64) * l.g.lenoso as f64).sum::<f64>() / verde } else { 0.0 };
            let _ = total;
            let q10 = 2f64.powf((tl - 20.0) / 10.0);

            let mut orden: Vec<usize> = (0..self.linajes[i].len()).collect();
            orden.shuffle(&mut self.rng);
            for k in orden {
                let g = self.linajes[i][k].g.clone();
                let bio = self.linajes[i][k].bio as f64;
                let f_t = (-((tl - g.t_opt as f64) / g.t_ancho as f64).powi(2)).exp();
                let costo = (1.0 - (g.t_ancho as f64 - 3.0) / 40.0)
                    * (1.0 - 0.3 * g.uv as f64)
                    * (1.0 - 0.4 * g.fija_n as f64)
                    * (1.0 - 0.3 * g.desecacion as f64)
                    * (1.0 - 0.35 * g.lenoso as f64);
                let ventaja = if acuatico.is_none() { (1.0 - 0.8 * (g.lenoso as f64 - altura_media)).clamp(0.2, 1.8) } else { 1.0 };
                let sombra = 1.0 / (1.0 + verde * ventaja / 4_000.0);
                let sap = g.saprofito as f64;
                let (habitat, estres) = match acuatico {
                    Some(sal) => {
                        let h = 1.0 - (g.marino - sal).abs() as f64;
                        (h, if h < 0.3 { 0.1 } else { 0.0 })
                    }
                    None => {
                        let h = g.desecacion as f64 * humedad;
                        (h, if g.desecacion < 0.2 { 0.3 } else { 0.02 * (1.0 - humedad) })
                    }
                };
                let p = self.p_disp[i] as f64;
                let f_p = p / (p + 200.0);
                let tasa = g.crecimiento as f64 * costo * f_t * f_luz * f_p * habitat.max(0.0) * sombra * (1.0 - sap);
                // lo que vive de materia muerta: la toma del suelo o del agua, sin luz
                let muerta = self.org[i] as f64;
                let tasa_sap = g.crecimiento as f64 * costo * f_t * (muerta / (muerta + 5.0)) * habitat.max(0.0) * sap;
                // de lo muerto solo alcanza a tomar una décima parte al día: el resto se hunde o se descompone solo
                let ds = redondear(bio * tasa_sap, &mut self.rng).min(self.org[i] / 10).max(0);
                self.org[i] -= ds;

                // crecimiento: limitado por P y N disponibles (más fijación)
                let mut dp = redondear(bio * tasa, &mut self.rng).min(self.p_disp[i]);
                let fijable = redondear(bio * g.fija_n as f64 * 0.05 * N_POR_P as f64, &mut self.rng).min(self.n2);
                let n_disp = self.n_disp[i] + fijable;
                dp = dp.min(n_disp / N_POR_P).max(0);
                let n_nec = dp * N_POR_P;
                let de_suelo = n_nec.min(self.n_disp[i]);
                self.n_disp[i] -= de_suelo;
                self.n2 -= n_nec - de_suelo;
                self.p_disp[i] -= dp;
                self.co2 -= dp * C_POR_P;
                self.o2 += dp * C_POR_P;

                let mut b = self.linajes[i][k].bio + dp + ds;
                // respiración: vuelve a nutrientes disueltos y CO2
                // la madera casi no respira; los descomponedores queman rápido lo que comen
                let r = redondear(b as f64 * 0.03 * q10.min(4.0) * (1.0 - 0.5 * g.lenoso as f64) * (1.0 + 1.5 * sap), &mut self.rng).min(b);
                b -= r;
                self.p_disp[i] += r;
                self.n_disp[i] += r * N_POR_P;
                self.co2 += r * C_POR_P;
                self.o2 -= r * C_POR_P;
                // muerte: pasa a materia orgánica
                let uv = if expuesto_uv { (1.0 - self.ozono) * (1.0 - g.uv as f64) * 0.15 } else { 0.0 };
                let mrt = redondear(b as f64 * (0.015 * (1.0 - 0.6 * g.lenoso as f64) + uv * (1.0 - 0.5 * sap) + estres), &mut self.rng).min(b);
                b -= mrt;
                self.org[i] += mrt;
                // dispersión de propágulos, con mutación
                if b > 50 {
                    let prop = redondear(b as f64 * 0.03, &mut self.rng).min(b);
                    if prop > 0 {
                        b -= prop;
                        let v = self.mapa.vecinos[i][self.rng.gen_range(0..6)];
                        let destino = if v == SIN_VECINO { i } else { v as usize };
                        let mut hijo = Linaje { id: self.linajes[i][k].id, bio: prop, g: g.clone() };
                        if self.rng.r#gen::<f32>() < g.mutacion {
                            self.mutar(&mut hijo);
                        }
                        eventos.push((destino, hijo));
                    }
                }
                self.linajes[i][k].bio = b;
            }
            self.linajes[i].retain(|l| l.bio > 0);
        }
        // Los propágulos llegan en orden aleatorio (L476).
        eventos.shuffle(&mut self.rng);
        for (d, hijo) in eventos {
            if let Some(l) = self.linajes[d].iter_mut().find(|l| l.id == hijo.id) {
                l.bio += hijo.bio;
            } else if self.linajes[d].len() < max_lin {
                self.linajes[d].push(hijo);
            } else {
                self.org[d] += hijo.bio;
            }
        }
    }

    /// Una vez al año: el relieve se mueve muy despacio (levantamientos, hundimientos, erosión) y el
    /// nivel del mar sigue al hielo. Las costas cambian solas; nadie decide dónde (L16).
    fn geologia_anual(&mut self) {
        let n = self.temp.len();
        // tectónica lenta: tres regiones al año suben o bajan unos metros
        // isostasia: los continentes flotan sobre el manto; si se pierde tierra, la corteza tiende a subir
        let tierra = self.mapa.es_oceano.iter().filter(|&&o| !o).count() as f32 / n as f32;
        let t_ref = *self.tierra_ref.get_or_insert(tierra);
        let p_sube = (0.5 + 40.0 * (t_ref - tierra)).clamp(0.2, 0.8);
        for _ in 0..3 {
            let c = self.rng.gen_range(0..n);
            let radio = self.rng.gen_range(2..6usize);
            let delta = (5.0 + self.rng.r#gen::<f32>() * 35.0) * if self.rng.r#gen::<f32>() < p_sube { 1.0 } else { -1.0 };
            let mut zona = vec![c];
            let mut frente = vec![c];
            for _ in 0..radio {
                let mut sig = Vec::new();
                for &z in &frente {
                    for &v in &self.mapa.vecinos[z] {
                        if v != SIN_VECINO && !zona.contains(&(v as usize)) {
                            zona.push(v as usize);
                            sig.push(v as usize);
                        }
                    }
                }
                frente = sig;
            }
            for z in zona {
                self.mapa.altitud[z] += delta;
            }
        }
        // erosión: la lluvia rebaja la tierra alta
        for i in 0..n {
            if !self.mapa.es_oceano[i] && self.mapa.altitud[i] > 0.0 {
                self.mapa.altitud[i] *= 0.99998;
            }
        }
        // el nivel del mar baja cuando el hielo crece y sube cuando se derrite
        // (la referencia se fija al terminar la prehistoria, cuando el clima ya se asentó)
        let hielo = self.hielo.iter().filter(|&&h| h).count() as f32 / n as f32;
        if self.anio() >= self.acta.anios_prehistoria {
            let h_ref = *self.hielo_ref.get_or_insert(hielo);
            let objetivo = (-120.0 * (hielo - h_ref)).clamp(-60.0, 20.0);
            self.nivel_mar += (objetivo - self.nivel_mar).clamp(-0.3, 0.3);
        }
        // celdas que cambian entre mar y tierra
        let mut emergen = Vec::new();
        let mut se_inundan = Vec::new();
        for i in 0..n {
            let alt = self.mapa.altitud[i];
            if self.mapa.es_oceano[i] {
                if alt >= self.nivel_mar {
                    emergen.push(i);
                }
            } else if alt < self.nivel_mar && self.mapa.vecinos[i].iter().any(|&v| v != SIN_VECINO && self.mapa.es_oceano[v as usize]) {
                se_inundan.push(i);
            }
        }
        if emergen.is_empty() && se_inundan.is_empty() {
            self.mapa.recalcular();
            return;
        }
        for &i in &emergen {
            self.mapa.es_oceano[i] = false;
            // el agua profunda se retira hacia el mar vecino; si no hay, su sedimento queda como roca
            let mar: Vec<usize> = self.mapa.vecinos[i].iter().filter(|&&v| v != SIN_VECINO && self.mapa.es_oceano[v as usize]).map(|&v| v as usize).collect();
            if mar.is_empty() {
                self.p_roca[i] += self.p_prof[i];
            } else {
                let (p, nn, m) = (self.p_prof[i], self.n_prof[i], mar.len() as i64);
                for &v in &mar {
                    self.p_prof[v] += p / m;
                    self.n_prof[v] += nn / m;
                }
                self.p_prof[mar[0]] += p % m;
                self.n_prof[mar[0]] += nn % m;
                self.n_prof[i] = 0;
            }
            self.p_prof[i] = 0;
        }
        for &i in &se_inundan {
            // el agua profunda de los mares vecinos entra y se reparte con la celda nueva
            let mar: Vec<usize> = self.mapa.vecinos[i].iter().filter(|&&v| v != SIN_VECINO && self.mapa.es_oceano[v as usize]).map(|&v| v as usize).collect();
            let m = mar.len() as i64 + 1;
            for &v in &mar {
                let (dp, dn) = (self.p_prof[v] / m, self.n_prof[v] / m);
                self.p_prof[v] -= dp;
                self.n_prof[v] -= dn;
                self.p_prof[i] += dp;
                self.n_prof[i] += dn;
            }
            self.mapa.es_oceano[i] = true;
            self.oceano_agua += self.agua[i] + self.nieve[i];
            self.agua[i] = 0;
            self.nieve[i] = 0;
        }
        self.mapa.recalcular();
        self.celdas_emergidas += emergen.len() as u64;
        self.celdas_inundadas += se_inundan.len() as u64;
        self.costa_pendiente.0 += emergen.len() as u64;
        self.costa_pendiente.1 += se_inundan.len() as u64;
        // se anota cuando el cambio acumulado ya es grande (unos 300 territorios)
        if self.costa_pendiente.0 + self.costa_pendiente.1 >= 300 {
            let (e, u) = self.costa_pendiente;
            let celda = if e > u { emergen.first().or(se_inundan.first()) } else { se_inundan.first().or(emergen.first()) }.copied();
            self.sucesos.push(Suceso { dia: self.dia, tipo: "geografia".into(), titulo: if e > u { "El mar retrocede".into() } else { "El mar avanza".into() },
                texto: format!("Las costas cambiaron: {} territorios emergieron del mar y {} quedaron bajo el agua desde el último aviso. Nivel del mar: {:.0} m respecto del inicial.", e, u, self.nivel_mar),
                celda });
            self.costa_pendiente = (0, 0);
        }
    }

    /// L432: conserva solo los ancestros de linajes vivos.
    pub fn podar_genealogia(&mut self) {
        let mut conservar: BTreeSet<u64> = BTreeSet::new();
        for l in self.linajes.iter().flatten() {
            let mut id = l.id;
            while conservar.insert(id) {
                match self.padres.get(&id) {
                    Some(&p) if p != u64::MAX => id = p,
                    _ => break,
                }
            }
        }
        let antes = self.padres.len();
        self.padres.retain(|id, _| conservar.contains(id));
        self.linajes_extintos_sin_descendencia += (antes - self.padres.len()) as u64;
    }

    fn mutar(&mut self, l: &mut Linaje) {
        let padre = l.id;
        l.id = self.nuevo_id(padre);
        let r = &mut self.rng;
        let mut d = |x: f32, s: f32, lo: f32, hi: f32| (x + (r.r#gen::<f32>() - 0.5) * 2.0 * s).clamp(lo, hi);
        let g = &mut l.g;
        g.t_opt = d(g.t_opt, 2.0, -10.0, 45.0);
        g.t_ancho = d(g.t_ancho, 1.0, 3.0, 20.0);
        g.marino = d(g.marino, 0.08, 0.0, 1.0);
        g.desecacion = d(g.desecacion, 0.06, 0.0, 1.0);
        g.uv = d(g.uv, 0.06, 0.0, 1.0);
        g.crecimiento = d(g.crecimiento, 0.03, 0.02, 0.6);
        g.fija_n = d(g.fija_n, 0.05, 0.0, 1.0);
        g.mutacion = d(g.mutacion, 0.01, 0.001, 0.3);
        g.lenoso = d(g.lenoso, 0.05, 0.0, 1.0);
        g.saprofito = d(g.saprofito, 0.06, 0.0, 1.0);
    }

    fn paso_quimica(&mut self) {
        let n = self.temp.len();
        for i in 0..n {
            let tl = self.temp_local(i);
            let q10 = 2f64.powf((tl - 20.0) / 10.0).min(4.0);
            let humedad = if self.mapa.es_oceano[i] { 1.0 } else { (self.agua[i] as f64 / CAP_SUELO as f64).min(1.0) };
            // descomposición de materia orgánica (L70, L101)
            let d = redondear(self.org[i] as f64 * 0.04 * q10 * humedad, &mut self.rng).min(self.org[i]);
            self.org[i] -= d;
            self.p_disp[i] += d;
            self.n_disp[i] += d * N_POR_P;
            self.co2 += d * C_POR_P;
            self.o2 -= d * C_POR_P;
            if self.mapa.es_oceano[i] {
                // hundimiento al fondo; una parte queda enterrada (sube el O2 a largo plazo)
                let s = redondear(self.org[i] as f64 * 0.3, &mut self.rng).min(self.org[i]);
                self.org[i] -= s;
                let ent = redondear(s as f64 * 0.01, &mut self.rng).min(s);
                let rem = s - ent;
                self.p_prof[i] += rem;
                self.n_prof[i] += rem * N_POR_P;
                self.co2 += rem * C_POR_P;
                self.o2 -= rem * C_POR_P;
                self.interior_p += ent;
                self.c_enterrado += ent * C_POR_P;
                self.n2 += ent * N_POR_P;
                // surgencia: más fuerte en costas y latitudes altas
                let lat = self.mapa.latitud_fila[self.mapa.fila(i)].to_degrees().abs();
                let u = 0.002 + if self.mapa.es_costa[i] { 0.01 * (1.0 - 0.8 * self.nino) } else { 0.0 } + 0.005 * ((lat - 35.0) / 25.0).clamp(0.0, 1.0);
                let sube_p = redondear(self.p_prof[i] as f64 * u * 0.01, &mut self.rng).min(self.p_prof[i]);
                let baja_p = redondear(self.p_disp[i] as f64 * u, &mut self.rng).min(self.p_disp[i]);
                self.p_prof[i] += baja_p - sube_p;
                self.p_disp[i] += sube_p - baja_p;
                let sube_n = redondear(self.n_prof[i] as f64 * u * 0.01, &mut self.rng).min(self.n_prof[i]);
                let baja_n = redondear(self.n_disp[i] as f64 * u, &mut self.rng).min(self.n_disp[i]);
                self.n_prof[i] += baja_n - sube_n;
                self.n_disp[i] += sube_n - baja_n;
                // entierro lento de fósforo del fondo
                let b = redondear(self.p_prof[i] as f64 * 1e-6, &mut self.rng).min(self.p_prof[i]);
                self.p_prof[i] -= b;
                self.interior_p += b;
            } else {
                // meteorización de rocas libera fósforo (L390 y ciclo del P)
                let w = redondear(self.p_roca[i] as f64 * 1e-5 * (0.069 * (tl - 15.0)).exp() * humedad, &mut self.rng)
                    .min(self.p_roca[i]);
                self.p_roca[i] -= w;
                self.p_disp[i] += w;
            }
        }
    }

    fn paso_geologia(&mut self) {
        // ozono: se forma lentamente según el O2 (L445)
        let objetivo = 1.0 - (-self.o2_frac() / 0.08).exp();
        self.ozono += (objetivo - self.ozono) / (20.0 * self.acta.dias_por_anio as f64);
        // alzamiento: el fósforo del interior vuelve a rocas de tierra firme
        let sube = redondear(self.interior_p as f64 * 1e-4, &mut self.rng);
        if sube > 0 {
            let n = self.temp.len();
            for _ in 0..1000 {
                let i = self.rng.gen_range(0..n);
                if !self.mapa.es_oceano[i] {
                    self.interior_p -= sube;
                    self.p_roca[i] += sube;
                    break;
                }
            }
        }
        // termostato de CO2: volcanes emiten, la meteorización de silicatos absorbe
        let volcan = 2_000_000i64.min(self.c_carbonato);
        self.c_carbonato -= volcan;
        self.co2 += volcan;
        let mut indice = 0.0;
        for i in 0..self.temp.len() {
            if !self.mapa.es_oceano[i] {
                let h = (self.agua[i] as f64 / CAP_SUELO as f64).min(1.0);
                indice += h * (0.077 * (self.temp_local(i) - 15.0)).exp();
            }
        }
        let absorbe = ((2_000_000.0 * indice / self.indice_meteorizacion_ref) as i64).min(self.co2);
        self.co2 -= absorbe;
        self.c_carbonato += absorbe;
    }

    pub fn totales(&self) -> Totales {
        let bio: i64 = self.linajes.iter().flatten().map(|l| l.bio).sum::<i64>() + self.materia_animal();
        let org: i64 = self.org.iter().sum();
        let s = |v: &Vec<i64>| v.iter().sum::<i64>();
        Totales {
            p: bio + org + s(&self.p_disp) + s(&self.p_prof) + s(&self.p_roca) + self.interior_p,
            n: (bio + org) * N_POR_P + s(&self.n_disp) + s(&self.n_prof) + self.n2,
            c: (bio + org) * C_POR_P + self.co2 + self.c_enterrado + self.c_carbonato,
            o: self.o2 - (bio + org) * C_POR_P - self.c_enterrado,
            agua: s(&self.vapor) + s(&self.agua) + s(&self.nieve) + self.oceano_agua,
        }
    }

    /// Auditor (L329): devuelve las diferencias con el Día 1. Todo debe ser cero.
    pub fn auditar(&self) -> Vec<String> {
        let a = self.totales();
        let b = self.totales_iniciales;
        let mut errores = Vec::new();
        for (nombre, x, y) in [("P", a.p, b.p), ("N", a.n, b.n), ("C", a.c, b.c), ("O", a.o, b.o), ("agua", a.agua, b.agua)] {
            if x != y {
                errores.push(format!("{nombre}: {} (dif {})", x, x - y));
            }
        }
        errores
    }
}
