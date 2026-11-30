mod azar;
mod cuerpo;
mod fisiologia;
mod quimica;
use azar::Azar;
use quimica::*;

fn huella(q: &Quimica) -> u64 {
    let mut h = 1469598103934665603u64;
    let mut r = Azar::nuevo(7);
    for _ in 0..2000 {
        let sec: Vec<u8> = (0..120).map(|_| r.hasta(63) as u8).collect();
        let p = q.plegar(&sec);
        for f in p.funcion.iter().chain(p.firma.iter()) {
            h = (h ^ (*f as u32 as u64)).wrapping_mul(1099511628211);
        }
    }
    h
}

fn adn_al_azar(r: &mut Azar, codones: usize) -> Vec<u8> {
    let mut v = Vec::with_capacity(codones * 3);
    while v.len() < codones * 3 {
        let c = [r.hasta(4) as u8, r.hasta(4) as u8, r.hasta(4) as u8];
        if c[0] * 16 + c[1] * 4 + c[2] != FIN {
            v.extend_from_slice(&c);
        }
    }
    v
}

fn prueba_cuerpos(q: &Quimica) {
    use cuerpo::*;
    let mut r = Azar::nuevo(99);
    let n = 3000;
    let (mut genes, mut con_cuerpo, mut tam, mut tipos, mut max_tipos) = (0usize, 0, 0usize, 0usize, 0);
    let mut formas = std::collections::BTreeSet::new();
    let mut ejemplos: Vec<(usize, Vec<u8>)> = Vec::new();
    let t = std::time::Instant::now();
    for _ in 0..n {
        let adn: Vec<u8> = (0..9000).map(|_| r.hasta(4) as u8).collect();
        let g = leer_genoma(q, &adn);
        genes += g.genes.len();
        let c = desarrollar(&g);
        if c.pos.len() >= 4 {
            con_cuerpo += 1; tam += c.pos.len(); tipos += c.tipos; max_tipos = max_tipos.max(c.tipos);
            formas.insert(c.dibujo());
            if c.pos.len() >= 12 && c.pos.len() < 90 && c.tipos >= 3 && ejemplos.len() < 400 { ejemplos.push((c.tipos, adn)); }
        }
    }
    let seg = t.elapsed().as_secs_f64();
    println!("\nCUERPOS ({n} genomas al azar de 9.000 bases)");
    println!("  genes por genoma, promedio: {:.1}", genes as f64 / n as f64);
    println!("  genomas que forman un cuerpo de 4 células o más: {:.1}%", con_cuerpo as f64 * 100.0 / n as f64);
    if con_cuerpo > 0 {
        println!("  células por cuerpo: {:.0} en promedio; tipos de célula: {:.1} en promedio, máximo {}", tam as f64 / con_cuerpo as f64, tipos as f64 / con_cuerpo as f64, max_tipos);
        println!("  formas distintas: {} de {} cuerpos", formas.len(), con_cuerpo);
    }
    println!("  velocidad: {:.0} cuerpos por segundo", n as f64 / seg);
    // continuidad del cuerpo: una mutación de una base
    let (mut igual, mut casi, mut distinto, mut muerto, mut total) = (0, 0, 0, 0, 0);
    for (_, adn) in ejemplos.iter().take(200) {
        let base = desarrollar(&leer_genoma(q, adn));
        for _ in 0..20 {
            let mut m = adn.clone();
            let k = r.hasta(m.len() as u32) as usize;
            m[k] = (m[k] + 1 + r.hasta(3) as u8) % 4;
            let c = desarrollar(&leer_genoma(q, &m));
            let p = base.parecido(&c);
            total += 1;
            if c.pos.len() < 4 { muerto += 1 } else if p >= 990 { igual += 1 } else if p >= 700 { casi += 1 } else { distinto += 1 }
        }
    }
    if total > 0 {
        let pc = |x: i32| x as f64 * 100.0 / total as f64;
        println!("  una base cambiada en un genoma con cuerpo ({total} pruebas): cuerpo igual {:.0}%, parecido {:.0}%, muy distinto {:.0}%, no se forma {:.0}%", pc(igual), pc(casi), pc(distinto), pc(muerto));
    }
    ejemplos.sort_by_key(|e| std::cmp::Reverse(e.0));
    for (k, (_, adn)) in ejemplos.iter().take(3).enumerate() {
        let c = desarrollar(&leer_genoma(q, adn));
        println!("  ejemplo {}: {} células, {} tipos (cada letra es un tipo de célula)\n{}", k + 1, c.pos.len(), c.tipos, c.dibujo());
    }
}

fn prueba_vida(q: &Quimica) {
    use cuerpo::*;
    use fisiologia::*;
    let mut r = Azar::nuevo(2026);
    let n = 6000;
    let (mut cuerpos, mut viables, mut moviles) = (0, 0, 0);
    let mut modos: std::collections::BTreeMap<&str, u32> = Default::default();
    let mut vivos: Vec<(i64, Vec<u8>)> = Vec::new();
    let (mut asf, mut bols, mut cav, mut sim) = (0usize, 0usize, 0usize, 0i64);
    let t = std::time::Instant::now();
    for _ in 0..n {
        let adn: Vec<u8> = (0..9000).map(|_| r.hasta(4) as u8).collect();
        let c = desarrollar(&leer_genoma(q, &adn));
        if c.pos.len() < 4 { continue; }
        cuerpos += 1;
        let f = analizar(&c);
        if f.asfixiadas > 0 { asf += 1 }
        if f.bolsillos > 0 { bols += 1 }
        if f.cavidades > 0 { cav += 1 }
        if f.viable() {
            viables += 1; sim += f.simetria as i64;
            *modos.entry(f.modo()).or_default() += 1;
            if f.velocidad() > 20 { moviles += 1 }
            if vivos.len() < 300 { vivos.push((f.balance(), adn)); }
        }
    }
    println!("\nVIDA ({n} genomas al azar)");
    println!("  forman cuerpo: {cuerpos}; de esos, viables (captan más energía de la que gastan): {viables} ({:.1}% de los cuerpos)", viables as f64 * 100.0 / cuerpos.max(1) as f64);
    println!("  cuerpos con células asfixiadas: {asf}; con bolsillos donde retener comida: {bols}; con cavidades cerradas: {cav}");
    println!("  entre los viables: se mueven {moviles}; simetría media {}‰", sim / viables.max(1) as i64);
    for (m, k) in &modos { println!("    {m}: {k}"); }
    println!("  velocidad: {:.0} seres analizados por segundo", n as f64 / t.elapsed().as_secs_f64());
    // ¿una mutación cambia poco la capacidad de vivir?
    let (mut igual, mut mejor, mut peor, mut muere, mut total) = (0, 0, 0, 0, 0);
    for (bal, adn) in vivos.iter().take(150) {
        for _ in 0..40 {
            let mut m = adn.clone();
            let k = r.hasta(m.len() as u32) as usize;
            m[k] = (m[k] + 1 + r.hasta(3) as u8) % 4;
            let f = analizar(&desarrollar(&leer_genoma(q, &m)));
            total += 1;
            if !f.viable() { muere += 1 } else if (f.balance() - bal).abs() * 50 <= bal.abs() { igual += 1 } else if f.balance() > *bal { mejor += 1 } else { peor += 1 }
        }
    }
    let pc = |x: i32| x as f64 * 100.0 / total.max(1) as f64;
    println!("  una base cambiada en un ser viable ({total} pruebas): sin efecto {:.0}%, mejora {:.1}%, empeora {:.1}%, deja de ser viable {:.1}%", pc(igual), pc(mejor), pc(peor), pc(muere));
    // quién puede comerse a quién: sale de la química, no de una lista
    let cuerpos_v: Vec<Cuerpo> = (0..400).map(|_| { let a: Vec<u8> = (0..9000).map(|_| r.hasta(4) as u8).collect(); desarrollar(&leer_genoma(q, &a)) }).filter(|c| c.pos.len() >= 4).collect();
    let mut dg: Vec<i32> = Vec::new();
    let mut propio = 0i64;
    for a in &cuerpos_v { propio += digestibilidad(a, a) as i64; for b in cuerpos_v.iter().take(40) { dg.push(digestibilidad(a, b)); } }
    dg.sort();
    if !dg.is_empty() {
        println!("  digestibilidad entre {} seres: mediana {}, el 10% más alto desde {}, máximo {}; de sí mismo en promedio {}", cuerpos_v.len(), dg[dg.len() / 2], dg[dg.len() * 9 / 10], dg[dg.len() - 1], propio / cuerpos_v.len() as i64);
        let at = &cuerpos_v[0].atomos;
        println!("  materia de un cuerpo de ejemplo, por elemento: {:?}", &at[..8]);
    }
    vivos.sort_by_key(|v| std::cmp::Reverse(v.0));
    for (k, (_, adn)) in vivos.iter().take(2).enumerate() {
        let c = desarrollar(&leer_genoma(q, adn));
        let f = analizar(&c);
        println!("  ser {}: {} células, {} tipos, {}. Capta de la luz {}, digiere {}, gasta {}. Coraza {}, toxina {}, nervio {}, velocidad {}.\n{}", k + 1, f.celulas, c.tipos, f.modo(), f.capta_luz, f.digiere, f.costo, f.coraza, f.toxina, f.nervio, f.velocidad(), c.dibujo());
    }
}

fn main() {
    let semilla: u64 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(36);
    let q = Quimica::generar(semilla);
    if std::env::args().nth(2).as_deref() == Some("vida") { prueba_vida(&q); return; }
    if std::env::args().nth(2).as_deref() == Some("diag") { diag(&q); return; }
    if std::env::args().nth(2).as_deref() == Some("cuerpos") { prueba_cuerpos(&q); return; }
    println!("QUÍMICA DEL PLANETA · semilla {semilla}");
    println!("huella: {:016x}  (otra vez: {:016x})", huella(&q), huella(&Quimica::generar(semilla)));
    println!("huella con semilla {}: {:016x}", semilla + 1, huella(&Quimica::generar(semilla + 1)));

    // --- variedad: ¿las proteínas al azar hacen cosas distintas? ---
    let mut r = Azar::nuevo(1234);
    let n = 5000;
    let prots: Vec<Proteina> = (0..n).map(|_| { let largo = r.entre(30, 400) as usize; let a = adn_al_azar(&mut r, largo); q.plegar(&q.traducir(&a, 0)) }).collect();
    let mut perfiles = std::collections::BTreeSet::new();
    let mut usadas = [0u32; N_FUN];
    let mut dom = 0u64;
    for p in &prots {
        let mut orden: Vec<usize> = (0..N_FUN).collect();
        orden.sort_by_key(|&i| -p.funcion[i]);
        perfiles.insert((orden[0], orden[1], orden[2]));
        usadas[orden[0]] += 1;
        dom += p.dominios as u64;
    }
    println!("\nVARIEDAD ({n} proteínas al azar)");
    println!("  perfiles distintos (sus 3 funciones principales): {}", perfiles.len());
    println!("  funciones que alguna vez son la principal: {} de {N_FUN}", usadas.iter().filter(|&&u| u > 0).count());
    println!("  dominios por proteína, promedio: {:.1} de {N_DET} posibles", dom as f64 / n as f64);
    println!("  proteínas sin ningún dominio: {:.0}%", prots.iter().filter(|p| p.dominios == 0).count() as f64 * 100.0 / n as f64);
    let mut afin: Vec<i32> = (0..20000).map(|_| Quimica::afinidad(&prots[r.hasta(n as u32) as usize], &prots[r.hasta(n as u32) as usize])).collect();
    afin.sort();
    println!("  afinidad entre pares al azar: mediana {}, 1% más alto desde {}", afin[10000], afin[19800]);

    // --- continuidad: ¿un cambio pequeño en el gen cambia poco la función? ---
    println!("\nCONTINUIDAD (una sola base cambiada, 30.000 pruebas por posición del codón)");
    for pos in 0..3 {
        let (mut neutras, mut chicas, mut medias, mut grandes, mut rotas) = (0, 0, 0, 0, 0);
        let total = 30000;
        for _ in 0..total {
            let largo = r.entre(40, 300) as usize;
            let mut a = adn_al_azar(&mut r, largo);
            let antes = q.plegar(&q.traducir(&a, 0));
            let c = r.hasta(largo as u32) as usize * 3 + pos;
            a[c] = (a[c] + 1 + r.hasta(3) as u8) % 4;
            let sec = q.traducir(&a, 0);
            if sec.len() < largo { rotas += 1; continue; }
            let d = cambio(&antes, &q.plegar(&sec));
            if d < 10 { neutras += 1 } else if d < 100 { chicas += 1 } else if d < 400 { medias += 1 } else { grandes += 1 }
        }
        let pc = |x: i32| x as f64 * 100.0 / total as f64;
        println!("  base {} del codón: casi sin efecto {:.0}%, efecto chico {:.0}%, medio {:.0}%, grande {:.0}%, corta la proteína {:.1}%", pos + 1, pc(neutras), pc(chicas), pc(medias), pc(grandes), pc(rotas));
    }

    // --- caminata: muchas mutaciones seguidas alejan de a poco ---
    let mut a = adn_al_azar(&mut r, 150);
    let origen = q.plegar(&q.traducir(&a, 0));
    print!("\nDERIVA (misma proteína, mutaciones acumuladas): ");
    for paso in 1..=64 {
        let c = r.hasta(450) as usize;
        let viejo = a[c];
        a[c] = (a[c] + 1 + r.hasta(3) as u8) % 4;
        if q.traducir(&a, 0).len() < 150 { a[c] = viejo; }
        if [1, 2, 4, 8, 16, 32, 64].contains(&paso) {
            print!("{} mut. → {}‰  ", paso, cambio(&origen, &q.plegar(&q.traducir(&a, 0))));
        }
    }
    // --- velocidad ---
    let t = std::time::Instant::now();
    let mut x = 0i64;
    for p in 0..20000 { let s: Vec<u8> = (0..200).map(|k| ((p * 31 + k * 7) % 63) as u8).collect(); x += q.plegar(&s).funcion[0] as i64; }
    println!("\n\nVELOCIDAD: {:.0} proteínas de 200 aminoácidos por segundo (control {x})", 20000.0 / t.elapsed().as_secs_f64());
    let m = &prots[0];
    let mut orden: Vec<usize> = (0..N_FUN).collect();
    orden.sort_by_key(|&i| -m.funcion[i]);
    println!("EJEMPLO: una proteína al azar de {} aminoácidos sirve sobre todo para: {}, {} y {}.", m.largo, NOMBRES_FUN[orden[0]], NOMBRES_FUN[orden[1]], NOMBRES_FUN[orden[2]]);
}

#[allow(dead_code)]
pub fn diag(q: &Quimica) {
    use cuerpo::*;
    let mut r = Azar::nuevo(5);
    let (mut copia, mut fis, mut red, mut sen, mut firma) = (Vec::new(), Vec::new(), 0usize, 0usize, Vec::new());
    for _ in 0..300 {
        let adn: Vec<u8> = (0..9000).map(|_| r.hasta(4) as u8).collect();
        let g = leer_genoma(q, &adn);
        red += g.red.len(); sen += g.senales.len();
        let c: i64 = g.genes.iter().map(|x| x.base.clamp(0, 1000) as i64 * x.prot.funcion[30].max(0) as i64).sum::<i64>() / 1000;
        copia.push(c);
        for f in &g.fisico { fis.push(f[0].abs()); }
        for x in &g.genes { firma.push(x.prot.firma[0].abs()); }
    }
    copia.sort(); fis.sort(); firma.sort();
    println!("copia p10 {} p50 {} p90 {} p99 {} | fisico p50 {} p90 {} | firma p50 {} p90 {} | red {:.1} senales {:.1} por genoma", copia[30], copia[150], copia[270], copia[297], fis[fis.len()/2], fis[fis.len()*9/10], firma[firma.len()/2], firma[firma.len()*9/10], red as f64 / 300.0, sen as f64 / 300.0);
}
