"""Imagens do instalador do Eng HVAC, no mesmo desenho dos instaladores do Eng CRM e do Eng ERP
(`erp/instalador/gerar_imagens.py`): fundo grafite com a grade, a marca no meio, o nome, uma linha do
que o programa faz e a faixa de baixo na cor do programa (o ciano da tela do Eng HVAC).

Tamanhos que o NSIS pede: boas-vindas 164 × 314 e cabeçalho 150 × 57.
Uso (na raiz): python3 hvac/instalador/gerar_imagens.py
"""
import io
import math
import pathlib

import cairosvg
from PIL import Image

PASTA = pathlib.Path(__file__).resolve().parent / "imagens"
FUNDO = "#1e2029"
LINHA_DA_GRADE = "#272a36"
TEXTO_CLARO = "#e6e9ec"
TEXTO_APAGADO = "#a9b2bb"
TEXTO_ESCURO = "#1a1c25"
COR = "#2fc4c9"


def marca():
    """Três pás de ventilador em volta do cubo (viewBox 184 × 184, como as outras marcas)."""
    pas = []
    for k in range(3):
        a = math.radians(90 + k * 120)
        pontos = []
        for t in range(25):
            ang = a + math.radians(t * 2.4)
            r = 72 * t / 24
            pontos.append((92 + r * math.cos(ang), 92 - r * math.sin(ang)))
        for t in range(24, -1, -1):
            ang = a + math.radians(t * 2.4) - math.radians(28 * t / 24)
            r = 72 * t / 24
            pontos.append((92 + r * math.cos(ang), 92 - r * math.sin(ang)))
        d = "M" + " L".join(f"{x:.1f} {y:.1f}" for x, y in pontos) + " Z"
        pas.append(f'<path d="{d}" fill="{COR}"/>')
    return "".join(pas) + '<circle cx="92" cy="92" r="13" fill="#e6f0f0"/>'


def grade():
    vert = "".join(f'<path d="M{x} 0 V314" stroke="{LINHA_DA_GRADE}"/>' for x in range(0, 165, 16))
    horiz = "".join(f'<path d="M0 {y} H164" stroke="{LINHA_DA_GRADE}"/>' for y in range(0, 315, 16))
    return vert + horiz


def boas_vindas():
    return f"""<svg xmlns="http://www.w3.org/2000/svg" width="164" height="314" viewBox="0 0 164 314">
<rect width="164" height="314" fill="{FUNDO}"/>{grade()}
<g transform="translate(26 62) scale(0.61)">{marca()}</g>
<text x="82" y="232" text-anchor="middle" font-family="IBM Plex Sans, DejaVu Sans, sans-serif" font-size="26" font-weight="600" fill="{TEXTO_CLARO}">Eng HVAC</text>
<text x="82" y="254" text-anchor="middle" font-family="IBM Plex Mono, DejaVu Sans Mono, monospace" font-size="8" fill="{TEXTO_APAGADO}">CARGA TÉRMICA · AR · DUTOS</text>
<rect x="0" y="306" width="164" height="8" fill="{COR}"/>
</svg>"""


def cabecalho():
    return f"""<svg xmlns="http://www.w3.org/2000/svg" width="150" height="57" viewBox="0 0 150 57">
<rect width="150" height="57" fill="#ffffff"/>
<g transform="translate(100 6) scale(0.245)">{marca()}</g>
<text x="94" y="35" text-anchor="end" font-family="IBM Plex Sans, DejaVu Sans, sans-serif" font-size="17" font-weight="600" fill="{TEXTO_ESCURO}">Eng HVAC</text>
<rect x="0" y="53" width="150" height="4" fill="{COR}"/>
</svg>"""


def bmp(svg, destino):
    png = cairosvg.svg2png(bytestring=svg.encode())
    Image.open(io.BytesIO(png)).convert("RGB").save(destino, "BMP")


def main():
    PASTA.mkdir(parents=True, exist_ok=True)
    bmp(boas_vindas(), PASTA / "boas-vindas.bmp")
    bmp(cabecalho(), PASTA / "cabecalho.bmp")
    print("gerei", PASTA)


if __name__ == "__main__":
    main()
