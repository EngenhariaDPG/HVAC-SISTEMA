<p align="center">
  <img src="docs/imagens/icone.png" alt="Ícone do Eng HVAC" width="120" />
</p>

<h1 align="center">Eng HVAC</h1>

<p align="center">
  Projeto de climatização para Windows, da carga térmica ao memorial.<br />
  <a href="https://github.com/EngenhariaDPG/HVAC-SISTEMA/raw/main/instalador/EngHVAC-0.14.0-setup.exe"><b>⬇ Baixar o instalador (versão 0.14.0, Windows 64 bits)</b></a>
</p>

Carga térmica (Carrier ou RTS do ASHRAE), ar externo e exaustão pela NBR 16401, seleção de equipamentos e terminais
pelo cadastro do usuário (com um catálogo de fabricantes para copiar: 2.363 modelos de splits, VRF, unidades
internas, fancoils e chillers de 51 marcas), linha frigorígena e dreno, redes de dutos, sistemas VRF e de água gelada (aço ou PVC),
pressurização de escadas, coifas, folhas de desenho (DXF e PDF), conferência no EnergyPlus, carta psicrométrica e
memorial de cálculo completo.

Autor: Eng. Denys Pinto Gonçalves (DPG Engenharia Mecânica). Software proprietário.

## Instalar

1. Baixe o [instalador](https://github.com/EngenhariaDPG/HVAC-SISTEMA/raw/main/instalador/EngHVAC-0.14.0-setup.exe)
   (`instalador/EngHVAC-0.14.0-setup.exe`, cerca de 320 MB).
2. Execute e siga as telas. O EnergyPlus e o WebView2 vão dentro; não precisa de internet.

O que mudou em cada versão está no [CHANGELOG](CHANGELOG.md).

## Telas

A janela segue o formato do Revit: abas por etapa em cima, o Navegador do projeto à esquerda, a planta no centro,
as Propriedades do item selecionado à direita e as tabelas e os alertas embaixo.

**Planta**: os ambientes desenhados sobre o DXF do arquiteto; o selecionado aparece nas Propriedades com a carga, o
ar externo e as paredes.

![Planta com um ambiente selecionado](docs/imagens/planta.png)

**Resultados**: carga por ambiente, o pico simultâneo, as 24 horas e a composição da carga.

![Resultados da carga térmica](docs/imagens/resultados.png)

**Catálogo de fabricantes**: os splits de todas as marcas etiquetadas pelo Inmetro; condensadoras VRF Midea,
Carrier, LG, Samsung, Daikin, Mitsubishi e Fujitsu com conexões e limites dos manuais; unidades internas VRF,
fancoils e chillers. Procure, marque e copie para o
seu cadastro; cada número diz de que documento veio.

![Catálogo de fabricantes](docs/imagens/catalogo.png)

**Dados da obra**: local, clima da NBR 16401-1, método de carga e regras por tipo de uso.

![Dados da obra](docs/imagens/dados-da-obra.png)

**Memorial de cálculo**: com temas, pronto para imprimir ou salvar em PDF.

![Memorial de cálculo](docs/imagens/memorial.png)

## Pastas

| Pasta | O que tem |
| --- | --- |
| `hvac/crates/` | o motor de cálculo em Rust, um crate por assunto (`hvac-loads` carga térmica, `hvac-air` ar externo, `hvac-ducts` dutos, `hvac-central` VRF e água gelada, `hvac-report` memorial…) |
| `hvac/apps/desktop/` | o `EngHVAC.exe` (Tauri 2) |
| `app/src/hvac/` | as telas (Svelte 5) |
| `crates/plataforma/` | a base dos comandos: comandos tipados, registro e o erro padrão |
| `hvac/dados/` | normas transcritas (só os números), clima das cidades, municípios, tabelas Carrier e ASHRAE, catálogo de fabricantes (`catalogo/`) |
| `hvac/testes/` | testes de referência contra planilhas reais (só números, sem dados de cliente) |
| `hvac/instalador/` | o script que gera o instalador (`build-windows.sh`) e o `hvac.nsi` |
| `hvac/docs/` | especificação e documentação técnica |
| `instalador/` | o instalador pronto (Git LFS) |

O guia do código, com o que cada crate faz e as regras do produto, está em [`hvac/LEIA-ME.md`](hvac/LEIA-ME.md).

## Compilar

Precisa de Rust (stable), Node 20+ com pnpm, e, para o `.exe`, do alvo `x86_64-pc-windows-gnu` (mingw) e do NSIS.

```sh
bash hvac/ferramentas/conferir.sh     # formatação, clippy, testes, telas e limites de tamanho do código
bash hvac/instalador/build-windows.sh # gera dist-windows-hvac/EngHVAC-<versão>-setup.exe
```

O instalador inclui o EnergyPlus 24.1 e o WebView2: `build-windows.sh` usa os arquivos indicados em
`ENG_ENERGYPLUS_ZIP` e `ENG_WEBVIEW2` (o EnergyPlus é baixado do NREL se faltar).
