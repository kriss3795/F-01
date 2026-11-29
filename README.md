# F-01

Un planeta artificial donde la vida evoluciona sola, 24/7, sin que nadie la dirija.
Nombrado en honor a Falco.

Las reglas del universo están en la **Constitución del Universo** (documento aparte, 493 leyes).
Este repositorio contiene el código que las implementa.

## Qué hay aquí

- `motor/` — la simulación, en Rust. Planeta hexagonal de 384 × 192 celdas, clima, química
  (fósforo, nitrógeno, carbono, oxígeno y agua se conservan exactamente), algas que evolucionan,
  capa de ozono, bitácora automática y checkpoints.
- `visor/` — la página para mirar el planeta: globo 3D, línea de tiempo que se puede mover
  hacia atrás y adelante, bitácora de sucesos y modo en vivo.
- `servidor/` — instalación automática para que corra 24/7 en un servidor gratuito.

## Estado

**Lanzamiento 3 (definitivo), decidido por Kriss el 29 de noviembre de 2026.** Los dos primeros
lanzamientos duraron menos de una hora cada uno: en el primero lo aprendido en vida se heredaba
(herencia lamarckiana) y el segundo se reemplazó para agregar sexos, huevos, hongos, fuego y geología.
Al procesar `servidor/DIA1`, el servidor compila esta versión, borra los mundos anteriores, crea el
mundo definitivo (semilla 36) y congela el motor. Desde entonces:

- El motor no se vuelve a compilar ni a reiniciar desde cero. Si la máquina se reinicia, retoma
  del último guardado; si no puede leerlo, se detiene y avisa: nunca crea otro mundo.
  Solo un cambio del número en la primera línea de `servidor/DIA1` lanza un mundo nuevo.
- El visor (`visor/`) sí puede mejorar: mirar no altera el mundo.
- El cronista (`servidor/cronista.py`) solo lee lo que el motor publica y escribe la crónica
  detallada (`cronica.txt` y `cronica.jsonl`): estado completo, censo de animales y cambios, muestra
  por muestra. También puede mejorar sin tocar el mundo.
- Los actos divinos van en `servidor/actos_divinos.json` (solo Kriss decide). Ejemplo:
  `[{"id":1,"acto":"meteorito","valor":0.3,"lat":10,"lon":20}]`.
  Actos: `meteorito`, `erupcion`, `brillo_sol`, `frecuencia_eventos`, `co2`, `sembrar`.
  Cada `id` se aplica una sola vez y queda en la bitácora.

Herencia: las crías reciben solo genes (mutación y recombinación). Lo adquirido en vida no se
hereda: lo aprendido por el cerebro, la memoria inmune, las heridas, el desgaste y las reservas.

Lo que este mundo tiene: clima con estaciones y ciclos orbitales lentos, química con conservación
exacta, algas, plantas (pueden volverse leñosas) y descomponedores u hongos, todos con genes que
mutan; incendios, tectónica lenta con isostasia y erosión, nivel del mar que sigue al hielo, eventos
naturales; platelmintos con cerebro que crece y puede aprender, más de 45 genes, anatomía por
mutación, objetos, patógenos con memoria inmune, respiración, señales, y la posibilidad de sexos
separados, huevos y cuidado de crías (el ancestro es hermafrodita, pare crías vivas y no las cuida).
Lo que NO tiene: deriva de continentes (las placas no se mueven de lugar), uso del fuego por
animales, y todo lo que no esté en esta lista.

## Ponerlo a correr 24/7 en Oracle Cloud (gratis)

Solo se hace una vez. Toma unos 20 minutos.

1. **Crear la cuenta** en <https://www.oracle.com/cloud/free/>. Pide una tarjeta para verificar
   identidad; el plan "Always Free" no cobra. Como región de origen, elige **Chile Central (Santiago)**.
   La región de origen no se puede cambiar después.
2. **Poner una alerta de gasto en cero**: menú → Billing & Cost Management → Budgets → Create Budget,
   monto 1 USD, alerta al 1%. Así sabrás de inmediato si algo empieza a cobrar.
3. **Crear la máquina**: menú → Compute → Instances → Create instance.
   - Nombre: `f01`.
   - Image: **Canonical Ubuntu 24.04**.
   - Shape: **Ampere → VM.Standard.A1.Flex**, con **2 OCPU y 12 GB** de memoria (el máximo gratis desde junio de 2026).
   - Networking: crear una red nueva con subred pública y **dirección IPv4 pública**.
   - SSH keys: "Generate a key pair" y **descarga la clave privada** (guárdala).
   - Abre "Show advanced options" → Management → **Initialization script** → "Paste cloud-init script" y pega:

     ```
     #!/bin/bash
     curl -fsSL https://raw.githubusercontent.com/kriss3795/f-01/main/servidor/instalar.sh | bash
     ```
   - Create. Si dice "Out of capacity", vuelve a intentar más tarde o con 1 OCPU y 6 GB.
4. **Abrir el puerto del visor**: en la página de la máquina, entra a la subred (Subnet) →
   Security Lists → la lista por defecto → Add Ingress Rules:
   Source CIDR `0.0.0.0/0`, IP Protocol `TCP`, Destination Port Range `80`.
5. Espera unos 15 minutos (compila el motor) y abre en el navegador: `http://IP-PUBLICA-DE-LA-MAQUINA/`.

Desde ahí el planeta corre solo. Cada 30 minutos el servidor revisa este repositorio:
el visor se actualiza siempre; el motor solo se actualiza antes del Día 1.
Cuando empiece el Día 1 oficial se crea el archivo `/opt/f01/DIA1` y el código del universo queda congelado (ley L3).

## Correrlo en un computador

```
cd motor
cargo build --release
./target/release/motor --anios 100 --exportar ../visor/f01.json   # 100 años y archivo para el visor
./target/release/motor --servir ./datos                              # modo 24/7
./target/release/motor --explorar 40                                 # comparar semillas
```
