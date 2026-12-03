# Eng HVAC — Roteiro

Fases da [especificação](docs/especificacao.md) e do [plano de implementação](docs/documentacao-tecnica.md). Cada
fase termina com um programa que roda e um portão de validação. Situações: planejado, em andamento, feito sem
validar, feito.

| Fase | O que entrega | Portão | Situação |
| --- | --- | --- | --- |
| D | Especificação e documentação técnica no repositório | Aceite da ADR 0050 pelo Denys | feito (só documentos) |
| 0. Fundação | Workspace `hvac-*`, unidades, modelo, arquivo `.enghvac`, API de comandos, `hvac-cli`, janela vazia que abre e salva projeto, desfazer e refazer | Projeto abre, salva, desfaz e refaz; CI rodando | feito sem validar (0.1.0) |
| 1. Núcleo | Todas as normas de climatização, exaustão, renovação e pressurização; contorno manual na planta DXF; carga térmica RTS e Carrier; vazões; memorial de carga em PDF | Reproduz o Laboratório Veterinário em até 1% e bate com o HAP em até 10% | em andamento: Carrier, ar externo, contorno e memorial prontos; RTS, PDF próprio e a conferência com o HAP faltam |
| 2. Seleção | Cadastro de equipamentos e terminais pelo usuário (formulário e planilha); seleção com folga e tags | Usado num projeto real com ART | planejado |
| 3. Redes em 2D | Traçado manual ou semiautomático editável; dutos, frigorígena, dreno, venezianas, filtros, ventiladores; lista de materiais | Rede conferida à mão em um projeto | planejado |
| 4. Folha | Padrão de folha editável (carimbo, layers, quadros, detalhes); folhas DXF; especificação; memorial completo | Folhas aprovadas num projeto entregue | planejado |
| 5. BIM e simulação | IFC de entrada e saída MEP em 3D; simulação anual com o EnergyPlus | Simulação comparando alternativas num projeto real | planejado |

## Registro

| Data | O que mudou |
| --- | --- |
| 20/11/2026 | Especificação e documentação técnica trazidas para `hvac/docs`; ADR 0050 proposta |
| 29/11/2026 | 0.11.1: água gelada em PVC soldável (NBR 5648) além do aço |
| 27/11/2026 | 0.11.0: sistemas VRF e de água gelada (`hvac-central`), Ez da NBR 16401-3 (Tabela 2), tela e seções do memorial novas (com instalador) |
| 26/11/2026 | 0.10.0: NBR 16401-1:2024 (clima das cidades), 16401-2 e 16401-3:2008 transcritas, RTS do ASHRAE 2001, local da obra, memorial completo, carta psicrométrica, detalhes do usuário, visual da simulação (com instalador) |
| 21/11/2026 | 0.9.1: EnergyPlus e WebView2 dentro do instalador (nada baixado na instalação) |
| 21/11/2026 | 0.9.0: revisão geral e o terceiro instalador (`EngHVAC-0.9.0-setup.exe`) |
| 21/11/2026 | 0.8.0: pressurização de escadas (NBR 14880) e exaustão de cozinhas (NBR 14518), parâmetros editáveis a conferir |
| 21/11/2026 | 0.7.0: simulação no EnergyPlus (IDF gerado, execução, comparação zona a zona, memorial) |
| 21/11/2026 | 0.6.0: entrada por IFC (espaços, pavimentos, paredes) e o segundo instalador |
| 21/11/2026 | 0.5.0: folhas de desenho com carimbo e camadas editáveis, DXF e impressão |
| 21/11/2026 | 0.4.0: método RTS (séries geradas, a conferir) à escolha no projeto |
| 21/11/2026 | 0.3.0: importação da planilha antiga (a do Laboratório Veterinário abre com os 26 ambientes) e o primeiro instalador |
| 21/11/2026 | 0.2.0: seleção pelo cadastro, frigorígena e dreno, redes de dutos com o teste da planilha de dutos (39 trechos iguais) |
| 21/11/2026 | 0.1.0 em código: crates `hvac-*`, `EngHVAC.exe` (compila para Windows), seis telas. Teste de referência: o motor bate com a planilha do Laboratório Veterinário componente a componente (fora os desvios da planilha). Sem instalador: o Denys pediu `.exe` a cada três versões |

## Entregas

| Versão | O que tem | `.exe` e instalador |
| --- | --- | --- |
| 0.1.0 | Fundação e carga Carrier | não (só código) |
| 0.2.0 | Seleção pelo cadastro, frigorígena e dreno, redes de dutos (tabela e desenho) | não (só código) |
| 0.3.0 | Importar a planilha de carga térmica antiga como projeto; instalador | **sim**: `EngHVAC-0.3.0-setup.exe` |
| 0.4.0 e 0.5.0 | RTS e folhas com carimbo (folha A1/A3 em DXF e PDF com as redes) | não (só código) |
| 0.6.0 | IFC (entrada BIM) | **sim** (feito) |
| 0.7.0 | EnergyPlus (arquivo IDF, execução e leitura dos resultados) | não (feito, só código) |
| 0.8.0 | Pressurização de escadas (NBR 14880) e exaustão de cozinhas (NBR 14518) | não (feito, só código) |
| 0.9.0 | Revisão geral e instalador | **sim** (feito) |
