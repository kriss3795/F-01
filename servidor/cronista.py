#!/usr/bin/env python3
"""Cronista de F-01: un observador que NO toca el mundo.

Lee los archivos que el motor publica (estado.json, bitacora.json, escenas.json) y escribe
una crónica detallada y permanente: cada muestra guarda el estado completo del planeta,
un censo de los animales, qué cambió desde la muestra anterior y todos los sucesos.
Solo lee; nunca escribe nada que el motor lea (L16: mirar no altera el mundo).
"""
import base64, gzip, json, math, os, struct, sys, time

WEB = sys.argv[1] if len(sys.argv) > 1 else "/opt/f01/datos/web"
DIR = sys.argv[2] if len(sys.argv) > 2 else "/opt/f01/datos/cronica"
UNA_VEZ = len(sys.argv) > 3
MIN_SEG = 90            # no más de una muestra cada 90 segundos
MAX_TXT = 6_000_000     # al pasar este tamaño el archivo se comprime y se abre uno nuevo
RASGOS = ["vista", "camuflaje", "veneno", "antiveneno", "espinas", "filtro", "algas simbiontes", "luz propia", "grasa", "letargo", "aguijón", "branquias"]
APEND = ["aletas", "patas", "brazos", "pinzas", "tentáculos"]
# Zonas según el hielo de ESTE planeta (no según nombres de la Tierra): el hielo aquí llega mucho más cerca del ecuador.
BANDAS = ["sobre el hielo norte", "borde del hielo norte", "aguas intermedias norte", "aguas cálidas del ecuador", "aguas intermedias sur", "borde del hielo sur", "sobre el hielo sur"]
ACCION = [(1, "comieron"), (2, "atacaron"), (8, "fueron atacados"), (4, "se aparearon"), (16, "tuvieron crías"), (64, "golpearon con una piedra"), (128, "cargaron una piedra")]
ACUM = ["nacimientos_fision", "nacimientos_sexuales", "cazas", "huevos_puestos", "huevos_eclosionados", "crias_alimentadas", "incendios", "territorios_emergidos", "territorios_inundados", "apareamientos_esteriles", "objetos_tomados", "golpes_con_objeto", "envenenados", "contagios", "cepas_extintas", "alertas_del_auditor"]


def leer(nombre):
    with open(os.path.join(WEB, nombre), "rb") as f:
        return json.loads(f.read().decode("utf-8"))


def escribir_atomico(ruta, texto):
    with open(ruta + ".tmp", "w", encoding="utf-8") as f:
        f.write(texto)
    os.replace(ruta + ".tmp", ruta)


def banda(lat, hn, hs):
    """hn y hs: latitud (en grados, positiva) donde empieza el hielo en cada hemisferio."""
    if lat >= hn:
        return 0
    if lat >= hn - 20:
        return 1
    if lat > 15:
        return 2
    if lat >= -15:
        return 3
    if lat > -(hs - 20):
        return 4
    if lat > -hs:
        return 5
    return 6


def bordes_del_hielo(T, mw, mh):
    """Latitud más cercana al ecuador donde más de la mitad de una fila está helada, por hemisferio."""
    hn, hs = 90.0, 90.0
    for fila in range(mh):
        base = 2 * mw * mh + fila * mw
        helada = sum(1 for col in range(0, mw, 2) if T[base + col] & 4) * 2
        if helada > mw / 2:
            lat = math.degrees(math.asin(max(-1.0, min(1.0, 1 - 2 * (fila + 0.5) / mh))))
            if lat > 0:
                hn = min(hn, lat)
            else:
                hs = min(hs, -lat)
    return hn, hs


def resumen(v):
    if not v:
        return None
    return [round(sum(v) / len(v), 3), round(min(v), 3), round(max(v), 3)]


def censo(e):
    """Censo de los animales de la grabación más reciente del motor."""
    nf, tab = e.get("n_frames", 0), e.get("tabla", [])
    if not nf or not tab:
        return None
    F = gzip.decompress(base64.b64decode(e["frames"]))
    T = gzip.decompress(base64.b64decode(e["terreno"]))
    mw, mh, ch, cw = e["ancho"], e["alto"], e["celda"][1], e["celda"][0]
    primero, ultimo, flags, pos = set(), set(), {}, {}
    o = 0
    for k in range(nf):
        n = struct.unpack_from("<H", F, o)[0]
        for j in range(n):
            i, x, y, _d, fl = struct.unpack_from("<HHHBB", F, o + 2 + j * 8)
            flags[i] = flags.get(i, 0) | fl
            pos[i] = (x / 16.0, y / 16.0)
            if k == 0:
                primero.add(i)
            if k == nf - 1:
                ultimo.add(i)
        o += 2 + n * 8
    vivos = [i for i in ultimo if i < len(tab)]
    if not vivos:
        return None
    uno_de = e.get("uno_de", 1)
    c = {"dia_grabado": e["dia"], "contados": len(vivos), "uno_de": uno_de, "animales": e.get("animales", len(vivos))}
    hn, hs = bordes_del_hielo(T, mw, mh)
    c["hielo_hasta"] = {"norte": round(hn, 1), "sur": round(hs, 1)}
    bandas, habitat = [0] * 7, {"mar": 0, "tierra": 0, "agua dulce": 0, "hielo": 0}
    genes = {k: [] for k in ["largo", "tamano", "neuronas", "conexiones", "sexual", "carne", "coraza", "arma", "terrestre", "musculo", "olfato", "aprendizaje", "generacion", "edad", "energia"]}
    dieta = {"cazadores": 0, "omnívoros": 0, "herbívoros": 0}
    apend, con_apend, rasgos, enfermos = [0] * 5, 0, [0] * 12, 0
    apend_tam, apend_n, apend_pos, rasgos10, rasgos_max = [0.0] * 5, [0] * 5, [0.0] * 5, [0] * 12, [0] * 12
    combos = {}
    linajes = {}
    for i in vivos:
        fi = tab[i]
        x, y = pos[i]
        fila = min(mh - 1, max(0, int(y / ch)))
        col = min(mw - 1, max(0, int(x / cw)))
        lat = math.degrees(math.asin(max(-1.0, min(1.0, 1 - 2 * (fila + 0.5) / mh))))
        bandas[banda(lat, hn, hs)] += 1
        t = T[2 * mw * mh + fila * mw + col]
        habitat["hielo" if t & 4 else "mar" if t & 3 == 0 else "agua dulce" if t & 3 == 2 else "tierra"] += 1
        for k, (col_i, div) in {"neuronas": (6, 1), "conexiones": (7, 1), "sexual": (8, 100), "carne": (9, 100), "tamano": (10, 100), "largo": (11, 100), "energia": (12, 100), "coraza": (13, 100), "arma": (14, 100), "terrestre": (15, 100), "musculo": (16, 100), "olfato": (17, 100), "aprendizaje": (18, 1000), "generacion": (4, 1)}.items():
            genes[k].append(fi[col_i] / div)
        genes["edad"].append(max(0, e["dia"] - fi[5]))
        dieta["cazadores" if fi[9] > 40 else "omnívoros" if fi[9] > 20 else "herbívoros"] += 1
        tipos = {p[0] for p in fi[19]}
        con_apend += 1 if tipos else 0
        for k in tipos:
            if k < 5:
                apend[k] += 1
        for p in fi[19]:
            if p[0] < 5:
                apend_tam[p[0]] += p[1] / 100
                apend_pos[p[0]] += p[2] / 100
                apend_n[p[0]] += 1
        if tipos:
            clave_c = " + ".join(APEND[k] for k in sorted(tipos) if k < 5)
            combos[clave_c] = combos.get(clave_c, 0) + 1
        for k, v in enumerate(fi[20][:12]):
            if v >= 30:
                rasgos[k] += 1
            if v >= 10:
                rasgos10[k] += 1
            rasgos_max[k] = max(rasgos_max[k], v)
        enfermos += 1 if fi[21] else 0
        clave = (fi[1] >> 5, fi[2] >> 5, fi[3] >> 5)
        g = linajes.setdefault(clave, [0, 0.0, [0, 0, 0]])
        g[0] += 1
        g[1] += lat
        for q in range(3):
            g[2][q] += fi[1 + q]
    n = len(vivos)
    c["bandas"] = dict(zip(BANDAS, bandas))
    c["habitat"] = habitat
    c["genes"] = {k: resumen(v) for k, v in genes.items()}
    c["dieta"] = dieta
    c["con_apendices"] = con_apend
    c["apendices"] = dict(zip(APEND, apend))
    c["rasgos"] = dict(zip(RASGOS, rasgos))
    c["rasgos_incipientes"] = dict(zip(RASGOS, rasgos10))
    c["rasgos_maximo"] = dict(zip(RASGOS, [v / 100 for v in rasgos_max]))
    c["apendices_detalle"] = {APEND[k]: {"cantidad_total": apend_n[k], "tamano_medio": round(apend_tam[k] / apend_n[k], 3), "posicion_media": round(apend_pos[k] / apend_n[k], 2)} for k in range(5) if apend_n[k]}
    c["combinaciones_de_apendices"] = dict(sorted(combos.items(), key=lambda kv: -kv[1])[:8])
    c["enfermos"] = enfermos
    grandes = sorted(linajes.items(), key=lambda kv: -kv[1][0])
    c["grupos_de_color"] = sum(1 for _, g in grandes if g[0] >= max(1, n // 100))
    c["grupos_principales"] = [{"color": [g[2][q] // g[0] for q in range(3)], "parte_pct": round(100 * g[0] / n, 1), "latitud_media": round(g[1] / g[0], 1)} for _, g in grandes[:3]]
    c["dia_grabado_actividad"] = {nombre: sum(1 for i in flags if flags[i] & bit) for bit, nombre in ACCION}
    c["dia_grabado_nacidos"] = len(ultimo - primero)
    c["dia_grabado_muertos"] = len(primero - ultimo)
    mayor = max(vivos, key=lambda i: tab[i][11])
    listo = max(vivos, key=lambda i: tab[i][6])
    viejo = min(vivos, key=lambda i: tab[i][5])
    c["records"] = {"mas_largo": {"id": tab[mayor][0], "largo": tab[mayor][11] / 100}, "mas_neuronas": {"id": tab[listo][0], "neuronas": tab[listo][6]}, "mas_viejo": {"id": tab[viejo][0], "edad_dias": max(0, e["dia"] - tab[viejo][5])}}
    return c


def pct(a, b):
    return 0.0 if not b else round(100.0 * a / b, 1)


def fecha(dia, dpa):
    return "Año %d, día %d" % (dia // dpa, dia % dpa)


def relato(m, prev, hitos):
    """Texto legible de una muestra y lista de cambios notables."""
    dpa, est, c = m["dias_por_anio"], m["estado"], m.get("censo")
    L = ["", "=== %s ===" % fecha(m["dia"], dpa)]
    notas = []

    def hito(clave, texto):
        if clave not in hitos:
            hitos[clave] = m["dia"]
            notas.append(texto)

    n = est.get("animales", 0)
    if prev:
        pn = prev["estado"].get("animales", 0)
        dias = m["dia"] - prev["dia"]
        cambio = "sin animales antes" if not pn else "%+.1f%%" % (100.0 * (n - pn) / pn)
        L.append("Pasaron %d días desde la muestra anterior. Animales: %d (%s)." % (dias, n, cambio))
        if pn and n and (n > pn * 1.3 or n < pn * 0.7):
            notas.append("La población %s con fuerza: de %d a %d." % ("creció" if n > pn else "cayó", pn, n))
        if pn and not n:
            notas.append("EXTINCIÓN: no queda ningún animal vivo.")
        nac = sum(est.get(k, 0) - prev["estado"].get(k, 0) for k in ["nacimientos_fision", "nacimientos_sexuales"])
        mu = {k[8:].replace("_", " "): int(est[k] - prev["estado"].get(k, 0)) for k in est if k.startswith("muertes_")}
        tm = sum(mu.values())
        L.append("En ese lapso: %d nacimientos (%d por fisión, %d sexuales) y %d muertes." % (nac, est.get("nacimientos_fision", 0) - prev["estado"].get("nacimientos_fision", 0), est.get("nacimientos_sexuales", 0) - prev["estado"].get("nacimientos_sexuales", 0), tm))
        if tm:
            L.append("Causas de muerte: " + ", ".join("%s %d (%s%%)" % (k, v, pct(v, tm)) for k, v in sorted(mu.items(), key=lambda kv: -kv[1]) if v) + ".")
        otros = [(k, int(est.get(k, 0) - prev["estado"].get(k, 0))) for k in ACUM[2:]]
        otros = [(k.replace("_", " "), v) for k, v in otros if v]
        if otros:
            L.append("También: " + ", ".join("%s %d" % kv for kv in otros) + ".")
    else:
        L.append("Primera muestra del cronista. Animales: %d." % n)
    L.append("Planeta: CO2 %.0f ppm, oxígeno %.2f%%, ozono %.1f%%. Enfermos ahora: %d. Cepas activas: %d. Variantes inmunes: %d." % (est.get("co2_ppm", 0), est.get("o2_pct", 0), est.get("ozono_pct", 0), est.get("enfermos_ahora", 0), est.get("cepas_activas", 0), est.get("variantes_inmunes_distintas", 0)))
    L.append("Tierra y mar: hielo %.1f%%, nivel del mar %+.0f m, biomasa en tierra %d, leñosa %d, de hongos y descomponedores %d." % (est.get("hielo_pct", 0), est.get("nivel_del_mar_m", 0), est.get("biomasa_en_tierra", 0), est.get("biomasa_lenosa", 0), est.get("biomasa_de_hongos", 0)))
    if n:
        L.append("Reproducción: %d hembras, %d machos y %d hermafroditas; %d huevos sin nacer. Genes promedio: poner huevos %.2f, cuidar crías %.2f, sexos separados %.2f." % (est.get("hembras", 0), est.get("machos", 0), n - est.get("hembras", 0) - est.get("machos", 0) , est.get("huevos_ahora", 0), est.get("gen_oviparo", 0), est.get("gen_cuidado", 0), est.get("gen_sexos_separados", 0)))
    for clave, minimo, texto in [("huevos_puestos", 1, "Primer huevo de la historia (total: %d)."), ("hembras", 1, "Primeros animales con sexos separados: %d hembras."), ("crias_alimentadas", 1, "Primera vez que un animal alimenta a su cría (total: %d)."), ("incendios", 1, "Primer incendio de la historia (total: %d)."), ("biomasa_en_tierra", 1000, "La vida vegetal se instala en tierra firme (biomasa %d)."), ("biomasa_lenosa", 1000, "Aparecen plantas leñosas (biomasa %d)."), ("animales_que_senalan", 1, "Primera vez que hay animales emitiendo señales: %d."), ("animales_con_aprendizaje", 1, "Primera vez que hay animales capaces de aprender en vida: %d."), ("golpes_con_objeto", 1, "Primeros golpes con un objeto en la historia: %d."), ("objetos_tomados", 1, "Primera vez que un animal toma un objeto del suelo (total: %d)."), ("cazas", 1, "Primera caza de la historia (total: %d)."), ("nacimientos_sexuales", 1, "Primer nacimiento por apareamiento (total: %d).")]:
        if est.get(clave, 0) >= minimo:
            hito("primero_" + clave, texto % est[clave])
    if n and est.get("animales_que_senalan", 0) >= n * 0.1:
        hito("senal10", "El 10% o más de los animales emite señales.")
    if n and est.get("animales_con_aprendizaje", 0) >= n * 0.5:
        hito("aprende50", "La mitad o más de los animales puede aprender en vida.")
    L.append("Conducta: %d emiten señales, %d pueden aprender en vida, %d recuerdan alguna enfermedad vencida." % (est.get("animales_que_senalan", 0), est.get("animales_con_aprendizaje", 0), est.get("animales_con_memoria_inmune", 0)))
    if n > 0:
        hito("gen100_%d" % (int(est.get("generacion_maxima", 0)) // 100), "La generación máxima llegó a %d." % est.get("generacion_maxima", 0))
    if c:
        t = c["contados"]
        if c["uno_de"] > 1:
            L.append("Censo sobre una muestra de %d animales (1 de cada %d)." % (t, c["uno_de"]))
        hh = c.get("hielo_hasta", {})
        L.append("Dónde viven: " + ", ".join("%s %s%%" % (k, pct(v, t)) for k, v in c["bandas"].items() if v) + ". El hielo llega hasta los %.0f° en el norte y los %.0f° en el sur; «borde del hielo» son los 20° de mar abierto junto a él." % (hh.get("norte", 0), hh.get("sur", 0)))
        L.append("Hábitat: " + ", ".join("%s %s%%" % (k, pct(v, t)) for k, v in c["habitat"].items() if v) + ".")
        g = c["genes"]
        L.append("Cuerpo (promedio, mínimo–máximo): largo %.2f (%.2f–%.2f), neuronas %.1f (%d–%d), conexiones %.1f (%d–%d), edad %.0f días (máx %d), generación %.0f (máx %d)." % (g["largo"][0], g["largo"][1], g["largo"][2], g["neuronas"][0], g["neuronas"][1], g["neuronas"][2], g["conexiones"][0], g["conexiones"][1], g["conexiones"][2], g["edad"][0], g["edad"][2], g["generacion"][0], g["generacion"][2]))
        L.append("Genes (promedio y máximo): reproducción sexual %.2f/%.2f, digestión de carne %.2f/%.2f, coraza %.2f/%.2f, arma %.2f/%.2f, vida en tierra %.2f/%.2f, músculo %.2f/%.2f, olfato %.2f/%.2f, aprendizaje %.3f/%.3f." % tuple(x for k in ["sexual", "carne", "coraza", "arma", "terrestre", "musculo", "olfato", "aprendizaje"] for x in (g[k][0], g[k][2])))
        L.append("Dieta: " + ", ".join("%s %s%%" % (k, pct(v, t)) for k, v in c["dieta"].items()) + ".")
        ap = [(k, v) for k, v in c["apendices"].items() if v]
        L.append("Apéndices (animales de la muestra censada): " + (", ".join("%s en %d" % kv for kv in ap) + " (%s%% tiene alguno)." % pct(c["con_apendices"], t) if ap else "ninguno."))
        u = c["uno_de"]
        det = c.get("apendices_detalle", {})
        if det:
            L.append("Detalle de apéndices: " + "; ".join("%s: tamaño medio %.2f del cuerpo, ubicadas hacia %s" % (k, d["tamano_medio"], "la cabeza" if d["posicion_media"] > 0.66 else "la cola" if d["posicion_media"] < 0.34 else "el medio") for k, d in det.items()) + ".")
            L.append("Combinaciones más comunes: " + ", ".join("%s (%d)" % (k, v * u) for k, v in c.get("combinaciones_de_apendices", {}).items()) + "." + (" Cifras estimadas para toda la población." if u > 1 else ""))
        inc = [(k, v, c["rasgos_maximo"][k]) for k, v in c.get("rasgos_incipientes", {}).items() if v]
        if inc:
            L.append("Rasgos incipientes (nivel 10 o más): " + ", ".join("%s en %d (máximo %.2f)" % (k, v * u, mx) for k, v, mx in inc) + ".")
        rs = [(k, v) for k, v in c["rasgos"].items() if v]
        L.append("Rasgos desarrollados (nivel 30 o más): " + (", ".join("%s en %d" % kv for kv in rs) + "." if rs else "ninguno."))
        L.append("Grupos de color distintos (1%% o más de la población): %d. Principales: %s." % (c["grupos_de_color"], "; ".join("rgb(%d,%d,%d) %s%% hacia latitud %s" % (q["color"][0], q["color"][1], q["color"][2], q["parte_pct"], q["latitud_media"]) for q in c["grupos_principales"])))
        a = c["dia_grabado_actividad"]
        L.append("Un día observado de cerca (%s): %s. Durante las horas de ese día nacieron %d por apareamiento y murieron %d cazados; las fisiones y las demás muertes se resuelven al cierre de cada día y están en los totales de arriba." % (fecha(c["dia_grabado"], dpa), ", ".join("%d %s" % (v, k) for k, v in a.items() if v) or "sin actividad registrada", c["dia_grabado_nacidos"], c["dia_grabado_muertos"]))
        r = c["records"]
        L.append("Récords vivos: el más largo mide %.2f (#%d); el de más neuronas tiene %d (#%d); el más viejo tiene %d días (#%d)." % (r["mas_largo"]["largo"], r["mas_largo"]["id"], r["mas_neuronas"]["neuronas"], r["mas_neuronas"]["id"], r["mas_viejo"]["edad_dias"], r["mas_viejo"]["id"]))
        # primeras veces: se anotan una sola vez
        for k, v in c["bandas"].items():
            if v:
                hito("banda_" + k, "Primera vez que el cronista ve animales en la zona %s." % k)
        for k, v in c["habitat"].items():
            if v and k != "mar":
                hito("habitat_" + k, "Primera vez que el cronista ve animales en %s." % k)
        if c["dieta"]["cazadores"]:
            hito("cazadores", "Primeros cazadores vistos (digestión de carne sobre 0,40): %d." % c["dieta"]["cazadores"])
        if c["dieta"]["omnívoros"]:
            hito("omnivoros", "Primeros omnívoros vistos: %d." % c["dieta"]["omnívoros"])
        for k, v in ap:
            hito("apend_" + k, "Primera vez que el cronista ve %s: %d con ellos." % (k, v))
            if v >= t * 0.1:
                hito("apend10_" + k, "Los animales con %s ya son el 10%% o más de la población." % k)
        for k, v, mx in inc:
            hito("rasgo10_" + k, "Asoma el rasgo «%s»: %d animales ya lo tienen en nivel 10 o más." % (k, v * u))
        for k, v in rs:
            hito("rasgo_" + k, "Primera vez que el cronista ve el rasgo «%s» desarrollado: en %d animales." % (k, v))
            if v >= t * 0.5:
                hito("rasgo50_" + k, "El rasgo «%s» ya está en la mitad o más de la población." % k)
        for nombre, valor, paso in [("largo", g["largo"][2], 0.5), ("neuronas", g["neuronas"][2], 5), ("conexiones", g["conexiones"][2], 10)]:
            hito("max_%s_%d" % (nombre, int(valor / paso)), "Nuevo máximo de %s en un animal: %s." % (nombre, round(valor, 2)))
        if a.get("golpearon con una piedra"):
            hito("golpes", "El cronista vio golpes con piedra en el día observado: %d animales." % a["golpearon con una piedra"])
        if a.get("cargaron una piedra"):
            hito("cargar", "El cronista vio animales cargando piedras: %d." % a["cargaron una piedra"])
    pico = hitos.get("_pico", 0)
    if n > pico * 1.25 and n >= 100:
        hitos["_pico"] = n
        if pico:
            notas.append("Nuevo máximo histórico de población: %d." % n)
    if notas:
        L.append("CAMBIOS NOTABLES:")
        L += ["  * " + x for x in notas]
    for s in m.get("sucesos_nuevos", []):
        lugar = " [lat %.0f, lon %.0f]" % tuple(s["lugar"]) if s.get("lugar") else ""
        L.append("SUCESO (%s) %s — %s%s: %s" % (fecha(s["dia"], dpa), s.get("tipo", ""), s.get("titulo", ""), lugar, s.get("texto", "")))
    return "\n".join(L) + "\n", notas


def rotar(nombre, indice):
    """Si el archivo creció demasiado, se comprime con número y se abre uno nuevo."""
    ruta = os.path.join(WEB, nombre)
    if not os.path.exists(ruta) or os.path.getsize(ruta) < MAX_TXT:
        return
    base, ext = nombre.rsplit(".", 1)
    k = 1 + sum(1 for x in indice["archivos"] if x.startswith(base + "-"))
    destino = "%s-%04d.%s.gz" % (base, k, ext)
    with open(ruta, "rb") as f, gzip.open(os.path.join(WEB, destino), "wb", 6) as g:
        while True:
            trozo = f.read(1 << 20)
            if not trozo:
                break
            g.write(trozo)
    os.remove(ruta)
    indice["archivos"].append(destino)


def main():
    os.makedirs(DIR, exist_ok=True)
    ruta_estado = os.path.join(DIR, "estado_cronista.json")
    try:
        with open(ruta_estado, encoding="utf-8") as f:
            S = json.load(f)
    except Exception:
        S = {"prev": None, "hitos": {}, "vistos": [], "archivos": [], "muestras": 0}
    vistos = set(S["vistos"])
    ultima = 0.0
    while True:
        try:
            dia = leer("estado.json")["dia_actual"] if not UNA_VEZ else -1
            if UNA_VEZ or ((S["prev"] is None or dia != S["prev"]["dia"]) and time.time() - ultima >= MIN_SEG):
                b = leer("bitacora.json")
                if S["prev"] is None or b["dia"] != S["prev"]["dia"]:
                    try:
                        c = censo(leer("escenas.json"))
                    except Exception as x:
                        c = None
                        print("censo no disponible:", x, flush=True)
                    nuevos = []
                    # los sucesos llegan en orden de fecha: es nuevo lo posterior al último día anotado
                    tope = S.get("suceso_dia", -1)
                    for s in b.get("sucesos", []):
                        clave = "%d|%s|%s" % (s["dia"], s.get("titulo", ""), s.get("texto", "")[:60])
                        if s["dia"] > tope or (s["dia"] == tope and clave not in vistos):
                            vistos.add(clave)
                            nuevos.append(s)
                    if nuevos:
                        S["suceso_dia"] = max(tope, max(s["dia"] for s in nuevos))
                    m = {"dia": b["dia"], "dias_por_anio": b["dias_por_anio"], "hora_real": int(time.time()), "estado": b["estado"], "censo": c, "sucesos_nuevos": nuevos}
                    texto, notas = relato(m, S["prev"], S["hitos"])
                    m["cambios_notables"] = notas
                    rotar("cronica.txt", S)
                    rotar("cronica.jsonl", S)
                    ruta_txt = os.path.join(WEB, "cronica.txt")
                    if not os.path.exists(ruta_txt):
                        texto = "CRÓNICA DETALLADA DEL PLANETA F-01\nEscrita por un observador automático que solo mira. Nadie provocó lo que aquí se cuenta.\n" + texto
                    with open(ruta_txt, "a", encoding="utf-8") as f:
                        f.write(texto)
                    with open(os.path.join(WEB, "cronica.jsonl"), "a", encoding="utf-8") as f:
                        f.write(json.dumps(m, ensure_ascii=False, separators=(",", ":")) + "\n")
                    S["prev"] = {"dia": m["dia"], "estado": m["estado"]}
                    S["muestras"] += 1
                    # solo hace falta recordar los sucesos del último día anotado
                    S["vistos"] = [k for k in vistos if int(k.split("|", 1)[0]) >= S.get("suceso_dia", -1)]
                    vistos = set(S["vistos"])
                    escribir_atomico(ruta_estado, json.dumps(S, ensure_ascii=False))
                    escribir_atomico(os.path.join(WEB, "cronica_indice.json"), json.dumps({"muestras": S["muestras"], "ultimo_dia": m["dia"], "archivos": S["archivos"]}))
                    ultima = time.time()
        except Exception as x:
            print("cronista:", repr(x), flush=True)
        if UNA_VEZ:
            return
        time.sleep(30)


if __name__ == "__main__":
    main()
