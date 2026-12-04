# Changelog do Eng HVAC

## 0.14.0 — 2026-12-04

Catálogo de fabricantes, segunda etapa: 2.363 modelos de 51 marcas (eram 1.867).

- VRF de mais marcas: Samsung DVM S2 (TDB América Latina, 92 condensadoras com conexões e limites), Daikin VRV FIT
  e VRV 6 (catálogos brasileiros, limites por modelo no FIT), Mitsubishi Electric City Multi (157 condensadoras do
  catálogo brasileiro) e Fujitsu AIRSTAGE (129 condensadoras, modelos europeus 50 Hz, avisado em cada item).
- Unidades internas VRF: Daikin (54, conferidas pela classe do código) e Midea (36), com conexões de líquido e gás.
- Fancoils Carrier 42BD (água gelada com vazão de água, e expansão direta).
- Splits Carrier cassete 40KVQD com diâmetros e limites da linha tirados dos manuais (o Inmetro não traz).
- Leitor genérico de tabelas "modelos em colunas" (`fichas.tabela_layout`), com células mescladas repartidas
  pela posição; o item do catálogo passa a levar comprimento e desnível máximos da linha.
- Hitachi, Gree e Trane continuam de fora: os sites bloqueiam acesso automatizado ou não têm catálogo técnico
  público com tabelas (ver `hvac/dados/catalogo/LEIA-ME.md`).

## 0.13.0 — 2026-12-04

**Catálogo de fabricantes** (crate novo `hvac-catalogo`): o programa passa a trazer equipamentos de marcas reais,
tirados de documentos públicos, para copiar para o cadastro.

- 1.463 splits hi-wall, cassete e piso-teto de 50 marcas (Carrier, Daikin, Elgin, Fujitsu, Gree, Hitachi, LG, Midea,
  Samsung, TCL e outras), da tabela do PBE/Inmetro: capacidade, potência, tensão, fluido, IDRS, classe e registro.
- 349 condensadoras VRF: Midea V8 (220 V, 380 V e V8S), VC Max, V8 Easy Fit, V6-i, Mini V6 Dura, Carrier Atom e LG
  Multi V 5 PRO II, com as conexões, os limites de tubulação e a tabela de diâmetros e juntas por capacidade de cada
  manual de projeto (o cálculo do sistema VRF já usa esses dados).
- 55 chillers a ar Carrier (30RSB e 30XSB) com vazão e perda de carga da água.
- Tela Cadastro → "Catálogo de fabricantes…": procura por texto, fabricante, categoria e faixa de TR; mostra a fonte
  de cada número; "Copiar para o meu cadastro" cria os itens com a origem anotada (o que já está no cadastro não é
  copiado de novo).
- Os PDFs não entram no repositório: `hvac/ferramentas/catalogo/gerar.py` baixa, lê e grava só os números
  (`hvac/dados/catalogo/`). Daikin VRV, Gree GMV, Hitachi Set Free, Samsung DVM, Fujitsu, Mitsubishi e Trane ficam
  para a próxima etapa (documentos atrás de script ou cadastro).

## 0.12.0 — 2026-12-04

**Janela no formato do Revit** (sai a barra lateral com as 12 telas):

- Faixa de cima com abas por etapa e as ferramentas de cada uma; Navegador do projeto à esquerda; a planta sempre
  no centro (os documentos abrem no lugar dela, com "← Planta" para voltar); Propriedades do item selecionado à
  direita, com o resumo do cálculo; tabelas e alertas embaixo, com altura ajustável.
- Seleção única: clicar num ambiente na planta, no Navegador, numa tabela ou num alerta mostra o mesmo ambiente.
- Ambiente novo começa como escritório (antes vinha "supermercado de alto padrão") e depois segue o tipo do último.
- Escala da planta: ao importar o DXF, aviso com a unidade em que ele foi lido e o tamanho do desenho, para trocar a
  unidade (mm, cm, m, polegada, pé) ou medir uma distância conhecida e digitar o valor real (Calibrar escala, tecla M).
  Ambientes e dutos já desenhados sobre a planta podem mudar junto.
- Norte: ferramenta Alinhar norte (tecla N), clicando a base e a ponta da seta do norte da planta, e o ângulo na
  própria faixa.
- Linhas do DXF mais visíveis; "-0,00" não aparece mais nos totais.
- `enghvac servir`: o núcleo por HTTP para abrir as telas no navegador durante o desenvolvimento.

## Eng HVAC 0.11.1 — 2026-11-29

**Água gelada em PVC** (ADR 0050, `hvac/`), com instalador: cada sistema escolhe a tubulação, aço carbono
Schedule 40 ou PVC soldável da NBR 5648 (DE 20 a 110, PN 750 kPa, rugosidade 0,0015 mm). No PVC, aviso para somar a
coluna estática à altura da bomba e alerta quando ela passa de 75 mca ou a vazão não cabe no DE 110.

## Eng HVAC 0.11.0 — 2026-11-27

**VRF, água gelada e Ez** (ADR 0050, `hvac/`), com instalador.

- Sistemas VRF (crate novo `hvac-central`): rede de trechos em árvore, diâmetros de líquido e gás e derivações pela
  tabela do fabricante cadastrada na condensadora VRF, taxa de combinação, condensadora contra o pico simultâneo dos
  ambientes atendidos, comprimentos (total, maior real, após a 1ª derivação) e desníveis contra os limites do manual,
  carga adicional de fluido.
- Água gelada: vazão de cada fancoil (catálogo ou Q / ρ·c·ΔT), diâmetro de aço Schedule 40 por velocidade e perda
  (Darcy-Weisbach com Swamee-Jain), altura da bomba pelo caminho mais desfavorável, chiller contra o pico simultâneo,
  torre com 1,25 × a capacidade do chiller.
- Cadastro: condensadora VRF, fancoil, chiller, bomba e torre, com os campos de cada um. Tela nova "VRF e água gelada";
  duas seções novas no memorial. Ambientes atendidos por sistema central não recebem sugestão de split.
- Eficiência de distribuição do ar Ez (NBR 16401-3:2008, Tabela 2) por ambiente: Vef = (Pz·Fp + Az·Fa) / Ez.

## Eng HVAC 0.10.0 — 2026-11-26

**Normas transcritas, local da obra, memorial completo** (ADR 0050, `hvac/`), com instalador.

- Local da obra pelo município (5.570 do IBGE, com altitude da sede); cidade de referência da NBR 16401-1:2024
  (Anexo A, 51 cidades) sugerida pela distância e pela altitude; condições externas pela frequência (0,4, 1 ou 2 %),
  umidade pelo bulbo úmido coincidente (Hyland-Wexler) na pressão do local.
- NBR 16401-3:2008: Tabela 1 inteira (53 tipos de uso, três níveis, exaustão) e Tabela 5 (filtragem); NBR 16401-2:2008:
  zona de conforto de verão (aviso e declaração no memorial).
- RTS com as séries do ASHRAE Fundamentals 2001 (Tabelas 20, 21, 24 e 25): parede e cobertura escolhíveis.
- Memorial de cálculo completo, com a memória de cada componente (fórmula e valores substituídos) e a carta
  psicrométrica; a memória e a carta também na tela Resultados.
- Dreno (diâmetro e inclinação) no cadastro de cada evaporadora.
- Biblioteca de detalhes típicos importados de DXF; folhas de detalhes quantas forem precisas.
- Simulação: gráfico de 24 h programa × EnergyPlus, vista 3D do modelo, relatório do EnergyPlus.
- Correção: o leitor de DXF não lia o `$INSUNITS` (a unidade vinha só pela extensão do desenho).

## Eng HVAC 0.9.1 — 2026-11-21

**Tudo no instalador** (ADR 0050, `hvac/`): pedido do Denys, o que o programa usa vai junto em
`EngHVAC-0.9.1-setup.exe`, sem baixar nada.

- EnergyPlus 24.1 para Windows na pasta `energyplus` da instalação (o programa, as DLLs, o dicionário de objetos, o
  ExpandObjects e o ReadVarsESO; licença BSD junto). A tela Simulação usa este; "Usar outro energyplus.exe" continua
  para quem quiser outra versão.
- O instalador completo do Microsoft Edge WebView2 (a janela) vai dentro e só roda se o Windows não tiver; antes ele
  era baixado da internet.

## Eng HVAC 0.9.0 — 2026-11-21

**Revisão geral e instalador** (ADR 0050, `hvac/`): `EngHVAC-0.9.0-setup.exe` atualiza o 0.3.0 ou o 0.6.0
instalado e traz as versões 0.7.0 (EnergyPlus) e 0.8.0 (escadas e cozinhas).

- Projetos gravados nas versões anteriores abrem sem perda (os campos novos entram com os valores de fábrica).
- Telas: Ctrl+1 a Ctrl+9 e Ctrl+0; "Exaustão e pressurização" no menu de etapas.
- O que continua a conferir pelo engenheiro, com aviso no programa até marcar: regras normativas por tipo de uso,
  séries do RTS, parâmetros das escadas (NBR 14880 e IT do estado) e das coifas (NBR 14518).

## Eng HVAC 0.8.0 — 2026-11-21

**Exaustão e pressurização** (ADR 0050, `hvac/`). Só código; o próximo instalador é o da 0.9.0.

- Escadas de segurança pressurizadas (NBR 14880, IT 10 do CBMMG): vazão pelas frestas com as portas fechadas
  (Q = 0,827·A·√ΔP) e pelas portas abertas com a velocidade mínima, fator de segurança, pressão do ventilador, área
  de alívio e força para abrir a porta (aviso acima do limite).
- Coifas de cozinha profissional (NBR 14518): exaustão pelo comprimento, tipo (parede, ilha simples, ilha dupla) e
  regime dos equipamentos (tabela da ASHRAE 154, ou a vazão por metro digitada), ar de reposição e duto de gordura
  pela velocidade.
- Tela "Exaustão e pressurização", seções 6 e 7 do memorial (a simulação passa a ser a 8) e as linhas no
  `enghvac calcular`. Os valores de fábrica são os da literatura, não o texto das normas: cada escada e cada coifa
  avisa até ser marcada como conferida.

## Eng HVAC 0.7.0 — 2026-11-21

**Simulação no EnergyPlus** (ADR 0050, `hvac/`). Só código; o próximo instalador é o da 0.9.0.

- Tela Simulação: gera o modelo do EnergyPlus (IDF 24.1) a partir do projeto — uma zona por ambiente, paredes,
  janelas, piso e cobertura pelos U do projeto, cargas internas com os mesmos perfis, ar externo adotado e sistema
  ideal — roda o EnergyPlus instalado na máquina (gratuito, energyplus.net; o programa acha em `C:\EnergyPlusV*` ou o
  usuário aponta o `energyplus.exe`) e compara o pico de cada ambiente com o do cálculo.
- Com arquivo climático (.epw), também a energia de resfriamento do ano por ambiente.
- Paredes internas, piso e forro sobre não condicionado entram com o vizinho à temperatura interna + ΔT do ambiente,
  como no cálculo. Modelo simplificado (sem massa térmica): serve para conferir ordem de grandeza e horário do pico.
- A última simulação fica no projeto e vira a seção 6 do memorial. "Salvar IDF" e `enghvac idf obra.enghvac
  modelo.idf` gravam o modelo para abrir à parte.

## Eng HVAC 0.6.0 — 2026-11-21

**Entrada por IFC e instalador** (ADR 0050, `hvac/`): `EngHVAC-0.6.0-setup.exe` atualiza o 0.3.0 instalado.

- "Importar IFC" (modelo BIM do Revit, ArchiCAD…): escolhe o pavimento; cada espaço vira um ambiente com o contorno e
  o pé-direito do modelo, o nome do ambiente e o tipo de uso sugerido pelo nome. Os lados sem outro espaço encostado
  vêm marcados como paredes externas (para conferir) e as paredes do modelo viram a planta de fundo. Desfazer tira a
  importação inteira de uma vez.
- Geometria lida: extrusão de perfil (polilinha, retângulo, curva indexada) e brep facetado, com os posicionamentos em
  cadeia e a unidade do arquivo (mm, cm, m, pé). Também pela linha de comando: `enghvac ifc modelo.ifc`.
- O instalador traz as versões 0.4.0 (RTS) e 0.5.0 (folhas de desenho).

## Eng HVAC 0.5.0 — 2026-11-21

**Folhas de desenho** (ADR 0050, `hvac/`). Só código; o próximo instalador é o da 0.6.0.

- Tela Folhas: folha 1, planta de climatização (arquitetura de fundo, ambientes com nome, área e carga, dutos em linha
  dupla na largura real com seção e vazão, terminais, linhas frigorígenas, quadro de cargas, notas e norte); folha 2,
  detalhes típicos (suporte de duto, dreno com sifão, instalação de split).
- O modelo é nosso e editável: formato A0 a A3, escala (ou automática), campos do carimbo (texto fixo ou dado do
  projeto), nomes e cores das camadas, camadas desligadas, notas gerais.
- "Salvar DXF" grava a folha em DXF R12 (abre em qualquer AutoCAD, com as camadas); "Imprimir / salvar PDF" imprime no
  tamanho do papel. Também pela linha de comando: `enghvac folha obra.enghvac 1 planta.dxf`.

## Eng HVAC 0.4.0 — 2026-11-21

**Método RTS** (ADR 0050, `hvac/`). Só código; o próximo instalador é o da 0.6.0.

- Em Projeto e normas, o método de carga passa a ser escolhido: Carrier (como a planilha) ou RTS (ASHRAE).
- RTS: posição do sol pela latitude e pelo mês, irradiância de céu claro da ASHRAE, temperatura externa pelo perfil
  diário, sol-ar nas paredes e coberturas, atraso da massa pela série CTS, parte radiante das cargas espalhada pela
  série RTS. Mesmos componentes e mesmo resultado do Carrier para o resto do programa.
- As séries RTS e CTS de fábrica são geradas pelo programa para construção leve, média e pesada (aproximação): o
  programa avisa até o responsável conferir ou digitar as da ASHRAE.

## Eng HVAC 0.3.0 — 2026-11-21

**Primeiro instalador e a planilha antiga** (ADR 0050, `hvac/`).

- `EngHVAC-0.3.0-setup.exe`: instala em `%LOCALAPPDATA%\Programs\Eng HVAC` sem pedir administrador, liga os arquivos
  `.enghvac` ao programa (duplo clique abre o projeto), atalhos no menu Iniciar e na área de trabalho; atualização,
  reinstalação e volta de versão como os outros instaladores do Eng. Não precisa de banco de dados.
- "Importar planilha": a planilha de carga térmica antiga (.xls ou .xlsx) vira um projeto, um ambiente por aba C1…Cn,
  com as áreas, as cargas internas, os perfis e o ar externo dela; o tipo de uso é sugerido pelo nome do ambiente. Também
  pela linha de comando: `enghvac importar planilha.xls obra.enghvac`.
- Ar externo digitado só vira alerta quando fica mais de 1 % abaixo da norma (26,97 contra 27 m³/h é arredondamento).

## Eng HVAC 0.2.0 — 2026-11-21

**Equipamentos e redes** (ADR 0050, `hvac/`). Só código; o instalador sai na 0.3.0.

- Seleção pelo cadastro do usuário: o menor modelo de evaporadora que cobre a carga (ou o maior repetido); a escolha
  do projetista é conferida (abaixo da carga é erro, folga acima de 30 % é aviso). Difusores e grelhas por vazão;
  ventilador e exaustor por vazão e pressão; veneziana da tomada de ar externo.
- Linha frigorígena e dreno: diâmetros, comprimento e desnível máximos e carga adicional de fluido vêm do modelo
  cadastrado; dreno por faixas de capacidade (editáveis, a conferir) e queda pela inclinação.
- Redes de dutos (insuflamento, retorno, ar externo, exaustão): trechos em árvore, desenhados na planta ou digitados;
  a vazão vem dos terminais ligados aos ambientes; igual perda com as fórmulas da planilha de dutos (os 39 trechos dela
  batem); perdas localizadas; caminho crítico; pressão do ventilador; bitola ABNT ou SMACNA; lista de material.
- Memorial com os capítulos de equipamentos, instalação e redes.

## Eng HVAC 0.1.0 — 2026-11-21

**Novo produto no repositório** (ADR 0050, `hvac/`). Só código, sem instalador (o `.exe` sai a cada três versões).
Nada muda no Eng CRM nem no Eng ERP, além da métrica do repositório passar a olhar `hvac/` também.

- Carga térmica pelo método Carrier, hora a hora e por componente, igual à planilha do Laboratório Veterinário (26
  ambientes conferidos no teste de referência; os desvios da planilha ficam listados).
- Planta DXF de fundo, contorno dos ambientes à mão, paredes externas, internas ou sem troca de calor com a orientação
  automática pelo norte, janelas e portas desenhadas sobre a parede com a altura digitada.
- Regras normativas por tipo de uso editáveis (NBR 16401-3, ANVISA RE 9, NBR 7256…), todas a conferir; ar externo,
  exaustão e vazão total mínima por ambiente.
- Arquivo `.enghvac` com desfazer e refazer guardados dentro dele e gravação automática.
- Memorial de cálculo em HTML (imprime em PDF) e tabela CSV; linha de comando `enghvac`.
