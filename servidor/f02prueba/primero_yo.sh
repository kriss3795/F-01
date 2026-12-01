#!/bin/sh
# si falta memoria en la máquina, que muera esta prueba y no F-01
echo 1000 > /proc/self/oom_score_adj 2>/dev/null
exec "$@"
