# Eng HVAC — Documentação técnica

20/11/2026 · Eng. Denys Pinto Gonçalves

> Documento vivo: [Eng HVAC — Documentação técnica](https://claude.ai/artifact/UVipBisJxQy3k7ziaHJsck). Esta cópia é de 20/11/2026; quando os dois divergirem, atualize esta cópia a partir do documento.

Este documento detalha como o Eng HVAC será construído: tecnologia, divisão entre interface e motor de cálculo, código, dados, janelas e ações do usuário. O que o software faz está na especificação: [especificacao.md](especificacao.md).

## Decisões de tecnologia

O Eng HVAC segue o mesmo padrão do Eng CRM e do Eng ERP: programa Tauri 2 para Windows, com o motor em Rust e as telas em Svelte, 100% offline e entregue num único instalador .exe. Desde 02/12/2026 ele tem repositório próprio (EngenhariaDPG/HVAC-SISTEMA), só com o que é dele e a base dos comandos (`crates/plataforma`); onde este documento fala do repositório do Eng ou das integrações com o Eng CRM, é o plano original.

| Assunto                           | Escolha                                                                          | Por quê                                                                           |
|-----------------------------------|----------------------------------------------------------------------------------|-----------------------------------------------------------------------------------|
| Linguagens                        | Rust no back-end, TypeScript no front-end                                        | Mesmo padrão do Eng CRM e do Eng ERP                                              |
| Programa                          | Tauri 2: janela nativa com o motor em Rust no mesmo processo                     | É como o Eng e o Eng ERP são feitos; um .exe só                                   |
| Telas                             | Svelte 5 + TypeScript + Tailwind, com os componentes \$lib/ui e \$lib/kit do Eng | Mesmo visual, mesmos formulários e grades dos outros programas                    |
| Desenho 2D (planta, redes, folha) | PixiJS 8 (WebGL)                                                                 | Milhares de entidades de DXF com zoom e pan fluidos, seleção e atração a vértices |
| Vista 3D (fase 5)                 | three.js                                                                         | Padrão de 3D em WebGL, licença MIT                                                |
| Arquivo do projeto                | Um arquivo .enghvac por obra, que é um banco SQLite acessado pelo rusqlite      | Portátil, guarda junto da ART; SQLite embutido, sem mudar o sqlx do Eng             |
| Bibliotecas e cadastro            | SQLite na pasta do usuário, exportável e importável                              | Atualiza normas e cadastro sem mexer nos projetos                                 |
| Unidades                          | Tipos próprios em SI por dentro; kcal/h, BTU/h, TR, m³/h e mmCA na tela          | Impossível somar BTU/h com W por engano                                           |
| Memorial e especificação          | Geração de .tex compilado pelo Eng LaTeX (PDF) e .docx direto                    | Aproveita o Eng LaTeX; DOCX para quem quiser editar                               |
| Planilhas                         | Leitura e escrita de .xlsx e .csv                                                | Importação do cadastro e exportação de tabelas                                    |
| Simulação                         | EnergyPlus chamado como programa externo, com epJSON                             | Ferramenta do Departamento de Energia dos EUA, gratuita                           |
| Integração com o Eng CRM          | Leitura de clientes e obras pelo Eng Servidor (eng-protocolo)                    | Regra do repositório: programas da suíte não acessam o banco dos outros direto    |

## Divisão entre front-end e back-end

O front-end são as telas em Svelte (app/src/hvac), que rodam dentro da janela do Tauri. O back-end são os crates Rust em hvac/crates, sem nenhuma dependência de tela. Os dois rodam no mesmo .exe e só se falam pela hvac-app-api, exposta como comandos do Tauri (invoke) e eventos (emit). O canvas recebe do motor geometria pronta para desenhar; nenhum cálculo de engenharia roda no front-end.

![camadas · front-end, API, back-end e programas externos](img/camadas.png)

A interface manda comandos e consultas para a API e recebe eventos de volta. A API guarda o histórico de desfazer, pede ao hvac-calc o que precisa ser recalculado e grava tudo pelo hvac-store. Os programas externos (tracejados) são opcionais: o Eng HVAC funciona sem eles.

## Estrutura do código

O código é um workspace Cargo com um crate por assunto. Os crates de cálculo não dependem de nada da interface e podem ser testados e reaproveitados sozinhos, inclusive pelo Eng BIM.

| Crate         | Camada     | O que faz                                                                                                                |
|---------------|------------|--------------------------------------------------------------------------------------------------------------------------|
| hvac-units    | Base       | Grandezas com unidade (potência, vazão, pressão, temperatura) e conversões kcal/h, BTU/h, TR, m³/h, mmCA                 |
| hvac-model    | Base       | Tipos do projeto: obra, pavimento, ambiente, parede, abertura, zona, sistema, rede, equipamento. Só dados, sem cálculo   |
| hvac-geom     | Cálculo    | Contornos, divisão em paredes, orientação pelo norte, áreas por direção, paredes compartilhadas entre ambientes          |
| hvac-psy      | Cálculo    | Psicrometria com correção de altitude e posição solar                                                                    |
| hvac-norms    | Cálculo    | Motor de regras normativas: perfis, regras por tipo de ambiente, edição de cada norma                                    |
| hvac-loads    | Cálculo    | Carga térmica hora a hora: método RTS e método Carrier                                                                   |
| hvac-air      | Cálculo    | Balanço de ar: ar externo, exaustão, transferência, pressurização, pressão relativa                                      |
| hvac-select   | Cálculo    | Seleção de evaporadoras, condensadoras, terminais, ventiladores e filtros no cadastro do usuário                         |
| hvac-route    | Cálculo    | Traçado semiautomático das redes (A\* em grade sobre a planta)                                                           |
| hvac-ducts    | Cálculo    | Dutos: igual perda, Darcy-Weisbach com Colebrook, conexões, caminho crítico, material                                    |
| hvac-refrig   | Cálculo    | Linha frigorígena, refnets, carga adicional, dreno e isolamento                                                          |
| hvac-calc     | Cálculo    | Orquestra todos os motores: grafo de dependências e recálculo incremental                                                |
| hvac-store    | Dados      | Leitura e gravação do .enghvac e das bibliotecas (SQLite), migrações de versão, histórico de desfazer                    |
| hvac-io-dxf   | Integração | Ler a planta DXF e escrever as folhas em DXF                                                                             |
| hvac-io-ifc   | Integração | Ler e escrever IFC (STEP) só nas entidades necessárias                                                                   |
| hvac-io-sheet | Integração | Importar cadastro e exportar tabelas em XLSX e CSV                                                                       |
| hvac-report   | Saída      | Memorial e especificação: modelos, .tex para o Eng LaTeX, .docx                                                          |
| hvac-drawing  | Saída      | Padrão de folha, carimbo, layers, quadros e detalhes; monta a folha                                                      |
| hvac-sim      | Integração | Gera o epJSON, roda o EnergyPlus e lê os resultados                                                                      |
| hvac-app-api  | Aplicação  | A única porta entre interface e motor: comandos, consultas e eventos                                                     |
| hvac-ui       | Interface  | Programa Tauri (hvac/apps/desktop) e telas em Svelte (app/src/hvac): janelas, painéis, canvas 2D/3D, formulários, grades |
| hvac-cli      | Ferramenta | Roda cálculos e testes de referência por linha de comando (por exemplo, o Laboratório Veterinário)                       |

    eng-claude/                 # repositório do Eng (mesma base do Eng CRM e do Eng ERP)
      hvac/
        LEIA-ME.md              # onde fica cada coisa e regras do produto
        docs/                   # especificação, documentação técnica e decisões
        crates/                 # um crate por linha da tabela acima
        apps/desktop/           # EngHVAC.exe (Tauri)
        dados/                  # bibliotecas iniciais: clima, materiais, regras, padrão de folha
        testes/referencia/      # projetos de referência e resultados esperados
        instalador/             # script do instalador
      app/src/hvac/             # telas em Svelte, ao lado das do Eng e do ERP

## Modelo de dados

Há três bancos: o **projeto** (.enghvac, um por obra), as **bibliotecas** (clima, materiais, regras normativas, padrão de folha) e o **cadastro** do usuário (equipamentos e terminais). O projeto guarda uma cópia de tudo o que usou das bibliotecas e do cadastro, para nunca mudar sozinho.

### Projeto (.enghvac)

| Entidade              | Campos principais                                                                                                                                                 | Liga-se a                                         |
|-----------------------|-------------------------------------------------------------------------------------------------------------------------------------------------------------------|---------------------------------------------------|
| Projeto               | cliente, obra, endereço, cidade, UF, RT, CREA, ART, fase, revisão, método de carga (RTS ou Carrier), unidades de exibição                                         | Pavimentos, perfis normativos, condições externas |
| Condição externa      | TBS, TBU, amplitude, nível de frequência, latitude, altitude, fonte                                                                                               | Projeto                                           |
| Pavimento             | nome, cota, pé-direito padrão, planta de fundo (DXF ou IFC), norte                                                                                                | Ambientes, redes                                  |
| Ambiente              | nome, contorno (polígono), área, pé-direito, tipo de ambiente, perfil normativo, classificação (climatização, renovação, exaustão + observação), condição interna | Paredes, aberturas, cargas internas, zona         |
| Parede                | segmento, comprimento, orientação (N…NO), interna ou externa, vizinho, construção, sombreamento                                                                   | Ambiente, aberturas                               |
| Abertura              | tipo (janela ou porta), posição no segmento, largura, altura, peitoril, vidro, proteção solar                                                                     | Parede                                            |
| Piso, teto, cobertura | construção, condição (sobre solo, sobre ambiente, exposto ao sol)                                                                                                 | Ambiente                                          |
| Carga interna         | pessoas e atividade, iluminação (W/m²), lista de equipamentos (W), perfis horários                                                                                | Ambiente                                          |
| Zona                  | nome, ambientes, tipo de sistema                                                                                                                                  | Sistema                                           |
| Sistema               | tipo (split, multi, VRF, self, chiller), condensadora, taxa de combinação                                                                                         | Zonas, equipamentos                               |
| Equipamento instalado | tag, item do cadastro (cópia), quantidade, ambiente ou zona, folga calculada                                                                                      | Sistema, rede                                     |
| Rede                  | tipo (insuflamento, retorno, ar externo, exaustão, pressurização, frigorígena, dreno)                                                                             | Nós e trechos                                     |
| Nó e trecho           | posição, cota, vazão, seção ou diâmetro, comprimento, conexão, material, perdas                                                                                   | Rede, terminais                                   |
| Terminal              | difusor, grelha, veneziana, coifa, filtro: item do cadastro, vazão                                                                                                | Nó                                                |
| Resultado             | entrada (hash), saídas por hora, alertas, versão do motor                                                                                                         | Qualquer entidade calculada                       |
| Folha                 | formato, escala, pavimento, layers visíveis, quadros                                                                                                              | Padrão de folha                                   |
| Revisão               | número, data, descrição, autor                                                                                                                                    | Projeto                                           |

### Bibliotecas

| Tabela                                | Conteúdo                                                                            |
|---------------------------------------|-------------------------------------------------------------------------------------|
| Cidades e clima                       | condições de projeto por nível de frequência, latitude, altitude, arquivo EPW       |
| Materiais e construções               | condutividade, densidade, calor específico; camadas; U e séries de condução         |
| Vidros e proteções                    | U, SHGC, fatores de persiana e marco                                                |
| Tabelas Carrier                       | coeficientes de insolação e diferenciais equivalentes por latitude e orientação     |
| Normas e regras                       | norma, edição, item, tipo de ambiente, parâmetro, valor, unidade, UF ou município   |
| Perfis normativos e tipos de ambiente | regras ativadas, densidades padrão, perfis horários                                 |
| Coeficientes de conexão               | perda localizada por tipo de conexão de duto                                        |
| Padrão de folha                       | formatos, carimbo com variáveis, layers, estilos de linha e texto, detalhes típicos |

### Cadastro do usuário

Um registro por modelo, com campos obrigatórios por tipo (evaporadora, condensadora, difusor, grelha, veneziana, filtro, ventilador, exaustor, coifa). Cada tipo tem seu modelo de planilha para importação.

## Back-end: motores de cálculo

Cada motor é uma função pura: recebe dados do modelo e devolve um resultado com alertas e a origem de cada número (entrada, tabela da norma ou equação). Nenhum motor grava nada nem conhece a interface. Os nomes abaixo são as funções públicas de cada crate.

| Motor                             | Funções principais                                                                                                                          | Entradas                                                           | Saídas                                                                                                         |
|-----------------------------------|---------------------------------------------------------------------------------------------------------------------------------------------|--------------------------------------------------------------------|----------------------------------------------------------------------------------------------------------------|
| Geometria (hvac-geom)             | `dividir_contorno`, `orientar_parede`, `areas_por_direcao`, `paredes_compartilhadas`, `posicionar_abertura`                                 | contorno, norte, aberturas                                         | paredes com orientação, áreas líquidas por direção, internas × externas                                        |
| Psicrometria (hvac-psy)           | `estado_do_ar`, `entalpia`, `umidade_absoluta`, `densidade`, `posicao_solar`, `radiacao_ceu_claro`                                          | TBS, TBU ou UR, altitude, data, hora, latitude                     | estado completo do ar, ângulos e radiação solar                                                                |
| Normas (hvac-norms)               | `perfil_para`, `regras_do_ambiente`, `verificar_ambiente`, `citar_regra`                                                                    | tipo de projeto, tipo de ambiente, UF, município                   | parâmetros exigidos e lista de não conformidades com a origem                                                  |
| Carga térmica (hvac-loads)        | `carga_rts`, `carga_carrier`, `pico_ambiente`, `pico_simultaneo`                                                                            | ambiente, construções, clima, cargas internas, perfis              | carga sensível e latente hora a hora, por componente; pico e hora do pico                                      |
| Ar e exaustão (hvac-air)          | `ar_externo`, `exaustao`, `balanco_de_ar`, `pressao_relativa`, `pressurizacao_escada`, `vazao_coifa`                                        | ambiente, perfil normativo, equipamentos de cocção, portas         | vazões por ambiente, pressão relativa, carga de ventilação                                                     |
| Seleção (hvac-select)             | `selecionar_evaporadora`, `selecionar_condensadora`, `taxa_combinacao`, `selecionar_terminal`, `selecionar_ventilador`, `selecionar_filtro` | demandas, cadastro, critérios do usuário                           | opções ordenadas com folga, ou a demanda não coberta                                                           |
| Traçado (hvac-route)              | `grade_de_obstaculos`, `propor_percurso`, `ortogonalizar`, `inserir_conexoes`                                                               | planta, origem, destinos, regras de forro                          | percurso proposto editável                                                                                     |
| Dutos (hvac-ducts)                | `vazoes_por_trecho`, `dimensionar_igual_perda`, `perda_trecho`, `caminho_critico`, `retangular_equivalente`, `material_da_rede`             | rede, vazões, perda alvo, velocidades máximas, norma de construção | seções, velocidades, perdas, pressão do ventilador, chapa por bitola, isolamento, perfis, tirantes, homem-hora |
| Frigorígena e dreno (hvac-refrig) | `diametros_linha`, `refnets`, `verificar_limites`, `carga_adicional`, `vazao_condensado`, `diametro_dreno`, `espessura_isolamento`          | sistema, cadastro, percurso                                        | diâmetros, carga de gás, verificações, metros por diâmetro                                                     |
| Simulação (hvac-sim)              | `gerar_epjson`, `rodar_energyplus`, `ler_resultados`                                                                                        | projeto, arquivo climático                                         | carga de pico por balanço de calor, consumo anual, horas de desconforto                                        |
| Relatórios (hvac-report)          | `montar_memorial`, `gerar_tex`, `gerar_docx`, `gerar_especificacao`, `lista_de_materiais`                                                   | projeto e resultados                                               | memorial, especificação, listas                                                                                |
| Folha (hvac-drawing)              | `montar_folha`, `preencher_carimbo`, `quadro_equipamentos`, `inserir_detalhe`, `exportar_dxf`                                               | projeto, padrão de folha                                           | folha em DXF                                                                                                   |

Os dois métodos de carga compartilham a mesma entrada e o mesmo formato de saída. Por isso a interface pode mostrar os dois lado a lado para o mesmo ambiente.

## API interna (hvac-app-api)

A interface nunca mexe no modelo direto. Ela envia **comandos** (mudam o projeto e podem ser desfeitos), faz **consultas** (só leem) e recebe **eventos** (avisos de que algo mudou ou terminou de calcular). Essa separação é o que permite, no futuro, uma segunda interface ou um agente de IA operando o mesmo motor.

| Grupo           | Comandos                                                                                                                                        | Consultas                                                                                                     |
|-----------------|-------------------------------------------------------------------------------------------------------------------------------------------------|---------------------------------------------------------------------------------------------------------------|
| Projeto         | `NovoProjeto`, `AbrirProjeto`, `SalvarProjeto`, `DefinirDadosObra`, `DefinirClima`, `DefinirMetodoCarga`, `NovaRevisao`                         | `dados_projeto`, `revisoes`                                                                                   |
| Normas          | `DefinirTipoProjeto`, `AtribuirPerfil`, `EditarRegra`                                                                                           | `perfis_disponiveis`, `regras_aplicadas(ambiente)`, `nao_conformidades`                                       |
| Planta          | `ImportarDxf`, `ImportarIfc`, `DefinirNorte`, `NovoPavimento`                                                                                   | `entidades_visiveis(janela)`, `vertices_proximos(ponto)`                                                      |
| Ambientes       | `DesenharContorno`, `EditarContorno`, `ApagarAmbiente`, `ClassificarAmbiente`, `DefinirTipoAmbiente`, `DefinirCondicaoInterna`, `EditarEmMassa` | `ambientes`, `paredes(ambiente)`, `areas_por_direcao(ambiente)`                                               |
| Aberturas       | `DesenharAbertura`, `DefinirAltura`, `DefinirVidro`, `DefinirSombreamento`                                                                      | `aberturas(parede)`                                                                                           |
| Construções     | `NovaConstrucao`, `EditarCamadas`, `AtribuirConstrucao`                                                                                         | `transmitancia(construcao)`                                                                                   |
| Cargas internas | `DefinirPessoas`, `DefinirIluminacao`, `AdicionarEquipamentoInterno`, `DefinirPerfilHorario`                                                    | `cargas_internas(ambiente)`                                                                                   |
| Cálculo         | `Recalcular` (normalmente automático)                                                                                                           | `carga(ambiente)`, `carga_horaria`, `pico_simultaneo(zona)`, `vazoes(ambiente)`, `comparar_metodos(ambiente)` |
| Zonas e seleção | `CriarZona`, `MoverParaZona`, `SelecionarEquipamento`, `TrocarEquipamento`, `GerarTags`                                                         | `opcoes_selecao(zona)`, `folga(equipamento)`                                                                  |
| Cadastro        | `CadastrarItem`, `ImportarPlanilhaCadastro`, `ExportarModeloPlanilha`, `CopiarCadastro`                                                         | `itens(tipo, filtro)`, `campos_obrigatorios(tipo)`                                                            |
| Redes           | `ProporPercurso`, `DesenharTrecho`, `MoverVertice`, `InserirConexao`, `ApagarTrecho`, `LigarTerminal`, `DefinirPerdaAlvo`                       | `trechos(rede)`, `caminho_critico(rede)`, `material(rede)`                                                    |
| Saídas          | `GerarMemorial`, `GerarEspecificacao`, `GerarFolha`, `ExportarDxf`, `ExportarIfc`, `ExportarPlanilha`                                           | `previa_memorial`, `previa_folha`                                                                             |
| Simulação       | `RodarSimulacao`, `CancelarSimulacao`                                                                                                           | `resultado_simulacao`                                                                                         |
| Padrão de folha | `EditarCarimbo`, `EditarLayer`, `NovoDetalhe`, `ExportarPadrao`, `ImportarPadrao`                                                               | `padrao_atual`                                                                                                |
| Histórico       | `Desfazer`, `Refazer`                                                                                                                           | `historico`                                                                                                   |

**Eventos** enviados à interface: `ProjetoAlterado`, `CalculoIniciado`, `CalculoConcluido(entidades)`, `AlertaNovo`, `ImportacaoProgresso`, `SimulacaoProgresso`, `ErroDeArquivo`.

Cada comando é uma struct com validação própria: um comando inválido (por exemplo, contorno com menos de três vértices) volta com o motivo e não altera nada.

## Recálculo, desfazer e validação

- **Recálculo incremental**: o hvac-calc mantém um grafo de dependências (contorno → paredes → carga do ambiente → zona → seleção → redes → ventilador). Cada resultado guarda o hash das entradas; um comando só recalcula o que depende do que mudou.

- **Sem travar a tela**: os cálculos rodam em threads separadas (rayon). A interface mostra o resultado antigo esmaecido até chegar o novo.

- **Desfazer e refazer**: todo comando sabe gerar o seu inverso. O histórico fica no próprio arquivo do projeto e sobrevive a fechar e abrir.

- **Salvamento**: gravação automática a cada alteração em transação SQLite; nada se perde se o programa fechar de repente.

- **Validação em três níveis**:

  1.  **Bloqueio**: o comando é recusado (contorno aberto, altura de janela maior que o pé-direito).

  2.  **Erro de projeto**: aparece no painel de alertas e impede o memorial final (ambiente climatizado sem equipamento que atenda, regra normativa não cumprida, ventilador abaixo da perda do caminho crítico).

  3.  **Aviso**: só chama atenção (m²/TR fora da faixa usual, velocidade alta em duto, folga acima de 30%).

- **Origem de cada número**: todo valor calculado carrega de onde veio, para o memorial e para o usuário clicar e ver a conta.

## Front-end: janela principal

O programa tem uma janela só, no estilo dos programas de CAD. A área de trabalho no centro muda conforme a etapa; o resto fica sempre no mesmo lugar, e os painéis laterais podem ser movidos, encaixados ou soltos em outro monitor.

![janela principal · 7 áreas fixas e a área de trabalho](img/janela-principal.png)

A faixa de ferramentas mostra só as ações da etapa atual, para não ter centenas de botões na tela. O painel de alertas é o mesmo em todas as etapas, e clicar num alerta leva direto ao ambiente, equipamento ou trecho com problema.

## Janelas e ações do usuário

São dez telas de trabalho, uma por etapa do projeto, mais quatro telas de apoio. Todas usam o mesmo layout: a área central muda, e os painéis de projeto, propriedades e alertas ficam sempre à mão.

| Tela                          | O que aparece                                                                                                                                          | Ações do usuário                                                                                                                                                                                                                                                                    |
|-------------------------------|--------------------------------------------------------------------------------------------------------------------------------------------------------|-------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| 1\. Projeto e normas          | Dados da obra e do RT, cidade e condições externas, tipo de projeto, perfis normativos ativos, método de carga                                         | Preencher dados (ou puxar do Eng CRM); escolher cidade e nível de frequência; escolher tipo de projeto; ligar ou desligar perfis; escolher RTS ou Carrier; abrir regras de uma norma                                                                                                |
| 2\. Planta                    | Canvas 2D com a planta DXF ou o modelo IFC, pavimentos em abas, rosa dos ventos                                                                        | Importar DXF ou IFC; criar pavimento; definir norte; desenhar contorno clicando nos cantos (com atração a vértices e ortogonal); editar e apagar contorno; desenhar janela ou porta sobre a parede e digitar a altura; marcar sombreamento; passar o mouse para destacar o ambiente |
| 3\. Classificação             | Grade: ambiente, tipo de ambiente, perfil, climatização, renovação, exaustão, observação                                                               | Marcar Sim/Não; escolher tipo de ambiente (o perfil sugere as marcações); escrever observação; editar várias linhas de uma vez                                                                                                                                                      |
| 4\. Construções               | Lista de construções; editor de camadas; U calculado                                                                                                   | Criar a partir da biblioteca; adicionar, remover e reordenar camadas; atribuir às paredes, pisos e coberturas (por seleção na planta ou na grade)                                                                                                                                   |
| 5\. Ambientes                 | Grade com uma linha por ambiente: área, pé-direito, pessoas, iluminação, equipamentos, perfis; ao abrir a linha, as paredes por direção e as aberturas | Editar células; copiar e colar do Excel; aplicar um valor a vários; adicionar equipamentos internos; escolher perfil horário                                                                                                                                                        |
| 6\. Resultados                | Tabela por ambiente e por zona (kcal/h, TR, m²/TR, vazões); gráfico das 24 h; divisão por componente; comparação RTS × Carrier                         | Ordenar e filtrar; clicar num número para ver a conta; trocar unidade; comparar métodos; exportar tabela                                                                                                                                                                            |
| 7\. Seleção                   | Zonas e sistemas; para cada um, opções do cadastro com folga em cor; taxa de combinação do VRF                                                         | Criar zona e arrastar ambientes; escolher ou trocar equipamento; gerar tags; ver o que falta quando nada atende                                                                                                                                                                     |
| 8\. Redes                     | Canvas sobre a planta com as redes por cor; tabela de trechos ao lado; caminho crítico destacado                                                       | Escolher tipo de rede; propor percurso (clicar origem e destinos); desenhar trecho a trecho; mover vértice; inserir ou trocar conexão; ligar terminal; mudar perda alvo; ver material da rede                                                                                       |
| 9\. Folha                     | Prévia da folha: moldura, carimbo, planta, redes, quadros e detalhes                                                                                   | Escolher formato e escala; posicionar a vista; ligar ou desligar layers; inserir detalhe; preencher revisão; exportar DXF                                                                                                                                                           |
| 10\. Memorial e especificação | Prévia do documento com sumário                                                                                                                        | Escolher seções; editar textos fixos do modelo; gerar PDF (Eng LaTeX) ou DOCX; gerar especificação e lista de materiais                                                                                                                                                             |
| Simulação                     | Configuração do arquivo climático; progresso; resultados e comparação de alternativas                                                                  | Escolher EPW; definir alternativas; rodar e cancelar; comparar                                                                                                                                                                                                                      |
| Cadastro                      | Lista por tipo de item; formulário com campos obrigatórios                                                                                             | Cadastrar, editar, duplicar, apagar; baixar o modelo de planilha; importar planilha (com relatório do que entrou e do que foi recusado)                                                                                                                                             |
| Normas e bibliotecas          | Árvore de normas, regras e tabelas; clima; materiais; tabelas Carrier                                                                                  | Consultar; editar regra com registro de quem e quando; importar e exportar pacote                                                                                                                                                                                                   |
| Padrão de folha               | Editor do carimbo com variáveis, tabela de layers, biblioteca de detalhes                                                                              | Editar geometria e campos do carimbo; criar, renomear e recolorir layer; criar detalhe a partir de um DXF; exportar e importar o padrão                                                                                                                                             |

## Diálogos, assistentes e atalhos

| Diálogo ou assistente | Quando abre                         | O que faz                                                                                 |
|-----------------------|-------------------------------------|-------------------------------------------------------------------------------------------|
| Novo projeto          | Arquivo → Novo                      | Pede obra, cidade, tipo de projeto e método de carga; cria o .enghvac                     |
| Importar planta       | Tela Planta                         | Escolhe DXF ou IFC, pavimento, unidade do desenho e layers a mostrar                      |
| Ver a conta           | Clique em qualquer número calculado | Mostra fórmula, valores usados e a regra ou tabela de origem                              |
| Importar cadastro     | Tela Cadastro                       | Escolhe a planilha, mostra prévia, aponta campos faltando e importa só o válido           |
| Nova revisão          | Menu Projeto                        | Registra número, data e descrição; aparece no carimbo e no memorial                       |
| Gerar documentos      | Telas 9 e 10                        | Escolhe saídas (PDF, DOCX, DXF, IFC, CSV) e pasta; avisa se há erros de projeto pendentes |
| Configurações         | Menu Ferramentas                    | Unidades de exibição, caminho do Eng LaTeX e do EnergyPlus, conexão com o Eng CRM, tema   |

Atalhos de teclado, no estilo dos programas de CAD:

| Atalho                   | Ação                                                  |
|--------------------------|-------------------------------------------------------|
| Ctrl+N / Ctrl+O / Ctrl+S | Novo, abrir, salvar cópia                             |
| Ctrl+Z / Ctrl+Y          | Desfazer, refazer                                     |
| C                        | Desenhar contorno de ambiente                         |
| J / P                    | Desenhar janela / porta                               |
| R                        | Desenhar trecho de rede                               |
| Enter / Esc              | Fechar contorno / cancelar ferramenta                 |
| F3 / F8                  | Ligar ou desligar atração a vértices / modo ortogonal |
| F5                       | Recalcular tudo                                       |
| Ctrl+F                   | Procurar ambiente, equipamento ou trecho              |

## Arquivos, formatos e integrações

O Eng HVAC não usa nenhuma API de internet. Todas as integrações são por arquivo ou por programa local.

| Integração                                    | Direção          | Como funciona                                                                                                                                                 |
|-----------------------------------------------|------------------|---------------------------------------------------------------------------------------------------------------------------------------------------------------|
| DXF (AutoCAD)                                 | Entrada e saída  | Entrada: a planta já limpa pelo preparador de plantas (layers AC-01 e MEC_03 reconhecidos). Saída: as folhas com as redes, nos layers do padrão               |
| DWG                                           | Entrada          | Convertido para DXF antes de importar (pelo preparador de plantas ou pelo CAD do usuário)                                                                     |
| IFC                                           | Entrada e saída  | Entrada: espaços, paredes, janelas, portas, lajes e fronteiras de espaço. Saída: dutos, tubos, terminais e equipamentos como objetos MEP, para abrir no Revit |
| XLSX e CSV                                    | Entrada e saída  | Entrada: cadastro de equipamentos e colagem de ambientes. Saída: qualquer tabela, lista de materiais e ficha do PMOC                                          |
| Eng LaTeX                                     | Saída            | O Eng HVAC gera o .tex do memorial e chama o compilador do Eng LaTeX por linha de comando para obter o PDF                                                    |
| DOCX                                          | Saída            | Memorial e especificação editáveis no Word                                                                                                                    |
| EnergyPlus                                    | Saída e retorno  | Gera o epJSON, roda o EnergyPlus como processo separado com o arquivo climático EPW e lê os resultados                                                        |
| Eng CRM                                       | Entrada opcional | Leitura de clientes e obras pelo Eng Servidor (eng-protocolo), como os outros programas da suíte, para preencher a tela Projeto; nunca escreve lá             |
| Pacotes de normas, cadastro e padrão de folha | Entrada e saída  | Arquivos próprios (.engpack) para levar configurações de uma máquina para outra                                                                               |

## Bibliotecas

Todas são de código aberto e foram conferidas no crates.io e no npm em 20/11/2026. As versões seguem as que o repositório do Eng já usa quando a biblioteca é a mesma, e ficam fixas no Cargo.lock e no pnpm-lock.

| Biblioteca                             | Versão          | Para quê                                                                  | Lado      |
|----------------------------------------|-----------------|---------------------------------------------------------------------------|-----------|
| tauri, @tauri-apps/api                 | 2               | Janela nativa e ponte entre telas e motor (invoke e eventos)              | Os dois   |
| svelte, tailwindcss, vite              | 5, 4, 6         | Telas, estilo e empacotamento do front-end, como no Eng                   | Front-end |
| \$lib/ui, \$lib/kit (do Eng)           | —               | Componentes, formulários e grades já usados no Eng CRM e no ERP           | Front-end |
| pixi.js                                | 8.23            | Canvas 2D em WebGL: planta, contornos, redes, folha                       | Front-end |
| three                                  | 0.187           | Vista 3D do modelo IFC e das redes (fase 5)                               | Front-end |
| vitest                                 | 3               | Testes das telas                                                          | Front-end |
| eng-plataforma, eng-protocolo (do Eng) | —               | Utilitários comuns, identidade do produto, conversa com o Eng Servidor    | Back-end  |
| rusqlite (bundled)                     | 0.32            | Arquivo do projeto (ADR 0050, ajuste de 21/11/2026)                       | Back-end  |
| dxf                                    | 0.6             | Ler e escrever DXF                                                        | Back-end  |
| geo, i_overlay                         | 0.33, 9.2       | Polígonos, áreas e paredes compartilhadas                                 | Back-end  |
| rstar                                  | 0.14            | Índice espacial para seleção e atração a vértices (enviado pronto à tela) | Back-end  |
| nalgebra                               | 0.35            | Vetores e transformações 3D do IFC                                        | Back-end  |
| pathfinding                            | 4.16            | Busca A\* do traçado semiautomático                                       | Back-end  |
| petgraph                               | 0.8             | Árvore das redes e grafo de dependências do recálculo                     | Back-end  |
| rayon                                  | 1.12            | Cálculo em paralelo                                                       | Back-end  |
| serde, serde_json                      | 1.0             | Mensagens entre telas e motor; geração do epJSON                          | Back-end  |
| blake3                                 | 1.8             | Hash das entradas para o recálculo incremental                            | Back-end  |
| calamine, rust_xlsxwriter              | 0.38, 0.103     | Ler e gravar XLSX                                                         | Back-end  |
| docx-rs                                | 0.4             | Gerar DOCX                                                                | Back-end  |
| chrono, uuid                           | 0.4, 1.29       | Datas de revisão e identificadores                                        | Back-end  |
| thiserror, tracing                     | 2.0, 0.1        | Erros claros e registro em arquivo                                        | Back-end  |
| approx, proptest, insta                | 0.5, 1.12, 1.49 | Testes numéricos, por propriedade e por comparação de saída               | Back-end  |

O leitor e escritor de IFC será próprio (formato STEP em texto), só nas entidades necessárias. Se a geometria 3D de algum modelo exigir mais, o IfcOpenShell (licença LGPL) pode rodar como processo separado. As unidades também serão tipos próprios, mais simples que o crate uom para as unidades usadas no Brasil (kcal/h, TR, mmCA).

## Qualidade: código, testes, erros e logs

- **Código comentado em português**: toda função pública com comentário de documentação (o que faz, unidades, de onde vem a fórmula); toda fórmula com a norma, o item ou a equação de origem.

- **Um assunto por arquivo**, arquivo até 800 linhas e função até 80, comentário de arquivo e de todo item público (regras do repositório Eng, com missing_docs ligado), nomes em português para o domínio (ambiente, parede, vazão) e sem atalhos que escondam regra de negócio.

- **Formatação e análise automáticas**: rustfmt e clippy sem avisos em todo commit.

- **Testes unitários** em cada motor, com valores conferidos contra tabelas (psicrometria, perda em dutos, conversões).

- **Testes de referência** em tests/referencia: o Laboratório Veterinário (modo Carrier, até 1% de diferença) e o exemplo resolvido do RTS da ASHRAE (até 2%). Rodam com `hvac-cli testar`.

- **Testes por propriedade**: por exemplo, a soma das áreas por direção é igual ao perímetro vezes o pé-direito menos as aberturas.

- **Testes de saída**: o memorial e a folha gerados são comparados com uma versão aprovada; qualquer mudança aparece para revisão.

- **Erros**: cada crate tem seus tipos de erro com mensagem em português para o usuário. Nenhum erro vira número na tela.

- **Logs**: arquivo diário na pasta do usuário, com comandos executados e erros, para investigar problemas.

- **Integração contínua**: GitHub Actions compila, roda clippy e todos os testes a cada push.

## Instalação e atualização

- **Um único .exe** instala o programa, as bibliotecas iniciais (clima, materiais, normas, padrão de folha) e os modelos de memorial, no mesmo padrão dos outros Eng.

- **Atualização**: todo instalador novo atualiza o que já está instalado, sem apagar cadastro, bibliotecas editadas ou projetos.

- **Migrações**: ao abrir um projeto de versão antiga, o hvac-store o atualiza e guarda uma cópia de segurança do original.

- **Componentes opcionais**: EnergyPlus baixado pelo instalador na versão mais recente, se o usuário quiser simulação. O Eng LaTeX e o Eng CRM são detectados se já estiverem instalados.

- **Pastas**: programa em Arquivos de Programas; bibliotecas, cadastro, padrão de folha e logs na pasta do usuário; projetos onde o usuário quiser.

## Plano de implementação

As fases são as mesmas da especificação. Cada fase termina com um programa que roda e um portão de validação.

| Fase                | Crates construídos ou ampliados                                                                                                                            | Telas                                          | Entrega e portão                                                                                            |
|---------------------|------------------------------------------------------------------------------------------------------------------------------------------------------------|------------------------------------------------|-------------------------------------------------------------------------------------------------------------|
| 0\. Fundação        | workspace, hvac-units, hvac-model, hvac-store, hvac-app-api, hvac-cli, esqueleto do hvac-ui                                                                | Janela principal vazia, abrir e salvar projeto | Projeto abre, salva, desfaz e refaz; integração contínua rodando                                            |
| 1\. Núcleo          | hvac-psy, hvac-norms (todas as normas), hvac-geom, hvac-loads (RTS e Carrier), hvac-air, hvac-calc, hvac-io-dxf (leitura), hvac-report (memorial de carga) | 1 a 6 e 10 (só carga), Normas e bibliotecas    | Memorial de carga e vazões em PDF; reproduz o Laboratório Veterinário em até 1% e bate com o HAP em até 10% |
| 2\. Seleção         | hvac-select, hvac-io-sheet                                                                                                                                 | 7, Cadastro                                    | Seleção com folga e tags; usado num projeto real com ART                                                    |
| 3\. Redes em 2D     | hvac-route, hvac-ducts, hvac-refrig                                                                                                                        | 8                                              | Dutos, frigorígena, dreno, venezianas, filtros e ventiladores; rede conferida à mão                         |
| 4\. Folha           | hvac-drawing, hvac-io-dxf (escrita), hvac-report completo                                                                                                  | 9, 10 completa, Padrão de folha                | Folhas DXF, especificação e memorial completo; aprovados num projeto entregue                               |
| 5\. BIM e simulação | hvac-io-ifc, vista 3D, hvac-sim                                                                                                                            | Planta em 3D, Simulação                        | IFC de entrada e saída; simulação anual comparando alternativas                                             |

Dentro de cada fase, a ordem é sempre: modelo de dados, motor com testes, comando na API, tela. Assim o cálculo já está validado quando a tela chega.

## Decisões em aberto

- **Identidade do produto**: o Eng HVAC é um terceiro produto no repositório do Eng (como o Eng ERP), com pastas, instalador e identidade próprios. Proposto na ADR 0050 (docs/decisoes/0050-eng-hvac-produto.md), espera o seu aceite.

- **Visual**: seguir o mesmo tema do Eng, com uma cor própria do produto (como o índigo do ERP)?

- **Integração com o Eng CRM** já na fase 1 ou depois?

- **Regra da 3.0**: o repositório está em "só correções" até a 3.0. O Eng HVAC entra como produto separado, sem mexer no Eng CRM, mas isso também precisa do seu aceite.
