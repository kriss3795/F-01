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
cd $BASE/repo
git fetch --depth 1 origin main
if [ "$(git rev-parse HEAD)" = "$(git rev-parse origin/main)" ]; then
  exit 0
fi
ANTES=$(git rev-parse HEAD)
git reset --hard origin/main
cp visor/index.html $BASE/datos/web/index.html
echo "visor actualizado"

if [ -e $BASE/DIA1 ]; then
  echo "Día 1 iniciado: el motor está congelado, no se toca."
  exit 0
fi
if git diff --quiet "$ANTES" HEAD -- motor 2>/dev/null; then
  exit 0
fi
echo "motor cambió: recompilando (prehistoria de prueba)"
cd motor
cargo build --release
systemctl restart f01-motor.service
