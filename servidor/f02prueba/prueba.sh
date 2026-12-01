#!/bin/bash
# PRUEBA ÚNICA DE F-02 EN ESTE SERVIDOR (autorizada por Kriss el 1-dic-2026: "Hazlo").
# Mide velocidad, memoria y que el mundo salga idéntico al de la máquina de pruebas.
# No toca F-01: carpeta aparte, prioridad mínima, memoria limitada, y si falta memoria no corre.
# Corre una sola vez; al terminar borra todo lo suyo y deja solo el informe f02prueba.txt.
set -u
BASE=/opt/f01
HECHO=$BASE/f02prueba2.hecho
DIR=$BASE/f02prueba
SAL=$BASE/datos/web/f02prueba.txt
REPO=$BASE/repo/servidor/f02prueba
[ -e "$HECHO" ] && exit 0
[ -x "$REPO/f02" ] || chmod +x "$REPO/f02" 2>/dev/null || true
mem_libre() { awk '/MemAvailable/ {print int($2/1024)}' /proc/meminfo; }
f01_estado() { echo "F-01: $(systemctl is-active f01-motor.service) · memoria del motor F-01: $(( $(systemctl show -p MemoryCurrent --value f01-motor.service 2>/dev/null || echo 0) / 1048576 )) MB"; }
{
  echo "PRUEBA DE F-02 EN EL SERVIDOR"
  date -u
  echo "máquina: $(nproc) núcleos, $(awk '/MemTotal/ {print int($2/1024)}' /proc/meminfo) MB de memoria; libre ahora: $(mem_libre) MB"
  f01_estado
} > "$SAL.tmp"
LIBRE=$(mem_libre)
if [ "$LIBRE" -lt 340 ]; then
  echo "NO SE CORRIÓ: solo hay $LIBRE MB libres y la prueba necesita 340 (usa a lo más 320). Se reintenta en la próxima pasada (cada 30 minutos)." >> "$SAL.tmp"
  mv "$SAL.tmp" "$SAL"
  exit 0
fi
touch "$HECHO"
rm -rf "$DIR"; mkdir -p "$DIR/target"
cp "$REPO/f02" "$DIR/f02"; chmod +x "$DIR/f02"
cp "$REPO/fundadores_36_v2.txt" "$DIR/target/"
cd "$DIR"
# límite duro de memoria y primero en morir si falta: F-01 queda protegido
# (OOMScoreAdjust no se acepta en un "scope": se pone desde dentro, antes de arrancar F-02)
CORRER="systemd-run --quiet --scope -p MemoryMax=320M sh $REPO/primero_yo.sh nice -n 19"
if ! systemd-run --quiet --scope -p MemoryMax=320M sh $REPO/primero_yo.sh true 2>/dev/null; then
  echo "NO SE CORRIÓ: no se pudo poner un tope de memoria y sin tope no es seguro para F-01." >> "$SAL.tmp"
  cd /; rm -rf "$DIR"; mv "$SAL.tmp" "$SAL"
  exit 0
fi
echo "" >> "$SAL.tmp"
echo "1) MISMO MUNDO QUE EN LA MÁQUINA DE PRUEBAS (6 años)" >> "$SAL.tmp"
T0=$(date +%s)
$CORRER timeout 420 ./f02 36 mundo 6 > mundo6.txt 2>&1
T1=$(date +%s)
H=$(grep -v -E "tiempo|velocidad" mundo6.txt | md5sum | cut -c1-32)
if ! grep -q "materia:" mundo6.txt; then echo "NO TERMINÓ: $(tail -c 300 mundo6.txt)" >> "$SAL.tmp"; else
echo "huella: $H (esperada ed3ef011cbd2caf65a218aeaa3de4fb6) → $([ "$H" = ed3ef011cbd2caf65a218aeaa3de4fb6 ] && echo IGUAL || echo DISTINTA)" >> "$SAL.tmp"
echo "tardó $((T1 - T0)) s (en la máquina de pruebas: ~35 s)" >> "$SAL.tmp"
fi
grep "materia:" mundo6.txt | head -1 >> "$SAL.tmp"
echo "" >> "$SAL.tmp"
echo "2) MUNDO EN MARCHA durante 5 minutos" >> "$SAL.tmp"
PICO=0
$CORRER timeout 330 ./f02 36 vivir "$DIR/mundo" 300 > vivir.txt 2>&1 &
for i in $(seq 1 64); do
  sleep 5
  PS=$(pgrep -f "f02 36 vivir $DIR/mundo")
  [ -z "$PS" ] && break
  for P in $PS; do
    V=$(awk '/VmHWM/ {print int($2/1024)}' /proc/$P/status 2>/dev/null)
    [ -n "$V" ] && [ "$V" -gt "$PICO" ] && PICO=$V
  done
done
wait
echo "años simulados en 5 minutos: $(tail -1 "$DIR/mundo/historia.csv" 2>/dev/null | cut -d, -f1) (en la máquina de pruebas: ~45-50)" >> "$SAL.tmp"
echo "memoria máxima: $PICO MB" >> "$SAL.tmp"
grep -o "detenido en el día [0-9]*" vivir.txt >> "$SAL.tmp"
echo "" >> "$SAL.tmp"
echo "3) AL TERMINAR" >> "$SAL.tmp"
f01_estado >> "$SAL.tmp"
echo "libre ahora: $(mem_libre) MB" >> "$SAL.tmp"
cd /; rm -rf "$DIR"
echo "carpeta de prueba borrada" >> "$SAL.tmp"
date -u >> "$SAL.tmp"
mv "$SAL.tmp" "$SAL"
