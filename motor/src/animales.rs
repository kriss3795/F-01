//! Fase 2: los platelmintos y todo animal que descienda de ellos.
//! Cuerpo (Cap. 6), genoma (Cap. 7), cerebro que evoluciona y aprende (Cap. 8),
//! sentidos (Cap. 9), acciones (Cap. 10), reproducción (Cap. 11) y muerte (Cap. 12).
//! Un animal está hecho de la misma materia que las algas (unidades de fósforo con
//! proporción de Redfield), así que el auditor sigue verificando conservación exacta.

use crate::mundo::{Mundo, C_POR_P, N_POR_P};
use rand::seq::SliceRandom;
use rand::Rng;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

// Una celda mide 10 unidades (L22): así los animales viven lo bastante cerca para encontrarse.
pub const ANCHO_CELDA: f32 = 10.0;
pub const ALTO_CELDA: f32 = 8.66;

/// Entradas del cerebro (sentidos y estados internos).
pub const ENTRADAS: [&str; 19] = [
    "constante", "olor comida izq.", "olor comida der.", "luz", "energía", "dolor",
    "contacto", "tamaño del otro", "temperatura", "oscilador", "estómago", "parecido del otro",
    "seco adelante", "llevo un objeto", "hay piedras aquí", "rumbo del otro", "cercanía del otro",
    "señal cercana", "pareja posible",
];

/// Rasgos de vida que pueden evolucionar. En el ancestro todos valen 0, salvo la grasa.
pub const RASGOS: [&str; 12] = [
    "vista", "camuflaje", "veneno", "antiveneno", "espinas", "filtro", "algas simbiontes", "luz propia", "grasa", "letargo", "aguijón", "branquias",
];
pub const BRANQUIAS: usize = 11;

/// Una cepa de patógeno (Cap. 13). Infecta mejor a quien tiene genes inmunes parecidos a su firma.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Cepa {
    pub firma: [u8; 4],
    pub virulencia: f32,
    pub transmision: f32,
}

/// Qué tan susceptible es un animal a una cepa: 0 = inmune, 1 = indefenso (modelo de alelos coincidentes).
pub fn susceptibilidad(inmune: &[u8; 4], firma: &[u8; 4]) -> f32 {
    let iguales = (0..4).filter(|&k| inmune[k] == firma[k]).count() as f32 / 4.0;
    iguales * iguales
}
pub const VISTA: usize = 0;
pub const CAMUFLAJE: usize = 1;
pub const VENENO: usize = 2;
pub const ANTIVENENO: usize = 3;
pub const ESPINAS: usize = 4;
pub const FILTRO: usize = 5;
pub const SIMBIONTE: usize = 6;
pub const LUZ: usize = 7;
pub const GRASA: usize = 8;
pub const LETARGO: usize = 9;
pub const AGUIJON: usize = 10;
/// Salidas del cerebro (acciones).
pub const SALIDAS: [&str; 8] = ["avanzar", "girar", "comer", "aparearse", "atacar", "tomar", "soltar", "señalar"];

/// Tipos de apéndice que pueden aparecer por mutación (L107, L109). Ningún ancestro tiene ninguno.
pub const APENDICES: [&str; 5] = ["aleta", "pata", "brazo", "pinza", "tentáculo"];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Parte {
    pub tipo: u8,
    /// tamaño relativo al cuerpo
    pub tam: f32,
    /// posición a lo largo del cuerpo: 0 = cola, 1 = cabeza
    pub pos: f32,
}
const NE: usize = ENTRADAS.len();
const NS: usize = SALIDAS.len();

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Conexion {
    pub de: u16,
    pub a: u16,
    pub peso: f32,
    pub activa: bool,
    /// número de origen histórico (L453)
    pub innov: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GenAnimal {
    /// largo adulto en unidades (el platelminto inicial mide 1)
    pub tamano: f32,
    pub t_opt: f32,
    pub t_ancho: f32,
    pub marino: f32,
    /// tolerancia a vivir fuera del agua
    pub terrestre: f32,
    pub uv: f32,
    /// fracción del cuerpo que es músculo
    pub musculo: f32,
    /// alcance del olfato, en celdas
    pub olfato: f32,
    /// eficiencia digestiva para algas, restos y carne (L55, L123)
    pub dig_algas: f32,
    pub dig_restos: f32,
    pub dig_carne: f32,
    /// fuerza de las armas (L121)
    pub arma: f32,
    pub coraza: f32,
    /// energía invertida en reparar daño celular (L420)
    pub reparacion: f32,
    pub regeneracion: f32,
    /// 0 = solo fisión, 1 = solo apareamiento
    pub sexual: f32,
    /// fracción del tamaño adulto para reproducirse
    pub madurez: f32,
    /// tamaño de cada cría como fracción del adulto
    pub cria: f32,
    pub mutacion: f32,
    /// actualiza el cerebro cada 1, 2, 4 u 8 ticks (L426)
    pub ritmo: u8,
    /// tasa de aprendizaje (plasticidad, L148)
    pub aprendizaje: f32,
    /// sexos separados: sobre 0,5 cada individuo nace hembra o macho; bajo eso es hermafrodita (ancestro)
    #[serde(default)]
    pub dioico: f32,
    /// sobre 0,5 pone huevos en vez de parir crías vivas
    #[serde(default)]
    pub oviparo: f32,
    /// cuidado de las crías: cuánto alimento propio les entrega al tocarlas
    #[serde(default)]
    pub cuidado: f32,
    /// rasgos de vida (ver RASGOS)
    pub rasgo: [f32; 12],
    /// genes inmunes: cuatro posiciones con cuatro variantes posibles cada una (L229)
    pub inmune: [u8; 4],
    pub color: [u8; 3],
    pub neuronas: u16,
    pub conexiones: Vec<Conexion>,
    /// anatomía: apéndices del cuerpo (vacío en el ancestro)
    pub partes: Vec<Parte>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Animal {
    pub id: u64,
    pub madre: u64,
    pub nacido: u64,
    pub x: f32,
    pub y: f32,
    pub dir: f32,
    /// cuerpo y reservas, en unidades de fósforo
    pub cuerpo: i64,
    pub reserva: i64,
    /// gasto pendiente (se liquida en enteros cada día)
    pub gasto: f64,
    /// daño celular acumulado (envejecimiento) y heridas
    pub desgaste: f32,
    pub heridas: f32,
    pub dolor: f32,
    pub actividad: Vec<f32>,
    /// Lo aprendido en vida: ajuste de cada conexión del cerebro. Muere con el animal; las crías
    /// heredan solo los genes (L148: selección natural, no herencia de caracteres adquiridos).
    #[serde(default)]
    pub plastico: Vec<f32>,
    /// Memoria inmune: firmas de las cepas que ya venció. Tampoco se hereda.
    #[serde(default)]
    pub memoria_inmune: Vec<[u8; 4]>,
    /// Señal que está emitiendo (0 a 1). El ancestro no emite: su cerebro no tiene esa conexión.
    /// Nadie define qué significa una señal; si sirve de algo, lo decide la selección (L251).
    #[serde(default)]
    pub senal: f32,
    /// 0 = hermafrodita, 1 = hembra, 2 = macho. Se decide al nacer según el gen `dioico`.
    #[serde(default)]
    pub sexo: u8,
    /// días que faltan para salir del huevo (0 = ya nació)
    #[serde(default)]
    pub huevo: u16,
    pub g: GenAnimal,
    pub generacion: u32,
    pub hijos: u32,
    /// objeto que lleva: 0 = nada; 1..=6 = una piedra (pedernal, granito, caliza, arcilla, pirita, hierro)
    pub objeto: u8,
    /// cepa que lo infecta (0 = sano; n = cepa n-1)
    pub infeccion: u16,
    /// lo que hizo en los últimos ticks (solo para el visor; no forma parte del estado)
    #[serde(skip)]
    pub accion: u8,
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Contadores {
    #[serde(default)]
    pub huevos_puestos: u64,
    #[serde(default)]
    pub huevos_eclosionados: u64,
    #[serde(default)]
    pub crias_alimentadas: u64,
    pub nacimientos_fision: u64,
    pub nacimientos_sexuales: u64,
    pub muertes: [u64; 11],
    pub contagios: u64,
    pub presas_cazadas: u64,
    pub apareamientos_esteriles: u64,
    pub apareamientos_mismo_sexo: u64,
    pub objetos_tomados: u64,
    pub golpes_con_objeto: u64,
    pub envenenados: u64,
    pub pinchados: u64,
}

pub const CAUSAS: [&str; 11] = [
    "hambre", "vejez", "depredación", "heridas", "frío o calor", "desecación", "radiación", "salinidad", "catástrofe", "enfermedad", "asfixia",
];

fn sigmoide(x: f32) -> f32 {
    1.0 / (1.0 + (-x).exp())
}

impl GenAnimal {
    /// El genoma ancestral del Acta de Creación (A4, A5, L449).
    pub fn ancestral(innov: &mut u32) -> GenAnimal {
        let mut c = Vec::new();
        let mut con = |de: usize, a: usize, peso: f32| {
            *innov += 1;
            c.push(Conexion { de: de as u16, a: (NE + a) as u16, peso, activa: true, innov: *innov });
        };
        con(0, 0, 0.6); // avanza
        con(1, 1, -2.0); // olor a la izquierda: gira a la izquierda
        con(2, 1, 2.0); // olor a la derecha: gira a la derecha
        con(3, 0, 0.8); // la luz fuerte acelera (se aleja de ella)
        con(0, 2, 2.0); // intenta comer siempre
        con(9, 1, 0.4); // oscilador: deambula
        con(4, 3, 1.5); // bien alimentado: busca pareja
        con(6, 3, 0.5);
        con(0, 3, -1.2);
        con(12, 1, 2.5); // si adelante está seco, gira (L452: el agua se siente)
        con(12, 0, -1.5); // y frena
        GenAnimal {
            tamano: 1.0,
            t_opt: 18.0,
            t_ancho: 8.0,
            marino: 1.0,
            terrestre: 0.0,
            uv: 0.1,
            musculo: 0.3,
            olfato: 1.5,
            dig_algas: 0.6,
            dig_restos: 0.3,
            dig_carne: 0.1,
            arma: 0.0,
            coraza: 0.0,
            reparacion: 0.2,
            regeneracion: 0.8,
            sexual: 0.3,
            madurez: 0.8,
            cria: 0.3,
            mutacion: 0.15,
            ritmo: 2,
            aprendizaje: 0.0,
            dioico: 0.0,
            oviparo: 0.0,
            cuidado: 0.0,
            rasgo: [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.17, 0.0, 0.0, 0.0],
            inmune: [0, 0, 0, 0],
            color: [210, 120, 90],
            neuronas: 0,
            conexiones: c,
            partes: Vec::new(),
        }
    }

    /// tamaño total de los apéndices de un tipo (0 = aleta, 1 = pata, 2 = brazo, 3 = pinza, 4 = tentáculo)
    pub fn apendice(&self, tipo: u8) -> f32 {
        self.partes.iter().filter(|p| p.tipo == tipo).map(|p| p.tam).sum::<f32>().min(1.5)
    }

    pub fn total_neuronas(&self) -> usize {
        NE + NS + self.neuronas as usize
    }

    /// Distancia genética: diferencias de rasgos más genes neuronales no compartidos.
    pub fn distancia(&self, o: &GenAnimal) -> f32 {
        let d = (self.tamano - o.tamano).abs() / self.tamano.max(o.tamano)
            + (self.t_opt - o.t_opt).abs() / 10.0
            + (self.marino - o.marino).abs()
            + (self.terrestre - o.terrestre).abs()
            + (self.dig_carne - o.dig_carne).abs()
            + (self.musculo - o.musculo).abs()
            + (self.sexual - o.sexual).abs() * 0.5
            + (self.color[0] as f32 - o.color[0] as f32).abs() / 255.0;
        let mut a: Vec<u32> = self.conexiones.iter().map(|c| c.innov).collect();
        let b: Vec<u32> = o.conexiones.iter().map(|c| c.innov).collect();
        a.sort_unstable();
        let comunes = b.iter().filter(|x| a.binary_search(x).is_ok()).count();
        let distintas = a.len() + b.len() - 2 * comunes;
        d + distintas as f32 * 0.1 + (self.partes.len() as f32 - o.partes.len() as f32).abs() * 0.15
    }
}

/// Mutación (L128-L133, L139, L146).
pub fn mutar(g: &mut GenAnimal, rng: &mut ChaCha8Rng, innov: &mut u32) {
    let m = g.mutacion;
    let d = |x: f32, s: f32, lo: f32, hi: f32, rng: &mut ChaCha8Rng| -> f32 {
        if rng.r#gen::<f32>() < m { (x + (rng.r#gen::<f32>() - 0.5) * 2.0 * s).clamp(lo, hi) } else { x }
    };
    g.tamano = d(g.tamano, g.tamano * 0.15, 0.5, 400.0, rng);
    g.t_opt = d(g.t_opt, 2.0, -10.0, 45.0, rng);
    g.t_ancho = d(g.t_ancho, 1.0, 3.0, 20.0, rng);
    g.marino = d(g.marino, 0.08, 0.0, 1.0, rng);
    g.terrestre = d(g.terrestre, 0.06, 0.0, 1.0, rng);
    g.uv = d(g.uv, 0.06, 0.0, 1.0, rng);
    g.musculo = d(g.musculo, 0.05, 0.05, 0.7, rng);
    g.olfato = d(g.olfato, 0.1, 0.1, 4.0, rng);
    g.dig_algas = d(g.dig_algas, 0.06, 0.0, 0.9, rng);
    g.dig_restos = d(g.dig_restos, 0.06, 0.0, 0.9, rng);
    g.dig_carne = d(g.dig_carne, 0.06, 0.0, 0.9, rng);
    g.arma = d(g.arma, 0.06, 0.0, 1.0, rng);
    g.coraza = d(g.coraza, 0.06, 0.0, 1.0, rng);
    g.reparacion = d(g.reparacion, 0.05, 0.0, 1.0, rng);
    g.regeneracion = d(g.regeneracion, 0.05, 0.0, 1.0, rng);
    g.sexual = d(g.sexual, 0.08, 0.0, 1.0, rng);
    g.madurez = d(g.madurez, 0.05, 0.3, 1.0, rng);
    g.cria = d(g.cria, 0.04, 0.05, 0.5, rng);
    g.mutacion = d(g.mutacion, 0.02, 0.02, 0.5, rng);
    g.aprendizaje = d(g.aprendizaje, 0.02, 0.0, 0.3, rng);
    g.dioico = d(g.dioico, 0.08, 0.0, 1.0, rng);
    g.oviparo = d(g.oviparo, 0.08, 0.0, 1.0, rng);
    g.cuidado = d(g.cuidado, 0.05, 0.0, 1.0, rng);
    for k in 0..g.rasgo.len() {
        g.rasgo[k] = d(g.rasgo[k], 0.05, 0.0, 1.0, rng);
    }
    for k in 0..4 {
        if rng.r#gen::<f32>() < m * 0.15 {
            g.inmune[k] = rng.gen_range(0..4);
        }
    }
    if rng.r#gen::<f32>() < m * 0.3 {
        g.ritmo = [1u8, 2, 4, 8][rng.gen_range(0..4)];
    }
    for k in 0..3 {
        if rng.r#gen::<f32>() < m {
            g.color[k] = (g.color[k] as i32 + rng.gen_range(-20..=20)).clamp(0, 255) as u8;
        }
    }
    // anatomía (L109): los apéndices aparecen por mutación, se duplican, cambian y se pierden
    for p in g.partes.iter_mut() {
        p.tam = d(p.tam, 0.05, 0.03, 0.8, rng);
        p.pos = d(p.pos, 0.08, 0.0, 1.0, rng);
        if rng.r#gen::<f32>() < m * 0.03 {
            p.tipo = rng.gen_range(0..APENDICES.len() as u8);
        }
    }
    if rng.r#gen::<f32>() < m * 0.04 && g.partes.len() < 12 {
        if !g.partes.is_empty() && rng.r#gen::<f32>() < 0.7 {
            // duplicación: una copia de un apéndice existente, en otra posición
            let mut c = g.partes[rng.gen_range(0..g.partes.len())].clone();
            c.pos = rng.r#gen::<f32>();
            g.partes.push(c);
        } else {
            g.partes.push(Parte { tipo: rng.gen_range(0..APENDICES.len() as u8), tam: 0.05 + rng.r#gen::<f32>() * 0.1, pos: rng.r#gen::<f32>() });
        }
    }
    if rng.r#gen::<f32>() < m * 0.04 && !g.partes.is_empty() {
        let k = rng.gen_range(0..g.partes.len());
        g.partes.remove(k);
    }
    // cerebro: pesos, conexiones nuevas, neuronas nuevas
    for c in g.conexiones.iter_mut() {
        if rng.r#gen::<f32>() < m {
            c.peso = (c.peso + (rng.r#gen::<f32>() - 0.5) * 1.0).clamp(-6.0, 6.0);
        }
        if rng.r#gen::<f32>() < m * 0.05 {
            c.activa = !c.activa;
        }
    }
    let total = g.total_neuronas();
    if rng.r#gen::<f32>() < m * 0.4 && g.conexiones.len() < 100_000 {
        let de = rng.gen_range(0..total) as u16;
        let a = rng.gen_range(NE..total) as u16;
        *innov += 1;
        g.conexiones.push(Conexion { de, a, peso: (rng.r#gen::<f32>() - 0.5) * 2.0, activa: true, innov: *innov });
    }
    if rng.r#gen::<f32>() < m * 0.15 && !g.conexiones.is_empty() && total < 10_000 {
        // una neurona nueva parte una conexión existente en dos (L146)
        let k = rng.gen_range(0..g.conexiones.len());
        let nueva = total as u16;
        g.neuronas += 1;
        g.conexiones[k].activa = false;
        let (de, a, p) = (g.conexiones[k].de, g.conexiones[k].a, g.conexiones[k].peso);
        *innov += 1;
        g.conexiones.push(Conexion { de, a: nueva, peso: 1.0, activa: true, innov: *innov });
        *innov += 1;
        g.conexiones.push(Conexion { de: nueva, a, peso: p, activa: true, innov: *innov });
    }
}

/// Recombinación sexual: genes numéricos de uno u otro padre; conexiones alineadas por su número de origen.
pub fn recombinar(a: &GenAnimal, b: &GenAnimal, rng: &mut ChaCha8Rng) -> GenAnimal {
    let mut h = a.clone();
    let e = |x: &mut f32, y: f32, rng: &mut ChaCha8Rng| {
        if rng.r#gen::<bool>() {
            *x = y
        }
    };
    e(&mut h.tamano, b.tamano, rng);
    e(&mut h.t_opt, b.t_opt, rng);
    e(&mut h.t_ancho, b.t_ancho, rng);
    e(&mut h.marino, b.marino, rng);
    e(&mut h.terrestre, b.terrestre, rng);
    e(&mut h.uv, b.uv, rng);
    e(&mut h.musculo, b.musculo, rng);
    e(&mut h.olfato, b.olfato, rng);
    e(&mut h.dig_algas, b.dig_algas, rng);
    e(&mut h.dig_restos, b.dig_restos, rng);
    e(&mut h.dig_carne, b.dig_carne, rng);
    e(&mut h.arma, b.arma, rng);
    e(&mut h.coraza, b.coraza, rng);
    e(&mut h.reparacion, b.reparacion, rng);
    e(&mut h.regeneracion, b.regeneracion, rng);
    e(&mut h.sexual, b.sexual, rng);
    e(&mut h.madurez, b.madurez, rng);
    e(&mut h.cria, b.cria, rng);
    e(&mut h.mutacion, b.mutacion, rng);
    e(&mut h.aprendizaje, b.aprendizaje, rng);
    e(&mut h.dioico, b.dioico, rng);
    e(&mut h.oviparo, b.oviparo, rng);
    e(&mut h.cuidado, b.cuidado, rng);
    for k in 0..h.rasgo.len() {
        e(&mut h.rasgo[k], b.rasgo[k], rng);
    }
    // el sexo baraja los genes inmunes: por eso ayuda contra los patógenos (Reina Roja)
    for k in 0..4 {
        if rng.r#gen::<bool>() {
            h.inmune[k] = b.inmune[k];
        }
    }
    if rng.r#gen::<bool>() {
        h.partes = b.partes.clone();
    }
    if rng.r#gen::<bool>() {
        h.color = b.color;
    }
    // conexiones compartidas: peso de cualquiera de los dos; las propias de a se mantienen
    let mut idx: Vec<(u32, usize)> = b.conexiones.iter().enumerate().map(|(i, c)| (c.innov, i)).collect();
    idx.sort_unstable();
    for c in h.conexiones.iter_mut() {
        if let Ok(p) = idx.binary_search_by_key(&c.innov, |x| x.0) {
            if rng.r#gen::<bool>() {
                c.peso = b.conexiones[idx[p].1].peso;
            }
        }
    }
    h
}

impl Animal {
    pub fn masa(&self) -> f32 {
        (self.cuerpo + self.reserva) as f32
    }
    /// largo actual: el cuerpo plano crece como el cuadrado del largo
    pub fn largo(&self) -> f32 {
        (self.cuerpo as f32 / CUERPO_UNIDAD).sqrt().max(0.3)
    }
    pub fn adulto(&self) -> i64 {
        (self.g.tamano * self.g.tamano * CUERPO_UNIDAD) as i64
    }
}

/// Fósforo en el cuerpo de un animal de 1 unidad de largo.
pub const CUERPO_UNIDAD: f32 = 100.0;

pub struct Vecindario {
    pub cabeza: Vec<i32>,
    pub siguiente: Vec<i32>,
    pub usadas: Vec<usize>,
}

impl Mundo {
    pub fn celda_de(&self, x: f32, y: f32) -> usize {
        let cx = ((x / ANCHO_CELDA).floor() as i64).rem_euclid(self.mapa.ancho as i64) as usize;
        let cy = ((y / ALTO_CELDA).floor() as i64).clamp(0, self.mapa.alto as i64 - 1) as usize;
        cy * self.mapa.ancho + cx
    }

    fn biomasa_celda(&self, i: usize) -> i64 {
        self.linajes[i].iter().map(|l| l.bio).sum()
    }

    /// A2: 1.000 platelmintos en 10 zonas costeras marinas de distintas latitudes.
    pub fn sembrar_platelmintos(&mut self, cantidad: usize, zonas: usize) {
        let mut costas: Vec<usize> = (0..self.temp.len()).filter(|&i| self.mapa.es_costa[i] && !self.hielo[i]).collect();
        costas.sort_by(|&a, &b| self.mapa.latitud_fila[self.mapa.fila(a)].partial_cmp(&self.mapa.latitud_fila[self.mapa.fila(b)]).unwrap());
        // descartar costas polares
        costas.retain(|&i| self.mapa.latitud_fila[self.mapa.fila(i)].to_degrees().abs() < 55.0);
        let base = GenAnimal::ancestral(&mut self.innovacion);
        let n_cuerpo = CUERPO_UNIDAD as i64;
        for z in 0..zonas {
            let i = costas[(z * costas.len() / zonas + costas.len() / (2 * zonas)).min(costas.len() - 1)];
            let cx = (i % self.mapa.ancho) as f32 * ANCHO_CELDA + ANCHO_CELDA / 2.0;
            let cy = self.mapa.fila(i) as f32 * ALTO_CELDA + ALTO_CELDA / 2.0;
            for _ in 0..cantidad / zonas {
                // la materia de cada platelminto sale del fósforo disuelto del mar (A3)
                let total = n_cuerpo + n_cuerpo / 2;
                let celda = self.celda_de(cx, cy);
                let tomar_p = total.min(self.p_disp[celda]);
                let faltan = total - tomar_p;
                self.p_disp[celda] -= tomar_p;
                // si el agua no alcanza, se toma del fondo de esa celda
                self.p_prof[celda] -= faltan;
                let n_total = total * N_POR_P;
                let de_disp = n_total.min(self.n_disp[celda]);
                self.n_disp[celda] -= de_disp;
                self.n_prof[celda] -= n_total - de_disp;
                self.co2 -= total * C_POR_P;
                self.o2 += total * C_POR_P;
                let mut g = base.clone();
                let innov = &mut self.innovacion;
                mutar(&mut g, &mut self.rng, innov);
                let id = self.proximo_animal;
                self.proximo_animal += 1;
                let ang = self.rng.r#gen::<f32>() * 6.283;
                let r = self.rng.r#gen::<f32>() * ANCHO_CELDA * 1.5;
                self.animales.push(Animal {
                    id,
                    madre: u64::MAX,
                    nacido: self.dia,
                    x: (cx + ang.cos() * r).rem_euclid(self.mapa.ancho as f32 * ANCHO_CELDA),
                    y: (cy + ang.sin() * r).clamp(1.0, self.mapa.alto as f32 * ALTO_CELDA - 1.0),
                    dir: self.rng.r#gen::<f32>() * 6.283,
                    cuerpo: n_cuerpo,
                    reserva: n_cuerpo / 2,
                    gasto: 0.0,
                    desgaste: 0.0,
                    heridas: 0.0,
                    dolor: 0.0,
                    actividad: vec![0.0; g.total_neuronas()],
                    plastico: Vec::new(),
                    memoria_inmune: Vec::new(),
                    senal: 0.0,
                    sexo: 0,
                    huevo: 0,
                    g,
                    generacion: 0,
                    hijos: 0,
                    accion: 0,
                    objeto: 0,
                    infeccion: 0,
                });
            }
        }
    }

    /// Un día completo de vida animal: 600 ticks de comportamiento y una liquidación diaria.
    pub fn paso_animales(&mut self, q_filas: &[f64]) {
        if self.animales.is_empty() {
            return;
        }
        let n_celdas = self.temp.len();
        let mut vec = Vecindario { cabeza: vec![-1; n_celdas], siguiente: Vec::new(), usadas: Vec::new() };
        let ancho_mundo = self.mapa.ancho as f32 * ANCHO_CELDA;
        let alto_mundo = self.mapa.alto as f32 * ALTO_CELDA;
        let tpd = self.acta.ticks_por_dia;
        let mut buf: Vec<f32> = Vec::new();
        let mut orden: Vec<usize> = Vec::new();
        for t in 0..tpd {
            // índice espacial: lista enlazada por celda
            for &c in &vec.usadas {
                vec.cabeza[c] = -1;
            }
            vec.usadas.clear();
            vec.siguiente.clear();
            vec.siguiente.resize(self.animales.len(), -1);
            for (k, a) in self.animales.iter().enumerate() {
                let c = self.celda_de(a.x, a.y);
                if vec.cabeza[c] == -1 {
                    vec.usadas.push(c);
                }
                vec.siguiente[k] = vec.cabeza[c];
                vec.cabeza[c] = k as i32;
            }
            // orden de procesamiento al azar en cada tick (L476)
            orden.clear();
            orden.extend(0..self.animales.len());
            orden.shuffle(&mut self.rng);
            let fase_dia = (t as f32 / tpd as f32) * 6.283;
            let mut ataques: Vec<(usize, usize)> = Vec::new();
            let mut parejas: Vec<(usize, usize)> = Vec::new();
            for &k in &orden {
                if self.animales[k].cuerpo <= 0 || self.animales[k].huevo > 0 {
                    continue;
                }
                let tick_global = self.tick + t;
                let ritmo = self.animales[k].g.ritmo.max(1) as u64;
                let piensa = (tick_global + self.animales[k].id) % ritmo == 0;
                let (x, y, dir) = (self.animales[k].x, self.animales[k].y, self.animales[k].dir);
                let celda = self.celda_de(x, y);
                // vecino más cercano en contacto (3x3 celdas: sin costuras en los bordes, L478)
                let largo = self.animales[k].largo();
                let mut otro: Option<(usize, f32)> = None;
                // el más cercano a la vista: (índice, distancia, dx, dy). Sin el gen de vista, no se ve a nadie (L161).
                let mut visto: Option<(usize, f32, f32, f32)> = None;
                // la señal más fuerte que llega de los vecinos: se debilita con la distancia
                let mut oido = 0.0f32;
                let rango_vista = self.animales[k].g.rasgo[VISTA] * 10.0;
                let (cx, cy) = (celda % self.mapa.ancho, celda / self.mapa.ancho);
                // el contacto solo se percibe en los ticks en que el cerebro se actualiza (L426)
                for dy in if piensa { -1i64..=1 } else { 1i64..=0 } {
                    let yy = cy as i64 + dy;
                    if yy < 0 || yy >= self.mapa.alto as i64 {
                        continue;
                    }
                    for dx in -1i64..=1 {
                        let xx = (cx as i64 + dx).rem_euclid(self.mapa.ancho as i64) as usize;
                        let mut j = vec.cabeza[yy as usize * self.mapa.ancho + xx];
                        while j >= 0 {
                            let ju = j as usize;
                            if ju != k && self.animales[ju].cuerpo > 0 {
                                let mut ddx = self.animales[ju].x - x;
                                if ddx > ancho_mundo / 2.0 {
                                    ddx -= ancho_mundo;
                                } else if ddx < -ancho_mundo / 2.0 {
                                    ddx += ancho_mundo;
                                }
                                let ddy = self.animales[ju].y - y;
                                let dist = (ddx * ddx + ddy * ddy).sqrt();
                                let sj = self.animales[ju].senal;
                                if sj > 0.0 {
                                    oido = oido.max(sj / (1.0 + dist * 0.2));
                                }
                                let alcance = (largo + self.animales[ju].largo()) * 0.6 + 0.5;
                                if dist < alcance && otro.map_or(true, |(_, d)| dist < d) {
                                    otro = Some((ju, dist));
                                }
                                // el camuflaje acorta la distancia a la que te ven; la luz propia la alarga
                                let gj = &self.animales[ju].g;
                                let visible = rango_vista * (1.0 - 0.8 * gj.rasgo[CAMUFLAJE]) * (1.0 + 1.5 * gj.rasgo[LUZ]);
                                if dist < visible && visto.map_or(true, |v| dist < v.1) {
                                    visto = Some((ju, dist, ddx, ddy));
                                }
                            }
                            j = vec.siguiente[ju];
                        }
                    }
                }
                // contagio por contacto (L227): depende de cuánto se parecen los genes inmunes a la cepa
                if let Some((j, _)) = otro {
                    let (ia, ij) = (self.animales[k].infeccion, self.animales[j].infeccion);
                    if (ia == 0) != (ij == 0) {
                        let (cepa, sano) = if ia > 0 { (ia, j) } else { (ij, k) };
                        let c = self.cepas[cepa as usize - 1].clone();
                        let s = susceptibilidad(&self.animales[sano].g.inmune, &c.firma);
                        let recuerda = self.animales[sano].memoria_inmune.contains(&c.firma);
                        if s > 0.0 && !recuerda && self.rng.r#gen::<f32>() < c.transmision * s * 0.25 {
                            let mut nueva = cepa;
                            // los patógenos mutan mucho más rápido que los animales (L228)
                            if self.cepas.len() < 60_000 && self.rng.r#gen::<f32>() < 0.01 {
                                let mut m = c.clone();
                                let pos = self.rng.gen_range(0..4);
                                m.firma[pos] = self.rng.gen_range(0..4);
                                m.virulencia = (m.virulencia + (self.rng.r#gen::<f32>() - 0.5) * 0.1).clamp(0.01, 0.6);
                                m.transmision = (m.transmision + (self.rng.r#gen::<f32>() - 0.5) * 0.1).clamp(0.05, 1.0);
                                self.cepas.push(m);
                                nueva = self.cepas.len() as u16;
                            }
                            self.animales[sano].infeccion = nueva;
                            self.contadores.contagios += 1;
                        }
                    }
                }
                // cuidado de las crías: al tocar a una cría propia que aún crece, le pasa parte de su alimento
                if let Some((j, _)) = otro {
                    let a = &self.animales[k];
                    if a.g.cuidado > 0.05 && self.animales[j].madre == a.id && self.animales[j].huevo == 0 && a.reserva > a.cuerpo / 4 {
                        let cria = &self.animales[j];
                        if (cria.cuerpo as f32) < cria.adulto() as f32 * cria.g.madurez {
                            let quiere = a.reserva as f64 * a.g.cuidado as f64 * 0.01;
                            let tope = a.reserva;
                            let da = crate::mundo::redondear_pub(quiere, &mut self.rng).min(tope);
                            if da > 0 {
                                self.animales[k].reserva -= da;
                                self.animales[j].reserva += da;
                                self.contadores.crias_alimentadas += 1;
                            }
                        }
                    }
                }
                if piensa {
                    let a = &self.animales[k];
                    let olf = a.g.olfato * ANCHO_CELDA;
                    let punto = |ang: f32| -> usize {
                        let px = (x + (dir + ang).cos() * olf).rem_euclid(ancho_mundo);
                        let py = (y + (dir + ang).sin() * olf).clamp(0.0, alto_mundo - 0.01);
                        self.celda_de(px, py)
                    };
                    let olor = |c: usize| -> f32 {
                        let mut v = self.biomasa_celda(c) as f32 * a.g.dig_algas + self.org[c] as f32 * a.g.dig_restos;
                        if a.g.dig_carne > 0.2 {
                            let mut j = vec.cabeza[c];
                            while j >= 0 {
                                v += self.animales[j as usize].cuerpo as f32 * a.g.dig_carne;
                                j = vec.siguiente[j as usize];
                            }
                        }
                        (1.0 + v / 50.0).ln()
                    };
                    let (oi, od) = (olor(punto(-0.5)), olor(punto(0.5)));
                    let lon = x / ancho_mundo * 6.283;
                    let luz = (q_filas[self.mapa.fila(celda)] as f32 / 400.0) * (fase_dia + lon).sin().max(0.0);
                    let tl = self.temp_local(celda) as f32;
                    let mut ent = [0f32; NE];
                    ent[0] = 1.0;
                    ent[1] = oi;
                    ent[2] = od;
                    ent[3] = luz;
                    ent[4] = (a.reserva as f32 / a.cuerpo.max(1) as f32).min(2.0);
                    ent[5] = a.dolor;
                    ent[9] = ((tick_global as f32) * 0.05).sin();
                    ent[8] = (tl - a.g.t_opt) / 10.0;
                    let adelante = punto(0.0);
                    let seco = !(self.mapa.es_oceano[adelante] || self.agua[adelante] > 3_000);
                    ent[12] = if seco { 1.0 - a.g.terrestre } else { 0.0 };
                    ent[13] = if a.objeto > 0 { 1.0 } else { 0.0 };
                    ent[14] = if self.mapa.rocas[celda].iter().any(|&r| r > 0) { 1.0 } else { 0.0 };
                    // estómago: qué tan llenas están las reservas respecto de lo que caben
                    ent[10] = (a.reserva as f32 / (a.cuerpo.max(1) as f32 * (0.6 + a.g.rasgo[GRASA] * 2.4))).min(1.5);
                    if let Some((_, dist, vx, vy)) = visto {
                        let ang = vy.atan2(vx) - dir;
                        ent[15] = ang.sin();
                        ent[16] = 1.0 - (dist / rango_vista.max(0.1)).min(1.0);
                    }
                    if otro.is_some() {
                        ent[6] = 1.0;
                    }
                    ent[17] = oido;
                    if let Some(j) = otro.map(|o| o.0).or(visto.map(|v| v.0)) {
                        let (sa, sj) = (a.sexo, self.animales[j].sexo);
                        let compatible = self.animales[j].huevo == 0 && (sa == 0 || sj == 0 || sa != sj);
                        ent[18] = if compatible { 1.0 } else { 0.0 };
                    }
                    if let Some(j) = otro.map(|o| o.0).or(visto.map(|v| v.0)) {
                        ent[7] = (self.animales[j].masa() / a.masa().max(1.0)).min(4.0);
                        let dc = (0..3).map(|q| (a.g.color[q] as f32 - self.animales[j].g.color[q] as f32).abs()).sum::<f32>();
                        ent[11] = 1.0 - (dc / 300.0).min(1.0);
                    }
                    let energia_antes = ent[4];
                    let a = &mut self.animales[k];
                    let total = a.g.total_neuronas();
                    if a.actividad.len() != total {
                        a.actividad.resize(total, 0.0);
                    }
                    buf.clear();
                    buf.resize(total, 0.0);
                    let nueva = &mut buf;
                    nueva[..NE].copy_from_slice(&ent);
                    let aprende = a.g.aprendizaje > 0.0;
                    if aprende && a.plastico.len() != a.g.conexiones.len() {
                        a.plastico.resize(a.g.conexiones.len(), 0.0);
                    }
                    for (q, c) in a.g.conexiones.iter().enumerate() {
                        if c.activa {
                            let peso = if aprende { (c.peso + a.plastico[q]).clamp(-6.0, 6.0) } else { c.peso };
                            nueva[c.a as usize] += a.actividad[c.de as usize] * peso;
                        }
                    }
                    for v in nueva.iter_mut().skip(NE) {
                        *v = v.tanh();
                    }
                    for v in nueva.iter_mut().take(NE) {
                        *v = v.clamp(-4.0, 4.0);
                    }
                    // aprendizaje hebbiano modulado por el cambio de energía (L148)
                    // Lo aprendido se guarda aparte del genoma: sirve al animal mientras vive y no pasa a sus crías.
                    if aprende {
                        let premio = (energia_antes - a.actividad[4]).clamp(-1.0, 1.0) - a.dolor * 0.5;
                        let eta = a.g.aprendizaje * premio * 0.01;
                        if eta != 0.0 {
                            let act = &a.actividad;
                            for (q, c) in a.g.conexiones.iter().enumerate() {
                                if c.activa {
                                    a.plastico[q] = (a.plastico[q] + eta * act[c.de as usize] * nueva[c.a as usize]).clamp(-3.0, 3.0);
                                }
                            }
                        }
                    }
                    std::mem::swap(&mut a.actividad, nueva);
                    // costo del cerebro: cada neurona y conexión cuesta, aunque no se active (L467)
                    a.gasto += (total as f64 * 2e-5 + a.g.conexiones.len() as f64 * 4e-6) * ritmo as f64;
                }
                // acciones según la última actividad del cerebro
                let a = &mut self.animales[k];
                let s = |i: usize| a.actividad[NE + i];
                let avanzar = sigmoide(s(0) * 2.0);
                let girar = s(1);
                let comer = s(2) > 0.0;
                let aparear = s(3) > 0.0;
                let atacar = s(4) > 0.3;
                let largo = a.largo();
                let tomar = s(5) > 0.3;
                let soltar = s(6) > 0.3;
                let senal = s(7).max(0.0);
                a.senal = senal;
                // aletas ayudan en el agua, patas en tierra; sin patas, fuera del agua apenas se avanza
                let en_agua = self.mapa.es_oceano[celda] || self.agua[celda] > 3_000;
                let impulso = if en_agua { 1.0 + 0.8 * a.g.apendice(0).min(1.0) } else { 0.25 + 1.5 * a.g.apendice(1).min(1.0) };
                let lastre = 1.0 + a.g.coraza + a.g.rasgo[ESPINAS] * 0.3 + if a.objeto > 0 { 0.3 } else { 0.0 };
                // letargo: con las reservas casi vacías, el animal se aquieta para gastar menos (L215)
                let dormido = a.g.rasgo[LETARGO] > 0.05 && a.reserva * 20 < a.cuerpo;
                let avanzar = if dormido { avanzar * (1.0 - a.g.rasgo[LETARGO]) } else { avanzar };
                let vel = avanzar * a.g.musculo * 0.6 * largo.sqrt() * impulso / lastre;
                a.dir = (a.dir + girar * 0.3).rem_euclid(6.283);
                let nx = (a.x + a.dir.cos() * vel).rem_euclid(ancho_mundo);
                let ny = a.y + a.dir.sin() * vel;
                if ny < 0.5 || ny > alto_mundo - 0.5 {
                    a.dir = -a.dir;
                } else {
                    a.x = nx;
                    a.y = ny;
                }
                let masa = a.masa() as f64;
                a.gasto += masa * (vel as f64 * vel as f64) * 2e-5;
                if comer {
                    a.gasto += masa * 1e-6;
                }
                // señalar cuesta energía (L12)
                a.gasto += masa * senal as f64 * 4e-6;
                if atacar {
                    a.gasto += masa * 2e-5 * (1.0 + a.g.arma as f64);
                }
                // tomar y soltar objetos: solo con brazos (L179, L397). Nadie sabe para qué sirven (L251).
                if tomar && a.objeto == 0 && a.g.apendice(2) > 0.1 {
                    a.gasto += masa * 1e-5;
                    let rocas = &mut self.mapa.rocas[celda];
                    if let Some(tipo) = (0..6).find(|&r| rocas[(r + a.id as usize) % 6] > 0).map(|r| (r + a.id as usize) % 6) {
                        rocas[tipo] -= 1;
                        a.objeto = tipo as u8 + 1;
                        self.contadores.objetos_tomados += 1;
                        self.ultimo_objeto = Some(celda);
                    }
                } else if soltar && a.objeto > 0 {
                    self.mapa.rocas[celda][a.objeto as usize - 1] += 1;
                    a.objeto = 0;
                }
                if a.objeto > 0 {
                    a.accion |= 128;
                    a.gasto += masa * 4e-6; // cargar cuesta (L250)
                }
                if let Some((j, _)) = otro {
                    if atacar && a.g.arma + a.g.apendice(3) * 0.5 + a.g.musculo > 0.35 {
                        ataques.push((k, j));
                        a.accion |= 2;
                    }
                    if aparear && a.g.sexual > 0.05 {
                        parejas.push((k, j));
                    }
                }
                let filtra = if en_agua { self.animales[k].g.rasgo[FILTRO] } else { 0.0 };
                if comer || filtra > 0.05 {
                    self.comer(k, celda, comer, filtra);
                }
            }
            for (k, j) in ataques {
                self.resolver_ataque(k, j);
            }
            for (k, j) in parejas {
                self.intentar_apareamiento(k, j);
            }
            self.soltar_objetos_de_muertos();
            self.animales.retain(|a| a.cuerpo > 0);
            if self.grabacion.as_ref().is_some_and(|g| t % g.cada == 0) {
                self.registrar_escenas();
            }
        }
        self.liquidar_dia(q_filas);
    }

    /// `muerde`: el cerebro activó comer. `filtra`: además cuela comida del agua al pasar (sin decidirlo).
    fn comer(&mut self, k: usize, celda: usize, muerde: bool, filtra: f32) {
        let (cap, ef_alga, ef_resto) = {
            let a = &self.animales[k];
            // L447: con el estómago lleno no se come más
            // la grasa define cuánta reserva cabe (ancestro: una vez su cuerpo)
            if a.reserva as f32 >= a.cuerpo as f32 * (0.6 + a.g.rasgo[GRASA] * 2.4) {
                return;
            }
            let cap = (a.cuerpo as f64 * 0.0003).max(0.02) * (if muerde { 1.0 + a.g.apendice(4) as f64 } else { 0.0 } + filtra as f64 * 0.6);
            let reparto = (1.2 / (a.g.dig_algas + a.g.dig_restos + a.g.dig_carne).max(1.2)) as f64;
            (cap, a.g.dig_algas as f64 * reparto, a.g.dig_restos as f64 * reparto)
        };
        // Respuesta funcional de Holling tipo II: cuando la comida escasea cuesta más encontrarla,
        // así que el consumo baja y el alimento nunca se agota por completo.
        const K_BUSQUEDA: f64 = 400.0;
        let comida = self.linajes[celda].iter().map(|l| l.bio).max().unwrap_or(0) as f64 * ef_alga.min(1.0).ceil()
            + self.org[celda] as f64 * if ef_resto > 0.05 { 1.0 } else { 0.0 };
        let mut bocado = crate::mundo::redondear_pub(cap * comida / (comida + K_BUSQUEDA), &mut self.rng);
        if bocado == 0 {
            return;
        }
        // primero algas (el linaje con más biomasa), luego restos orgánicos
        if ef_alga > 0.05 {
            if let Some(l) = self.linajes[celda].iter_mut().max_by_key(|l| l.bio) {
                let tomado = bocado.min(l.bio);
                l.bio -= tomado;
                bocado -= tomado;
                // la madera se digiere mal: gran parte sale como heces
                let digerible = 1.0 - 0.7 * l.g.lenoso as f64;
                let absorbido = crate::mundo::redondear_pub(tomado as f64 * ef_alga * digerible, &mut self.rng).min(tomado);
                self.animales[k].reserva += absorbido;
                self.animales[k].accion |= 1;
                self.org[celda] += tomado - absorbido; // heces (L219)
            }
        }
        if bocado > 0 && ef_resto > 0.05 && self.org[celda] > 0 {
            let tomado = bocado.min(self.org[celda]);
            self.org[celda] -= tomado;
            let absorbido = crate::mundo::redondear_pub(tomado as f64 * ef_resto, &mut self.rng).min(tomado);
            self.animales[k].reserva += absorbido;
            self.org[celda] += tomado - absorbido;
        }
    }

    fn resolver_ataque(&mut self, k: usize, j: usize) {
        if self.animales[k].cuerpo <= 0 || self.animales[j].cuerpo <= 0 {
            return;
        }
        // un objeto duro en un brazo golpea más fuerte (L242); el pedernal, más todavía (L241)
        let at = &self.animales[k];
        let herramienta = match at.objeto {
            0 => 1.0,
            1 => 2.2,
            _ => 1.6,
        };
        if at.objeto > 0 {
            self.contadores.golpes_con_objeto += 1;
            self.animales[k].accion |= 64;
        }
        let at = &self.animales[k];
        let fuerza = at.masa() * (0.2 + at.g.arma + at.g.apendice(3) * 0.5) * at.g.musculo * herramienta;
        let defensa = self.animales[j].masa() * (0.3 + self.animales[j].g.coraza);
        // el aguijón inyecta veneno: daña aunque haya coraza
        let dano = (fuerza / defensa.max(1.0)) * 0.05 + self.animales[k].g.rasgo[AGUIJON] * 0.06 * (1.0 - self.animales[j].g.rasgo[ANTIVENENO]);
        // las espinas de la presa hieren a quien la muerde
        let pinchazo = self.animales[j].g.rasgo[ESPINAS] * 0.04 / (1.0 + self.animales[k].g.coraza);
        if pinchazo > 0.002 {
            self.animales[k].heridas += pinchazo;
            self.animales[k].accion |= 8;
            self.contadores.pinchados += 1;
        }
        let veneno_presa = self.animales[j].g.rasgo[VENENO];
        let celda = self.celda_de(self.animales[j].x, self.animales[j].y);
        let presa = &mut self.animales[j];
        presa.heridas += dano;
        presa.accion |= 8;
        presa.dolor = (presa.dolor + dano * 5.0).min(1.0);
        if presa.heridas >= 1.0 {
            // muere: el atacante come lo que le cabe, el resto queda como cadáver (L218)
            let total = presa.cuerpo + presa.reserva;
            presa.cuerpo = 0;
            presa.reserva = 0;
            self.contadores.muertes[2] += 1;
            self.contadores.presas_cazadas += 1;
            let gk = &self.animales[k].g;
            let ef = (gk.dig_carne * 1.2 / (gk.dig_algas + gk.dig_restos + gk.dig_carne).max(1.2)) as f64;
            let cabe = ((self.animales[k].cuerpo as f64) * 0.5) as i64;
            let comido = total.min(cabe);
            let absorbido = crate::mundo::redondear_pub(comido as f64 * ef, &mut self.rng).min(comido);
            self.animales[k].reserva += absorbido;
            self.org[celda] += total - absorbido;
            // comerse a un animal venenoso enferma, salvo que se tenga resistencia
            let intox = veneno_presa * (1.0 - self.animales[k].g.rasgo[ANTIVENENO]) * 0.9;
            if intox > 0.15 && comido > 0 {
                self.animales[k].heridas += intox;
                self.contadores.envenenados += 1;
            }
            self.ultima_caza = Some((self.animales[k].id, celda, self.animales[k].g.dig_carne));
        }
    }

    fn intentar_apareamiento(&mut self, k: usize, j: usize) {
        if self.animales[k].cuerpo <= 0 || self.animales[j].cuerpo <= 0 || k == j {
            return;
        }
        // solo si ambos quieren: el otro también debe estar intentando aparearse con alguien
        let quiere_j = self.animales[j].actividad.get(NE + 3).copied().unwrap_or(0.0) > 0.0;
        if !quiere_j || self.animales[j].huevo > 0 {
            return;
        }
        // con sexos separados: quien gesta debe ser hembra o hermafrodita; quien fecunda, macho o hermafrodita
        if self.animales[k].sexo == 2 || self.animales[j].sexo == 1 {
            return;
        }
        self.animales[k].accion |= 4;
        self.animales[j].accion |= 4;
        let gasto = self.animales[k].masa() as f64 * 0.002;
        self.animales[k].gasto += gasto;
        let dist = self.animales[k].g.distancia(&self.animales[j].g);
        if dist > self.acta.distancia_reproductiva as f32 {
            self.contadores.apareamientos_esteriles += 1;
            return;
        }
        // hermafroditas: el individuo k queda fecundado y produce una cría si tiene reservas
        let madre = &self.animales[k];
        let costo_cria = ((madre.adulto() as f32 * madre.g.cria) as i64).max(10);
        let madura = madre.cuerpo as f32 >= madre.adulto() as f32 * madre.g.madurez;
        if !madura || madre.reserva < costo_cria + costo_cria / 4 {
            return;
        }
        let mut g = recombinar(&self.animales[k].g, &self.animales[j].g, &mut self.rng);
        mutar(&mut g, &mut self.rng, &mut self.innovacion);
        let generacion = self.animales[k].generacion.max(self.animales[j].generacion) + 1;
        self.nacer(k, g, costo_cria, generacion, true);
    }

    /// Una cría nace del cuerpo de su madre: la materia sale de sus reservas (L418, L459).
    fn nacer(&mut self, k: usize, g: GenAnimal, costo: i64, generacion: u32, sexual: bool) {
        // poner un huevo cuesta menos que gestar una cría viva, pero el huevo queda indefenso
        let pone_huevo = sexual && self.animales[k].g.oviparo > 0.5;
        let extra = if pone_huevo { costo / 10 } else { costo / 4 };
        let sexo = if g.dioico > 0.5 { 1 + (self.rng.r#gen::<f32>() < 0.5) as u8 } else { 0 };
        let incubacion = if pone_huevo { ((3.0 + 12.0 * g.cria * g.tamano) as u16).clamp(2, 40) } else { 0 };
        let celda = self.celda_de(self.animales[k].x, self.animales[k].y);
        self.animales[k].reserva -= costo + extra;
        self.respirar(celda, extra);
        let id = self.proximo_animal;
        self.proximo_animal += 1;
        let m = &self.animales[k];
        let cria = Animal {
            id,
            madre: m.id,
            nacido: self.dia,
            x: m.x,
            y: m.y,
            dir: self.rng.r#gen::<f32>() * 6.283,
            cuerpo: costo,
            reserva: 0,
            gasto: 0.0,
            desgaste: 0.0,
            heridas: 0.0,
            dolor: 0.0,
            actividad: vec![0.0; g.total_neuronas()],
            plastico: Vec::new(),
            memoria_inmune: Vec::new(),
            senal: 0.0,
            sexo,
            huevo: incubacion,
            g,
            generacion,
            hijos: 0,
                    accion: 0,
                    objeto: 0,
                    infeccion: 0,
        };
        self.animales[k].hijos += 1;
        self.animales[k].accion |= 16;
        if pone_huevo {
            self.contadores.huevos_puestos += 1;
        }
        if sexual {
            self.contadores.nacimientos_sexuales += 1;
        } else {
            self.contadores.nacimientos_fision += 1;
        }
        self.max_generacion = self.max_generacion.max(generacion);
        self.animales.push(cria);
    }

    /// Respiración: materia orgánica vuelve a nutrientes disueltos y CO2.
    pub(crate) fn respirar(&mut self, celda: usize, p: i64) {
        if p <= 0 {
            return;
        }
        self.p_disp[celda] += p;
        self.n_disp[celda] += p * N_POR_P;
        self.co2 += p * C_POR_P;
        self.o2 -= p * C_POR_P;
    }

    pub(crate) fn morir(&mut self, k: usize, causa: usize) {
        let celda = self.celda_de(self.animales[k].x, self.animales[k].y);
        let a = &mut self.animales[k];
        let total = a.cuerpo + a.reserva;
        a.cuerpo = 0;
        a.reserva = 0;
        self.org[celda] += total;
        self.contadores.muertes[causa] += 1;
    }

    /// Una vez al día: se paga el gasto en materia, se crece, se envejece y se decide la fisión.
    fn liquidar_dia(&mut self, q_filas: &[f64]) {
        let n = self.animales.len();
        for k in 0..n {
            if self.animales[k].cuerpo <= 0 {
                continue;
            }
            let celda = self.celda_de(self.animales[k].x, self.animales[k].y);
            let tl = self.temp_local(celda) as f32;
            let acuatico = self.mapa.es_oceano[celda] || self.agua[celda] > 3_000;
            let salinidad = if self.mapa.es_oceano[celda] { 1.0 } else { 0.0 };
            let expuesto = !acuatico || self.mapa.es_costa[celda];
            if self.animales[k].huevo > 0 {
                // un huevo no come ni se mueve: gasta un poco de su propia materia y espera
                let a = &mut self.animales[k];
                let dt = ((tl - a.g.t_opt) / a.g.t_ancho).abs();
                let mut dano = if dt > 1.5 { (dt - 1.5) * 0.15 } else { 0.0 };
                if !acuatico {
                    dano += (1.0 - a.g.terrestre) * 0.5;
                }
                a.heridas += dano;
                let q10h = 2f64.powf(((tl - 20.0) / 10.0) as f64).clamp(0.2, 4.0);
                let gasto = crate::mundo::redondear_pub(0.01 * (a.cuerpo as f64).powf(0.75) * q10h, &mut self.rng).min(self.animales[k].cuerpo);
                self.animales[k].cuerpo -= gasto;
                self.respirar(celda, gasto);
                let a = &mut self.animales[k];
                if a.heridas >= 1.0 {
                    self.morir(k, if acuatico { 4 } else { 5 });
                } else if a.cuerpo < 4 {
                    self.morir(k, 0);
                } else if dt <= 1.5 {
                    a.huevo -= 1;
                    if a.huevo == 0 {
                        a.nacido = self.dia;
                        self.contadores.huevos_eclosionados += 1;
                    }
                }
                continue;
            }
            let ozono = self.ozono as f32;
            let o2_aire = self.o2_frac() as f32;
            let a = &mut self.animales[k];
            // metabolismo basal: Kleiber, sangre fría con Q10 (L110)
            let masa = a.masa() as f64;
            let q10 = 2f64.powf(((tl - 20.0) / 10.0) as f64).clamp(0.2, 4.0);
            // cada apéndice cuesta mantenerlo (L12, L466)
            let anatomia: f64 = a.g.partes.iter().map(|p| 0.02 + p.tam as f64 * 0.25).sum();
            // cada rasgo cuesta mantenerlo: nada es gratis (L12)
            let r = &a.g.rasgo;
            let rasgos_costo = (r[VISTA] * 0.25 + r[CAMUFLAJE] * 0.08 + r[VENENO] * 0.25 + r[ANTIVENENO] * 0.1 + r[ESPINAS] * 0.12
                + r[FILTRO] * 0.12 + r[SIMBIONTE] * 0.06 + r[LUZ] * 0.08 + r[LETARGO] * 0.03 + r[AGUIJON] * 0.2) as f64;
            let dormido = r[LETARGO] > 0.05 && a.reserva * 20 < a.cuerpo;
            let ahorro = if dormido { 1.0 - 0.7 * r[LETARGO] as f64 } else { 1.0 };
            // tejidos caros: músculo, coraza, armas, olfato y tolerancia térmica amplia también se pagan cada día
            let tejidos = (a.g.musculo * 0.5 + a.g.coraza * 0.2 + a.g.arma * 0.12 + a.g.olfato * 0.03 + (a.g.t_ancho - 3.0) / 40.0
                + a.g.terrestre * 0.1 + a.g.uv * 0.05 + r[BRANQUIAS] * 0.15 + a.g.aprendizaje * 0.5 + a.g.regeneracion * 0.03
                + a.g.sexual * if a.sexo == 0 { 0.04 } else { 0.015 } + a.g.cuidado * 0.03) as f64;
            let enfermo = if a.infeccion > 0 { 1.3 } else { 1.0 };
            let basal = 0.11 * masa.powf(0.75) * q10 * (1.0 + a.g.reparacion as f64 * 0.5 + anatomia + rasgos_costo + tejidos) * ahorro * enfermo;
            // algas simbiontes (L483): con luz y nutrientes del agua, fabrican alimento dentro del animal
            let simb = r[SIMBIONTE] as f64;
            if simb > 0.02 && acuatico && !self.hielo[celda] {
                let luz = (q_filas[self.mapa.fila(celda)] / 400.0).min(1.0);
                let quiere = simb * luz * (a.cuerpo as f64).powf(0.67) * 0.25;
                let dp = crate::mundo::redondear_pub(quiere, &mut self.rng).min(self.p_disp[celda]).min(self.n_disp[celda] / N_POR_P).max(0);
                if dp > 0 {
                    self.p_disp[celda] -= dp;
                    self.n_disp[celda] -= dp * N_POR_P;
                    self.co2 -= dp * C_POR_P;
                    self.o2 += dp * C_POR_P;
                    self.animales[k].reserva += dp;
                }
            }
            let a = &mut self.animales[k];
            a.gasto += basal;
            // estrés del ambiente
            let dt = ((tl - a.g.t_opt) / a.g.t_ancho).abs();
            let mut dano = 0.0f32;
            let mut causa = 4;
            // respiración (L114, L115): sin branquias el oxígeno entra solo por la piel, y eso limita el tamaño.
            // El agua tibia lleva menos oxígeno; el aire, más.
            let oxigeno = o2_aire / 0.21 * if acuatico { (1.25 - 0.02 * tl).clamp(0.5, 1.3) } else { 1.4 };
            let limite = 2.2 * oxigeno * (1.0 + 6.0 * a.g.rasgo[BRANQUIAS]);
            let largo_real = a.largo();
            if largo_real > limite {
                dano += (largo_real / limite - 1.0) * 0.25;
                causa = 10;
            }
            // enfermedad: la cepa hace daño hasta que el animal la vence o muere
            if a.infeccion > 0 {
                let c = &self.cepas[a.infeccion as usize - 1];
                let s = susceptibilidad(&a.g.inmune, &c.firma);
                dano += c.virulencia * 0.12;
                if c.virulencia > 0.1 {
                    causa = 9;
                }
                if self.rng.r#gen::<f32>() < 0.06 + (1.0 - s) * 0.3 {
                    // la vence y la recuerda (hasta 4 cepas): inmunidad adquirida, que no se hereda
                    let firma = c.firma;
                    a.infeccion = 0;
                    if !a.memoria_inmune.contains(&firma) {
                        if a.memoria_inmune.len() >= 4 {
                            a.memoria_inmune.remove(0);
                        }
                        a.memoria_inmune.push(firma);
                    }
                }
            }
            if dt > 1.5 {
                dano += (dt - 1.5) * 0.15;
            }
            if acuatico {
                let ds = (a.g.marino - salinidad).abs();
                if ds > 0.5 {
                    dano += (ds - 0.5) * 0.3;
                    causa = 7;
                }
            } else {
                dano += (1.0 - a.g.terrestre) * 0.5;
                causa = 5;
            }
            if expuesto {
                let uv = (1.0 - ozono) * (1.0 - a.g.uv) * 0.08;
                if uv > dano * 0.5 {
                    causa = 6;
                }
                dano += uv;
            }
            a.heridas = (a.heridas + dano - a.g.regeneracion * 0.05).max(0.0);
            a.dolor *= 0.5;
            // envejecimiento: daño proporcional a la energía quemada por unidad de masa, con un piso (L420, L470)
            let tasa_masa = (basal / masa.max(1.0)) as f32;
            a.desgaste += tasa_masa * 0.05 * (1.0 - 0.7 * a.g.reparacion) + 0.0002;
            // pagar el gasto con materia entera (L33, L35)
            let gasto = a.gasto;
            a.gasto = 0.0;
            let mut pagar = crate::mundo::redondear_pub(gasto, &mut self.rng);
            let de_reserva = pagar.min(self.animales[k].reserva);
            self.animales[k].reserva -= de_reserva;
            pagar -= de_reserva;
            let de_cuerpo = pagar.min(self.animales[k].cuerpo);
            self.animales[k].cuerpo -= de_cuerpo;
            self.respirar(celda, de_reserva + de_cuerpo);
            let a = &self.animales[k];
            // muerte por hambre, heridas o vejez (curva de Gompertz, L451)
            let minimo = (a.adulto() as f32 * 0.2) as i64;
            if a.cuerpo < minimo.max(4) {
                self.morir(k, 0);
                continue;
            }
            if a.heridas >= 1.0 {
                self.morir(k, if causa == 4 && dano < 0.01 { 3 } else { causa });
                continue;
            }
            let p_vejez = 0.0005 * (a.desgaste * 12.0).exp();
            if self.rng.r#gen::<f32>() < p_vejez {
                self.morir(k, 1);
                continue;
            }
            // crecer: la reserva se convierte en cuerpo (con pérdida)
            let a = &self.animales[k];
            let adulto = a.adulto();
            if a.cuerpo < adulto && a.reserva > a.cuerpo / 5 {
                let crece = (a.reserva - a.cuerpo / 5).min(((adulto - a.cuerpo) as f32 * 0.2) as i64 + 1).min(a.reserva);
                let perdida = crece / 4;
                let a = &mut self.animales[k];
                a.reserva -= crece;
                a.cuerpo += crece - perdida;
                self.respirar(celda, perdida);
            }
            // fisión (L189, L192): se parte en dos si está maduro, bien alimentado y su genoma lo favorece
            let a = &self.animales[k];
            let maduro = a.cuerpo as f32 >= a.adulto() as f32 * a.g.madurez.max(0.5);
            if maduro && a.reserva > a.cuerpo / 3 && self.rng.r#gen::<f32>() < (1.0 - a.g.sexual) * 0.1 {
                let mitad = a.cuerpo / 2;
                let mut g = a.g.clone();
                mutar(&mut g, &mut self.rng, &mut self.innovacion);
                let generacion = a.generacion + 1;
                // la mitad del cuerpo se va con la cría; partirse cuesta un cuarto extra, pagado con la reserva
                self.animales[k].cuerpo -= mitad;
                self.animales[k].reserva += mitad;
                self.nacer(k, g, mitad, generacion, false);
            }
        }
        self.soltar_objetos_de_muertos();
        self.animales.retain(|a| a.cuerpo > 0);
    }

    /// Al morir, lo que un animal llevaba queda en el suelo.
    pub(crate) fn soltar_objetos_de_muertos(&mut self) {
        for k in 0..self.animales.len() {
            if self.animales[k].cuerpo <= 0 && self.animales[k].objeto > 0 {
                let c = self.celda_de(self.animales[k].x, self.animales[k].y);
                self.mapa.rocas[c][self.animales[k].objeto as usize - 1] += 1;
                self.animales[k].objeto = 0;
            }
        }
    }

    /// Una vez al año se olvidan las cepas que ya no infectan a nadie (L432): sin esto la lista
    /// se llenaría y los patógenos dejarían de poder mutar.
    pub fn podar_cepas(&mut self) {
        let mut nuevo_indice = vec![0u16; self.cepas.len() + 1];
        let mut vivas = Vec::new();
        for a in &self.animales {
            let i = a.infeccion as usize;
            if i > 0 && nuevo_indice[i] == 0 {
                vivas.push(self.cepas[i - 1].clone());
                nuevo_indice[i] = vivas.len() as u16;
            }
        }
        // siempre queda al menos una cepa en el ambiente
        if vivas.is_empty() {
            if let Some(c) = self.cepas.last() {
                vivas.push(c.clone());
            }
        }
        for a in self.animales.iter_mut() {
            a.infeccion = nuevo_indice[a.infeccion as usize];
        }
        self.cepas_extintas += (self.cepas.len() - vivas.len()) as u64;
        self.cepas = vivas;
    }

    pub fn materia_animal(&self) -> i64 {
        self.animales.iter().map(|a| a.cuerpo + a.reserva).sum()
    }
}

