# Ararinha Azul Linux — Fase 2 "Utilizável"

Primeira versão pública do Ararinha: um sistema operacional brasileiro, feito
do zero, com cara e jeito de Windows 11. Ela já serve para o dia a dia, mas
ainda é uma prévia: teste numa máquina virtual ou num pendrive antes de
instalar num computador que você usa.

## O que vem nesta versão

**Sistema**
- Construído do zero pela Ninhada (receitas próprias), com o Spix Kernel e o systemd.
- Imagem de ~660 MB que liga em cerca de 3,5 segundos.
- Instalador: "Experimentar ou instalar?" ao ligar, instalação no disco com
  criptografia e inicialização pelo disco configurada sozinha.

**Plumagem (a interface)**
- Barra de tarefas no estilo Windows 11: ícones dos apps, prévias ao passar o
  mouse, apps fixados, relógio, som com mixer, rede e Lixeira.
- Menu Iniciar com busca, central de notificações e "Não perturbe".
- Encaixe de janelas (layouts, Win+Z, arrastar para as bordas), Alt+Tab.
- Áreas de trabalho virtuais e Visão de Tarefas (Win+Tab, Win+Ctrl+D, Win+Ctrl+setas).
- Área de trabalho livre: arquivos, pastas, ícones em qualquer lugar, arrastar
  do Explorador, copiar/colar, renomear e excluir.
- Win+V (histórico da área de transferência), tela de bloqueio, efeitos de
  vidro que podem ser desligados.

**Apps**
- Explorador de Arquivos com abas, barra de comandos, painel de detalhes,
  pendrives, Mapear unidade de rede (SMB) e "Abrir com…".
- Configurações: tela e escala, rede e Wi-Fi, DNS próprio, Bluetooth, som,
  energia, idioma, privacidade, contas, atualizações, armazenamento e
  personalização (papel de parede de qualquer imagem).
- Ferramenta de Captura (Win+Shift+S): retângulo, janela ou tela inteira,
  caneta, marca-texto, recortar, copiar e salvar.
- Compartilhar a tela no OBS, Discord e navegador (com pergunta antes).
- Central de Apps (Flathub), Chromium no primeiro acesso, Steam e controles,
  Gerenciador de Tarefas, Bloco de Notas, Imagens e Músicas.

**Segurança**
- Pedido de senha de administrador (como o UAC), serviço do sistema sem
  setuid, apps Flatpak isolados, firewall e relatórios de falha só no computador.

## Arquivos

| Arquivo | Para quê |
|---|---|
| `ararinha-fase2-x86_64.qcow2` | Máquina virtual (Proxmox, QEMU/KVM, virt-manager) |
| `ararinha-fase2-x86_64.img.xz` | Pendrive: grave com o balenaEtcher, Rufus (modo DD) ou `xz -dc … \| dd` |
| `SHA256SUMS` | Para conferir se o download chegou inteiro |

Requisitos: PC x86_64 com UEFI, 4 GB de RAM (8 GB recomendado) e 20 GB de disco para instalar.

## Limitações conhecidas

- Ainda não há impressoras.
- Compartilhar a tela envia a tela inteira (ainda não dá para escolher uma janela).
- A Ferramenta de Captura não grava vídeo.
- Teclados Bluetooth que pedem um código para parear ainda não funcionam.
- Só x86_64 por enquanto (ARM64 está nos planos).

## Próximos passos

Otimização geral (desempenho, tamanho da imagem e boot), impressoras e depois
a Fase 3: drivers automáticos por fabricante, busca de arquivos com tags,
temas, ícones e sons completos, e testes em hardware real.
Veja o [roteiro](https://github.com/akkotfpn/ararinhaazullinux/blob/main/docs/roteiro.md).
