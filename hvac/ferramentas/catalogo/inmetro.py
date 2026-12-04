"""Leitor da tabela do PBE/Inmetro de condicionadores de ar (PDF gerado do Excel).

O PDF vem em dois leiautes:
  (a) todas as colunas na mesma página (o arquivo "-2025");
  (b) o Excel dividido em duas metades: as N primeiras páginas têm as colunas da esquerda e as N
      seguintes as da direita, linha a linha na mesma ordem (o arquivo principal).
`ler()` devolve uma lista de linhas com os nomes de coluna abaixo; `familias()` agrupa por marca e
tipo no formato do catálogo do Eng HVAC.
"""
import re

import pdfplumber

# Marcas que ficam em maiúsculas (siglas); as outras vão para "Título".
SIGLAS = {"LG", "HQ", "TCL", "VG", "PSG", "MDX", "AZ", "EOS", "VIX"}
# Grafias diferentes da mesma marca na tabela.
APELIDOS = {"FUJITSU/AIRSTAGE": "Fujitsu", "AIRSTAGE": "Fujitsu", "TECHFRIO POP": "Techfrio",
            "MARA!": "Mara", "BRITÂNIA": "Britânia"}
# Tipo da tabela → categoria do catálogo. Janela fica de fora (o cadastro não tem esse tipo).
CATEGORIAS = {"Split Hi-Wall": "Split hi-wall", "Split Cassete": "Split cassete",
              "Split Piso-teto": "Split piso-teto"}


# Diâmetros e limites da linha que a tabela do Inmetro não traz, tirados dos manuais dos fabricantes.
# Cada regra vale para os conjuntos cujo modelo (interna / externa) casa `rx`.
COMPLEMENTOS = [
    # Carrier Split Cassette Inverter R-32: manual 25609186 (40KVQD18/24/28), item 6.1
    {"fabricante": "Carrier", "rx": r"^40KVQO?D18", "liq": "Ø6,35 (1/4)", "gas": "Ø12,70 (1/2)",
     "comprimento": 30, "desnivel": 20, "doc": "manual Carrier 25609186 (40KVQD18/24/28)"},
    {"fabricante": "Carrier", "rx": r"^40KVQO?D(24|28)", "liq": "Ø6,35 (1/4)", "gas": "Ø15,87 (5/8)",
     "comprimento": 30, "desnivel": 20, "doc": "manual Carrier 25609186 (40KVQD18/24/28)"},
    # manual 25609182 (40KVQD36/48/60), item 6.1: sucção para até 20 m equivalentes
    {"fabricante": "Carrier", "rx": r"^40KVQO?D36", "liq": "Ø9,52 (3/8)", "gas": "Ø15,87 (5/8)",
     "comprimento": 30, "desnivel": 10, "doc": "manual Carrier 25609182 (40KVQD36/48/60); 20–30 m: sucção Ø19,05"},
    {"fabricante": "Carrier", "rx": r"^40KVQO?D48", "liq": "Ø9,52 (3/8)", "gas": "Ø19,05 (3/4)",
     "comprimento": 30, "desnivel": 10, "doc": "manual Carrier 25609182 (40KVQD36/48/60)"},
    {"fabricante": "Carrier", "rx": r"^40KVQO?D60", "liq": "Ø9,52 (3/8)", "gas": "Ø19,05 (3/4)",
     "comprimento": 30, "desnivel": 10, "doc": "manual Carrier 25609182 (40KVQD36/48/60); 20–30 m: sucção Ø22,23"},
]


def complementar(fabricante, item):
    """Aplica a primeira regra de `COMPLEMENTOS` que casar com o modelo (altera `item`)."""
    for c in COMPLEMENTOS:
        if c["fabricante"] == fabricante and re.match(c["rx"], item["modelo"]):
            item.update({"tubo_liquido": c["liq"], "tubo_succao": c["gas"],
                         "comprimento_max_m": c["comprimento"], "desnivel_max_m": c["desnivel"]})
            item["observacao"] += f" · linha pelo {c['doc']}"
            return


def _linhas(pagina):
    """Células de todas as tabelas da página, sem quebras de linha."""
    out = []
    for t in pagina.extract_tables():
        for r in t:
            out.append([(c or "").replace("\n", " ").strip() for c in r])
    return out


def _eh_registro(s):
    """O número de registro do Inmetro ("011666/2023") fecha cada linha de dados."""
    return "/" in s and any(ch.isdigit() for ch in s)


def _montar(e, d):
    """`e` = 15 colunas da esquerda; `d` = colunas da direita (desde a capacidade a 35 °C)."""
    return {
        "marca": e[0], "modelo": e[1], "tipo": e[3], "interna": e[4], "externa": e[5],
        "funcao": e[6], "tensao": e[7], "rotacao": e[8], "fluido": e[9] or e[10],
        "cap_btuh": e[12], "cap_w": e[13], "pot_35_total_w": d[1] if len(d) > 1 else "",
        "idrs": d[-5], "classe": d[-3], "status": d[-2], "registro": d[-1],
    }


def ler(caminho):
    """Lê o PDF inteiro e devolve as linhas de dados."""
    saida = []
    with pdfplumber.open(caminho) as pdf:
        n = len(pdf.pages)
        largo = any(len(r) >= 25 for r in _linhas(pdf.pages[1]))
        if largo:
            for k in range(n):
                for r in _linhas(pdf.pages[k]):
                    if len(r) >= 25 and _eh_registro(r[-1]):
                        saida.append(_montar(r[:15], r[15:]))
            return saida
        meio = next(i for i in range(1, n) if "Classificação PBE" in (pdf.pages[i].extract_text() or ""))
        for k in range(meio):
            e = [r for r in _linhas(pdf.pages[k]) if len(r) >= 14 and r[0] not in ("Marca", "ATENÇÃO:")]
            d = [r for r in _linhas(pdf.pages[meio + k]) if len(r) >= 8 and _eh_registro(r[-1])]
            if len(e) != len(d):
                continue  # página desalinhada: melhor perder a página que trocar os números
            saida += [_montar(a, b) for a, b in zip(e, d)]
    return saida


def _num(t):
    """'10548', '1.5', '3516,0' → float (a tabela mistura os formatos)."""
    t = t.strip().replace(" ", "")
    if "," in t and "." in t:
        t = t.replace(".", "").replace(",", ".")
    return float(t.replace(",", "."))


def marca(nome):
    """Nome da marca como aparece no programa."""
    n = re.sub(r"\s+", " ", nome.strip().upper())
    if n in APELIDOS:
        return APELIDOS[n]
    if n in SIGLAS:
        return n
    return n.title()


def tensao(t):
    """'220 (monofásico/bifás ico)' → '220 V'; '380 (trifásico)' → '380 V trifásico'."""
    v = re.match(r"[\d\-/]+", t.strip())
    txt = (v.group(0).replace("-", "/") + " V") if v else t
    return txt + (" trifásico" if "trif" in t else "")


def modelo(r):
    """'interna / externa' quando a tabela dá as duas; senão o modelo comercial."""
    i, e = r["interna"].replace(" ", ""), r["externa"].replace(" ", "")
    if i and e:
        return f"{i} / {e}"
    return re.sub(r"\s+", "", r["modelo"])


def familias(linhas):
    """Agrupa as linhas por marca e tipo, no formato das famílias do catálogo."""
    grupos = {}
    for r in linhas:
        cat = CATEGORIAS.get(r["tipo"])
        if not cat or r["status"] != "Ativo":
            continue
        try:
            btu, w, pot = _num(r["cap_btuh"]), _num(r["cap_w"]), _num(r["pot_35_total_w"])
        except ValueError:
            continue
        if btu < w:  # colunas trocadas pelo fornecedor (acontece em poucas linhas)
            btu, w = w, btu
        if abs(w - btu * 0.29307) > 0.1 * w:
            w = btu * 0.29307  # W incoerente com o Btu/h: vale o Btu/h, que é o nominal
        obs = " · ".join(x for x in [
            r["funcao"].replace("Quente/Frio", "quente/frio").replace("Frio", "só frio"),
            tensao(r["tensao"]), r["fluido"].upper(),
            "inverter" if "Variável" in r["rotacao"] else "rotação fixa",
            f"{btu:,.0f} Btu/h".replace(",", "."),
            f"IDRS {r['idrs'].replace('.', ',')}" if r["idrs"] else "",
            f"classe {r['classe']}" if r["classe"] else "",
            f"registro Inmetro {r['registro']}",
        ] if x)
        chave = (marca(r["marca"]), cat)
        lista = grupos.setdefault(chave, [])
        if any(x["modelo"] == modelo(r) for x in lista):
            continue  # o mesmo conjunto registrado duas vezes (ex.: 220 V e bivolt): fica o primeiro
        lista.append({
            "modelo": modelo(r), "capacidade_kw": round(w / 1000, 3),
            "potencia_kw": round(pot / 1000, 3), "observacao": obs,
        })
    for (m, _), ms in grupos.items():
        for item in ms:
            complementar(m, item)
    return [{"fabricante": m, "linha": cat, "categoria": cat, "tipo": "evaporadora",
             "observacao": "Conjunto split (evaporadora + condensadora) etiquetado pelo PBE/Inmetro. "
                           "Capacidade nominal de refrigeração e potência a 35 °C em carga total. "
                           "Diâmetros, limites da linha e dreno: veja o manual do fabricante.",
             "modelos": sorted(ms, key=lambda x: (x["capacidade_kw"], x["modelo"]))}
            for (m, cat), ms in sorted(grupos.items())]
