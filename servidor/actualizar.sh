#!/bin/bash
# Actualización automática desde GitHub (cada 30 minutos, vía f01-actualizar.timer).
# El servidor ya solo tiene un mundo: F-02. (El nombre "f01" queda en el timer, el visor web y la
# carpeta /opt/f01/repo solo por cómo se instaló la máquina; F-01 en sí fue eliminado por decisión de Kriss.)
#
# - F-02 nace UNA sola vez (marca /opt/f02/LANZADO). Después su servicio solo puede retomar: nunca crea otro.
# - El motor de F-02 no se recompila ni se reemplaza.
# - El visor y las perillas se copian siempre: mirar no altera el mundo; las perillas las decide Kriss.
set -euo pipefail
export HOME=${HOME:-/root}
BASE=/opt/f01
F02=/opt/f02
WEB=$BASE/datos/web
cd $BASE/repo

copiar_visor() {
  cp visor/* $F02/mundo/ 2>/dev/null || true
  cp servidor/f02/perillas.txt $F02/mundo/ 2>/dev/null || true
}

lanzar_f02() {
  echo "LANZAMIENTO DE F-02"
  rm -rf $F02/mundo
  mkdir -p $F02/mundo $F02/target $WEB
  cp servidor/f02/f02 $F02/f02 && chmod +x $F02/f02
  cp servidor/f02/fundadores_36_v2.txt $F02/target/
  copiar_visor
  (cd $F02 && timeout 900 nice -n 5 ./f02 36 vivir $F02/mundo 300 >> $F02/f02.log 2>&1) || true
  if [ ! -s $F02/mundo/mundo.f02 ]; then echo "F-02 no alcanzó a nacer; se reintenta en la próxima pasada"; return 1; fi
  ln -sfn $F02/mundo $WEB/f02
  cp servidor/f02-motor.service /etc/systemd/system/ && systemctl daemon-reload
  { grep -m1 '^LANZAMIENTO' servidor/f02/LANZAR; date -u; git rev-parse HEAD; sha256sum $F02/f02; } > $F02/LANZADO
  cp $F02/LANZADO $F02/mundo/lanzamiento.txt
  systemctl enable f02-motor.service
  systemctl start f02-motor.service
  echo "F-02 nació y queda viviendo. Su motor no se vuelve a tocar."
}

# F-01 se elimina UNA sola vez, por decisión de Kriss (2 de diciembre de 2026): su motor, su cronista,
# su mundo, su crónica y su visor. Queda solo lo que F-02 usa: el repositorio, el actualizador y el
# servidor web (que ahora muestra solo a F-02). Nunca toca /opt/f02.
eliminar_f01() {
  echo "ELIMINANDO F-01"
  systemctl stop f01-motor.service f01-cronista.service 2>/dev/null || true
  systemctl disable f01-motor.service f01-cronista.service 2>/dev/null || true
  rm -f /etc/systemd/system/f01-motor.service /etc/systemd/system/f01-cronista.service
  systemctl daemon-reload
  systemctl reset-failed 2>/dev/null || true
  find $BASE -mindepth 1 -maxdepth 1 ! -name repo ! -name datos -exec rm -rf {} +
  find $BASE/datos -mindepth 1 -maxdepth 1 ! -name web -exec rm -rf {} +
  find $WEB -mindepth 1 -maxdepth 1 ! -name f02 -exec rm -rf {} +
  rm -rf $BASE/repo/motor/target $BASE/repo/servidor/__pycache__
  ln -sfn $F02/mundo $WEB/f02
  printf '<!doctype html><meta charset="utf-8"><meta http-equiv="refresh" content="0; url=f02/"><a href="f02/">F-02</a>\n' > $WEB/index.html
  copiar_visor
  { echo "F-01 eliminado por decisión de Kriss"; date -u; git rev-parse HEAD; } > $F02/F01_ELIMINADO
  echo "F-01 eliminado. Solo queda F-02."
}

if [ -f servidor/f02/LANZAR ] && [ ! -e $F02/LANZADO ]; then
  lanzar_f02 || true
fi
if [ -e $F02/LANZADO ]; then
  [ -e $F02/F01_ELIMINADO ] || eliminar_f01
  # el servicio de F-02 queda instalado y encendido (un reinicio de la máquina no crea nada nuevo)
  systemctl is-enabled --quiet f02-motor.service 2>/dev/null || systemctl enable f02-motor.service
  systemctl is-active --quiet f02-motor.service || systemctl start f02-motor.service
  # el registro no debe llenar el disco
  if [ -f $F02/f02.log ] && [ $(stat -c%s $F02/f02.log) -gt 20000000 ]; then tail -c 2000000 $F02/f02.log > $F02/f02.log.tmp && cat $F02/f02.log.tmp > $F02/f02.log && rm $F02/f02.log.tmp; fi
fi

git fetch --depth 1 origin main
if [ "$(git rev-parse HEAD)" = "$(git rev-parse origin/main)" ]; then
  exit 0
fi
git reset --hard origin/main
[ -e $F02/LANZADO ] && copiar_visor && echo "visor y perillas de F-02 actualizados"
exit 0
