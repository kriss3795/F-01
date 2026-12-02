# F-02: estado de la construcción

Diseño completo: documento "F-02 diseño" en el Project de claude.ai (versión 2).
Regla de trabajo: una etapa a la vez, cada una con pruebas medidas antes de seguir. No se lanza
nada al servidor hasta pasar las pruebas largas. F-01 sigue corriendo; no tocar su motor.

## Cómo probar

    cargo build --release
    ./target/release/f02 36            # química: variedad, continuidad, velocidad
    ./target/release/f02 36 cuerpos    # genes, interruptores y desarrollo del cuerpo
    ./target/release/f02 36 diag       # medidas internas para calibrar

Sin dependencias externas y solo aritmética entera: el resultado debe ser idéntico en cualquier máquina.

## Hecho

### Etapa 1: química (src/quimica.rs, src/azar.rs)
ADN de 4 bases, 63 aminoácidos más señal de fin, 40 propiedades por aminoácido generadas por la
semilla (por familias: la tercera base del codón cambia poco). Proteínas: 40 funciones, 256
detectores de dominios (un dominio es raro: 1 de cada 5.000 tramos), firma de superficie y afinidad.
Medido con semilla 36: 4.029 perfiles distintos en 5.000 proteínas al azar; una base cambiada casi
no altera entre 37% y 63% de las veces y altera mucho el 3%; 8.400 proteínas por segundo.
Error corregido: en la primera versión todos los dominios aparecían en todas las proteínas.

### Etapas 2 y 3: genes, interruptores y desarrollo (src/cuerpo.rs)
Promotor de 3 bases; cada gen trae nivel base, sitio de regulación y proteína. Red de interruptores
por afinidad entre proteína y sitio. Desarrollo desde una célula en una grilla de 24x24 (corte
vertical; abajo está el fondo): señales que se difunden, tres claves físicas (tocar el exterior,
estar rodeada, apoyarse en el fondo), ciclo de división acumulativo, crecimiento dirigido por
pegamento y señales, muerte programada que deja huecos. Tipo de célula = patrón de función parecido.
Medido: 26,7 genes por genoma de 9.000 bases; 25,7% de genomas al azar forma un cuerpo; 60 células
en promedio; hasta 3 tipos de célula en capas (base, interior, piel); 365 formas distintas en 771
cuerpos; una base cambiada deja el cuerpo igual el 93% de las veces; 680 cuerpos por segundo.
Errores corregidos: red casi vacía (0,1 enlaces por genoma), claves físicas sin fuerza, división
todo o nada, todos los cuerpos iguales.

### Etapa 4: fisiología (src/fisiologia.rs) — hecha en forma estática
A partir del cuerpo real se calcula: qué células tocan el exterior, cuáles forman bolsillos, qué
huecos son cavidades cerradas, hasta dónde llega el alimento por dentro (el tejido que transporta
lo lleva más lejos; lo que queda a más distancia se asfixia), energía captada de la luz y
digiriendo, costo, empuje, anclaje, coraza, toxina, pinchos, reserva, tejido nervioso, sentidos,
simetría. También la materia del cuerpo por elemento y la digestibilidad entre dos seres según su
química (lo que uno usa para digerir contra aquello de lo que está hecho el otro).
Probar con: ./target/release/f02 36 vida
Medido: de 6.000 genomas al azar, 1.468 forman cuerpo y 5 son viables (0,3% de los cuerpos); son
seres de 4 a 6 células. Una base cambiada en un ser viable: sin efecto 84%, mejora 2,5%, empeora
5%, lo vuelve inviable 9%. Digestibilidad entre seres: mediana 152 de 1.000, el 10% más alto
desde 289, máximo 540; un ser casi no puede digerirse a sí mismo (91). 680 seres por segundo.
Pendiente de esta etapa: es un análisis del cuerpo, no un metabolismo corriendo en el tiempo; eso
llega con el planeta (etapa 7). Las constantes de energía (costo por célula, rendimiento de luz y
digestión) están puestas a ojo y hay que calibrarlas cuando exista la ecología.

### Etapa 5: herencia (src/herencia.rs) — hecha y medida
Copia con errores: base cambiada, inserción y borrado cortos, tramo duplicado, perdido, invertido,
trasladado, y genoma duplicado. La tasa depende del propio ser (cuánto copia y repara su ADN).
Mezcla de dos genomas cruzando donde las secuencias coinciden (14 bases iguales): si divergieron
demasiado no hay cruce. Reproducción sin modos: cantidades continuas (fidelidad, reserva por cría,
cohesión, si puede retener a la cría, señales que emite) y reconocimiento químico entre gametos.
Corrección a la etapa 4: el rendimiento de cada célula ahora tiene tope y cada célula paga por el
largo del genoma (sin eso la energía crecía sin límite duplicando genes: 4 -> 430.000).
Probar con: ./target/release/f02 36 evo 120
Medido (120 generaciones, 150 individuos, ser inicial de 4 células hallado entre 5.203 genomas al azar):
- con selección: balance medio 24 -> 2.010 (linaje 1) y 24 -> 4.142 (linaje 2); cuerpos de 4 a
  15 y 39 células; genes 30 -> 42 y 50; hasta 22 formas distintas a la vez.
- sin selección (control): balance 24 -> 59, cuerpos siguen de 4 células.
- cruces: dentro de un linaje 299 de 300 crías viables; entre los dos linajes separados 240
  viables, 22 inviables, 38 sin cruce posible; entre seres sin parentesco 0 de 300.
No logrado: los tipos de célula siguen en 2 o 3 y casi nadie se mueve; con esta prueba solo se
premia la energía, así que no hay presión para otra cosa. Verificar de nuevo con la ecología.
Los actos de reproducción en el tiempo (cuándo, con quién, cuidar) dependen de las etapas 6 y 7.

### Etapa 6: nervios y conducta (src/nervios.rs) — hecha y medida
Cada célula que siente, conduce o actúa es un nodo. Conexiones: entre células que se tocan (señal
química, débil) y entre células conductoras hasta 3 casillas (fuerte); signo y fuerza salen de las
proteínas. Salidas: siete cosas que una célula puede hacer hacia fuera (contraer, secretar, dar
luz, dar electricidad, soltar células reproductoras, entregar reserva, agarrarse), con empuje por
lado. Lo aprendido vive en `plastico`, nace en cero y no se copia nunca a la cría.
Probar con: ./target/release/f02 36 nervios
Medido en 600 cuerpos al azar: 168 sienten, 92 tienen tejido conductor, 289 actúan, 323 tienen
conexiones; 168 responden a un estímulo y 20 responden distinto según el lado; de 508 sin tejido
conductor, 143 responden igual por señales entre vecinas. 17 aprenden en vida al ser premiados, y
17 de 17 crías nacen sin lo aprendido. Girar hacia la luz, con selección: de 2 a 150 de 150 en 15
generaciones; sin selección: 2 -> 0. Unos 2 millones de instantes de conducta por segundo.
Pendiente: aprender es raro (17 de 600); la conducta evolucionó casi sin tejido conductor (basta
una célula que sienta y se contraiga del mismo lado); "expuesta" aquí es tener un hueco al lado,
no usa el mismo cálculo de exterior que fisiologia.rs (unificar en el chequeo final).

### Etapa 7a: mundo vivo (src/mundo.rs) — funciona, pero NO verificada: los cuerpos se achican
Mundo de 48x24 lugares, todo agua, con luz y temperatura por latitud y estación (año de 100 días).
Cada ser vive día a día: siente y actúa (nervios), se mueve, capta luz (el alto da sombra al
bajo), digiere restos según su química, ataca, gasta, toma átomos del suelo, concibe una cría
(sola o con otro si ambos sueltan células reproductoras y se reconocen) y la pare cuando juntó
exactamente los átomos del cuerpo de la cría. Al morir, su materia pasa a restos y de ahí al
suelo. Las crías y los seres sin anclaje derivan con el agua. Caché de cuerpos por genoma.
Probar con: ./target/release/f02 36 mundo 10
Medido: la materia cuadra exacta, elemento por elemento, todos los años. 10 años: de 299 a
10.348 seres, 48.191 nacidos, 27.398 muertos de hambre, 10.713 de edad, 32 por ataque. Se
expanden desde el ecuador (latitud media 16% -> 26%). 0,14 años del mundo por segundo con 10.000
seres en esta máquina (casi todo el tiempo se va en desarrollar el cuerpo de cada recién nacido).
FALLA PRINCIPAL: la selección achica los cuerpos de 4 células a 1. En este mundo ser una sola
célula es igual de rentable por célula y más barato en materia; nada premia el tamaño. Nadie se
mueve, nadie digiere, ninguna cría tuvo dos padres. No pasar a la etapa 8 hasta resolverlo.
Error corregido en el camino: el tope de energía era menor que el costo de una cría (nadie nacía).

### Etapa 7b: por qué se achicaban, y arreglo — verificada a 45 años
Causa: una regla artificial mía. La cría nacía con el cuerpo adulto completo, así que un ser de
4 células usaba 4 veces más luz y materia para hacer la misma cantidad de crías que uno de 1.
Arreglo (como en la vida real): la cría nace como una sola célula (los átomos de una célula de
su cuerpo) y crece tomando materia hasta completar su cuerpo; solo el adulto se reproduce, y un
adulto grande junta materia más rápido y hace más crías. Además: se pierde energía por cada cara
de célula que da al agua (los chicos tienen más cara por célula), se quitó una ventaja fija de
reserva que favorecía a los chicos, y un ser puede tragarse entero a otro tres veces más chico
si su química lo digiere y la coraza del otro no lo frena (los juveniles son vulnerables).
Medido, 45 años: seres de 1 célula 512 -> 152; de 4 a 9 células 919 -> 3.383; de 10 a 39, 2 -> 66;
formas distintas 9 -> 49; aparecieron solos seres que se mueven (0 -> 525) y los primeros
tragados (31 en 20 años). Materia exacta siempre. Población estable cerca de 4.000.
Sigue sin lograrse: tipos de célula máximo 2; ninguna cría de dos padres (casi nadie suelta
células reproductoras); nadie vive principalmente de digerir. 0,2 años por segundo con 4.000
seres: el desarrollo del cuerpo de cada recién nacido domina el tiempo (optimizar en 7c/10).

### Etapa 7c: velocidad, relieve y eventos — verificada; la complejidad sigue corta
Velocidad: el 75% del tiempo se iba en plegar proteínas al leer cada genoma. Ahora hay memoria
de proteínas ya plegadas (tope 40.000, se vacía al llenarse). Mismo resultado byte a byte
(misma suma de control de la salida de `mundo 10`) y 3,3 veces más rápido (33 s -> 10 s).
Relieve: cada lugar tiene altura (mar somero de base, fosas y tierras al azar; 315 de 1.152
lugares son tierra). La luz baja con la profundidad; en tierra hay que aguantar la sequedad y
el agua no arrastra; la altura enfría. Eventos al azar del mundo: erupción (mata en un radio y
levanta el fondo), meteorito (mata en radio mayor y deja un año de penumbra REGIONAL),
glaciación (20 a 40 años más fríos). Ninguno crea ni destruye materia.
Error corregido: la penumbra global del meteorito extinguía el mundo entero; ahora es regional.
Probar con: ./target/release/f02 36 mundo 150      (4º argumento = multiplicar eventos)
Medido: con eventos 20 veces más frecuentes (32 en 30 años) el mundo sobrevive y la materia
cuadra. Corrida normal de 150 años: 239.853 nacidos, población estable ~1.400, 7 eventos;
cuerpos de 10 a 39 células: de 2 a 699; promedio 7 células; hasta 48 formas a la vez; 0,74
años por segundo (ahora domina desarrollar cuerpos, que son más grandes: 109 de 203 s).
NO aparece en 150 años: más de 2 tipos de célula; crías de dos padres (ningún ser tiene células
que copien ADN lo bastante como para soltarlas); seres que vivan de digerir; vida en tierra.
Los que se mueven aparecen y desaparecen (0 a 50).

### Etapa 7d: por qué no aparecía la complejidad, y arreglo — verificada a 40 años
Diagnóstico (`f02 36 mundo 40 1 diag`: 60 seres vivos, 2.400 crías y nietos mutantes): ninguna
cría alcanzaba células reproductoras, digestión comparable a la luz, un tercer tipo de célula,
aguante a la sequedad ni contracción. Causas, todas reglas mías:
1. Umbrales de todo o nada (una célula no sentía ni actuaba bajo 300): sin gradiente no hay
   selección. Ahora el efecto es gradual desde 60.
2. Una célula podía hacer de todo a la vez sin pérdida, así que repartir tareas no servía. Ahora
   las funciones de una misma célula se estorban (tamaño finito): la especialista rinde más.
3. La digestión exigía un encaje químico casi perfecto y rendía 4 contra 1.340 de la luz. Ahora
   un encaje moderado ya rinde.
4. Para una cría de dos padres hacían falta células especiales activas en dos seres a la vez.
   Ahora dos crías recién soltadas (una célula cada una) que caen en el mismo lugar pueden
   fundirse si se reconocen, son pegajosas y sus genomas aún se cruzan; la cría lleva la materia
   y la energía de ambas. El sexo deja de ser un requisito y pasa a ser un accidente posible.
Recalibrado el rendimiento por célula (luz, digestión, contracción) tras el punto 2.
Medido, 40 años: 95 formas (antes 22-48); aparece el tercer tipo de célula en el mundo; 190 crías
de dos padres; 38.372 seres tragados por otros (antes 5 en 150 años); digestión = 30% de la luz
en un ser típico (antes 4%); llegan a latitud 31%; materia exacta; 260.739 nacidos.
Pendiente: 0,23 años/s con 5.000 seres (mucho recambio por depredación de juveniles): optimizar
desarrollar(). El contador "se mueven" ahora cuenta cualquier empuje mayor que cero y exagera;
medir desplazamiento real. Nadie en tierra aún. Repetir las pruebas `evo` y `nervios` en el
chequeo final, porque cambió lo que hace cada célula.

### Etapa 8a: velocidad, especies, árbol y nombres (src/especies.rs, censo en mundo.rs)
Desarrollo del cuerpo optimizado (campos vacíos no se difunden, contador de células vivas):
salida idéntica (misma suma de control) y `mundo 10` de 15 s a 11 s.
"Se mueven" ahora cuenta seres que de verdad cambiaron de lugar por su propio empuje.
Especies: cada genoma pertenece a una especie; cada 5 años un censo anota extinciones y prueba
una muestra de 300 seres contra el representante de su especie (reconocimiento químico >= 500 y
al menos 6 de 16 tramos del genoma aún cruzables). Si 8 o más y el 10% de la muestra ya no
pueden cruzarse, se separa una especie nueva. Árbol: madre, año de nacimiento y de extinción.
Grupos mayores: una especie funda grupo si su modo de vida (de qué vive, cuántos tejidos,
cavidad) no lo tenía ningún grupo de sus antepasados. Nombres: palabra inventada fija por genoma
+ descripción sacada del cuerpo (grano, tapiz, torre, copa, vejiga, rama, bloque; fijo o se
desplaza; luz, mixto o digerir; nº de tejidos). Tejidos: dónde están y qué hacen, y en qué se
distinguen del resto del cuerpo. Hitos: formas, tejidos, cavidades, bolsillos y desplazamiento
que se vuelven comunes (25 seres o más) por primera vez.
Medido: con la exigencia normal, 60 años dan UNA sola especie (88 formas dentro de ella): la
separación real tarda más que eso. El mecanismo se probó subiendo la exigencia a 16 de 16
(6º argumento): 25 años -> 9 especies, 4 grupos, 70 hitos, materia exacta.
En la corrida normal de 60 años nadie se desplazó de verdad por empuje propio (0).
Pendiente: verificar especiación con la exigencia normal en la prueba larga de la etapa 10.

### Etapa 8b: guardar, retomar y exportar (guardar/cargar en mundo.rs, src/servicio.rs)
Guardar: todo el estado en un formato binario propio (azar, suelo, restos, relieve, genomas con
4 bases por byte, cada ser con su energía, materia, crecimiento y lo aprendido, especies,
grupos, sucesos, hitos) con suma de control. Lo que se deduce del ADN no se guarda.
Probar con: ./target/release/f02 36 guardar 12
Medido: 12 años de corrido = 6 + guardar + cargar + 6, IDÉNTICO byte a byte (con eventos 10
veces más frecuentes y dos censos de por medio); un bit dañado o un archivo cortado se rechazan;
8,4 MB con 3.366 seres; cargar tarda 0,5 s.
Servicio: `f02 <semilla> vivir <carpeta> [segundos]`. Crea el mundo solo si la carpeta no tiene
ninguno; si lo hay, lo retoma; si el principal está dañado usa el respaldo (mundo.ant); si
ninguno se puede leer, escribe ALERTA.txt y se detiene SIN crear otro. Si la vida se extingue,
avisa y se detiene. Escrituras atómicas (temporal + sync + renombrar). Guarda cada 5 minutos y
exporta cada 30 s: estado.json, bitacora.txt, cronica.txt, arbol.json, mapa.json, cuerpos.json
(60 seres con su cuerpo real célula por célula).
Probado: crear, cortar, retomar (día 1999 -> 2963), JSON válidos, rechazo con ambos archivos
dañados, recuperación desde el respaldo.
El visor de F-01 lee estado.json, escenas.json y ALERTA.txt; bitacora.html lee los .txt.
Pendiente: el respaldo se copia completo cada vez (8-40 MB cada 5 min): revisar el desgaste y
el espacio en el servidor antes de lanzar.

### Etapa 8c: visor de F-02 (visor-f02/index.html) — probado en navegador de prueba
Carpeta nueva; no toca visor/ ni vercel.json (Vercel solo copia visor/, así que no se publica).
Cuatro pestañas: Mundo (cifras y mapa con relieve y vida), Seres (60 cuerpos reales, célula por
célula, un color por tejido; los que crecen se ven tenues), Árbol de la vida (grupos y especies
con nombres y tejidos), Bitácora (bitácora + crónica con botón Copiar todo). Letra del sistema,
números tabulares, refresco cada 30 s reutilizando lo ya dibujado (no parpadea ni reordena), y
si un archivo no llega conserva lo anterior. Probado con Chromium sin cabeza a tamaño de celular
contra datos reales de `vivir`: sin errores de script (solo el 404 esperado de ALERTA.txt).
Pendiente: no es un "juego" con animales moviéndose como el visor de F-01; decidir con Kriss.
No es PWA todavía. Cómo se publicará (ruta o dominio) es parte del plan de lanzamiento.

### CHEQUEO COMPLETO, parte 1 (código y pruebas) — 30 nov 2026
- Compilación con detección de desbordes y aserciones: química, cuerpos, vida, nervios, evo 30
  y mundo 40 años con eventos x10: ningún desborde, ningún pánico. OK
- Materia exacta por elemento en todas las corridas. OK
- Determinismo: dos corridas iguales de `mundo 10` dan la misma suma de control. OK
- Guardar/retomar idéntico byte a byte; archivos dañados rechazados; servicio crea, corta y
  retoma; JSON válidos. OK
- Lamarck: lo aprendido vive solo en cada ser; la cría se arma desde el ADN. Prueba: 5 de 5
  crías nacen sin lo aprendido. OK
- Azar y tablas: ningún recorrido de HashMap decide nada (solo búsquedas; `vistos` se ordena al
  guardar). OK
- Divisiones por cero, índices y restas sin signo: revisados uno por uno en mundo, herencia,
  fisiología, nervios, cuerpo, especies; todos con guarda. OK
- Reglas que premian a mano: no hay en el mundo. `viable()` (4 células o más) solo se usa para
  elegir el ser inicial y en pruebas de laboratorio.
- Unificado "célula expuesta": nervios usa la misma definición que fisiología (ya no cuenta las
  caras hacia cavidades cerradas; sí cuenta el borde de la grilla).
- CORREGIDO: el aprendizaje redondeaba casi todo a cero (dos divisiones seguidas y pesos
  enteros). Ahora se lleva en milésimas. Aun así es raro: 5 de 600 cuerpos al azar aprenden.
- Repetidas tras los cambios de la etapa 7d: cuerpos (25,7% forman cuerpo, 376 formas de 771,
  93% de mutaciones sin efecto); vida (10 viables de 1.468 cuerpos; mutación: 82% sin efecto,
  6,2% mejora, 4,5% letal); nervios (401 de 600 sienten, 208 con tejido conductor, 76 distinguen
  el lado; girar hacia la luz evoluciona 5 -> 150 de 150 con selección y 5 -> 0 sin ella); evo 80
  generaciones (balance 128 -> 6.674 y 5.091 con selección, 184 sin ella; cruces dentro del
  linaje 300/300, entre linajes 283 viables y 17 sin cruce, sin parentesco 0/300).
HALLAZGOS QUE NO SON ERRORES PERO HAY QUE DECIR:
- El tejido conductor no da ventaja medible: girar hacia la luz evoluciona SIN nervios (al final
  0 de 150 los tienen). No hay ninguna prueba de que este mundo produzca inteligencia.
- Sin usar en el mundo: reserva por cría, cohesión (fragmentarse), retener a la cría en una
  cavidad, señales emitidas (color, luz, electricidad). O sea: no hay cortejo ni cuidado de crías
  más allá de entregar energía extra al soltar la cría.
- La sombra por altura usa el lugar donde el ser empezó el día, no donde terminó (efecto mínimo).
- La tierra es inalcanzable en la práctica: el agua no arrastra hacia tierra y nadie camina.

### CHEQUEO COMPLETO, parte 2 (prueba larga) — 30 nov 2026
`f02 36 vivir /tmp/largo` en 6 trozos con corte y retoma: 592 años, 2,4 millones de nacidos.
Población 3.400-6.100, sin extinción ni explosión. Materia vigilada en cada guardado (ahora el
servicio se detiene con ALERTA si cambia). 19 especies (8 vivas), 5 grupos; primera especie
nueva con reglas normales en el año 190. Bolsillo (año 20), cavidad (40), desplazamiento
propio común (305), vida en tierra (523 seres en el año 410). 2.569 crías de dos padres,
492.163 tragados. Memoria 160-216 MB; archivo 11-17 MB; 27.000-69.000 años/día real aquí.
EN CONTRA: el tamaño no crece (20 de 35 adultos con 1 célula en el año 544; máximo 25); la
especie de 2 tejidos más exitosa se extinguió; todos viven de la luz.
Informe para Kriss en el proyecto: "claude/F-02 informe de chequeo.md", con lo pedido punto por
punto, las 18 lecciones y las opciones A-D. ESPERANDO SU DECISIÓN. No lanzar sin su sí.

### DECISIÓN DE KRISS (30 nov 2026, 18:00): opción A — "Arregla todo. Y quiero perillas de dios"
No lanzar todavía; seguir mejorando hasta cumplir lo pedido. Plan, cada punto con su prueba:
A1. Perillas de dios — HECHO (abajo).
A2. Que el tamaño y los nervios den ventaja real, sin premiar a mano: averiguar por qué domina
    1 célula a largo plazo; comida que hay que encontrar y presas que huyen; sentidos con
    dirección útiles; medir que evolucione tejido conductor y aprendizaje porque sirven.
A3. Cuidado de crías y cortejo conectados al mundo: retener a la cría en una cavidad, reserva
    por cría, señales emitidas y preferencias heredables por señales del otro.
A4. Parásitos, enfermedades y simbiosis desde la misma química. Objetos del mundo que se puedan
    usar (herramientas).
A5. Visor: vista tipo juego con seres moviéndose, perillas visibles, instalable como app.
A6. Repetir el chequeo completo (partes 1 y 2) y nuevo informe. Después, medir en el servidor
    solo con el sí de Kriss.

### A1: perillas de dios (Perillas en mundo.rs, leer_perillas en servicio.rs) — hecho y probado
Archivo perillas.txt en la carpeta del mundo, leído cada 30 s. Perillas continuas: luz (por mil,
300-2000), calor (-300 a 300), eventos (0-50 veces), mutacion (por mil, 100-5000), mar (nivel,
-300 a 300). Actos únicos numerados: `acto N meteorito x y`, `acto N erupcion x y`,
`acto N glaciacion años`, `acto N deshielo`. Cada cambio queda en la bitácora como "ACTO DE
KRISS". Los valores se acotan; lo que no se entiende se ignora y se anota en
perillas_avisos.txt; un acto ya cumplido no se repite al retomar (se guarda su número). Las
perillas forman parte del mundo guardado (formato versión 2). El mundo nunca las mueve solo.
Probado: luz 850, mar +60, mutación 1500, meteorito (670 muertos) y glaciación de 20 años:
5 líneas en la bitácora, nada repetido tras retomar dos veces, materia intacta, guardar/retomar
sigue idéntico byte a byte.
Pendiente: que Kriss pueda verlas y moverlas desde el visor (A5); hoy las cambia Claude a pedido.

### A2 (parte 1): por qué ganaba lo pequeño — diagnosticado y corregido; nervios aún sin resolver
Mediciones nuevas: éxito reproductivo por tamaño (en la bitácora y en `mundo`), materia libre
en el suelo, y `f02 36 mirar <mundo.f02>` que abre un mundo guardado y mide quién puede tragarse
a quién y por qué.
Diagnóstico (mundo de 325 años): la materia no limita (70-85% sigue libre). En los primeros 80
años los de 4 a 9 células dejan 1,09 crías por nacido y los de 1 célula 0,26 (viven 21 días).
Hacia el año 325 los de 1 célula viven 199 días y son 4.831 de 6.463: escaparon de los
depredadores cambiando su química. De 3.000 encuentros grande contra chico, 2.818 fallaban por
química (encaje medio 79 de 1.000). Mi regla exigía un encaje casi exacto para digerir a otro,
y eso no es real: las enzimas que rompen moléculas sirven para casi cualquier materia viva.
Corregido: digerir rinde un tercio de su fuerza sobre cualquier materia y el buen encaje lo
multiplica; tragarse a un ser venenoso daña al que traga (defensa química con costo); el olor
que sienten incluye a los seres vivos del lugar vecino, no solo los restos.
Medido tras el cambio (195 años en 4 trozos): células por ser 7 -> 10 -> 9 -> 12 (antes caía
a 2); de 1 célula quedan 30 vivos y viven 4 días; 2,77 millones de tragados; 4 especies en 4
grupos; primeros 7 seres en tierra; solo 2-8% de los nacidos llega a adulto. Población más
baja (1.500-2.900). Guardar/retomar sigue idéntico.
NO resuelto: nadie se desplaza por empuje propio (0) y el tejido conductor sigue sin dar
ventaja; todos siguen viviendo sobre todo de la luz (digerir = 14% de la capacidad de luz).
Más lento: ~50 años por cada 4 minutos (muchos más nacimientos). Falta llegar a 300+ años.

### A2 (parte 2): movimiento — resuelto y medido. Tejido conductor — sigue sin servir
Por qué nadie se movía (medido en una muestra de 306 seres): 0 tenían células contráctiles que
pasaran mi umbral y solo 9 sentían algo. Tres reglas mías lo impedían:
1. Umbral de 60 para que una célula cuente como sensor o músculo: bajado a 10.
2. Sentidos y músculos débiles rendían casi nada (dos multiplicaciones por milésimas): ahora
   rinden con tope (un poco ya hace bastante; mucho no hace infinito).
3. Moverse no servía para nada. Ahora quien se mueve se cruza con más seres (hasta 4 intentos
   de tragar por día) y una presa más rápida que su cazador suele escapar; el avance por día
   es 10 veces mayor (se cruza un lugar en pocos días) y cuesta 4 veces más energía.
Estado guardado: se añadió la rapidez de cada ser (formato versión 3).
Medido a 30 años, con controles (variables de entorno F02_SIN_CONDUCCION, F02_SIN_CONDUCTA):
- normal: 1.002 de 1.482 seres se han desplazado; 16 lugares recorridos por ser en promedio;
  346 de 371 de la muestra tienen células contráctiles; anclados 14 (antes 98).
- sin ninguna conducta: 0 desplazados; de los de 4-9 células llega a adulto el 15% (normal 20%).
- sin conducción de señales: 1.340 desplazados, misma rapidez (150). O SEA: el movimiento lo
  hacen células que sienten y se contraen, y señales químicas entre vecinas. EL TEJIDO
  CONDUCTOR NO APORTA NADA medible (116 de 1.482 lo tienen en la corrida normal).
Guardar/retomar idéntico; determinismo OK; materia exacta.
Pendiente: A2 parte 3, un intento más para que conducir señales a distancia sirva (cuerpos
grandes que deben coordinar lados, girar hacia la presa o lejos del cazador, sentir a más de
un lugar de distancia). La corrida de /tmp/largo3 quedó en formato viejo: repetir prueba de
300+ años cuando se cierre A2.

### A2 (parte 3): nervios — un intento, resultado NO concluyente. Se deja y se pasa a A3
Cambios (se conservan, son razonables): la señal de una célula conductora llega en el mismo
instante y alcanza dos relevos, la química entre vecinas llega al instante siguiente; la
"presión" que sienten es la materia viva del lugar vecino y del propio comparada con el tamaño
de uno; se caza y ataca en el lugar donde uno está ahora, no donde amaneció.
Medido a 30 años, con y sin conducción, en dos mundos:
- semilla 36: llegan a adultos (4-9 células) 24% con conducción y 12% sin ella; tragados
  190.769 contra 347.150. Parece una ventaja clara.
- semilla 37: 16% contra 15%; tragados 293.385 contra 329.635. Sin diferencia. Y la proteína
  conductora se extiende igual aunque no haga nada (948 de 1.288 con función, 1.264 de 1.400
  sin función): eso es deriva, no selección.
Conclusión franca: una corrida a favor y una neutra no prueban nada. No hay evidencia sólida de
que el tejido conductor dé ventaja. No se intentó el aprendizaje útil (comida contra veneno).
Para decidirlo de verdad harían falta muchas corridas por condición; pendiente si Kriss quiere.
Guardar/retomar idéntico tras los cambios.

### EXIGENCIA DE KRISS (30 nov 2026, 19:31): "Tienes que lograr arreglar todo. Debe funcionar
### impecable porque después no se va a poder cambiar."
Consecuencias para el plan:
- Ya no vale "un intento y se deja". Cada punto pendiente se trabaja hasta quedar resuelto o
  hasta poder explicarle a Kriss, con mediciones, por qué no es alcanzable y qué alternativa hay.
- NERVIOS SE REABRE (A2b): evaluar con muchas corridas por condición (al menos 6 semillas de
  mundo x con/sin conducción, usando F02_SEMILLA_MUNDO y F02_SIN_CONDUCCION), no con dos; y
  trabajar el aprendizaje útil (comida contra veneno) y la coordinación en cuerpos grandes.
- Nada se lanza hasta que la lista de chequeo completa pase otra vez (A6) y Kriss dé su sí.
- Orden: A3 (crías y cortejo) -> A2b (nervios, con estadística) -> A4 (parásitos, simbiosis,
  objetos) -> A5 (visor y perillas visibles) -> A6 (chequeo completo y prueba de 500+ años).
- Como después no se cambia: antes de lanzar, congelar una lista de TODAS las constantes
  calibradas a ojo (costos, topes, umbrales, probabilidades) y revisarlas una por una.

### A3: cuidado de crías y elección de pareja — conectados y medidos; selección sexual sin demostrar
CRÍAS. Cada ser tiene una "crianza" continua (milésimas de célula): cuánto cría a su cría antes
de soltarla. Sale de dónde puede llevarla (cavidades, bolsillos, o pegada a su superficie) y de
su tejido de reserva. La cría sale con esa materia y esa energía; cuesta proporcionalmente más.
Prueba funcional (variable F02_CRIANZA, 20 años): todos con crías de 1 célula -> 16% de los de
4-9 células llega a adulto, 320.361 tragados, 6,72 crías por adulto. Todos con crías de 3
células -> 80% llega a adulto, 19.305 tragados, 1,34 crías por adulto. Crías por nacido casi
igual (1,11 y 1,08): es el canje real entre cantidad y calidad, y funciona.
En el mundo libre a 30 años: 114 de 953 invierten algo más que 1 célula (media 1,011). No sube
sola: con canje neutro no hay presión. No es un error, pero tampoco hay "cuidado" visible.
PAREJAS. Al concebir, un adulto toma células reproductoras de otro adulto del mismo lugar que
las esté soltando y con el que se reconozca; entre los candidatos elige al que mejor percibe
(color, luz, electricidad, sustancias, según sus propios sentidos). Sigue existiendo la fusión
de crías sueltas. Medido: ~54% de los nacimientos tienen pareja elegida (antes ~0,1% de dos
padres). Control F02_SIN_PREFERENCIA en dos mundos a 15 años: las señales NO son mayores con
preferencia (color 99 y 95) que sin ella (138 y 138). No hay selección sexual demostrada: casi
nunca hay más de uno o dos candidatos en el lugar, así que casi no hay de dónde elegir.
Formato de guardado versión 4 (contador de apareados). Guardar/retomar idéntico; materia exacta.
ABIERTO (por la exigencia de Kriss): nervios (A2b, estadística con 6+ mundos), selección sexual
(que haya de dónde elegir: encuentros, coste de la señal, preferencia heredable con signo),
cuidado de crías visible, y revisar la velocidad: 0,2-0,24 años/s a 30 años (bajó a la mitad).

### A2b: nervios con estadística — NO dan ventaja. Hay que decidir con Kriss si se rediseña
Herramienta: /tmp/lote.sh (corridas en paralelo por semilla de mundo, con y sin conducción).
Lote 1 (reglas de A3, 20 años, semillas 36-41): llegan a adultos (4-9 células) 17,18,18,19,17,17
con conducción y 17,17,19,-,17,19 sin ella. Ninguna diferencia.
Cambios hechos y conservados:
- Solo se atrapa a quien sigue en el mismo lugar (irse a tiempo es escapar de verdad).
- Se cruza un lugar 3 veces más rápido.
- ERROR ENCONTRADO: los pesos de las conexiones entre células salían casi en cero (estaban
  pensados para valores de proteína 10 veces mayores). Medido en 354 seres reales: 296 tenían
  células conductoras y quitarles la conducción no cambiaba la conducta de NINGUNO. Corregido
  (rendimiento con tope, como en sentidos y músculos): ahora cambia la conducta de 95 de 166.
Lote 3 (tras corregir, semillas 36-39): 18,16,17,15 con conducción y -,15,17,17 sin ella. Sigue
sin haber diferencia, y dentro de cada mundo el tejido conductor no aumenta con el tiempo
(nervio medio 20 a 121).
Por qué, según lo medido: los cuerpos tienen 5 a 8 células y 2 o 3 de ancho; casi todas las
células sienten y se contraen a la vez; hay una sola decisión por día. Con eso un reflejo local
basta. Un sistema nervioso paga cuando el cuerpo es grande, las tareas exigen combinar
información y el tiempo de reacción importa. Este mundo todavía no tiene nada de eso.
Detalle útil: contraer el lado que siente hace girar AL LADO CONTRARIO (se aleja). Acercarse a
algo exige mandar la señal al otro lado del cuerpo: ahí sí serviría conducir.
PREGUNTA ABIERTA A KRISS: aceptar vida sin nervios como punto de partida, o rediseñar (varias
decisiones por día, cuerpos mayores) a cambio de velocidad y más trabajo.
Guardar/retomar idéntico tras los cambios.

### DECISIÓN DE KRISS (30 nov 2026, 20:36): "Toma la opción 2, pero optimiza algo más para
### mejorar la velocidad."
Rediseñar para que los nervios importen (varias decisiones por día, condiciones que empujen a
cuerpos más grandes y a combinar información), y compensar optimizando. Orden:
V1. Velocidad primero, sin cambiar resultados (suma de control idéntica).
N1. Rediseño de conducta: varios instantes por día; reaccionar a tiempo y en la dirección
    correcta decide si se escapa o se atrapa; medir con el lote con/sin conducción.
N2. Aprendizaje útil. Después: selección sexual, A4, A5, A6.

### V1 (velocidad) y N1 (rediseño del día) — hechos; los nervios AÚN no dan ventaja
V1. El plegado de proteínas ahora suma los 256 detectores a la par (tabla reordenada por
posición y aminoácido): mismo resultado (suma de control idéntica de `mundo 6`), leer genomas
5,6 s -> 3,2 s; total 11 s -> 9 s. Compilando para el procesador exacto (RUSTFLAGS="-C
target-cpu=native", mismo resultado comprobado) baja a 2,2 s y 8 s: HACERLO AL COMPILAR EN EL
SERVIDOR. Probado y descartado: descartar tramos por cota (más lento) y otra función de
dispersión (sin efecto).
N1. El día tiene INSTANTES = 4: en cada uno todos sienten, deciden y se mueven (fase A) y
después se ataca y se traga entre los que quedaron en el mismo lugar (fase B). Luego, una vez
al día: deriva, luz, restos, gasto, materia y reproducción. Un intento de tragar por instante
(antes dependía de la rapidez). Materia exacta; guardar/retomar idéntico.
Costo: `mundo 6` pasa de 9 s a 16 s. Depredación más fuerte: llega a adulto 5-10% (antes 17%).
Medido (20 años, semillas 36, 37, 38, con y sin conducción): 10/10, 5/5, 5/(ver lote). Sin
diferencia otra vez.
Por qué sigue sin servir (análisis): (a) cruzar un lugar toma ~8 instantes, así que reaccionar
un instante antes no cambia nada; (b) los estímulos son casi constantes (siempre hay alguien
cerca), y con estímulo constante la señal lenta llega igual; (c) el empuje es la SUMA de lo que
hace cada célula por separado: no hace falta coordinar nada.
SIGUIENTE (N1b), dos razones físicas reales que faltan:
1. Coordinación: nadar exige que las células contráctiles actúen juntas; si cada una va por su
   cuenta se estorban. El empuje útil debe depender de cuán parejas están (coherencia), no de
   la suma. Una red que reparte la señal las empareja.
2. Estímulos que cambian dentro del día: el cazador llega y se va; lo que cuenta es responder
   en ese instante y no gastar energía cuando no hay nadie.
Medir cada cambio con el lote con/sin conducción en 4+ mundos.

### N1b: coordinación, energía guardada en el cuerpo y fosas oscuras — hecho; resultado MIXTO
Cambios (todos con materia exacta y guardar/retomar idéntico):
1. Coordinación del nado: el empuje útil depende de que las células contráctiles actúen
   parejas (descoordinadas rinden la mitad); el esfuerzo se paga coordinado o no.
2. Un cuerpo con más superficie barre más agua: más intentos de tragar por instante.
3. ENERGÍA GUARDADA EN EL CUERPO (E_CELULA = 300): construir una célula cuesta energía (al
   crecer y al hacer la cría) y esa energía queda en el cuerpo; quien se lo come o lo digiere
   la aprovecha. Antes un cuerpo valía 100 por célula, menos que medio día de luz: por eso
   nadie vivía de comer. (Con 600 los cuerpos se achicaban a 2 células.)
4. El agua profunda es oscura de verdad (luz x0,73 a 150 de profundidad, x0,2 a 500, x0,09 a
   800) y los restos resbalan cada día hacia el vecino más bajo: el alimento se junta en las
   fosas, lejos de la luz.
5. Medición nueva: de dónde sale la energía (luz, restos, tragar) en `mundo`.
Medido a 20 años, dos mundos: energía 90% de la luz, 6% de restos, 2-3% de tragar; nadie vive
más de comer que de la luz; 4 seres en agua profunda. A FAVOR: 1.285 de 1.847 se desplazan,
371 viven en tierra, y corre más rápido (0,46-0,89 años/s) porque nacen menos. EN CONTRA: los
cuerpos bajaron a 2 células de promedio (los de 2-3 dejan 1,09 crías por nacido; de 10 o más
no llega ninguno a adulto): crecer ahora cuesta y con tanta depredación no alcanzan.
Nervios: sin cambio (nervio medio 7 a 135; no se repitió el lote con/sin).
LECCIÓN: llevo muchas rondas cambiando una constante, mirando un resultado y cambiando otra.
Cada arreglo mueve otra cosa (tamaño, movimiento, quién come). Hay que dejar de calibrar a
ojo: N1c = hacer que las constantes principales se puedan variar en pruebas y correr un
BARRIDO sistemático (muchos mundos cortos por combinación) midiendo a la vez tamaño, tejidos,
% de energía por comer, desplazamiento, vida en lo hondo, nervio medio y supervivencia; elegir
la zona donde conviven varios modos de vida y recién ahí medir nervios con y sin conducción.

### N1c: leyes explícitas y primer barrido — infraestructura hecha; NINGUNA zona cumple aún
Leyes (struct Leyes en mundo.rs, 13 números de la física del mundo): se guardan con el mundo
(formato versión 5) y en la prueba `mundo` se cambian con F02_LEY_<NOMBRE>=valor. Con los
valores por defecto el resultado es idéntico al anterior (misma suma de control).
/tmp/barrido.sh "LEY=valor" ... -- semillas  -> una línea por corrida en /tmp/barrido.csv.
Criterio fijado ANTES de mirar: (a) tamaño medio >= 5 células, (b) >= 15% de la energía por
comer o seres que vivan más de comer que de la luz, (c) desplazamiento, (d) población estable.
Barrido 1 (15 años, semillas 36 y 37; columnas: seres, células, desplazados, % luz/restos/tragar):
- base:                 2917/1841 seres; 2/3 células; 2150/524 despl.; 89/7/3 y 89/6/3
- E_CELULA 100:         1238/1477; 5/4; 153/267; 89/6/3 y 92/4/2
- E_CELULA 600:         725/2030; 3/2; 19/407; 84/8/7 y 91/5/2
- COMER_RINDE 2500:     1371/1535; 4/4; 3/112; 82/3/13 y 81/3/15
- COMER_RINDE 5000:     1852/1361; 3/3; 679/181; 84/2/13 y 80/2/16
- LUZ_RINDE 600:        EXTINCIÓN en ambos
- LUZ_LUGAR 1000:       EXTINCIÓN en ambos
- TRAGAR_TAMANO 1500:   1289/610; 4/4; 17/0; 88/6/5 y 86/7/6
- TRAGAR_TAMANO 6000:   4731/4595; 2/3; 783/961; 94/5/0 y 93/5/0
- TOMA_DIAS 5:          2493/3338; 3/2; 392/1772; 82/10/7 y 89/6/4
- MORT_BASE 400:        2881/2908; 3/3; 369/655; 87/8/4 y 85/8/5
- E 100 + COMER 5000:   1658/1161; 5/4; 153/172; 89/1/8 y 87/1/10
- lo anterior + TRAGAR 1500: 1119/946; 5/5; 38/171; 87/1/10 y 90/1/7
Lectura franca: ninguna combinación cumple (a) y (b) a la vez. Nadie vive más de comer que de
la luz en ningún caso. El tamaño se mueve entre 2 y 5; comer llega a 15-18% solo quintuplicando
su rendimiento. Menos luz extingue al ser inicial (RIESGO: el fundador vive al límite).
Límites del método: 15 años muestran ecología, no evolución lenta (pasar a vivir de comer
puede tardar cientos de años); 2 semillas por punto es poco.
SIGUIENTE (N1d): (1) barrer con horizontes largos usando `vivir` con leyes (añadir lectura de
leyes al crear el mundo en servicio) en trozos; (2) atacar la causa de fondo de que nadie sea
comedor: el ser inicial casi no tiene función digestiva y cada célula solo rinde si da al
exterior; evaluar sembrar DOS seres iniciales hallados al azar (uno que viva de la luz y otro
que viva de comer), lo que es legítimo (no se diseñan) y fue idea del diseño original ("junto
a él, seres aún más simples que viven de la luz y de la materia muerta").

### N1d (parte 1): varios seres iniciales — mecanismo hecho; el que vive de comer NO sobrevive aún
Censo de 40.000 genomas al azar (`f02 36 censo`): 10.211 forman cuerpo; solo 52 ganan de la
luz más de lo que gastan; 3.773 digieren más de lo que captan de luz; 5.391 pueden
desplazarse; 2.122 digieren y se desplazan. O sea: entre cuerpos al azar los "animales" son
comunes y las "plantas" viables son raras. Pero la mejor digestión apenas cubre el gasto
(digestión/gasto <= 1,2 con encaje perfecto), así que con las leyes de hoy nadie vive de restos.
Hecho: Mundo::nuevo recibe varios fundadores y las leyes; buscar_fundadores elige entre 40.000
genomas (y lo guarda en target/fundadores_<semilla>_v2.txt) uno que vive de la luz, por su
margen real con luz sola, y uno que digiere más del doble de lo que capta y se desplaza. Cada
uno funda su especie. `vivir` lee las leyes F02_LEY_* solo al crear el mundo y las deja
guardadas. Variable F02_UN_FUNDADOR para el control.
Medido (15 años): el comedor (8 células, 2 tejidos) se extingue antes del año 5 en las dos
pruebas: en un mundo recién sembrado casi no hay a quién comer ni restos. Sembrar denso (1.280)
hace que casi todos mueran de sombra el primer año (quedan 61); se dejó en 400.
SIGUIENTE (N1e): (1) materia orgánica inicial ("caldo primordial"): restos al comienzo, tomados
del suelo de forma exacta, para que el que come tenga de qué vivir mientras crecen los que
viven de la luz; (2) COMER_RINDE alrededor de 3.000-4.000 como ley candidata, porque con 1.000
la digestión no cubre el gasto de ningún cuerpo al azar; (3) comprobar en 6 mundos que ambos
linajes persisten 30 años, con eventos x10; (4) margen del arranque contra extinción.

### N1e: caldo primordial, arranque y comedores — avance parcial; el comedor aún se extingue
Hecho (materia exacta, guardar/retomar idéntico, formato versión 6):
- Ley CALDO: al nacer el mundo, un quinto de la materia de cada lugar ya es materia orgánica
  suelta con esa energía. Siembra solo en mar somero (hasta 180 de profundidad).
- Un ser no ataca ni se traga a quien reconoce como de los suyos (herencia::es_propio: ambos
  con proteínas de reconocimiento y coincidencia >= 700). Sin esas proteínas no distingue.
- Mediciones: linaje del segundo ser inicial año a año y sus causas de muerte; en `censo`,
  cuántos cuerpos al azar cubrirían su gasto digiriendo restos.
Medido:
- ARRANQUE: con las leyes por defecto, de 269 sembrados quedan 6 al año 1 (casi extinción). Con
  LUZ_RINDE 1500 hay 2.916 al año 2 y ninguna caída. LA LUZ POR DEFECTO ES DEMASIADO JUSTA.
- Censo: con comer x1 o x2 ningún cuerpo al azar cubre su gasto digiriendo; con x3, 1; con x4,
  10 de 10.211.
- Comedor inicial (leyes LUZ_RINDE 1500, COMER_RINDE 4000, CALDO 60000, RESBALA 10):
  sin reconocimiento de los propios: 820 al año 1 y extinto al año 8; mueren tragados 9.676
  (57%), de hambre 5.715, atacados 1.413: se comían entre ellos.
  con reconocimiento: mundo 36 -> 262, 203, 60, 12, 6, 3, 1, 0 (extinto año 8); mundo 37 ->
  268, 433, 326, 384, 312, 358, 226, 215, 136, 95, 74, 57 (vivo al año 12, bajando). Ahora
  mueren sobre todo de hambre (13.501 y 19.396).
- Con esas leyes, a 20 años: especies nuevas ya al año 10-15, 3 tejidos como máximo, energía
  92% luz.
Leyes candidatas hasta ahora (NO adoptadas como defecto): LUZ_RINDE 1500, COMER_RINDE 4000,
CALDO 60000, RESBALA 10.
SIGUIENTE (N1f): el comedor muere de hambre cuando se acaba el caldo. Medir cuánta energía
entra a restos por día y cuánta se pierde (DESHACE) frente a lo que un comedor necesita;
revisar que quien vive de restos pueda seguirlos; elegir al comedor inicial entre los 10 que
cubren su gasto; adoptar leyes por defecto robustas y repetir en 6 mundos.

### N1f: presupuesto de restos, comedores en las fosas, leyes por defecto nuevas
Presupuesto de restos (12 años, leyes candidatas): entran por muertes 99 M de energía, se
deshacen solos 58 M, se comen 86 M (incluye el caldo), por tragar 24 M; quedan 0,4 M. O sea, los
restos SÍ se comen casi todos, pero los comen miles de seres que además viven de la luz: quien
solo come no puede competir donde hay luz. Su lugar son las fosas oscuras.
Hecho: el segundo ser inicial (el que come) se siembra en lo hondo (más de 350 de profundidad),
en mayor número; mediciones de restos (entró, se deshizo, se comió, cuánto queda en lo hondo).
LEYES POR DEFECTO ADOPTADAS (antes -> ahora, y por qué):
- LUZ_RINDE 1000 -> 1500: con 1000 un mundo recién sembrado caía de 269 a 6 seres en un año.
- COMER_RINDE 1000 -> 4000: con menos, ningún cuerpo al azar cubre su gasto digiriendo.
- CALDO 4000 -> 60000: da de comer a los que comen mientras crecen los que viven de la luz.
Comprobado con las leyes nuevas y eventos x10, 4 mundos a 10 años: ninguno cae al arranque
(2.097 a 4.366 seres al año 1), todos vivos al año 10 (932 a 2.744), materia exacta, guardar
idéntico. OJO: en dos mundos la población baja año a año (3.277 -> 1.782; 2.097 -> 932, este
bajo una glaciación): vigilar en corridas largas.
Linaje del comedor a 10-16 años: mundo 36 persiste y crece (1.301 al año 16) pero pasando a
vivir de la luz; mundo 37 persiste (642) como mixto; mundos 38 y 39 extinto. Nadie se mantiene
viviendo SOLO de comer. Energía total: ~92% de la luz.
SIGUIENTE (N1g): (1) corridas de 150+ años con las leyes nuevas (`vivir` en trozos) vigilando
la baja de población, tamaño, tejidos, especies y el linaje comedor; (2) lote con y sin
conducción en 4 mundos; (3) decidir con datos si se insiste en comedores puros (más mundo
oscuro: fosas más grandes) o se acepta un mundo de mixtos.

### DECISIÓN DE KRISS (30 nov 2026, 22:04): "Hay q lograr corregir todo"
No hay punto de corte: se sigue hasta resolver tamaño/órganos, comedores, nervios, selección
sexual, cuidado de crías visible, parásitos/simbiosis/objetos, visor y chequeo final. No
preguntarle de nuevo si se corta. Kriss dijo que estaba perdido con tantos informes: informar
SOLO en hitos (algo resuelto de verdad o un obstáculo que exija su decisión), en pocas líneas,
con una lista fija de "resuelto / falta". Seguir encadenando trabajo sin esperar respuesta.
Método obligatorio: leyes explícitas + barrido + controles + varias semillas; nada a ojo.

### N1g: ERROR FATAL ENCONTRADO Y CORREGIDO — el mundo se extinguía a los ~570 años
Corrida larga con las leyes nuevas: población 3.041 (año 5) -> 784 (85) -> 111 (165) -> 852
(245) -> 168 (405) -> 16 (485) -> extinción en el año 573. Los últimos seres tenían energía al
tope y una cría concebida que no podían terminar: en su lugar el suelo tenía 7 átomos del
elemento que les faltaba. CAUSA: desde N1b los restos resbalan hacia las fosas con su materia y
nada la devolvía; el mar somero se quedaba sin materia en unos siglos. (Era mío: un transporte
de un solo sentido.)
ARREGLO: ley MEZCLA (20 por mil por día): la materia suelta del suelo se iguala poco a poco
entre lugares vecinos, como las aguas que se mezclan. Exacto, átomo por átomo. Formato v7.
OTRO ERROR CORREGIDO: un mundo guardado sin ningún ser vivo no se podía volver a cargar
("archivo dañado"); ahora carga y se ve extinto.
Herramientas nuevas: historia.csv (una línea cada 5 años: año, seres, adultos, especies,
células x10, luz, digestión, gasto, energía media, desplazados); `mirar` muestra ser por ser
qué le falta para reproducirse; F02_PARAR_ANO para detener `vivir` en un año (pruebas).
Con el arreglo, a 79 años: 8.138 seres (creciendo y estable), 8 especies vivas de 10 en 5
grupos, 5.466 se desplazan, 2.204 viven en tierra, 4 células de promedio (7.164 de 4 a 9),
suelo libre mínimo 377 por mil, sin alerta de materia. Guardar/retomar idéntico.
Más lento con tanta población: ~6.700 años del mundo por día real en esta máquina.
PENDIENTE INMEDIATO: seguir /tmp/largo4 hasta 300+ años (vigilar que no vuelva a decaer),
lote con y sin conducción, y velocidad con 8.000+ seres.

### N1h (en curso): velocidad x2, corrida larga hasta el año 150, nervios sin cambio
Velocidad, mismo resultado (suma de control idéntica): el desarrollo recorre solo la zona donde
hay señal (desarrollar 7,9 s -> 2,7 s en `mundo 6`); el sistema nervioso no reserva memoria en
cada instante; luz y temperatura por lugar se calculan una vez al día. Con 8.000 seres avanza
~12 años por minuto (antes ~6,5). Tiempos por fase al detener `vivir`.
Corrida /tmp/largo4 (leyes por defecto con MEZCLA): año:seres:especies:células x10 ->
25:5699:2:44, 50:8919:5:41, 75:8848:8:45, 100:6950:11:45, 125:8295:11:55, 150:9278:11:54.
Sin alerta de materia. Población estable 7-9 mil; 11 especies; el tamaño medio SUBE de 4,1 a
5,5 células. Falta llegar a 300+ (unos 5 trozos más de 4 minutos).
Lote nervios (20 años): con conducción 19, 17, 18, 20 % llega a adulto; sin conducción 20, 21.
Sigue sin ventaja.

### N1i: HITO — 308 años sin decaer con las leyes nuevas
/tmp/largo4, año:seres:especies:células x10 -> 195:10949:11:55, 220:11226:9:56, 240:11656:9:57,
260:12746:9:54, 280:11275:10:58, 305:6780:7:87. Sin alerta de materia.
Año 308: 7.186 seres, 7 especies vivas de 19, 8 grupos, 8 células de promedio (4.974 seres de
4-9 células y 2.035 de 10 o más; el mayor de la muestra, 81), hasta 3 tejidos, 6.847 se
desplazan, 2.565 en tierra, 126.101 crías de dos padres, 3,2 millones de tragados.
Éxito por tamaño: 4-9 células 1,17 crías por nacido; 10+ 0,86; 1 célula 0,18.
A VIGILAR: entre el año 280 y el 305 la población bajó de 11.275 a 6.780 mientras el tamaño
medio subió de 5,8 a 8,7 (menos seres, más grandes; puede ser normal). Suelo libre mínimo 196
por mil (la materia se va quedando en cuerpos y restos): seguir la corrida a 600+.
Archivo guardado 28 MB; ~9.800 años del mundo por día real en esta máquina con 7.000 seres.
SIGUIENTE: (a) tejidos y órganos (medir células interiores y qué hacen; por qué máximo 3
tejidos); seguir /tmp/largo4 en segundo plano de cada tanda hasta 600 años.

### N2a: tejidos — medido; el desarrollo PUEDE diferenciar, el mundo no lo premia
Medido en el mundo del año 308 (`mirar`, sección TEJIDOS): los adultos de 10+ células tienen
36% de células interiores, 2 tejidos casi todos (962 con 2, 134 con 3), 690 con bolsillo y 34
con cavidad; pero las células de dentro hacen lo mismo que las de fuera (captar luz 397 contra
463), lo que dentro no sirve. Diferencia media entre células de un mismo cuerpo: 17%.
Prueba de laboratorio (`f02 36 tejidos 120`, parte de un cuerpo real de 18 células y selecciona
SOLO por contraste dentro/fuera): contraste 77 -> 956 por mil en 120 generaciones, tejidos de
2 a 4, cuerpos de hasta 216 células. O sea: es alcanzable por mutaciones; falta la ventaja.
Hecho: el costo de vivir se separó en tres leyes (COSTO_CELULA, COSTO_FABRICAR, COSTO_CARA; con
1000 da lo mismo que antes: suma de control idéntica). Formato v8 (lee también v7).
F02_FORZAR_LEYES=1 permite, SOLO en experimentos, imponer leyes a un mundo ya evolucionado.
Experimento desde el año 308, ~95 años más: control (xa) contra fabricar x5 y célula x0,3 (xb).
Encarecer la fabricación NO diferencia los tejidos (dentro sigue captando luz: 342 control,
447 variante). No es cuestión de costo.
De paso, el control llegó al año 390: 5.406 seres, 16 especies vivas, 11,5 células de
promedio, 200 seres con cavidad, sin alerta. La variante al 405: 6.781 seres, 20 especies.
SIGUIENTE (N2b): dar a las células interiores una función que sirva de verdad y solo ahí:
(1) digestión interna: lo tragado se digiere con las células que dan a bolsillos y cavidades
(un intestino rinde mucho más que digerir por fuera) y lo que se puede tragar depende del
tamaño del bolsillo; (2) sostén: crecer hacia arriba exige rigidez debajo (y la altura ya da
luz); (3) reserva que permita pasar inviernos y glaciaciones. Medir cada una con `tejidos` en
el mundo (contraste dentro/fuera) desde /tmp/largo4_308 con F02_FORZAR_LEYES.

### N2b (parte 1): INTESTINO — adoptado; el mundo responde formando bolsillos digestivos
fisiologia: `intestino` = cuánto rompen moléculas las células que dan a un bolsillo o a una
cavidad cerrada; `buche` = huecos de bolsillo y de cavidad. Ley INTESTINO (por mil): lo tragado
rinde (200 + intestino) por mil, con tope 1500, y solo cabe una presa de hasta (1 + 2 x buche)
células. Digerir restos por fuera sigue igual. Formato v9 (lee v7 y v8).
Experimento desde el año 308, 112 años, control (xa) contra INTESTINO 1000 (xc), adultos de
10+ células: intestino medio 239 -> 710; con bolsillo 53% -> 90%; con intestino 58% -> 93%;
buche 0,5 -> 0,9; especies vivas 21 -> 31; digestión media por ser 156 -> 296.
Las células interiores aún hacen casi lo mismo que las exteriores (siguen captando luz).
Arranque con la ley encendida, 2 mundos a 12 años: 4.353 -> 5.934 y 4.508 -> 6.050; materia
exacta. ADOPTADA POR DEFECTO: INTESTINO 0 -> 1000. Guardar/retomar idéntico; determinismo OK.
Control xa (leyes anteriores) al año 480: 6.703 seres, 21 especies vivas, sin alerta.
OJO al escribir comandos: usar `grep "^  año "` (con `grep "año "` se cuelan los hitos).
SIGUIENTE (N2c): sostén (altura exige rigidez debajo) y reserva (tope de energía según tejido
de reserva); seguir xa hasta el año 600 y xc; mirar si las células de dentro se diferencian.

## Falta (en este orden)

9. Buscar el ser inicial: no diseñarlo a mano, sino elegir entre genomas al azar los que resulten
   viables (pocas células, tres o cuatro tipos).
10. Pruebas largas (500 años del mundo, materia exacta, velocidad, mismo resultado en servidor) y
    lanzamiento único.

## Exigencia de Kriss antes del lanzamiento (30 nov 2026)
"Antes de hacer la última publicación y publicar el mundo entero, haz un chequeo completo,
extenso, a morir, de todo y cada una de las partes." La etapa 10 no se da por hecha sin revisar
una por una: química, cuerpos, fisiología, herencia, nervios, planeta, especies, cronista, visor,
materia exacta, selección natural y no Lamarck, mismo resultado en el servidor, las 18 lecciones
de F-01, y todo lo que Kriss pidió. Informarle el resultado del chequeo antes de lanzar.

## Pendientes conocidos
- Los tipos de célula hoy llegan a 3 en genomas al azar; más tipos dependen de que las señales
  interactúen, lo cual debería aparecer con evolución. Verificarlo en la etapa 9.
- La caché de proteínas por gen (para no recalcular al nacer) aún no existe; hará falta para la velocidad.
- Las 18 lecciones de F-01 están listadas en el documento de diseño.

## N2c: 600 AÑOS, SOSTÉN Y RESERVA (2026-12-01)

- **Hito: los dos mundos largos pasaron el año 600 sin ALERTA.** Control (/tmp/xa, leyes viejas): año 635,
  6.253 seres, 27 especies. Con intestino (/tmp/xc): año 625, 5.033 seres, 26 especies. El de antes de la
  ley MEZCLA se extinguía en el 573.
- Corrección: un mundo guardado con versión anterior conserva sus leyes (las nuevas quedan apagadas al cargar).
- Medido antes de cambiar (xc, año 625, cuerpos de 10+): alto medio 4,0; aguante (rigidez) 305; reserva 344,
  que aporta ~170 de un tope de 6.462. No existe tejido rígido ni de reserva. 29% de las muertes son de hambre.
- Leyes nuevas, **apagadas por defecto** (formato versión 10, lee 7–9):
  - SOSTEN: alto que da sombra = min(alto, 2 + aguante/SOSTEN).
  - RESERVA: el tejido de reserva guarda energía aparte (no retrasa crecer ni criar).
- Prueba desde copia de xc (F02_FORZAR_LEYES=1), contra control al año 665:
  - SOSTEN=300 (hasta año 715): aguante 333 → 471 (+40%); forma, tejidos y contraste dentro/fuera sin cambio.
  - RESERVA=8000 (hasta año 705): reserva 361 → 402; energía media sube (7.612 vs 5.241) pero la proporción
    de muertes por hambre no baja (30,5% vs 28,2%).
  - Veredicto: señal débil en sostén, ninguna en reserva. NO se adoptan. Las células de dentro siguen
    haciendo lo mismo que las de fuera (captar luz).
- Verificado: materia exacta, `mundo 6` determinista, `guardar` idéntico byte a byte.
- Lectura: el laboratorio (`tejidos`) logra el contraste en 120 generaciones con selección directa; en el mundo
  la presión es indirecta y débil. Siguiente: medir por qué una célula interior que capta luz no paga
  (¿capta_luz solo cuenta expuestas? sí) y sin embargo se mantiene: costo de fabricar lo inútil demasiado
  bajo frente a la interferencia. Probar ley de "función inútil cuesta" localizada (interior que fabrica
  captación paga y no rinde) con barrido, y mundos de prueba más largos (200+ años por variante).

## N2d (parte 1): POR QUÉ NO HAY TEJIDOS DISTINTOS, Y LEY HOLGURA (2026-12-01)

- Medido (yctl, año 665, cuerpos 10+): costo 737 = células 329 + fabricar 203 + caras 204. Una célula
  interior fabrica 1.706 de función (exterior 2.035). Quitarle la captación de luz inútil ahorra ~1% del
  gasto. Y ninguna función le rinde algo a una célula de dentro salvo digerir (intestino). **Causa: a la
  célula interior no le cuesta ser igual ni gana por ser distinta.** Además la interferencia es suave
  (holgura 2000 frente a ~2000 de función total): ser generalista casi no penaliza.
- Ley nueva HOLGURA (por defecto 2000 = igual que antes; formato versión 11, lee 7–10). Es física del
  desarrollo: NO se puede cambiar en un mundo vivo (los cuerpos dejan de ser viables y la carga se rechaza),
  solo al crear. Los fundadores se buscan con la holgura del mundo (caché aparte).
- Arranque: HOLGURA=600 no arranca (ningún genoma al azar vive de la luz); 900 y 1200 sí.
- En curso: /tmp/h2000 (control desde cero) y /tmp/h900. Año ~120–135: control 9,3 células medias y 17
  especies; h900 3,7 células y 6 especies, 11.696 seres (crece más lento). Falta llegar a 300–400 años y
  comparar con `mirar`.
- Verificado con valores por defecto: `mundo 6` = 7dc757d9… (sin cambio), `guardar` idéntico.

## N2e: HOLGURA 900 contra control, desde cero (2026-12-01)

- /tmp/h2000 (control, año 285): 4.523 seres, 31 especies, 9,8 células medias. Cuerpos 10+: **2,9 tejidos
  medios** (1.332 de 1.447 seres con 3 tejidos), contraste entre células 239‰, interior/exterior en captar
  luz 485/548; en el interior aparece "transporta sustancias" (117). Aguante 561, reserva 730.
  Nota: este mundo nació ya con INTESTINO y va mejor que xc a edad parecida (xc: 2 tejidos, 159‰).
- /tmp/h900 (año 260): 4.304 seres, 16 especies, 9,2 células. 2,8 tejidos, contraste 255‰, interior/exterior
  276/401 (algo más de contraste), pero todo rinde menos, intestino 320 (la mitad), aguante 55, crece más
  lento y con menos especies.
- Veredicto: HOLGURA 900 no da un salto y cuesta diversidad. NO se adopta (queda en 2000).
- Lo que sí se ve: con el tiempo y con intestino desde el origen, los tejidos aumentan solos (2 → 3).
- Siguiente causa a atacar: el 85–90% de la energía viene de la luz; mientras nadie viva de comer, el
  interior no tiene oficio propio. N3 = que comer sea un modo de vida (medir primero: energía por zona
  y profundidad, cuánto rinde un tragado frente a un día de luz, cuántos encuentros hay).

## N3 (parte 1): DE QUÉ VIVEN, Y CUERPOS MÁS RICOS EN ENERGÍA (2026-12-01)

- Orden nueva `f02 36 comer <mundo.f02>`: corre 30 días y dice, por franja de profundidad, cuánta energía
  sale de luz, restos y tragar, y cuántos seres sacan más de la mitad de comer (medición, no se guarda).
- Medido (h2000 año 286; yctl 670; xa 635, sin tendencia con el tiempo): por ser y día, luz 1.000–2.000,
  restos ~30, tragar ~20, gasto 800–1.200. En el mar hondo la luz (385) no paga el gasto (889) y aun así
  comer da solo ~115. Menos del 1% vive de comer. Sí existen genomas con 85% del ingreso tragando, pero
  conservan toda su captación de luz (mixótrofos).
- Cuello: **la comida es pobre.** Un cuerpo guarda 300 por célula y gasta ~80 por célula al día: comerse a
  alguien entero son ~4 días de gasto. No falta química ni encuentros.
- Prueba (ley E_CELULA, ya existente; copia de h2000 con F02_FORZAR_LEYES, ~90–130 años):
  - 300 (control, año 377): 51 de 4.613 comen >50%; 9 tragan >50%; 32 especies; 9,1 células.
  - 900 (año 391): 90 de 3.900; 19 tragan >50%; 25 especies; 8,7 células; hondo: comer 210 vs luz 430.
  - 1800 (año 419): 222 de 3.381 (6,6%); 24 tragan >50%; 15 especies; 6,1 células; hondo: comer 271 vs luz 229
    (**el mar hondo ya vive más de comer que de luz**).
  Señal clara y monótona, con costo en especies y tamaño a 1800 (parte puede ser el golpe del cambio).
- Arranque con 900: bien en 2 semillas (año 12: 5.398 y 11.084 seres).
- En curso, creados desde cero: /tmp/e900 y /tmp/e1800 (año 60). Comparar con /tmp/h2000 al año ~285
  (`comer` y `mirar`) antes de adoptar.
- Verificado por defecto: `mundo 6` 7dc757d9…, `guardar` idéntico.

## N3b: E_CELULA DESDE CERO Y LEY MOVER — DOS RESULTADOS NEGATIVOS (2026-12-01)

- E_CELULA desde cero (misma semilla que el control h2000): a los ~225 años, 900 → 2,7 células medias,
  11 especies, 0 seres que vivan de tragar; 1800 → 2,2 células, 15 especies, 0. Control a esa edad: 9,7
  células y 23 especies. **Cuerpos ricos en energía impiden crecer** (construir cuesta lo que se guarda).
  Lo visto en N3 parte 1 solo valía con cuerpos ya grandes. NO se adopta; queda 300.
- Ley nueva MOVER (costo de moverse, por defecto 1000; formato versión 12, lee 7–11). Probada desde copia
  de h2000 (año 285): ×4 (año 394) → 33 comen >50%, 2 tragan >50%, se desplazan 2.151 (control 4.363);
  ×12 (año 479) → 13 y 2, se desplazan 868, cuerpos 6,3. **Encarecer el movimiento no crea cazadores:
  solo deja de moverse la gente.** NO se adopta.
- Estado real de "vivir de comer": ~1% de los seres saca más de la mitad de comer; existen genomas con
  85% del ingreso tragando, pero conservan la captación de luz (mixótrofos). Cuenta gruesa: un cuerpo
  guarda ~800 por célula (300 + reserva) y gasta ~16.000 por célula en su vida: eficiencia ~5%, así que
  un 1–5% de comedores es lo que la energía permite. Subir eso exige cambiar el balance entero, no una ley.
- Verificado por defecto: `mundo 6` 7dc757d9…, `guardar` idéntico.

## N4 (parte 1): SENTIR Y DECIDIR SÍ DA VENTAJA (2026-12-01)

- Las pruebas anteriores solo apagaban el tejido conductor. Ahora, banderas de prueba en `vivir` (no se
  guardan): F02_CIEGO=1 (actúan pero todos los sentidos valen cero) y F02_SIN_CONDUCTA=1 (nadie actúa).
- Desde copia de h2000 (año 285), mismos años que el control c0:
  - control, año 375: 4.776 seres, 32 especies, 9,9 células, energía media 4.363, se desplazan 4.363.
  - ciegos, año 375: 3.016 seres (−37%), 21 especies (14 al año 410), 11,2 células, se desplazan 2.386.
  - inmóviles, año 375: 5.246 seres, 23 especies, 8,0 células, energía media 1.846 (menos de la mitad).
- Confirmado en otro mundo (copia de yctl, año 665 → ~715–755): control 4.139 seres y 25 especies;
  ciegos 2.434 (−41%) y 16 especies.
- **Conclusión: percibir y moverse según lo percibido vale ~40% de la población y un tercio de las
  especies.** Lo que sigue sin demostrarse es la ventaja del tejido conductor (nervio rápido) frente a la
  señal química lenta, y que aprender sirva.
- Verificado por defecto: `mundo 6` 7dc757d9…, `guardar` idéntico.

## N5 (parte 1): CRIANZA, PAREJA Y APRENDIZAJE, APAGANDO CADA UNA (2026-12-01)

Banderas de prueba ahora también en `vivir`: F02_SIN_PREFERENCIA, F02_CRIANZA=<milésimas>, F02_SIN_APRENDER.
Desde copia de h2000 (año 285); control c0: año 330 → 4.644 seres, 30 especies; 375 → 4.776, 32, 9,9 células.

- **Crianza (inversión en la cría) SÍ sirve.** Forzada al mínimo (cría de 1 célula): en cuerpos de 10+ las
  crías que llegan a adultas bajan de 22% a 11% (mundo h2000) y de 25% a 5% (mundo yctl, año 665→690).
  A cambio nacen muchas más y el mundo se llena de seres más chicos (10.839 seres, 7,2 células): es el
  dilema muchas-baratas contra pocas-cuidadas, y el mundo eligió solo las cuidadas.
- **Elegir pareja NO cambia nada medible** (año 360: 5.160 seres, 29 especies, 9,9 células; llegan a adultos
  igual). Dato de fondo: solo ~2% de los nacimientos son de dos padres (99.530 de 5.075.055): el sexo es
  raro, así que la selección sexual casi no tiene dónde actuar.
- **Aprender NO cambia nada medible** (año 365: 4.822 seres, 30 especies, 9,9 células).
- Verificado por defecto: `mundo 6` 7dc757d9…, `guardar` idéntico.
- Siguiente: por qué el sexo es raro (¿las propágulas casi nunca se encuentran?, ¿`cruzables` exige
  demasiada homología?, ¿reproducirse solo es siempre más barato?). Medir: propágulas sueltas por día,
  encuentros, fusiones rechazadas por cada causa. Luego ver si con sexo frecuente la preferencia importa.

## N5b: EL SEXO NO ES RARO (corrección) Y HAY SELECCIÓN SEXUAL SOBRE LAS SEÑALES (2026-12-01)

- **Corrección de N5:** el "2% de dos padres" contaba solo la vía menor (dos crías recién soltadas que se
  funden). La vía principal es tomar células reproductoras de un adulto vecino al concebir (`apareados`).
  Medido con `comer` (30 días): c0 → 3.649 nacidos, 3.081 concebidos con otro (84%), 92 por fusión;
  y2ctl → 3.020 nacidos, 2.690 con otro (89%). El 90% de los adultos está soltando células reproductoras.
  Pendiente: mostrar las dos vías en la bitácora.
- Elegir es real: 3,6 candidatos por elección; en el 81% las notas (sensibilidad propia × señal ajena) difieren.
- Efecto de la preferencia sobre las señales (señal media que emiten los adultos, 4 canales):
  - mundo h2000, 75 años: con preferencia [189, 53, 50, 37]; pareja al azar [165, 58, 25, 19].
  - mundo yctl (partida año 670: [207, 17, 57, 28]): con preferencia, año 753 [258, 22, 44, 24]; al azar,
    año 740 [152, 20, 45, 18].
  **La señal principal sube con preferencia y decae sin ella (−13% y −41% frente al control).** Eso es
  selección sexual actuando sobre señales; no cambia población ni especies en 75–90 años.
- Verificado por defecto: `mundo 6` 7dc757d9…, `guardar` idéntico.

## N6: PARÁSITOS (ley CHUPAR, adoptada) (2026-12-01)

- Bitácora y visor: ya muestran las dos vías de sexo con nombre claro (concebidos con células de otro
  adulto; fusión de dos crías).
- Inventario de interacciones que existían: tragar, atacar (toxina/pinchos), veneno al ser tragado, sombra,
  olor y presión, pegarse (solo para fundir crías), crianza. **No existía** ninguna vía para vivir de otro
  sin matarlo, ni simbiosis, ni objetos (lo único que queda en el mundo son restos).
- Ley nueva CHUPAR (formato versión 13, lee 7–12; mundos viejos quedan en 0): un ser con canales en su
  superficie (función 35) le saca energía a un cuerpo vivo MÁS GRANDE del mismo lugar, sin matarlo; lo
  frenan la coraza y el reconocimiento de lo ajeno (función 32) del anfitrión; nunca a los suyos; máximo un
  décimo de la energía del anfitrión por vez. La energía pasa de uno a otro (no se crea). Sin etiquetas:
  el resultado sale de los fenotipos.
- Prueba desde copia de h2000 (año 285 → 350), control c0 al año 330: 4.644 seres, 30 especies:
  - CHUPAR=1000: 4.544 seres, 29 especies; 0 seres viven >50% de chupar; 195 sacan >10%.
  - CHUPAR=3000: 4.887 seres, 31 especies; **32 seres viven más de la mitad de chupar a otros**; 877 sacan
    >10%; 11,8 M de energía pasada en 30 días (~80 por ser y día). Sin daño al mundo.
- Arranque con 3000: bien en 2 semillas, materia exacta. **Adoptada por defecto CHUPAR=3000.**
- Nuevo md5 de `mundo 6` por defecto: 87ac5c84… (antes 7dc757d9…). `guardar` idéntico, materia exacta.
- Falta en este tema: ver si los parásitos persisten y se especializan a largo plazo y si los anfitriones
  responden (más defensa); simbiosis y objetos siguen sin existir.

## N7: OBJETOS (ley CONCHA, adoptada) Y PARÁSITOS A LARGO PLAZO (2026-12-01)

- Ley nueva CONCHA (formato versión 14, lee 7–13; mundos viejos quedan en 0): la parte rígida de un cuerpo
  muerto (hasta 4/5 si todo él es rígido, según su aguante) no va a restos: queda en el lugar como concha,
  con su materia (cuenta en `materia()`), y se deshace al suelo diez veces más lento. Efecto físico: refugio.
  Con CONCHA unidades de concha en un lugar, la mitad de las presas escapa de ser tragada.
- Escala medida: un adulto tiene ~950.000 de materia; con la rigidez de hoy quedan ~800.000 de concha por lugar.
- Prueba desde copia de h2000 (285 → 375, CHUPAR apagado para comparar con c0): CONCHA=2.000.000 → conchas
  en los 1.152 lugares; tragados en 30 días 1.470 contra 2.204 del control (−33%); 5.185 seres (control
  4.776), 34 especies (32), 9,1 células (9,9). La rigidez aún no responde (640 vs 620): la concha es un bien
  común, no premia al que la deja.
- Arranque con CONCHA=2.000.000: bien en 2 semillas, materia exacta. **Adoptada por defecto.**
- Nuevo md5 de `mundo 6` por defecto: ed3ef011… (antes 87ac5c84…). `guardar` idéntico, materia exacta.
- Parásitos a largo plazo: /tmp/ref (desde cero con CHUPAR=3000, sin concha), año 150: 5.024 seres, 7 especies,
  6,8 células; **98 seres viven >50% de chupar (2%)** y 1.349 sacan >10%; 19 viven >50% de tragar.
  Persisten y crecen. Ojo: 7 especies al año 150 es menos que h2000 a esa edad (17–19): vigilar si CHUPAR
  frena la especiación (repetir con el mundo de referencia nuevo).
- SIMBIOSIS: no implementada. Diseño: exige emparejamiento persistente (quién va pegado a quién), o sea un
  campo nuevo por ser (id del anfitrión) que sobreviva a muertes y reordenamientos, mover al huésped con
  el anfitrión, y reglas de intercambio. Costo: formato nuevo, ~150 líneas y riesgo en determinismo/guardado.
  Alternativa sin estado ya presente: CHUPAR con signo (el chico cede en vez de sacar) no tiene quién la
  seleccione sin beneficio a cambio. Queda como pendiente declarado, no a medias.
- Siguiente: crear /tmp/ref2 desde cero con TODAS las leyes por defecto de hoy (v14) y llevarlo a 300+.

## N8: VISOR CON PERILLAS, CAPAS, HISTORIA Y APP; CERROJO (2026-12-01)

- visor-f02/ (sin publicar): pestaña "Perillas" (valores actuales, qué hace cada una, texto listo para
  perillas.txt con botón Copiar; dice claro que el visor no las cambia), capas del mapa (seres, luz,
  conchas), gráfico "La marcha del mundo" desde historia.csv, aviso "sin conexión; se muestra lo último"
  sin vaciar la pantalla, manifest.json + sw.js + icono.svg para instalar como app. Probado con servidor
  local y navegador de prueba a tamaño de teléfono: todo carga, sin errores de script.
- servicio: mapa.json lleva `concha` (0–9 por lugar), estado.json lleva `con_otro` (concebidos con otro
  adulto); `vivir` acepta F02_SEMILLA_MUNDO al crear (pruebas).
- **Error mío detectado y cerrado:** lancé dos procesos `vivir` sobre la misma carpeta (ref2/ref3) y los
  mundos quedaron inservibles. Ahora `vivir` pone un `cerrojo` con el número de proceso y un segundo
  proceso sobre la misma carpeta se niega a arrancar (probado); si el proceso dueño ya no existe, el
  cerrojo viejo no estorba. Importa para el servidor real.
- Mundos de referencia recreados limpios con leyes v14: /tmp/ref2 (semilla 36) y /tmp/ref3 (semilla 2).
  Año 40: 6.912 seres/6 especies y 6.711/3. Seguir hasta 300 y comparar especies con h2000 (17 al año 135,
  31 al 285) para resolver la sospecha de que CHUPAR frena la especiación.
- Verificado: `mundo 6` ed3ef011… (sin cambio), `guardar` idéntico.

## N9: REFERENCIAS Y LISTA DE CONSTANTES (2026-12-01)

- Nuevo documento `f02/CONSTANTES.md`: todas las constantes que no son ley, por tema, con origen (medida /
  diseño / a ojo) y riesgo; y las 10 de mayor riesgo para barrer en el chequeo final. No se cambió ninguna.
- Mundos desde cero, misma química, a edad parecida (seres / especies / células medias):
  - h2000 (sin CHUPAR ni CONCHA), año 135: 5.235 / 17 / 9,3
  - ref5 (CONCHA, CHUPAR=0), año 135: 9.359 / 16 / 5,6
  - ref4 (CONCHA, CHUPAR=1500), año 145: 10.748 / 10 / 2,7
  - ref2 (CONCHA, CHUPAR=3000 = por defecto), año 150: 6.705 / 17 / 4,9
  - ref3 (por defecto, otra semilla de mundo), año 125: 11.415 / 13 / 2,4
  - ref (CHUPAR=3000 sin CONCHA), año 150: 5.024 / 7 / 6,8
- Lectura honesta: el orden no es monótono (1500 sale peor que 3000), así que **la diferencia entre
  corridas es más grande que el efecto de las leyes**. No hay evidencia de que CHUPAR frene las especies
  (ref2 tiene 17 como h2000). Sí hay una señal a vigilar: todos los mundos con CONCHA crecen de tamaño más
  lento que h2000 (5,6 / 4,9 / 2,7 / 2,4 contra 9,3). Puede ser azar (h2000 es una sola corrida) o que el
  refugio quita presión para ser grande (ser grande protegía de ser tragado).
- Falta para decidir: réplicas. Protocolo propuesto: 3 semillas de mundo × {CONCHA 0, CONCHA 2M} hasta el
  año 150, mirando células medias y especies; son ~36 tandas de 5 min. Mientras tanto se dejan los valores.
- `mundo 6` por defecto sigue en ed3ef011… (no se tocó la simulación).

## N10: RÉPLICAS DE CONCHA — LA DIFERENCIA ERA AZAR (2026-12-01)

Pares desde cero, misma semilla de mundo, CHUPAR por defecto; A = CONCHA 0, B = CONCHA 2.000.000.
(seres / especies / células medias)
- Semilla 3, año 90: A 14.225 / 12 / 2,9 — B 5.572 / 15 / 4,5. (B al año 120: 5.868 / 11 / 4,3; al 185: 5,8 células.)
- Semilla 4, año 120: A 6.449 / 5 / 2,9 — B 10.105 / 19 / 2,8.
- Resultado: en ningún par la concha da cuerpos más chicos (uno más grandes, uno igual) y en los dos da
  más especies. **CONCHA se queda como está.** La ventaja de h2000 en tamaño era de esa corrida.
- Dato útil para el chequeo final: el momento en que los cuerpos empiezan a crecer varía mucho entre
  mundos (a los 120 años, entre 2,8 y 9 células). Para juzgar una ley por tamaño hacen falta pares con la
  misma semilla, nunca corridas sueltas.

## CHEQUEO FINAL — PARTE 1: MECÁNICA (2026-12-01, leyes por defecto v14)

1. Compila sin avisos — **PASA** (0 warnings).
2. Determinismo: `mundo 6` dos veces en paralelo, md5 iguales (ed3ef011…) — **PASA**.
3. Guardar y retomar idéntico byte a byte; archivo dañado en 1 bit y archivo cortado se rechazan — **PASA**.
4. Materia exacta año por año, con conchas, en 5 semillas de mundo (36, 1, 2, 7, 8) — **PASA**.
5. Energía: revisadas todas las líneas que suman o restan energía. Entra solo por la luz (y la del caldo y
   los fundadores al crear). Comer restos, tragar y chupar son traspasos con tope en lo que hay. Salidas
   declaradas: gasto, tope de energía, daño de ataque, veneno, restos que se deshacen. — **PASA con nota:**
   si un ser muere con energía negativa esa deuda se borra (creación mínima, acotada por un día de gasto).
6. Servicio:
   - corte brusco (`kill -9`) 6 veces y retomar: nunca se corrompe; se pierde a lo más el tramo desde el
     último guardado (guarda cada 300 s) — **PASA**.
   - archivo principal dañado → usa el respaldo y sigue — **PASA**.
   - principal y respaldo dañados → ALERTA.txt, se detiene, NO crea mundo nuevo, no pisa el archivo — **PASA**.
   - cerrojo: segundo proceso sobre la misma carpeta se niega — **FALLABA en un caso, ARREGLADO**: un proceso
     muerto sin recoger (zombi) seguía contando como vivo y el mundo no arrancaba tras un corte. Ahora se
     mira la línea de órdenes del proceso (tiene que ser un `vivir`). Probado 3 veces: se niega con otro
     vivo y arranca al instante tras matar al dueño.
   - perillas.txt: luz 1000→800 aplicada; acto meteorito hecho una sola vez (475 muertos) y escrito en la
     crónica como ACTO DE KRISS; línea mala avisada en perillas_avisos.txt sin detener — **PASA**.
   - F02_LEY_* al retomar un mundo existente se ignoran (CHUPAR siguió activo) — **PASA**.
7. Compatibilidad: mundos guardados v7/v8 (xa) y v9 (xc) cargan y conservan sus leyes (sin chupar ni
   conchas) — **PASA**.
8. Exportes: estado, mapa, cuerpos y árbol son JSON válidos; visor, service worker y manifest sin errores
   de sintaxis — **PASA**.
9. Rendimiento en esta máquina (2 procesos en paralelo): ~9 años/min al año 20, ~7 al 150, ~10 al 375 y al
   750. Memoria máxima: 254 MB (mundo joven), 312 MB (año 375), 288 MB (año 790): no crece con la edad.
   **PASA aquí; SIN MEDIR en el servidor** (e2-micro: 1 GB compartido con F-01 y CPU más lenta). Es la
   única prueba de mecánica que falta y necesita el sí de Kriss.

Recuento parte 1: 9 grupos, todos pasan; 1 falla encontrada y arreglada (cerrojo con zombi); 1 nota
(deuda de energía al morir); 1 pendiente externo (medir en el servidor).

## CHEQUEO FINAL — PARTE 2: BIOLOGÍA (2026-12-01, leyes por defecto v14)

Mundos desde cero: /tmp/ref2 (semilla 36, año 290: 8.436 seres, 31 especies vivas de 63, 9 grupos, 4,0
células) y /tmp/kB_3 (semilla 3, año 410: 4.312 seres, 21 de 89, 17 grupos, 7,1 células). Sin ALERTA.

1. Especies nuevas sin reglas — PASA.
2. Variedad de formas — PARCIAL (7 formas generales; tamaños 1 a ~25 células).
3. Tejidos y órganos — PARCIAL: cuerpos 10+ con 2,1–2,2 tejidos, contraste 129–164‰; intestino en 84–94%
   (medio 1.055–1.762). Interior sigue captando luz (377/496 y 627/908). Tejidos distintos: NO.
4. De qué viven — FALLA para "vivir de comer": >50% de comer 25 de 4.186 y 43 de 8.383; de tragar 0 y 7.
5. Sexo y elección — PASA: concebidos con otro 2.004 de 2.887 (69%) y 2.476 de 3.739 (66%); 2,3–2,7
   candidatos; notas distintas en 62–68% de las elecciones.
6. Crianza — PASA (N5): llegan a adultos 22–26% en 4-9 células; en 10+ 22% (kB_3) y 6% (ref2, pocos casos).
7. Movimiento y sentidos — PASA: se desplazan 4.223 de 4.312 (kB_3). Ciegos desde copia de kB_3: año 440
   3.341 contra 4.316 (−23%), especies 15 contra 21; año 450 3.389 contra 4.204 (−19%).
8. Conchas y parásitos — PASA: conchas en los 1.152 lugares; viven >50% de chupar 85 (2%) y 485 (6%).
9. Estabilidad — PASA.
10. Nombres y dibujos — PASA (arbol.json con nombres y descripción; cuerpos.json 61 cuerpos).
- Sensibilidad: LUZ_RINDE 1200 y 1800 (±20%), semilla 1, año 12: 3.784 y 5.578 seres. El arranque aguanta.
- Informe nuevo escrito en el Proyecto: "claude/F-02 informe de chequeo.md".

Pendientes declarados: tejidos interiores distintos; vivir de comer; nervio rápido y aprendizaje;
simbiosis; medición en el servidor (necesita el sí de Kriss); barrer el resto de CONSTANTES.md.

## N13 (parte 1): EL TEJIDO CONDUCTOR SÍ IMPORTA (2026-12-01)

- Medido con `comer` (línea "nervios"): seres con células conductoras y conexiones rápidas: kB_3 2.572 y
  2.558 de 4.284; ref2 5.830 y 4.270 de 8.483; c0 4.644 y 4.633 de 4.726. El tejido conductor es común.
- Bandera F02_SIN_CONDUCCION=1 ahora también en `vivir` (al cargar así, el estado nervioso parte de cero).
- Pares desde copia (control / sin conducción; seres, especies, se desplazan):
  - h2000, año 330: 4.644 / 30 / 4.231 contra 2.622 / 14 / 2.145 (−44% de seres, la mitad de especies).
  - kB_3, año 450: 4.204 / 21 / 3.768 contra 3.824 / 28 / 3.123 (−9% de seres, especies no bajan).
- Lectura: en el mundo donde casi todos tienen nervio rápido, quitarlo es grave; donde lo tiene el 60%,
  el efecto es chico. Falta separar "velocidad" de "tener conexión" (la bandera quita la vía rápida, no
  la vuelve lenta) y repetir con más tandas. Preliminar pero a favor.
- Pendiente de esta tarea: verificar `mundo 6` md5 y `guardar` tras el cambio en la carga.

## N13b: EL NERVIO RÁPIDO DA VENTAJA (2026-12-01)

- Verificado tras el cambio en la carga: `mundo 6` ed3ef011… y `guardar` idéntico.
- Bandera nueva de prueba F02_CONDUCCION_LENTA=1: el tejido conductor conserva alcance y fuerza, pero su
  señal llega al instante siguiente, como la química. Separa "velocidad" de "tener la conexión".
- Pares desde copia del mismo mundo (seres / especies / se desplazan):
  - h2000 → control c0, año 375: 4.776 / 32 / 4.363.
    sin conducción: 3.537 / 21 / 2.821 (−26% seres, −34% especies; en el año 330 era −44%).
    conducción lenta: 330 → 4.638 / 27 (casi igual); 375 → 3.714 / 18 / 3.308 (−22% seres, −44% especies).
  - ref2, año 310: control 7.906 / 38; sin conducción 5.391 / 36 (−32% seres).
  - kB_3, año 450: control 4.204 / 21; sin conducción 3.824 / 28 (−9% seres).
- Veredicto: **quitar el tejido conductor cuesta entre 9% y 44% de la población en tres mundos.** Hacerlo
  lento sin quitarlo termina costando casi lo mismo a los 90 años: lo que vale es la velocidad.
  Nervio rápido pasa a PASA. Aprendizaje sigue sin ventaja.

## N14: LEY REPARTO (transporte interno) — NO DA TEJIDOS DISTINTOS (2026-12-01)

- Medido (cuerpos 10+): células a distancia de reparto 0 / 1-3 (llegan por transporte) / 4-7 / 8+:
  kB_3 776 / 217 / 5 / 0 ‰ (el transporte ya es común dentro y fuera, ~140 en ambos);
  ref2 753 / 17 / 219 / 10 ‰ (el interior casi no transporta). Las células interiores ya no captan luz
  útil (solo cuentan las expuestas); lo que aportan es empuje, reserva, rigidez, nervio y anclaje.
- Ley nueva REPARTO (formato v15, lee 7–14; por defecto 0 = como antes): lo que aporta una célula de
  dentro se multiplica por R/(R + distancia); cada paso cuesta 4, o 1 con transporte.
- Prueba desde copia de ref2 (año 325):
  - REPARTO=2: a los 30 años, interior con transporte 14→72‰, tejidos 2,06→2,28, contraste 137→156‰
    (señal), pero a los 70 años se esfumó (22‰ contra 10; tejidos 2,06 contra 2,03; contraste 158 contra
    160) y quedaron 20 especies contra 26.
  - REPARTO=4: sin efecto.
- Veredicto: **no se adopta**. Cuarta ley probada para tejidos distintos sin éxito (sostén, reserva,
  holgura, reparto). Lectura: la célula interior que capta luz no paga por ello porque fabricar pesa
  poco en el costo (N2d), y ninguna de estas leyes cambia eso. Lo único que funcionó fue el intestino,
  que da un beneficio grande y directo. Próximo intento posible: que fabricar una función que la célula no
  puede usar cueste de verdad (costo de fabricar por célula interior con captación de luz), barrido.
- `mundo 6` por defecto sigue en ed3ef011….

## N15: LEY INUTIL — EFECTO MÍNIMO, NO SE ADOPTA (2026-12-01)

- Ley nueva INUTIL (formato v16, lee 7–15; por defecto 0): a una célula de dentro le cuesta más fabricar
  maquinaria que solo sirve en la superficie (luz, sentidos, toxina, canales, pigmentos).
- Prueba desde copia de ref2 (año 405), comparada con el control a ~485–520 (cuerpos 10+):
  captación de luz interior/exterior: control 525/865 (0,61); INUTIL 2000 470/839 (0,56);
  INUTIL 5000 508/843 (0,60). Contraste entre células 168 → 180 y 182‰. Tejidos 2,0 en los tres.
  Especies: control 22; 2000 → 12; 5000 → 24.
- Veredicto: efecto en la dirección buscada pero chico e inestable. **No se adopta.** Quinta ley
  probada para tejidos distintos. Conclusión de fondo: el límite no está en el costo sino en el
  desarrollo; en el laboratorio (`tejidos`, con selección directa) el contraste sí sube de 77 a 956‰,
  así que se puede, pero en el mundo la presión es demasiado indirecta. Queda como pendiente declarado.
- Servidor: la prueba no corrió en la primera pasada: con F-01 andando había 389 MB libres de 964
  (F-01 usa 132 MB; el resto es sistema y otros servicios). Se ajustó a tope 320 MB y umbral 340 MB
  libres, y sin tope de memoria no corre. **Dato para el lanzamiento: F-02 (250–310 MB) cabe junto a
  F-01, pero casi sin margen.**
- `mundo 6` por defecto sigue en ed3ef011….

## N16: MENOS MEMORIA, MISMO MUNDO (2026-12-01)

- Orden nueva `f02 36 memoria <mundo.f02>`: qué ocupa cada parte. Mundo de 410 años (kB_3), antes:
  208 MB al cargar, 231 tras un año. ADN de genomas vivos 46 MB; el mapa de genomas guardaba **otra copia
  entera de cada ADN** como llave (~47 MB); fichas de genomas sin seres conservaban cuerpo y nervios (25 MB);
  memoria de plegado 10 MB; nervios por ser 3 MB.
- Cambios: el mapa de genomas usa una huella de 64 bits (con lista y comparación del ADN si dos chocan);
  las fichas libres sueltan cuerpo, nervios y superficie (nadie las lee hasta reusarse).
- Resultado: 134 MB al cargar, 157 tras un año; `vivir` en ese mundo, pico 157 MB (antes 288–312).
  Mundo recién creado: pico 188 MB (antes 254). Velocidad igual (mismo año y mismos números que el motor
  anterior en 180 s, en paralelo). `mundo 6` ed3ef011…, `guardar` idéntico, materia exacta.
- Servidor: la pasada de las 13:02 UTC usó aún el guion viejo (umbral 450) y no corrió con 392 MB libres;
  la de las 13:32 usa umbral 340 y tope 320 (con el motor anterior, pico ~254): debería correr.

## N17: APRENDIZAJE — SE USA MUCHO, SIRVE POCO (2026-12-01)

- Medido con `comer` (línea "aprender"): tienen nodos que aprenden 2.013 de 4.284 (kB_3) y 2.943 de 4.029
  (ref2). En seres de más de 50 días, lo aprendido equivale a 16% y 41% de los pesos heredados. O sea:
  aprenden bastante, pero lo que aprenden no les da ventaja (N5: apagarlo no cambiaba nada).
- Error mío corregido: con F02_FORZAR_LEYES, las marcas de prueba (ciego, sin aprender, sin preferencia,
  crianza) se perdían porque el mundo se rearma al cambiar leyes. Ahora se ponen después. Las pruebas de
  N4–N5 no usaban FORZAR, así que siguen valiendo; la primera corrida de esta prueba salió repetida por
  ese error y se rehízo.
- Ley nueva PARCHES (formato v17, lee 7–16; por defecto 0): nubes en bloques de 6×6 lugares que cambian
  la luz ±PARCHES‰ cada 20 días, sin regla heredable.
- Par desde copia de kB_3 (año 410), los dos con PARCHES=600; seres / especies:
  con aprendizaje 470 → 4.612 / 18; 490 → 4.407 / 17; 500 → 4.779 / 17.
  sin aprendizaje 470 → 4.050 / 20; 490 → 3.777 / 23; 500 → 4.703 / 25.
  Con nubes, aprender da entre 2% y 14% más seres, pero menos especies. Señal débil, no concluyente.
- No se adopta PARCHES. El aprendizaje queda como PARCIAL: existe y se usa, ventaja chica solo en un
  ambiente cambiante. `mundo 6` por defecto sigue en ed3ef011….

## SERVIDOR: MEDICIÓN (2026-12-01, autorizada por Kriss)

- 14:33 UTC, guion corregido y motor de menos memoria. F-01 siguió "active" antes y después (124 y 98 MB).
  Libres: 402 MB de 964. Pico de F-02: **163 MB** (cabe).
- Velocidad: con prioridad mínima y F-01 andando, `mundo 6` llegó solo al año 3 en 7 minutos (aquí 35 s
  los 6 años) y `vivir` avanzó 216 días en 5 minutos: **~0,4 años por minuto, unas 20 veces más lento que
  aquí** (~600 años por día real). La máquina gratis tiene CPU compartida y F-01 usa parte.
- Mundo idéntico: sin comprobar (no terminó). Se repite solo con `mundo 2` (huella esperada 28916a56…)
  en la pasada de ~15:32 UTC; informe en f02prueba_huella.txt.
- 15:34 UTC: **mundo idéntico en el servidor**: huella de `mundo 2` 28916a56… igual a la de aquí, materia
  exacta. Tardó 274 s (aquí 9 s): con prioridad mínima y F-01 andando, ~30 veces más lento.
  F-01 siguió "active" (125 → 123 MB). Prueba retirada del repo (actualizar.sh vuelve a como estaba).
- Kriss (1-dic): al lanzar F-02 se elimina F-01 (se archiva con su crónica); está dispuesto a esperar
  semanas o meses. Consecuencia: el mundo correrá decenas de miles de años, muy por encima de lo probado
  (~800). Antes de lanzar: un mundo aquí a 3.000–4.000 años vigilando extinción, materia, memoria, tamaño
  del archivo y de bitácora/árbol.

## MUNDO LARGO (empezado 2026-12-01, /tmp/largo, semilla 36, leyes por defecto)

- Año 517: 3.844 seres, 21 especies vivas (113 en total), 5 células medias. Archivos exportados chicos
  (árbol 27 KB, bitácora 41 KB). **Pero el guardado pesaba 42 MB y la memoria llegó a 337 MB**, contra
  16 MB y ~160 MB en un mundo de 410 años. Causa medida (`memoria`): los genomas crecen con los años
  (ADN medio ~20.000 bases, antes ~7.500; tope 60.000) y estaban en memoria a una base por byte (125 MB).
  Y cada especie que alguna vez existió guardaba su genoma y su cuerpo de referencia para siempre
  (133 especies al año 606; en meses serían decenas de miles: cientos de MB). **En un servidor de 1 GB,
  semanas de mundo habrían terminado sin memoria.**
- Arreglos (sin cambiar el mundo: `mundo 6` sigue en ed3ef011…, `guardar` idéntico, mundos v7–v17 cargan):
  - ADN empacado en memoria, cuatro bases por byte (tipo `Adn`); al cargar se lee ya empacado.
  - Una especie sin seres y sin ningún genoma vivo que la lleve no puede volver (la especie de una cría
    sale de la ficha de su padre): se suelta su genoma y cuerpo de referencia. Formato v18 guarda los
    tejidos de cada especie para que el árbol de la vida los siga mostrando.
  - Resultado en el mundo del año 529: 245 → 150 MB al cargar. Peor caso con todos los genomas al tope:
    ~90 MB de ADN. `mundo 6` además corre más rápido (23 s; antes ~35).
- Retomado en el año ~606 con el motor nuevo; sigue.
- **Año 1.002** (motor nuevo desde el 606): 5.447 seres, 27 especies vivas de 218, 41 grupos, 5 células
  medias, 3.888 se desplazan, 2.099 en tierra. Sin ALERTA. Pico de memoria 224–229 MB (el guardado arma
  el archivo entero en memoria). Archivo 37 MB; árbol 53 KB, bitácora 65 KB: crecen poco.
  Biología: parásitos en alza (765 seres viven >50% de chupar, 14%; 2.569 sacan >10%); sexo con otro
  adulto 35% de los nacimientos (bajó desde 66–89%); casi nadie vive de comer (13); nervio rápido en
  81%; lo aprendido llega a 64% de lo heredado; cuerpos 10+ con 2 tejidos, intestino en 80%; interior
  aún capta luz (541 contra 785 fuera). Velocidad aquí con un proceso: ~8–9 años por minuto.
- Año ~1.321: el entorno de trabajo se reinició y mató el proceso; al retomar, el cerrojo del proceso
  muerto no estorbó y el mundo siguió del último guardado (prueba real de corte).
- **Año 1.581**: 4.587 seres, 35 especies vivas de 379, 8 células medias (subiendo). Pico de memoria
  187 MB (baja: especies extintas sueltan su genoma), archivo 28 MB (bajó de 37), árbol 98 KB,
  bitácora 103 KB. Sin ALERTA.
- **Año ~2.120**: 3.460 seres, 30 especies vivas de 527, **134 grupos mayores** (41 en el año 1.000),
  9 células medias (5 en el año 1.000). La baja de población (de ~5.000 a ~3.400 desde el año 1.500) es
  por cuerpos más grandes: la materia de un adulto medio pasó de 0,66 a 1,09 millones de átomos; la masa
  viva total se mantiene. Cuerpos 10+: 504 adultos (285 en el 1.000), cavidad en 205, bolsillo en 397,
  intestino en 83%, 2 tejidos, contraste 148‰, 16‰ de células asfixiadas (antes 0: cuerpos ya gruesos).
  Nervios: tejido conductor en casi todos (3.150 de 3.158), 78 conexiones medias (34 en el 1.000).
  Parásitos 362 (11%). Sexo con otro adulto 49%. Vivir de comer sigue en ~0,5%. Sin ALERTA.
- **Año ~3.000 (meta cumplida)**: 3.953–4.171 seres, 27–29 especies vivas de 731, **193 grupos
  mayores**, 10 células medias, 3.526 se desplazan, 2.583 en tierra. Población estable en ~3.500–4.500
  desde el año 1.800. Pico de memoria 177 MB (bajando con el tiempo), archivo 26 MB, árbol 193 KB,
  bitácora 186 KB (crecen ~65 KB cada 1.000 años: en 100.000 años serían ~6 MB; aceptable, revisar si
  el visor los carga lento). Sin ALERTA, materia exacta en cada guardado. Velocidad ~8–9 años/min.
  Biología: cuerpos 10+ = 658 adultos (antes 285 en el 1.000), cavidad en 53%, bolsillo en 80%, intestino
  en 83%; 27‰ de células asfixiadas. Nervios: conductor en 97%, 110 conexiones medias (34 → 78 → 110).
  Lo aprendido llega a 1,2 veces lo heredado. Parásitos 12%. Sexo con otro adulto 59%. Vivir de comer
  sigue en ~0,3%. **Primer indicio de tejido interior distinto:** dentro de los cuerpos grandes, aguantar
  el frío pesa más que fuera (320 contra 281); el grupo Plocheca (año 2.990) tiene "tejido interior de
  aguanta el frío" y tejido exterior de captar luz. Captar luz sigue presente dentro (605 contra 828).

## N18: VIVIR DE COMER — LUZ MÁS DISPUTADA O MENOS RENDIDORA (2026-12-01, pedido de Kriss: "Dejalo perfecto")

Tres mundos desde cero, semilla de mundo 3 (seres / especies / células×10 al año 240; y `comer`):
- control: 4.188 / 17 / 64; año 284: viven >50% de comer 10 de 4.526 (0,2%), de tragar 3; parásitos 193.
- LUZ_LUGAR 1200 (vecinos se dan más sombra): 6.121 / **29** / 53; año 224: comer 9, tragar 0.
- LUZ_RINDE 1100 (luz rinde 27% menos): 3.441 / 12 / **99**; año 326: comer 44 (1,3%), tragar 8.
Ninguna crea un modo de vida de comedores. Dato aparte: con luz más disputada hay muchas más especies
(29 contra 17), y con luz menos rendidora los cuerpos son más grandes (9,9 contra 6,4 células). No se
adopta nada aquí. Siguiente: ley ESTORBO (ya escrita, formato v19, apagada): moverse y captar luz se
estorban.
- Ley ESTORBO desde cero, semilla 3 (control = ec_c). Año 290 (seres / especies / células×10 / se desplazan):
  control 4.259 / 17 / 69 / 4.016; ESTORBO=1000: 4.346 / 19 / 77; **ESTORBO=300: 4.051 / 37 / 76 / 2.139**.
  Vivir de comer sigue bajo (ESTORBO 1000, año 413: 39 de 4.311; ESTORBO 300, año 514: 18, y 11 de tragar).
  No crea comedores, pero con ESTORBO=300 **hay el doble de especies**: se separan los que se mueven y los
  que se quedan al sol (se desplaza la mitad, no casi todos). Confirmando con semilla 4 (s4c / s4e).
- Lectura sobre "vivir de comer": en cinco leyes distintas, la fracción que vive sobre todo de comer queda
  entre 0,2% y 1,3%. En la Tierra la biomasa animal es ~0,5% de la vegetal: el mundo reproduce eso. Lo que
  sí puede subir es la cantidad de especies cazadoras o parásitas, no su número de individuos.
- Confirmación con semilla 4 (seres / especies / células×10 / se desplazan): año 150 control 8.951 / 22 /
  34 / 5.401, ESTORBO=300 5.206 / 17 / 42 / 953; año 200 control 9.274 / 21 / 32 / 5.480, ESTORBO
  5.828 / 29 / 53 / 1.985. Mezclado: más especies a veces, menos otras; siempre la mitad de población y
  casi sin movimiento. **No se adopta ESTORBO** (queda apagada, v19).

## N20: SIMBIOSIS (ley SIMBIOSIS, formato v20) — Kriss eligió "simbiosis y constantes" antes de lanzar

- Cada ser tiene ahora un número propio (`id`) y a quién va pegado (`pegado`), guardados (v20; los
  mundos viejos reciben números al cargar). Ley SIMBIOSIS (0 = apagada): un ser libre, chico (menos de la
  mitad) y pegajoso (adherencia + pegamento) puede pegarse a uno grande del mismo lugar que no es de su
  linaje; viaja con él; mientras está pegado y su anfitrión vive en el mismo lugar, nadie lo traga. Cada
  día, si secreta, le da energía al anfitrión (secreción × ley, hasta un décimo de la suya); si tiene
  canales, le chupa (frenado por coraza y defensa). Se suelta al crecer a la mitad del anfitrión, si el
  anfitrión muere, o 1 de cada 200 días. Nada más: si conviene dar o chupar lo decide la selección.
- Verificado: por defecto `mundo 6` ed3ef011…; `guardar` idéntico con la ley apagada y encendida (2000);
  arranque con SIMBIOSIS=1000 bien en semillas 1 y 2, materia exacta.
- Prueba desde copia de kB_3 (año 410, ~250 años):
  - 1000: año 665, 5.214 seres, 32 especies; pegados 58 (56 anfitriones); de ellos 43 secretan y 57
    tienen canales; en 30 días dieron 135.304 y chuparon 204.704 (relación mixta, algo parásita).
  - 4000: año 690, 3.725 seres, 26 especies; pegados 105; dieron 502.307, chuparon 845.160.
  - Control (kB_3k) año 460: 4.309 / 18. El mundo no se daña.
- En curso: desde cero con SIMBIOSIS=1000, semillas 3 y 4 (/tmp/sz3, /tmp/sz4), contra ec_c y s4c.
- Desde cero con SIMBIOSIS=1000 (seres / especies / células×10):
  - semilla 3: año 150 → 6.824 / 20 / 57 (control 5.032 / 15 / 53); año 200 → 5.206 / 18 / 58 (control
    3.665 / 13 / 61). Año 229: 599 pegados (11%) en 407 anfitriones; dieron 1,52 M, chuparon 1,61 M.
  - semilla 4: año 150 → 5.785 / 6 / 19 (control 8.951 / 22 / 34); año 240 → 7.493 / 13 / 13 (control
    10.537 / 20 / 33). Año 455: solo 53 pegados; cuerpos de 1–2 células.
  Un par a favor, uno en contra; en el par en contra casi no hay pegados, así que la causa probable es la
  divergencia propia de cada mundo. Tercer par en curso (semilla 5: s5c / sz5).
  - semilla 5: año 150 → 3.733 / 17 / 75 (control 12.422 / 21 / 27); año 200 → 4.061 / 23 / 71 (control
    13.774 / 26 / 24). Con simbiosis, cuerpos tres veces más grandes y algo menos de especies.
- Veredicto: los tres pares divergen en direcciones distintas (más especies; menos y cuerpos chicos;
  cuerpos grandes), como cualquier cambio en un mundo nuevo; ninguno daña el mundo, el arranque aguanta y
  la simbiosis existe de verdad (1% a 11% de los seres pegados, dando y chupando). **SIMBIOSIS=1000 se
  adopta por defecto.** Nuevo md5 de `mundo 6`: d6834a8b… (antes ed3ef011…). `guardar` idéntico, materia
  exacta.

## REVISIÓN DE CONSTANTES (2-dic)

32 variantes (8 constantes de riesgo × ±25% × 2 semillas): todas arrancan sanas. Detalle en CONSTANTES.md.
`mundo 6` por defecto sigue en d6834a8b… (los multiplicadores de prueba no cambian nada si no se piden).

## MUNDO LARGO 2 (con simbiosis) — LA SIMBIOSIS ACHICABA LOS CUERPOS; CORREGIDA

- /tmp/largo2, semilla 36 (misma que el primer mundo largo, sin simbiosis). Células medias×10 a igual edad:
  año 300 → 21 contra 42; 400 → 18 contra 58; 500 → 13 contra 54. Más especies (27–31 contra 22–27).
  Año 769: 926 pegados (14%) en solo 365 anfitriones (2,5 por anfitrión), casi todos chupando (1,53 M
  chupado contra 0,35 M dado en 30 días); tragados en 30 días solo 603 (antes 1.200–2.000).
  Causa: estar pegado protegía de todo cazador, así que ser chico y pegado era más seguro que crecer, y los
  anfitriones cargaban varios parásitos. Con la semilla 4 (N20) pasó lo mismo.
- Corrección física (sigue v20, sin cambiar el formato): el pegado está a salvo solo de cazadores más chicos
  que su anfitrión; en la superficie de un anfitrión cabe un huésped cada 6 caras expuestas; la defensa del
  anfitrión (reconocimiento de lo ajeno) hace más difícil que se le peguen. Nuevo md5 de `mundo 6`:
  e1b54e1a…. Probando desde cero semillas 36 y 4 (/tmp/sv36, /tmp/sv4) contra largo y s4c.
- Resultado (células×10 / especies, misma edad): semilla 36, año 300: corregida 63 / 22, sin simbiosis 42 /
  34, simbiosis vieja 26 / 30. Año 402: 75 pegados (2%), uno por anfitrión, 2.039 tragados en 30 días.
  **Arreglado en la semilla 36: cuerpos incluso más grandes que sin simbiosis.** Semilla 4, año 300:
  corregida 15 / 33, vieja 15 / 16, sin simbiosis (año 240) 33 / 20: ahí los cuerpos siguen chicos pero
  con solo 114 pegados (0,9%), así que no es la simbiosis la que los achica sino el camino de ese mundo.
- Verificado: `guardar` idéntico, arranque sano en semillas 1 y 2, materia exacta, md5 e1b54e1a….
- El segundo mundo largo continúa desde /tmp/sv36 (semilla 36, leyes definitivas, año ~450).
- Segundo mundo largo (/tmp/sv36, simbiosis corregida), **año 1.000**: 5.391 seres, 33 especies vivas de
  286, 8 células medias. Comparado con el primero a igual edad (células×10 / especies): 600 → 85/35
  contra 58/24; 800 → 83/25 contra 56/31; 900 → 80/25 contra 53/29. Cuerpos ~50% más grandes con la
  simbiosis corregida. Año 1.010: 47 pegados (1%, uno por anfitrión); 2.705 tragados en 30 días;
  48 viven >50% de comer; sexo con otro adulto 43%; memoria pico 149 MB; archivo 18 MB; sin ALERTA.
- **Año ~1.975 (meta cumplida)**: 7.357 seres, 45 especies vivas de 651, 162 grupos, 10 células medias,
  6.594 se desplazan, 3.724 en tierra. Primer mundo largo al año 2.000: 3.557 seres, 28 especies, 8,5
  células. Cuerpos de 10+ células: 2.622 adultos (primer mundo al año 3.000: 658); **57% de ellos con 3
  tejidos** (tejidos medios 2,56; antes 2,0), contraste entre células 181‰, intestino en 82%.
  **La simbiosis se volvió mutua**: 172 pegados; en 30 días dieron 1,42 M al anfitrión y le chuparon
  0,93 M (en el año 1.000 era al revés). 169 de 172 secretan. Parásitos libres 283. Sexo con otro adulto
  45%. Vivir de comer 0,8%. Memoria pico 191 MB; archivo 23 MB; árbol 191 KB; bitácora 163 KB; sin ALERTA.
  Velocidad bajó a ~6 años/min (más seres y más grandes).

## LANZAMIENTO (2-dic-2026, autorizado por Kriss: "lánzalo y déjalo instalado en el servidor")

- servicio: modo F02_SOLO_RETOMAR (si no hay mundo que retomar, ALERTA y no crea uno). md5 `mundo 6`
  sigue e1b54e1a….
- servidor/f02/: ejecutable autónomo (musl, sha256 6091f233…), caché de fundadores, LANZAR.
  servidor/f02-motor.service: `/opt/f02/f02 36 vivir /opt/f02/mundo`, solo retoma, Restart=always,
  MemoryMax 650 MB, registro en /opt/f02/f02.log.
- servidor/actualizar.sh: una sola vez (marca /opt/f02/LANZADO): detiene y deshabilita el motor y el
  cronista de F-01 (no borra nada suyo: queda archivado, con su visor mostrando el último estado),
  hace nacer F-02 (5 minutos de vida), enlaza /opt/f01/datos/web/f02 → /opt/f02/mundo, instala y enciende
  f02-motor. Después de eso: nunca relanza F-01, no reinstala su cronista, no recompila nada; en cada
  cambio del repositorio solo copia el visor de F-02 y servidor/f02/perillas.txt (si existe).
- Visor de F-02: http://34-136-66-193.sslip.io/f02/ (http: instalar como app necesita https; pendiente).
- Ensayado aquí: el nacimiento tarda ~40 s con la caché; después el modo solo-retomar retoma bien.
- **Lanzado**: F-01 archivado 12:47:10 UTC (motor y cronista detenidos, nada borrado); F-02 nació y quedó
  como servicio 12:52:36 UTC (sha256 del motor 6091f233…). Visor http://34-136-66-193.sslip.io/f02/
  responde. Velocidad real medida: 315 días del mundo en 285 s ≈ 0,66 años por minuto ≈ 950 años por día
  real (en el año 5; bajará algo cuando haya más seres y más grandes). Sin ALERTA.

## F-01 ELIMINADO Y VERCEL PARA F-02 (2 dic 2026, decisión de Kriss)

- Kriss pidió eliminar F-01 por completo y que la app de Vercel muestre el mundo nuevo.
- Repositorio: se borraron el motor de F-01, su cronista, sus servicios, sus actos divinos y su visor. `visor/` es ahora el visor de F-02 (manifest con start_url relativo, íconos PNG para instalarse). `motor/` conserva solo `vercel.json`, porque el proyecto de Vercel parte desde ahí.
- Vercel: sirve el visor y reenvía los datos a `http://34-136-66-193.sslip.io/f02/`.
- Servidor: `actualizar.sh` elimina F-01 una sola vez (marca `/opt/f02/F01_ELIMINADO`): detiene y borra sus servicios, borra todo `/opt/f01` salvo el repositorio y la carpeta web, y deja la web con solo `f02` y una redirección. No toca `/opt/f02`. Probado en una simulación con raíz falsa: el mundo de F-02 queda intacto.

## VISOR TIPO JUEGO PARA F-02 (2 dic 2026, autorizado por Kriss)

- Kriss pidió que la app se vea como la de F-01: el mundo con los seres moviéndose, la bitácora y lo demás.
- Motor (MOTOR 2, autorizado por Kriss): nuevo módulo `escenas.rs` que, después de cada día, anota dónde está cada ser (hasta 6.000; con más, uno de cada tantos), su rumbo y marcas (se movió, va pegado, adulto, tuvo cría), y escribe `escenas.json` cada minuto con los últimos 12 días, el cuerpo real de cada ser (célula por célula, con sus pigmentos y su función principal), su edad, crecimiento, energía y recorrido. Solo lee el mundo. Verificado: mundo creado con el motor viejo y seguido 6 años con el viejo y con el nuevo da el mismo archivo exacto (md5 e2b9f4a7…). No es más lento.
- Servidor: `actualizar_motor` reemplaza el programa una sola vez por autorización (marca `servidor/f02/MOTOR`), retoma del último guardado y, si no retoma bien en 100 s, vuelve al anterior y no reintenta.
- Visor (`visor/index.html`): como el de F-01 (pixel art, arrastrar y pellizcar, minimapa, Buscar, Pausa, Rápido, Bitácora, Mundo, tocar un ser para seguirlo y ver su ficha). Lo real: el suelo (altura, luz, conchas), el lugar de cada ser cada día, su cuerpo, su rumbo, nacimientos, muertes, crías y simbiosis. Lo que pone el visor: el punto dentro de cada lugar (el mundo no lo guarda) y el vaivén de los que se desplazan, a lo largo de su rumbo real. Los números, el árbol, las perillas y la bitácora completa quedan en `datos.html`.
