# Eng HVAC

Projeto de climatização completo, da planta civil à folha: enquadramento normativo, carga térmica, vazões de ar
externo, exaustão e pressurização, seleção de equipamentos e terminais, redes (dutos, frigorígena, dreno,
venezianas, filtros, ventiladores), memorial, especificação e folhas. Este repositório tem só o Eng HVAC: o motor (`hvac/crates`), a janela
(`hvac/apps/desktop`), as telas (`app/src/hvac`) e a base dos comandos (`crates/plataforma`).

**Situação (04/12/2026): versão 0.14.0 com instalador (`EngHVAC-0.14.0-setup.exe`, com o EnergyPlus e o WebView2 dentro).** Fundação (fase 0) e o núcleo da carga térmica
(fase 1, método Carrier) prontos e testados: arquivo `.enghvac`, desfazer e refazer, planta DXF de fundo, contorno à
mão com paredes e orientação automáticas, janelas e portas com altura digitada, regras normativas editáveis, ar
externo, carga hora a hora, pico simultâneo e memorial; na 0.2.0, seleção de equipamentos e terminais pelo cadastro, linha
frigorígena e dreno, redes de dutos (tabela ou desenho na planta) com perdas, pressão do ventilador e lista de
material. Pedido do Denys: **o `.exe` e o instalador saem a cada três
versões**; até lá, só código (a 0.3.0 é a primeira com instalador).

## Como rodar e conferir

```sh
bash hvac/ferramentas/conferir.sh                    # tudo de uma vez (fmt, clippy, testes, telas, métricas)
cargo test -p hvac-loads --test referencia      # motor × planilha do Laboratório Veterinário (26 ambientes)
cargo test -p hvac-units -p hvac-model -p hvac-geom -p hvac-psy -p hvac-norms -p hvac-loads \
  -p hvac-air -p hvac-calc -p hvac-store -p hvac-io-dxf -p hvac-report -p hvac-app-api -p hvac-cli
cargo check --target x86_64-pc-windows-gnu -p hvac-desktop   # a janela (só compila no alvo Windows)
cd app && pnpm check && pnpm test && pnpm build:hvac          # telas em dist-hvac
cargo run -p hvac-cli -- calcular obra.enghvac                # resumo pela linha de comando
```

Tipos das telas: depois de mudar um comando, `ENG_GERAR_TIPOS=1 cargo test -p hvac-app-api tipos_das_telas_em_dia`
regrava `app/src/hvac/gerado/api.ts`.

## O que está pronto (0.14.0)

| Crate | O que faz |
| --- | --- |
| `hvac-units` | kcal/h, W, BTU/h, TR (3024 kcal/h), m³/h, L/s |
| `hvac-model` | projeto, clima, materiais, ambientes, paredes, aberturas, cargas internas, regras por tipo de uso, cadastro |
| `hvac-geom` | área do contorno, normal externa e rumo de cada parede pelo norte, áreas líquidas por direção, alertas |
| `hvac-psy` | psicrometria com as fórmulas da planilha (confere célula a célula) |
| `hvac-norms` | quadro de normas e regras por tipo de uso (`dados/normas.json`, tudo com `conferido = false`) |
| `hvac-loads` | carga hora a hora por componente pelo Carrier ou pelo RTS (sol calculado, céu claro ASHRAE, sol-ar, séries CTS e RTS), sensível, latente, insuflamento, pico e simultaneidade |
| `hvac-air` | ar externo (NBR 16401-3, mínimo por pessoa, mínimo por área), exaustão, vazão total mínima; pressurização de escadas (NBR 14880) e coifas (NBR 14518) |
| `hvac-calc` | orquestra geometria → ar → carga → totais e alertas |
| `hvac-store` | arquivo `.enghvac` (SQLite com `rusqlite`), histórico de desfazer dentro do arquivo |
| `hvac-io-dxf` | DXF ASCII: linhas, polilinhas (com arcos), arcos, círculos e blocos, convertidos para metro |
| `hvac-ducts` | redes de dutos: vazões pela árvore de trechos, igual perda (fórmulas da planilha de dutos), caminho crítico, pressão, bitola, material |
| `hvac-catalogo` | catálogo de fabricantes que vem com o programa (`dados/catalogo/`, dados públicos com a fonte de cada número): procurar e copiar para o cadastro |
| `hvac-select` | seleção no cadastro: equipamento do ambiente, difusores e grelhas, ventilador, exaustor, veneziana |
| `hvac-refrig` | linha frigorígena (limites e carga adicional de fluido pelo cadastro) e dreno (faixas editáveis) |
| `hvac-central` | sistemas VRF (diâmetros e derivações pela tabela do fabricante, taxa de combinação, comprimentos, carga de fluido) e água gelada (tubos de aço ou PVC, bomba, chiller, torre) |
| `hvac-io-sheet` | importa a planilha de carga térmica antiga (abas PROJETO e C1…Cn, .xls ou .xlsx, com o calamine) como projeto com áreas digitadas |
| `hvac-drawing` | folhas A0 a A3 (NBR 10068): planta com ambientes, dutos em linha dupla, terminais, frigorígena, quadro de cargas, notas, norte e carimbo; detalhes típicos; saída DXF R12 e SVG |
| `hvac-io-ifc` | IFC em texto (STEP): IfcSpace por pavimento (extrusão ou brep facetado, posicionamentos em cadeia, unidades), paredes como fundo, sugestão de paredes externas |
| `hvac-sim` | EnergyPlus: gera o IDF do projeto (zonas, superfícies pelo U, vizinhos não condicionados, cargas com os perfis, ar externo, sistema ideal), roda o `energyplus` que vem com o instalador e lê picos e energia anual |
| `hvac-report` | memorial em HTML (imprime em PDF pela impressão do Windows) e CSV |
| `hvac-app-api` | comandos tipados `hvac_*`, validação, desfazer e refazer, gravação automática |
| `hvac-cli` | `enghvac calcular`, `memorial`, `csv`, `importar`, `folha`, `ifc` e `idf` |
| `apps/desktop` | `EngHVAC.exe` (Tauri): janela, Abrir e Salvar do Windows |

Janela (`app/src/hvac`), no formato do Revit:

| Parte | Arquivo | O que tem |
| --- | --- | --- |
| Faixa de cima | `casca/Faixa.svelte` | abas por etapa (Arquivo, Arquitetura, Carga térmica, Ar externo, Dutos, Frigorígena, VRF e água gelada, Saídas), cada uma com as suas ferramentas em grupos |
| Navegador (esquerda) | `casca/Navegador.svelte` | documentos, ambientes, redes com trechos, sistemas centrais e camadas do DXF |
| Centro | `telas/Planta.svelte` e os documentos em `telas/` | a planta, ou o documento aberto (dados da obra, resultados, folhas, memorial…) |
| Propriedades (direita) | `casca/Propriedades.svelte` | o item selecionado: resumo do cálculo e tudo o que se edita dele |
| Painel de baixo | `casca/PainelInferior.svelte` | tabelas de ambientes, equipamentos e dutos, e os alertas (clicar leva ao item) |

A seleção é uma só (`estado.svelte.ts`: `selecionarAmbiente`, `selecionarTrecho`): planta, Navegador,
tabelas e alertas mostram o mesmo item.

Telas no navegador, sem o `.exe` (para desenvolver e conferir):

```sh
cargo run -p hvac-cli -- servir            # o núcleo por HTTP em 127.0.0.1:8787
cd app && pnpm dev                          # as telas em http://localhost:5173/hvac.html
```

## Documentos

| Documento | O que tem |
| --- | --- |
| [docs/especificacao.md](docs/especificacao.md) | O que o software faz: escopo, normas, processo do projeto (2D e BIM), módulos e como calculam, bibliotecas, interface, validação, fases |
| [docs/documentacao-tecnica.md](docs/documentacao-tecnica.md) | Como será feito: tecnologia, divisão front-end × back-end, crates, modelo de dados, motores, API interna, janelas e ações, integrações, bibliotecas, qualidade, instalação, plano |
| [ROADMAP.md](ROADMAP.md) | Fases e situação de cada uma |

Os dois documentos têm uma versão viva, editável e com comentários:

- Especificação: https://claude.ai/artifact/UYC2WiKkP8zBpYi7Y96ZPB
- Documentação técnica: https://claude.ai/artifact/UVipBisJxQy3k7ziaHJsck

As cópias desta pasta são as que valem para o código. Quando o documento vivo mudar, atualize a cópia aqui no mesmo
commit da mudança de código que depende dela.

## Onde vai ficar cada coisa

| Parte | Pasta | O que vai ter |
| --- | --- | --- |
| Motor de cálculo | `crates/` (`hvac-*`) | um crate por assunto: unidades, modelo, geometria, psicrometria, normas, carga térmica, ar, seleção, traçado, dutos, frigorígena, orquestração, armazenamento, entrada e saída |
| API interna | `crates/` (`hvac-app-api`) | comandos, consultas e eventos entre telas e motor |
| Programa | `apps/desktop` (`EngHVAC.exe`) | a janela (Tauri) com o motor no mesmo processo |
| Telas | `../app/src/hvac` | telas em Svelte; `$lib` tem o canal com o núcleo, o modal e os avisos |
| Base dos comandos | `../crates/plataforma` | comandos tipados, registro, tipos das telas e o erro padrão |
| Bibliotecas iniciais | `dados/` | clima, materiais, tabelas Carrier, regras normativas, padrão de folha |
| Testes de referência | `testes/referencia/` | projetos com resultado esperado (primeiro: o Laboratório Veterinário) |
| Instalador | `instalador/` | `hvac.nsi`, `build-windows.sh`, imagens e LEIA-ME do pacote |

## Regras

Antes de cada commit, `bash hvac/ferramentas/conferir.sh` tem de passar. As regras do produto:

- **Código sempre comentado e fácil de manter**: `//!` em todo arquivo, `///` em todo item público; arquivo até 800
  linhas, função até 80. Toda fórmula cita a norma, o item ou a equação de onde vem.
- **Nenhum cálculo de engenharia no front-end.** A tela recebe do motor números e geometria prontos.
- **Cada número calculado sabe de onde veio** (entrada, tabela da norma ou equação), para o memorial e para o
  "ver a conta".
- **Normas são dados, não código**: regra nova ou revisada é registro novo nas bibliotecas, com norma, edição e item.
  O texto da norma não entra no repositório (direito autoral da ABNT), só os parâmetros e a referência.
- **O catálogo de fabricantes é estante, o cadastro é do usuário**: o programa traz os modelos de marcas reais tirados
  de documentos públicos (PBE/Inmetro, manuais de projeto), cada número com a fonte; só o que o usuário copia para
  o cadastro entra na seleção. Os PDFs dos fabricantes não entram no repositório, só os números
  (`ferramentas/catalogo/gerar.py` baixa, lê e grava os JSON).
- **O contorno dos ambientes no 2D é manual** (o reconhecimento automático de polilinhas erra demais); paredes,
  orientação e áreas por direção saem do contorno automaticamente.
- **Tudo funciona à mão**; automação (traçado semiautomático, sugestões) sempre pode ser editada.

## Referência do fluxo atual

As planilhas do Laboratório Veterinário (classificação dos ambientes, carga térmica pelo método Carrier, dutos de
renovação) mostram o fluxo que o Eng HVAC substitui. Elas não estão no repositório, porque têm dados de cliente e
quase 30 MB. Os números delas estão em `testes/referencia/laboratorio-veterinario.json` (só entradas e resultados),
extraídos por `ferramentas/extrair_referencia.py`, que também lista os **desvios** de cada aba: fórmulas que fogem
do método (resumo que soma a linha de outra orientação, iluminação convertida de W para kcal/h duas vezes, número
digitado por cima da fórmula). O motor segue o método; o teste compara todo o resto componente a componente, hora a
hora, em até 0,1 %. A planilha de dutos está em `testes/referencia/dutos-laboratorio.json` (39 trechos: largura,
diâmetro equivalente, velocidade, atrito e bitola batem com a planilha). As tabelas Carrier da planilha estão em `dados/carrier_20S.json`.
