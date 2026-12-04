# Eng HVAC

Projeto de climatização para Windows: carga térmica (Carrier ou RTS do ASHRAE), ar externo e exaustão pela
NBR 16401, seleção de equipamentos e terminais pelo cadastro do usuário, linha frigorígena e dreno, redes de dutos,
sistemas VRF e de água gelada (aço ou PVC), pressurização de escadas, coifas, folhas de desenho (DXF e PDF),
conferência no EnergyPlus, carta psicrométrica e memorial de cálculo completo.

Autor: Eng. Denys Pinto Gonçalves (DPG Engenharia Mecânica). Software proprietário.

## Instalar

Baixe `instalador/EngHVAC-0.12.0-setup.exe` (abra o arquivo no GitHub e clique em "Download") e execute. O
EnergyPlus e o WebView2 vão dentro; não precisa de internet.

## Pastas

| Pasta | O que tem |
| --- | --- |
| `hvac/crates/` | o motor de cálculo em Rust, um crate por assunto (`hvac-loads` carga térmica, `hvac-air` ar externo, `hvac-ducts` dutos, `hvac-central` VRF e água gelada, `hvac-report` memorial…) |
| `hvac/apps/desktop/` | o `EngHVAC.exe` (Tauri 2) |
| `app/src/hvac/` | as telas (Svelte 5) |
| `crates/plataforma/` | a base dos comandos: comandos tipados, registro e o erro padrão |
| `hvac/dados/` | normas transcritas (só os números), clima das cidades, municípios, tabelas Carrier e ASHRAE |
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
