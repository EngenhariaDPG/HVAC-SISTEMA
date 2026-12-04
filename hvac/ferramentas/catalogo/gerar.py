"""Gera o catálogo de fabricantes do Eng HVAC (`hvac/dados/catalogo/*.json`) a partir de
documentos públicos da internet: a tabela do PBE/Inmetro (todos os splits etiquetados no Brasil)
e os manuais de projeto e catálogos técnicos dos fabricantes.

Os PDFs NÃO entram no repositório (direito autoral dos fabricantes): este script baixa cada um
para uma pasta temporária, extrai só os números e grava um JSON por documento, com a fonte (URL e
data). O que não sai de forma automática (limites de tubulação, tabela de diâmetros por
capacidade) está escrito à mão abaixo, sempre com o número da tabela do manual de onde veio.

Uso:  python3 -I hvac/ferramentas/catalogo/gerar.py [--cache /tmp/eng-hvac-catalogo]

Requisitos: pdfplumber e pdftotext (poppler-utils).

Para acrescentar um documento: escreva uma função `fonte_xxx()` que devolva o dicionário no
formato descrito em `hvac/dados/catalogo/LEIA-ME.md` e ponha-a na lista `FONTES` no fim do arquivo.
"""
import argparse
import datetime
import json
import os
import re
import subprocess
import sys
import urllib.parse
import urllib.request

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import fichas  # noqa: E402  (leitor das tabelas de especificação)
import inmetro  # noqa: E402  (leitor da tabela do PBE)

RAIZ = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))
SAIDA = os.path.join(RAIZ, "hvac", "dados", "catalogo")
HOJE = datetime.date.today().isoformat()
CACHE = "/tmp/eng-hvac-catalogo"

# 1 kW = 860 kcal/h (o mesmo `KCAL_H_POR_W` de `hvac-units`, usado no programa todo).
KCAL_H_POR_KW = 860.0


# ---------------------------------------------------------------------------------------------
# Download
# ---------------------------------------------------------------------------------------------

def baixar(url):
    """Baixa `url` para o cache (uma vez só) e devolve o caminho local."""
    os.makedirs(CACHE, exist_ok=True)
    nome = urllib.parse.unquote(url.rstrip("/").split("/")[-1])
    if nome in ("file", "@@download"):
        nome = urllib.parse.unquote(url.split("/")[-3])
    nome = re.sub(r"[^\w.\-]", "_", nome)
    destino = os.path.join(CACHE, nome)
    if not os.path.exists(destino):
        print("baixando", url, file=sys.stderr)
        req = urllib.request.Request(url, headers={"User-Agent": "Mozilla/5.0 (Eng HVAC catalogo)"})
        with urllib.request.urlopen(req, timeout=300) as r, open(destino, "wb") as f:
            f.write(r.read())
    return destino


def texto_layout(pdf):
    """Texto do PDF com a posição das colunas preservada (`pdftotext -layout`), em cache."""
    txt = pdf[:-4] + ".txt"
    if not os.path.exists(txt):
        subprocess.run(["pdftotext", "-layout", pdf, txt], check=True, stderr=subprocess.DEVNULL)
    return txt


# ---------------------------------------------------------------------------------------------
# Tabelas de tubulação VRF (escritas à mão a partir dos manuais)
# ---------------------------------------------------------------------------------------------

def faixas_por_kw(linhas, carga_g_m):
    """Monta as faixas de `DadosVrf` a partir de [(até_kW, gás, líquido, kit)].

    `até_kW` é o limite superior (exclusivo no manual: "< 16,8 kW"); `None` = sem limite.
    A carga adicional por metro vem da tabela de carga do manual, pelo diâmetro do líquido."""
    faixas = []
    for ate_kw, gas, liquido, kit in linhas:
        dn = re.match(r"Ø?\s*([\d,\.]+)", liquido).group(1).replace(",", ".")
        faixas.append({
            "ate_kcal_h": round((ate_kw if ate_kw else 10000.0) * KCAL_H_POR_KW, 1),
            "liquido": liquido, "gas": gas, "derivacao": kit,
            "carga_g_m": carga_g_m.get(round(float(dn), 1), 0.0),
        })
    return faixas


# Midea Carrier, R-410A: carga adicional por metro de tubo de líquido (Tabela 3-8.1 do manual
# de projeto V8; igual no VC Max, V8S, V8 Easy Fit e V6-i). Chave: diâmetro externo em mm.
CARGA_MIDEA = {6.4: 22.0, 9.5: 57.0, 12.7: 110.0, 15.9: 170.0, 19.1: 260.0, 22.2: 360.0,
               25.4: 520.0, 28.6: 680.0}
# Mini V6 Dura e Atom: 9,53 mm leva 0,054 kg/m (Tabela 3-6.1 desses manuais).
CARGA_MIDEA_MINI = {**CARGA_MIDEA, 9.5: 54.0}

# Midea V8 / V8S / VC Max / Easy Fit: Tabela 3-4.6 "Tubulação principal (L2 a L10) e kits de
# junta de derivação interna", por índice de capacidade (kW × 10) a jusante.
TUBOS_MIDEA_GRANDE = [
    (16.8, "Ø15,9 (5/8)", "Ø9,52 (3/8)", "FQZHN-01D"),
    (22.4, "Ø19,1 (3/4)", "Ø9,52 (3/8)", "FQZHN-01D"),
    (33.0, "Ø22,2 (7/8)", "Ø9,52 (3/8)", "FQZHN-02D"),
    (47.0, "Ø28,6 (1-1/8)", "Ø12,7 (1/2)", "FQZHN-03D"),
    (71.0, "Ø28,6 (1-1/8)", "Ø15,9 (5/8)", "FQZHN-03D"),
    (104.0, "Ø31,8 (1-1/4)", "Ø19,1 (3/4)", "FQZHN-03D"),
    (154.0, "Ø38,1 (1-1/2)", "Ø19,1 (3/4)", "FQZHN-04D"),
    (190.0, "Ø41,3 (1-5/8)", "Ø19,1 (3/4)", "FQZHN-05D"),
    (235.0, "Ø44,5 (1-3/4)", "Ø22,2 (7/8)", "FQZHN-05D"),
    (250.0, "Ø50,8 (2)", "Ø22,2 (7/8)", "FQZHN-06D"),
    (302.4, "Ø50,8 (2)", "Ø25,4 (1)", "FQZHN-06D"),
    (None, "Ø54,0 (2-1/8)", "Ø28,6 (1-1/8)", "FQZHN-07D"),
]

# Midea V6-i Side Discharge: Tabela 3-3.4 do manual de projeto.
TUBOS_MIDEA_V6I = [
    (16.6, "Ø15,9 (5/8)", "Ø9,5 (3/8)", "FQZHN-01D"),
    (23.0, "Ø19,1 (3/4)", "Ø9,5 (3/8)", "FQZHN-01D"),
    (33.0, "Ø22,2 (7/8)", "Ø9,5 (3/8)", "FQZHN-02D"),
    (None, "Ø25,4 (1)", "Ø12,7 (1/2)", "FQZHN-03D"),
]

# Mini V6 Dura / Atom: Tabela 3-3.4 (Mini) e 3-3.7 (Atom), por capacidade a jusante.
TUBOS_MIDEA_MINI = [
    (16.0, "Ø15,9 (5/8)", "Ø9,53 (3/8)", "FQZHN-01D"),
    (None, "Ø19,1 (3/4)", "Ø9,53 (3/8)", "FQZHN-01D"),
]

# LG Multi V 5: "Refrigerant pipe diameter from branch to branch (B,C,D)" do PDB (o kit de
# derivação depende do conjunto; o PDB lista ARBLN01621…23220 sem faixa — fica em branco).
CARGA_LG = {6.4: 22.0, 9.5: 61.0, 12.7: 118.0, 15.9: 173.0, 19.1: 266.0, 22.2: 354.0,
            25.4: 480.0}
TUBOS_LG = [
    (5.6, "Ø12,7 (1/2)", "Ø6,35 (1/4)", ""),
    (16.0, "Ø15,88 (5/8)", "Ø9,52 (3/8)", ""),
    (22.4, "Ø19,05 (3/4)", "Ø9,52 (3/8)", ""),
    (33.6, "Ø22,2 (7/8)", "Ø9,52 (3/8)", ""),
    (50.4, "Ø28,58 (1-1/8)", "Ø12,7 (1/2)", ""),
    (67.2, "Ø28,58 (1-1/8)", "Ø15,88 (5/8)", ""),
    (72.8, "Ø34,9 (1-3/8)", "Ø15,88 (5/8)", ""),
    (100.8, "Ø34,9 (1-3/8)", "Ø19,05 (3/4)", ""),
    (173.6, "Ø41,3 (1-5/8)", "Ø19,05 (3/4)", ""),
    (184.8, "Ø41,3 (1-5/8)", "Ø22,2 (7/8)", ""),
    (None, "Ø53,98 (2-1/8)", "Ø22,2 (7/8)", ""),
]


def dados_vrf(total, maior, apos, desnivel, internas, tubos, carga, taxa=(50.0, 130.0)):
    """`DadosVrf` do Eng HVAC. O desnível é o menor dos dois do manual (condensadora acima ou
    abaixo), a favor da segurança; a observação da família diz os dois."""
    return {"taxa_min_pct": taxa[0], "taxa_max_pct": taxa[1], "total_max_m": total,
            "maior_max_m": maior, "apos_primeira_max_m": apos, "desnivel_max_m": desnivel,
            "desnivel_internas_max_m": internas, "faixas": faixas_por_kw(tubos, carga)}


def modelos_vrf(lidos):
    """Converte o que `fichas` leu para o formato dos modelos do catálogo."""
    return [{"modelo": m["modelo"], "capacidade_kw": m["cap_kw"], "potencia_kw": m["pot_kw"],
             "tubo_liquido": m.get("liquido", ""), "tubo_succao": m.get("gas", ""),
             "observacao": f"{m['hp']} HP" if m.get("hp") else ""} for m in lidos]


# ---------------------------------------------------------------------------------------------
# Fontes
# ---------------------------------------------------------------------------------------------

URL_INMETRO = ("https://www.gov.br/inmetro/pt-br/assuntos/regulamentacao/avaliacao-da-conformidade/"
               "programa-brasileiro-de-etiquetagem/tabelas-de-eficiencia-energetica/condicionadores-de-ar/"
               "condicionadores-de-ar.pdf/@@download/file")
CARRIER = "https://carrierdobrasil.com.br/wp-content/uploads/"
LG = "https://www.lg.com/content/dam/channelbtb/lgcom/br/business/download/airsolution/"


def fonte(id_, fabricante, documento, url, familias):
    """Cabeçalho comum de um arquivo do catálogo."""
    return {"fonte": {"id": id_, "fabricante": fabricante, "documento": documento, "url": url,
                      "consultado_em": HOJE}, "familias": familias}


def fonte_inmetro():
    """Todos os splits etiquetados pelo PBE/Inmetro (hi-wall, piso-teto, cassete)."""
    linhas = inmetro.ler(baixar(URL_INMETRO))
    return fonte("inmetro-pbe", "Vários", "PBE/Inmetro — Tabela de eficiência energética de "
                 "condicionadores de ar", URL_INMETRO, inmetro.familias(linhas))


def familia_midea(pdf_url, padrao, fabricante, linha, obs, vrf, por_modelo=None):
    """Uma família VRF Midea Carrier lida de um manual de projeto."""
    lidos = fichas.fichas(baixar(pdf_url), padrao)
    modelos = modelos_vrf(lidos)
    for m in modelos:
        if por_modelo:
            m["vrf"] = por_modelo(m["modelo"])  # limites próprios deste tamanho
    return {"fabricante": fabricante, "linha": linha, "categoria": "VRF", "tipo": "condensadora_vrf",
            "observacao": obs, "vrf": vrf, "modelos": modelos}


def fonte_midea_v8():
    """Midea V8 (220 V e 380 V) e V8S: manuais de projeto das unidades centrais."""
    obs = ("Manual de projeto, Tabela 3-4.4: total ≤ 1100 m (com os principais internos em dobro); "
           "UT mais distante ≤ 220 m real / 260 m equivalente; após a 1ª derivação ≤ 40 m (até 120 m "
           "nas condições do requisito 3); desnível UC–UT ≤ 110 m; entre UTs ≤ 40 m. Proporção de "
           "combinação 50–130 %. Linha principal (L1) pela Tabela 3-4.5.")
    v8 = dados_vrf(1100, 220, 40, 110, 40, TUBOS_MIDEA_GRANDE, CARGA_MIDEA)
    obs_s = ("Manual de projeto, Tabela 3-4.3: total ≤ 560 m; UT mais distante ≤ 150 m real / 175 m "
             "equivalente; após a 1ª derivação ≤ 40 m (90 m nas condições do manual); desnível ≤ 50 m "
             "com a UC acima e ≤ 40 m com a UC abaixo; entre UTs ≤ 30 m. Proporção 50–130 %.")
    v8s = dados_vrf(560, 150, 40, 40, 30, TUBOS_MIDEA_GRANDE, CARGA_MIDEA)
    fams = [
        familia_midea(CARRIER + "2024/08/MProj.-Unidades-Centrais-Midea-V8-380V-E-10-25-view.pdf",
                      r"^MV8-\d+", "Midea", "VRF V8 380 V", obs, v8),
        familia_midea(CARRIER + "2024/08/MProj.-Unidades-Centrais-Midea-V8-220V-D-10-25-view.pdf",
                      r"^MV8-\d+", "Midea", "VRF V8 220 V", obs, v8),
        familia_midea(CARRIER + "2024/08/MProj.-Unidades-Centrais-Midea-V8S-E-10-25-view.pdf",
                      r"^MV8S-\d+", "Midea", "VRF V8S", obs_s, v8s),
    ]
    return fonte("midea-v8", "Midea", "Manuais de projeto das unidades centrais Midea V8 220 V, "
                 "V8 380 V e V8S (Midea Carrier)", CARRIER + "2024/08/", fams)


def fonte_midea_vcmax():
    """Midea VC Max (220 V e 380 V)."""
    obs = ("Manual de projeto, Tabela 3-4.4: total ≤ 1100 m; UT mais distante ≤ 220 m real / 260 m "
           "equivalente; após a 1ª derivação ≤ 40 m (120 m nas condições do manual); desnível ≤ 110 m; "
           "entre UTs ≤ 40 m. Proporção 50–130 %.")
    v = dados_vrf(1100, 220, 40, 110, 40, TUBOS_MIDEA_GRANDE, CARGA_MIDEA)
    fams = [
        familia_midea(CARRIER + "2024/06/MProj.-Unidades-Centrais-Midea-VC-Max-380V-D-10-25-view.pdf",
                      r"^MVC-M\d+", "Midea", "VRF VC Max 380 V", obs, v),
        familia_midea(CARRIER + "2024/06/MProj.-Unidades-Centrais-Midea-VC-Max-220V-C-10-25-view.pdf",
                      r"^MVC-M\d+", "Midea", "VRF VC Max 220 V", obs, v),
    ]
    return fonte("midea-vcmax", "Midea", "Manuais de projeto das unidades centrais Midea VC Max",
                 CARRIER + "2024/06/", fams)


def fonte_midea_compactos():
    """Midea V8 Easy Fit, V6-i Side Discharge e Mini V6 Dura; Carrier Atom."""
    easy = dados_vrf(300, 150, 40, 40, 30, TUBOS_MIDEA_GRANDE, CARGA_MIDEA)
    obs_easy = ("Manual de projeto, Tabela 3-3.3: total ≤ 300 m; UT mais distante ≤ 150 m real / "
                "175 m equivalente; após a 1ª derivação ≤ 40 m (90 m nas condições do manual); desnível "
                "≤ 50 m (UC acima) / 40 m (UC abaixo); entre UTs ≤ 30 m. Proporção 50–130 %.")
    v6i = dados_vrf(150, 100, 40, 40, 15, TUBOS_MIDEA_V6I, CARGA_MIDEA)
    obs_v6i = ("Manual de projeto, requisitos 1 a 6: total ≤ 150 m; UT mais distante ≤ 100 m real / "
               "110 m equivalente; após a 1ª derivação ≤ 40 m; desnível ≤ 50 m (UC acima) / 40 m "
               "(UC abaixo); entre UTs ≤ 15 m. Proporção 50–130 %.")
    # Mini V6 Dura (Tabela 3-3.2) e Atom (Tabela 3-3.3): limites por tamanho da condensadora.
    def mini(total, maior, desnivel):
        return dados_vrf(total, maior, 20, desnivel, 10, TUBOS_MIDEA_MINI, CARGA_MIDEA_MINI,
                         taxa=(45.0, 130.0))
    def por_tamanho(modelo):
        """Os limites do Mini V6 Dura e do Atom mudam com o tamanho (8/28, 10-12/36-42, 14-18/48-60)."""
        achado = re.search(r"MDV-V(\d+)", modelo) or re.search(r"38ATQ[AB](\d+)", modelo)
        n = int(achado.group(1))
        if n in (8, 28):
            return mini(70, 35, 10)
        if n in (10, 12, 36, 42):
            return mini(90, 45, 20)
        return mini(130, 60, 20)
    obs_mini = ("Manual de projeto, Tabela 3-3.2/3-3.3: total ≤ 70/90/130 m e maior ≤ 35/45/60 m conforme o "
                "tamanho; após a 1ª derivação ≤ 20 m; desnível ≤ 10/20/20 m (o maior tamanho admite 30 m "
                "com a UC acima); entre UTs ≤ 10 m. Proporção 45–130 %.")
    fams = [
        familia_midea(CARRIER + "2024/08/MProjeto_UCs-VRF-Midea-V8-Easy-Fit-220V-F-05-26-view.pdf",
                      r"^MVI-\d+", "Midea", "VRF V8 Easy Fit 220 V", obs_easy, easy),
        familia_midea(CARRIER + "2021/04/Manual-de-Projeto-Unidades-Centrais-V6-i-Side-Discharge-B-08-22.pdf",
                      r"^MVi-\d+", "Midea", "VRF V6-i Side Discharge", obs_v6i, v6i),
        familia_midea(CARRIER + "2021/08/MProj_Midea-Mini-V6-DURA-B-08-25-view.pdf",
                      r"^MDV-V\d+", "Midea", "Mini VRF V6 Dura", obs_mini, mini(130, 60, 20),
                      por_modelo=por_tamanho),
        familia_midea(CARRIER + "2022/05/MProj_UCs-Midea-Atom-2025-06_Rev06_view.pdf",
                      r"^38ATQ", "Carrier", "Mini VRF Atom", obs_mini, mini(130, 60, 20),
                      por_modelo=por_tamanho),
    ]
    return fonte("midea-compactos", "Midea / Carrier", "Manuais de projeto das unidades centrais "
                 "Midea V8 Easy Fit, V6-i Side Discharge, Mini V6 Dura e Carrier Atom", CARRIER, fams)


def fonte_lg():
    """LG Multi V 5 PRO II (220 V e 380 V): PDB (Product Data Book)."""
    obs = ("PDB, Refrigerant piping system: maior ≤ 150 m real (200 m com aplicação condicional) / "
           "175 m equivalente; após a 1ª derivação ≤ 40 m (90 m condicional); total ≤ 1000 m; "
           "desnível UC–UT ≤ 110 m; entre UTs ≤ 40 m. Proporção 50–130 %. Linha principal (A) pela "
           "tabela 'Refrigerant pipe diameter from outdoor unit to first branch'. Kits Y: ARBLN01621 a "
           "ARBLN23220, pelo PDB.")
    v = dados_vrf(1000, 150, 40, 110, 40, TUBOS_LG, CARGA_LG)
    fams = []
    for tensao, arq in (("380 V", "202401_PDB_Multi%20V%205%20PRO%20II_380V_20240924_034931_.pdf"),
                        ("220 V", "202405_PDB_Multi%20V%205%20PRO%20II_220V_20240924_034456_.pdf")):
        lidos = fichas.fichas_lg(texto_layout(baixar(LG + arq)))
        fams.append({"fabricante": "LG", "linha": f"Multi V 5 PRO II {tensao}", "categoria": "VRF",
                     "tipo": "condensadora_vrf", "observacao": obs, "vrf": v,
                     "modelos": modelos_vrf(lidos)})
    return fonte("lg-multi-v5", "LG", "PDB Multi V 5 PRO II 220 V e 380 V", LG, fams)


def chillers_carrier(txt, rx_tabela, linha, obs):
    """Linhas "modelo TR kW potência … l/s ftca kPa" das tabelas de valores nominais (Carrier)."""
    num = lambda t: float(t.replace(".", "").replace(",", "."))
    modelos = []
    texto = open(txt, encoding="utf-8").read()
    bloco = re.search(rx_tabela, texto, re.S)
    if not bloco:
        return modelos
    for l in bloco.group(0).splitlines():
        m = re.match(r"^\s*(\d{3})\s+([\d,]+)\s+([\d.,]+)\s+([\d.,]+)\s+(.*)$", l)
        if not m:
            continue
        resto = re.findall(r"[\d.,]+", m.group(5))
        try:
            ls, kpa = num(resto[-3]), num(resto[-1])
        except (ValueError, IndexError):
            continue
        cap_kw = num(m.group(3))
        # potência total: na 30RSB vem depois de compressor e ventilador
        pot = num(resto[1]) if "30RSB" in linha else num(m.group(4))
        modelos.append({"modelo": f"{linha.split()[0]}{m.group(1)}", "capacidade_kw": cap_kw,
                        "potencia_kw": pot, "vazao_agua_m3h": round(ls * 3.6, 2),
                        "perda_agua_kpa": kpa,
                        "observacao": f"{num(m.group(2)):.1f} TR (AHRI 550/590)".replace(".", ",")})
    return modelos


def fonte_chillers_carrier():
    """Chillers Carrier: AquaSnap 30RSB e AquaForce 30XSB (catálogos técnicos)."""
    rsb = texto_layout(baixar(CARRIER + "2023/11/CT-AquaSnap-30RSB-J-09-26-view.pdf"))
    xsb = texto_layout(baixar(CARRIER + "2023/10/CT-AquaForce-30XSB100-600-I-06-26-view.pdf"))
    obs = "Catálogo técnico, valores nominais AHRI 550/590 (água 6,7/12,2 °C, ar 35 °C)."
    fams = [
        {"fabricante": "Carrier", "linha": "30RSB AquaSnap (BPHE)", "categoria": "Chiller a ar",
         "tipo": "chiller", "observacao": obs,
         "modelos": chillers_carrier(rsb, r"Valores Nominais de Capacidade - SI.*?TABELA 1", "30RSB", obs)},
        {"fabricante": "Carrier", "linha": "30XSB AquaForce Eficiência Padrão", "categoria": "Chiller a ar",
         "tipo": "chiller", "observacao": obs,
         "modelos": chillers_carrier(xsb, r"30XSB Eficiência Padrão.*?(?:Valores Nominais|LEGENDA|COP -)",
                                     "30XSB", obs)},
        {"fabricante": "Carrier", "linha": "30XSB AquaForce Alta Eficiência", "categoria": "Chiller a ar",
         "tipo": "chiller", "observacao": obs,
         "modelos": chillers_carrier(xsb, r"30XSB Alta Eficiência.*?(?:LEGENDA|COP -|NOTAS)", "30XSB", obs)},
    ]
    return fonte("carrier-chillers", "Carrier", "Catálogos técnicos AquaSnap 30RSB e AquaForce 30XSB",
                 CARRIER, fams)


# (id do arquivo, função que o monta)
FONTES = [("inmetro-pbe", fonte_inmetro), ("midea-v8", fonte_midea_v8),
          ("midea-vcmax", fonte_midea_vcmax), ("midea-compactos", fonte_midea_compactos),
          ("lg-multi-v5", fonte_lg), ("carrier-chillers", fonte_chillers_carrier)]


def main():
    global CACHE
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--cache", default=CACHE, help="pasta para os PDFs baixados (fora do repositório)")
    ap.add_argument("--so", help="gera só a fonte com este id (ex.: lg-multi-v5)")
    args = ap.parse_args()
    CACHE = args.cache
    os.makedirs(SAIDA, exist_ok=True)
    for id_, f in FONTES:
        if args.so and id_ != args.so:
            continue
        dados = f()
        n = sum(len(fa["modelos"]) for fa in dados["familias"])
        if n == 0:
            print(f"AVISO: {dados['fonte']['id']} sem modelos", file=sys.stderr)
            continue
        caminho = os.path.join(SAIDA, dados["fonte"]["id"] + ".json")
        with open(caminho, "w", encoding="utf-8") as arq:
            json.dump(dados, arq, ensure_ascii=False, indent=1)
            arq.write("\n")
        print(f"{caminho}: {len(dados['familias'])} famílias, {n} modelos", file=sys.stderr)


if __name__ == "__main__":
    main()
