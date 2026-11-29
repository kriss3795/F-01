//! Eventos naturales aleatorios (L50, L78, L79, L86, L88).
//! Salen del azar de la semilla, nadie los decide. Toda la materia que mueven
//! queda contabilizada, así que el auditor sigue cuadrando exacto.

use crate::mapa::SIN_VECINO;
use crate::mundo::{Mundo, Suceso, N_POR_P};
use rand::Rng;
use std::collections::BTreeSet;

impl Mundo {
    /// Celdas a distancia <= r de c.
    fn zona(&self, c: usize, r: usize) -> Vec<usize> {
        let mut vistas: BTreeSet<usize> = BTreeSet::new();
        vistas.insert(c);
        let mut frente = vec![c];
        for _ in 0..r {
            let mut sig = Vec::new();
            for &x in &frente {
                for &v in &self.mapa.vecinos[x] {
                    if v != SIN_VECINO && vistas.insert(v as usize) {
                        sig.push(v as usize);
                    }
                }
            }
            frente = sig;
        }
        vistas.into_iter().collect()
    }

    /// Mata una fracción de la vida de una zona: pasa a materia orgánica. Devuelve la biomasa perdida.
    fn arrasar(&mut self, zona: &[usize], frac: f64) -> i64 {
        let mut total = 0;
        for &c in zona {
            for l in self.linajes[c].iter_mut() {
                let k = (l.bio as f64 * frac) as i64;
                l.bio -= k;
                self.org[c] += k;
                total += k;
            }
            self.linajes[c].retain(|l| l.bio > 0);
        }
        if !self.animales.is_empty() {
            let set: BTreeSet<usize> = zona.iter().copied().collect();
            for k in 0..self.animales.len() {
                let c = self.celda_de(self.animales[k].x, self.animales[k].y);
                if set.contains(&c) && self.rng.r#gen::<f64>() < frac {
                    self.morir(k, 8);
                }
            }
            self.soltar_objetos_de_muertos();
            self.animales.retain(|a| a.cuerpo > 0);
        }
        total
    }

    /// ¿Puede arder esta celda? Tierra sin hielo, con bastante vegetación y poca humedad.
    fn arde(&self, c: usize) -> bool {
        if self.mapa.es_oceano[c] || self.hielo[c] || self.agua[c] > 400 {
            return false;
        }
        let combustible: f64 = self.linajes[c].iter().map(|l| l.bio as f64 * (1.0 + 2.0 * l.g.lenoso as f64)).sum::<f64>() + self.org[c] as f64 * 0.5;
        combustible > 800.0
    }

    /// El fuego avanza de celda en celda mientras encuentre combustible seco. Devuelve la materia a
    /// nutrientes y CO2, consumiendo oxígeno (lo mismo que respirar, pero de golpe).
    pub fn incendio(&mut self, origen: usize) {
        let mut quemadas = vec![origen];
        let mut frente = vec![origen];
        while !frente.is_empty() && quemadas.len() < 400 {
            let mut sig = Vec::new();
            for &z in &frente {
                for q in 0..6 {
                    let v = self.mapa.vecinos[z][q];
                    if v == crate::mapa::SIN_VECINO {
                        continue;
                    }
                    let v = v as usize;
                    if !quemadas.contains(&v) && self.arde(v) && self.rng.r#gen::<f32>() < 0.55 {
                        quemadas.push(v);
                        sig.push(v);
                    }
                }
            }
            frente = sig;
        }
        let mut total = 0i64;
        for &c in &quemadas {
            let mut quema = 0i64;
            for l in self.linajes[c].iter_mut() {
                // la madera viva resiste un poco más; lo demás arde casi todo
                let k = (l.bio as f64 * (0.8 - 0.3 * l.g.lenoso as f64)) as i64;
                l.bio -= k;
                quema += k;
            }
            self.linajes[c].retain(|l| l.bio > 0);
            let seco = self.org[c] / 2;
            self.org[c] -= seco;
            quema += seco;
            self.respirar(c, quema);
            total += quema;
        }
        if !self.animales.is_empty() {
            let set: BTreeSet<usize> = quemadas.iter().copied().collect();
            for k in 0..self.animales.len() {
                let c = self.celda_de(self.animales[k].x, self.animales[k].y);
                if set.contains(&c) && self.rng.r#gen::<f64>() < 0.5 {
                    self.morir(k, 8);
                }
            }
            self.soltar_objetos_de_muertos();
            self.animales.retain(|a| a.cuerpo > 0);
        }
        self.aerosol = (self.aerosol + quemadas.len() as f64 * 0.00002).min(0.15);
        self.incendios += 1;
        if quemadas.len() >= 5 {
            self.anotar_suceso("incendio", if quemadas.len() >= 80 { "Gran incendio".into() } else { "Incendio".into() },
                format!("Un rayo enciende vegetación seca y el fuego recorre {} territorios ({} de biomasa quemada). La ceniza devuelve los nutrientes al suelo.", quemadas.len(), total), Some(origen));
        }
    }

    fn anotar_suceso(&mut self, tipo: &str, titulo: String, texto: String, celda: Option<usize>) {
        self.sucesos.push(Suceso { dia: self.dia, tipo: tipo.into(), titulo, texto, celda });
    }

    /// Erupción volcánica en la celda c, de magnitud m (0 a 1).
    pub fn erupcion(&mut self, c: usize, m: f64) {
        let zona = self.zona(c, 1 + (m * 5.0) as usize);
        let muerta = self.arrasar(&zona, 0.9);
        let co2 = ((20_000_000.0 + m * 600_000_000.0) as i64).min(self.c_carbonato);
        self.c_carbonato -= co2;
        self.co2 += co2;
        // ceniza: fósforo del interior y de la roca fresca queda disponible alrededor (L62)
        let del_interior = ((2_000.0 * (1.0 + m * 30.0)) as i64).min(self.interior_p);
        self.interior_p -= del_interior;
        let de_roca = self.p_roca[c] / 100;
        self.p_roca[c] -= de_roca;
        let total = del_interior + de_roca;
        let cada = total / zona.len() as i64;
        for &z in &zona {
            self.p_disp[z] += cada;
        }
        self.p_disp[c] += total - cada * zona.len() as i64;
        self.aerosol = (self.aerosol + 0.008 + m * 0.09).min(0.15);
        let (titulo, extra) = if m > 0.5 {
            ("Supererupción volcánica", " La ceniza oscurece el cielo de todo el planeta: viene un invierno volcánico.")
        } else if m > 0.1 {
            ("Gran erupción volcánica", " La ceniza enfría un poco el clima por un tiempo.")
        } else {
            ("Erupción volcánica", "")
        };
        self.anotar_suceso("volcan", titulo.into(),
            format!("Un volcán entra en erupción y arrasa {} territorios ({} de biomasa perdida). La ceniza fertiliza los alrededores.{}", zona.len(), muerta, extra), Some(c));
    }

    /// Impacto de un cuerpo del espacio en la celda c, de magnitud m (0 a 1).
    pub fn impacto(&mut self, c: usize, m: f64) {
        let zona = self.zona(c, 1 + (m * 12.0) as usize);
        let muerta = self.arrasar(&zona, 1.0);
        // el meteorito trae materia nueva: queda registrada (L36)
        let p = (5_000.0 * (1.0 + m * 60.0)) as i64;
        if self.mapa.es_oceano[c] {
            self.p_prof[c] += p;
        } else {
            self.p_roca[c] += p;
        }
        self.totales_iniciales.p += p;
        self.aerosol = (self.aerosol + 0.004 + m * 0.14).min(0.15);
        let donde = if self.mapa.es_oceano[c] { "cae en el océano y levanta un tsunami" } else { "cae en tierra firme y abre un cráter" };
        let titulo = if m > 0.4 { "Impacto de un asteroide" } else { "Cae un meteorito" };
        let extra = if m > 0.4 { " El polvo tapa el sol: empieza un invierno de impacto." } else { "" };
        self.anotar_suceso("meteorito", titulo.into(),
            format!("Un cuerpo del espacio {donde}. Destruye toda la vida en {} territorios ({} de biomasa) y deja minerales nuevos.{}", zona.len(), muerta, extra), Some(c));
    }

    pub fn paso_eventos(&mut self) {
        let n = self.temp.len();
        let anio = self.acta.dias_por_anio as f64;
        let f = self.acta.frecuencia_eventos;
        // los aerosoles de erupciones e impactos se asientan en cerca de un año
        self.aerosol *= 1.0 - 1.0 / (0.7 * anio);
        if self.nino_dias > 0 {
            self.nino_dias -= 1;
            if self.nino_dias == 0 {
                self.nino = 0.0;
            }
        }

        // --- Un patógeno salta desde el ambiente a un animal (reservorio natural): raro ---
        if !self.animales.is_empty() && !self.cepas.is_empty() && self.rng.r#gen::<f64>() < f / 40.0 {
            let k = self.rng.gen_range(0..self.animales.len());
            if self.animales[k].infeccion == 0 && self.cepas.len() < 60_000 {
                let firma = [self.rng.gen_range(0..4), self.rng.gen_range(0..4), self.rng.gen_range(0..4), self.rng.gen_range(0..4)];
                let virulencia = 0.03 + self.rng.r#gen::<f32>() * 0.3;
                let transmision = 0.3 + self.rng.r#gen::<f32>() * 0.5;
                // si ya venció a una cepa igual, la recuerda y no se enferma
                if !self.animales[k].memoria_inmune.contains(&firma) {
                    self.cepas.push(crate::animales::Cepa { firma, virulencia, transmision });
                    self.animales[k].infeccion = self.cepas.len() as u16;
                }
            }
        }

        // --- Incendio: un rayo cae en tierra con vegetación seca. Necesita oxígeno para arder. ---
        let o2 = self.o2_frac();
        if o2 > 0.13 && self.rng.r#gen::<f64>() < f * 0.05 * ((o2 - 0.13) / 0.08).min(3.0) {
            for _ in 0..20 {
                let c = self.rng.gen_range(0..n);
                if self.arde(c) {
                    self.incendio(c);
                    break;
                }
            }
        }

        // --- Erupción volcánica: una cada 8 años en promedio ---
        if self.rng.r#gen::<f64>() < f / (8.0 * anio) {
            let cand: Vec<usize> = (0..n).filter(|&i| !self.mapa.es_oceano[i] && self.mapa.altitud[i] > 1200.0).collect();
            if !cand.is_empty() {
                let c = cand[self.rng.gen_range(0..cand.len())];
                let m = self.rng.r#gen::<f64>().powi(3); // la mayoría son pequeñas
                self.erupcion(c, m);
            }
        }

        // --- Meteorito: uno cada 60 años en promedio; los grandes son rarísimos ---
        if self.rng.r#gen::<f64>() < f / (60.0 * anio) {
            let c = self.rng.gen_range(0..n);
            let m = self.rng.r#gen::<f64>().powi(4);
            self.impacto(c, m);
        }

        // --- Terremoto costero y tsunami: uno fuerte cada 12 años en promedio ---
        if self.rng.r#gen::<f64>() < f / (12.0 * anio) {
            let costas: Vec<usize> = (0..n).filter(|&i| self.mapa.es_costa[i]).collect();
            if !costas.is_empty() {
                let c = costas[self.rng.gen_range(0..costas.len())];
                let m = self.rng.r#gen::<f64>();
                let zona: Vec<usize> = self.zona(c, 1 + (m * 3.0) as usize).into_iter().filter(|&z| !self.mapa.es_oceano[z] && self.mapa.altitud[z] < 60.0).collect();
                // el tsunami arrastra al mar la vida de las tierras bajas
                let mut arrastrada = 0;
                for &z in &zona {
                    for l in self.linajes[z].iter_mut() {
                        let k = (l.bio as f64 * 0.7) as i64;
                        l.bio -= k;
                        arrastrada += k;
                    }
                    self.linajes[z].retain(|l| l.bio > 0);
                }
                self.org[c] += arrastrada;
                if arrastrada > 0 || m > 0.8 {
                self.anotar_suceso("terremoto", format!("Terremoto de magnitud {:.1}", 7.0 + m * 2.3),
                    format!("Un terremoto sacude la costa. El tsunami barre {} territorios bajos y arrastra al mar {} de biomasa.", zona.len(), arrastrada), Some(c));
                }
            }
        }

        // --- Ciclón tropical: nace sobre mar cálido; revuelve el océano y trae lluvia ---
        if self.rng.r#gen::<f64>() < f * 1.5 / anio {
            let c = self.rng.gen_range(0..n);
            let lat = self.mapa.latitud_fila[self.mapa.fila(c)].to_degrees().abs();
            if self.mapa.es_oceano[c] && self.temp_local(c) > 26.0 && (5.0..35.0).contains(&lat) {
                let m = self.rng.r#gen::<f64>();
                let zona = self.zona(c, 2 + (m * 3.0) as usize);
                for &z in &zona {
                    if self.mapa.es_oceano[z] {
                        // mezcla agua profunda rica en nutrientes: después florece el plancton
                        let sp = self.p_prof[z] / 50;
                        let sn = (self.n_prof[z] / 50).min(sp * N_POR_P);
                        self.p_prof[z] -= sp;
                        self.p_disp[z] += sp;
                        self.n_prof[z] -= sn;
                        self.n_disp[z] += sn;
                    } else {
                        let lluvia = 600i64.min(self.oceano_agua);
                        self.oceano_agua -= lluvia;
                        self.agua[z] += lluvia;
                    }
                }
                if m > 0.75 {
                    self.anotar_suceso("ciclon", "Gran ciclón tropical".into(),
                        format!("Un ciclón se forma sobre mar a {:.0} °C. Revuelve el océano en {} territorios y deja lluvias intensas; tras su paso florece el plancton.", self.temp_local(c), zona.len()), Some(c));
                }
            }
        }

        // --- Oscilación cálida del océano (tipo El Niño): cada 5 años en promedio ---
        if self.nino_dias == 0 && self.rng.r#gen::<f64>() < f / (5.0 * anio) {
            self.nino = 0.4 + self.rng.r#gen::<f64>() * 0.6;
            self.nino_dias = (anio * (0.8 + self.rng.r#gen::<f64>() * 0.8)) as u32;
            self.anotar_suceso("clima", "Comienza una oscilación cálida del océano".into(),
                format!("Las surgencias costeras se debilitan durante {} días: llega menos alimento del fondo y el plancton de las costas escasea.", self.nino_dias), None);
        }
    }

    /// ACTO DIVINO (Cap. 19): solo Kriss los decide. Cada uno queda en la bitácora con su día.
    /// Devuelve la descripción de lo que se hizo, o None si el acto no se reconoce.
    pub fn acto_divino(&mut self, acto: &str, valor: f64, lat: f64, lon: f64) -> Option<String> {
        let (w, h) = (self.mapa.ancho, self.mapa.alto);
        let cx = (((lon + 180.0) / 360.0 * w as f64) as usize).min(w - 1);
        let cy = (((1.0 - lat.to_radians().sin()) / 2.0 * h as f64) as usize).min(h - 1);
        let c = cy * w + cx;
        let m = valor.clamp(0.0, 1.0);
        let hecho = match acto {
            "meteorito" => {
                self.impacto(c, m);
                format!("Kriss lanza un meteorito de magnitud {m:.2} en lat {lat:.0}, lon {lon:.0}.")
            }
            "erupcion" => {
                self.erupcion(c, m);
                format!("Kriss provoca una erupción de magnitud {m:.2} en lat {lat:.0}, lon {lon:.0}.")
            }
            "brillo_sol" => {
                let antes = self.acta.brillo_sol;
                self.acta.brillo_sol = valor.clamp(0.7, 1.3);
                format!("Kriss cambia el brillo del sol de {antes:.3} a {:.3}.", self.acta.brillo_sol)
            }
            "frecuencia_eventos" => {
                let antes = self.acta.frecuencia_eventos;
                self.acta.frecuencia_eventos = valor.clamp(0.0, 20.0);
                format!("Kriss cambia la frecuencia de eventos naturales de {antes:.2} a {:.2}.", self.acta.frecuencia_eventos)
            }
            "co2" => {
                // valor = partes por millón a sumar (o restar): sale del interior del planeta o vuelve a él
                let delta = (valor * 1e-6 * self.acta.aire_total as f64) as i64;
                let delta = delta.clamp(-self.co2 / 2, self.c_carbonato / 2);
                self.co2 += delta;
                self.c_carbonato -= delta;
                format!("Kriss cambia el CO2 del aire en {valor:+.0} ppm.")
            }
            "sembrar" => {
                let n = (valor as usize).clamp(10, 2000);
                self.sembrar_platelmintos(n, 10);
                if self.dia_uno.is_none() {
                    self.dia_uno = Some(self.dia);
                }
                format!("Kriss siembra {n} platelmintos ancestrales en 10 zonas costeras.")
            }
            _ => return None,
        };
        self.sucesos.push(Suceso { dia: self.dia, tipo: "dios".into(), titulo: "Acto divino".into(), texto: hecho.clone(), celda: if acto == "meteorito" || acto == "erupcion" { Some(c) } else { None } });
        Some(hecho)
    }
}
