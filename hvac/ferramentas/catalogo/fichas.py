"""Leitor genérico das tabelas de especificação dos manuais de projeto (formato Midea Carrier).

As tabelas têm uma linha "Modelo" com N modelos em colunas e, abaixo, linhas de valores. Um valor
que vale para várias colunas vem uma vez só, centrado sobre elas (célula mesclada). Para não errar
a coluna, usamos a posição horizontal das palavras (pdfplumber): cada coluna fica com o valor cujo
intervalo contém o centro dela (os intervalos são cortados no meio entre dois valores vizinhos).

Uso: python3 -I fichas.py manual.pdf  → imprime JSON com os modelos encontrados (para conferir).
"""
import json
import re
import sys

import pdfplumber

RE_NUM = re.compile(r"^-?\d{1,3}(\.\d{3})*(,\d+)?$|^-?\d+(,\d+)?$")
RE_TUBO = re.compile(r"^Ø\d")


def numero(txt):
    """'1.234,5' → 1234.5 (formato brasileiro)."""
    return float(txt.replace(".", "").replace(",", "."))


def linhas_da_pagina(pagina, tolerancia=2.5):
    """Agrupa as palavras da página em linhas pela altura (top)."""
    palavras = sorted(pagina.extract_words(keep_blank_chars=False, use_text_flow=False),
                      key=lambda w: (round(w["top"]), w["x0"]))
    linhas = []
    for w in palavras:
        if linhas and abs(linhas[-1][0]["top"] - w["top"]) <= tolerancia:
            linhas[-1].append(w)
        else:
            linhas.append([w])
    return [sorted(l, key=lambda w: w["x0"]) for l in linhas]


def agrupar(palavras, folga=6.0):
    """Junta palavras vizinhas (ex.: 'Ø12,7' + '(1/2)') num valor só, com o centro do grupo."""
    grupos = []
    for w in palavras:
        if grupos and w["x0"] - grupos[-1]["x1"] <= folga:
            g = grupos[-1]
            g["texto"] += " " + w["text"]
            g["x1"] = w["x1"]
        else:
            grupos.append({"texto": w["text"], "x0": w["x0"], "x1": w["x1"]})
    for g in grupos:
        g["c"] = (g["x0"] + g["x1"]) / 2
    return grupos


def distribuir(valores, centros):
    """Dá a cada coluna (centro) o valor cujo intervalo a contém (células mescladas)."""
    if not valores:
        return [None] * len(centros)
    cortes = [(a["c"] + b["c"]) / 2 for a, b in zip(valores, valores[1:])]
    saida = []
    for c in centros:
        i = sum(1 for k in cortes if c > k)
        saida.append(valores[i]["texto"])
    return saida


def fichas(caminho, padrao_modelo):
    """Lê todas as tabelas de especificação do PDF.

    `padrao_modelo` é a expressão regular dos códigos de modelo (ex.: r'^MV8-\\d+'),
    para reconhecer a linha "Modelo".
    Devolve [{modelo, cap_kw, pot_kw, liquido, gas, pagina}]."""
    rx = re.compile(padrao_modelo)
    achados = {}
    with pdfplumber.open(caminho) as pdf:
        for npag, pagina in enumerate(pdf.pages, 1):
            linhas = linhas_da_pagina(pagina)
            for i, linha in enumerate(linhas):
                modelos = [w for w in linha if rx.match(w["text"])]
                if len(modelos) < 1 or linha[0]["text"] != "Modelo":
                    continue
                centros = [(w["x0"] + w["x1"]) / 2 for w in modelos]
                # os dados começam meia coluna antes do centro do primeiro modelo
                meia = (centros[1] - centros[0]) / 2 if len(centros) > 1 else 40
                x_dados = min(centros[0] - meia, modelos[0]["x0"] - 10)
                kws, liq, gas = [], None, None
                for seg in linhas[i + 1:i + 60]:
                    if seg[0]["text"] == "Modelo" and any(rx.match(w["text"]) for w in seg):
                        break  # começou a tabela seguinte
                    rotulo = " ".join(w["text"] for w in seg if w["x1"] < x_dados)
                    dados = agrupar([w for w in seg if w["x0"] >= x_dados])
                    nums = [g for g in dados if RE_NUM.match(g["texto"])]
                    tubos = [g for g in dados if RE_TUBO.match(g["texto"])]
                    if re.search(r"\bkW\b", rotulo) and nums and len(kws) < 2:
                        kws.append(distribuir(nums, centros))
                    if tubos and "Líquido" in rotulo and liq is None:
                        liq = distribuir(tubos, centros)
                    if tubos and re.search(r"Gás|Sucção", rotulo) and gas is None:
                        gas = distribuir(tubos, centros)
                for k, m in enumerate(modelos):
                    nome = m["text"]
                    if nome in achados or not kws:
                        continue
                    try:
                        cap = numero(kws[0][k])
                        pot = numero(kws[1][k]) if len(kws) > 1 else 0.0
                    except (TypeError, ValueError):
                        continue
                    achados[nome] = {
                        "modelo": nome,
                        "cap_kw": cap,
                        "pot_kw": pot,
                        "liquido": liq[k] if liq else "",
                        "gas": gas[k] if gas else "",
                        "pagina": npag,
                    }
    return list(achados.values())


if __name__ == "__main__":
    print(json.dumps(fichas(sys.argv[1], sys.argv[2]), ensure_ascii=False, indent=1))



def valores_texto(linha, inicio):
    """Valores de uma linha do `pdftotext -layout` a partir da coluna `inicio`, com o centro de
    cada um (em caracteres). Dois espaços ou mais separam valores."""
    out = []
    for m in re.finditer(r"\S+(?: \S+)*", linha):
        if m.end() <= inicio:
            continue
        out.append({"texto": m.group(0), "c": (m.start() + m.end()) / 2})
    return out


def fichas_lg(caminho_txt):
    """Tabelas "Specifications" dos PDB da LG (Multi V), lidas do texto do `pdftotext -layout`
    (o PDF tem centenas de páginas; o texto é muito mais rápido). A linha "HP" dá as colunas, a
    linha "Combination Unit" o modelo; números no formato americano (22.4; 19,300).
    Devolve [{modelo, hp, cap_kw, pot_kw, liquido, gas, pagina}]."""
    us = lambda t: float(t.replace(",", ""))
    achados = {}
    paginas = open(caminho_txt, encoding="utf-8").read().split("\f")
    for npag, pagina in enumerate(paginas, 1):
        if "Cooling(Rated)" not in pagina:
            continue
        linhas = pagina.splitlines()
        i = next((k for k, l in enumerate(linhas) if re.match(r"^\s*HP\s{3,}\d", l)), None)
        if i is None:
            continue
        m = re.search(r"\d", linhas[i])
        hps = valores_texto(linhas[i], m.start() - 1)
        centros = [v["c"] for v in hps]
        inicio = m.start() - 12  # os valores podem começar um pouco antes do número do HP
        modelos = cap = pot = liq = gas = None
        for l in linhas[i + 1:]:
            rot = l[:inicio]
            dados = lambda: distribuir(valores_texto(l, inicio), centros)
            if "Combination Unit" in rot and modelos is None:
                modelos = dados()
            elif re.search(r"\bkW\s*$", rot) and cap is None:
                cap = dados()
            # potência de entrada: a linha "Cooling  kW" (a de capacidade é "Cooling(Rated)")
            if re.search(r"Cooling\s+kW", rot) and pot is None:
                pot = dados()
            if "Liquid Pipe" in rot and liq is None:
                liq = dados()
            if "Gas Pipe" in rot and gas is None:
                gas = dados()
        if not (modelos and cap and pot):
            continue
        for k, nome in enumerate(modelos):
            if not nome or nome in achados:
                continue
            try:
                achados[nome] = {"modelo": nome, "hp": int(hps[k]["texto"]), "cap_kw": us(cap[k]),
                                 "pot_kw": us(pot[k]), "liquido": liq[k] if liq else "",
                                 "gas": gas[k] if gas else "", "pagina": npag}
            except (ValueError, IndexError, TypeError):
                pass
    return list(achados.values())


# ---------------------------------------------------------------------------------------------
# Leitor genérico de tabelas "modelos em colunas" no texto do `pdftotext -layout`
# ---------------------------------------------------------------------------------------------

def numero_misto(t):
    """Número em formato brasileiro ou americano: '22,4', '22.4', '1.234,5', '76,400' (milhar)."""
    t = t.strip().replace(" ", "")
    if "," in t and "." in t:
        if t.rfind(",") > t.rfind("."):
            t = t.replace(".", "").replace(",", ".")
        else:
            t = t.replace(",", "")
    elif "," in t:
        t = t.replace(",", ".")
    return float(t)


def _rotulo(linha, inicio):
    """O texto à esquerda da área de dados (onde ficam rótulo e unidade)."""
    return re.sub(r"\s+", " ", linha[:max(inicio, 0)]).strip()


def tabela_layout(caminho_txt, rx_modelo, campos, rx_cabecalho=r"(?i)^\s*(model(o|\s+name)?|nome do modelo)\b",
                  janela=2, alcance=120):
    """Lê tabelas de especificação com os modelos em colunas.

    `rx_modelo`: expressão dos códigos de modelo (as colunas). A linha de cabeçalho é a que casa
    `rx_cabecalho` e tem ao menos um modelo. Cada campo é `nome: (rx_proprio, rx_janela, rx_unidade)`:
    a linha de valores tem de ter, no próprio rótulo, `rx_proprio` (ou None) e a unidade `rx_unidade`
    no fim do rótulo (ou None), e as linhas vizinhas (± `janela`) têm de casar `rx_janela` (ou None).
    Vale a primeira linha que casar depois do cabeçalho. Células mescladas são repartidas pela
    posição (ver `distribuir`).

    Devolve {modelo: {campo: texto}} na ordem em que os modelos aparecem.
    """
    rxm = re.compile(rx_modelo)
    rxc = re.compile(rx_cabecalho)
    saida = {}
    for pagina in open(caminho_txt, encoding="utf-8").read().split("\f"):
        linhas = pagina.splitlines()
        for i, l in enumerate(linhas):
            modelos = [m for m in re.finditer(r"\S+", l) if rxm.match(m.group(0))]
            if not modelos or not rxc.search(l):
                continue
            centros = [(m.start() + m.end()) / 2 for m in modelos]
            meia = (centros[1] - centros[0]) / 2 if len(centros) > 1 else 10
            inicio = int(min(centros[0] - meia, modelos[0].start() - 2))
            fim = min(len(linhas), i + alcance)
            # o bloco acaba no próximo cabeçalho de modelos
            for k in range(i + 1, fim):
                if rxc.search(linhas[k]) and any(rxm.match(t) for t in linhas[k].split()):
                    fim = k
                    break
            rotulos = [_rotulo(x, inicio) for x in linhas]
            achado = {}
            for k in range(i + 1, fim):
                proprio = rotulos[k]
                viz = " ".join(rotulos[max(i + 1, k - janela):min(fim, k + janela + 1)])
                for nome, (rp, rj, ru) in campos.items():
                    if nome in achado:
                        continue
                    if rp and not re.search(rp, proprio):
                        continue
                    if rj and not re.search(rj, viz):
                        continue
                    if ru and not re.search(ru + r"\s*$", proprio):
                        continue
                    vals = valores_texto(linhas[k], inicio)
                    if not vals:
                        continue
                    achado[nome] = distribuir(vals, centros)
            for j, m in enumerate(modelos):
                # o mesmo modelo pode aparecer em mais de um bloco (ex.: dados elétricos numa
                # página, tubulação na outra): junta, sem trocar o que já foi lido
                atual = saida.setdefault(m.group(0), {})
                for c, v in achado.items():
                    if v and v[j] and c not in atual:
                        atual[c] = v[j]
    return saida


def primeiro_numero(t):
    """Primeiro número de um texto ('200[220] (656[722])' → 200.0); None se não houver."""
    m = re.search(r"\d[\d.,]*", t or "")
    return numero_misto(m.group(0).rstrip(".,")) if m else None
