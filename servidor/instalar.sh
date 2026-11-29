#!/bin/bash
# Instalador del universo F-01 para un servidor Ubuntu (Oracle Cloud Always Free, ARM).
# Se puede pegar como "cloud-init script" al crear la máquina, o correr a mano con:
#   curl -fsSL https://raw.githubusercontent.com/kriss3795/f-01/main/servidor/instalar.sh | sudo bash
# Deja el planeta corriendo 24/7 y el visor en http://IP-DEL-SERVIDOR/
set -euo pipefail
export HOME=${HOME:-/root}

BASE=/opt/f01
REPO=https://github.com/kriss3795/f-01.git
export DEBIAN_FRONTEND=noninteractive

echo ">> Paquetes del sistema"
apt-get update -y
apt-get install -y git build-essential curl python3 iptables-persistent

echo ">> Rust"
if [ ! -x /root/.cargo/bin/cargo ]; then
  curl -fsSL https://sh.rustup.rs | sh -s -- -y --profile minimal
fi
export PATH=/root/.cargo/bin:$PATH

echo ">> Código"
mkdir -p $BASE/datos/web
if [ ! -d $BASE/repo/.git ]; then
  git clone --depth 1 $REPO $BASE/repo
fi

echo ">> Compilando el motor (tarda unos minutos la primera vez)"
cd $BASE/repo/motor
cargo build --release
cp $BASE/repo/visor/index.html $BASE/datos/web/index.html

echo ">> Servicios"
cp $BASE/repo/servidor/f01-motor.service /etc/systemd/system/
cp $BASE/repo/servidor/f01-web.service /etc/systemd/system/
cp $BASE/repo/servidor/f01-actualizar.service /etc/systemd/system/
cp $BASE/repo/servidor/f01-actualizar.timer /etc/systemd/system/
chmod +x $BASE/repo/servidor/actualizar.sh
systemctl daemon-reload
systemctl enable --now f01-motor.service f01-web.service f01-actualizar.timer

echo ">> Abriendo el puerto 80 en el firewall interno de Ubuntu"
iptables -C INPUT -p tcp --dport 80 -j ACCEPT 2>/dev/null || iptables -I INPUT 1 -p tcp --dport 80 -j ACCEPT
netfilter-persistent save || true

IP=$(curl -fsS https://ifconfig.me || echo "IP-DEL-SERVIDOR")
echo ""
echo "Listo. El planeta F-01 está corriendo."
echo "Visor: http://$IP/"
echo "Recuerda abrir el puerto 80 también en la 'Security List' de Oracle (ver README)."
