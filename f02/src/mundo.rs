//! Etapa 7a de F-02: un mundo donde los seres viven en el tiempo.
//!
//! La materia es exacta: cada átomo está en el suelo, en restos, en un cuerpo o en la reserva de
//! un ser, y la suma por elemento no cambia nunca. La energía entra por la luz y se gasta viviendo.
use crate::azar::Azar;
use crate::cuerpo::*;
use crate::especies::*;
use crate::fisiologia::*;
use crate::herencia::*;
use crate::nervios::*;
use crate::quimica::*;
use std::collections::HashMap;

pub const DIAS_ANO: u64 = 100;
/// Las leyes del mundo: los números de su física. Se guardan con el mundo, así un mundo ya lanzado
/// no cambia aunque cambie el programa. En las pruebas se pueden variar para medir qué producen.
#[derive(Clone, Debug, PartialEq)]
pub struct Leyes {
    /// energía que cuesta construir una célula y que queda guardada en ella: quien se la come la aprovecha
    pub e_celula: i64,
    /// cuánto rinde la luz, comer (restos y presas) y cuánto cuesta vivir, en tanto por mil
    pub luz_rinde: i64,
    pub comer_rinde: i64,
    pub costo_vida: i64,
    /// luz que cabe en un lugar antes de que los vecinos se den sombra
    pub luz_lugar: i64,
    /// profundidad (al cuadrado) a la que la luz baja a la mitad
    pub oscuridad: i64,
    /// tanto por mil de los restos que cada día resbala al vecino más bajo, y que se deshace al suelo
    pub resbala: i64,
    pub deshace: i64,
    /// cuántas veces mayor (por mil) hay que ser para tragarse a otro
    pub tragar_tamano: i64,
    /// superficie (por mil) que da un intento más de tragar por instante
    pub barrido: i64,
    /// muertes al azar por cien mil seres y por día, y cuántos días de edad suman una más
    pub mort_base: i64,
    pub mort_edad: i64,
    /// en cuántos días un cuerpo puede tomar del suelo materia igual a la suya
    pub toma_dias: i64,
    /// caldo primordial: energía en materia orgánica suelta que hay en cada lugar al nacer el mundo
    pub caldo: i64,
    /// tanto por mil de la diferencia de materia del suelo que cada día se iguala entre lugares vecinos
    /// (las aguas se mezclan). Sin esto la materia resbala a las fosas y no vuelve nunca.
    pub mezcla: i64,
    /// cuánto pesa cada parte del costo de vivir, en tanto por mil: existir como célula, fabricar
    /// proteínas, y las caras que dan al agua
    pub costo_celula: i64,
    pub costo_fabricar: i64,
    pub costo_cara: i64,
    /// digestión interna, en tanto por mil (0 = apagada, como antes): lo tragado se aprovecha según el
    /// intestino (células que dan a bolsillos y cavidades) y solo cabe lo que entra en el buche
    pub intestino: i64,
    /// sostén: 0 = la altura es gratis. Si no, un cuerpo solo se alza más de 2 de alto si tiene tejido
    /// rígido: cada tanto de aguante sostiene una fila más; lo que no se sostiene queda caído y no da sombra
    pub sosten: i64,
    /// reserva: 0 = como antes. Si no, el tejido que almacena guarda energía aparte (milésimas por unidad),
    /// que no retrasa el crecer ni el criar y sirve para pasar los malos tiempos
    pub reserva: i64,
    /// holgura de una célula: cuánta maquinaria le cabe antes de que hacer varias cosas a la vez le estorbe.
    /// Menos holgura = el generalista rinde poco en todo y conviene repartir tareas entre células
    pub holgura: i64,
    /// cuánto cuesta moverse (milésimas; 1000 = como antes). Si moverse es caro, la luz no alcanza para
    /// pagar una vida activa y quien se mueve tiene que ganárselo comiendo
    pub mover: i64,
    /// chupar: 0 = no existe. Si no, un ser con canales en su superficie le saca energía a un cuerpo vivo más
    /// grande del mismo lugar sin matarlo (milésimas de lo que sus canales dan); lo frenan la coraza y el
    /// reconocimiento de lo ajeno del anfitrión. La energía pasa de uno a otro: no se crea ni se pierde
    pub chupar: i64,
    /// concha: 0 = no existe. Si no, la parte rígida de un cuerpo muerto no se pudre con el resto: queda en el
    /// lugar como concha (con su materia), se deshace diez veces más lento y sirve de refugio: con esta cantidad
    /// de concha en un lugar, la mitad de las presas escapa de ser tragada
    pub concha: i64,
    /// reparto: 0 = como antes. Si no, lo que aporta una célula de dentro (empuje, reserva, rigidez, nervio,
    /// anclaje) cae con su distancia a la superficie: a esta distancia rinde la mitad. Cada paso cuesta 4,
    /// o 1 si alguna de las dos células transporta sustancias
    pub reparto: i64,
    /// inútil: 0 = como antes. Si no, a una célula de dentro le cuesta más fabricar maquinaria que solo sirve en
    /// la superficie: su costo de fabricar sube en esta cantidad (milésimas) por toda su maquinaria así
    pub inutil: i64,
    /// parches: 0 = no hay. Si no, el cielo tiene nubes que cambian de lugar cada 20 días sin aviso: en
    /// bloques de 6×6 lugares la luz sube o baja hasta esta cantidad (milésimas). Lo que sirvió ayer en un
    /// lugar puede no servir mañana: se puede aprender en vida, no heredar
    pub parches: i64,
    /// estorbo: 0 = no hay. Si no, un cuerpo hecho para moverse (empuje por célula) capta menos luz: un cuerpo
    /// que se contrae y se desplaza no puede a la vez tenderse quieto al sol. Con empuje por célula igual a
    /// esta cantidad, capta la mitad
    pub estorbo: i64,
    /// simbiosis: 0 = nadie se pega a nadie. Si no, un ser chico y pegajoso puede quedar pegado a uno grande
    /// del mismo lugar (de otro linaje): viaja con él y, mientras está pegado, nadie puede tragárselo. Lo que
    /// pase entre los dos sale de sus cuerpos: si el chico secreta, le da energía al grande (milésimas de
    /// su secreción por día, con esta ley); si tiene canales, le chupa. Se suelta al crecer o si el grande muere
    pub simbiosis: i64,
}

impl Default for Leyes {
    fn default() -> Self {
        Leyes { e_celula: 300, luz_rinde: 1500, comer_rinde: 4000, costo_vida: 1000, luz_lugar: 3000, oscuridad: 62_500, resbala: 100, deshace: 20, tragar_tamano: 3000, barrido: 6000, mort_base: 150, mort_edad: 2, toma_dias: 15, caldo: 60000, mezcla: 20, costo_celula: 1000, costo_fabricar: 1000, costo_cara: 1000, intestino: 1000, sosten: 0, reserva: 0, holgura: 2000, mover: 1000, chupar: 3000, concha: 2_000_000, reparto: 0, inutil: 0, parches: 0, estorbo: 0, simbiosis: 1000 }
    }
}

impl Leyes {
    pub fn campos(&mut self) -> Vec<(&'static str, &mut i64)> {
        vec![("E_CELULA", &mut self.e_celula), ("LUZ_RINDE", &mut self.luz_rinde), ("COMER_RINDE", &mut self.comer_rinde), ("COSTO_VIDA", &mut self.costo_vida), ("LUZ_LUGAR", &mut self.luz_lugar), ("OSCURIDAD", &mut self.oscuridad), ("RESBALA", &mut self.resbala), ("DESHACE", &mut self.deshace), ("TRAGAR_TAMANO", &mut self.tragar_tamano), ("BARRIDO", &mut self.barrido), ("MORT_BASE", &mut self.mort_base), ("MORT_EDAD", &mut self.mort_edad), ("TOMA_DIAS", &mut self.toma_dias), ("CALDO", &mut self.caldo), ("MEZCLA", &mut self.mezcla), ("COSTO_CELULA", &mut self.costo_celula), ("COSTO_FABRICAR", &mut self.costo_fabricar), ("COSTO_CARA", &mut self.costo_cara), ("INTESTINO", &mut self.intestino), ("SOSTEN", &mut self.sosten), ("RESERVA", &mut self.reserva), ("HOLGURA", &mut self.holgura), ("MOVER", &mut self.mover), ("CHUPAR", &mut self.chupar), ("CONCHA", &mut self.concha), ("REPARTO", &mut self.reparto), ("INUTIL", &mut self.inutil), ("PARCHES", &mut self.parches), ("ESTORBO", &mut self.estorbo), ("SIMBIOSIS", &mut self.simbiosis)]
    }
}

/// instantes de conducta en cada día
pub const INSTANTES: usize = 4;

/// lo que la conducta de un ser deja para la cuenta del día
#[derive(Clone, Default)]
struct Conducta {
    gasto: i64,
    gana: i64,
    pub suelta: bool,
    entrega: i64,
}

pub struct Ficha {
    pub adn: Adn,
    pub cuerpo: Cuerpo,
    pub fen: Fenotipo,
    pub rep: Reproduccion,
    pub sis: Sistema,
    refs: u32,
    pub genes: usize,
    pub esp: u32,
    tol_frio: i64,
    tol_calor: i64,
    tol_seco: i64,
    /// cuán pegajosas son sus células: dos crías recién soltadas que se tocan pueden fundirse
    pub pega: i64,
    pub tope_e: i64,
    /// energía que cabe además en el tejido de reserva (ley RESERVA) y altura que el cuerpo sostiene (ley SOSTEN)
    pub extra_e: i64,
    /// medición, no se guarda: energía que los seres de este genoma han sacado de luz, restos y tragar
    pub ing: [i64; 4],
    pub alto_ef: usize,
    /// cuántas células de cría puede criar antes de soltarla: depende de dónde llevarla (cavidades,
    /// bolsillos, o pegada a su superficie si es pegajoso) y de su tejido de reserva para alimentarla. En milésimas de célula: 1000 = la suelta como una sola célula
    pub crianza: u64,
    /// cuánto percibe cada señal de otro (color, luz, electricidad, sustancias): sale de sus sentidos
    pub pref: [i64; 4],
    /// las señales que emite
    pub senal: [i64; 4],
    /// átomos y energía de UNA célula de cría
    prop: [u64; N_ELEM],
    e_prop: i64,
}

/// Las perillas de dios. Solo Kriss las mueve; el mundo nunca las cambia por su cuenta.
#[derive(Clone, Debug, PartialEq)]
pub struct Perillas {
    /// luz del sol, en tanto por mil de lo normal (1000)
    pub luz: i64,
    /// grados que se suman a la temperatura de todo el planeta (0)
    pub calor: i64,
    /// cuántas veces más frecuentes son erupciones, meteoritos y glaciaciones (1; 0 los apaga)
    pub eventos: u32,
    /// ritmo de mutación, en tanto por mil de lo normal (1000)
    pub mutacion: i64,
    /// nivel del mar: positivo inunda tierra, negativo la destapa (0)
    pub mar: i64,
}

impl Default for Perillas {
    fn default() -> Self { Perillas { luz: 1000, calor: 0, eventos: 1, mutacion: 1000, mar: 0 } }
}

pub struct Especie {
    pub madre: Option<u32>,
    pub nace: u64,
    pub muere: Option<u64>,
    rep_adn: Adn,
    rep_cuerpo: Cuerpo,
    pub plan: Plan,
    pub nombre: String,
    pub grupo: u32,
    pub vivos: u32,
    pub tejidos: Vec<String>,
}

pub struct Grupo {
    pub nombre: String,
    pub nace: u64,
    pub de: Option<u32>,
    plan: Plan,
}

pub struct Ser {
    pub f: u32,
    pub x: u16,
    pub y: u16,
    rumbo: u8,
    pub e: i64,
    stock: [u64; N_ELEM],
    /// átomos que ya forman su cuerpo; crece hasta completar los de su genoma
    pub at: [u64; N_ELEM],
    /// cuánto ha crecido, de 0 a 1000 (1000 = adulto)
    pub frac: i64,
    pub edad: u32,
    pub sis: Sistema,
    cria: Option<u32>,
    avance: i64,
    premio: i32,
    pub suelta: bool,
    vivo: bool,
    /// lugares que ha recorrido por su propio empuje
    pub recorrido: u32,
    /// con cuánta rapidez se movió hoy (para perseguir y para escapar)
    pub rapidez: i64,
    /// crías que ha soltado (solo para medir; no se guarda)
    pub crias: u32,
    /// número propio, que no cambia aunque la lista de seres se reordene
    pub id: u64,
    /// número del ser al que va pegado (0 = libre)
    pub pegado: u64,
}

impl Ser {
    /// hacia dónde mira (solo para el visor: leerlo no cambia nada)
    pub fn rumbo(&self) -> u8 { self.rumbo }
}

#[derive(Default, Clone, Debug)]
pub struct Cuenta {
    pub nacidos: u64,
    pub de_dos_padres: u64,
    pub muertos_hambre: u64,
    pub muertos_edad: u64,
    pub muertos_ataque: u64,
    pub muertos_evento: u64,
    pub tragados: u64,
    /// crías cuyo segundo padre fue elegido entre los adultos del lugar
    pub apareados: u64,
    pub concepciones_fallidas: u64,
    pub pasos: u64,
}

pub struct Mundo<'a> {
    q: &'a Quimica,
    pub w: usize,
    pub h: usize,
    suelo: Vec<[u64; N_ELEM]>,
    restos: Vec<[u64; N_ELEM]>,
    /// conchas: materia rígida de cuerpos muertos que queda en cada lugar
    pub concha: Vec<[u64; N_ELEM]>,
    restos_e: Vec<i64>,
    restos_firma: Vec<[i64; N_FIRMA]>,
    pub fichas: Vec<Ficha>,
    libres: Vec<u32>,
    /// genomas vivos por huella de su ADN (la huella sola; el ADN está una vez, en su ficha). Si dos ADN
    /// distintos dieran la misma huella, ambos quedan en la lista y se distinguen comparando el ADN
    mapa: HashMap<u64, Vec<u32>>,
    pub seres: Vec<Ser>,
    r: Azar,
    pub dia: u64,
    pub cuenta: Cuenta,
    /// tiempo gastado en leer genomas, desarrollar cuerpos y analizarlos (solo para medir)
    pub reloj: [std::time::Duration; 3],
    /// tiempo en conducta, caza, lugares y el resto del día (solo para medir)
    pub reloj_dia: [std::time::Duration; 4],
    /// altura de cada lugar: negativa es profundidad bajo el agua, positiva es tierra
    pub alt: Vec<i16>,
    hielo_hasta: u64,
    polvo_hasta: u64,
    polvo_en: (i64, i64),
    /// cuántas veces más frecuentes son los eventos (1 = normal; solo se sube para probar)
    pub ritmo_eventos: u32,
    pub perillas: Perillas,
    pub leyes: Leyes,
    /// medición, no se guarda: por tamaño (1, 2-3, 4-9, 10+ células): muertos adultos, crías que dejaron, edad sumada, muertos sin llegar a adultos
    pub diag: [[u64; 4]; 4],
    /// medición, no se guarda: energía ganada de la luz, de restos y de tragar a otros
    pub energia: [i64; 3],
    /// medición, no se guarda: por franja de profundidad (tierra, somero, medio, hondo): energía de luz, de restos,
    /// de tragar, seres·día, células·día y gasto
    pub franja: [[i64; 6]; 4],
    /// medición, no se guarda: veces que alguien eligió pareja, candidatos que tenía, y veces en que las notas diferían
    pub eleccion: [u64; 3],
    /// medición, no se guarda: veces que alguien chupó a otro, energía pasada, y energía perdida por los anfitriones
    pub chupado: [i64; 2],
    /// medición, no se guarda: muertes del linaje del segundo ser inicial por hambre, edad, ataque y tragado
    pub causas2: [u64; 4],
    /// medición, no se guarda: energía que entró a restos por muertes y la que se deshizo sin que nadie la comiera
    pub restos_cuenta: [i64; 2],
    /// solo para pruebas de control: los seres no sienten ni actúan
    pub sin_conducta: bool,
    /// prueba, no se guarda: los seres actúan pero no sienten (todos los sentidos en cero)
    pub ciego: bool,
    /// prueba, no se guarda: nadie aprende en vida (la recompensa no llega al sistema nervioso)
    pub sin_aprender: bool,
    /// solo para pruebas de control: al aparearse no se elige por señales
    pub sin_preferencia: bool,
    /// solo para pruebas: todos sueltan crías de este tamaño (milésimas de célula)
    pub crianza_forzada: Option<u64>,
    /// número del último acto de Kriss ya cumplido (para no repetirlo al retomar)
    pub actos_hechos: u64,
    /// siguiente número de ser
    pub prox_id: u64,
    /// medición, no se guarda: pegados, energía dada y energía chupada por pegados
    pub simb: [i64; 3],
    pub eventos: Vec<(u64, String)>,
    pub especies: Vec<Especie>,
    /// de 16 tramos sondeados, cuántos deben coincidir para que dos genomas puedan cruzarse (6; se sube solo para probar)
    pub exigencia_cruce: usize,
    pub grupos: Vec<Grupo>,
    /// cosas que aparecen por primera vez en el mundo, con el nombre que se les dio
    pub hitos: Vec<(u64, String)>,
    vistos: std::collections::HashSet<String>,
    ocup: Vec<Vec<u32>>,
}

/// Una ficha sin seres solo espera a ser reusada: se suelta lo que ocupa memoria (nadie la lee mientras tanto).
fn vaciar_ficha(fi: &mut Ficha) {
    fi.cuerpo.celulas = Vec::new(); fi.cuerpo.grilla = Vec::new(); fi.cuerpo.pos = Vec::new(); fi.cuerpo.tipo = Vec::new();
    fi.fen.expuesta = Vec::new(); fi.sis = Sistema::default();
}

/// huella de 64 bits de un ADN (determinista; solo sirve para encontrar su ficha)
fn huella_adn(adn: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325 ^ adn.len() as u64;
    for t in adn.chunks(8) { let mut v = 0u64; for (k, &b) in t.iter().enumerate() { v |= (b as u64) << (8 * k); } h = (h ^ v).wrapping_mul(0x9E3779B97F4A7C15).rotate_left(23); }
    h
}

fn encaje(dig: &[i64; N_FIRMA], mat: &[i64; N_FIRMA]) -> i64 {
    let na = dig.iter().map(|v| v.abs() as i128).sum::<i128>();
    let nb = mat.iter().map(|v| v.abs() as i128).sum::<i128>();
    if na == 0 || nb == 0 { return 0; }
    let (mut dif, mut tam) = (0i128, 1i128);
    for k in 0..N_FIRMA {
        let (a, b) = (dig[k] as i128 * 1000 / na, mat[k] as i128 * 1000 / nb);
        dif += (a + b).abs();
        tam += a.abs() + b.abs();
    }
    (1000 - dif * 1000 / tam).clamp(0, 1000) as i64
}

impl<'a> Mundo<'a> {
    /// `fundadores`: los seres iniciales, hallados entre genomas al azar (no diseñados). El primero vive de
    /// la luz; los demás, si los hay, de comer. Cada uno funda su propia especie.
    pub fn nuevo(q: &'a Quimica, semilla: u64, w: usize, h: usize, fundadores: &[Vec<u8>], cuantos: usize, leyes: Leyes) -> Self {
        let mut m = Mundo { q, w, h, suelo: vec![[0; N_ELEM]; w * h], restos: vec![[0; N_ELEM]; w * h], concha: vec![[0; N_ELEM]; w * h], restos_e: vec![0; w * h], restos_firma: vec![[0; N_FIRMA]; w * h],
            fichas: Vec::new(), libres: Vec::new(), mapa: HashMap::new(), seres: Vec::new(), r: Azar::nuevo(semilla), dia: 0, cuenta: Cuenta::default(), franja: [[0; 6]; 4], eleccion: [0; 3], chupado: [0; 2], reloj: Default::default(), reloj_dia: Default::default(), alt: vec![-150; w * h], hielo_hasta: 0, polvo_hasta: 0, polvo_en: (0, 0), ritmo_eventos: 1, perillas: Perillas::default(), leyes: Leyes::default(), diag: [[0; 4]; 4], energia: [0; 3], causas2: [0; 4], restos_cuenta: [0; 2], sin_conducta: false, ciego: false, sin_aprender: false, sin_preferencia: false, crianza_forzada: None, actos_hechos: 0, prox_id: 1, simb: [0; 3], eventos: Vec::new(), especies: Vec::new(), exigencia_cruce: 6, grupos: Vec::new(), hitos: Vec::new(), vistos: Default::default(), ocup: vec![Vec::new(); w * h] };
        m.leyes = leyes;
        // relieve: unas cuantas elevaciones y fosas al azar sobre un fondo marino
        for _ in 0..14 {
            let (cx, cy, rad) = (m.r.hasta(w as u32) as i64, m.r.hasta(h as u32) as i64, m.r.entre(3, 9) as i64);
            let alto = m.r.entre(150, 520) as i64 * if m.r.prob(3, 5) { 1 } else { -1 };
            for y in 0..h as i64 { for x in 0..w as i64 {
                let dx = (x - cx).abs().min(w as i64 - (x - cx).abs());
                let d2 = dx * dx + (y - cy) * (y - cy);
                if d2 < rad * rad { let c = y as usize * w + x as usize; m.alt[c] = (m.alt[c] as i64 + alto * (rad * rad - d2) / (rad * rad)).clamp(-800, 400) as i16; }
            } }
        }
        let mut fs = Vec::new();
        let mut base = [0u64; N_ELEM];
        for adn in fundadores {
            let f = m.ficha(adn.clone(), 0).expect("un ser inicial no forma cuerpo");
            m.nueva_especie(f, None);
            for e in 0..N_ELEM { base[e] = base[e].max(m.fichas[f as usize].cuerpo.atomos[e]); }
            fs.push(f);
        }
        for c in 0..w * h {
            for e in 0..N_ELEM {
                m.suelo[c][e] = base[e].max(2000) * 10 * m.r.entre(50, 150) as u64 / 100;
            }
            // caldo primordial: una parte de la materia del lugar ya está como materia orgánica suelta
            if m.leyes.caldo > 0 {
                for e in 0..N_ELEM { let t = m.suelo[c][e] / 5; m.suelo[c][e] -= t; m.restos[c][e] += t; }
                m.restos_e[c] = m.leyes.caldo;
            }
        }
        for (k, &f) in fs.iter().enumerate() {
            let cuerpo_f = m.fichas[f as usize].cuerpo.atomos;
            // los que viven de comer parten siendo pocos: dependen de que haya a quién comer
            for _ in 0..if k == 0 { cuantos } else { cuantos * 2 } {
                // el que vive de la luz, en mar somero; los que viven de comer, en lo hondo y oscuro,
                // adonde resbalan los restos y donde nadie puede vivir de la luz
                let (x, y) = if k == 0 { (m.r.hasta(w as u32) as usize, h / 3 + m.r.hasta((h / 3).max(1) as u32) as usize) } else { (m.r.hasta(w as u32) as usize, m.r.hasta(h as u32) as usize) };
                let c = y * w + x;
                let bien = if k == 0 { m.alt[c] < 0 && m.alt[c] >= -180 } else { m.alt[c] < -350 };
                if !bien || (0..N_ELEM).any(|e| m.suelo[c][e] < cuerpo_f[e]) { continue; }
                for e in 0..N_ELEM { m.suelo[c][e] -= cuerpo_f[e]; }
                m.nacer(f, x, y, m.fichas[f as usize].tope_e / 2, cuerpo_f);
            }
        }
        m
    }

    fn ficha(&mut self, adn: Vec<u8>, esp: u32) -> Option<u32> {
        let h = huella_adn(&adn);
        if let Some(v) = self.mapa.get(&h) { for &i in v { if self.fichas[i as usize].adn.igual(&adn) { return Some(i); } } }
        let fi = self.armar(&adn, esp)?;
        let i = match self.libres.pop() { Some(i) => { self.fichas[i as usize] = fi; i } None => { self.fichas.push(fi); self.fichas.len() as u32 - 1 } };
        self.mapa.entry(h).or_default().push(i);
        drop(adn);
        Some(i)
    }

    /// Todo lo que se deduce de un genoma: cuerpo, fisiología, nervios. Nada de esto se guarda en
    /// disco, porque siempre sale igual del mismo ADN.
    fn armar(&mut self, adn: &[u8], esp: u32) -> Option<Ficha> {
        let adn = adn.to_vec();
        let t0 = std::time::Instant::now();
        let g = leer_genoma(self.q, &adn);
        let t1 = std::time::Instant::now();
        crate::cuerpo::HOLGURA.store(self.leyes.holgura, std::sync::atomic::Ordering::Relaxed);
        let cuerpo = desarrollar(&g);
        let t2 = std::time::Instant::now();
        self.reloj[0] += t1 - t0; self.reloj[1] += t2 - t1;
        if cuerpo.pos.is_empty() { return None; }
        crate::fisiologia::REPARTO.store(self.leyes.reparto, std::sync::atomic::Ordering::Relaxed);
        crate::fisiologia::INUTIL.store(self.leyes.inutil, std::sync::atomic::Ordering::Relaxed);
        let mut fen = analizar(&cuerpo, adn.len());
        // el costo de vivir se arma con las leyes del mundo (con los pesos en 1000 da lo mismo que antes, salvo redondeo por partes)
        if (self.leyes.costo_celula, self.leyes.costo_fabricar, self.leyes.costo_cara) != (1000, 1000, 1000) {
            fen.costo = (fen.costo_celulas * self.leyes.costo_celula + fen.costo_fabricar * self.leyes.costo_fabricar + fen.costo_caras * self.leyes.costo_cara) / 1000;
        }
        let rep = reproduccion(&cuerpo, fen.cavidades);
        let sis = construir(&cuerpo, &fen.expuesta);
        self.reloj[2] += t2.elapsed();
        let n = cuerpo.celulas.len() as i64;
        let media = |i: usize| cuerpo.celulas.iter().map(|c| c[i].max(0) as i64).sum::<i64>() / n;
        let mut prop = cuerpo.atomos;
        for e in 0..N_ELEM { prop[e] /= n as u64; }
        let fi = Ficha { tol_frio: media(22), tol_calor: media(23), tol_seco: media(24) + media(21), pega: media(9) + media(38), crianza: 1000 + ((fen.cavidades * 2 + fen.bolsillos) as u64 * 1000 + (media(9) + media(38)).max(0) as u64 * 3).min(fen.reserva.max(0) as u64 * 10), pref: [media(4), media(4), media(3), media(5)], senal: rep.emite, tope_e: (if self.leyes.reserva > 0 { 0 } else { fen.reserva / 2 }) + crate::prueba::k(crate::prueba::TOPE, fen.costo * 8) + self.leyes.e_celula * 2, extra_e: fen.reserva * self.leyes.reserva / 1000, ing: [0; 4], alto_ef: if self.leyes.sosten > 0 { fen.alto.min(2 + (fen.aguante / self.leyes.sosten) as usize) } else { fen.alto }, prop, e_prop: fen.costo * 4 / n + 1, genes: g.genes.len(), esp, adn: Adn::nuevo(&adn), cuerpo, fen, rep, sis, refs: 0 };
        Some(fi)
    }

    fn soltar(&mut self, f: u32) {
        let fi = &mut self.fichas[f as usize];
        fi.refs -= 1;
        if fi.refs == 0 {
            let adn = std::mem::take(&mut fi.adn).bases();
            vaciar_ficha(fi);
            let h = huella_adn(&adn);
            if let Some(v) = self.mapa.get_mut(&h) { v.retain(|&i| i != f); if v.is_empty() { self.mapa.remove(&h); } }
            self.libres.push(f);
        }
    }

    fn nacer(&mut self, f: u32, x: usize, y: usize, e: i64, at: [u64; N_ELEM]) {
        self.fichas[f as usize].refs += 1;
        let sis = self.fichas[f as usize].sis.clone();
        let rumbo = self.r.hasta(4) as u8;
        let k = self.seres.len();
        self.seres.push(Ser { f, x: x as u16, y: y as u16, rumbo, e, stock: [0; N_ELEM], at, frac: 0, edad: 0, sis, cria: None, avance: 0, premio: 0, suelta: false, vivo: true, recorrido: 0, rapidez: 0, crias: 0, id: self.prox_id, pegado: 0 });
        self.prox_id += 1;
        self.medir(k);
    }

    fn medir(&mut self, i: usize) {
        let obj = &self.fichas[self.seres[i].f as usize].cuerpo.atomos;
        let s = &mut self.seres[i];
        if (0..N_ELEM).all(|e| s.at[e] >= obj[e]) { s.frac = 1000; return; }
        let (a, t): (u128, u128) = (s.at.iter().map(|&v| v as u128).sum(), obj.iter().map(|&v| v as u128).sum());
        s.frac = ((a * 1000 / t.max(1)) as i64).clamp(1, 999);
    }

    /// de cuántas células suelta este padre a esta cría: lo que puede criar dentro, sin pasar del cuerpo de la cría
    fn porcion(&self, padre: usize, cria: usize) -> u64 {
        self.crianza_forzada.unwrap_or(self.fichas[padre].crianza).min(self.fichas[cria].fen.celulas as u64 * 1000).max(1000)
    }

    /// qué átomos le faltan: para terminar de crecer, o (ya adulto) para la célula que será su cría
    fn falta(&self, i: usize) -> [u64; N_ELEM] {
        let s = &self.seres[i];
        let mut f = [0u64; N_ELEM];
        if s.frac < 1000 {
            let obj = &self.fichas[s.f as usize].cuerpo.atomos;
            for e in 0..N_ELEM { f[e] = obj[e].saturating_sub(s.at[e]); }
        } else {
            let k = s.cria.unwrap_or(s.f) as usize;
            let (obj, kk) = (&self.fichas[k].prop, self.porcion(s.f as usize, k));
            for e in 0..N_ELEM { f[e] = (obj[e] * kk / 1000).saturating_sub(s.stock[e]); }
        }
        f
    }

    fn recibir(&mut self, i: usize, e: usize, t: u64) {
        let s = &mut self.seres[i];
        if s.frac < 1000 { s.at[e] += t } else { s.stock[e] += t }
    }

    pub fn luz(&self, y: usize) -> i64 {
        let (lat, sur, est) = self.clima(y);
        (1600 - crate::prueba::k(crate::prueba::CLIMA, lat * 11 / 10) + sur * est * lat / 2500).max(0)
    }
    /// luz que llega al fondo de un lugar: el agua profunda la apaga; el polvo de un impacto, también
    pub fn restos_energia(&self, c: usize) -> i64 { self.restos_e[c] }

    /// Estado de un ser, para diagnosticar por qué no se reproduce.
    pub fn informe_ser(&self, i: usize) -> String {
        let s = &self.seres[i];
        let fi = &self.fichas[s.f as usize];
        let c = s.y as usize * self.w + s.x as usize;
        let falta = self.falta(i);
        let k = s.cria.unwrap_or(s.f) as usize;
        let kk = self.porcion(s.f as usize, k);
        let peor = (0..N_ELEM).max_by_key(|&e| falta[e]).unwrap_or(0);
        format!("edad {} días, crecido {}, energía {} de tope {}, células {}, luz {} gasto {}, altura del lugar {}, luz del lugar {}, vecinos {}, cría concebida {}, porción {}, energía que pide la cría {}, elementos que aún le faltan {} (el peor: nº {} falta {} y el suelo tiene {})",
            s.edad, s.frac, s.e, fi.tope_e, fi.fen.celulas, fi.fen.capta_luz, fi.fen.costo, self.altura(c), self.luz_c(c), self.ocup[c].len(), s.cria.is_some(), kk, self.fichas[k].e_prop * kk as i64 / 1000 + self.leyes.e_celula * kk as i64 / 1000, falta.iter().filter(|&&v| v > 0).count(), peor, falta[peor], self.suelo[c][peor])
    }

    /// altura de un lugar sobre el nivel del mar de hoy
    pub fn franja_de(&self, c: usize) -> usize { let a = self.altura(c); if a >= 0 { 0 } else if a >= -150 { 1 } else if a >= -350 { 2 } else { 3 } }
    pub fn altura(&self, c: usize) -> i64 { self.alt[c] as i64 - self.perillas.mar }

    pub fn luz_c(&self, c: usize) -> i64 {
        let mut l = self.luz(c / self.w) * self.perillas.luz / 1000;
        if self.leyes.parches > 0 {
            // nubes: cada bloque de 6×6 lugares cambia de luz cada 20 días, sin regla que se pueda heredar
            let (bx, by, epoca) = ((c % self.w) as u64 / 6, (c / self.w) as u64 / 6, self.dia / 20);
            let mut z = bx.wrapping_mul(0x9E3779B97F4A7C15) ^ by.wrapping_mul(0xC2B2AE3D27D4EB4F) ^ epoca.wrapping_mul(0x165667B19E3779F9);
            z ^= z >> 31; z = z.wrapping_mul(0xBF58476D1CE4E5B9); z ^= z >> 29;
            let p = self.leyes.parches.clamp(0, 1000);
            l = l * (1000 - p + (z % (2 * p as u64 + 1)) as i64) / 1000;
        }
        let a = self.altura(c);
        // el agua apaga la luz con la profundidad: abajo de unos 500 casi no llega nada
        if a < 0 { l = l * self.leyes.oscuridad / (self.leyes.oscuridad + a * a); }
        if self.dia < self.polvo_hasta {
            // la penumbra de un impacto cubre una región, no el mundo entero: siempre queda refugio
            let (x, y) = ((c % self.w) as i64, (c / self.w) as i64);
            let dx = (x - self.polvo_en.0).abs().min(self.w as i64 - (x - self.polvo_en.0).abs());
            if dx * dx + (y - self.polvo_en.1) * (y - self.polvo_en.1) <= 144 { l /= 2; }
        }
        l
    }
    pub fn temp_c(&self, c: usize) -> i64 {
        self.temp(c / self.w) + self.perillas.calor - self.altura(c).max(0) / 3 - if self.dia < self.hielo_hasta { 150 } else { 0 }
    }
    pub fn temp(&self, y: usize) -> i64 {
        let (lat, sur, est) = self.clima(y);
        800 - crate::prueba::k(crate::prueba::CLIMA, lat * 7 / 10) + sur * est * lat / 4000
    }
    /// latitud (0 en el ecuador, 1000 en el polo), hemisferio y estación (-1000 a 1000)
    fn clima(&self, y: usize) -> (i64, i64, i64) {
        let d = 2 * y as i64 + 1 - self.h as i64;
        let fase = (self.dia % DIAS_ANO) as i64 * 4000 / DIAS_ANO as i64; // 0..4000
        let est = if fase < 2000 { fase - 1000 } else { 3000 - fase };
        (d.abs() * 1000 / self.h as i64, d.signum(), est)
    }

    fn vecina(&self, x: usize, y: usize, rumbo: u8) -> (usize, usize) {
        match rumbo % 4 {
            0 => (x, y.saturating_sub(1)),
            1 => ((x + 1) % self.w, y),
            2 => (x, (y + 1).min(self.h - 1)),
            _ => ((x + self.w - 1) % self.w, y),
        }
    }

    /// cuánta de la materia del mundo sigue libre en el suelo, por elemento (por mil)
    pub fn suelo_libre(&self) -> Vec<u64> {
        let t = self.materia();
        (0..N_ELEM).map(|e| { let s: u128 = (0..self.w * self.h).map(|c| self.suelo[c][e] as u128).sum(); (s * 1000 / t[e].max(1)) as u64 }).collect()
    }

    /// suma exacta de átomos de cada elemento en todo el mundo
    pub fn materia(&self) -> [u128; N_ELEM] {
        let mut t = [0u128; N_ELEM];
        for c in 0..self.w * self.h { for e in 0..N_ELEM { t[e] += self.suelo[c][e] as u128 + self.restos[c][e] as u128 + self.concha[c][e] as u128; } }
        for s in &self.seres { for e in 0..N_ELEM { t[e] += s.at[e] as u128 + s.stock[e] as u128; } }
        t
    }

    /// (huésped, anfitrión) de los pegados cuyo anfitrión sigue en la lista; suelta a los demás
    fn pares_pegados(&mut self) -> Vec<(usize, usize)> {
        let mut idx: HashMap<u64, usize> = HashMap::new();
        for s in self.seres.iter() { if s.pegado == 0 { continue; } idx.insert(s.pegado, usize::MAX); }
        if idx.is_empty() { return Vec::new(); }
        for (i, s) in self.seres.iter().enumerate() { if let Some(v) = idx.get_mut(&s.id) { *v = i; } }
        let mut pares = Vec::new();
        for g in 0..self.seres.len() {
            let p = self.seres[g].pegado;
            if p == 0 { continue; }
            match idx.get(&p) { Some(&a) if a != usize::MAX && self.seres[a].vivo => { let (x, y) = (self.seres[a].x, self.seres[a].y); self.seres[g].x = x; self.seres[g].y = y; pares.push((g, a)); } _ => { self.seres[g].pegado = 0; } }
        }
        pares
    }

    /// a salvo de este cazador: su anfitrión está vivo en el mismo lugar y es más grande que el cazador
    /// (un cazador más grande que el anfitrión no le teme y lo arranca de su superficie)
    fn pegado_a_salvo(&self, v: usize, cazador: usize) -> bool {
        let (x, y, p) = (self.seres[v].x, self.seres[v].y, self.seres[v].pegado);
        let c = y as usize * self.w + x as usize;
        let mc = self.fichas[self.seres[cazador].f as usize].fen.celulas as i64 * self.seres[cazador].frac;
        self.ocup[c].iter().any(|&o| { let s = &self.seres[o as usize]; s.id == p && s.vivo && self.fichas[s.f as usize].fen.celulas as i64 * s.frac > mc })
    }

    /// Una vez al día: lo que se pasan los pegados, quién se suelta y quién se pega.
    fn simbiosis_dia(&mut self, n0: usize, pares: &[(usize, usize)]) {
        let ley = self.leyes.simbiosis;
        for &(g, a) in pares {
            if !self.seres[g].vivo || !self.seres[a].vivo { self.seres[g].pegado = 0; continue; }
            let (fg, fa) = (self.seres[g].f as usize, self.seres[a].f as usize);
            // dar: lo que su superficie secreta va al anfitrión (le cuesta al huésped)
            let da = (self.fichas[fg].fen.secrecion * self.seres[g].frac / 1000 * ley / 1000).min(self.seres[g].e.max(0) / 10);
            if da > 0 { self.seres[g].e -= da; self.seres[a].e += da; self.simb[1] += da; }
            // chupar: con canales le saca al anfitrión, frenado por su coraza y su defensa
            let saca = (self.fichas[fg].fen.chupa * self.seres[g].frac / 1000 * ley / 1000 - self.fichas[fa].fen.coraza / 4 - self.fichas[fa].fen.defensa / 4).min(self.seres[a].e.max(0) / 10);
            if saca > 0 { self.seres[a].e -= saca; self.seres[g].e += saca; self.simb[2] += saca; }
            self.simb[0] += 1;
            // se suelta si ya no es chico al lado de su anfitrión, y de vez en cuando sin más
            let (mg, ma) = (self.fichas[fg].fen.celulas as i64 * self.seres[g].frac, self.fichas[fa].fen.celulas as i64 * self.seres[a].frac);
            if mg * 2 > ma || self.r.prob(1, 200) { self.seres[g].pegado = 0; }
        }
        // pegarse: un ser libre, chico y pegajoso se adhiere a uno grande del mismo lugar que no es de los suyos
        let mut huespedes: HashMap<u64, u32> = HashMap::new();
        for &(g, _) in pares { if self.seres[g].pegado != 0 { *huespedes.entry(self.seres[g].pegado).or_insert(0) += 1; } }
        for i in 0..n0 {
            if !self.seres[i].vivo || self.seres[i].pegado != 0 { continue; }
            let fi = self.seres[i].f as usize;
            let pega = self.fichas[fi].pega.clamp(0, 1000) as u32;
            if pega == 0 || !self.r.prob(pega / 4, 1000) { continue; }
            let c = self.seres[i].y as usize * self.w + self.seres[i].x as usize;
            if self.ocup[c].len() < 2 { continue; }
            let v = self.ocup[c][self.r.hasta(self.ocup[c].len() as u32) as usize] as usize;
            if v == i || !self.seres[v].vivo || self.seres[v].pegado != 0 { continue; }
            let fv = self.seres[v].f as usize;
            let (mi, mv) = (self.fichas[fi].fen.celulas as i64 * self.seres[i].frac, self.fichas[fv].fen.celulas as i64 * self.seres[v].frac);
            if mi * 2 > mv || es_propio(&self.fichas[fi].cuerpo, &self.fichas[fv].cuerpo) { continue; }
            // en la superficie del anfitrión cabe un huésped cada seis caras expuestas, y su reconocimiento de lo
            // ajeno (defensa) lo despega antes de que se afirme
            let cabe = (self.fichas[fv].fen.superficie as u32 / 6).max(1);
            let id_v = self.seres[v].id;
            if *huespedes.get(&id_v).unwrap_or(&0) >= cabe { continue; }
            let def = self.fichas[fv].fen.defensa.max(0) as u32;
            if !self.r.prob(1000, 1000 + def) { continue; }
            *huespedes.entry(id_v).or_insert(0) += 1;
            self.seres[i].pegado = id_v;
        }
    }

    fn morir(&mut self, i: usize) {
        let s = &mut self.seres[i];
        if !s.vivo { return; }
        s.vivo = false;
        let clase = match self.fichas[s.f as usize].fen.celulas { 0..=1 => 0, 2..=3 => 1, 4..=9 => 2, _ => 3 };
        if s.frac >= 1000 { self.diag[clase][0] += 1; self.diag[clase][1] += s.crias as u64; self.diag[clase][2] += s.edad as u64; } else { self.diag[clase][3] += 1; }
        let c = s.y as usize * self.w + s.x as usize;
        let fi = &self.fichas[s.f as usize];
        // la parte rígida del cuerpo queda como concha (hasta cuatro quintos si todo él es rígido)
        let dura = if self.leyes.concha > 0 { (fi.fen.aguante * 800 / (fi.fen.celulas.max(1) as i64 * 1000)).clamp(0, 800) as u64 } else { 0 };
        for e in 0..N_ELEM { let d = s.at[e] * dura / 1000; self.concha[c][e] += d; self.restos[c][e] += s.at[e] - d + s.stock[e]; s.stock[e] = 0; s.at[e] = 0; }
        let deja = fi.cuerpo.celulas.len() as i64 * self.leyes.e_celula * s.frac / 1000 + s.e.max(0);
        self.restos_e[c] += deja;
        self.restos_cuenta[0] += deja;
        for k in 0..N_FIRMA { self.restos_firma[c][k] += fi.cuerpo.firma_material[k] / 1000 * s.frac / 1000; }
    }

    /// Rehace la lista de quién está en cada lugar y cuánta materia viva hay ahí.
    fn lugares(&mut self, n0: usize) -> Vec<i64> {
        for o in &mut self.ocup { o.clear(); }
        let mut masa = vec![0i64; self.w * self.h];
        for i in 0..n0 {
            let s = &self.seres[i];
            if !s.vivo { continue; }
            let c = s.y as usize * self.w + s.x as usize;
            masa[c] += self.fichas[s.f as usize].fen.celulas as i64 * s.frac / 1000;
            self.ocup[c].push(i as u32);
        }
        masa
    }

    /// Un instante: cada ser siente, decide y se mueve.
    fn instante_conducta(&mut self, n0: usize, masa: &[i64], ac: &mut [Conducta], luz: &[i32], temp: &[i32]) {
        let w = self.w;
        for i in 0..n0 {
            if !self.seres[i].vivo { continue; }
            let (f, x, y, rumbo) = { let s = &self.seres[i]; (s.f as usize, s.x as usize, s.y as usize, s.rumbo) };
            let c = y * w + x;
            let frac = self.seres[i].frac;
            // 1. sentir y actuar
            let mut sal = Salidas::default();
            if !self.sin_conducta && (self.fichas[f].sis.conexiones() > 0 || self.fichas[f].sis.sensores > 0 || self.fichas[f].sis.efectoras > 0) {
                let (ix, iy) = self.vecina(x, y, rumbo + 3);
                let (dx, dy) = self.vecina(x, y, rumbo + 1);
                let (ci, cd) = (iy * w + ix, dy * w + dx);
                let est = [[luz[ci], luz[cd]],
                    // olor: materia muerta y seres vivos del lugar vecino
                    [crate::prueba::k(crate::prueba::SENTIDOS, self.restos_e[ci] / 4 + self.ocup[ci].len() as i64 * 60).clamp(0, 1000) as i32, crate::prueba::k(crate::prueba::SENTIDOS, self.restos_e[cd] / 4 + self.ocup[cd].len() as i64 * 60).clamp(0, 1000) as i32],
                    // presión: materia viva del lugar vecino (y la mitad de la del propio) comparada con el propio tamaño
                    { let yo = self.fichas[f].fen.celulas as i64 * frac / 1000 + 1; let p = |k: usize| crate::prueba::k(crate::prueba::SENTIDOS, (masa[k] + masa[c] / 2) * 40 / yo).clamp(0, 1000) as i32; [p(ci), p(cd)] },
                    [temp[ci], temp[cd]]];
                let est = if self.ciego { [[0; 2]; 4] } else { est };
                let premio = if self.sin_aprender { 0 } else { self.seres[i].premio };
                sal = self.seres[i].sis.paso(&est, premio);
                self.cuenta.pasos += 1;
            }
            // 2. moverse: el empuje sale de células que se contraen; girar, de la diferencia entre lados
            let fen = &self.fichas[f].fen;
            let total = sal.empuje[0] + sal.empuje[1];
            let mut gasto_mov = 0;
            self.seres[i].rapidez = 0;
            ac[i].suelta = sal.efecto[4] > 0;
            ac[i].entrega = sal.efecto[5];
            if total > 0 && fen.anclaje <= fen.empuje {
                let s = &mut self.seres[i];
                if sal.giro().abs() * 3 > total { s.rumbo = (s.rumbo + if sal.giro() > 0 { 3 } else { 1 }) % 4; }
                // con empuje moderado se cruza un lugar en pocos días
                s.rapidez = total * 750 / (fen.celulas as i64 * 40 + fen.ancho as i64 * 60 + 1);
                s.avance += s.rapidez;
                gasto_mov = sal.esfuerzo / 10 * self.leyes.mover / 1000;
                if s.avance >= 1000 {
                    s.avance -= 1000;
                    let (nx, ny) = (s.x as usize, s.y as usize);
                    let r = s.rumbo;
                    let (nx, ny) = self.vecina(nx, ny, r);
                    let s = &mut self.seres[i];
                    s.x = nx as u16; s.y = ny as u16;
                    s.recorrido += 1;
                }
            }
            ac[i].gasto += (sal.gasto + gasto_mov) / INSTANTES as i64;
        }
    }

    /// Un instante: atacar y tragar entre los que están ahora en el mismo lugar.
    fn instante_caza(&mut self, n0: usize, ac: &mut [Conducta]) {
        let w = self.w;
        for i in 0..n0 {
            if !self.seres[i].vivo { continue; }
            let f = self.seres[i].f as usize;
            let frac = self.seres[i].frac;
            let c2 = self.seres[i].y as usize * w + self.seres[i].x as usize;
            // 4. atacar: toxinas y pinchos dañan a otro del mismo lugar si su química lo alcanza y su coraza no lo frena
            let fen = &self.fichas[f].fen;
            let arma = (fen.toxina + fen.pinchos) / 4;
            if arma > 0 && fen.digiere > 0 && self.ocup[c2].len() > 1 {
                let v = self.ocup[c2][self.r.hasta(self.ocup[c2].len() as u32) as usize] as usize;
                if v != i && self.seres[v].vivo && self.seres[v].x == self.seres[i].x && self.seres[v].y == self.seres[i].y && !es_propio(&self.fichas[f].cuerpo, &self.fichas[self.seres[v].f as usize].cuerpo) {
                    let fv = self.seres[v].f as usize;
                    // lo que rompe moléculas sirve para casi cualquier materia viva (un tercio de su fuerza); el buen encaje la multiplica
                    let d = (350 + encaje(&self.fichas[f].cuerpo.firma_digestiva, &self.fichas[fv].cuerpo.firma_material) * 2).min(1000);
                    let dano = (arma * d / 1000 - self.fichas[fv].fen.coraza / 4) / 2;
                    if dano > 0 {
                        self.seres[v].e -= dano;
                        if self.seres[v].e < 0 { self.morir(v); self.cuenta.muertos_ataque += 1; if self.fichas[fv].esp == 1 { self.causas2[2] += 1; } }
                    }
                }
            }
            // 4a. chupar: con canales en la superficie se le saca energía a un cuerpo vivo más grande, sin matarlo
            if self.leyes.chupar > 0 && self.fichas[f].fen.chupa > 0 && self.ocup[c2].len() > 1 {
                let v = self.ocup[c2][self.r.hasta(self.ocup[c2].len() as u32) as usize] as usize;
                let fv = self.seres[v].f as usize;
                if v != i && self.seres[v].vivo && self.seres[v].x == self.seres[i].x && self.seres[v].y == self.seres[i].y
                    && self.fichas[fv].fen.celulas as i64 * self.seres[v].frac > self.fichas[f].fen.celulas as i64 * frac
                    && !es_propio(&self.fichas[f].cuerpo, &self.fichas[fv].cuerpo) {
                    let d = (350 + encaje(&self.fichas[f].cuerpo.firma_digestiva, &self.fichas[fv].cuerpo.firma_material) * 2).min(1000);
                    let saca = (self.fichas[f].fen.chupa * frac / 1000 * d / 1000 * self.leyes.chupar / 1000 - self.fichas[fv].fen.coraza / 4 - self.fichas[fv].fen.defensa / 4).min(self.seres[v].e / 10);
                    if saca > 0 {
                        self.seres[v].e -= saca;
                        ac[i].gana += saca;
                        self.fichas[f].ing[3] += saca;
                        self.chupado[0] += 1; self.chupado[1] += saca;
                    }
                }
            }
            // 4b. tragarse entero a otro: solo si cabe (tres veces más chico) y su química y su coraza lo permiten
            //     quien se mueve se cruza con más seres; y una presa más rápida que su cazador suele escapar
            let mi_rapidez = self.seres[i].rapidez;
            // un cuerpo con más superficie barre más agua: más encuentros por instante
            for _barrido in 0..1 + (self.fichas[f].fen.superficie as i64 * frac / self.leyes.barrido.max(1)).min(4) {
            let fen = &self.fichas[f].fen;
            let mis_celulas = fen.celulas as i64 * frac;
            if fen.digiere > 0 && mis_celulas >= 3000 && self.ocup[c2].len() > 1 {
                let v = self.ocup[c2][self.r.hasta(self.ocup[c2].len() as u32) as usize] as usize;
                let fv = self.seres[v].f as usize;
                // solo se atrapa a quien sigue en el mismo lugar: irse a tiempo es escapar
                if v != i && self.seres[v].vivo && self.seres[v].x == self.seres[i].x && self.seres[v].y == self.seres[i].y && self.fichas[fv].fen.celulas as i64 * self.seres[v].frac * self.leyes.tragar_tamano / 1000 <= mis_celulas
                    // con digestión interna, solo cabe lo que entra en el buche (sin buche, apenas una célula)
                    && (self.leyes.intestino == 0 || self.fichas[fv].fen.celulas as i64 * self.seres[v].frac <= (1 + 2 * fen.buche as i64) * 1000)
                    // entre conchas hay donde esconderse
                    && (self.leyes.concha == 0 || { let cc: u64 = self.concha[c2].iter().sum(); cc == 0 || !self.r.prob(cc.min(1 << 30) as u32, (cc.min(1 << 30) as u32).saturating_add(self.leyes.concha.clamp(1, 1 << 30) as u32)) })
                    // quien va pegado a un anfitrión vivo del mismo lugar está a salvo
                    && !(self.seres[v].pegado != 0 && self.pegado_a_salvo(v, i))
                    // no se traga a quien reconoce como de los suyos
                    && !es_propio(&self.fichas[f].cuerpo, &self.fichas[fv].cuerpo)
                    && (self.seres[v].rapidez <= mi_rapidez || self.r.prob((mi_rapidez + 50) as u32, (self.seres[v].rapidez + 50) as u32)) {
                    // lo que rompe moléculas sirve para casi cualquier materia viva (un tercio de su fuerza); el buen encaje la multiplica
                    let d = (350 + encaje(&self.fichas[f].cuerpo.firma_digestiva, &self.fichas[fv].cuerpo.firma_material) * 2).min(1000);
                    if fen.digiere * frac / 1000 * d / 1000 > self.fichas[fv].fen.coraza / 4 + 20 {
                        let cv = self.seres[v].y as usize * w + self.seres[v].x as usize;
                        let botin = ((self.fichas[fv].fen.celulas as i64 * self.leyes.e_celula * self.seres[v].frac / 1000 + self.seres[v].e.max(0)) * d / 1000 * self.leyes.comer_rinde / 1000).max(0);
                        self.morir(v);
                        self.cuenta.tragados += 1;
                        if self.fichas[fv].esp == 1 { self.causas2[3] += 1; }
                        // con digestión interna, lo tragado rinde según el intestino: sin él se aprovecha un quinto
                        let botin = if self.leyes.intestino > 0 { botin * (200 + self.fichas[f].fen.intestino * frac / 1000 * self.leyes.intestino / 1000).min(1500) / 1000 } else { botin };
                        let botin = botin.min(self.restos_e[cv]);
                        self.restos_e[cv] -= botin;
                        // tragarse a un ser venenoso hace daño: la defensa química existe, pero fabricar veneno cuesta
                        let veneno = self.fichas[fv].fen.toxina * self.seres[v].frac / 1000;
                        ac[i].gana += botin - veneno;
                        self.energia[2] += botin;
                        { let ci = self.seres[i].y as usize * w + self.seres[i].x as usize; let fr = self.franja_de(ci); self.franja[fr][2] += botin; self.fichas[f].ing[2] += botin; }
                        let falta = self.falta(i);
                        for e in 0..N_ELEM {
                            let t = falta[e].min(self.restos[cv][e] / 2);
                            self.restos[cv][e] -= t; self.recibir(i, e, t);
                        }
                    }
                }
            }
            }
        }
    }

    pub fn un_dia(&mut self) {
        let (w, h) = (self.w, self.h);
        // luz tomada en cada lugar, separada por la altura de quien la toma: el alto da sombra al bajo
        let mut capta = vec![[0i64; LADO + 1]; w * h];
        for s in self.seres.iter() {
            let c = s.y as usize * w + s.x as usize;
            let fe = &self.fichas[s.f as usize].fen;
            capta[c][self.fichas[s.f as usize].alto_ef.min(LADO)] += fe.capta_luz * s.frac / 1000;
        }
        let n0 = self.seres.len();
        // huéspedes: quien va pegado a otro está donde está su anfitrión; si el anfitrión ya no está, queda libre
        let pares: Vec<(usize, usize)> = if self.leyes.simbiosis > 0 { self.pares_pegados() } else { Vec::new() };
        let mut nacen: Vec<(u32, usize, usize, i64, [u64; N_ELEM])> = Vec::new();
        // el día tiene varios instantes de conducta: en cada uno todos sienten, deciden y se mueven, y
        // después se caza entre los que quedaron en el mismo lugar. Reaccionar a tiempo es escapar.
        let mut ac = vec![Conducta::default(); n0];
        // la luz y la temperatura de cada lugar no cambian dentro del día: se calculan una vez
        let luz_hoy: Vec<i32> = (0..w * h).map(|c| self.luz_c(c).min(1600) as i32 * 5 / 8).collect();
        let temp_hoy: Vec<i32> = (0..w * h).map(|c| self.temp_c(c).clamp(0, 1000) as i32).collect();
        for _ in 0..INSTANTES {
            let t0 = std::time::Instant::now();
            let masa = self.lugares(n0);
            let t1 = std::time::Instant::now();
            self.instante_conducta(n0, &masa, &mut ac, &luz_hoy, &temp_hoy);
            for &(g, a) in &pares { if self.seres[g].vivo && self.seres[a].vivo { let (x, y) = (self.seres[a].x, self.seres[a].y); let s = &mut self.seres[g]; s.x = x; s.y = y; s.rapidez = 0; } }
            let t2 = std::time::Instant::now();
            self.lugares(n0);
            let t3 = std::time::Instant::now();
            self.instante_caza(n0, &mut ac);
            self.reloj_dia[0] += t2 - t1; self.reloj_dia[1] += t3.elapsed(); self.reloj_dia[2] += (t1 - t0) + (t3 - t2);
        }
        self.lugares(n0);
        if self.leyes.simbiosis > 0 { self.simbiosis_dia(n0, &pares); }
        let t_resto = std::time::Instant::now();
        for i in 0..n0 {
            if !self.seres[i].vivo { continue; }
            let f = self.seres[i].f as usize;
            let e0 = self.seres[i].e;
            let frac = self.seres[i].frac;
            // quien no se agarra al fondo puede ser arrastrado por el agua
            let aqui = self.seres[i].y as usize * w + self.seres[i].x as usize;
            if self.altura(aqui) < 0 && self.fichas[f].fen.anclaje == 0 && self.r.prob(1, 50) {
                let d = self.r.hasta(4) as u8;
                let (nx, ny) = self.vecina(self.seres[i].x as usize, self.seres[i].y as usize, d);
                if self.altura(ny * w + nx) < 0 {
                    let s = &mut self.seres[i];
                    s.x = nx as u16; s.y = ny as u16;
                }
            }
            let (x, y) = (self.seres[i].x as usize, self.seres[i].y as usize);
            let c2 = y * w + x;
            // 3. energía: luz (compartida con quienes están en el mismo lugar) y digestión de restos
            let fen = &self.fichas[f].fen;
            let alto_ef = self.fichas[f].alto_ef;
            let sombra: i64 = (1..=LADO).map(|a| if a >= alto_ef { capta[c2][a] } else { capta[c2][a] / 4 }).sum();
            let capta = if self.leyes.estorbo > 0 { let epc = fen.empuje / fen.celulas.max(1) as i64; fen.capta_luz * self.leyes.estorbo / (self.leyes.estorbo + epc) } else { fen.capta_luz };
            let de_luz = capta * frac / 1000 * self.luz_c(c2) / 1000 * self.leyes.luz_lugar / (self.leyes.luz_lugar + sombra) * self.leyes.luz_rinde / 1000;
            self.energia[0] += de_luz;
            let fr = self.franja_de(c2);
            self.franja[fr][0] += de_luz; self.franja[fr][3] += 1; self.franja[fr][4] += fen.celulas as i64 * frac / 1000;
            let ing_luz = de_luz; let mut ing_restos = 0i64;
            let mut gana = ac[i].gana + de_luz;
            if fen.digiere > 0 && self.restos_e[c2] > 0 {
                let d = (350 + encaje(&self.fichas[f].cuerpo.firma_digestiva, &self.restos_firma[c2]) * 2).min(1000);
                let come = (fen.digiere * frac / 1000 * d / 1000 * self.leyes.comer_rinde / 1000).min(self.restos_e[c2]);
                self.restos_e[c2] -= come;
                gana += come;
                self.energia[1] += come;
                self.franja[fr][1] += come; ing_restos = come;
                // con la energía vienen los átomos que le faltan
                let falta = self.falta(i);
                for e in 0..N_ELEM {
                    let t = falta[e].min(self.restos[c2][e] / 10);
                    self.restos[c2][e] -= t; self.recibir(i, e, t);
                }
            }
            // 5. gasto: vivir, pensar, moverse, y aguantar frío o calor para los que no está hecho
            let fi = &self.fichas[f];
            let t = self.temp_c(c2);
            // fuera del agua hay que aguantar la sequedad
            let seco = if self.altura(c2) >= 0 { (crate::prueba::k(crate::prueba::MALESTAR, 300) - fi.tol_seco / 4).max(0) } else { 0 };
            let (frio, calor) = (crate::prueba::k(crate::prueba::MALESTAR, 400), 1100 - crate::prueba::k(crate::prueba::MALESTAR, 400));
            let mal = (frio - t - fi.tol_frio / 4).max(0) + (t - calor - fi.tol_calor / 4).max(0) + seco;
            let gasto = (fi.fen.costo * frac / 1000).max(1) * (1000 + 2 * mal) / 1000 * self.leyes.costo_vida / 1000 + ac[i].gasto * frac / 1000;
            let tope = (fi.tope_e * frac / 1000).max(fi.e_prop * 2);
            self.franja[fr][5] += gasto;
            let (tope_extra, _) = (fi.extra_e, 0);
            self.fichas[f].ing[0] += ing_luz; self.fichas[f].ing[1] += ing_restos;
            {
                let s = &mut self.seres[i];
                s.e = (s.e + gana - gasto).min(tope + tope_extra * frac / 1000);
                s.premio = (s.e - e0).clamp(-1000, 1000) as i32;
                s.edad += 1;
                s.suelta = ac[i].suelta;
            }
            if self.seres[i].e < 0 { self.morir(i); self.cuenta.muertos_hambre += 1; if self.fichas[f].esp == 1 { self.causas2[0] += 1; } continue; }
            if self.r.prob(self.leyes.mort_base.max(0) as u32 + self.seres[i].edad / self.leyes.mort_edad.max(1) as u32, 100_000) { self.morir(i); self.cuenta.muertos_edad += 1; if self.fichas[f].esp == 1 { self.causas2[1] += 1; } continue; }
            // 6. tomar del suelo los átomos que le faltan
            // cuanto más cuerpo tiene, más rápido toma (y crecer cuesta energía: solo crece si le sobra)
            let falta = self.falta(i);
            // crecer cuesta la energía que queda guardada en cada célula nueva: solo crece si le alcanza
            let n_cel = self.fichas[f].fen.celulas as i64;
            if frac >= 1000 || self.seres[i].e > crate::prueba::k(crate::prueba::CRECER, tope / 4) + n_cel * self.leyes.e_celula / 10 {
                for e in 0..N_ELEM {
                    let ritmo = self.seres[i].at[e] / self.leyes.toma_dias.max(1) as u64 + self.fichas[f].prop[e] / 4 + 1;
                    let t = falta[e].min(ritmo).min(self.suelo[c2][e] / 8);
                    self.suelo[c2][e] -= t; self.recibir(i, e, t);
                }
                if frac < 1000 {
                    self.medir(i);
                    let crecio = self.seres[i].frac - frac;
                    self.seres[i].e -= crecio * n_cel * self.leyes.e_celula / 1000;
                }
            }
            // 7. reproducirse
            if frac >= 1000 && self.seres[i].cria.is_none() && self.seres[i].e > crate::prueba::k(crate::prueba::CRECER, tope / 2) {
                let mut adn = self.fichas[f].adn.bases();
                // si en el lugar hay adultos que están soltando células reproductoras y se reconocen con este,
                // toma las de uno: el que mejor se percibe con los sentidos propios (color, luz, electricidad, sustancias)
                let mut mejor: Option<(i64, usize)> = None;
                let (mut cand, mut nmin, mut nmax) = (0u64, i64::MAX, i64::MIN);
                for k in 0..self.ocup[c2].len().min(8) {
                    let o = self.ocup[c2][k] as usize;
                    if o == i || !self.seres[o].vivo || !self.seres[o].suelta || self.seres[o].frac < 1000 || self.seres[o].x as usize != x || self.seres[o].y as usize != y { continue; }
                    let fo = self.seres[o].f as usize;
                    if fo == f || reconocimiento(&self.fichas[f].cuerpo, &self.fichas[fo].cuerpo) < (crate::prueba::k(crate::prueba::RECONOCE, 500) as i32) { continue; }
                    let nota = if self.sin_preferencia { 0 } else { (0..4).map(|q| self.fichas[f].pref[q] * self.fichas[fo].senal[q]).sum() };
                    cand += 1; nmin = nmin.min(nota); nmax = nmax.max(nota);
                    if mejor.map_or(true, |m| nota > m.0) { mejor = Some((nota, fo)); }
                }
                if cand > 0 { self.eleccion[0] += 1; self.eleccion[1] += cand; if nmax > nmin { self.eleccion[2] += 1; } }
                if let Some((_, fo)) = mejor {
                    if let Some(h) = recombinar(&self.fichas[f].adn.bases(), &self.fichas[fo].adn.bases(), &mut self.r) { adn = h; self.cuenta.apareados += 1; }
                }
                let fid = self.fichas[f].rep.fidelidad;
                let ritmo = crate::prueba::k(crate::prueba::MUTACION, self.perillas.mutacion).clamp(0, 10_000) as u64;
                mutar(&mut adn, &mut self.r, fid, ritmo);
                let esp = self.fichas[f].esp;
                match self.ficha(adn, esp) {
                    Some(k) => { self.fichas[k as usize].refs += 1; self.seres[i].cria = Some(k); }
                    None => { self.seres[i].e -= self.fichas[f].fen.costo; self.cuenta.concepciones_fallidas += 1; }
                }
            }
            if let Some(k) = self.seres[i].cria {
                // la cría se suelta del tamaño que el padre pudo criar dentro: más grande cuesta más y tarda más
                let kk = self.porcion(f, k as usize);
                let (mut at, e_cria) = (self.fichas[k as usize].prop, self.fichas[k as usize].e_prop * kk as i64 / 1000);
                for e in 0..N_ELEM { at[e] = at[e] * kk / 1000; }
                let s = &mut self.seres[i];
                if s.e >= e_cria + gasto + self.leyes.e_celula * kk as i64 / 1000 && (0..N_ELEM).all(|e| s.stock[e] >= at[e]) {
                    for e in 0..N_ELEM { s.stock[e] -= at[e]; }
                    // lo que entrega de más a la cría depende de sus células de reserva
                    let extra = (ac[i].entrega).min((s.e - e_cria) / 4).max(0);
                    s.e -= e_cria + extra + self.leyes.e_celula * kk as i64 / 1000;
                    s.cria = None;
                    s.crias += 1;
                    nacen.push((k, x, y, e_cria + extra, at));
                }
            }
        }
        // nacimientos y limpieza
        // dos crías recién soltadas que caen en el mismo lugar pueden fundirse en una sola, si se
        // reconocen, son pegajosas y sus genomas aún pueden cruzarse: así nace una cría de dos padres,
        // con la materia y la energía de las dos
        let mut nacen = nacen;
        let mut j = 0;
        while j < nacen.len() {
            let mut m = j + 1;
            while m < nacen.len() {
                let (a, b) = (nacen[j].0 as usize, nacen[m].0 as usize);
                if nacen[j].1 == nacen[m].1 && nacen[j].2 == nacen[m].2 && a != b
                    && self.r.prob(((self.fichas[a].pega + self.fichas[b].pega) / 4).clamp(0, 1000) as u32, 1000)
                    && reconocimiento(&self.fichas[a].cuerpo, &self.fichas[b].cuerpo) >= (crate::prueba::k(crate::prueba::RECONOCE, 500) as i32) {
                    if let Some(h) = recombinar(&self.fichas[a].adn.bases(), &self.fichas[b].adn.bases(), &mut self.r) {
                        let esp = self.fichas[a].esp;
                        if let Some(z) = self.ficha(h, esp) {
                            self.fichas[z as usize].refs += 1;
                            let otro = nacen.remove(m);
                            let uno = &mut nacen[j];
                            let viejo = uno.0;
                            uno.0 = z; uno.3 += otro.3;
                            for e in 0..N_ELEM { uno.4[e] += otro.4[e]; }
                            self.soltar(viejo); self.soltar(otro.0);
                            self.cuenta.de_dos_padres += 1;
                            break;
                        }
                    }
                }
                m += 1;
            }
            j += 1;
        }
        for (k, x, y, e, at) in nacen {
            // la cría sale a la deriva: la mitad de las veces el agua la lleva a un lugar vecino
            let (x, y) = if self.altura(y * self.w + x) < 0 && self.r.prob(1, 2) { let d = self.r.hasta(4) as u8; let (nx, ny) = self.vecina(x, y, d); if self.altura(ny * self.w + nx) < 0 { (nx, ny) } else { (x, y) } } else { (x, y) };
            self.nacer(k, x, y, e, at);
            self.soltar(k); // la referencia que guardaba el padre
            self.cuenta.nacidos += 1;
        }
        let mut i = 0;
        while i < self.seres.len() {
            if self.seres[i].vivo { i += 1; continue; }
            let s = self.seres.swap_remove(i);
            if let Some(k) = s.cria { self.soltar(k); }
            self.soltar(s.f);
        }
        // los restos resbalan hacia lo más hondo: una parte pasa cada día al vecino más bajo. Así el
        // alimento se junta en las fosas oscuras, lejos de la luz
        let (resb, desh) = (self.leyes.resbala.clamp(0, 1000), self.leyes.deshace.clamp(0, 1000));
        for c in 0..w * h {
            let (x, y) = (c % w, c / w);
            let mut bajo = c;
            for d in 0..4u8 { let (nx, ny) = self.vecina(x, y, d); let k = ny * w + nx; if self.alt[k] < self.alt[bajo] { bajo = k; } }
            if bajo == c { continue; }
            for e in 0..N_ELEM { let t = self.restos[c][e] * resb as u64 / 1000; self.restos[c][e] -= t; self.restos[bajo][e] += t; }
            let t = self.restos_e[c] * resb / 1000; self.restos_e[c] -= t; self.restos_e[bajo] += t;
            for k in 0..N_FIRMA { let t = self.restos_firma[c][k] / 1000 * resb + self.restos_firma[c][k] % 1000 * resb / 1000; self.restos_firma[c][k] -= t; self.restos_firma[bajo][k] += t; }
        }
        // las aguas se mezclan: la materia suelta del suelo se va igualando entre lugares vecinos.
        // Es lo que devuelve a la superficie lo que resbaló a las fosas
        let mez = self.leyes.mezcla.clamp(0, 500) as u64;
        if mez > 0 {
            for c in 0..w * h {
                let (x, y) = (c % w, c / w);
                for d in [1u8, 2u8] {
                    let (nx, ny) = self.vecina(x, y, d);
                    let k = ny * w + nx;
                    if k == c { continue; }
                    for e in 0..N_ELEM {
                        let (a, b) = (self.suelo[c][e], self.suelo[k][e]);
                        if a > b { let t = (a - b) * mez / 2000; self.suelo[c][e] -= t; self.suelo[k][e] += t; }
                        else { let t = (b - a) * mez / 2000; self.suelo[k][e] -= t; self.suelo[c][e] += t; }
                    }
                }
            }
        }
        // los restos se deshacen y vuelven al suelo
        for c in 0..w * h {
            for e in 0..N_ELEM { let t = self.restos[c][e] * desh as u64 / 1000; self.restos[c][e] -= t; self.suelo[c][e] += t; }
            for e in 0..N_ELEM { if self.concha[c][e] > 0 { let t = (self.concha[c][e] * desh as u64 / 10_000).max(1).min(self.concha[c][e]); self.concha[c][e] -= t; self.suelo[c][e] += t; } }
            let pierde = self.restos_e[c] * desh / 1000;
            self.restos_e[c] -= pierde;
            self.restos_cuenta[1] += pierde;
            for k in 0..N_FIRMA { self.restos_firma[c][k] -= self.restos_firma[c][k] / 1000 * desh + self.restos_firma[c][k] % 1000 * desh / 1000; }
        }
        self.reloj_dia[3] += t_resto.elapsed();
        self.dia += 1;
        if self.dia % DIAS_ANO == 0 { self.eventos_del_ano(); }
        if self.dia % (5 * DIAS_ANO) == 0 { self.censo(); }
    }

    /// El mundo entero en bytes. Lo que se deduce del ADN no se guarda.
    pub fn guardar(&self) -> Vec<u8> {
        let mut o = Escritor(Vec::new());
        o.0.extend_from_slice(b"F02MUNDO");
        o.u(20); o.u(self.w as u64); o.u(self.h as u64); o.u(self.dia); o.u(self.r.0);
        o.u(self.hielo_hasta); o.u(self.polvo_hasta); o.i(self.polvo_en.0); o.i(self.polvo_en.1);
        o.u(self.ritmo_eventos as u64); o.u(self.exigencia_cruce as u64);
        let p = &self.perillas;
        o.i(p.luz); o.i(p.calor); o.u(p.eventos as u64); o.i(p.mutacion); o.i(p.mar); o.u(self.actos_hechos); o.u(self.prox_id);
        let mut ley = self.leyes.clone();
        for (_, v) in ley.campos() { o.i(*v); }
        let c = &self.cuenta;
        for v in [c.nacidos, c.de_dos_padres, c.muertos_hambre, c.muertos_edad, c.muertos_ataque, c.muertos_evento, c.tragados, c.concepciones_fallidas, c.pasos, c.apareados] { o.u(v); }
        for k in 0..self.w * self.h {
            o.i(self.alt[k] as i64); o.i(self.restos_e[k]);
            for e in 0..N_ELEM { o.u(self.suelo[k][e]); o.u(self.restos[k][e]); o.u(self.concha[k][e]); }
            for e in 0..N_FIRMA { o.i(self.restos_firma[k][e]); }
        }
        o.u(self.fichas.len() as u64);
        for f in &self.fichas { o.u(f.refs as u64); o.u(f.esp as u64); o.adn(&if f.refs > 0 { f.adn.bases() } else { Vec::new() }); }
        o.u(self.libres.len() as u64);
        for &l in &self.libres { o.u(l as u64); }
        o.u(self.seres.len() as u64);
        for s in &self.seres {
            o.u(s.f as u64); o.u(s.x as u64); o.u(s.y as u64); o.u(s.rumbo as u64); o.i(s.e); o.i(s.frac); o.u(s.edad as u64);
            o.u(s.cria.map_or(0, |k| k as u64 + 1)); o.i(s.avance); o.i(s.rapidez); o.i(s.premio as i64); o.u(s.suelta as u64); o.u(s.recorrido as u64);
            for e in 0..N_ELEM { o.u(s.stock[e]); o.u(s.at[e]); }
            o.u(s.sis.actividad().len() as u64); for &v in s.sis.actividad() { o.i(v as i64); }
            o.u(s.sis.plastico.len() as u64); for &v in &s.sis.plastico { o.i(v as i64); }
            o.u(s.id); o.u(s.pegado);
        }
        o.u(self.especies.len() as u64);
        for e in &self.especies {
            o.u(e.madre.map_or(0, |k| k as u64 + 1)); o.u(e.nace); o.u(e.muere.map_or(0, |k| k + 1)); o.adn(&e.rep_adn.bases()); o.b(e.nombre.as_bytes()); o.u(e.grupo as u64); o.u(e.vivos as u64); o.plan(&e.plan);
            o.u(e.tejidos.len() as u64); for t in &e.tejidos { o.b(t.as_bytes()); }
        }
        o.u(self.grupos.len() as u64);
        for g in &self.grupos { o.b(g.nombre.as_bytes()); o.u(g.nace); o.u(g.de.map_or(0, |k| k as u64 + 1)); o.plan(&g.plan); }
        for lista in [&self.eventos, &self.hitos] { o.u(lista.len() as u64); for (d, t) in lista { o.u(*d); o.b(t.as_bytes()); } }
        let mut v: Vec<&String> = self.vistos.iter().collect();
        v.sort();
        o.u(v.len() as u64); for t in v { o.b(t.as_bytes()); }
        let suma = huella(&o.0);
        o.u(suma);
        o.0
    }

    /// Reconstruye el mundo desde lo guardado. Devuelve None si el archivo está incompleto o dañado.
    /// Solo para experimentos: carga un mundo y le impone otras leyes (los cuerpos se rehacen con ellas).
    pub fn cargar_con_leyes(q: &'a Quimica, datos: &[u8], leyes: Leyes) -> Option<Self> {
        Self::cargar_interno(q, datos, Some(leyes))
    }

    pub fn cargar(q: &'a Quimica, datos: &[u8]) -> Option<Self> {
        Self::cargar_interno(q, datos, None)
    }

    fn cargar_interno(q: &'a Quimica, datos: &[u8], impuestas: Option<Leyes>) -> Option<Self> {
        if datos.len() < 24 || &datos[..8] != b"F02MUNDO" { return None; }
        let (cuerpo, cola) = datos.split_at(datos.len() - 8);
        if u64::from_le_bytes(cola.try_into().ok()?) != huella(cuerpo) { return None; }
        let mut l = Lector { d: cuerpo, p: 8 };
        let version = l.u()?;
        if !(7..=20).contains(&version) { return None; }
        let (w, h) = (l.u()? as usize, l.u()? as usize);
        let mut m = Mundo { q, w, h, suelo: vec![[0; N_ELEM]; w * h], restos: vec![[0; N_ELEM]; w * h], concha: vec![[0; N_ELEM]; w * h], restos_e: vec![0; w * h], restos_firma: vec![[0; N_FIRMA]; w * h],
            fichas: Vec::new(), libres: Vec::new(), mapa: HashMap::new(), seres: Vec::new(), r: Azar(0), dia: 0, cuenta: Cuenta::default(), franja: [[0; 6]; 4], eleccion: [0; 3], chupado: [0; 2], reloj: Default::default(), reloj_dia: Default::default(), alt: vec![0; w * h], hielo_hasta: 0, polvo_hasta: 0, polvo_en: (0, 0), ritmo_eventos: 1, perillas: Perillas::default(), leyes: Leyes::default(), diag: [[0; 4]; 4], energia: [0; 3], causas2: [0; 4], restos_cuenta: [0; 2], sin_conducta: false, ciego: false, sin_aprender: false, sin_preferencia: false, crianza_forzada: None, actos_hechos: 0, prox_id: 1, simb: [0; 3], eventos: Vec::new(), especies: Vec::new(), exigencia_cruce: 6, grupos: Vec::new(), hitos: Vec::new(), vistos: Default::default(), ocup: vec![Vec::new(); w * h] };
        m.dia = l.u()?; m.r = Azar(l.u()?);
        m.hielo_hasta = l.u()?; m.polvo_hasta = l.u()?; m.polvo_en = (l.i()?, l.i()?);
        m.ritmo_eventos = l.u()? as u32; m.exigencia_cruce = l.u()? as usize;
        m.perillas = Perillas { luz: l.i()?, calor: l.i()?, eventos: l.u()? as u32, mutacion: l.i()?, mar: l.i()? };
        m.actos_hechos = l.u()?;
        if version >= 20 { m.prox_id = l.u()?; }
        // la versión 7 no traía las tres leyes del costo: quedan en su valor por defecto
        // un mundo guardado con una versión anterior conserva las leyes con que nació: las que no
        // existían entonces quedan en el valor que equivale a "no existía"
        if version < 9 { m.leyes.intestino = 0; }
        if version < 10 { m.leyes.sosten = 0; m.leyes.reserva = 0; }
        if version < 11 { m.leyes.holgura = 2000; }
        if version < 12 { m.leyes.mover = 1000; }
        if version < 13 { m.leyes.chupar = 0; }
        if version < 14 { m.leyes.concha = 0; }
        if version < 15 { m.leyes.reparto = 0; }
        if version < 16 { m.leyes.inutil = 0; }
        if version < 17 { m.leyes.parches = 0; }
        if version < 19 { m.leyes.estorbo = 0; }
        if version < 20 { m.leyes.simbiosis = 0; }
        let cuantas = match version { 7 => 15, 8 => 18, 9 => 19, 10 => 21, 11 => 22, 12 => 23, 13 => 24, 14 => 25, 15 => 26, 16 => 27, 17 => 28, 18 => 28, 19 => 29, _ => usize::MAX };
        for (k, (_, v)) in m.leyes.campos().into_iter().enumerate() { if k < cuantas { *v = l.i()?; } }
        if let Some(ley) = impuestas { m.leyes = ley; }
        let c = &mut m.cuenta;
        for v in [&mut c.nacidos, &mut c.de_dos_padres, &mut c.muertos_hambre, &mut c.muertos_edad, &mut c.muertos_ataque, &mut c.muertos_evento, &mut c.tragados, &mut c.concepciones_fallidas, &mut c.pasos, &mut c.apareados] { *v = l.u()?; }
        for k in 0..w * h {
            m.alt[k] = l.i()? as i16; m.restos_e[k] = l.i()?;
            for e in 0..N_ELEM { m.suelo[k][e] = l.u()?; m.restos[k][e] = l.u()?; if version >= 14 { m.concha[k][e] = l.u()?; } }
            for e in 0..N_FIRMA { m.restos_firma[k][e] = l.i()?; }
        }
        let nf = l.u()? as usize;
        let mut crudas: Vec<(u32, u32, Adn)> = Vec::with_capacity(nf);
        for _ in 0..nf { crudas.push((l.u()? as u32, l.u()? as u32, l.adn_empacado()?)); }
        // los huecos libres necesitan un relleno cualquiera: se usa la primera ficha viva
        // (si no queda ningún ser vivo, el mundo está extinto: no hay fichas que rehacer)
        let primera = crudas.iter().find(|c| c.0 > 0).map(|c| c.2.bases());
        let extinto = primera.is_none();
        let primera = primera.unwrap_or_default();
        for (k, (refs, esp, empacado)) in crudas.into_iter().enumerate() {
            if extinto { continue; }
            let adn = empacado.bases();
            let vivo = refs > 0;
            let mut fi = m.armar(if vivo { &adn } else { &primera }, esp)?;
            fi.refs = refs;
            if vivo { m.mapa.entry(huella_adn(&adn)).or_default().push(k as u32); } else { fi.adn = Adn::default(); vaciar_ficha(&mut fi); }
            m.fichas.push(fi);
        }
        for _ in 0..l.u()? { let v = l.u()? as u32; if !extinto { m.libres.push(v); } }
        for _ in 0..l.u()? {
            let f = l.u()? as u32;
            let (x, y, rumbo, e, frac, edad) = (l.u()? as u16, l.u()? as u16, l.u()? as u8, l.i()?, l.i()?, l.u()? as u32);
            let cria = match l.u()? { 0 => None, k => Some(k as u32 - 1) };
            let (avance, rapidez, premio, suelta, recorrido) = (l.i()?, l.i()?, l.i()? as i32, l.u()? != 0, l.u()? as u32);
            let (mut stock, mut at) = ([0u64; N_ELEM], [0u64; N_ELEM]);
            for k in 0..N_ELEM { stock[k] = l.u()?; at[k] = l.u()?; }
            let mut act = Vec::new(); for _ in 0..l.u()? { act.push(l.i()? as i32); }
            let mut pl = Vec::new(); for _ in 0..l.u()? { pl.push(l.i()? as i32); }
            let mut sis = m.fichas.get(f as usize)?.sis.clone();
            if !sis.reponer(&act, &pl) && !crate::nervios::SIN_CONDUCCION.load(std::sync::atomic::Ordering::Relaxed) && !crate::nervios::CONDUCCION_LENTA.load(std::sync::atomic::Ordering::Relaxed) { return None; } // en el experimento sin conducción el sistema cambia de forma: se parte de cero
            let (id, pegado) = if version >= 20 { (l.u()?, l.u()?) } else { (m.seres.len() as u64 + 1, 0) };
            m.seres.push(Ser { f, x, y, rumbo, e, stock, at, frac, edad, sis, cria, avance, premio, suelta, vivo: true, recorrido, rapidez, crias: 0, id, pegado });
        }
        if version < 20 { m.prox_id = m.seres.len() as u64 + 1; }
        for _ in 0..l.u()? {
            let madre = match l.u()? { 0 => None, k => Some(k as u32 - 1) };
            let nace = l.u()?;
            let muere = match l.u()? { 0 => None, k => Some(k - 1) };
            let rep_adn = l.adn()?;
            let nombre = String::from_utf8(l.b()?.to_vec()).ok()?;
            let (grupo, vivos, plan) = (l.u()? as u32, l.u()? as u32, l.plan()?);
            crate::cuerpo::HOLGURA.store(m.leyes.holgura, std::sync::atomic::Ordering::Relaxed);
            // una especie que ya no puede volver guarda solo su nombre y sus tejidos, no su genoma
            let rep_cuerpo = if rep_adn.is_empty() { Cuerpo::default() } else { desarrollar(&leer_genoma(q, &rep_adn)) };
            let mut tej = if version >= 18 { let mut v = Vec::new(); for _ in 0..l.u()? { v.push(String::from_utf8(l.b()?.to_vec()).ok()?); } v } else { Vec::new() };
            if version < 18 { tej = tejidos(&rep_cuerpo); }
            m.especies.push(Especie { madre, nace, muere, rep_adn: Adn::nuevo(&rep_adn), rep_cuerpo, plan, nombre, grupo, vivos, tejidos: tej });
        }
        for _ in 0..l.u()? {
            let nombre = String::from_utf8(l.b()?.to_vec()).ok()?;
            let nace = l.u()?;
            let de = match l.u()? { 0 => None, k => Some(k as u32 - 1) };
            m.grupos.push(Grupo { nombre, nace, de, plan: l.plan()? });
        }
        for cual in 0..2 {
            for _ in 0..l.u()? {
                let par = (l.u()?, String::from_utf8(l.b()?.to_vec()).ok()?);
                if cual == 0 { m.eventos.push(par) } else { m.hitos.push(par) }
            }
        }
        for _ in 0..l.u()? { m.vistos.insert(String::from_utf8(l.b()?.to_vec()).ok()?); }
        if l.p != l.d.len() { return None; }
        m.reloj = Default::default();
        Some(m)
    }

    fn nueva_especie(&mut self, f: u32, madre: Option<u32>) -> u32 {
        let fi = &self.fichas[f as usize];
        let p = plan(&fi.cuerpo, &fi.fen);
        let tej = tejidos(&fi.cuerpo);
        let ano = self.dia / DIAS_ANO;
        // ¿inaugura un modo de vida que su grupo no tenía? Entonces funda un grupo mayor
        // si algún grupo de sus antepasados ya vivía así, pertenece a ese
        let mut hallado = None;
        let mut g = madre.map(|m| self.especies[m as usize].grupo);
        while let Some(k) = g {
            if !p.otro_modo(&self.grupos[k as usize].plan) { hallado = Some(k); break; }
            g = self.grupos[k as usize].de;
        }
        let grupo = match hallado {
            Some(k) => k,
            None => {
                let de = madre.map(|m| self.especies[m as usize].grupo);
                let mut nombre = p.nombre_grupo();
                if self.grupos.iter().any(|g| g.nombre == nombre) { nombre = format!("{nombre} ({})", raiz(&fi.adn.bases())); }
                self.hitos.push((self.dia, format!("año {ano}: nace un grupo nuevo, los {nombre}")));
                self.grupos.push(Grupo { nombre, nace: self.dia, de, plan: p.clone() });
                self.grupos.len() as u32 - 1
            }
        };
        let nombre = raiz(&fi.adn.bases());
        if madre.is_none() {
            self.vistos.insert(format!("una forma nueva: {}", p.describir()));
            for t in &tej { self.vistos.insert(format!("un {t}")); self.hitos.push((self.dia, format!("año {ano}: el primer ser, {nombre}, es un {} con un {t}", p.describir()))); }
        }
        self.especies.push(Especie { madre, nace: self.dia, muere: None, rep_adn: fi.adn.clone(), rep_cuerpo: fi.cuerpo.clone(), plan: p, nombre, grupo, vivos: 0, tejidos: tej });
        let id = self.especies.len() as u32 - 1;
        self.fichas[f as usize].esp = id;
        id
    }

    fn compatible(&self, f: usize, e: usize) -> bool {
        let (fi, es) = (&self.fichas[f], &self.especies[e]);
        reconocimiento(&fi.cuerpo, &es.rep_cuerpo) >= (crate::prueba::k(crate::prueba::RECONOCE, 500) as i32) && cruzables(&fi.adn.bases(), &es.rep_adn.bases(), self.exigencia_cruce)
    }

    /// Cada cinco años: contar las especies, anotar las que se extinguieron y ver si de alguna se
    /// separó un grupo que ya no puede cruzarse con ella. Eso, y nada más, es una especie nueva.
    pub fn censo(&mut self) {
        for e in &mut self.especies { e.vivos = 0; }
        for s in &self.seres { let e = self.fichas[s.f as usize].esp as usize; self.especies[e].vivos += 1; }
        let ano = self.dia / DIAS_ANO;
        for k in 0..self.especies.len() {
            if self.especies[k].vivos == 0 && self.especies[k].muere.is_none() {
                self.especies[k].muere = Some(self.dia);
                let dur = (self.dia - self.especies[k].nace) / DIAS_ANO;
                self.hitos.push((self.dia, format!("año {ano}: se extingue {} tras {dur} años", self.especies[k].nombre)));
            }
        }
        // una especie sin seres y sin ningún genoma vivo (ni crías por nacer) que la lleve no puede
        // volver: se suelta su genoma de referencia, que solo sirve para comparar a los vivos
        let mut en_uso = vec![false; self.especies.len()];
        for f in &self.fichas { if f.refs > 0 { en_uso[f.esp as usize] = true; } }
        for k in 0..self.especies.len() {
            if self.especies[k].vivos == 0 && !en_uso[k] && !self.especies[k].rep_adn.is_empty() {
                self.especies[k].rep_adn = Adn::default();
                self.especies[k].rep_cuerpo = Cuerpo::default();
            }
        }
        let n = self.seres.len();
        if n == 0 { return; }
        // formas y tejidos nuevos que se han vuelto comunes, aunque sigan siendo la misma especie
        let mut cuenta: HashMap<String, (u32, u32)> = HashMap::new();
        let mut orden: Vec<String> = Vec::new();
        let mut hecho: HashMap<u32, (String, Vec<String>, bool, bool)> = HashMap::new();
        for s in &self.seres {
            let fi = &self.fichas[s.f as usize];
            let d = hecho.entry(s.f).or_insert_with(|| (plan(&fi.cuerpo, &fi.fen).describir(), tejidos(&fi.cuerpo), fi.fen.cavidades > 0, fi.fen.bolsillos > 0));
            let mut claves = vec![format!("una forma nueva: {}", d.0)];
            for t in &d.1 { claves.push(format!("un {t}")); }
            if d.2 { claves.push("una cavidad cerrada dentro del cuerpo".to_string()); }
            if d.3 { claves.push("un bolsillo abierto al exterior".to_string()); }
            if s.recorrido > 0 { claves.push("seres que se desplazan por su propio empuje".to_string()); }
            for k in claves {
                if self.vistos.contains(&k) { continue; }
                let e = cuenta.entry(k.clone()).or_insert_with(|| { orden.push(k); (0, fi.esp) });
                e.0 += 1;
            }
        }
        for k in orden {
            let (c, esp) = cuenta[&k];
            if c >= 25 {
                self.hitos.push((self.dia, format!("año {ano}: se vuelve común {k} ({c} seres, en {})", self.especies[esp as usize].nombre)));
                self.vistos.insert(k);
            }
        }
        let salto = (n / 300).max(1);
        let mut probados = vec![0u32; self.especies.len()];
        let mut fallan: Vec<Vec<u32>> = vec![Vec::new(); self.especies.len()];
        let mut i = 0;
        while i < n {
            let f = self.seres[i].f;
            let e = self.fichas[f as usize].esp as usize;
            probados[e] += 1;
            if !self.compatible(f as usize, e) { fallan[e].push(f); }
            i += salto;
        }
        for e in 0..probados.len() {
            if fallan[e].len() < 8 || fallan[e].len() * 10 < probados[e] as usize { continue; }
            let nueva = self.nueva_especie(fallan[e][0], Some(e as u32)) as usize;
            let mut cuantos = 0;
            for f in 0..self.fichas.len() {
                if self.fichas[f].refs > 0 && self.fichas[f].esp as usize == e && !self.compatible(f, e) && self.compatible(f, nueva) { self.fichas[f].esp = nueva as u32; cuantos += 1; }
            }
            let (a, b) = (self.especies[nueva].nombre.clone(), self.especies[e].nombre.clone());
            let d = self.especies[nueva].plan.describir();
            self.hitos.push((self.dia, format!("año {ano}: {a} se separa de {b} y ya no puede cruzarse con ella ({cuantos} linajes). Es un {d}")));
        }
    }

    /// Mata a todo lo que hay en un radio; su materia queda como restos en el mismo lugar.
    fn arrasar(&mut self, cx: usize, cy: usize, radio: i64) -> u64 {
        let mut n = 0;
        for i in 0..self.seres.len() {
            let (x, y) = (self.seres[i].x as i64, self.seres[i].y as i64);
            let dx = (x - cx as i64).abs().min(self.w as i64 - (x - cx as i64).abs());
            if self.seres[i].vivo && dx * dx + (y - cy as i64) * (y - cy as i64) <= radio * radio { self.morir(i); n += 1; }
        }
        let mut i = 0;
        while i < self.seres.len() {
            if self.seres[i].vivo { i += 1; continue; }
            let s = self.seres.swap_remove(i);
            if let Some(k) = s.cria { self.soltar(k); }
            self.soltar(s.f);
        }
        self.cuenta.muertos_evento += n;
        n
    }

    /// Kriss mueve una perilla. Los valores se acotan para que un error de tipeo no sea irreversible
    /// por accidente; queda escrito en la bitácora quién lo hizo.
    pub fn poner_perillas(&mut self, mut p: Perillas) {
        p.luz = p.luz.clamp(300, 2000); p.calor = p.calor.clamp(-300, 300); p.eventos = p.eventos.min(50);
        p.mutacion = p.mutacion.clamp(100, 5000); p.mar = p.mar.clamp(-300, 300);
        if p == self.perillas { return; }
        let ano = self.dia / DIAS_ANO;
        let v = &self.perillas;
        for (nombre, antes, ahora) in [("la luz del sol (por mil)", v.luz, p.luz), ("el calor del planeta", v.calor, p.calor), ("la frecuencia de eventos", v.eventos as i64, p.eventos as i64), ("el ritmo de mutación (por mil)", v.mutacion, p.mutacion), ("el nivel del mar", v.mar, p.mar)] {
            if antes != ahora { self.eventos.push((self.dia, format!("año {ano}: ACTO DE KRISS: cambia {nombre} de {antes} a {ahora}"))); }
        }
        self.perillas = p;
    }

    /// Un acto único de Kriss, numerado. Devuelve falso si no se entiende (y no se hace nada).
    pub fn acto(&mut self, numero: u64, que: &str, a: i64, b: i64) -> bool {
        if numero <= self.actos_hechos { return true; }
        let ano = self.dia / DIAS_ANO;
        let (x, y) = (a.rem_euclid(self.w as i64) as usize, b.clamp(0, self.h as i64 - 1) as usize);
        let texto = match que {
            "meteorito" => { let n = self.arrasar(x, y, 6); let c = y * self.w + x; self.alt[c] = (self.alt[c] as i64 - 250).max(-800) as i16; self.polvo_hasta = self.dia + DIAS_ANO; self.polvo_en = (x as i64, y as i64); format!("lanza un meteorito en ({x},{y}); {n} muertos") }
            "erupcion" => {
                let n = self.arrasar(x, y, 2);
                for dy in -2i64..=2 { for dx in -2i64..=2 {
                    let (nx, ny) = ((x as i64 + dx).rem_euclid(self.w as i64) as usize, (y as i64 + dy).clamp(0, self.h as i64 - 1) as usize);
                    let sube = 300 - 70 * (dx * dx + dy * dy);
                    if sube > 0 { let c = ny * self.w + nx; self.alt[c] = (self.alt[c] as i64 + sube).min(400) as i16; }
                } }
                format!("provoca una erupción en ({x},{y}); {n} muertos")
            }
            "glaciacion" => { let d = a.clamp(1, 500) as u64; self.hielo_hasta = self.dia + d * DIAS_ANO; format!("empieza una glaciación de {d} años") }
            "deshielo" => { self.hielo_hasta = self.dia; "termina la glaciación".to_string() }
            _ => return false,
        };
        self.eventos.push((self.dia, format!("año {ano}: ACTO DE KRISS nº {numero}: {texto}")));
        self.actos_hechos = numero;
        true
    }

    /// Sucesos que nadie decide: salen del azar del mundo. No crean ni destruyen materia.
    fn eventos_del_ano(&mut self) {
        let (w, h, k) = (self.w, self.h, self.ritmo_eventos * self.perillas.eventos);
        let ano = self.dia / DIAS_ANO;
        if self.r.prob(k, 20) {
            let (x, y) = (self.r.hasta(w as u32) as usize, self.r.hasta(h as u32) as usize);
            let n = self.arrasar(x, y, 2);
            for dy in -2i64..=2 { for dx in -2i64..=2 {
                let (nx, ny) = ((x as i64 + dx).rem_euclid(w as i64) as usize, (y as i64 + dy).clamp(0, h as i64 - 1) as usize);
                let sube = 300 - 70 * (dx * dx + dy * dy);
                if sube > 0 { let c = ny * w + nx; self.alt[c] = (self.alt[c] as i64 + sube).min(400) as i16; }
            } }
            self.eventos.push((self.dia, format!("año {ano}: erupción en ({x},{y}); el fondo sube; {n} muertos")));
        }
        if self.r.prob(k, 400) {
            let (x, y) = (self.r.hasta(w as u32) as usize, self.r.hasta(h as u32) as usize);
            let n = self.arrasar(x, y, 6);
            let c = y * w + x;
            self.alt[c] = (self.alt[c] as i64 - 250).max(-800) as i16;
            self.polvo_hasta = self.dia + DIAS_ANO;
            self.polvo_en = (x as i64, y as i64);
            self.eventos.push((self.dia, format!("año {ano}: impacto de un meteorito en ({x},{y}); {n} muertos; un año de penumbra en la región")));
        }
        if self.dia >= self.hielo_hasta && self.r.prob(k, 150) {
            let dura = self.r.entre(20, 40) as u64;
            self.hielo_hasta = self.dia + dura * DIAS_ANO;
            self.eventos.push((self.dia, format!("año {ano}: empieza una glaciación de {dura} años")));
        }
    }
}

pub fn huella(d: &[u8]) -> u64 {
    let mut h: u64 = 1469598103934665603;
    for &b in d { h = (h ^ b as u64).wrapping_mul(1099511628211); }
    h
}

struct Escritor(Vec<u8>);
impl Escritor {
    fn u(&mut self, v: u64) { self.0.extend_from_slice(&v.to_le_bytes()); }
    fn i(&mut self, v: i64) { self.0.extend_from_slice(&v.to_le_bytes()); }
    fn b(&mut self, v: &[u8]) { self.u(v.len() as u64); self.0.extend_from_slice(v); }
    /// cuatro bases por byte
    fn adn(&mut self, v: &[u8]) {
        self.u(v.len() as u64);
        for t in v.chunks(4) { let mut b = 0u8; for (k, &x) in t.iter().enumerate() { b |= (x & 3) << (2 * k); } self.0.push(b); }
    }
    fn plan(&mut self, p: &Plan) {
        self.u(p.come as u64); self.u(p.movil as u64); self.u(p.tipos as u64); self.u(p.cavidad as u64);
        self.u(FORMAS.iter().position(|f| *f == p.forma).unwrap_or(6) as u64);
    }
}

struct Lector<'b> { d: &'b [u8], p: usize }
impl<'b> Lector<'b> {
    fn u(&mut self) -> Option<u64> { let v = self.d.get(self.p..self.p + 8)?; self.p += 8; Some(u64::from_le_bytes(v.try_into().ok()?)) }
    fn i(&mut self) -> Option<i64> { self.u().map(|v| v as i64) }
    fn b(&mut self) -> Option<&'b [u8]> { let n = self.u()? as usize; let v = self.d.get(self.p..self.p.checked_add(n)?)?; self.p += n; Some(v) }
    fn adn(&mut self) -> Option<Vec<u8>> {
        let n = self.u()? as usize;
        let v = self.d.get(self.p..self.p.checked_add((n + 3) / 4)?)?;
        self.p += (n + 3) / 4;
        Some((0..n).map(|k| (v[k / 4] >> (2 * (k % 4))) & 3).collect())
    }
    fn adn_empacado(&mut self) -> Option<Adn> {
        let n = self.u()? as usize;
        let v = self.d.get(self.p..self.p.checked_add((n + 3) / 4)?)?;
        self.p += (n + 3) / 4;
        let mut a = Adn::de_empacado(n, v);
        // bits sobrantes del último byte en cero, para que dos ADN iguales sean iguales byte a byte
        if n % 4 != 0 { a = Adn::nuevo(&a.bases()); }
        Some(a)
    }
    fn plan(&mut self) -> Option<Plan> {
        Some(Plan { come: self.u()? as u8, movil: self.u()? != 0, tipos: self.u()? as u8, cavidad: self.u()? != 0, forma: FORMAS.get(self.u()? as usize)? })
    }
}
