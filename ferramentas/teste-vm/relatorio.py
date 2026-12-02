#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Lê a saída do teste (teste.log da segunda serial), separa os arquivos e
escreve o relatório em Markdown (resumo do run). Uso: relatorio.py <pasta>"""
import base64, os, re, sys

d = sys.argv[1]
arqs = os.path.join(d, "arquivos")
os.makedirs(arqs, exist_ok=True)
b64 = re.compile(r"^[A-Za-z0-9+/=]{1,76}$")

def ler(nome):
    try:
        with open(os.path.join(d, nome), errors="replace") as f:
            return f.read()
    except OSError:
        return ""

log = ler("teste.log")
arquivos, atual, partes = {}, None, []
for linha in log.splitlines():
    linha = linha.strip()
    m = re.match(r"^==ARARINHA:ARQUIVO (.+)==$", linha)
    if m:
        atual, partes = m.group(1), []
    elif linha == "==ARARINHA:FIM-ARQUIVO==" and atual:
        try:
            dados = base64.b64decode("".join(partes))
            nome = os.path.basename(atual)
            with open(os.path.join(arqs, nome), "wb") as f:
                f.write(dados)
            arquivos[nome] = dados
        except Exception as e:
            print(f"<!-- {atual}: {e} -->")
        atual = None
    elif atual and b64.match(linha):
        partes.append(linha)

def texto(nome):
    return arquivos.get(nome, b"").decode("utf-8", "replace")

def chaves(nome):
    r = {}
    for l in texto(nome).splitlines():
        p = l.split(None, 1)
        if len(p) == 2:
            r[p[0]] = p[1]
    return r

out = ["# Teste automático na VM", ""]
acel = ler("acelerador.txt").strip() or "?"
out.append(f"VM: QEMU com **{acel}** · duração total {ler('duracao-s.txt').strip() or '?'} s")
if acel != "kvm":
    out.append("")
    out.append("> Sem KVM (emulação): os tempos ficam bem maiores que num PC; compare só com outros runs sem KVM.")
out.append("")
if "==ARARINHA:INICIO==" not in log:
    out += ["**O teste não começou.** Últimas linhas do console:", "", "```"]
    out += ler("console.log").splitlines()[-60:]
    out += ["```"]
for erro in re.findall(r"==ARARINHA:ERRO (.+)==", log):
    out.append(f"**Erro:** {erro}")

t = texto("boot-tempo.txt").strip()
if t:
    out += ["## Boot", "", "```", t, "```", ""]
    blame = texto("boot-blame.txt").strip().splitlines()[:15]
    if blame:
        out += ["Mais lentos (systemd-analyze blame):", "", "| Tempo | Unidade |", "|---|---|"]
        for l in blame:
            p = l.split()
            if len(p) >= 2:
                out.append(f"| {' '.join(p[:-1])} | `{p[-1]}` |")
        out.append("")

p = chaves("parado.txt")
if p:
    out += ["## Sessão parada (60 s)", "", "| Medida | Valor |", "|---|---|"]
    nomes = {
        "cpu_sistema_pct": "CPU do sistema (%)",
        "cpu_plumagem_pct_de_um_nucleo": "CPU da Plumagem (% de um núcleo)",
        "mem_total_mb": "Memória total (MB)",
        "mem_disponivel_mb": "Memória disponível (MB)",
        "plumagem_rss_mb": "Plumagem (MB)",
        "sessao_rss_mb": "Sessão inteira (MB)",
        "processos_da_sessao": "Processos da sessão",
        "nucleos": "Núcleos",
    }
    for k, v in p.items():
        out.append(f"| {nomes.get(k, k)} | {v} |")
    out.append("")

for nome in sorted(arquivos):
    if nome.endswith("metricas.txt") or "metricas-" in nome:
        m = chaves(nome)
        out += [f"### {nome.replace('.txt', '')}", "", "| Contador | Valor |", "|---|---|"]
        out += [f"| {k} | {v} |" for k, v in m.items()]
        out.append("")

prints = [n for n in sorted(arquivos) if n.endswith(".png")]
if prints:
    out += ["## Prints", "", "No artefato **teste-vm** (pasta `arquivos`): " + ", ".join(f"`{n}`" for n in prints), ""]
print("\n".join(out))
