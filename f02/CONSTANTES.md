# F-02 — Constantes que no son ley explícita

Las **leyes** (`Leyes` en `src/mundo.rs`) se guardan con el mundo y se pueden barrer con `F02_LEY_<NOMBRE>`.
Esta lista es lo otro: números fijos en el código. "Origen" dice si el valor se midió/barrió o se puso a ojo.
"Riesgo" = cuánto puede torcer el mundo si está mal. No se cambió ninguna al hacer la lista (2026-12-01).

Leyenda de origen: **M** = medida o barrida con control · **D** = decisión de diseño (tamaño, formato) · **O** = a ojo.

## 1. Química y lectura del genoma (`quimica.rs`, `cuerpo.rs`)
- 64 aminoácidos, 40 propiedades, 40 funciones, 24 elementos, 256 detectores, ventana 6, firma de 16 — D — riesgo bajo (definen el universo; cambiar = otro universo).
- Promotor `[0,3,0]`, máximo 160 genes, máximo 220 células, grilla 24×24, 40 pasos de desarrollo — D — bajo.
- Holgura de la célula 2000 — ya es ley (HOLGURA), medida en N2e.
- Umbral de transporte interno: función 18 > 100 hace paso 1 en vez de 4; asfixia a distancia > 8 — O — **medio** (nunca se activa: ninguna célula se asfixia en mundos reales; el transporte no tiene oficio).

## 2. Fisiología (`fisiologia.rs`)
- Costo por célula: 15 + ADN/600; fabricar: suma de funciones / 200; cara expuesta: 12 — O (los tres pesos relativos sí son ley: COSTO_CELULA/FABRICAR/CARA) — **alto** (deciden si ser grande y complejo se paga; fabricar pesa solo ~28% del gasto).
- Captación de luz por célula expuesta: tope 600, mitad en 1000 — O — **alto** (es la entrada de casi toda la energía).
- Digestión: tope 1600, mitad en 600; secreción la multiplica hasta ×2; `expuesta/8` — O — alto.
- Intestino: mismo tope que digestión, solo en células de bolsillo o cavidad — M (N2b).
- Empuje: tope 3000, mitad en 1000 por célula que contrae — O — medio.
- Anclaje: adherencia ×2 solo en la fila del fondo — O — bajo.
- Coraza y defensa: media por célula expuesta, entran divididas por 4 — O — medio.
- Aguante (para conchas y sostén): tope 1000, mitad en 1000 — O — medio.
- Bolsillo = hueco exterior con ≥ 3 vecinos del cuerpo — D — bajo.
- Viabilidad (`viable()`), simetría — D — bajo.

## 3. Nervios (`nervios.rs`)
- UMBRAL 10; `rinde(p,max) = max·p/(p+300)` — M (cambio de pesos tras medir que la conducción no alteraba nada).
- Conducción rápida: dos relevos en el mismo instante; química: al instante siguiente — D.
- Coherencia del empuje: ×(500 + coherencia/2)/1000 — O — medio.
- Gasto nervioso: actividad/50; esfuerzo de moverse /10 (×ley MOVER) — O — medio.
- Aprendizaje: divisor 4.000.000, límite ±800.000 milésimas — O — **alto en el sentido de inútil**: aprender no da ventaja medible (N5). Revisar o declarar.
- Recompensa = cambio de energía del día, acotado a ±1000 — O.

## 4. Herencia (`herencia.rs`)
- ADN máximo 60.000; 8 tipos de mutación con sus frecuencias; homología para cruzar: 14 bases — O/D — **medio** (la mezcla de mutaciones fija el ritmo de novedad; no se ha barrido).
- Reconocimiento ≥ 500 para tomar gametos o fundirse; `es_propio` ≥ 700 — O — medio (decide quién se cruza y quién se come a quién).
- Exigencia de cruce para separar especies (`exigencia_cruce`) — parámetro de `mundo N`, M parcialmente.

## 5. Mundo: geografía y clima (`mundo.rs`)
- Mapa 48×24, 14 relieves de radio y altura al azar (150–520), alturas entre −800 y 400 — D — bajo.
- Año de 100 días; 4 instantes de conducta por día — D — medio (INSTANTES multiplica el costo de cómputo).
- Luz: `1600 − latitud·1,1 + estación`; temperatura: `800 − latitud·0,7 + estación`, −altura/3, hielo −150 — O — **alto** (reparte dónde se puede vivir; solo se ha probado una forma).
- Franja de siembra: fundador 0 entre −180 y 0, el otro bajo −350 — M (arranque).
- Suelo inicial: base ≥ 2000 ×10 ×(50–150)% — O — medio (fija cuánta materia hay en total).
- Polvo de meteorito: radio² 144, luz a la mitad — M (se hizo regional tras esterilizar el mundo).

## 6. Mundo: vida diaria
- Olor = restos/4 + 60 por ser vecino; presión = (masa vecina + mitad propia)·40 / tamaño propio — O — medio (son lo que los sentidos ven; N4 mostró que sentir vale ~40% de la población).
- Rapidez = empuje·750 / (células·40 + ancho·60 + 1) — O — medio.
- Deriva: 1 de 50 por día si está en el agua sin anclaje — O — bajo.
- Encaje digestivo: 350 + 2·encaje, máximo 1000 (lo que rompe moléculas sirve un tercio para cualquier cosa) — M (los cazadores fallaban con encaje estricto).
- Para tragar: ≥ 3 células propias; vence coraza/4 + 20; botín ×(200 + intestino) hasta 1500‰ — M (N2b).
- Carrera presa/cazador: probabilidad (mi rapidez + 50)/(su rapidez + 50) — O — medio.
- Ataque: daño = (arma·encaje − coraza/4)/2, arma = (toxina + pinchos)/4. La energía quitada desaparece — O — medio (**fuga de energía pequeña, declarada**).
- Chupar: máximo un décimo de la energía del anfitrión por vez — O (la fuerza es ley CHUPAR).
- Concha: hasta 800‰ de la materia según aguante; se deshace a 1/10 del ritmo de los restos — O (el umbral de refugio es ley CONCHA).
- Malestar: frío bajo 400, calor sobre 700, sequedad 300 en tierra; tolerancias /4; gasto ×(1 + 2·mal) — O — **alto** (decide la conquista de la tierra y de los polos).
- Tope de energía = 8 días de gasto + 2·E_CELULA (+ reserva/2) — O — **alto** (N3: fija cuánta energía hay en un cuerpo y por tanto cuánto vale comérselo).
- Crecer si energía > tope/4 + células·E_CELULA/10; criar si > tope/2 — O — alto.
- Toma de átomos de restos: hasta 1/10 por vez; del tragado: hasta 1/2 — O — bajo.
- Crianza = 1000 + (cavidades·2 + bolsillos)·1000 + adherencia·3, limitada por reserva·10 — O — medio (N5: la crianza sí funciona; la fórmula no se barrió).
- Elegir pareja: hasta 8 candidatos del lugar; nota = sensibilidad × señal en 4 canales — O — medio.
- Fusión de crías: probabilidad (pega A + pega B)/4 ‰ — O — bajo.
- Censo cada 5 años; especie nueva con ≥ 25 seres — D/O — medio (define qué se llama especie).

## 7. Servicio (`servicio.rs`)
- Lee perillas cada 30 s; guarda con respaldo; historia cada 5 años — D — bajo.
- Cerrojo por número de proceso — D (si el sistema reutiliza el número de un proceso muerto, el mundo no arranca hasta borrar `cerrojo`: raro, declarado).

## Las de mayor riesgo, para barrer en el chequeo final
1. Captación de luz por célula (600 / 1000).
2. Los tres costos base (15 + ADN/600, /200, 12 por cara).
3. Tope de energía (8 días de gasto) y umbrales de crecer (1/4) y criar (1/2).
4. Fórmulas de luz y temperatura por latitud y estación.
5. Malestar por frío, calor y sequedad.
6. Mezcla de tipos de mutación.
7. Umbrales de reconocimiento (500 / 700).
8. Aprendizaje (hoy sin efecto medible).
9. Transporte interno y asfixia (hoy sin oficio).
10. Olor y presión (lo que perciben los sentidos).

## Prueba de sensibilidad (2 de diciembre de 2026)

Cada constante de riesgo multiplicada por 0,75 y por 1,25 (orden de prueba `F02_K_<NOMBRE>`, sin efecto en
el mundo de verdad), arranque de 12 años en las semillas de mundo 1 y 2. Base: 4.948 y 5.671 seres.

- Captación de luz por célula: 4.472–4.652 (−25%) y 3.998–6.375 (+25%).
- Tope de energía: 5.336–7.816 y 4.072–6.173.
- Umbrales de crecer y criar: 5.123–6.568 y 4.014–5.225.
- Luz y temperatura por latitud: 5.967–8.461 y 3.706–4.672 (la más sensible: polos más duros, menos seres).
- Malestar por frío, calor y sequedad: 5.408–6.238 y 5.179–6.827.
- Reconocimiento (cruzarse, fundirse, especie, propio): 4.120–5.692 y 4.840–5.267.
- Olor y presión que perciben los sentidos: 5.234–6.219 y 3.586–4.742.
- Ritmo de mutación: 3.650–5.509 y 5.318–5.885.

Ninguna de las 32 variantes se extingue ni se queda sin especies o formas (21 a 53 formas, base 33–34): el
arranque no depende de ningún número puesto a ojo en ±25%. Las diferencias son del mismo tamaño que las que
hay entre una semilla de mundo y otra.
