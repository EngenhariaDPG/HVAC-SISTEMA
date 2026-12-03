#!/usr/bin/env python3
"""Extrai da planilha de carga térmica (método Carrier) as entradas efetivas e os resultados de cada
ambiente, para o teste de referência do Eng HVAC (hvac/testes/referencia).

A planilha original não entra no repositório (tem dados de cliente). Rode este script com a planilha
convertida para .xlsx (LibreOffice: `soffice --headless --convert-to xlsx arquivo.xls`):

    python3 hvac/ferramentas/extrair_referencia.py planilha.xlsx saida.json

As linhas são achadas pelo rótulo da coluna A, porque as abas C1..Cn têm layouts diferentes.
Só usa openpyxl.
"""
import json
import re
import sys

import openpyxl

ORIENTACOES = ["SUL", "SUDESTE", "LESTE", "NORDESTE", "NORTE", "NOROESTE", "OESTE", "SUDOESTE"]
HORAS = list(range(2, 26))  # colunas B..Y = 6 h .. 5 h


def num(v):
    """Valor numérico da célula (vazio ou texto vira 0)."""
    return float(v) if isinstance(v, (int, float)) else 0.0


class Aba:
    """Uma aba de cálculo com a versão de fórmulas e a de valores lado a lado."""

    def __init__(self, f, v):
        self.f, self.v = f, v
        self.rotulos = [(r, str(f.cell(r, 1).value or "").strip()) for r in range(1, f.max_row + 1)]

    def linha(self, prefixo, depois=0):
        """Primeira linha (após `depois`) cujo rótulo começa com `prefixo`."""
        for r, a in self.rotulos:
            if r > depois and a.upper().startswith(prefixo.upper()):
                return r
        raise KeyError(prefixo)

    def val(self, r, c):
        return num(self.v.cell(r, c).value)

    def formula(self, r, c):
        return str(self.f.cell(r, c).value or "")

    def refs(self, r, c):
        """Células ($X$n ou X$n) citadas pela fórmula de (r, c), como (coluna, linha)."""
        return [(col, int(lin)) for col, lin in re.findall(r"\$?([A-Z]+)\$(\d+)", self.formula(r, c))]

    def ref_valor(self, r, c, ordem):
        """Valor da `ordem`-ésima célula (contando de 1) citada pela fórmula de (r, c)."""
        col, lin = self.refs(r, c)[ordem - 1]
        return num(self.v[f"{col}{lin}"].value)

    def horas(self, r):
        return [self.val(r, c) for c in HORAS]


def extrair(aba: Aba, nome: str) -> dict:
    a = aba
    ext = a.linha("EXTERNA")
    inte = a.linha("INTERNA")
    sup = a.linha("INSUFLAMENTO")
    amb = {
        "nome": nome,
        "condicoes": {
            "tbs_ext": a.val(ext, 2), "ur_ext": a.val(ext, 5),
            "tbs_int": a.val(inte, 2), "ur_int": a.val(inte, 5),
            "tbs_insuflamento": a.val(sup, 2),
        },
        "fatores": {
            "persiana": a.val(a.linha("Fator para  p"), 3),
            "marco": a.val(a.linha("Fator para marco"), 3),
            "altitude": a.val(a.linha("Fator insola"), 3),
        },
        "u": {
            "concreto": a.val(a.linha("Concreto"), 3),
            "tijolo": a.val(a.linha("Tijolo"), 3),
            "vidro": a.val(a.linha("COEFICIENTE", a.linha("VIDROS")), 5),
            "teto": a.val(a.linha("COEFICIENTE", a.linha("TETOS")), 5),
            "telhado": a.val(a.linha("COEFICIENTE", a.linha("TELHADOS")), 5),
            "porta": a.val(a.linha("COEFICIENTE", a.linha("PORTAS")), 5),
        },
        "fachadas": [],
    }
    # fachadas externas: um bloco por orientação
    r = 0
    while True:
        try:
            r = a.linha("PAREDES EXTERNAS", r)
        except KeyError:
            break
        ori = next((str(a.v.cell(r, c).value).strip().upper() for c in range(2, 10)
                    if str(a.v.cell(r, c).value or "").strip().upper() in ORIENTACOES), None)
        ar = a.linha("ÁREA", r)
        amb["fachadas"].append({"orientacao": ori, "alvenaria": a.val(ar, 4), "vidro": a.val(ar, 5)})
    pi = a.linha("PAREDES INTERNAS")
    ar = a.linha("ÁREA", pi)
    # o U que a fórmula da parede interna usa de fato (a aba aponta para "Concreto" ou "Tijolo")
    u_pi = a.ref_valor(a.linha("TRANS. ALV", pi), 2, 3)
    amb["parede_interna"] = {"alvenaria": a.val(ar, 4), "vidro": a.val(ar, 5),
                             "dt": a.val(a.linha("DIFERENCIAL DE PAREDE", pi), 4), "u": u_pi}
    pz = a.linha("PISO")
    amb["piso"] = {"area": a.val(a.linha("ÁREA", pz), 3), "dt": a.val(a.linha("DIFERENCIAL INTERNA", pz), 2)}
    pt = a.linha("PORTAS", pz)
    amb["portas"] = {"area": a.val(a.linha("ÁREA", pt), 3), "dt": a.val(a.linha("DIFERENCIAL DE PAREDE", pt), 4)}
    te = a.linha("TETO", pt)
    lt, ct, at = a.linha("LARGURA", te), a.linha("COMPRIMENTO", te), a.linha("ÁREA", te)
    amb["teto"] = {"area": a.val(at, 3), "ensolarado": a.val(lt, 7), "sombra": a.val(ct, 7),
                   "interno": a.val(at, 7), "dt_interno": a.val(at, 9)}
    th = a.linha("TELHADOS", te)
    lh, ch, ah = a.linha("LARGURA", th), a.linha("COMPRIMENTO", th), a.linha("ÁREA", th)
    amb["telhado"] = {"area": a.val(ah, 3), "ensolarado": a.val(lh, 7), "sombra": a.val(ch, 7)}
    ps = a.linha("PESSOAS", th)
    npes = a.linha("NO PESSOAS", ps)
    pessoas_h = a.horas(npes)
    amb["pessoas"] = {"quantidade": max(pessoas_h), "calor_total": a.val(a.linha("CALOR", ps), 3),
                      "perfil": [p / max(pessoas_h) if max(pessoas_h) else 0 for p in pessoas_h]}
    il = a.linha("ILUMINAÇÃO", npes)
    cil = a.linha("CALOR", il)
    amb["iluminacao"] = {"w_m2": a.val(cil, 2), "area": a.val(cil, 3), "fator_lampada": a.val(cil, 4),
                         "fator_reator": a.val(cil, 5),
                         "perfil": a.horas(a.linha("Perfil de Uso", cil)),
                         "conversao_dupla": "0.23885" in a.formula(a.linha("CALOR ILUM", cil), 2)}
    eq = a.linha("EQUIPAMENTO", cil)
    amb["equipamentos"] = {"potencia_w": a.val(a.linha("Potencia", eq), 2),
                           "perfil": a.horas(a.linha("Perfil de Demanda", eq))}
    amb["ar_externo_m3h_pessoa"] = a.val(a.linha("AR DE RENOVA"), 3)
    amb["fator_seguranca_pct"] = a.val(a.linha("Carga térmica Final"), 5)
    # resultados esperados (antes do fator de segurança; os componentes vêm da tabela-resumo)
    comp, comp_linhas = {}, {}
    r0 = a.linha("SUL (Alvenaria)")
    for r in range(r0, r0 + 26):
        rot = str(a.f.cell(r, 1).value or "").strip().upper()
        if rot:
            comp[rot] = a.horas(r)
            comp_linhas[rot] = r
    tot = a.linha("TOTAL", r0)
    sens = a.linha("CALOR SENSÍVEL, kcal/h")
    lat = a.linha("CALOR LATENTE, kcal/h")
    vaz = a.linha("VAZÃO DE AR INS")
    amb["desvios"] = desvios(a, comp_linhas)
    amb["esperado"] = {
        "componentes_kcal_h": comp,
        "total_kcal_h": a.horas(tot),
        "sensivel_kcal_h": a.horas(sens),
        "latente_kcal_h": a.horas(lat),
        "insuflamento_m3_h": a.horas(vaz),
    }
    return amb


def desvios(a: Aba, comp_linhas: dict) -> list:
    """Componentes em que a fórmula da aba foge do método (referência errada, conta repetida).

    Confere, para cada fachada, se a linha-resumo soma as linhas do próprio bloco e se o bloco lê a
    linha certa das tabelas (insolação e diferença de temperatura da mesma orientação). Confere
    também a dupla conversão de W para kcal/h na iluminação. O teste do motor não compara esses
    componentes: são erros da planilha, não do método.
    """
    saida = []
    ins0 = a.linha("SUL")  # 1ª tabela: insolação
    dt0 = a.linha("SUL", ins0)  # 2ª tabela: diferença de temperatura equivalente
    r = 0
    while True:
        try:
            r = a.linha("PAREDES EXTERNAS", r)
        except KeyError:
            break
        ori = next((str(a.v.cell(r, c).value).strip().upper() for c in range(2, 10)
                    if str(a.v.cell(r, c).value or "").strip().upper() in ORIENTACOES), None)
        k = ORIENTACOES.index(ori)
        ri, ra, rv = a.linha("INSOLA", r), a.linha("TRANS. ALV", r), a.linha("TRANS. VIDRO", r)
        area = a.linha("ÁREA", r)
        lin = lambda r_, c_=2: {l for _, l in a.refs(r_, c_)}  # noqa: E731 (atalho local)
        certo_vid = (
            {area, ins0 + k} <= lin(ri)
            and {area, dt0 + k} <= lin(rv)
            and lin(comp_linhas[f"{ori} (VIDROS)"]) == {ri, rv}
        )
        certo_alv = (
            {area, dt0 + k} <= lin(ra)
            and lin(comp_linhas[f"{ori} (ALVENARIA)"]) == {ra}
        )
        if not certo_vid:
            saida.append(f"{ori} (VIDROS)")
        if not certo_alv:
            saida.append(f"{ori} (ALVENARIA)")
    if "0.23885" in a.formula(a.linha("CALOR ILUM"), 2):
        saida.append("ILUMINAÇÃO")
    # linha com número digitado no lugar da fórmula em alguma hora (célula sobrescrita à mão)
    linhas = dict(comp_linhas, LATENTE=a.linha("CALOR LATENTE, kcal/h"))
    for nome, r in linhas.items():
        if nome not in saida and any(not a.formula(r, c).startswith("=") for c in HORAS):
            saida.append(nome)
    return saida


def main():
    origem, destino = sys.argv[1], sys.argv[2]
    wf = openpyxl.load_workbook(origem, data_only=False)
    wv = openpyxl.load_workbook(origem, data_only=True)
    proj = wv["PROJETO"]
    ambientes = []
    i = 1
    while f"C{i}" in wf.sheetnames:
        nome = str(proj.cell(5 + i, 2).value or f"Ambiente {i}").strip()
        ambientes.append(extrair(Aba(wf[f"C{i}"], wv[f"C{i}"]), nome))
        i += 1
    # simultaneidade: soma hora a hora (aba Geral - 1, linha de TR)
    saida = {
        "obra": "Laboratório Veterinário (1º pavimento)",
        "metodo": "Carrier, 20° de latitude sul, 20 de fevereiro / 20 de outubro",
        "horas": [6 + k if 6 + k <= 24 else 6 + k - 24 for k in range(24)],
        "ambientes": ambientes,
        "esperado_projeto": {"soma_tr": num(proj["J32"].value), "simultaneo_tr": num(proj["J33"].value)},
    }
    with open(destino, "w", encoding="utf-8") as f:
        json.dump(saida, f, ensure_ascii=False, indent=1)
    print(f"{len(ambientes)} ambientes → {destino}")


if __name__ == "__main__":
    main()
