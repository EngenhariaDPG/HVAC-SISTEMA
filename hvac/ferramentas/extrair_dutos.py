#!/usr/bin/env python3
"""Extrai a referência de dutos da planilha "Dimensionamento de Dutos" (convertida para .xlsx).

Uso: python3 extrair_dutos.py dutos.xlsx ../testes/referencia/dutos-laboratorio.json

Para cada aba e cada linha de trecho com vazão (coluna E) e altura (coluna I) numéricas, guarda o que
a planilha calculou: largura (G), diâmetro equivalente (Q), velocidade (S), fator de atrito (U) e a
bitola de chapa pela tabela SMACNA (M). A planilha original fica fora do repositório (dados do
cliente); só estes números entram.
"""

import json
import sys

import openpyxl


def main():
    origem, destino = sys.argv[1], sys.argv[2]
    v = openpyxl.load_workbook(origem, data_only=True)
    trechos = []
    for s in v:
        for r in range(16, 50):
            e, g, i, q, sv, u, m = [s.cell(r, c).value for c in (5, 7, 9, 17, 19, 21, 13)]
            if all(isinstance(x, (int, float)) for x in (e, g, i)):
                trechos.append(dict(aba=s.title.strip(), linha=r, vazao_m3h=e, altura_cm=i, largura_cm=g,
                                    diametro_eq_cm=q, velocidade_m_s=sv, fator_atrito=u, chapa_smacna=m))
    dados = {
        "_descricao": "Planilha de dimensionamento de dutos de renovação (Laboratório Veterinário): trechos com vazão "
                      "e altura digitadas e o que a planilha calculou pelo método de igual perda de carga "
                      "(0,09 mmca/m). Gerado por hvac/ferramentas/extrair_dutos.py.",
        "perda_mmca_m": v.worksheets[0]["S9"].value,
        "trechos": trechos,
    }
    with open(destino, "w", encoding="utf-8") as f:
        json.dump(dados, f, ensure_ascii=False, indent=1)
    print(f"{len(trechos)} trechos")


if __name__ == "__main__":
    main()
