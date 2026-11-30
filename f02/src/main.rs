mod azar;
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

fn main() {
    let semilla: u64 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(36);
    let q = Quimica::generar(semilla);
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
