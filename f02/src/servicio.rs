//! Etapa 8b de F-02: el mundo como servicio que no se detiene ni se reinicia solo.
//!
//! `f02 <semilla> vivir <carpeta> [segundos]`: retoma el mundo guardado en la carpeta, o lo crea
//! una única vez si la carpeta está vacía. Si hay un mundo guardado y no se puede leer, se detiene
//! y avisa: jamás crea uno nuevo encima.
use crate::mundo::*;
use crate::quimica::Quimica;
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::Path;

/// Escribe un archivo entero o nada: primero a un temporal, lo asegura en disco y lo renombra.
fn escribir(carpeta: &Path, nombre: &str, datos: &[u8]) -> std::io::Result<()> {
    let tmp = carpeta.join(format!("{nombre}.tmp"));
    let mut f = std::fs::File::create(&tmp)?;
    f.write_all(datos)?;
    f.sync_all()?;
    std::fs::rename(tmp, carpeta.join(nombre))
}

fn js(t: &str) -> String {
    let mut o = String::from("\"");
    for c in t.chars() { match c { '"' => o += "\\\"", '\\' => o += "\\\\", '\n' => o += "\\n", c => o.push(c) } }
    o + "\""
}

pub fn guardar_mundo(m: &Mundo, carpeta: &Path) -> std::io::Result<()> {
    // el guardado anterior se conserva como respaldo
    if carpeta.join("mundo.f02").exists() { let _ = std::fs::copy(carpeta.join("mundo.f02"), carpeta.join("mundo.ant")); }
    escribir(carpeta, "mundo.f02", &m.guardar())
}

pub fn exportar(m: &Mundo, carpeta: &Path, anos_por_dia_real: f64) -> std::io::Result<()> {
    let (ano, dia) = (m.dia / DIAS_ANO, m.dia % DIAS_ANO);
    let vivas: Vec<usize> = (0..m.especies.len()).filter(|&k| m.especies[k].muere.is_none()).collect();
    let mut por_esp = vec![0u32; m.especies.len()];
    let (mut celulas, mut moviles, mut tierra, mut adultos) = (0u64, 0u32, 0u32, 0u32);
    let mut pob = vec![0u32; m.w * m.h];
    for s in &m.seres {
        let fi = &m.fichas[s.f as usize];
        por_esp[fi.esp as usize] += 1;
        celulas += fi.fen.celulas as u64;
        moviles += (s.recorrido > 0) as u32;
        adultos += (s.frac >= 1000) as u32;
        let c = s.y as usize * m.w + s.x as usize;
        pob[c] += 1;
        tierra += (m.altura(c) >= 0) as u32;
    }
    let n = m.seres.len().max(1) as u64;
    // estado.json
    let c = &m.cuenta;
    let estado = format!("{{\"mundo\":\"F-02\",\"dia_total\":{},\"ano\":{ano},\"dia\":{dia},\"seres\":{},\"adultos\":{adultos},\"genomas\":{},\"especies_vivas\":{},\"especies_total\":{},\"grupos\":{},\"celulas_promedio\":{},\"se_desplazan\":{moviles},\"en_tierra\":{tierra},\"nacidos\":{},\"de_dos_padres\":{},\"con_otro\":{},\"muertos_hambre\":{},\"muertos_edad\":{},\"tragados\":{},\"muertos_evento\":{},\"anos_por_dia_real\":{:.1},\"perillas\":{{\"luz\":{},\"calor\":{},\"eventos\":{},\"mutacion\":{},\"mar\":{}}},\"actos_hechos\":{}}}",
        m.dia, m.seres.len(), m.fichas.iter().filter(|f| !f.adn.is_empty()).count(), vivas.len(), m.especies.len(), m.grupos.len(), celulas / n, c.nacidos, c.de_dos_padres, c.apareados, c.muertos_hambre, c.muertos_edad, c.tragados, c.muertos_evento, anos_por_dia_real, m.perillas.luz, m.perillas.calor, m.perillas.eventos, m.perillas.mutacion, m.perillas.mar, m.actos_hechos);
    escribir(carpeta, "estado.json", estado.as_bytes())?;
    // arbol.json
    let mut a = String::from("{\"grupos\":[");
    for (k, g) in m.grupos.iter().enumerate() {
        let _ = write!(a, "{}{{\"id\":{k},\"nombre\":{},\"nace\":{},\"de\":{}}}", if k > 0 { "," } else { "" }, js(&g.nombre), g.nace / DIAS_ANO, g.de.map_or("null".to_string(), |d| d.to_string()));
    }
    a += "],\"especies\":[";
    for (k, e) in m.especies.iter().enumerate() {
        let tej: Vec<String> = e.tejidos.iter().map(|t| js(t)).collect();
        let _ = write!(a, "{}{{\"id\":{k},\"nombre\":{},\"madre\":{},\"nace\":{},\"muere\":{},\"grupo\":{},\"vivos\":{},\"es\":{},\"tejidos\":[{}]}}", if k > 0 { "," } else { "" }, js(&e.nombre), e.madre.map_or("null".to_string(), |d| d.to_string()), e.nace / DIAS_ANO, e.muere.map_or("null".to_string(), |d| (d / DIAS_ANO).to_string()), e.grupo, por_esp[k], js(&e.plan.describir()), tej.join(","));
    }
    a += "]}";
    escribir(carpeta, "arbol.json", a.as_bytes())?;
    // mapa.json
    let alt: Vec<String> = (0..m.w * m.h).map(|c| m.altura(c).to_string()).collect();
    let pb: Vec<String> = pob.iter().map(|v| v.to_string()).collect();
    let luz: Vec<String> = (0..m.w * m.h).map(|c| m.luz_c(c).to_string()).collect();
    // conchas por lugar, en escala 0 a 9 (9 = la cantidad de la ley CONCHA o más)
    let tope_concha = (m.leyes.concha.max(1)) as u64;
    let con: Vec<String> = (0..m.w * m.h).map(|c| (m.concha[c].iter().sum::<u64>() * 9 / tope_concha).min(9).to_string()).collect();
    escribir(carpeta, "mapa.json", format!("{{\"w\":{},\"h\":{},\"dia\":{},\"altura\":[{}],\"seres\":[{}],\"luz\":[{}],\"concha\":[{}]}}", m.w, m.h, m.dia, alt.join(","), pb.join(","), luz.join(","), con.join(",")).as_bytes())?;
    // cuerpos.json: una muestra de seres con su cuerpo real, célula por célula
    let mut cu = String::from("[");
    let salto = (m.seres.len() / 60).max(1);
    let mut primero = true;
    for s in m.seres.iter().step_by(salto) {
        let fi = &m.fichas[s.f as usize];
        let cel: Vec<String> = fi.cuerpo.pos.iter().enumerate().map(|(k, &(x, y))| format!("[{x},{y},{}]", fi.cuerpo.tipo[k])).collect();
        let _ = write!(cu, "{}{{\"x\":{},\"y\":{},\"crecido\":{},\"edad\":{},\"especie\":{},\"nombre\":{},\"luz\":{},\"digiere\":{},\"gasta\":{},\"recorrido\":{},\"celulas\":[{}]}}", if primero { "" } else { "," }, s.x, s.y, s.frac, s.edad, fi.esp, js(&m.especies[fi.esp as usize].nombre), fi.fen.capta_luz, fi.fen.digiere, fi.fen.costo, s.recorrido, cel.join(","));
        primero = false;
    }
    cu += "]";
    escribir(carpeta, "cuerpos.json", cu.as_bytes())?;
    // bitacora.txt: lo que pasó, para leer o copiar
    let mut b = String::new();
    let _ = writeln!(b, "BITÁCORA DE F-02\nAño {ano}, día {dia} (día {} desde el origen)\n", m.dia);
    let _ = writeln!(b, "SERES VIVOS: {} ({adultos} adultos), {} células en promedio\nESPECIES VIVAS: {} de {} que han existido; GRUPOS: {}", m.seres.len(), celulas / n, vivas.len(), m.especies.len(), m.grupos.len());
    let _ = writeln!(b, "SE DESPLAZAN POR SU PROPIO EMPUJE: {moviles}; EN TIERRA: {tierra}");
    let _ = writeln!(b, "DESDE EL ORIGEN: {} nacidos ({} concebidos con células reproductoras de otro adulto; {} más por fusión de dos crías); muertos: {} de hambre, {} de edad, {} tragados por otro, {} atacados, {} por eventos", c.nacidos, c.apareados, c.de_dos_padres, c.muertos_hambre, c.muertos_edad, c.tragados, c.muertos_ataque, c.muertos_evento);
    let _ = writeln!(b, "VELOCIDAD: {:.1} años del mundo por día real\n\nSUCESOS DEL PLANETA", anos_por_dia_real);
    for (_, e) in &m.eventos { let _ = writeln!(b, "  {e}"); }
    let _ = writeln!(b, "\nÉXITO POR TAMAÑO (medido desde la última vez que se retomó el mundo)");
    for (k, nom) in ["1 célula", "2-3 células", "4-9 células", "10 o más"].iter().enumerate() {
        let d = m.diag[k];
        let nac = d[0] + d[3];
        let vivos = m.seres.iter().filter(|s| { let n = m.fichas[s.f as usize].fen.celulas; (match n { 0..=1 => 0, 2..=3 => 1, 4..=9 => 2, _ => 3 }) == k }).count();
        let _ = writeln!(b, "  {nom}: vivos {vivos}; muertos {nac}; llegaron a adultos {}%; crías por nacido {:.3}; edad media del adulto {} días", d[0] * 100 / nac.max(1), d[1] as f64 / nac.max(1) as f64, d[2] / d[0].max(1));
    }
    let (mut luz, mut dig, mut gas) = (0i64, 0i64, 0i64);
    for s in &m.seres { let f = &m.fichas[s.f as usize].fen; luz += f.capta_luz; dig += f.digiere; gas += f.costo; }
    let _ = writeln!(b, "  capacidad sumada de todos: captar luz {luz}, digerir {dig}, gasto {gas}; suelo libre mínimo {} por mil", m.suelo_libre().iter().min().unwrap_or(&0));
    let _ = writeln!(b, "\nHITOS DE LA VIDA");
    for (_, h) in &m.hitos { let _ = writeln!(b, "  {h}"); }
    escribir(carpeta, "bitacora.txt", b.as_bytes())?;
    // cronica.txt: el detalle de cada especie viva
    let mut cr = String::new();
    let _ = writeln!(cr, "CRÓNICA DE F-02 — año {ano}, día {dia}\n");
    for (k, g) in m.grupos.iter().enumerate() {
        let suyas: Vec<usize> = vivas.iter().copied().filter(|&e| m.especies[e].grupo as usize == k).collect();
        if suyas.is_empty() { continue; }
        let _ = writeln!(cr, "GRUPO: {} (desde el año {}{})", g.nombre, g.nace / DIAS_ANO, g.de.map_or(String::new(), |d| format!(", sale de {}", m.grupos[d as usize].nombre)));
        for e in suyas {
            let es = &m.especies[e];
            let _ = writeln!(cr, "  {}: {} vivos; desde el año {}{}\n    es un {}\n    tejidos: {}", es.nombre, por_esp[e], es.nace / DIAS_ANO, es.madre.map_or(String::new(), |d| format!(", hija de {}", m.especies[d as usize].nombre)), es.plan.describir(), es.tejidos.join("; "));
        }
    }
    escribir(carpeta, "cronica.txt", cr.as_bytes())
}

/// Lee perillas.txt de la carpeta del mundo. Formato, una orden por línea:
///   luz = 1000 | calor = 0 | eventos = 1 | mutacion = 1000 | mar = 0
///   acto 1 meteorito 10 5 | acto 2 erupcion 20 8 | acto 3 glaciacion 30 | acto 4 deshielo
/// Lo que no se entiende se ignora y se avisa; nunca detiene el mundo.
pub fn leer_perillas(m: &mut Mundo, carpeta: &Path) {
    let Ok(texto) = std::fs::read_to_string(carpeta.join("perillas.txt")) else { return };
    let mut p = m.perillas.clone();
    let mut actos: Vec<(u64, String, i64, i64)> = Vec::new();
    let mut malas = Vec::new();
    for linea in texto.lines() {
        let l = linea.split('#').next().unwrap_or("").trim();
        if l.is_empty() { continue; }
        let t: Vec<&str> = l.split(|c: char| c.is_whitespace() || c == '=').filter(|s| !s.is_empty()).collect();
        let num = |k: usize| t.get(k).and_then(|s| s.parse::<i64>().ok());
        let ok = match (t[0], num(1)) {
            ("luz", Some(v)) => { p.luz = v; true }
            ("calor", Some(v)) => { p.calor = v; true }
            ("eventos", Some(v)) if v >= 0 => { p.eventos = v as u32; true }
            ("mutacion", Some(v)) => { p.mutacion = v; true }
            ("mar", Some(v)) => { p.mar = v; true }
            ("acto", Some(n)) if n > 0 && t.len() >= 3 => { actos.push((n as u64, t[2].to_string(), num(3).unwrap_or(0), num(4).unwrap_or(0))); true }
            _ => false,
        };
        if !ok { malas.push(linea.to_string()); }
    }
    m.poner_perillas(p);
    actos.sort();
    for (n, que, a, b) in actos { if !m.acto(n, &que, a, b) { malas.push(format!("acto {n} {que}")); } }
    let aviso = if malas.is_empty() { String::new() } else { format!("Líneas de perillas.txt que no se entendieron y se ignoraron:\n{}\n", malas.join("\n")) };
    let _ = escribir(carpeta, "perillas_avisos.txt", aviso.as_bytes());
}

pub fn vivir(q: &Quimica) {
    let carpeta = std::env::args().nth(3).unwrap_or_else(|| "mundo".to_string());
    let limite: Option<u64> = std::env::args().nth(4).and_then(|s| s.parse().ok());
    let carpeta = Path::new(&carpeta);
    // SOLO PARA EXPERIMENTOS: sin tejido conductor rápido (hay que fijarlo antes de armar los cuerpos)
    if std::env::var("F02_SIN_CONDUCCION").is_ok() { crate::nervios::SIN_CONDUCCION.store(true, std::sync::atomic::Ordering::Relaxed); }
    if std::env::var("F02_CONDUCCION_LENTA").is_ok() { crate::nervios::CONDUCCION_LENTA.store(true, std::sync::atomic::Ordering::Relaxed); }
    std::fs::create_dir_all(carpeta).expect("no se pudo crear la carpeta");
    let (principal, respaldo) = (carpeta.join("mundo.f02"), carpeta.join("mundo.ant"));
    // un solo proceso por mundo: dos escribiendo la misma carpeta lo arruinarían. El cerrojo guarda el
    // número del proceso; si ese proceso ya no existe (corte de luz, reinicio), el cerrojo viejo no estorba.
    let cerrojo = carpeta.join("cerrojo");
    if let Ok(t) = std::fs::read_to_string(&cerrojo) {
        if let Ok(pid) = t.trim().parse::<u32>() {
            // vivo de verdad = su línea de órdenes existe y es un `vivir` (un proceso muerto sin recoger la tiene vacía,
            // y un número reutilizado por otro programa no cuenta)
            let orden = std::fs::read(format!("/proc/{pid}/cmdline")).unwrap_or_default();
            if pid != std::process::id() && orden.windows(5).any(|w| w == b"vivir") {
                eprintln!("YA HAY OTRO PROCESO (número {pid}) HACIENDO VIVIR ESTE MUNDO. Este no arranca.");
                return;
            }
        }
    }
    let _ = std::fs::write(&cerrojo, std::process::id().to_string());
    let mut m = if principal.exists() || respaldo.exists() {
        let leer = |p: &Path| std::fs::read(p).ok().and_then(|d| Mundo::cargar(q, &d));
        match leer(&principal).or_else(|| { eprintln!("mundo.f02 no se pudo leer; se intenta el respaldo"); leer(&respaldo) }) {
            Some(mut m) => {
                eprintln!("mundo retomado en el día {}", m.dia);
                // SOLO PARA EXPERIMENTOS: cambiar leyes de un mundo ya creado (nunca en el mundo de verdad)
                if std::env::var("F02_FORZAR_LEYES").is_ok() {
                    let mut ley = m.leyes.clone();
                    for (nombre, v) in ley.campos() { if let Some(x) = std::env::var(format!("F02_LEY_{nombre}")).ok().and_then(|t| t.parse().ok()) { *v = x; } }
                    if let Some(m2) = Mundo::cargar_con_leyes(q, &std::fs::read(&principal).unwrap_or_default(), ley) { eprintln!("EXPERIMENTO: leyes cambiadas a {:?}", m2.leyes); m = m2; }
                }
                // SOLO PARA EXPERIMENTOS: apagar la conducta, los sentidos, el aprendizaje o la preferencia
                // (después de cambiar leyes, que rearma el mundo y perdería estas marcas)
                m.sin_conducta = std::env::var("F02_SIN_CONDUCTA").is_ok();
                m.ciego = std::env::var("F02_CIEGO").is_ok();
                m.sin_aprender = std::env::var("F02_SIN_APRENDER").is_ok();
                m.sin_preferencia = std::env::var("F02_SIN_PREFERENCIA").is_ok();
                m.crianza_forzada = std::env::var("F02_CRIANZA").ok().and_then(|v| v.parse().ok());
                m
            }
            None => {
                let _ = escribir(carpeta, "ALERTA.txt", "El mundo guardado no se puede leer. No se creó uno nuevo. Hace falta que Kriss decida.".as_bytes());
                eprintln!("EL MUNDO GUARDADO NO SE PUEDE LEER. No se crea uno nuevo.");
                std::process::exit(2);
            }
        }
    } else {
        // en el servidor, después del lanzamiento, el servicio solo retoma: si el mundo desapareció no inventa otro
        if std::env::var("F02_SOLO_RETOMAR").is_ok() {
            let _ = escribir(carpeta, "ALERTA.txt", "No se encontró el mundo guardado y este servicio solo puede retomar: no se creó uno nuevo. Hace falta que Kriss decida.".as_bytes());
            eprintln!("ALERTA: no hay mundo que retomar y no se crea uno nuevo");
            return;
        }
        let fund = crate::buscar_fundadores(q);
        // las leyes se fijan una sola vez, al crear el mundo, y quedan guardadas en él
        let mut leyes = Leyes::default();
        for (nombre, v) in leyes.campos() { if let Some(x) = std::env::var(format!("F02_LEY_{nombre}")).ok().and_then(|t| t.parse().ok()) { *v = x; } }
        // por defecto la semilla del mundo es la de la química; para pruebas se puede pedir otro mundo
        let semilla_mundo: u64 = std::env::var("F02_SEMILLA_MUNDO").ok().and_then(|v| v.parse().ok()).unwrap_or(q.semilla);
        let m = Mundo::nuevo(q, semilla_mundo, 48, 24, &fund, 400, leyes);
        guardar_mundo(&m, carpeta).expect("no se pudo guardar el mundo recién creado");
        let _ = escribir(carpeta, "nacimiento.txt", format!("F-02 nació con {} seres de {} especies iniciales. Semilla {}. Leyes: {:?}\n", m.seres.len(), fund.len(), q.semilla, m.leyes).as_bytes());
        eprintln!("mundo creado");
        m
    };
    // la materia del mundo no puede cambiar nunca: se vigila en cada guardado
    let materia = m.materia();
    leer_perillas(&mut m, carpeta);
    // solo para pruebas: detenerse al llegar a cierto año
    let parar_ano: Option<u64> = std::env::var("F02_PARAR_ANO").ok().and_then(|v| v.parse().ok());
    let inicio = std::time::Instant::now();
    let (dia0, mut ultimo_exp, mut ultimo_guard) = (m.dia, std::time::Instant::now(), std::time::Instant::now());
    // grabación para el visor tipo juego: solo mira el mundo, no lo cambia
    let mut grab = crate::escenas::Grabacion::default();
    let mut ultimo_esc = std::time::Instant::now();
    loop {
        if m.seres.is_empty() {
            let _ = escribir(carpeta, "ALERTA.txt", format!("La vida se extinguió en el día {}. El mundo queda detenido; no se reinicia solo.", m.dia).as_bytes());
            let _ = guardar_mundo(&m, carpeta);
            let _ = exportar(&m, carpeta, 0.0);
            eprintln!("extinción en el día {}", m.dia);
            return;
        }
        m.un_dia();
        grab.registrar(&m);
        // historia.csv: una línea cada 5 años, para ver la marcha del mundo de un vistazo
        if m.dia % (5 * DIAS_ANO) == 0 {
            let n = m.seres.len().max(1) as i64;
            let f = |s: &Ser| &m.fichas[s.f as usize].fen;
            let linea = format!("{},{},{},{},{},{},{},{},{},{}\n", m.dia / DIAS_ANO, m.seres.len(), m.seres.iter().filter(|s| s.frac >= 1000).count(), m.especies.iter().filter(|e| e.muere.is_none()).count(), m.seres.iter().map(|s| f(s).celulas as i64).sum::<i64>() * 10 / n, m.seres.iter().map(|s| f(s).capta_luz).sum::<i64>() / n, m.seres.iter().map(|s| f(s).digiere).sum::<i64>() / n, m.seres.iter().map(|s| f(s).costo).sum::<i64>() / n, m.seres.iter().map(|s| s.e).sum::<i64>() / n, m.seres.iter().filter(|s| s.recorrido > 0).count());
            if let Ok(mut h) = std::fs::OpenOptions::new().create(true).append(true).open(carpeta.join("historia.csv")) { let _ = h.write_all(linea.as_bytes()); }
        }
        let seg = inicio.elapsed().as_secs_f64().max(0.001);
        let ritmo = (m.dia - dia0) as f64 / DIAS_ANO as f64 / seg * 86400.0;
        let fin = limite.map_or(false, |l| inicio.elapsed().as_secs() >= l) || parar_ano.map_or(false, |a| m.dia >= a * DIAS_ANO);
        if fin || ultimo_exp.elapsed().as_secs() >= 30 { leer_perillas(&mut m, carpeta); }
        if fin || ultimo_exp.elapsed().as_secs() >= 30 { if let Err(e) = exportar(&m, carpeta, ritmo) { eprintln!("no se pudo exportar: {e}"); } ultimo_exp = std::time::Instant::now(); }
        if fin || ultimo_esc.elapsed().as_secs() >= 60 { if let Err(e) = grab.exportar(&m, carpeta) { eprintln!("no se pudo exportar escenas: {e}"); } ultimo_esc = std::time::Instant::now(); }
        if (fin || ultimo_guard.elapsed().as_secs() >= 300) && m.materia() != materia {
            let _ = escribir(carpeta, "ALERTA.txt", format!("La materia del mundo cambió antes del día {}. El mundo queda detenido sin guardar este tramo; hace falta revisar.", m.dia).as_bytes());
            eprintln!("LA MATERIA NO CUADRA en el día {}", m.dia);
            std::process::exit(3);
        }
        if fin || ultimo_guard.elapsed().as_secs() >= 300 { if let Err(e) = guardar_mundo(&m, carpeta) { eprintln!("no se pudo guardar: {e}"); } ultimo_guard = std::time::Instant::now(); }
        if fin { eprintln!("detenido en el día {} por límite de tiempo; tiempos: leer {:.1} desarrollar {:.1} analizar {:.1} | conducta {:.1} caza {:.1} lugares {:.1} resto del día {:.1} (el resto incluye leer y desarrollar)", m.dia, m.reloj[0].as_secs_f64(), m.reloj[1].as_secs_f64(), m.reloj[2].as_secs_f64(), m.reloj_dia[0].as_secs_f64(), m.reloj_dia[1].as_secs_f64(), m.reloj_dia[2].as_secs_f64(), m.reloj_dia[3].as_secs_f64()); return; }
    }
}
