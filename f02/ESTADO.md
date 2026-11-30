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

## Falta (en este orden)

5. Reproducción, crianza y cortejo por actos básicos. Herencia: mutación de una base, inserción,
   borrado, duplicación de genes, inversión, traslado, duplicación del genoma. Recombinación.
6. Sistema nervioso desde el tejido conductor; aprendizaje que no se hereda.
7. Planeta y ecología: clima, estaciones, geología y eventos desde F-01, corregidos.
8. Especies, árbol de la vida, nombres automáticos; cronista; visor que dibuja el cuerpo real.
9. Buscar el ser inicial: no diseñarlo a mano, sino elegir entre genomas al azar los que resulten
   viables (pocas células, tres o cuatro tipos).
10. Pruebas largas (500 años del mundo, materia exacta, velocidad, mismo resultado en servidor) y
    lanzamiento único.

## Pendientes conocidos
- Los tipos de célula hoy llegan a 3 en genomas al azar; más tipos dependen de que las señales
  interactúen, lo cual debería aparecer con evolución. Verificarlo en la etapa 9.
- La caché de proteínas por gen (para no recalcular al nacer) aún no existe; hará falta para la velocidad.
- Las 18 lecciones de F-01 están listadas en el documento de diseño.
