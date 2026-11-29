#!/bin/bash
# Actualización automática desde GitHub (cada 30 minutos, vía f01-actualizar.timer).
# - El visor se actualiza siempre: mirar no altera el mundo (L16).
# - El motor solo se actualiza ANTES del Día 1. Desde que existe /opt/f01/DIA1,
#   el código del universo queda congelado (L3) y cualquier versión nueva
#   requiere una decisión de Kriss (una nueva rama del universo, L380).
set -euo pipefail
export HOME=${HOME:-/root}
BASE=/opt/f01
export PATH=/root/.cargo/bin:$PATH
# el registro del motor no debe llenar el disco
if [ -f $BASE/datos/motor.log ] && [ $(stat -c%s $BASE/datos/motor.log) -gt 50000000 ]; then
  tail -c 5000000 $BASE/datos/motor.log > $BASE/datos/motor.log.tmp && cat $BASE/datos/motor.log.tmp > $BASE/datos/motor.log && rm $BASE/datos/motor.log.tmp
fi
# si cambió la definición del servicio, se reinstala
cd $BASE/repo
git fetch --depth 1 origin main
if [ "$(git rev-parse HEAD)" = "$(git rev-parse origin/main)" ]; then
  exit 0
fi
ANTES=$(git rev-parse HEAD)
git reset --hard origin/main
cp visor/*.html $BASE/datos/web/
echo "visor actualizado"

if [ -e $BASE/DIA1 ]; then
  echo "Día 1 iniciado: el motor está congelado, no se toca."
  exit 0
fi

# PUNTAPIÉ INICIAL: cuando Kriss lo decide, aparece el archivo servidor/DIA1 en el repositorio.
# Se compila esa versión exacta, se borra el mundo de ensayo, nace el mundo definitivo
# y el motor queda congelado para siempre (L3). Esto ocurre una sola vez.
if [ -e servidor/DIA1 ]; then
  echo "PUNTAPIÉ INICIAL: preparando el mundo definitivo"
  cp servidor/f01-motor.service /etc/systemd/system/ && systemctl daemon-reload
  (cd motor && cargo build --release)
  systemctl stop f01-motor.service
  mkdir -p $BASE/ensayos
  mv $BASE/datos/checkpoints $BASE/ensayos/checkpoints-$(date +%s) 2>/dev/null || true
  rm -f $BASE/datos/web/*.json $BASE/datos/web/bitacora.txt
  { echo "Día 1 del universo F-01"; date -u; git rev-parse HEAD; sha256sum motor/target/release/motor; } > $BASE/DIA1
  cp $BASE/DIA1 $BASE/datos/web/dia1.txt
  systemctl start f01-motor.service
  exit 0
fi
if git diff --quiet "$ANTES" HEAD -- motor 2>/dev/null; then
  exit 0
fi
cp servidor/f01-motor.service /etc/systemd/system/ && systemctl daemon-reload
echo "motor cambió: recompilando (prehistoria de prueba)"
cd motor
cargo build --release
systemctl restart f01-motor.service
