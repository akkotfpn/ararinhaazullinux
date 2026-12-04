#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Sobe a imagem numa VM QEMU (UEFI/OVMF) com a credencial de teste e espera
# ela desligar sozinha. Uso: rodar.sh <imagem.qcow2> <pasta de saída>
set -euo pipefail
IMG="${1:?imagem}"
D="${2:?pasta}"
rm -rf "$D"
mkdir -p "$D"
[[ -f "$IMG" ]] || { echo "Imagem não encontrada: $IMG" >&2; exit 1; }

CODE=; VARS=
for c in /usr/share/OVMF/OVMF_CODE_4M.fd /usr/share/OVMF/OVMF_CODE.fd /usr/share/ovmf/OVMF.fd; do
  [[ -f "$c" ]] && { CODE=$c; break; }
done
for v in /usr/share/OVMF/OVMF_VARS_4M.fd /usr/share/OVMF/OVMF_VARS.fd; do
  [[ -f "$v" ]] && { VARS=$v; break; }
done
[[ -n "$CODE" ]] || { echo "OVMF não instalado (apt install ovmf)" >&2; exit 1; }
cp "${VARS:-/dev/null}" "$D/vars.fd" 2>/dev/null || truncate -s 4M "$D/vars.fd"
[[ -s "$D/vars.fd" ]] || truncate -s 4M "$D/vars.fd"

# Disco de teste por cima da imagem (a imagem não muda).
qemu-img create -q -f qcow2 -F qcow2 -b "$IMG" "$D/disco.qcow2" 20G

if [[ -w /dev/kvm ]]; then
  ACEL=kvm; CPU=(-cpu host); LIMITE=1800
else
  ACEL=tcg; CPU=(-cpu max); LIMITE=3600
  echo "::warning::Sem KVM: a VM de teste vai ser emulada (bem lenta)."
  echo "  /dev/kvm: $(ls -l /dev/kvm 2>&1)"
  echo "  usuário: $(id)"
  echo "  CPU com virtualização (vmx/svm): $(grep -cE 'vmx|svm' /proc/cpuinfo) núcleo(s)"
  echo "  Para ligar: no Proxmox, CPU da VM ninhada-build = host; no runner, usuário no grupo kvm."
fi
echo "$ACEL" > "$D/acelerador.txt"
echo "== Subindo a VM ($ACEL)"
inicio=$(date +%s)
set +e
timeout "$LIMITE" qemu-system-x86_64 \
  -machine q35,accel=$ACEL "${CPU[@]}" -m 4096 -smp 4 \
  -drive if=pflash,format=raw,readonly=on,file="$CODE" \
  -drive if=pflash,format=raw,file="$D/vars.fd" \
  -drive file="$D/disco.qcow2",if=virtio,format=qcow2 \
  -vga none -device virtio-vga \
  -display none \
  -nic user,model=virtio-net-pci \
  -smbios type=11,value=io.systemd.credential:ararinha.teste=1 \
  -serial file:"$D/console.log" \
  -serial file:"$D/teste.log" \
  -monitor none -no-reboot
codigo=$?
set -e
echo "$(( $(date +%s) - inicio ))" > "$D/duracao-s.txt"
echo "== VM terminou (código $codigo) em $(cat "$D/duracao-s.txt") s"
rm -f "$D/disco.qcow2" "$D/vars.fd"
if ! grep -q "==ARARINHA:ACABOU==" "$D/teste.log" 2>/dev/null; then
  echo "O teste não terminou. Fim do console:" >&2
  tail -n 80 "$D/console.log" 2>/dev/null | sed 's/\x1b\[[0-9;]*[a-zA-Z]//g' >&2
  echo "--- marcas do teste:" >&2
  grep "==ARARINHA" "$D/teste.log" 2>/dev/null | grep -v "ARQUIVO\|FIM-ARQUIVO" >&2 || echo "(nenhuma)" >&2
  exit 1
fi
