#!/bin/bash
# Actualización automática desde GitHub (cada 30 minutos, vía f01-actualizar.timer).
#
# - El visor se actualiza siempre: mirar no altera el mundo (L16).
# - Los actos divinos (servidor/actos_divinos.json) se entregan siempre al motor:
#   solo Kriss los decide y cada uno queda en la bitácora (L4).
# - El motor solo se actualiza ANTES del Día 1. Desde que existe /opt/f01/DIA1
#   el código del universo queda congelado (L3).
# - El cronista (servidor/cronista.py) solo observa: se instala y actualiza siempre.
set -euo pipefail
export HOME=${HOME:-/root}
BASE=/opt/f01
export PATH=/root/.cargo/bin:$PATH
cd $BASE/repo

# PUNTAPIÉ INICIAL: ocurre una sola vez, cuando el archivo servidor/DIA1 está en el repositorio.
# Se compila esa versión exacta, se archiva el mundo de ensayo, nace el mundo definitivo
# y el motor queda congelado para siempre.
lanzar() {
  echo "PUNTAPIÉ INICIAL: preparando el mundo definitivo ($ID_REPO)"
  cp servidor/f01-motor.service /etc/systemd/system/ && systemctl daemon-reload
  # el mundo anterior se detiene antes de compilar: la máquina tiene poca memoria para ambas cosas.
  # Si la compilación fallara, se reintenta sola en la próxima pasada.
  systemctl stop f01-motor.service
  systemctl stop f01-cronista.service 2>/dev/null || true
  (cd motor && cargo build --release)
  # se borra lo que ya no sirve: mundos de ensayo, guardados del mundo anterior y su crónica
  rm -rf /opt/f01/ensayos /opt/f01/datos/checkpoints /opt/f01/datos/cronica
  rm -f /opt/f01/datos/web/*.json /opt/f01/datos/web/*.jsonl /opt/f01/datos/web/*.gz /opt/f01/datos/web/*.txt /opt/f01/datos/web/*.tmp
  : > /opt/f01/datos/motor.log
  # archivos intermedios de la compilación: el motor ya está hecho y queda congelado
  rm -rf /opt/f01/repo/motor/target/release/deps /opt/f01/repo/motor/target/release/build /opt/f01/repo/motor/target/release/incremental /opt/f01/repo/motor/target/release/.fingerprint /opt/f01/repo/motor/target/debug
  cp visor/*.html $BASE/datos/web/
  cp servidor/actos_divinos.json $BASE/datos/actos_divinos.json 2>/dev/null || true
  { echo "Día 1 del universo F-01 ($ID_REPO)"; date -u; git rev-parse HEAD; sha256sum motor/target/release/motor; } > $BASE/DIA1
  echo "$ID_REPO" > $BASE/LANZAMIENTO
  cp $BASE/DIA1 $BASE/datos/web/dia1.txt
  systemctl start f01-motor.service
  echo "El mundo definitivo nació. El motor queda congelado."
}

# El cronista solo lee lo que el motor publica y escribe la crónica detallada. Instalarlo o
# actualizarlo no toca el mundo. Si algo falla aquí, la actualización sigue igual.
asegurar_cronista() {
  local firma
  firma=$(cat servidor/cronista.py servidor/f01-cronista.service | sha256sum | cut -c1-16)
  if [ "$firma" != "$(cat $BASE/datos/cronista.version 2>/dev/null)" ] || ! systemctl is-active --quiet f01-cronista.service; then
    cp servidor/f01-cronista.service /etc/systemd/system/
    systemctl daemon-reload
    systemctl enable f01-cronista.service
    systemctl restart f01-cronista.service
    echo "$firma" > $BASE/datos/cronista.version
    echo "cronista instalado o actualizado"
  fi
}

# Cada lanzamiento tiene un número (primera línea de servidor/DIA1). El servidor lanza un mundo
# nuevo solo si ese número cambió: así un reinicio de la máquina nunca recrea el mundo.
ID_REPO=$(grep -m1 '^LANZAMIENTO ' servidor/DIA1 2>/dev/null || echo "LANZAMIENTO 1")
ID_SERV=$(cat $BASE/LANZAMIENTO 2>/dev/null || true)
if [ -z "$ID_SERV" ] && [ -e $BASE/DIA1 ]; then ID_SERV="LANZAMIENTO 1"; fi
if [ -e servidor/DIA1 ] && [ "$ID_REPO" != "$ID_SERV" ]; then
  lanzar
  asegurar_cronista || true
  exit 0
fi
asegurar_cronista || true

# PRUEBA ÚNICA DE F-02 (autorizada por Kriss): mide en este servidor sin tocar F-01; corre una sola vez
[ -f servidor/f02prueba/prueba.sh ] && bash servidor/f02prueba/prueba.sh || true

# el registro del motor no debe llenar el disco
if [ -f $BASE/datos/motor.log ] && [ $(stat -c%s $BASE/datos/motor.log) -gt 50000000 ]; then
  tail -c 5000000 $BASE/datos/motor.log > $BASE/datos/motor.log.tmp && cat $BASE/datos/motor.log.tmp > $BASE/datos/motor.log && rm $BASE/datos/motor.log.tmp
fi

git fetch --depth 1 origin main
if [ "$(git rev-parse HEAD)" = "$(git rev-parse origin/main)" ]; then
  exit 0
fi
ANTES=$(git rev-parse HEAD)
git reset --hard origin/main
cp visor/*.html $BASE/datos/web/
cp servidor/actos_divinos.json $BASE/datos/actos_divinos.json 2>/dev/null || true
echo "visor y actos divinos actualizados"

if [ -e $BASE/DIA1 ]; then
  echo "Día 1 iniciado: el motor está congelado, no se toca. Un lanzamiento nuevo, si lo hay, ocurre en la próxima pasada."
  exit 0
fi

if git diff --quiet "$ANTES" HEAD -- motor 2>/dev/null; then
  exit 0
fi
cp servidor/f01-motor.service /etc/systemd/system/ && systemctl daemon-reload
echo "motor cambió: recompilando (ensayo)"
cd motor
cargo build --release
systemctl restart f01-motor.service
