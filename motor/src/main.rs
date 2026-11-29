//! Motor del universo F-01 — fase 1: planeta, clima, química y productores.
//!
//! Uso:
//!   f01 [--anios N] [--semilla S] [--guardar archivo] [--cargar archivo]

mod acta;
mod animales;
mod bitacora;
mod escenas;
mod eventos;
mod historia;
mod mapa;
mod mundo;

use acta::Acta;
use bitacora::Bitacora;
use historia::Historia;
use mundo::Mundo;
use serde::{Deserialize, Serialize};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::time::Instant;

fn huella(m: &Mundo) -> u64 {
    let bytes = bincode::serialize(m).expect("serializar");
    let mut h = DefaultHasher::new();
    bytes.hash(&mut h);
    h.finish()
}

fn informe(m: &Mundo) -> String {
    let n = m.temp.len();
    let (mut tg, mut w) = (0.0, 0.0);
    let (mut t_ecuador, mut ne, mut t_polo, mut np) = (0.0, 0, 0.0, 0);
    for i in 0..n {
        let lat = m.mapa.latitud_fila[m.mapa.fila(i)];
        let t = m.temp_local(i);
        tg += t;
        w += 1.0;
        if lat.abs() < 0.17 {
            t_ecuador += t;
            ne += 1;
        }
        if lat.abs() > 1.22 {
            t_polo += t;
            np += 1;
        }
    }
    let (mut hielo, mut area) = (0.0, 0.0);
    for i in 0..n {
        let c = 1.0;
        area += c;
        if m.hielo[i] {
            hielo += c;
        }
    }
    let lagos = (0..n).filter(|&i| !m.mapa.es_oceano[i] && m.agua[i] > 3_000).count();
    let bio: i64 = m.linajes.iter().flatten().map(|l| l.bio).sum();
    let mut vivos: Vec<u64> = m.linajes.iter().flatten().map(|l| l.id).collect();
    vivos.sort_unstable();
    vivos.dedup();
    let tierra_viva = (0..n)
        .filter(|&i| !m.mapa.es_oceano[i] && m.agua[i] <= 3_000 && m.linajes[i].iter().map(|l| l.bio).sum::<i64>() > 20)
        .count();
    let agua_dulce = (0..n)
        .filter(|&i| !m.mapa.es_oceano[i] && m.agua[i] > 3_000 && !m.linajes[i].is_empty())
        .count();
    let todos: Vec<&mundo::Linaje> = m.linajes.iter().flatten().collect();
    let prom = |f: &dyn Fn(&mundo::Linaje) -> f32| {
        let s: f64 = todos.iter().map(|l| f(l) as f64 * l.bio as f64).sum();
        s / bio.max(1) as f64
    };
    format!(
        "Año {:>4} | T media {:5.1} °C (ecuador {:5.1}, polos {:5.1}) | hielo {:4.1}% | lagos {:4}\n\
         \x20         CO2 {:6.0} ppm | O2 {:5.2}% | ozono {:.2} | biomasa {:>12} | linajes vivos {:>6} (creados {}, en genealogía {})\n\
         \x20         celdas de tierra con vida {:>5} | lagos con vida {:>4} | promedio: desecación {:.2}, UV {:.2}, T óptima {:.1}, mutación {:.3}",
        m.anio(),
        tg / w,
        t_ecuador / ne.max(1) as f64,
        t_polo / np.max(1) as f64,
        100.0 * hielo / area,
        lagos,
        m.co2_ppm(),
        100.0 * m.o2_frac(),
        m.ozono,
        bio,
        vivos.len(),
        m.proximo_id,
        m.padres.len(),
        tierra_viva,
        agua_dulce,
        prom(&|l| l.g.desecacion),
        prom(&|l| l.g.uv),
        prom(&|l| l.g.t_opt),
        prom(&|l| l.g.mutacion),
    ) + &informe_animales(m)
}

fn informe_animales(m: &Mundo) -> String {
    if m.dia_uno.is_none() {
        return String::new();
    }
    let a = &m.animales;
    let n = a.len().max(1) as f64;
    let p = |f: &dyn Fn(&animales::Animal) -> f64| a.iter().map(f).sum::<f64>() / n;
    let c = &m.contadores;
    let muertes: Vec<String> = animales::CAUSAS.iter().zip(c.muertes.iter()).filter(|(_, v)| **v > 0).map(|(k, v)| format!("{k} {v}")).collect();
    format!(
        "\n          ANIMALES {:>6} | generación máx {:>4} | largo {:.2} | neuronas {:.1} | conexiones {:.1} | sexual {:.2} | carne {:.2} | aprendizaje {:.3}\n\
         \x20         nacimientos: fisión {} / sexuales {} | cazas {} | apareamientos estériles {} | muertes: {}",
        a.len(), m.max_generacion,
        p(&|x| x.largo() as f64), p(&|x| x.g.total_neuronas() as f64), p(&|x| x.g.conexiones.len() as f64),
        p(&|x| x.g.sexual as f64), p(&|x| x.g.dig_carne as f64), p(&|x| x.g.aprendizaje as f64),
        c.nacimientos_fision, c.nacimientos_sexuales, c.presas_cazadas, c.apareamientos_esteriles, muertes.join(", ")
    )
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let valor = |nombre: &str| args.iter().position(|a| a == nombre).and_then(|p| args.get(p + 1)).cloned();
    let anios: u64 = valor("--anios").and_then(|v| v.parse().ok()).unwrap_or(10);
    let semilla: u64 = valor("--semilla").and_then(|v| v.parse().ok()).unwrap_or(Acta::default().semilla);

    if let Some(n) = valor("--explorar").and_then(|v| v.parse::<u64>().ok()) {
        for s in 1..=n {
            let acta = Acta { semilla: s, ..Acta::default() };
            let mapa = mapa::Mapa::generar(&acta);
            let total = mapa.altitud.len();
            let mut visto = vec![false; total];
            let mut masas: Vec<(usize, usize)> = Vec::new(); // (tamaño, celdas templadas)
            for i in 0..total {
                if mapa.es_oceano[i] || visto[i] {
                    continue;
                }
                let mut pila = vec![i];
                visto[i] = true;
                let (mut tam, mut templ) = (0, 0);
                while let Some(c) = pila.pop() {
                    tam += 1;
                    if mapa.latitud_fila[mapa.fila(c)].to_degrees().abs() < 50.0 {
                        templ += 1;
                    }
                    for &v in &mapa.vecinos[c] {
                        if v != mapa::SIN_VECINO && !mapa.es_oceano[v as usize] && !visto[v as usize] {
                            visto[v as usize] = true;
                            pila.push(v as usize);
                        }
                    }
                }
                masas.push((tam, templ));
            }
            masas.sort_unstable_by(|a, b| b.cmp(a));
            let tierra: usize = masas.iter().map(|m| m.0).sum();
            let continentes = masas.iter().filter(|m| m.0 >= 800).count();
            let islas = masas.iter().filter(|m| m.0 >= 10 && m.0 < 800).count();
            let mayor = masas[0].0 as f64 / tierra as f64;
            let templada: usize = masas.iter().map(|m| m.1).sum();
            let costa = mapa.es_costa.iter().filter(|&&c| c).count();
            println!("semilla {s:>3}: continentes {continentes}, islas {islas:>3}, mayor {:>4.0}% de la tierra, tierra templada {:>4.0}%, costa {costa}",
                mayor * 100.0, templada as f64 / tierra as f64 * 100.0);
        }
        return;
    }
    let cada: u64 = valor("--cada").and_then(|v| v.parse().ok()).unwrap_or(20);
    if let Some(dir) = valor("--servir") {
        let cp_seg: u64 = valor("--cp-seg").and_then(|v| v.parse().ok()).unwrap_or(600);
        servir(&dir, semilla, cada, cp_seg);
        return;
    }

    let mut s = if let Some(arch) = valor("--cargar") {
        let s = Sesion::cargar(&arch).expect("checkpoint inválido");
        println!("Checkpoint cargado: {arch} (día {})", s.mundo.dia);
        s
    } else {
        Sesion::nueva(semilla, 600)
    };
    let fin = s.mundo.dia + anios * s.mundo.acta.dias_por_anio;
    let t0 = Instant::now();
    while s.mundo.dia < fin {
        if s.mundo.dia + 1 == fin && valor("--escenas").is_some() {
            s.mundo.preparar_grabacion();
        }
        s.paso(cada);
        if s.mundo.dia % s.mundo.acta.dias_por_anio == 0 {
            println!("{}", informe(&s.mundo));
            let err = s.mundo.auditar();
            if err.is_empty() {
                println!("          auditor: P, N, C, O y agua conservados exactamente");
            } else {
                println!("          AUDITOR — posible vacío: {}", err.join("; "));
            }
        }
    }
    let seg = t0.elapsed().as_secs_f64();
    println!("{} años en {:.1} s ({:.2} s por año del mundo) | huella del estado: {:016x}", anios, seg, seg / anios.max(1) as f64, huella(&s.mundo));
    if let Some(d) = valor("--bitacora") {
        exportar_bitacora(&s, &d).expect("bitácora");
        println!("Bitácora exportada en {d}/bitacora.txt y bitacora.json");
    }
    if let Some(r) = valor("--escenas") {
        let b = s.mundo.exportar_escenas(&s.bitacora, &r).expect("escenas");
        println!("Escenas en {r} ({:.2} MB)", b as f64 / 1e6);
    }
    if let Some(r) = valor("--exportar") {
        let b = s.historia.exportar(&s.mundo, &s.bitacora, &r).expect("exportar");
        println!("Visor: {} cuadros y {} sucesos en {r} ({:.1} MB)", s.historia.cuadros.len(), s.bitacora.eventos.len(), b as f64 / 1e6);
    }
    if let Some(arch) = valor("--guardar") {
        s.guardar(&arch).expect("guardar");
        println!("Checkpoint guardado en {arch}");
    }
}

/// Todo lo que se guarda en un checkpoint: el mundo, su bitácora y su historia visual.
#[derive(Serialize, Deserialize)]
struct Sesion {
    mundo: Mundo,
    bitacora: Bitacora,
    historia: Historia,
    #[serde(skip)]
    ruta_actos: Option<String>,
}

impl Sesion {
    fn nueva(semilla: u64, max_cuadros: usize) -> Sesion {
        let mut acta = Acta { semilla, ..Acta::default() };
        if let Some(p) = std::env::var("F01_PREHISTORIA").ok().and_then(|v| v.parse().ok()) {
            acta.anios_prehistoria = p;
        }
        if let Some(p) = std::env::var("F01_EVENTOS").ok().and_then(|v| v.parse().ok()) {
            acta.frecuencia_eventos = p;
        }
        if let Some(p) = std::env::var("F01_PLATELMINTOS").ok().and_then(|v| v.parse().ok()) {
            acta.platelmintos = p;
        }
        let t0 = Instant::now();
        let mundo = Mundo::crear(acta);
        println!("Planeta {} creado con semilla {} en {:.1} s", mundo.acta.nombre, mundo.acta.semilla, t0.elapsed().as_secs_f64());
        println!("{}", mundo.mapa.resumen());
        let historia = Historia::nueva(&mundo, max_cuadros);
        Sesion { mundo, bitacora: Bitacora::default(), historia, ruta_actos: None }
    }
    /// Lee los actos divinos pendientes (archivo que solo Kriss cambia) y los aplica una sola vez.
    fn actos_divinos(&mut self, ruta: &str) {
        let Ok(txt) = std::fs::read_to_string(ruta) else { return };
        let Ok(lista) = serde_json::from_str::<Vec<serde_json::Value>>(&txt) else { return };
        for a in lista {
            let Some(id) = a["id"].as_u64() else { continue };
            if self.mundo.actos_aplicados.contains(&id) {
                continue;
            }
            self.mundo.actos_aplicados.insert(id);
            let acto = a["acto"].as_str().unwrap_or("");
            let f = |k: &str| a[k].as_f64().unwrap_or(0.0);
            match self.mundo.acto_divino(acto, f("valor"), f("lat"), f("lon")) {
                Some(h) => println!("  ✦ ACTO DIVINO #{id} (día {}): {h}", self.mundo.dia),
                None => println!("  acto divino #{id} no reconocido: {acto}"),
            }
        }
    }
    fn paso(&mut self, cada: u64) {
        self.mundo.paso_dia();
        if let Some(r) = self.ruta_actos.clone() {
            self.actos_divinos(&r);
        }
        self.bitacora.revisar(&self.mundo);
        if self.mundo.dia % cada == 0 {
            self.historia.capturar(&self.mundo, self.bitacora.tierra_establecida);
        }
    }
    fn guardar(&self, ruta: &str) -> std::io::Result<()> {
        let tmp = format!("{ruta}.tmp");
        let f = std::io::BufWriter::new(std::fs::File::create(&tmp)?);
        let mut gz = flate2::write::GzEncoder::new(f, flate2::Compression::fast());
        bincode::serialize_into(&mut gz, self).map_err(std::io::Error::other)?;
        gz.finish()?.into_inner().map_err(|e| e.into_error())?.sync_all()?;
        // se conserva siempre la copia anterior, por si la nueva quedara dañada
        if std::path::Path::new(ruta).exists() {
            std::fs::rename(ruta, format!("{ruta}.anterior"))?;
        }
        std::fs::rename(&tmp, ruta)
    }
    fn cargar(ruta: &str) -> Option<Sesion> {
        let f = std::io::BufReader::new(std::fs::File::open(ruta).ok()?);
        bincode::deserialize_from(flate2::read::GzDecoder::new(f)).ok()
    }
}

/// Bitácora completa para analizar: un archivo de texto legible y otro de datos (JSON).
fn exportar_bitacora(s: &Sesion, dir: &str) -> std::io::Result<()> {
    let m = &s.mundo;
    let dpa = m.acta.dias_por_anio;
    let c = &m.contadores;
    let n = m.animales.len().max(1) as f64;
    let prom = |f: &dyn Fn(&animales::Animal) -> f64| m.animales.iter().map(f).sum::<f64>() / n;
    let mut estado: Vec<(String, f64)> = vec![
        ("animales".into(), m.animales.len() as f64),
        ("generacion_maxima".into(), m.max_generacion as f64),
        ("largo_promedio".into(), prom(&|a| a.g.tamano as f64)),
        ("neuronas_promedio".into(), prom(&|a| a.g.total_neuronas() as f64)),
        ("conexiones_promedio".into(), prom(&|a| a.g.conexiones.len() as f64)),
        ("reproduccion_sexual".into(), prom(&|a| a.g.sexual as f64)),
        ("digestion_carne".into(), prom(&|a| a.g.dig_carne as f64)),
        ("aprendizaje".into(), prom(&|a| a.g.aprendizaje as f64)),
        ("coraza".into(), prom(&|a| a.g.coraza as f64)),
        ("arma".into(), prom(&|a| a.g.arma as f64)),
        ("vida_en_tierra".into(), prom(&|a| a.g.terrestre as f64)),
        ("apendices_por_animal".into(), prom(&|a| a.g.partes.len() as f64)),
        ("hembras".into(), m.animales.iter().filter(|a| a.sexo == 1).count() as f64),
        ("machos".into(), m.animales.iter().filter(|a| a.sexo == 2).count() as f64),
        ("huevos_ahora".into(), m.animales.iter().filter(|a| a.huevo > 0).count() as f64),
        ("huevos_puestos".into(), c.huevos_puestos as f64),
        ("huevos_eclosionados".into(), c.huevos_eclosionados as f64),
        ("crias_alimentadas".into(), c.crias_alimentadas as f64),
        ("gen_oviparo".into(), prom(&|a| a.g.oviparo as f64)),
        ("gen_cuidado".into(), prom(&|a| a.g.cuidado as f64)),
        ("gen_sexos_separados".into(), prom(&|a| a.g.dioico as f64)),
        ("incendios".into(), m.incendios as f64),
        ("nivel_del_mar_m".into(), m.nivel_mar as f64),
        ("territorios_emergidos".into(), m.celdas_emergidas as f64),
        ("territorios_inundados".into(), m.celdas_inundadas as f64),
        ("hielo_pct".into(), m.hielo.iter().filter(|&&h| h).count() as f64 * 100.0 / m.hielo.len() as f64),
        ("biomasa_en_tierra".into(), (0..m.temp.len()).filter(|&i| !m.mapa.es_oceano[i]).map(|i| m.linajes[i].iter().map(|l| l.bio).sum::<i64>()).sum::<i64>() as f64),
        ("biomasa_lenosa".into(), m.linajes.iter().flatten().filter(|l| l.g.lenoso > 0.3 && l.g.saprofito < 0.5).map(|l| l.bio).sum::<i64>() as f64),
        ("biomasa_de_hongos".into(), m.linajes.iter().flatten().filter(|l| l.g.saprofito >= 0.5).map(|l| l.bio).sum::<i64>() as f64),
        ("animales_que_senalan".into(), m.animales.iter().filter(|a| a.senal > 0.2).count() as f64),
        ("animales_con_aprendizaje".into(), m.animales.iter().filter(|a| a.g.aprendizaje > 0.0).count() as f64),
        ("animales_con_memoria_inmune".into(), m.animales.iter().filter(|a| !a.memoria_inmune.is_empty()).count() as f64),
        ("nacimientos_fision".into(), c.nacimientos_fision as f64),
        ("nacimientos_sexuales".into(), c.nacimientos_sexuales as f64),
        ("cazas".into(), c.presas_cazadas as f64),
        ("apareamientos_esteriles".into(), c.apareamientos_esteriles as f64),
        ("objetos_tomados".into(), c.objetos_tomados as f64),
        ("golpes_con_objeto".into(), c.golpes_con_objeto as f64),
        ("envenenados".into(), c.envenenados as f64),
        ("contagios".into(), c.contagios as f64),
        ("enfermos_ahora".into(), m.animales.iter().filter(|a| a.infeccion > 0).count() as f64),
        ("cepas_activas".into(), m.cepas.len() as f64),
        ("cepas_extintas".into(), m.cepas_extintas as f64),
        ("alertas_del_auditor".into(), m.alertas_auditor as f64),
        ("variantes_inmunes_distintas".into(), { let mut v: Vec<[u8; 4]> = m.animales.iter().map(|a| a.g.inmune).collect(); v.sort_unstable(); v.dedup(); v.len() as f64 }),
        ("ozono_pct".into(), m.ozono * 100.0),
        ("co2_ppm".into(), m.co2_ppm()),
        ("o2_pct".into(), m.o2_frac() * 100.0),
    ];
    for (k, nombre) in animales::RASGOS.iter().enumerate() {
        estado.push((format!("rasgo_{}", nombre.replace(' ', "_")), prom(&|a| a.g.rasgo[k] as f64)));
    }
    for (k, nombre) in animales::CAUSAS.iter().enumerate() {
        estado.push((format!("muertes_{}", nombre.replace(' ', "_")), c.muertes[k] as f64));
    }
    let mut txt = format!(
        "BITÁCORA DEL PLANETA {} · semilla {} · año {} día {}\nEscrita por detectores automáticos. Nadie provocó estos sucesos.\n\nESTADO ACTUAL\n",
        m.acta.nombre, m.acta.semilla, m.anio(), m.dia % dpa
    );
    for (k, v) in &estado {
        txt += &format!("  {k}: {}\n", (v * 1000.0).round() / 1000.0);
    }
    txt += "\nSUCESOS (del más antiguo al más reciente)\n";
    for e in &s.bitacora.eventos {
        let lugar = e.lugar.map(|l| format!(" [lat {:.0}, lon {:.0}]", l[0], l[1])).unwrap_or_default();
        txt += &format!("Año {} día {} | {} | {}{} | {}\n", e.dia / dpa, e.dia % dpa, e.tipo, e.titulo, lugar, e.texto);
    }
    let estado_json: Vec<String> = estado.iter().map(|(k, v)| format!("{}:{}", serde_json::to_string(k).unwrap(), if v.is_finite() { *v } else { 0.0 })).collect();
    let json = format!(
        "{{\"planeta\":{},\"semilla\":{},\"dia\":{},\"dias_por_anio\":{},\"estado\":{{{}}},\"sucesos\":{}}}",
        serde_json::to_string(&m.acta.nombre).unwrap(), m.acta.semilla, m.dia, dpa, estado_json.join(","),
        serde_json::to_string(&s.bitacora.eventos).unwrap()
    );
    for (nombre, datos) in [("bitacora.txt", txt), ("bitacora.json", json)] {
        let tmp = format!("{dir}/{nombre}.tmp");
        std::fs::write(&tmp, datos.as_bytes())?;
        std::fs::rename(&tmp, format!("{dir}/{nombre}"))?;
    }
    Ok(())
}

/// Modo 24/7: corre para siempre, exporta el visor y guarda checkpoints.
fn servir(dir: &str, semilla: u64, cada: u64, cp_seg: u64) {
    let web = format!("{dir}/web");
    let cps = format!("{dir}/checkpoints");
    std::fs::create_dir_all(&web).expect("carpeta web");
    std::fs::create_dir_all(&cps).expect("carpeta checkpoints");
    // el motor publica el visor que viene junto a su código (repo/visor/*.html)
    if let Ok(exe) = std::env::current_exe() {
        if let Some(visor) = exe.ancestors().nth(4).map(|p| p.join("visor")) {
            if let Ok(dir) = std::fs::read_dir(&visor) {
                for f in dir.flatten() {
                    if f.path().extension().is_some_and(|e| e == "html") {
                        let _ = std::fs::copy(f.path(), format!("{web}/{}", f.file_name().to_string_lossy()));
                    }
                }
            }
        }
    }
    let actual = format!("{cps}/actual.bin.gz");
    let anterior = format!("{actual}.anterior");
    let dia1 = std::path::Path::new(&format!("{dir}/DIA1")).exists() || std::path::Path::new(&format!("{dir}/../DIA1")).exists();
    let mut s = match Sesion::cargar(&actual).or_else(|| {
        let s = Sesion::cargar(&anterior);
        if s.is_some() {
            println!("El guardado más reciente no se pudo leer: se usa la copia anterior");
        }
        s
    }) {
        Some(s) => {
            println!("Retomando {} desde el día {} (año {})", s.mundo.acta.nombre, s.mundo.dia, s.mundo.anio());
            s
        }
        None if dia1 && std::path::Path::new(&format!("{cps}/NACIDO")).exists() => {
            // Después del Día 1 el motor JAMÁS crea un mundo nuevo por su cuenta (L3, L8).
            eprintln!("ALERTA: el Día 1 ya comenzó y no se pudo leer ningún guardado del mundo. El motor se detiene sin tocar nada. Solo Kriss decide qué hacer.");
            let _ = std::fs::write(format!("{web}/ALERTA.txt"), "No se pudo leer el guardado del mundo. El motor está detenido. No se ha creado ni borrado nada.");
            std::thread::sleep(std::time::Duration::from_secs(3600));
            std::process::exit(1);
        }
        None => {
            if dia1 {
                println!("DÍA 1: nace el mundo definitivo. Desde ahora nadie lo toca.");
            } else {
                println!("No hay checkpoint compatible (ensayo, antes del Día 1): nace un mundo nuevo");
            }
            let s = Sesion::nueva(semilla, 600);
            if dia1 {
                s.guardar(&actual).expect("no se pudo guardar el mundo recién nacido");
                std::fs::write(format!("{cps}/NACIDO"), "El mundo definitivo ya nació. Si este archivo existe, el motor nunca crea otro mundo.").expect("marca de nacimiento");
            }
            s
        }
    };
    s.ruta_actos = Some(format!("{dir}/actos_divinos.json"));
    if s.historia.cuadros.is_empty() {
        // el visor necesita al menos un cuadro desde el primer segundo
        s.historia.capturar(&s.mundo, 0);
    }
    let _ = std::fs::remove_file(format!("{web}/ALERTA.txt"));
    let visor = format!("{web}/f01.json");
    // primera exportación inmediata (sin restar al reloj: recién encendida la máquina, el reloj parte en cero)
    let mut ultimo_export: Option<Instant> = None;
    let mut ultimo_cp = Instant::now();
    let mut dia_respaldo = s.mundo.dia / s.mundo.acta.dias_por_anio / 1000;
    loop {
        let toca_exportar = ultimo_export.map_or(true, |t| t.elapsed().as_secs() >= cp_seg.min(120));
        if toca_exportar {
            s.mundo.preparar_grabacion();
        }
        // si el código fallara en un punto, el mundo no se pierde: el motor se detiene, avisa y deja el guardado intacto
        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| s.paso(cada))).is_err() {
            let msg = format!("El motor encontró un error interno en el día {} y se detuvo. El último guardado del mundo está intacto. No se ha borrado nada.", s.mundo.dia);
            eprintln!("ALERTA: {msg}");
            let _ = std::fs::write(format!("{web}/ALERTA.txt"), &msg);
            loop {
                std::thread::sleep(std::time::Duration::from_secs(3600));
            }
        }
        if toca_exportar {
            if let Err(e) = s.mundo.exportar_escenas(&s.bitacora, &format!("{web}/escenas.json")) {
                println!("error al exportar escenas: {e}");
            }
        }
        let m = &s.mundo;
        if m.dia % m.acta.dias_por_anio == 0 && m.anio() % 10 == 0 {
            let err = m.auditar();
            println!("{}", informe(m));
            if !err.is_empty() {
                println!("AUDITOR — posible vacío: {}", err.join("; "));
            }
        }
        if toca_exportar {
            match s.historia.exportar(&s.mundo, &s.bitacora, &visor) {
                Ok(b) => println!("visor actualizado: año {}, {:.1} MB", s.mundo.anio(), b as f64 / 1e6),
                Err(e) => println!("error al exportar visor: {e}"),
            }
            if let Err(e) = exportar_bitacora(&s, &web) {
                println!("error al exportar bitácora: {e}");
            }
            ultimo_export = Some(Instant::now());
            // archivo chico para que el visor sepa si hay novedades sin descargar todo
            let _ = std::fs::write(format!("{web}/estado.json.tmp"), format!("{{\"dia_actual\":{},\"anio\":{}}}", s.mundo.dia, s.mundo.anio()))
                .and_then(|_| std::fs::rename(format!("{web}/estado.json.tmp"), format!("{web}/estado.json")));
        }
        if ultimo_cp.elapsed().as_secs() >= cp_seg {
            if let Err(e) = s.guardar(&actual) {
                println!("error al guardar checkpoint: {e}");
            }
            // un respaldo permanente cada 1000 años del mundo (uno por era)
            let era = s.mundo.anio() / 1000;
            if era != dia_respaldo {
                let _ = std::fs::copy(&actual, format!("{cps}/era_{:06}.bin.gz", s.mundo.anio()));
                dia_respaldo = era;
            }
            ultimo_cp = Instant::now();
        }
    }
}
