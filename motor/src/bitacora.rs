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

    /// Detectores de vida animal (Cap. 17). Solo leen.
    fn revisar_animales(&mut self, m: &Mundo) {
        let Some(d1) = m.dia_uno else { return };
        let celda_de = |a: &crate::animales::Animal| m.celda_de(a.x, a.y);
        if m.dia == d1 + 1 {
            self.anotar(m, "platelmintos", "animal", "Aparecen los platelmintos",
                &format!("{} gusanos planos de 1 unidad de largo en 10 zonas costeras. Tienen 27 neuronas: siguen el olor de la comida y evitan lo seco. Son hermafroditas, paren crías vivas y no las cuidan; pueden oír señales, pero ninguno sabe emitirlas. Desde ahora, todo lo que pase es obra de la evolución.", m.acta.platelmintos),
                m.animales.first().map(celda_de));
        }
        let n = m.animales.len();
        if n == 0 {
            if m.dia > d1 + 1 {
                self.anotar(m, "fin_animales", "extincion", "Se extinguen los animales",
                    "Murió el último animal del planeta. Las algas siguen su camino.", None);
            }
            return;
        }
        if m.dia % 10 != 0 {
            return;
        }
        let c = &m.contadores;
        for k in [5_000usize, 10_000, 15_000] {
            if n >= k {
                self.anotar(m, &format!("pob{k}"), "animal", &format!("La población animal supera los {k}"),
                    "Los animales se multiplican y se dispersan por las costas.", m.animales.last().map(celda_de));
            }
        }
        for g in [10u32, 50, 100, 500, 1000, 5000, 10000] {
            if m.max_generacion >= g {
                self.anotar(m, &format!("gen{g}"), "animal", &format!("Generación {g}"),
                    &format!("Ya hay animales separados por {g} generaciones de los primeros platelmintos."), None);
            }
        }
        if c.presas_cazadas > 0 {
            let lugar = m.ultima_caza.map(|x| x.1);
            self.anotar(m, "caza1", "hito", "Primera caza",
                "Por primera vez un animal mata a otro y se lo come. Nadie lo programó: su cerebro activó el ataque y su cuerpo pudo digerir carne.", lugar);
        }
        if c.presas_cazadas >= 1000 {
            self.anotar(m, "caza1000", "animal", "La depredación se vuelve común", "Ya van mil cazas: hay linajes que viven de comerse a otros.", m.ultima_caza.map(|x| x.1));
        }
        if c.apareamientos_esteriles > 0 {
            self.anotar(m, "esteril1", "evolucion", "Primer apareamiento sin descendencia posible",
                "Dos animales intentaron aparearse, pero sus genomas ya son demasiado distintos. Es el primer paso hacia especies separadas.", None);
        }
        let nf = n as f64;
        let prom = |f: &dyn Fn(&crate::animales::Animal) -> f64| m.animales.iter().map(f).sum::<f64>() / nf;
        let largo = prom(&|a| a.g.tamano as f64);
        for (k, t) in [(15, "1,5"), (20, "2"), (50, "5"), (100, "10")] {
            if largo * 10.0 >= k as f64 {
                self.anotar(m, &format!("largo{k}"), "evolucion", &format!("Los animales ya miden {t} unidades en promedio"),
                    "El tamaño corporal va en aumento respecto del platelminto original, que medía 1.", None);
            }
        }
        let con_neurona = m.animales.iter().filter(|a| a.g.neuronas > 0).count();
        if con_neurona >= 50 && con_neurona * 4 >= n {
            let a = m.animales.iter().find(|a| a.g.neuronas > 0).unwrap();
            self.anotar(m, "neurona1", "hito", "Crece el cerebro",
                "Uno de cada cuatro animales ya tiene neuronas nuevas entre los sentidos y los músculos: un cerebro más complejo que el original se está imponiendo.", Some(celda_de(a)));
        }
        if let Some(a) = m.animales.iter().max_by_key(|a| a.g.neuronas) {
            for k in [10u16, 50, 100, 500, 1000] {
                if a.g.neuronas >= k {
                    self.anotar(m, &format!("neuronas{k}"), "hito", &format!("Un cerebro con {k} neuronas nuevas"),
                        &format!("Un animal tiene {} neuronas y {} conexiones.", a.g.total_neuronas(), a.g.conexiones.len()), Some(celda_de(a)));
                }
            }
        }
        // anatomía nueva: un tipo de apéndice se considera establecido cuando lo llevan 30 animales o más
        for (tipo, nombre, para) in [
            (0u8, "aletas", "Ayudan a nadar más rápido."),
            (1, "patas", "Sirven para avanzar fuera del agua."),
            (2, "brazos", "Con ellos se puede tomar y cargar objetos, como las piedras del fondo."),
            (3, "pinzas", "Hacen más fuertes los ataques."),
            (4, "tentáculos", "Permiten atrapar más comida de una vez."),
        ] {
            let mut con = m.animales.iter().filter(|a| a.g.partes.iter().any(|p| p.tipo == tipo && p.tam >= 0.1));
            if let Some(primero) = con.next() {
                if con.count() >= 29 {
                    self.anotar(m, &format!("apendice{tipo}"), "hito", &format!("Aparecen animales con {nombre}"),
                        &format!("Una mutación creó un apéndice nuevo y el linaje que lo lleva ya suma más de 30 animales. {para}"), Some(celda_de(primero)));
                }
            }
        }
        // rasgos de vida nuevos: establecidos cuando 30 animales o más los llevan desarrollados
        for (k, titulo, texto) in [
            (crate::animales::VISTA, "Aparecen animales que ven", "Sus ojos ya distinguen a otros animales a distancia: pueden perseguir, huir o buscar pareja sin tocarse."),
            (crate::animales::CAMUFLAJE, "Aparece el camuflaje", "Un linaje se confunde con el fondo: los demás lo ven solo cuando está muy cerca."),
            (crate::animales::VENENO, "Aparecen animales venenosos", "Comérselos enferma. Es una defensa que solo sirve si el depredador sobrevive para aprender."),
            (crate::animales::ANTIVENENO, "Aparece resistencia al veneno", "Un linaje tolera venenos que a otros los dañan."),
            (crate::animales::ESPINAS, "Aparecen animales con espinas", "Quien los muerde sale herido."),
            (crate::animales::FILTRO, "Aparecen animales filtradores", "Cuelan su comida del agua mientras nadan, sin tener que buscarla."),
            (crate::animales::SIMBIONTE, "Animales con algas dentro del cuerpo", "Un linaje aloja algas que le fabrican alimento con la luz del sol, como los corales."),
            (crate::animales::LUZ, "Aparecen animales que brillan", "Un linaje produce luz propia: se lo ve desde más lejos, para bien o para mal."),
            (crate::animales::LETARGO, "Aparece el letargo", "Cuando falta comida, un linaje se aquieta y gasta menos hasta que vuelven los buenos tiempos."),
            (crate::animales::AGUIJON, "Aparecen animales con aguijón", "Su ataque inyecta veneno y daña aunque la presa tenga coraza."),
            (crate::animales::BRANQUIAS, "Aparecen las branquias", "Un linaje ya no respira solo por la piel: puede crecer mucho más sin asfixiarse."),
        ] {
            let mut con = m.animales.iter().filter(|a| a.g.rasgo[k] >= 0.3);
            if let Some(primero) = con.next() {
                if con.count() >= 29 {
                    self.anotar(m, &format!("rasgo{k}"), "hito", titulo, texto, Some(celda_de(primero)));
                }
            }
        }
        // enfermedades
        let enfermos = m.animales.iter().filter(|a| a.infeccion > 0).count();
        if enfermos * 4 >= n && n >= 200 {
            self.anotar(m, &format!("epidemia{}", m.anio() / 15), "extincion", "Epidemia",
                &format!("Uno de cada cuatro animales está enfermo ({} de {}). Los patógenos se contagian por contacto, así que golpean más donde hay más animales juntos.", enfermos, n), m.animales.iter().find(|a| a.infeccion > 0).map(celda_de));
        }
        if c.muertes[9] >= 1 {
            self.anotar(m, "enfermedad1", "evolucion", "Primera muerte por enfermedad", "Un patógeno mata a su primer animal. Quien tenga genes inmunes distintos a la firma del patógeno, resiste mejor.", None);
        }
        if c.muertes[10] >= 100 {
            self.anotar(m, "asfixia", "evolucion", "El oxígeno limita el tamaño", "Ya murieron cien animales por crecer más de lo que su piel alcanza a oxigenar. Sin branquias, ser grande es un riesgo.", None);
        }
        if c.envenenados > 0 {
            self.anotar(m, "envenenado1", "evolucion", "Un depredador se envenena con su presa", "Por primera vez, comerse a otro animal le salió caro a un cazador.", m.ultima_caza.map(|x| x.1));
        }
        if c.objetos_tomados > 0 {
            self.anotar(m, "objeto1", "hito", "Un animal toma un objeto",
                "Por primera vez un animal con brazos levanta una piedra del fondo. No sabe para qué sirve.", m.ultimo_objeto);
        }
        if c.golpes_con_objeto > 0 {
            self.anotar(m, "herramienta1", "hito", "Primer golpe con una herramienta",
                "Un animal ataca a otro mientras sostiene una piedra: el golpe es más fuerte. Si eso le ayuda a sobrevivir, sus descendientes lo repetirán.", m.ultima_caza.map(|x| x.1).or(m.ultimo_objeto));
        }
        if c.golpes_con_objeto >= 2000 {
            self.anotar(m, "herramientas", "hito", "El uso de herramientas se vuelve común",
                "Ya van dos mil golpes dados con piedras: hay linajes que cargan su herramienta.", m.ultimo_objeto);
        }
        let sexual = prom(&|a| a.g.sexual as f64);
        if sexual >= 0.6 {
            self.anotar(m, "sexo", "evolucion", "El sexo le gana a la fisión", "La mayoría de los animales ya se reproduce apareándose en vez de partirse en dos.", None);
        }
        if sexual <= 0.08 {
            self.anotar(m, "asexual", "evolucion", "La fisión le gana al sexo", "Casi todos los animales se reproducen partiéndose en dos; el apareamiento casi desaparece.", None);
        }
        if prom(&|a| a.g.aprendizaje as f64) >= 0.05 {
            self.anotar(m, "aprende", "hito", "Los animales aprenden", "La capacidad de cambiar el cerebro con la experiencia se volvió común en la población.", None);
        }
        let en_tierra: Vec<&crate::animales::Animal> = m.animales.iter().filter(|a| { let c = celda_de(a); !m.mapa.es_oceano[c] && m.agua[c] <= 3_000 }).collect();
        if en_tierra.len() >= 30 {
            self.anotar(m, "animal_tierra", "hito", "Animales en tierra firme", "Una población de animales vive fuera del agua.", Some(celda_de(en_tierra[0])));
        }
        let dulce = m.animales.iter().filter(|a| { let c = celda_de(a); !m.mapa.es_oceano[c] && m.agua[c] > 3_000 }).count();
        if dulce >= 30 {
            self.anotar(m, "animal_dulce", "hito", "Animales en agua dulce", "Una población de animales vive en lagos, lejos del mar.", None);
        }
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
        self.revisar_animales(m);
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
