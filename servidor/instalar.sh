#!/bin/bash
# Instalador de F-02 para un servidor Ubuntu nuevo (por ejemplo, Google Cloud e2-micro).
#   curl -fsSL https://raw.githubusercontent.com/kriss3795/f-01/main/servidor/instalar.sh | sudo bash
# No compila nada: el motor de F-02 ya viene hecho (servidor/f02/f02). En el servidor actual NO hace
# falta correrlo: allí F-02 ya nació y no se vuelve a crear.
set -euo pipefail
export HOME=${HOME:-/root}
BASE=/opt/f01
REPO=https://github.com/kriss3795/f-01.git
export DEBIAN_FRONTEND=noninteractive

if [ ! -f /swapfile ]; then
  fallocate -l 2G /swapfile && chmod 600 /swapfile && mkswap /swapfile && swapon /swapfile
  echo '/swapfile none swap sw 0 0' >> /etc/fstab
fi
apt-get update -y
apt-get install -y git python3 iptables-persistent
mkdir -p $BASE/datos/web
[ -d $BASE/repo/.git ] || git clone --depth 1 $REPO $BASE/repo
cp $BASE/repo/servidor/f01-web.service $BASE/repo/servidor/f01-actualizar.service $BASE/repo/servidor/f01-actualizar.timer /etc/systemd/system/
chmod +x $BASE/repo/servidor/actualizar.sh
systemctl daemon-reload
systemctl enable --now f01-web.service f01-actualizar.timer
iptables -C INPUT -p tcp --dport 80 -j ACCEPT 2>/dev/null || iptables -I INPUT 1 -p tcp --dport 80 -j ACCEPT
netfilter-persistent save || true
# la primera pasada hace nacer F-02 (una sola vez)
$BASE/repo/servidor/actualizar.sh
echo "Listo. Visor: http://IP-DEL-SERVIDOR/f02/"
