mod azar;
mod cuerpo;
mod escenas;
mod especies;
mod fisiologia;
mod herencia;
mod mundo;
mod nervios;
mod quimica;
mod servicio;
mod prueba;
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
        let f = analizar(&c, adn.len());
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
            let f = analizar(&desarrollar(&leer_genoma(q, &m)), m.len());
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
        let f = analizar(&c, adn.len());
        println!("  ser {}: {} células, {} tipos, {}. Capta de la luz {}, digiere {}, gasta {}. Coraza {}, toxina {}, nervio {}, velocidad {}.\n{}", k + 1, f.celulas, c.tipos, f.modo(), f.capta_luz, f.digiere, f.costo, f.coraza, f.toxina, f.nervio, f.velocidad(), c.dibujo());
    }
}

fn main() {
    let semilla: u64 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(36);
    let q = Quimica::generar(semilla);
    prueba::leer_entorno();
    // la holgura de la célula es ley del mundo: al crear uno nuevo, también los fundadores se buscan con ella
    if let Some(h) = std::env::var("F02_LEY_HOLGURA").ok().and_then(|t| t.parse::<i64>().ok()) { cuerpo::HOLGURA.store(h, std::sync::atomic::Ordering::Relaxed); }
    if std::env::args().nth(2).as_deref() == Some("tejidos") { prueba_tejidos(&q); return; }
    if std::env::args().nth(2).as_deref() == Some("censo") { censo_azar(&q); return; }
    if std::env::args().nth(2).as_deref() == Some("mirar") { mirar(&q); return; }
    if std::env::args().nth(2).as_deref() == Some("comer") { comer(&q); return; }
    if std::env::args().nth(2).as_deref() == Some("memoria") { memoria(&q); return; }
    if std::env::args().nth(2).as_deref() == Some("vivir") { servicio::vivir(&q); return; }
    if std::env::args().nth(2).as_deref() == Some("guardar") { prueba_guardar(&q); return; }
    if std::env::args().nth(2).as_deref() == Some("mundo") { prueba_mundo(&q); return; }
    if std::env::args().nth(2).as_deref() == Some("nervios") { prueba_nervios(&q); return; }
    if std::env::args().nth(2).as_deref() == Some("evo") { prueba_evo(&q); return; }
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

pub struct Ind {
    pub adn: Vec<u8>,
    bal: i64,
    viable: bool,
    cel: usize,
    tipos: usize,
    genes: usize,
    fid: i64,
    forma: String,
    vel: i64,
}

fn individuo(q: &Quimica, adn: Vec<u8>) -> Ind {
    let g = cuerpo::leer_genoma(q, &adn);
    let c = cuerpo::desarrollar(&g);
    let f = fisiologia::analizar(&c, adn.len());
    let rp = herencia::reproduccion(&c, f.cavidades);
    Ind { bal: f.balance(), viable: f.viable(), cel: f.celulas, tipos: c.tipos, genes: g.genes.len(), fid: rp.fidelidad, forma: c.dibujo(), vel: f.velocidad(), adn }
}

/// Evolución de laboratorio: población fija, cada cría sale de un padre (o de dos) con errores de copia.
fn laboratorio(q: &Quimica, fundador: &[u8], semilla: u64, seleccion: bool, gens: usize, n: usize, hablar: bool) -> Vec<Ind> {
    let mut r = Azar::nuevo(semilla);
    let mut pob: Vec<Ind> = (0..n).map(|_| individuo(q, fundador.to_vec())).collect();
    let mut cambios = [0u32; 8];
    let (mut cruces, mut cruces_fallidos) = (0u32, 0u32);
    for g in 0..=gens {
        if hablar && (g % (gens / 8).max(1) == 0) {
            let v: Vec<&Ind> = pob.iter().filter(|i| i.viable).collect();
            let m = v.len().max(1) as i64;
            let formas: std::collections::HashSet<&str> = v.iter().map(|i| i.forma.as_str()).collect();
            println!("    gen {g:>4}: viables {:>3}/{n}; balance medio {:>6}, mejor {:>6}; células {:>3} (máx {}); tipos de célula máx {}; genes {:>3}; ADN {:>5}; formas {}; se mueven {}",
                v.len(), v.iter().map(|i| i.bal).sum::<i64>() / m, v.iter().map(|i| i.bal).max().unwrap_or(0),
                v.iter().map(|i| i.cel as i64).sum::<i64>() / m, v.iter().map(|i| i.cel).max().unwrap_or(0), v.iter().map(|i| i.tipos).max().unwrap_or(0),
                v.iter().map(|i| i.genes as i64).sum::<i64>() / m, v.iter().map(|i| i.adn.len() as i64).sum::<i64>() / m, formas.len(), v.iter().filter(|i| i.vel > 20).count());
        }
        if g == gens { break; }
        let vivos: Vec<usize> = (0..n).filter(|&i| pob[i].viable).collect();
        if vivos.is_empty() { if hablar { println!("    extinción en la generación {g}"); } break; }
        let elegir = |r: &mut Azar| -> usize {
            let mut m = vivos[r.hasta(vivos.len() as u32) as usize];
            if seleccion {
                for _ in 0..2 {
                    let o = vivos[r.hasta(vivos.len() as u32) as usize];
                    if pob[o].bal > pob[m].bal { m = o; }
                }
            }
            m
        };
        let mut nueva = Vec::with_capacity(n);
        for _ in 0..n {
            let p = elegir(&mut r);
            let mut adn = pob[p].adn.clone();
            if r.prob(1, 4) {
                let o = elegir(&mut r);
                cruces += 1;
                match herencia::recombinar(&pob[p].adn, &pob[o].adn, &mut r) { Some(h) => adn = h, None => cruces_fallidos += 1 }
            }
            let c = herencia::mutar(&mut adn, &mut r, pob[p].fid, 1000);
            for k in 0..8 { cambios[k] += c[k]; }
            nueva.push(individuo(q, adn));
        }
        pob = nueva;
    }
    if hablar {
        let lista: Vec<String> = (0..8).map(|k| format!("{} {}", herencia::NOMBRES_CAMBIO[k], cambios[k])).collect();
        println!("    cambios ocurridos: {}", lista.join(", "));
        println!("    cruces entre dos padres: {cruces}, sin punto de cruce: {cruces_fallidos}");
    }
    pob
}

fn prueba_evo(q: &Quimica) {
    let gens: usize = std::env::args().nth(3).and_then(|s| s.parse().ok()).unwrap_or(200);
    let n = 150;
    let mut r = Azar::nuevo(2026);
    // el ser inicial no se diseña: se busca entre genomas al azar
    let mut candidatos: Vec<Ind> = Vec::new();
    let mut probados = 0;
    while candidatos.len() < 4 && probados < 20000 {
        probados += 1;
        let i = individuo(q, (0..9000).map(|_| r.hasta(4) as u8).collect());
        if i.viable { candidatos.push(i); }
    }
    candidatos.sort_by_key(|i| i.cel);
    println!("\nEVOLUCIÓN DE LABORATORIO\n  genomas al azar probados hasta hallar {} viables: {probados}", candidatos.len());
    let f = &candidatos[0];
    println!("  ser inicial: {} células, {} tipos, {} genes, balance {}\n{}", f.cel, f.tipos, f.genes, f.bal, f.forma);
    let t = std::time::Instant::now();
    println!("  con selección (se reproduce más quien mejor balance tiene), {gens} generaciones, {n} individuos:");
    let a = laboratorio(q, &f.adn, 1, true, gens, n, true);
    println!("  sin selección (se reproduce cualquiera que viva): control");
    let _ = laboratorio(q, &f.adn, 1, false, gens, n, true);
    println!("  otro linaje con selección, separado del primero:");
    let b = laboratorio(q, &f.adn, 2, true, gens, n, true);
    println!("  tiempo total: {:.0} s", t.elapsed().as_secs_f64());
    let mejor = a.iter().filter(|i| i.viable).max_by_key(|i| i.bal);
    if let Some(m) = mejor { println!("  el mejor del primer linaje: {} células, {} tipos, {} genes, balance {}\n{}", m.cel, m.tipos, m.genes, m.bal, m.forma); }
    // ¿aparece sola la barrera entre linajes?
    let cruzar = |x: &[Ind], y: &[Ind], r: &mut Azar| -> (u32, u32, u32) {
        let (vx, vy): (Vec<&Ind>, Vec<&Ind>) = (x.iter().filter(|i| i.viable).collect(), y.iter().filter(|i| i.viable).collect());
        let (mut sin, mut muere, mut vive) = (0, 0, 0);
        if vx.is_empty() || vy.is_empty() { return (0, 0, 0); }
        for _ in 0..300 {
            let (p, o) = (vx[r.hasta(vx.len() as u32) as usize], vy[r.hasta(vy.len() as u32) as usize]);
            match herencia::recombinar(&p.adn, &o.adn, r) {
                None => sin += 1,
                Some(h) => if individuo(q, h).viable { vive += 1 } else { muere += 1 },
            }
        }
        (sin, muere, vive)
    };
    let (s1, m1, v1) = cruzar(&a, &a, &mut r);
    let (s2, m2, v2) = cruzar(&a, &b, &mut r);
    let (s3, m3, v3) = cruzar(&candidatos[..1], &candidatos[1..], &mut r);
    println!("  300 cruces dentro de un linaje: cría viable {v1}, cría inviable {m1}, no hay cruce posible {s1}");
    println!("  300 cruces entre los dos linajes separados: cría viable {v2}, inviable {m2}, sin cruce {s2}");
    println!("  300 cruces entre seres sin parentesco: cría viable {v3}, inviable {m3}, sin cruce {s3}");
}

fn prueba_nervios(q: &Quimica) {
    use nervios::*;
    let mut r = Azar::nuevo(77);
    let mut cuerpos: Vec<(Vec<u8>, cuerpo::Cuerpo)> = Vec::new();
    while cuerpos.len() < 600 {
        let adn: Vec<u8> = (0..9000).map(|_| r.hasta(4) as u8).collect();
        let c = cuerpo::desarrollar(&cuerpo::leer_genoma(q, &adn));
        if c.pos.len() >= 4 { cuerpos.push((adn, c)); }
    }
    let (mut con_s, mut con_c, mut con_e, mut con_x, mut responde, mut distingue, mut sin_nervio_responde, mut sin_nervio) = (0, 0, 0, 0, 0, 0, 0, 0);
    let mut efectos = [0u32; N_EFECTO];
    let mut aprenden = 0;
    let mut hijos_iguales = 0;
    let mut probados_hijos = 0;
    let (mut nod, mut ari) = (0usize, 0usize);
    for (adn, c) in &cuerpos {
        let mut s = construir(c, &fisiologia::analizar(c, 9000).expuesta);
        con_s += (s.sensores > 0) as u32; con_c += (s.conductoras > 0) as u32; con_e += (s.efectoras > 0) as u32; con_x += (s.conexiones() > 0) as u32;
        nod += s.sensores + s.conductoras; ari += s.conexiones();
        // ¿hace algo distinto cuando hay estímulo que cuando no lo hay? ¿y según el lado?
        let correr = |s: &mut Sistema, e: &[[i32; 2]; 4]| { s.calmar(); let mut o = Salidas::default(); for _ in 0..6 { o = s.paso(e, 0); } o };
        let nada = correr(&mut s, &[[0; 2]; 4]);
        let (mut resp, mut dist) = (false, false);
        for sentido in 0..4 {
            let (mut ei, mut ed) = ([[0i32; 2]; 4], [[0i32; 2]; 4]);
            ei[sentido][0] = 1000; ed[sentido][1] = 1000;
            let (oi, od) = (correr(&mut s, &ei), correr(&mut s, &ed));
            if oi != nada || od != nada { resp = true; for e in 0..N_EFECTO { if oi.efecto[e] != nada.efecto[e] || od.efecto[e] != nada.efecto[e] { efectos[e] += 1; } } }
            if oi.giro() != od.giro() { dist = true; }
        }
        responde += resp as u32; distingue += dist as u32;
        if s.conductoras == 0 { sin_nervio += 1; sin_nervio_responde += resp as u32; }
        // aprendizaje: premiar mientras recibe un estímulo, y ver si cambia su respuesta
        if resp {
            let mut e = [[0i32; 2]; 4]; for sentido in 0..4 { e[sentido][0] = 1000; }
            let antes = correr(&mut s, &e);
            s.calmar(); for _ in 0..40 { s.paso(&e, 1000); }
            let despues = correr(&mut s, &e);
            if despues != antes {
                aprenden += 1;
                // la cría sale del mismo ADN: debe nacer sin nada aprendido y responder como su padre antes de aprender
                let mut hijo = { let ch = cuerpo::desarrollar(&cuerpo::leer_genoma(q, adn)); construir(&ch, &fisiologia::analizar(&ch, 9000).expuesta) };
                probados_hijos += 1;
                if hijo.plastico.iter().all(|&v| v == 0) && correr(&mut hijo, &e) == antes { hijos_iguales += 1; }
            }
        }
    }
    let n = cuerpos.len();
    println!("\nNERVIOS ({n} cuerpos de genomas al azar)");
    println!("  con células que sienten: {con_s}; con tejido conductor: {con_c}; con células que actúan: {con_e}; con conexiones: {con_x}");
    println!("  promedio por cuerpo: {} células que sienten o conducen, {} conexiones", nod / n, ari / n);
    println!("  responden a algún estímulo: {responde}; responden distinto según de qué lado viene: {distingue}");
    println!("  sin tejido conductor: {sin_nervio}; de esos responden igual, por señales entre células vecinas: {sin_nervio_responde}");
    let l: Vec<String> = (0..N_EFECTO).map(|e| format!("{} {}", NOMBRES_EFECTO[e], efectos[e])).collect();
    println!("  qué cambia con el estímulo (veces): {}", l.join(", "));
    println!("  cambian su respuesta tras ser premiados (aprenden en vida): {aprenden}; crías de esos que nacen sin lo aprendido: {hijos_iguales} de {probados_hijos}");
    let t = std::time::Instant::now();
    let mut pasos = 0u64;
    let e = [[500i32; 2]; 4];
    for (_, c) in cuerpos.iter().take(200) { let mut s = construir(c, &fisiologia::analizar(c, 9000).expuesta); for _ in 0..200 { s.paso(&e, 100); pasos += 1; } }
    println!("  velocidad: {:.0} instantes de conducta por segundo (incluye construir el sistema)", pasos as f64 / t.elapsed().as_secs_f64());
    // ¿puede la selección producir una conducta? Premio: girar hacia el lado de donde viene la luz
    println!("  evolución de una conducta (girar hacia la luz), 150 individuos:");
    let puntaje = |adn: &[u8]| -> (i64, usize, usize) { let c = cuerpo::desarrollar(&cuerpo::leer_genoma(q, adn)); if c.pos.len() < 4 { return (-5000, 0, 0); } let mut s = construir(&c, &fisiologia::analizar(&c, 9000).expuesta); (prueba_giro(&mut s, 0), s.conductoras, s.conexiones()) };
    for (nombre, seleccion) in [("con selección", true), ("sin selección", false)] {
        let mut r = Azar::nuevo(5);
        let mut pob: Vec<(Vec<u8>, (i64, usize, usize))> = cuerpos.iter().take(150).map(|(a, _)| (a.clone(), puntaje(a))).collect();
        for g in 0..=60 {
            if g % 15 == 0 {
                let ok: Vec<&(Vec<u8>, (i64, usize, usize))> = pob.iter().filter(|p| p.1 .0 > -5000).collect();
                println!("    {nombre}, gen {g:>2}: puntaje medio {:>5}, mejor {:>5}; giran hacia la luz {:>3}; con tejido conductor {:>3}; conexiones {}", ok.iter().map(|p| p.1 .0).sum::<i64>() / ok.len().max(1) as i64, ok.iter().map(|p| p.1 .0).max().unwrap_or(0), ok.iter().filter(|p| p.1 .0 > 0).count(), ok.iter().filter(|p| p.1 .1 > 0).count(), ok.iter().map(|p| p.1 .2).sum::<usize>() / ok.len().max(1));
            }
            let mut nueva = Vec::with_capacity(150);
            for _ in 0..150 {
                let mut m = r.hasta(150) as usize;
                for _ in 0..2 { let o = r.hasta(150) as usize; if (seleccion && pob[o].1 .0 > pob[m].1 .0) || (!seleccion && pob[m].1 .0 <= -5000) { m = o; } }
                let mut adn = pob[m].0.clone();
                herencia::mutar(&mut adn, &mut r, 0, 1000);
                let p = puntaje(&adn);
                nueva.push((adn, p));
            }
            pob = nueva;
        }
    }
}

/// Busca el ser inicial entre genomas al azar: viable, de pocas células, con el mejor margen de energía.
pub fn buscar_fundador(q: &Quimica, probar: usize) -> Ind {
    let mut r = Azar::nuevo(2026);
    let mut mejor: Option<(i64, Ind)> = None;
    for _ in 0..probar {
        let i = individuo(q, (0..9000).map(|_| r.hasta(4) as u8).collect());
        if !i.viable || i.cel > 8 { continue; }
        let margen = i.bal * 1000 / (i.bal + 1).max(1) + i.bal;
        if mejor.as_ref().map_or(true, |m| margen > m.0) { mejor = Some((margen, i)); }
    }
    mejor.expect("ningún genoma al azar resultó viable").1
}

fn prueba_mundo(q: &Quimica) {
    let anos: u64 = std::env::args().nth(3).and_then(|s| s.parse().ok()).unwrap_or(20);
    let mut fund = buscar_fundadores(q);
    if std::env::var("F02_UN_FUNDADOR").is_ok() { fund.truncate(1); }
    println!("\nMUNDO");
    for adn in &fund { let f = individuo(q, adn.clone()); println!("  ser inicial: {} células, {} tipos, {} genes, balance {}\n{}", f.cel, f.tipos, f.genes, f.bal, f.forma); }
    let mut leyes = mundo::Leyes::default();
    for (nombre, v) in leyes.campos() { if let Some(x) = std::env::var(format!("F02_LEY_{nombre}")).ok().and_then(|t| t.parse().ok()) { *v = x; } }
    let semilla_mundo: u64 = std::env::var("F02_SEMILLA_MUNDO").ok().and_then(|v| v.parse().ok()).unwrap_or(36);
    let mut m = mundo::Mundo::nuevo(q, semilla_mundo, 48, 24, &fund, 400, leyes);
    m.ritmo_eventos = std::env::args().nth(4).and_then(|s| s.parse().ok()).unwrap_or(1);
    m.exigencia_cruce = std::env::args().nth(6).and_then(|s| s.parse().ok()).unwrap_or(6);
    if m.leyes != mundo::Leyes::default() { println!("  LEYES CAMBIADAS PARA ESTA PRUEBA: {:?}", m.leyes); }
    m.sin_conducta = std::env::var("F02_SIN_CONDUCTA").is_ok();
    m.sin_preferencia = std::env::var("F02_SIN_PREFERENCIA").is_ok();
    m.crianza_forzada = std::env::var("F02_CRIANZA").ok().and_then(|v| v.parse().ok());
    if std::env::var("F02_SIN_CONDUCCION").is_ok() { nervios::SIN_CONDUCCION.store(true, std::sync::atomic::Ordering::Relaxed); }
    let materia0 = m.materia();
    println!("  lugares de tierra: {} de {}", m.alt.iter().filter(|&&a| a >= 0).count(), m.alt.len());
    println!("  sembrados: {}", m.seres.len());
    let t = std::time::Instant::now();
    let cada = (anos / 10).max(1);
    for a in 1..=anos {
        for _ in 0..mundo::DIAS_ANO { m.un_dia(); }
        if m.materia() != materia0 { println!("  ¡LA MATERIA NO CUADRA en el año {a}!"); return; }
        if a % cada == 0 || m.seres.is_empty() {
            let n = m.seres.len().max(1) as i64;
            let fi = |s: &mundo::Ser| &m.fichas[s.f as usize];
            let distintos: std::collections::HashSet<u32> = m.seres.iter().map(|s| s.f).collect();
            let formas: std::collections::HashSet<String> = distintos.iter().map(|&k| m.fichas[k as usize].cuerpo.dibujo()).collect();
            let lat: i64 = m.seres.iter().map(|s| (2 * s.y as i64 + 1 - m.h as i64).abs() * 100 / m.h as i64).sum::<i64>() / n;
            let mut tam = [0usize; 5]; for s in &m.seres { let k = fi(s).fen.celulas; tam[match k { 1 => 0, 2..=3 => 1, 4..=9 => 2, 10..=39 => 3, _ => 4 }] += 1; }
            println!("            por tamaño: 1 célula {}, 2-3 {}, 4-9 {}, 10-39 {}, 40 o más {}; adultos {}; sueltan células reproductoras: {}", tam[0], tam[1], tam[2], tam[3], tam[4], m.seres.iter().filter(|s| s.frac >= 1000).count(), m.seres.iter().filter(|s| fi(s).rep.fidelidad >= 0 && fi(s).cuerpo.celulas.iter().any(|c| c[30] > 300)).count());
            { let v: Vec<&mundo::Ser> = m.seres.iter().filter(|s| fi(s).esp == 1).collect(); let k = v.len().max(1) as i64; println!("            linaje del segundo ser inicial: {} vivos ({} adultos), energía media {}, tope medio {}, crecido medio {}", v.len(), v.iter().filter(|s| s.frac >= 1000).count(), v.iter().map(|s| s.e).sum::<i64>() / k, v.iter().map(|s| fi(s).fen.costo * 8).sum::<i64>() / k, v.iter().map(|s| s.frac).sum::<i64>() / k); }
            println!("            en tierra {}; en agua profunda {}; viven más de digerir que de la luz {}", m.seres.iter().filter(|s| m.altura(s.y as usize * m.w + s.x as usize) >= 0).count(), m.seres.iter().filter(|s| m.altura(s.y as usize * m.w + s.x as usize) < -450).count(), m.seres.iter().filter(|s| fi(s).fen.digiere > fi(s).fen.capta_luz).count());
            println!("  año {a:>4}: {:>5} seres, {:>4} genomas, {:>3} formas; células {:>3} (máx {}); tipos de célula máx {}; genes {}; ADN {}; se mueven {}; con tejido conductor {}; digieren {}; armados {}; latitud media {}%",
                m.seres.len(), distintos.len(), formas.len(), m.seres.iter().map(|s| fi(s).fen.celulas as i64).sum::<i64>() / n, m.seres.iter().map(|s| fi(s).fen.celulas).max().unwrap_or(0),
                m.seres.iter().map(|s| fi(s).cuerpo.tipos).max().unwrap_or(0), m.seres.iter().map(|s| fi(s).genes as i64).sum::<i64>() / n, m.seres.iter().map(|s| fi(s).adn.len() as i64).sum::<i64>() / n,
                m.seres.iter().filter(|s| s.recorrido > 0).count(), m.seres.iter().filter(|s| fi(s).fen.nervio > 300).count(),
                m.seres.iter().filter(|s| fi(s).fen.digiere > fi(s).fen.capta_luz).count(), m.seres.iter().filter(|s| fi(s).fen.toxina + fi(s).fen.pinchos > 400).count(), lat);
            if m.seres.is_empty() { println!("  extinción"); break; }
        }
    }
    if std::env::args().nth(5).as_deref() == Some("diag") && !m.seres.is_empty() {
        let medir = |c: &cuerpo::Cuerpo, f: &fisiologia::Fenotipo| -> [i64; 6] {
            let n = c.celulas.len().max(1) as i64;
            let mx = |i: usize| c.celulas.iter().map(|x| x[i] as i64).max().unwrap_or(0);
            let md = |i: usize| c.celulas.iter().map(|x| x[i].max(0) as i64).sum::<i64>() / n;
            [mx(30), f.digiere * 1000 / (f.capta_luz + 1), c.tipos as i64, md(24) + md(21), mx(2), mx(3)]
        };
        let nombres = ["copia ADN (máx en una célula)", "digestión por mil de la luz", "tipos de célula", "aguante a la sequedad", "contracción (máx)", "conducción (máx)"];
        let umbral = [300i64, 1000, 3, 1200, 300, 300];
        let mut r = Azar::nuevo(9);
        let (mut base, mut gana1, mut gana2, mut total) = ([0i64; 6], [0u32; 6], [0u32; 6], 0u32);
        let muestra: Vec<Vec<u8>> = (0..60).map(|_| m.fichas[m.seres[r.hasta(m.seres.len() as u32) as usize].f as usize].adn.bases()).collect();
        for adn in &muestra {
            let c = cuerpo::desarrollar(&cuerpo::leer_genoma(q, adn));
            let v = medir(&c, &fisiologia::analizar(&c, adn.len()));
            for k in 0..6 { base[k] += v[k]; }
            for _ in 0..40 {
                let mut a = adn.clone();
                herencia::mutar(&mut a, &mut r, 0, 1000);
                let c1 = cuerpo::desarrollar(&cuerpo::leer_genoma(q, &a));
                if c1.pos.is_empty() { continue; }
                let v1 = medir(&c1, &fisiologia::analizar(&c1, a.len()));
                herencia::mutar(&mut a, &mut r, 0, 1000);
                let c2 = cuerpo::desarrollar(&cuerpo::leer_genoma(q, &a));
                let v2 = if c2.pos.is_empty() { [0; 6] } else { medir(&c2, &fisiologia::analizar(&c2, a.len())) };
                total += 1;
                for k in 0..6 { if v1[k] >= umbral[k] && v[k] < umbral[k] { gana1[k] += 1; } if v2[k] >= umbral[k] && v[k] < umbral[k] { gana2[k] += 1; } }
            }
        }
        println!("  DIAGNÓSTICO sobre 60 seres vivos y {total} crías mutantes (una y dos generaciones):");
        for k in 0..6 { println!("    {}: promedio actual {}, hace falta {}; lo alcanzan {} crías y {} nietos de {total}", nombres[k], base[k] / 60, umbral[k], gana1[k], gana2[k]); }
        let s0 = &m.seres[0]; let f0 = &m.fichas[s0.f as usize];
        println!("    un ser cualquiera: {} células, capta {}, digiere {}, gasta {}, caras {}, toxina {}, coraza {}", f0.fen.celulas, f0.fen.capta_luz, f0.fen.digiere, f0.fen.costo, f0.fen.caras, f0.fen.toxina, f0.fen.coraza);
        let mut fun: Vec<(i32, &str)> = (0..N_FUN).map(|i| (f0.cuerpo.celulas[0][i], NOMBRES_FUN[i])).collect(); fun.sort(); fun.reverse();
        println!("    su primera célula hace sobre todo: {:?}", &fun[..8]);
    }
    { let n = m.seres.len().max(1) as i64; println!("  RESUMEN: seres {}; células por ser {}; se han desplazado {}; recorrido medio {} por mil; rapidez media hoy {}; con tejido conductor {}; nervio medio {}; tragados {}; nacidos {}", m.seres.len(), m.seres.iter().map(|s| m.fichas[s.f as usize].fen.celulas as i64).sum::<i64>() / n, m.seres.iter().filter(|s| s.recorrido > 0).count(), m.seres.iter().map(|s| s.recorrido as i64).sum::<i64>() * 1000 / n, m.seres.iter().map(|s| s.rapidez).sum::<i64>() / n, m.seres.iter().filter(|s| m.fichas[s.f as usize].fen.nervio > 300).count(), m.seres.iter().map(|s| m.fichas[s.f as usize].fen.nervio).sum::<i64>() / n, m.cuenta.tragados, m.cuenta.nacidos); }
    {
        let (mut con_musculo, mut con_sentido, mut empuja, mut suma, mut anclados, mut n) = (0, 0, 0, 0i64, 0, 0);
        for s in m.seres.iter().step_by((m.seres.len() / 300).max(1)) {
            let fi = &m.fichas[s.f as usize];
            let mut sis = nervios::construir(&fi.cuerpo, &fi.fen.expuesta);
            n += 1;
            con_musculo += fi.cuerpo.celulas.iter().any(|c| c[2] > 10) as i32;
            con_sentido += (sis.sensores > 0) as i32;
            anclados += (fi.fen.anclaje > fi.fen.empuje) as i32;
            let e = [[600i32, 300]; 4];
            let mut o = nervios::Salidas::default();
            for _ in 0..6 { o = sis.paso(&e, 0); }
            let t = o.empuje[0] + o.empuje[1];
            if t > 0 { empuja += 1; suma += t; }
        }
        {
            use std::sync::atomic::Ordering::Relaxed;
            let antes = nervios::SIN_CONDUCCION.load(Relaxed);
            let (mut distinto, mut gira_n, mut gira_s, mut total_n, mut total_s, mut k, mut con) = (0, 0, 0, 0i64, 0i64, 0, 0);
            for s in m.seres.iter().step_by((m.seres.len() / 300).max(1)) {
                let fi = &m.fichas[s.f as usize];
                let correr = |sin: bool| { nervios::SIN_CONDUCCION.store(sin, Relaxed); let mut sis = nervios::construir(&fi.cuerpo, &fi.fen.expuesta); let mut e = [[0i32; 2]; 4]; e[2][0] = 800; e[1][1] = 600; let mut o = nervios::Salidas::default(); for _ in 0..3 { o = sis.paso(&e, 0); } (o.empuje[0] + o.empuje[1], o.giro(), sis.conductoras) };
                let (tn, gn, cn) = correr(false);
                let (ts, gs, _) = correr(true);
                k += 1; con += (cn > 0) as i32;
                if tn != ts || gn != gs { distinto += 1; }
                gira_n += (gn.abs() * 3 > tn && tn > 0) as i32; gira_s += (gs.abs() * 3 > ts && ts > 0) as i32;
                total_n += tn; total_s += ts;
            }
            nervios::SIN_CONDUCCION.store(antes, Relaxed);
            println!("  ¿CAMBIA ALGO LA CONDUCCIÓN? muestra {k}: con alguna célula conductora {con}; su conducta es distinta sin conducción en {distinto}; giran ante presión a un lado y olor al otro: {gira_n} con conducción, {gira_s} sin ella; empuje medio {} y {}", total_n / k.max(1) as i64, total_s / k.max(1) as i64);
        }
        println!("  MOVIMIENTO (muestra de {n}): con células contráctiles {con_musculo}; con sentidos {con_sentido}; anclados más fuerte de lo que empujan {anclados}; generan empuje ante estímulos {empuja} (empuje medio {})", suma / (empuja.max(1) as i64));
    }
    {
        let n = m.seres.len().max(1) as i64;
        let fi = |s: &mundo::Ser| &m.fichas[s.f as usize];
        let sen: Vec<i64> = (0..4).map(|q| m.seres.iter().map(|s| fi(s).senal[q]).sum::<i64>() / n).collect();
        let pre: Vec<i64> = (0..4).map(|q| m.seres.iter().map(|s| fi(s).pref[q]).sum::<i64>() / n).collect();
        println!("  CRÍAS Y PAREJAS: crían dentro (sueltan crías de más de 1 célula) {} de {}; tamaño medio de cría al soltarla {} milésimas de célula; crías con pareja elegida {}; por fusión de crías {}; señales medias [color, luz, electricidad, sustancias] {:?}; percepción media {:?}; reserva media {}; pegajosidad media {}; con cavidad {}; con bolsillo {}",
            m.seres.iter().filter(|s| fi(s).crianza > 1000).count(), m.seres.len(), m.seres.iter().map(|s| fi(s).crianza as i64).sum::<i64>() / n, m.cuenta.apareados, m.cuenta.de_dos_padres, sen, pre, m.seres.iter().map(|s| fi(s).fen.reserva).sum::<i64>() / n, m.seres.iter().map(|s| fi(s).pega).sum::<i64>() / n, m.seres.iter().filter(|s| fi(s).fen.cavidades > 0).count(), m.seres.iter().filter(|s| fi(s).fen.bolsillos > 0).count());
    }
    { let t = (m.energia[0] + m.energia[1] + m.energia[2]).max(1); println!("  ENERGÍA de toda la corrida: de la luz {}%, de restos {}%, de tragar a otros {}%; viven más de comer que de la luz {} de {}", m.energia[0] * 100 / t, m.energia[1] * 100 / t, m.energia[2] * 100 / t, m.seres.iter().filter(|s| m.fichas[s.f as usize].fen.digiere > m.fichas[s.f as usize].fen.capta_luz).count(), m.seres.len()); }
    { let hondo: i64 = (0..m.w * m.h).filter(|&c| m.altura(c) < -300).map(|c| m.restos_energia(c)).sum(); let todo: i64 = (0..m.w * m.h).map(|c| m.restos_energia(c)).sum(); println!("  RESTOS: entró por muertes {}; se deshizo sin que nadie la comiera {}; comida de restos {}; por tragar {}; queda {} ({}% en lo hondo)", m.restos_cuenta[0], m.restos_cuenta[1], m.energia[1], m.energia[2], todo, hondo * 100 / todo.max(1)); }
    println!("  MUERTES DEL LINAJE DEL SEGUNDO SER INICIAL: de hambre {}, de edad {}, atacados {}, tragados {}", m.causas2[0], m.causas2[1], m.causas2[2], m.causas2[3]);
    println!("  ÉXITO POR TAMAÑO (seres muertos en toda la corrida):");
    for (k, n) in ["1 célula", "2-3 células", "4-9 células", "10 o más"].iter().enumerate() {
        let d = m.diag[k];
        let nacidos = d[0] + d[3];
        println!("    {n}: nacieron y murieron {nacidos}; llegaron a adultos {} ({}%); crías por adulto {:.2}; crías por nacido {:.3}; edad media del adulto {} días", d[0], d[0] * 100 / nacidos.max(1), d[1] as f64 / d[0].max(1) as f64, d[1] as f64 / nacidos.max(1) as f64, d[2] / d[0].max(1));
    }
    let sl = m.suelo_libre();
    println!("  materia aún libre en el suelo, por elemento (por mil): mínimo {}, mediana {}; todos: {:?}", sl.iter().min().unwrap(), { let mut v = sl.clone(); v.sort(); v[v.len() / 2] }, sl);
    let s = t.elapsed().as_secs_f64();
    for (_, e) in &m.eventos { println!("  suceso: {e}"); }
    m.censo();
    println!("  ÁRBOL DE LA VIDA: {} grupos, {} especies ({} vivas)", m.grupos.len(), m.especies.len(), m.especies.iter().filter(|e| e.muere.is_none()).count());
    for (k, g) in m.grupos.iter().enumerate() {
        println!("    grupo {}: {} (desde el año {}{})", k, g.nombre, g.nace / mundo::DIAS_ANO, g.de.map_or(String::new(), |d| format!(", sale de {}", m.grupos[d as usize].nombre)));
    }
    for (k, e) in m.especies.iter().enumerate().filter(|(_, e)| e.vivos > 0).take(25) {
        println!("    {} [{}]: {} vivos, desde el año {}{}; {}; {}", e.nombre, m.grupos[e.grupo as usize].nombre, e.vivos, e.nace / mundo::DIAS_ANO, e.madre.map_or(String::new(), |d| format!(", hija de {}", m.especies[d as usize].nombre)), e.plan.describir(), e.tejidos.join(" + "));
        let _ = k;
    }
    println!("  HITOS ({}):", m.hitos.len());
    for (_, h) in m.hitos.iter().filter(|h| !h.1.contains("se extingue")).take(40) { println!("    {h}"); }
    println!("  materia: exacta en todos los años, elemento por elemento");
    println!("  {:?}", m.cuenta);
    println!("  tiempo en leer genomas {:.1} s, desarrollar cuerpos {:.1} s, analizarlos {:.1} s", m.reloj[0].as_secs_f64(), m.reloj[1].as_secs_f64(), m.reloj[2].as_secs_f64());
    println!("  velocidad: {:.2} años del mundo por segundo ({:.0} s en total)", m.dia as f64 / mundo::DIAS_ANO as f64 / s, s);
}

/// Cortar el mundo por la mitad, guardarlo, cargarlo y seguir debe dar exactamente lo mismo que no cortarlo.
fn prueba_guardar(q: &Quimica) {
    let anos: u64 = std::env::args().nth(3).and_then(|s| s.parse().ok()).unwrap_or(12);
    let fund = buscar_fundadores(q);
    let correr = |m: &mut mundo::Mundo, a: u64| { for _ in 0..a * mundo::DIAS_ANO { m.un_dia(); } };
    let mut a = mundo::Mundo::nuevo(q, 36, 48, 24, &fund, 400, { let mut l = mundo::Leyes::default(); for (nombre, v) in l.campos() { if let Some(x) = std::env::var(format!("F02_LEY_{nombre}")).ok().and_then(|t| t.parse().ok()) { *v = x; } } l });
    a.ritmo_eventos = 10;
    correr(&mut a, anos);
    let fin_a = a.guardar();
    let mut b = mundo::Mundo::nuevo(q, 36, 48, 24, &fund, 400, { let mut l = mundo::Leyes::default(); for (nombre, v) in l.campos() { if let Some(x) = std::env::var(format!("F02_LEY_{nombre}")).ok().and_then(|t| t.parse().ok()) { *v = x; } } l });
    b.ritmo_eventos = 10;
    correr(&mut b, anos / 2);
    let medio = b.guardar();
    drop(b);
    let t = std::time::Instant::now();
    let mut c = mundo::Mundo::cargar(q, &medio).expect("no se pudo cargar lo guardado");
    let carga = t.elapsed().as_secs_f64();
    let igual_al_cargar = c.guardar() == medio;
    correr(&mut c, anos - anos / 2);
    let fin_c = c.guardar();
    println!("\nGUARDAR Y RETOMAR ({anos} años, con eventos 10 veces más frecuentes)");
    println!("  tamaño del mundo guardado: {} KB con {} seres; cargarlo tarda {:.1} s", medio.len() / 1024, c.seres.len(), carga);
    println!("  guardar, cargar y volver a guardar da los mismos bytes: {}", if igual_al_cargar { "sí" } else { "NO" });
    println!("  {anos} años de corrido = {} años + guardar + cargar + {} años: {}", anos / 2, anos - anos / 2, if fin_a == fin_c { "IDÉNTICO, byte a byte" } else { "DISTINTO" });
    println!("  huellas: {:016x} y {:016x}; materia igual: {}", mundo::huella(&fin_a), mundo::huella(&fin_c), a.materia() == c.materia());
    let mut roto = medio.clone(); let k = roto.len() / 2; roto[k] ^= 1;
    println!("  un archivo dañado en un solo bit se rechaza: {}; uno cortado a la mitad se rechaza: {}", mundo::Mundo::cargar(q, &roto).is_none(), mundo::Mundo::cargar(q, &medio[..medio.len() / 2]).is_none());
}

/// Abre un mundo guardado y mide quién puede comerse a quién y por qué.
fn mirar(q: &Quimica) {
    let ruta = std::env::args().nth(3).expect("falta la ruta del mundo guardado");
    let m = mundo::Mundo::cargar(q, &std::fs::read(&ruta).expect("no se pudo leer")).expect("archivo dañado");
    println!("mundo en el año {}, {} seres", m.dia / mundo::DIAS_ANO, m.seres.len());
    for i in 0..m.seres.len().min(8) { println!("  ser {i}: {}", m.informe_ser(i)); }
    let mut clases: Vec<Vec<&mundo::Ser>> = vec![Vec::new(); 4];
    for s in &m.seres { if s.frac >= 1000 { let n = m.fichas[s.f as usize].fen.celulas; clases[match n { 0..=1 => 0, 2..=3 => 1, 4..=9 => 2, _ => 3 }].push(s); } }
    for (k, nom) in ["1 célula", "2-3", "4-9", "10+"].iter().enumerate() {
        let v = &clases[k]; let n = v.len().max(1) as i64;
        let pr = |f: &dyn Fn(&fisiologia::Fenotipo) -> i64| v.iter().map(|s| f(&m.fichas[s.f as usize].fen)).sum::<i64>() / n;
        println!("  adultos de {nom}: {}; por célula: luz {}, digestión {}, gasto {}; coraza {}, toxina {}, empuje {}, anclaje {}, nervio {}, caras {}", v.len(),
            pr(&|f| f.capta_luz / f.celulas.max(1) as i64), pr(&|f| f.digiere / f.celulas.max(1) as i64), pr(&|f| f.costo / f.celulas.max(1) as i64), pr(&|f| f.coraza), pr(&|f| f.toxina), pr(&|f| f.empuje), pr(&|f| f.anclaje), pr(&|f| f.nervio), pr(&|f| f.caras as i64));
    }
    if let Some(g) = clases[3].iter().find(|s| m.fichas[s.f as usize].fen.expuesta.iter().filter(|&&e| e == 0).count() >= 4) { let t: String = m.fichas[g.f as usize].adn.iter().map(|b| (b + b'0') as char).collect(); let _ = std::fs::write("/tmp/grande.adn", t); }
    // tejidos: cuántas células interiores hay, qué hacen y cuán distintas son entre sí
    for (k, nom) in ["1 célula", "2-3", "4-9", "10+"].iter().enumerate() {
        let v = &clases[k]; if v.is_empty() { continue; }
        let n = v.len() as i64;
        let (mut inter, mut asf, mut tipos, mut cav, mut bol, mut dif, mut alto, mut ancho) = (0i64, 0i64, 0i64, 0, 0, 0i64, 0i64, 0i64);
        let (mut f_in, mut f_ex, mut n_in, mut n_ex) = ([0i64; N_FUN], [0i64; N_FUN], 0i64, 0i64);
        let mut hist = [0u32; 6];
        for s in v.iter() {
            let fi = &m.fichas[s.f as usize];
            let (c, f) = (&fi.cuerpo, &fi.fen);
            asf += f.asfixiadas as i64; tipos += c.tipos as i64; cav += (f.cavidades > 0) as i32; bol += (f.bolsillos > 0) as i32; alto += f.alto as i64; ancho += f.ancho as i64;
            hist[c.tipos.min(5)] += 1;
            for (j, cel) in c.celulas.iter().enumerate() {
                let dentro = f.expuesta.get(j).map_or(false, |&e| e == 0);
                if dentro { inter += 1; n_in += 1; for p in 0..N_FUN { f_in[p] += cel[p].max(0) as i64; } } else { n_ex += 1; for p in 0..N_FUN { f_ex[p] += cel[p].max(0) as i64; } }
            }
            // diferencia media entre la primera célula y las demás, en tanto por mil
            if c.celulas.len() > 1 {
                let a0 = &c.celulas[0];
                let mut d = 0i64;
                for cel in c.celulas.iter().skip(1) { let (mut x, mut t) = (0i64, 1i64); for p in 0..N_FUN { x += (a0[p] - cel[p]).abs() as i64; t += a0[p].abs() as i64 + cel[p].abs() as i64; } d += x * 1000 / t; }
                dif += d / (c.celulas.len() as i64 - 1);
            }
        }
        let top = |f: &[i64; N_FUN]| { let mut o: Vec<usize> = (0..N_FUN).collect(); o.sort_by_key(|&p| std::cmp::Reverse(f[p])); format!("{} ({}), {} ({}), {} ({})", NOMBRES_FUN[o[0]], f[o[0]], NOMBRES_FUN[o[1]], f[o[1]], NOMBRES_FUN[o[2]], f[o[2]]) };
        for p in 0..N_FUN { f_in[p] /= n_in.max(1); f_ex[p] /= n_ex.max(1); }
        println!("  TEJIDOS en adultos de {nom}: células interiores {} por mil; asfixiadas {} por mil; tejidos medios {} por mil (cuántos seres tienen 1,2,3,4,5+: {:?}); con cavidad {}; con bolsillo {}; alto x ancho medio {}x{} (décimas); diferencia media entre células de un mismo cuerpo {} por mil", inter * 1000 / (n_in + n_ex).max(1), asf * 1000 / (n_in + n_ex).max(1), tipos * 1000 / n, &hist[1..], cav, bol, alto * 10 / n, ancho * 10 / n, dif / n);
        println!("      costo: células {}, fabricar {}, caras {}; fabricación media por célula interior {} y exterior {} (suma de funciones)", v.iter().map(|s| m.fichas[s.f as usize].fen.costo_celulas).sum::<i64>() / n, v.iter().map(|s| m.fichas[s.f as usize].fen.costo_fabricar).sum::<i64>() / n, v.iter().map(|s| m.fichas[s.f as usize].fen.costo_caras).sum::<i64>() / n, f_in.iter().map(|x| x.abs()).sum::<i64>(), f_ex.iter().map(|x| x.abs()).sum::<i64>());
        { let mut d = [0u64; 4]; for s in v.iter() { for k in 0..4 { d[k] += m.fichas[s.f as usize].fen.por_dist[k] as u64; } } let t = d.iter().sum::<u64>().max(1); println!("      células por distancia de reparto (por mil): superficie {}, 1-3 (con transporte) {}, 4-7 {}, 8+ {}", d[0] * 1000 / t, d[1] * 1000 / t, d[2] * 1000 / t, d[3] * 1000 / t); }
        println!("      aguante medio {}; reserva media {}; tope de energía medio {}; costo medio {}; con alto > 2: {}", v.iter().map(|s| m.fichas[s.f as usize].fen.aguante).sum::<i64>() / n, v.iter().map(|s| m.fichas[s.f as usize].fen.reserva).sum::<i64>() / n, v.iter().map(|s| m.fichas[s.f as usize].tope_e).sum::<i64>() / n, v.iter().map(|s| m.fichas[s.f as usize].fen.costo).sum::<i64>() / n, v.iter().filter(|s| m.fichas[s.f as usize].fen.alto > 2).count());
        println!("      intestino medio {}; buche medio {} (décimas); con intestino {} de {}", v.iter().map(|s| m.fichas[s.f as usize].fen.intestino).sum::<i64>() / n, v.iter().map(|s| m.fichas[s.f as usize].fen.buche as i64 * 10).sum::<i64>() / n, v.iter().filter(|s| m.fichas[s.f as usize].fen.intestino > 100).count(), n);
        println!("      células exteriores hacen: {}", top(&f_ex));
        if n_in > 0 { println!("      células interiores hacen: {}", top(&f_in)); }
    }
    // ¿pueden los grandes tragarse a los de 1 célula?
    let mut r = Azar::nuevo(1);
    let grandes: Vec<&mundo::Ser> = clases[2].iter().chain(clases[3].iter()).copied().collect();
    if grandes.is_empty() || clases[0].is_empty() { return; }
    let (mut puede, mut falla_quimica, mut falla_coraza, mut total, mut dsum) = (0, 0, 0, 0, 0i64);
    for _ in 0..3000 {
        let (a, b) = (grandes[r.hasta(grandes.len() as u32) as usize], clases[0][r.hasta(clases[0].len() as u32) as usize]);
        let (fa, fb) = (&m.fichas[a.f as usize], &m.fichas[b.f as usize]);
        let d = (350 + cuerpo::digestibilidad(&fa.cuerpo, &fb.cuerpo) as i64 * 2).min(1000);
        total += 1; dsum += d;
        let fuerza = fa.fen.digiere * d / 1000;
        if fuerza > fb.fen.coraza / 4 + 20 { puede += 1 } else if fa.fen.digiere > fb.fen.coraza / 4 + 20 { falla_quimica += 1 } else { falla_coraza += 1 }
    }
    println!("  de {total} encuentros entre un adulto de 4+ células y uno de 1 célula: puede tragarlo {puede}; no puede por química {falla_quimica}; no puede ni con química perfecta (coraza o poca digestión) {falla_coraza}; encaje medio {}", dsum / total);
}

/// ¿Qué modos de vida hay entre genomas al azar? Sirve para elegir seres iniciales sin diseñarlos.
fn censo_azar(q: &Quimica) {
    let n: usize = std::env::args().nth(3).and_then(|s| s.parse().ok()).unwrap_or(30000);
    let mut r = Azar::nuevo(2026);
    let (mut cuerpos, mut luz_ok, mut comedores, mut moviles, mut com_mov) = (0, 0, 0, 0, 0);
    let mut cubren = [0u32; 4];
    let mut mejores: Vec<(i64, String)> = Vec::new();
    for k in 0..n {
        let adn: Vec<u8> = (0..9000).map(|_| r.hasta(4) as u8).collect();
        let c = cuerpo::desarrollar(&cuerpo::leer_genoma(q, &adn));
        if c.pos.len() < 3 { continue; }
        cuerpos += 1;
        let f = fisiologia::analizar(&c, adn.len());
        if f.asfixiadas * 10 > f.celulas * 3 { continue; }
        let come = f.digiere > f.capta_luz;
        let mueve = f.empuje > f.anclaje && f.velocidad() >= 5;
        if f.balance() > 0 { luz_ok += 1; }
        if come { comedores += 1; }
        if mueve { moviles += 1; }
        if come && mueve { com_mov += 1; }
        for (k, rinde) in [1000i64, 2000, 3000, 4000].iter().enumerate() { if f.digiere * 350 / 1000 * rinde / 1000 > f.costo { cubren[k] += 1; } }
        if come && f.celulas <= 12 {
            mejores.push((f.digiere * 1000 / f.costo.max(1), format!("genoma nº {k}: {} células, {} tipos, digiere {}, luz {}, gasta {}, empuje {}, anclaje {}, coraza {}", f.celulas, c.tipos, f.digiere, f.capta_luz, f.costo, f.empuje, f.anclaje, f.coraza)));
        }
    }
    println!("\nCENSO de {n} genomas al azar: {cuerpos} forman cuerpo de 3+ células");
    println!("  ganan más de la luz de lo que gastan: {luz_ok}; digieren más de lo que captan de luz: {comedores}; pueden desplazarse: {moviles}; digieren y se desplazan: {com_mov}");
    println!("  cubrirían su gasto solo digiriendo restos (encaje mínimo) si comer rindiera x1, x2, x3, x4: {:?}", cubren);
    mejores.sort(); mejores.reverse();
    for (nota, t) in mejores.iter().take(8) { println!("  comedor (digestión/gasto {nota}‰): {t}"); }
}

/// Los seres iniciales: se buscan entre 40.000 genomas al azar y se guardan para no repetir la búsqueda.
/// Uno que vive de la luz con el mejor margen, y uno que vive de comer y puede desplazarse.
pub fn buscar_fundadores(q: &Quimica) -> Vec<Vec<u8>> {
    let hol = cuerpo::HOLGURA.load(std::sync::atomic::Ordering::Relaxed);
    let ruta = if hol == 2000 { format!("target/fundadores_{}_v2.txt", q.semilla) } else { format!("target/fundadores_{}_v2_h{}.txt", q.semilla, hol) };
    if let Ok(t) = std::fs::read_to_string(&ruta) {
        let v: Vec<Vec<u8>> = t.lines().map(|l| l.bytes().map(|b| b - b'0').collect()).collect();
        if v.len() == 2 { return v; }
    }
    let mut r = Azar::nuevo(2026);
    let (mut luz, mut come): (Option<(i64, Vec<u8>)>, Option<(i64, Vec<u8>)>) = (None, None);
    for _ in 0..40000 {
        let adn: Vec<u8> = (0..9000).map(|_| r.hasta(4) as u8).collect();
        let c = cuerpo::desarrollar(&cuerpo::leer_genoma(q, &adn));
        if c.pos.len() < 4 || c.pos.len() > 9 { continue; }
        let f = fisiologia::analizar(&c, adn.len());
        if f.asfixiadas * 10 > f.celulas * 3 { continue; }
        // el que vive de la luz se elige por cuánto le sobra SOLO con la luz: es su margen ante años malos
        if f.capta_luz > f.costo {
            let nota = (f.capta_luz - f.costo) * 1000 / f.costo.max(1);
            if luz.as_ref().map_or(true, |m| nota > m.0) { luz = Some((nota, adn.clone())); }
        }
        if f.digiere > f.capta_luz * 2 && f.empuje > f.anclaje && f.velocidad() >= 5 {
            let nota = f.digiere * 1000 / f.costo.max(1);
            if come.as_ref().map_or(true, |m| nota > m.0) { come = Some((nota, adn)); }
        }
    }
    let v = vec![luz.expect("ningún genoma al azar vive de la luz").1, come.expect("ningún genoma al azar vive de comer").1];
    let texto: Vec<String> = v.iter().map(|a| a.iter().map(|b| (b + b'0') as char).collect()).collect();
    let _ = std::fs::write(&ruta, texto.join("\n"));
    v
}

/// ¿Puede el desarrollo hacer que las células de dentro sean distintas de las de fuera? Se toma un
/// cuerpo grande del mundo y se selecciona SOLO por ese contraste, para saber si es alcanzable.
fn prueba_tejidos(q: &Quimica) {
    let adn0: Vec<u8> = std::fs::read_to_string("/tmp/grande.adn").expect("falta /tmp/grande.adn (correr mirar)").bytes().map(|b| b - b'0').collect();
    let gens: usize = std::env::args().nth(3).and_then(|s| s.parse().ok()).unwrap_or(80);
    let medir = |adn: &[u8]| -> (i64, usize, usize, usize) {
        let c = cuerpo::desarrollar(&cuerpo::leer_genoma(q, adn));
        if c.pos.len() < 8 { return (-1, 0, 0, 0); }
        let f = fisiologia::analizar(&c, adn.len());
        let (mut fi, mut fe, mut ni, mut ne) = ([0i64; N_FUN], [0i64; N_FUN], 0i64, 0i64);
        for (j, cel) in c.celulas.iter().enumerate() {
            if f.expuesta[j] == 0 { ni += 1; for p in 0..N_FUN { fi[p] += cel[p].max(0) as i64; } } else { ne += 1; for p in 0..N_FUN { fe[p] += cel[p].max(0) as i64; } }
        }
        if ni < 2 || ne < 2 { return (-1, c.tipos, c.pos.len(), ni as usize); }
        let (mut d, mut t) = (0i64, 1i64);
        for p in 0..N_FUN { let (a, b) = (fi[p] / ni, fe[p] / ne); d += (a - b).abs(); t += a + b; }
        (d * 1000 / t, c.tipos, c.pos.len(), ni as usize)
    };
    let mut r = Azar::nuevo(11);
    let mut pob: Vec<(Vec<u8>, (i64, usize, usize, usize))> = (0..120).map(|_| (adn0.clone(), medir(&adn0))).collect();
    println!("\nTEJIDOS EN LABORATORIO: se selecciona solo por contraste entre células de dentro y de fuera");
    for g in 0..=gens {
        if g % (gens / 8).max(1) == 0 {
            let ok: Vec<&(Vec<u8>, (i64, usize, usize, usize))> = pob.iter().filter(|p| p.1 .0 >= 0).collect();
            let n = ok.len().max(1) as i64;
            println!("  gen {g:>3}: contraste medio {} por mil, mejor {}; tejidos medios {} por mil, máximo {}; células {}; interiores {}", ok.iter().map(|p| p.1 .0).sum::<i64>() / n, ok.iter().map(|p| p.1 .0).max().unwrap_or(0), ok.iter().map(|p| p.1 .1 as i64 * 1000).sum::<i64>() / n, ok.iter().map(|p| p.1 .1).max().unwrap_or(0), ok.iter().map(|p| p.1 .2 as i64).sum::<i64>() / n, ok.iter().map(|p| p.1 .3 as i64).sum::<i64>() / n);
        }
        let mut nueva = Vec::with_capacity(120);
        for _ in 0..120 {
            let mut m = r.hasta(120) as usize;
            for _ in 0..2 { let o = r.hasta(120) as usize; if pob[o].1 .0 > pob[m].1 .0 { m = o; } }
            let mut adn = pob[m].0.clone();
            herencia::mutar(&mut adn, &mut r, 0, 1000);
            let v = medir(&adn);
            nueva.push((adn, v));
        }
        pob = nueva;
    }
}

/// De qué vive cada quien: corre 30 días un mundo guardado y cuenta de dónde sale la energía, por profundidad.
fn comer(q: &Quimica) {
    let ruta = std::env::args().nth(3).expect("falta la ruta del mundo guardado");
    let mut m = mundo::Mundo::cargar(q, &std::fs::read(&ruta).expect("no se pudo leer")).expect("archivo dañado");
    let dias = 30i64;
    let antes = m.cuenta.tragados;
    let (n0, a0, d0, f0) = (m.cuenta.nacidos, m.cuenta.apareados, m.cuenta.de_dos_padres, m.cuenta.concepciones_fallidas);
    for _ in 0..dias { m.un_dia(); }
    println!("SEXO en {dias} días: nacidos {}; concebidos tomando células reproductoras de otro {}; nacidos de dos crías fundidas {}; concepciones fallidas {}; adultos soltando células reproductoras ahora {} de {}", m.cuenta.nacidos - n0, m.cuenta.apareados - a0, m.cuenta.de_dos_padres - d0, m.cuenta.concepciones_fallidas - f0, m.seres.iter().filter(|s| s.suelta && s.frac >= 1000).count(), m.seres.iter().filter(|s| s.frac >= 1000).count());
    println!("DE QUÉ VIVEN (año {}, {} seres, {} días medidos; tragados en esos días: {})", m.dia / mundo::DIAS_ANO, m.seres.len(), dias, m.cuenta.tragados - antes);
    { let ad: Vec<&mundo::Ser> = m.seres.iter().filter(|s| s.frac >= 1000).collect(); let n = ad.len().max(1) as i64;
      let sen: Vec<i64> = (0..4).map(|q| ad.iter().map(|s| m.fichas[s.f as usize].senal[q]).sum::<i64>() / n).collect();
      let pre: Vec<i64> = (0..4).map(|q| ad.iter().map(|s| m.fichas[s.f as usize].pref[q]).sum::<i64>() / n).collect();
      println!("  elecciones de pareja {}; candidatos medios {} (décimas); elecciones donde las notas diferían {}; señal media que emiten {:?}; sensibilidad media {:?}", m.eleccion[0], m.eleccion[1] * 10 / m.eleccion[0].max(1), m.eleccion[2], sen, pre); }
    let (w, h) = (m.w, m.h);
    for (k, nom) in ["tierra", "mar somero (0 a -150)", "mar medio (-150 a -350)", "mar hondo (bajo -350)"].iter().enumerate() {
        let f = m.franja[k];
        let lugares = (0..w * h).filter(|&c| m.franja_de(c) == k).count() as i64;
        let restos: i64 = (0..w * h).filter(|&c| m.franja_de(c) == k).map(|c| m.restos_energia(c)).sum();
        let luz: i64 = (0..w * h).filter(|&c| m.franja_de(c) == k).map(|c| m.luz_c(c)).sum::<i64>() / lugares.max(1);
        let sd = f[3].max(1);
        println!("  {nom}: {lugares} lugares, luz media {luz}; seres {}; células medias {} (décimas); por ser y día: luz {}, restos {}, tragar {}, gasto {}; restos sin comer por lugar {}", f[3] / dias, f[4] * 10 / sd, f[0] / sd, f[1] / sd, f[2] / sd, f[5] / sd, restos / lugares.max(1));
    }
    let (mut come50, mut traga50, mut traga10, mut con) = (0, 0, 0, 0);
    let (mut chupa50, mut chupa10) = (0, 0);
    let mut mejores: Vec<(i64, usize)> = Vec::new();
    for s in &m.seres {
        let fi = &m.fichas[s.f as usize]; let t = fi.ing[0] + fi.ing[1] + fi.ing[2] + fi.ing[3];
        if fi.ing[3] * 2 > t { chupa50 += 1; } if fi.ing[3] * 10 > t { chupa10 += 1; }
        if t <= 0 { continue; }
        con += 1;
        if (fi.ing[1] + fi.ing[2]) * 2 > t { come50 += 1; }
        if fi.ing[2] * 2 > t { traga50 += 1; }
        if fi.ing[2] * 10 > t { traga10 += 1; }
        mejores.push((fi.ing[2] * 1000 / t, s.f as usize));
    }
    println!("  de {con} seres con ingreso medido: sacan más de la mitad de comer (restos + tragar) {come50}; más de la mitad de tragar {traga50}; más de un décimo de tragar {traga10}");
    { let tot: u64 = m.concha.iter().map(|c| c.iter().sum::<u64>()).sum(); let con = m.concha.iter().filter(|c| c.iter().sum::<u64>() > 0).count(); let at: u64 = m.seres.iter().filter(|s| s.frac >= 1000).map(|s| s.at.iter().sum::<u64>()).sum::<u64>() / m.seres.iter().filter(|s| s.frac >= 1000).count().max(1) as u64;
      println!("  conchas: materia total {tot}, lugares con concha {con} de {}, media por lugar con concha {}; materia media de un adulto {at}", m.w * m.h, tot / con.max(1) as u64); }
    { let n = m.seres.len().max(1); let cond = m.seres.iter().filter(|s| m.fichas[s.f as usize].sis.conductoras > 0).count(); let rap = m.seres.iter().filter(|s| m.fichas[s.f as usize].sis.hay_rapidas).count();
      let sen = m.seres.iter().filter(|s| m.fichas[s.f as usize].sis.sensores > 0).count(); let efe = m.seres.iter().filter(|s| m.fichas[s.f as usize].sis.efectoras > 0).count();
      let con: usize = m.seres.iter().map(|s| m.fichas[s.f as usize].sis.conexiones()).sum::<usize>() / n;
      println!("  nervios: de {n} seres, con células sensoras {sen}, efectoras {efe}, con células conductoras {cond}, con conexiones rápidas {rap}; conexiones medias {con}"); }
    { let mut con = 0; let (mut ap, mut he, mut mx, mut viejos) = (0i64, 0i64, 0i64, 0); for s in &m.seres { let (p, a, h) = s.sis.aprendizaje(); if p { con += 1; } if s.edad > 50 && h > 0 { viejos += 1; ap += a; he += h; mx = mx.max(a * 1000 / h); } }
      println!("  aprender: seres con nodos que aprenden {con} de {}; en {viejos} seres de más de 50 días, lo aprendido es {} por mil de lo heredado (máximo {} por mil)", m.seres.len(), ap * 1000 / he.max(1), mx); }
    { let peg: Vec<&mundo::Ser> = m.seres.iter().filter(|s| s.pegado != 0).collect(); let dan = peg.iter().filter(|s| m.fichas[s.f as usize].fen.secrecion > 0).count(); let chupan = peg.iter().filter(|s| m.fichas[s.f as usize].fen.chupa > 0).count();
      let mut anf = std::collections::HashSet::new(); for s in &peg { anf.insert(s.pegado); }
      println!("  simbiosis: pegados ahora {} (anfitriones {}), de ellos secretan {} y tienen canales {}; en {} días: pegado-días {}, energía dada al anfitrión {}, chupada al anfitrión {}", peg.len(), anf.len(), dan, chupan, dias, m.simb[0], m.simb[1], m.simb[2]); }
    println!("  chupar: {} veces, energía pasada {}; seres que sacan más de la mitad de chupar a otros {}; más de un décimo {}", m.chupado[0], m.chupado[1], chupa50, chupa10);
    mejores.sort(); mejores.dedup(); mejores.reverse();
    for &(p, f) in mejores.iter().take(5) {
        let fi = &m.fichas[f];
        println!("    genoma que más traga: {p} por mil de su ingreso; células {}, luz {}, digiere {}, intestino {}, buche {}, empuje {}, costo {}; ingreso luz/restos/tragar {:?}", fi.fen.celulas, fi.fen.capta_luz, fi.fen.digiere, fi.fen.intestino, fi.fen.buche, fi.fen.empuje, fi.fen.costo, fi.ing);
    }
}

fn rss() -> String { std::fs::read_to_string("/proc/self/status").unwrap_or_default().lines().filter(|l| l.starts_with("VmRSS") || l.starts_with("VmHWM")).map(|l| l.split_whitespace().nth(1).unwrap_or("0").parse::<u64>().unwrap_or(0) / 1024).map(|v| v.to_string()).collect::<Vec<_>>().join("/") }

/// Cuánta memoria ocupa cada parte de un mundo guardado (estimación por tamaños de los datos).
fn memoria(q: &Quimica) {
    println!("al empezar (RSS/pico MB): {}", rss());
    let ruta = std::env::args().nth(3).expect("falta la ruta del mundo guardado");
    let datos = std::fs::read(&ruta).expect("no se pudo leer");
    println!("archivo leído ({} MB): {}", datos.len() >> 20, rss());
    let mut m = mundo::Mundo::cargar(q, &datos).expect("archivo dañado");
    drop(datos);
    println!("mundo cargado: {}", rss());
    let (mut adn, mut cel, mut gr, mut sis, mut vivas) = (0usize, 0usize, 0usize, 0usize, 0usize);
    for f in &m.fichas { if f.adn.is_empty() { continue; } vivas += 1; adn += f.adn.capacity(); cel += f.cuerpo.celulas.capacity() * 160 + f.cuerpo.pos.capacity() * 2 + f.cuerpo.tipo.capacity(); gr += f.cuerpo.grilla.capacity() * 2 + f.fen.expuesta.capacity(); sis += f.sis.tamano(); }
    let sis_seres: usize = m.seres.iter().map(|s| s.sis.tamano()).sum();
    println!("fichas con genoma {vivas} de {}: ADN {} MB, células {} MB, grillas {} MB, nervios {} MB", m.fichas.len(), adn >> 20, cel >> 20, gr >> 20, sis >> 20);
    println!("seres {}: nervios propios {} MB", m.seres.len(), sis_seres >> 20);
    let (n, b) = q.memo_info(); println!("memoria de plegado: {n} proteínas, {} MB", b >> 20);
    let muertas: usize = m.fichas.iter().filter(|f| f.adn.is_empty()).map(|f| f.cuerpo.celulas.capacity() * 160 + f.cuerpo.grilla.capacity() * 2 + f.sis.tamano()).sum(); println!("fichas sin genoma (libres): {} MB", muertas >> 20);
    q.memo_vaciar(); println!("tras vaciar la memoria de plegado: {}", rss());
    for _ in 0..365 { m.un_dia(); }
    println!("tras 1 año: {}", rss());
}
