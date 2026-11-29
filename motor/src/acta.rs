//! Acta de Creación: todos los parámetros del universo F-01.
//! Se fijan antes del Día 1 y quedan registrados con su huella digital.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Acta {
    pub nombre: String,
    pub semilla: u64,

    // Espacio y tiempo (Cap. 1)
    pub ancho: usize,
    pub alto: usize,
    pub ticks_por_dia: u64,
    pub dias_por_anio: u64,
    pub pasos_clima_por_dia: u64,
    pub inclinacion_eje_grados: f64,
    pub fraccion_oceano: f64,

    // Atmósfera inicial (Cap. 4, A8)
    pub o2_inicial: f64,
    pub co2_inicial_ppm: f64,
    pub ozono_inicial: f64,
    pub aire_total: i64,

    // Clima (balance de energía tipo Budyko-Sellers)
    pub brillo_sol: f64,
    pub olr_a: f64,
    pub olr_b: f64,
    pub transporte_calor: f64,
    pub difusion_local: f64,
    pub capacidad_oceano: f64,
    pub capacidad_tierra: f64,
    pub albedo_normal: f64,
    pub albedo_hielo: f64,

    // Nutrientes (L417: el fósforo y el nitrógeno limitan la vida)
    pub p_profundo_por_celda: i64,
    pub p_superficie_por_celda: i64,
    pub p_roca_por_celda: i64,
    pub p_suelo_por_celda: i64,

    // Productores (Cap. 5)
    pub max_linajes_por_celda: usize,
    pub tasa_mutacion_productores: f64,

    // Animales (A2, L351)
    /// años de prehistoria (solo algas) antes de que aparezcan los platelmintos
    pub anios_prehistoria: u64,
    pub platelmintos: usize,
    pub distancia_reproductiva: f64,

    /// multiplicador de la frecuencia de eventos naturales (0 = sin eventos; perilla de dios)
    pub frecuencia_eventos: f64,
}

impl Default for Acta {
    fn default() -> Self {
        Acta {
            nombre: "F-01".into(),
            semilla: 36,
            ancho: 384,
            alto: 192,
            ticks_por_dia: 600,
            dias_por_anio: 100,
            pasos_clima_por_dia: 4,
            inclinacion_eje_grados: 23.0,
            fraccion_oceano: 0.70,
            o2_inicial: 0.15,
            co2_inicial_ppm: 2000.0,
            ozono_inicial: 0.10,
            aire_total: 100_000_000_000_000,
            brillo_sol: 1.0,
            olr_a: 203.3,
            olr_b: 2.09,
            transporte_calor: 3.8,
            difusion_local: 1.0,
            capacidad_oceano: 5.0,
            capacidad_tierra: 0.3,
            albedo_normal: 0.30,
            albedo_hielo: 0.62,
            p_profundo_por_celda: 200_000,
            p_superficie_por_celda: 2_000,
            p_roca_por_celda: 500_000,
            p_suelo_por_celda: 1_000,
            max_linajes_por_celda: 4,
            tasa_mutacion_productores: 0.01,
            anios_prehistoria: 50,
            // 0 = desactivados mientras se calibran (activar en pruebas con F01_PLATELMINTOS=1000)
            platelmintos: 0,
            distancia_reproductiva: 1.5,
            frecuencia_eventos: 1.0,
        }
    }
}

impl Acta {
    pub fn celdas(&self) -> usize {
        self.ancho * self.alto
    }
}
