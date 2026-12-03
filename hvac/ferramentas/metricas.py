#!/usr/bin/env python3
"""Limites de estrutura do código do Eng HVAC (para facilitar a manutenção).

    python3 hvac/ferramentas/metricas.py            # lista o que passa dos limites
    python3 hvac/ferramentas/metricas.py --conferir # e falha (código 1) se houver algum

Regras, em código de produção Rust (o módulo `#[cfg(test)]` do fim de cada arquivo não conta):
- arquivo com no máximo 800 linhas;
- função com no máximo 80 linhas;
- toda função pública com comentário `///` (o compilador já cobra o resto com `missing_docs`).
"""

import os
import re
import sys

RAIZ = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
PASTAS = ["crates", "hvac"]
IGNORAR = {"target", "node_modules", "gen"}
MAX_LINHAS_ARQUIVO = 800
MAX_LINHAS_FUNCAO = 80


def arquivos_rs():
    """Todos os `.rs` de produção (sem `build.rs`)."""
    for pasta in PASTAS:
        for raiz, dirs, nomes in os.walk(os.path.join(RAIZ, pasta)):
            dirs[:] = [d for d in dirs if d not in IGNORAR]
            for n in nomes:
                if n.endswith(".rs") and n != "build.rs":
                    yield os.path.join(raiz, n)


def sem_testes(texto):
    """Corta o módulo de testes do fim do arquivo (convenção: `#[cfg(test)]` no fim)."""
    i = texto.find("#[cfg(test)]")
    return texto[:i] if i >= 0 else texto


def funcoes(linhas):
    """(nome, linha inicial, tamanho, pública, documentada) de cada `fn`."""
    out = []
    for i, l in enumerate(linhas):
        m = re.match(r"\s*(pub(?:\([a-z]+\))? )?(?:const )?(?:async )?(?:unsafe )?fn (\w+)", l)
        if not m:
            continue
        # tamanho: do `fn` ao fecha-chaves que equilibra (troca strings simples por "" antes)
        prof, comecou, fim = 0, False, i
        for j in range(i, len(linhas)):
            lj = re.sub(r'"(?:\\.|[^"\\])*"', '""', linhas[j])
            lj = re.sub(r"'(?:\\.|[^'\\])'", "''", lj)
            if not comecou and ";" in lj and "{" not in lj:
                break  # declaração sem corpo (trait)
            prof += lj.count("{") - lj.count("}")
            if "{" in lj:
                comecou = True
            if comecou and prof <= 0:
                fim = j
                break
        k = i - 1
        while k >= 0 and linhas[k].strip().startswith("#["):
            k -= 1
        doc = k >= 0 and linhas[k].strip().startswith("///")
        publica = bool(m.group(1)) and m.group(1).startswith("pub ")
        out.append((m.group(2), i + 1, fim - i + 1, publica, doc))
    return out


def violacoes():
    """Lista de textos, um por violação."""
    v = []
    for caminho in arquivos_rs():
        rel = os.path.relpath(caminho, RAIZ)
        texto = sem_testes(open(caminho, encoding="utf-8").read())
        linhas = texto.split("\n")
        if len(linhas) > MAX_LINHAS_ARQUIVO:
            v.append(f"{rel}: {len(linhas)} linhas (máximo {MAX_LINHAS_ARQUIVO})")
        for nome, ini, tam, publica, doc in funcoes(linhas):
            if tam > MAX_LINHAS_FUNCAO:
                v.append(f"{rel}:{ini} {nome}: {tam} linhas (máximo {MAX_LINHAS_FUNCAO})")
            if publica and not doc:
                v.append(f"{rel}:{ini} {nome}: função pública sem comentário ///")
    return sorted(v)


if __name__ == "__main__":
    lista = violacoes()
    for x in lista:
        print("  -", x)
    print(f"{len(lista)} violação(ões)")
    if "--conferir" in sys.argv and lista:
        sys.exit(1)
