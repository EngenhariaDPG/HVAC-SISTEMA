# Eng HVAC — Especificação do software de dimensionamento de ar-condicionado

20/11/2026 · Eng. Denys Pinto Gonçalves

> Documento vivo: [Eng HVAC — Especificação](https://claude.ai/artifact/UYC2WiKkP8zBpYi7Y96ZPB). Esta cópia é de 20/11/2026; quando os dois divergirem, atualize esta cópia a partir do documento.

## Objetivo e escopo

O Eng HVAC faz o projeto de climatização completo, da planta civil à folha: enquadramento normativo, carga térmica, demanda de ar externo e de refrigeração (TR), seleção de difusores e equipamentos, redes, memorial, especificação e detalhes. A entrada pode ser uma planta 2D (DWG/DXF) ou um modelo BIM (IFC), e as duas chegam ao mesmo cálculo.

O primeiro usuário é o próprio escritório (um engenheiro fazendo tudo). Uma versão para vender a projetistas e instaladores vem depois e não muda a v1.

| O que o software faz | Fase |
| --- | --- |
| Enquadramento normativo completo: climatização, exaustão, renovação de ar e pressurização | 1 |
| Carga térmica de resfriamento por ambiente, zona e sistema | 1 |
| Vazões de ar externo, exaustão e pressurização (L/s e m³/h) e demanda de refrigeração (kW e TR) por ambiente | 1 |
| Seleção de difusores, grelhas e equipamentos dentro do cadastro feito pelo próprio usuário | 2 |
| Traçado das redes, manual ou semiautomático, sempre editável | 3 |
| Dutos de insuflamento e renovação, linha frigorígena, dreno, venezianas, filtros e ventiladores | 3 |
| Folhas em DXF com detalhes típicos, especificação técnica e memorial completo | 4 |
| Entrada e saída em IFC (modelo 3D para abrir no Revit) | 5 |
| Simulação energética anual com o EnergyPlus | 5 |

Ficam de fora: carga de aquecimento, câmaras frigoríficas, CFD e qualquer alteração na arquitetura. O software lê a planta civil, mas nunca a modifica.

## Normas e referências

Todas as normas de climatização, exaustão, renovação de ar e pressurização entram desde a fase 1. Cada exigência vira uma regra no software, com a norma, a edição e o item de onde saiu, e o memorial cita essa origem em cada linha.

| Grupo | Norma | Onde entra no software |
| --- | --- | --- |
| Projeto e cálculo | ABNT NBR 16401-1:2024, projeto das instalações | Condições de projeto, carga térmica, requisitos gerais; também vale para ambientes sem norma específica |
| Projeto e cálculo | ABNT NBR 16401-2, conforto térmico | Faixas de temperatura e umidade internas |
| Projeto e cálculo | ABNT NBR 16401-3, qualidade do ar interior | Ar externo por pessoa e por área, filtragem |
| Residencial | ABNT NBR 16655-1 (02/2018), split e compacto: projeto e instalação | Regras de instalação residencial |
| Residencial | ABNT NBR 16655-2, estanqueidade, desidratação e carga de fluido | Especificação e memorial |
| Residencial | ABNT NBR 16655-3 (07/2019), método de cálculo da carga térmica residencial | Segundo método de carga, para residências |
| Ambientes especiais | ABNT NBR 7256 (08/2021), estabelecimentos de saúde | Perfis de saúde: renovações, filtragem, pressão, umidade |
| Ambientes especiais | ABNT NBR 17207 (07/2025), TI, telecom e data center | Perfis de salas técnicas e data center |
| Ambientes especiais | ABNT NBR 10080 (1987), salas de computadores | Perfil legado; confirmar se ainda se aplica junto da 17207 |
| Ambientes especiais | Série ABNT NBR ISO 14644, salas limpas | Classe de limpeza, renovações, filtros absolutos, cascata de pressão |
| Exaustão e ventilação | ABNT NBR 14518 (05/2020), ventilação de cozinhas profissionais | Coifas, exaustão e ar de reposição |
| Exaustão e ventilação | Instruções técnicas do Corpo de Bombeiros do estado e código de obras municipal | Ventilação e exaustão de garagens e subsolos, controle de fumaça; parâmetros por estado e município |
| Pressurização | ABNT NBR 14880 (01/2014) e IT 10 do CBMMG | Pressurização de escadas de segurança |
| Qualidade do ar e operação | ABNT NBR 17037 (2023), padrões de qualidade do ar interior | Limites de referência no memorial e no PMOC |
| Qualidade do ar e operação | ABNT NBR 13971 (01/2014), manutenção programada | Dados entregues ao PMOC |
| Qualidade do ar e operação | ABNT NBR 15848 (03/2024), obras, reformas e manutenção que afetam o ar interior | Requisitos de projeto para acesso, limpeza e inspeção |
| Qualidade do ar e operação | Lei 13.589/2018, Portaria GM/MS 3.523/1998, RE ANVISA 09/2003, RDC 50/2002 | PMOC e requisitos sanitários |
| Materiais | ABNT NBR 7541 (07/2004), tubo de cobre para refrigeração | Especificação da linha frigorígena |
| Materiais | Normas ABNT de dutos em painéis pré-isolados e de ventiladores (números a confirmar) | Especificação de dutos e ventiladores |
| Desenho | ABNT NBR 16752 (2020), folhas de desenho; NBR 16861 (2020), linhas e escrita | Padrão de folha, carimbo e espessuras de linha |
| Termos | ABNT NBR 17081 (04/2023), terminologia | Glossário do memorial |
| Referências de método | ASHRAE Handbook Fundamentals; SMACNA | Método RTS, psicrometria, dutos e construção de dutos |

**Normas como dados.** Cada regra é um registro: norma, edição, item, tipo de ambiente, parâmetro, valor e unidade. As regras ficam num banco editável e versionado, separado do código. Quando uma norma for revisada, basta atualizar as regras, e cada projeto guarda a edição que usou.

**Direito autoral.** O texto das normas é da ABNT. O software guarda só parâmetros e a referência ao item, preenchidos a partir de uma cópia licenciada. Se o Eng HVAC for vendido, esse pacote de regras precisa de análise jurídica antes.

### Enquadramento por tipo de projeto

O primeiro passo do projeto é dizer que tipo de instalação é. O software ativa um **perfil normativo**, e cada ambiente herda dele vazões mínimas, renovações por hora, classe de filtragem, pressão relativa, temperatura e umidade. O projetista confirma ou ajusta.

| Tipo de projeto | Normas que o perfil ativa | O que muda no cálculo |
| --- | --- | --- |
| Conforto (escritório, comércio, escola, academia) | NBR 16401-1, -2 e -3; NBR 17037; Lei 13.589 (PMOC) | Ar externo por pessoa e por área, filtragem mínima |
| Residencial com split | NBR 16655-1, -2 e -3 | Carga pelo método residencial da 16655-3, regras de instalação |
| Saúde (EAS: hospital, clínica, consultório, laboratório de análises) | [NBR 7256](https://normas.com.br/visualizar/abnt-nbr-nm/5659/abnt-nbr7256-tratamento-de-ar-em-estabelecimentos-assistenciais-de-saude-eas-requisitos-para-projeto-e-execucao-das-instalacoes) (08/2021); RDC 50/2002 da ANVISA | Renovações por hora, ar externo total, filtros finos e absolutos, pressão positiva ou negativa, umidade controlada |
| Cozinha profissional | NBR 14518 | Vazão das coifas, exaustão e ar de reposição |
| Sala limpa e laboratório especial | Série NBR ISO 14644 | Classe de limpeza, renovações, filtros absolutos, cascata de pressão |
| Salas técnicas e data center | NBR 17207 | Carga de TI, redundância, faixas de temperatura e umidade |
| Garagens e subsolos | IT do Corpo de Bombeiros do estado e código de obras | Trocas por hora, exaustão mecânica ou natural, detecção de CO |
| Escadas de segurança | NBR 14880 e IT 10 do CBMMG (ou a IT do estado da obra) | Vazão de pressurização pelas portas e frestas, pressão diferencial |

As regras do Corpo de Bombeiros e do código de obras mudam de estado para estado e de cidade para cidade. O perfil é escolhido pela UF e pelo município da obra, e Minas Gerais vem preenchido primeiro.

Um projeto pode misturar perfis: uma clínica com recepção de conforto e salas de procedimento EAS. O perfil fica no ambiente, não no projeto inteiro.

Edições confirmadas no catálogo da ABNT: 16401-1, 16655-1 e -3, 7256, 14518, 17207, 15848, 13971, 7541, 14880, 17081 e 16752. Ainda falta confirmar a edição vigente das partes 2 e 3 da 16401 e se a NBR 10080 continua aplicável.

## Processo do projeto: o que é automático e o que é manual

O software automatiza o cálculo e deixa com o projetista as decisões e as revisões. Tudo o que for gerado automaticamente pode ser editado, e a edição recalcula o que depende dela.

![processo · da planta civil às saídas, por 2D ou por BIM](img/processo.png)

A diferença entre os caminhos está só no começo. No 2D a planta passa pela limpeza manual e o projetista desenha o contorno de cada ambiente; o software calcula as paredes e a orientação de cada uma. No BIM os espaços, paredes e janelas já vêm com tipo no IFC.

No 2D, o software não tenta reconhecer ambientes sozinho pelas polilinhas, porque isso erra demais em plantas de arquitetos diferentes. O contorno é sempre do projetista, e janelas e portas também: ele as desenha por cima da planta, sobre a parede, e só acrescenta a altura. O software associa cada uma à parede onde foi desenhada. A partir dele, o software faz o que dá para confiar: divide o contorno em paredes, dá a orientação de cada uma pelo norte (N, NE, L, SE, S, SO, O, NO) e soma as áreas por direção, descontando janelas e portas. É exatamente o que hoje se preenche à mão nas abas D1 a D26.

| Etapa | O software faz | O projetista faz |
| --- | --- | --- |
| 1. Receber a planta civil | Abre DWG/DXF ou IFC | Escolhe o caminho |
| 2. Enquadramento normativo | Sugere o perfil normativo pelo tipo de edificação e de ambiente | Confirma o tipo de projeto e classifica cada ambiente: climatização, renovação e exaustão (Sim/Não, com observação) |
| 3. Limpeza da planta (só 2D) | O preparador de plantas tira cotas, notas, carimbo e eixos | Revisa e marca os ambientes climatizados |
| 4. Ambientes e envoltória | 2D: a partir do contorno desenhado pelo projetista, calcula área, perímetro, comprimento e orientação de cada parede pelo norte, e separa paredes internas (compartilhadas com outro contorno) de externas. IFC: lê espaços, paredes, janelas e orientação direto do modelo | 2D: desenha o contorno de cada ambiente clicando nos cantos sobre a planta, desenha janelas e portas por cima da planta (o traço dá a largura) e digita a altura de cada uma, e confirma o norte. IFC: corrige o que vier errado. Nos dois: marca sombreamentos |
| 5. Uso dos ambientes | Preenche ocupação, iluminação e equipamentos pelo perfil do tipo de ambiente | Ajusta pessoas e equipamentos reais |
| 6. Carga térmica | Calcula as 24 horas, o pico e a parcela de cada componente | Revisa os alertas (W/m² fora da faixa usual) |
| 7. Demandas | Vazão de ar externo e TR por ambiente e por zona | Aprova e agrupa em zonas |
| 8. Seleção | Propõe difusores e equipamentos do cadastro do usuário, com a folga | Escolhe entre as opções ou troca |
| 9. Traçado das redes | Semiautomático: propõe o percurso entre os pontos que o projetista indica | Desenha ou corrige o percurso |
| 10. Dimensionamento | Dutos, frigorígena, dreno, venezianas, filtros e ventiladores; recalcula a cada edição | Confere o caminho crítico e os limites |
| 11. Saídas | Memorial, especificação, lista de materiais e folhas com detalhes | Revisa, ajusta a folha e assina |
| 12. Simulação (opcional) | Gera o modelo, roda o EnergyPlus e traz os resultados | Interpreta e compara alternativas |

## Referência: o fluxo atual (Laboratório Veterinário)

As planilhas do Laboratório Veterinário são o fluxo que o Eng HVAC vai substituir. Cada aba vira uma tela ou um módulo, e esse projeto vira o primeiro caso de teste: o software precisa reproduzir os números dele.

| Planilha ou aba | O que faz hoje | Onde fica no Eng HVAC |
| --- | --- | --- |
| Classificação dos Ambientes | Matriz de 19 ambientes × climatização, renovação e exaustão (Sim/Não), com observações, como somar a exaustão da capela da Clivagem à renovação | Etapa própria logo após o enquadramento: três marcações e uma observação por ambiente, sugeridas pelo perfil normativo e editáveis |
| CTERMICA, aba PROJETO | Resumo por ambiente: TR, vazão insuflada, m², m²/TR, calor sensível e ar externo; externas 35 °C TBS e 22 °C TBU, internas 22 °C e 50% | Tela de resultados e primeira tabela do memorial |
| Abas D1 a D26 | Entradas de cada ambiente: áreas por orientação (alvenaria e vidro), paredes internas, piso, portas, telhado, pessoas, equipamentos em W, iluminação em W/m², Fp e Fa da NBR 16401-3, pé-direito | Grade de ambientes e detalhe de fachadas |
| Abas C1 a C26 | Cálculo hora a hora (6 h às 5 h) pelo método Carrier: coeficientes de insolação para 20° S, diferenciais equivalentes de temperatura, U fixos em kcal/h·m²·°C, perfis de ocupação e uso, ar externo, insuflamento com ΔT de 11 °C | Motor de carga térmica, modo Carrier |
| Abas Geral - 1 e GERAL | Soma hora a hora e pico simultâneo: 25,50 TR às 19 h, contra 25,61 TR somando os picos de cada ambiente | Resumo por zona e por sistema |
| Aba Equipamentos | Carga e vazão de cada ambiente contra a capacidade e a vazão da evaporadora, com ATENDE ou NÃO ATENDE e tag | Seleção (módulo 5) |
| Aba venezianas | Venezianas por trecho, ventiladores (vazão, pressão, modelo, rotação), filtros G4, condensadoras VRF com taxa de combinação de 130%, metros de tubo por diâmetro com 15% de acréscimo | Módulos 7 e 9 e lista de materiais |
| Dimensionamento de Dutos (Renovação 1 e 2) | Trechos com vazão, seção, bitola, velocidade e perdas por igual perda de 0,09 mmCA/m (ABNT ou SMACNA), mais levantamento de chapa por bitola, isolamento, perfis, tirantes e homem-hora | Módulo 6, lista de materiais e base de orçamento |

### O que muda no software por causa das planilhas

- **Dois métodos de carga térmica**: o Carrier, igual ao das planilhas, para dar continuidade e comparar projetos antigos; e o RTS da ASHRAE. O memorial diz qual foi usado.
- **Unidades de trabalho**: kcal/h, BTU/h, TR, m³/h e mmCA na tela e no memorial, com SI por dentro.
- **Classificação dos ambientes** vira etapa do processo, antes da carga térmica.
- **Lista de materiais e base de orçamento**: quilos de chapa por bitola, isolamento, perfis, tirantes, metros de tubo por diâmetro e homem-hora saem direto das redes.
- **Tags automáticas** (UE-1-001, VT-001, UC-01) e fichas de ventiladores e condensadoras.

## Módulos e como calculam

São treze módulos. Os de cálculo ficam numa biblioteca separada da interface, testada sozinha. Internamente tudo é SI (W, kW, L/s, Pa); BTU/h e TR aparecem só na tela e no memorial (1 TR = 12.000 BTU/h = 3,517 kW).

### 1. Dados do projeto e clima

- Cidade → TBS e TBU de projeto (nível de frequência escolhido, padrão 1%), amplitude diária, latitude e altitude.
- A altitude corrige a densidade do ar e a pressão atmosférica da psicrometria (Juiz de Fora fica perto de 700 m).
- Condições internas por tipo de ambiente (padrão 24 °C e 50% UR), editáveis.
- Perfil de temperatura hora a hora no dia de projeto, montado com a amplitude diária.

### 2. Carga térmica (método RTS da ASHRAE)

O motor usa o Radiant Time Series, o mesmo método do CYPETHERM LOADS. Ele separa cada ganho em parcela convectiva (vira carga na hora) e radiante (vira carga com atraso), calcula as 24 horas e procura o pico.

O software tem também o **modo Carrier**, o mesmo método das planilhas atuais: coeficientes de insolação e diferenciais equivalentes de temperatura por orientação e latitude, U fixos e perfis horários, em kcal/h. Ele serve para dar continuidade aos projetos antigos e para comparar os dois métodos no mesmo ambiente.

| Componente | Como entra |
| --- | --- |
| Paredes e coberturas | Temperatura sol-ar × U × A, com atraso pelas séries de condução (CTS) do tipo de construção |
| Vidros, condução | U × A × (Text − Tint), hora a hora |
| Vidros, radiação solar | Radiação direta e difusa (céu claro da ASHRAE) × SHGC × sombreamento interno e externo |
| Pessoas | Ganho sensível e latente por atividade, × número de pessoas × perfil de ocupação |
| Iluminação e equipamentos | W/m² ou lista de potências × fator de uso × perfil |
| Infiltração | Vazão por frestas ou renovações por hora, sensível e latente |
| Ar externo | Calculado no módulo 3, somado ao ambiente ou à serpentina |
| Ventilador e dutos | Ganho do motor e do duto fora do ambiente climatizado, em % configurável |

Carga de ar (infiltração e ar externo), com vazão Q em L/s e Δw em kg/kg:

```latex
q_s = 1{,}23 \, Q \, \Delta T \qquad q_l = 3010 \, \frac{Q}{1000} \, \Delta w \quad [\mathrm{W}]
```

O coeficiente 1,23 é ao nível do mar; o software o corrige pela densidade na altitude da obra. Um fator de segurança opcional entra no fim, em linha própria do memorial, nunca escondido.

Há também um **modo rápido** para residencial e pequeno comércio: mesmo motor, mas com construções e perfis padrão preenchidos. Assim não existe um segundo método para manter.

### 3. Ar externo (NBR 16401-3)

Vazão eficaz da zona = parcela por pessoa + parcela por área, dividida pela eficiência de distribuição do ar:

```latex
V_{ef} = \frac{P_z \, F_p + A_z \, F_a}{E_z}
```

- Fp (L/s por pessoa) e Fa (L/s por m²) vêm da tabela da norma pelo tipo de ambiente; Ez pelo tipo de insuflamento.
- A saída é a vazão por ambiente e por sistema, e a recomendação de caixa de renovação, ERV ou ar tratado.
- O software alerta quando um split sem tomada de ar externo atende um ambiente que exige renovação.

### 4. Exaustão, ventilação mecânica e pressurização

Todo ambiente tem um **balanço de ar**: insuflamento, retorno, ar externo, exaustão e transferência de ou para os vizinhos. Do balanço sai a pressão relativa (positiva, negativa ou neutra), que o perfil normativo exige em saúde, sala limpa e cozinha.

| Sistema | Como o software dimensiona |
| --- | --- |
| Sanitários, vestiários, copas, depósitos | Vazão por trocas por hora ou por peça sanitária, conforme o perfil; ar de transferência pela porta ou grelha |
| Cozinha profissional (NBR 14518) | Vazão de cada coifa pelo tipo de equipamento de cocção e pela geometria; ar de reposição; velocidade e material do duto de gordura |
| Garagens e subsolos | Trocas por hora ou vazão por área da IT do estado; posição de tomadas e descargas; detecção de CO |
| Salas técnicas e data center (NBR 17207) | Carga de TI, redundância e ventilação de emergência |
| Laboratórios e capelas | Vazão de exaustão das capelas e pressão negativa do ambiente |
| Pressurização de escadas (NBR 14880, IT 10 do CBMMG) | Vazão pelos escapes nas portas e frestas, número de portas abertas, pressão diferencial, tomada de ar e ventilador |

As vazões de exaustão e pressurização entram nas mesmas redes, venezianas, filtros e ventiladores dos módulos 6 e 9, e saem no memorial com a regra de origem.

### 5. Seleção de equipamentos

A seleção é a última etapa do cálculo. O que a carga térmica precisa entregar são duas demandas por ambiente e por zona: vazão de ar de renovação e refrigeração em TR. Com elas se escolhem os difusores e os equipamentos.

- **Cadastro do usuário**: o software vem sem marcas nem modelos. O próprio usuário cadastra equipamentos, difusores, grelhas, venezianas, filtros, ventiladores, exaustores e coifas.
- **Três formas de cadastrar**: formulário na tela; importação de planilha (CSV ou XLSX) a partir de um modelo por tipo de item, que o software gera vazio; ou cópia do cadastro de outro projeto ou de outro usuário.
- **Campos por tipo**: cada tipo de item tem campos obrigatórios (por exemplo, capacidade total e sensível, vazão, pressão disponível e diâmetros de linha para um split dutado). O software recusa o item incompleto e diz o que falta.
- A seleção escolhe só dentro do cadastro. Se nada atender, o software informa a demanda que faltou cobrir em vez de inventar um equipamento.

* Compara a carga da zona com a capacidade do catálogo, já corrigida pela temperatura externa e pelo comprimento de linha.
* Verifica a capacidade **sensível** contra a carga sensível (FCS), e não só a total. É o erro mais comum em sala lotada.
* No VRF, soma as evaporadoras, calcula a taxa de combinação (normalmente 50% a 130%, conforme o fabricante) e sugere a condensadora.
* Cada seleção mostra a folga em % e o motivo da escolha, que vão para o memorial.

### 6. Dutos, difusores e grelhas

- Rede montada como árvore de trechos: vazão, comprimento e conexões de cada trecho.
- Método de igual perda de carga (padrão 0,8 a 1,0 Pa/m) com limite de velocidade por tipo de trecho; recuperação estática fica como opção.
- Perda distribuída por Darcy-Weisbach com fator de atrito de Colebrook; perda localizada por coeficientes de conexão.
- Duto retangular equivalente ao circular pela fórmula de Huebscher, arredondado para medidas comerciais.
- Soma o caminho crítico e compara com a pressão disponível do equipamento.
- Difusores e grelhas por vazão, alcance e nível de ruído do catálogo.

```latex
\Delta p = f \, \frac{L}{D_h} \, \frac{\rho V^2}{2} + \sum C \, \frac{\rho V^2}{2}
```

Cada trecho também gera material: área e peso de chapa por bitola (#26 a #18), isolamento, perfis de reforço, tirantes e homem-hora, como na planilha de dutos atual. A soma vai para a lista de materiais e serve de base de orçamento.

### 7. Linha frigorífica, dreno e isolamento

- **Split e multi-split**: diâmetros do fabricante, comprimento equivalente com curvas, verificação de comprimento máximo e desnível, carga adicional de gás em g/m acima do comprimento pré-carregado.
- **VRF**: diâmetro de cada trecho e refnet pela capacidade a jusante, pelas tabelas do fabricante; verificação de comprimento total, maior trecho e desníveis.
- Cálculo próprio de queda de pressão e velocidade mínima de retorno de óleo fica para a v2, porque o fabricante manda no projeto.
- **Dreno**: vazão de condensado a partir da carga latente, diâmetro, declividade mínima (padrão 1%) e sifão.
- **Isolamento**: espessura por diâmetro e condição do ambiente, para não condensar.

```latex
\dot m_{cond} = \frac{q_l}{h_{fg}} \approx \frac{q_l \,[\mathrm{W}]}{2450} \;\; [\mathrm{g/s}]
```

### 8. Traçado das redes (manual ou semiautomático)

O percurso precisa ser sempre editável, porque nenhum traçado automático acerta forro, viga e shaft sozinho.

- **Semiautomático**: o projetista indica a origem (equipamento, tomada de ar) e os destinos (difusores, evaporadoras). O software propõe um percurso ortogonal por corredores e áreas de forro, desviando de paredes e shafts, por busca de caminho em grade (A\*).
- **Manual**: desenha trecho a trecho, com as conexões inseridas sozinhas.
- **Edição**: mover vértice, trocar trecho, inserir ou apagar conexão. A cada edição o software recalcula comprimentos, conexões, perdas e diâmetros.
- **Regras**: altura útil do forro, cruzamento entre redes e distância mínima de parede, configuráveis por projeto.
- No 2D o traçado é em planta com cota de altura; no IFC é em 3D.

### 9. Venezianas, filtros e ventiladores

- **Veneziana externa**: área de face pela vazão e pela velocidade máxima de face, corrigida pela área livre do modelo escolhido.
- **Filtros**: classe exigida pelo perfil normativo do ambiente, área de face pela velocidade, perda de carga inicial e final.
- **Ventiladores**: vazão e pressão total do caminho crítico (dutos + filtros + veneziana + terminal + margem). Seleção na lista com o ponto de operação sobre a curva do fabricante.

### 10. Desenho, padrão de folha e detalhes

O padrão de folha é criado por nós e vem pronto no software, mas tudo nele é editável pelo usuário num editor próprio: carimbo, layers, quadros e detalhes. O padrão editado vale para os próximos projetos e pode ser exportado e importado.

- **Formatos e carimbo**: folhas A0 a A4 conforme a [NBR 16752](https://www.target.com.br/produtos/normas-tecnicas/45083/nbr16752-desenho-tecnico-requisitos-para-apresentacao-em-folhas-de-desenho) (2020, confirmada em 01/2025), com o selo no canto inferior direito. Os campos do selo são variáveis preenchidas pelo projeto: empresa e logo, obra, endereço, cliente, título da folha, fase (estudo, anteprojeto, executivo), escala, data, número da folha, tabela de revisões, RT com CREA e número da ART.
- **Linhas e textos**: espessuras e alturas de texto pela NBR 16861, ligadas a cada layer.
- **Quadros automáticos**: legenda, quadro de equipamentos, quadro de difusores e grelhas, notas gerais, todos atualizados quando o projeto muda.
- **Detalhes típicos**: biblioteca de blocos editáveis (instalação de evaporadora, dreno com sifão, suporte de duto, veneziana, caixa de filtro, coifa, passagem de linha frigorígena). O usuário pode criar os próprios.
- **Saída**: DXF com as redes desenhadas sobre a base arquitetônica. A edição final pode continuar no CAD do projetista.
- No caminho BIM, as redes também saem como objetos MEP do IFC (dutos, tubos, terminais de ar, equipamentos) para abrir no Revit.

Proposta de layers (nomes, cores e linhas editáveis; AC-01 e MEC\_03 são os que o preparador de plantas já gera):

| Layer | Conteúdo | Linha |
| --- | --- | --- |
| AC-01 | Base arquitetônica limpa | Contínua fina, cinza |
| MEC\_03 | Nomes e áreas dos ambientes | Texto verde |
| AC-DUTO-INSUF | Dutos de insuflamento | Contínua |
| AC-DUTO-RET | Dutos de retorno | Tracejada |
| AC-DUTO-AREXT | Ar externo e renovação | Contínua |
| AC-DUTO-EXAUST | Exaustão, coifas e pressurização | Traço e ponto |
| AC-FRIG | Linha frigorígena | Contínua |
| AC-DRENO | Dreno | Tracejada |
| AC-EQUIP | Equipamentos e ventiladores | Contínua grossa |
| AC-TERMINAL | Difusores, grelhas e venezianas | Contínua |
| AC-TEXTO | Etiquetas, dimensões de duto, diâmetros | Texto |
| AC-DETALHE | Detalhes típicos | Conforme o bloco |
| AC-FOLHA | Moldura, selo e quadros | Conforme a NBR 16752 |

### 11. Especificação técnica

Texto gerado a partir do que foi selecionado: equipamentos, chapa e espessura dos dutos, isolamento, tubo de cobre, filtros, testes, balanceamento e comissionamento. Sai de um modelo editável do escritório, preenchido com os dados do projeto.

### 12. Simulação com EnergyPlus

A ferramenta do governo americano é o [EnergyPlus](https://casrai.org/guides/energyplus), mantido pelo Departamento de Energia. É código aberto, com licença permissiva tipo BSD, roda por linha de comando e lê um arquivo de modelo (IDF ou epJSON) mais um arquivo climático (EPW). O [OpenStudio](https://www.energy.gov/node/951324) é o kit de desenvolvimento em volta dele.

- **Integração**: o Eng HVAC escreve o epJSON a partir do próprio modelo (zonas, construções, cargas internas, horários e sistema), roda o EnergyPlus em segundo plano e lê os resultados de volta. A licença permite distribuir o EnergyPlus junto.
- **Clima**: arquivos EPW das cidades brasileiras; o [LabEEE/UFSC](https://labeee.ufsc.br/downloads/arquivos-climaticos) indica os arquivos TMYx e desaconselha os antigos INMET.
- **Para que serve**: conferir o pico com um método mais completo (balanço de calor), estimar consumo anual em kWh, comparar alternativas (split, VRF, self) e medir horas de desconforto.
- **Por que não converter o IFC direto**: a conversão depende das fronteiras de espaço de segundo nível no IFC, que [nenhuma ferramenta BIM exporta direito](https://discovery-pp.ucl.ac.uk/id/eprint/10063047/1/C39.pdf). Por isso a simulação sai do modelo de ambientes que o Eng HVAC já montou e revisou, e não do IFC bruto.

### 13. Memorial e saídas

O memorial é a razão de existir do software. Cada número sai com sua origem: dado de entrada, tabela da norma ou equação.

1. Identificação: obra, cliente, RT com CREA e campo de ART.
2. Normas e premissas: condições externas e internas, nível de frequência, fatores adotados.
3. Construções com U calculado camada a camada.
4. Carga por ambiente, com tabela por componente e gráfico das 24 horas.
5. Resumo por zona e por sistema, simultâneo e não simultâneo, em kW, BTU/h e TR.
6. Ar externo por ambiente.
7. Equipamentos selecionados com folga e justificativa.
8. Dutos, linha frigorífica e dreno: tabelas de trechos.
9. Anexos: ficha de equipamentos para o PMOC e lista de materiais.

Formatos: PDF (gerando .tex e compilando no Eng LaTeX), DOCX editável e CSV da lista de equipamentos.

## Bibliotecas de dados

O software vale o que valem as bibliotecas. Elas ficam num banco local separado do projeto, editáveis, e cada registro guarda a fonte. O projeto grava uma cópia dos dados que usou, para que um projeto antigo não mude quando a biblioteca for atualizada.

| Biblioteca | Conteúdo | Fonte |
| --- | --- | --- |
| Clima | TBS e TBU de projeto por nível de frequência, amplitude diária, latitude e altitude das cidades brasileiras | NBR 16401-1 e dados climáticos da ASHRAE |
| Materiais | Condutividade, densidade e calor específico | NBR 15220-2 |
| Construções | Paredes, coberturas e lajes típicas do Brasil montadas por camadas, com U e série de condução | Montadas a partir dos materiais |
| Vidros e proteções | U, SHGC, persianas, cortinas e brises | ASHRAE e fabricantes |
| Ocupação e atividade | Ganho sensível e latente por pessoa e fração radiante | ASHRAE Fundamentals |
| Tipos de ambiente | Densidade de pessoas, iluminação e equipamentos padrão, Fp, Fa, condições internas e perfis de uso | NBR 16401-1 e 16401-3 |
| Equipamentos | Capacidade total e sensível, correções, vazão, pressão disponível, diâmetros e limites de linha, carga adicional | Cadastrado pelo usuário (formulário ou planilha); o software vem vazio |
| Conexões de duto | Coeficientes de perda localizada | Literatura publicada (SMACNA, ASHRAE) |
| Tubos e isolamento | Diâmetros e espessuras de tubos de cobre, espessuras de isolamento | Normas de tubos de cobre e fabricantes |

Equipamentos e terminais não vêm de fábrica: o cadastro é do usuário (módulo 5). Clima, materiais, ocupação e regras normativas vêm preenchidos e podem ser editados.

## Arquitetura técnica

![arquitetura · 3 entradas, motor com 9 módulos, EnergyPlus externo, 5 saídas](img/arquitetura-geral.png)

A interface só edita o projeto; todo cálculo fica no motor, uma biblioteca Rust sem tela. O mesmo motor pode ser usado depois dentro do Eng BIM.

- **Linguagem**: Rust, um .exe único para Windows, 100% offline, no mesmo padrão dos outros programas Eng.
- **Interface**: o mesmo toolkit dos outros Eng. O editor gráfico de planta e redes reaproveita o que for feito no preparador de plantas e no Eng BIM.
- **Leitura de DXF**: biblioteca Rust de DXF, reconhecendo os layers padrão que o preparador de plantas já gera (MEC\_03, Parede Interna, COTAS).
- **Leitura e escrita de IFC**: leitor próprio do formato STEP só para as entidades necessárias (espaços, paredes, janelas, lajes, fronteiras de espaço). Se a geometria 3D exigir, usar o IfcOpenShell (LGPL) num processo separado.
- **EnergyPlus**: chamado como programa externo, recebendo epJSON e devolvendo resultados. O Eng HVAC funciona normalmente sem ele instalado.
- **Arquivo do projeto**: um .enghvac por obra (SQLite por dentro), fácil de copiar e guardar junto da ART.
- **Bibliotecas**: banco separado, atualizável sem mexer nos projetos já feitos.
- **Unidades com tipo próprio** (W, L/s, Pa): o compilador impede somar BTU/h com W por engano.
- **Código comentado em português**, um módulo por assunto, com o número da equação ou da tabela da norma no comentário de cada fórmula.

## Interface

Dez telas, uma por etapa, numa barra lateral fixa. Cada tela mostra à direita o resultado parcial atualizado. Duas telas são gráficas (planta e redes), porque reconhecer ambientes e traçar dutos só dá para revisar vendo o desenho.

| Tela | O que se faz nela |
| --- | --- |
| Projeto e normas | Dados da obra, RT, cidade, condições de projeto, perfil normativo e editor das regras normativas |
| Planta | Vista 2D ou 3D da edificação; no 2D, ferramenta de contorno (clicar nos cantos, com atração aos vértices da planta) e a mesma ferramenta para janelas e portas, desenhadas por cima da parede com a altura digitada; paredes e orientação calculadas na hora; ambiente destacado ao passar o mouse |
| Construções | Montar paredes, coberturas e vidros por camadas, com o U calculado na hora |
| Ambientes | Grade com uma linha por ambiente; copiar, colar e editar em massa; perfil normativo por ambiente |
| Resultados | Carga e demandas por ambiente e por zona, gráfico das 24 h, divisão por componente, alertas |
| Seleção | Zonas, equipamentos e difusores do cadastro, folga mostrada em cor; cadastro e importação de planilha |
| Redes | Editor gráfico de traçado sobre a planta: dutos, frigorígena e dreno, com perdas e diâmetros ao lado de cada trecho e caminho crítico destacado |
| Folha | Pré-visualização da folha e editor do padrão: carimbo, layers, quadros e detalhes típicos |
| Simulação | Rodar o EnergyPlus e comparar alternativas |
| Memorial e especificação | Pré-visualização, escolha de seções e exportação |

## Validação dos cálculos

Nada vai para um memorial assinado sem passar por quatro verificações.

1. **Testes unitários** do motor: psicrometria contra as tabelas da ASHRAE, posição solar, conversões de unidade e perda de carga em dutos contra exemplos resolvidos.
2. **Exemplos do Handbook**: reproduzir o exemplo resolvido do método RTS da ASHRAE dentro de 2%.
3. **Comparação com o HAP** (teste de 90 dias): três projetos (residencial, escritório, loja ou academia) calculados nos dois. Meta: diferença de até 10% por zona, com cada diferença explicada.
4. Laboratório Veterinário no modo Carrier: reproduzir os 25 ambientes da planilha dentro de 1%. **Projetos reais já entregues**: recalcular e comparar com o que foi instalado e está funcionando.

Os testes rodam a cada mudança no código, para que um ajuste em um módulo não quebre outro sem ninguém ver.

## Fases de desenvolvimento

![fases · 5 fases, 4 portões de validação](img/fases.png)

Cada fase termina com algo que já serve em projeto real, e a seguinte só começa depois que o portão anterior for cumprido. A fase 1 já entrega o que hoje não existe no mercado: carga térmica pela NBR 16401 com memorial em português.

## Decisões em aberto

Estas respostas mudam o que se constrói primeiro.

Já decidido: todas as normas de climatização, exaustão, renovação e pressurização entram na fase 1; marcas e modelos são cadastrados pelo usuário; o padrão de folha é criado por nós e fica editável.

- [ ] **Nome**: Eng HVAC está como nome de trabalho.
- [ ] **Uso interno ou produto para vender**: muda o acabamento, o licenciamento e a análise jurídica do pacote de regras normativas.
- [ ] **Normas em mãos**: quais destas você já tem em cópia licenciada (16401-1/2/3, 7256, 14518, 16655, 17207, 14880)? As regras só podem ser preenchidas a partir delas.
- [ ] **Estados além de MG**: em quais outros estados você projeta? Define quais instruções de Bombeiros entram primeiro.
- [ ] **Memorial e especificação**: há um modelo seu a seguir? PDF pelo Eng LaTeX, DOCX ou os dois?
- [ ] **Traçado semiautomático**: o forro de referência vem da planta (áreas de forro) ou o projetista desenha os corredores disponíveis?
- [ ] **Simulação**: distribuir o EnergyPlus junto com o instalador, ou usar só se estiver instalado na máquina?

## Fontes

- [Normas vigentes do comitê CB-055 da ABNT (Target Normas)](https://www.normas.com.br/produto/normas-brasileiras-e-mercosul/pesquisar/cb-055/refrigeracao-ar-condicionado-ventilacao-e-aquecimento/1)
- [NBR 7256: histórico de edições (Target Normas)](https://normas.com.br/visualizar/abnt-nbr-nm/5659/abnt-nbr7256-tratamento-de-ar-em-estabelecimentos-assistenciais-de-saude-eas-requisitos-para-projeto-e-execucao-das-instalacoes)
- [NBR 14518, ventilação de cozinhas profissionais](https://www.normas.com.br/visualizar/abnt-nbr-nm/20109/nbr14518-sistemas-de-ventilacao-para-cozinhas-profissionais)
- [NBR 14880, pressurização de escadas (CB-024)](https://normas.com.br/produto/normas-brasileiras-e-mercosul/pesquisar/cb-024/seguranca-contra-incendio/palavra/863/1)
- [IT 10 do CBMMG, pressurização de escada de segurança](https://bombeiros.mg.gov.br/images/stories/dat/it/it_10_pressurizacao_de_escada_de_seguranca.pdf)
- [NBR 16752, folhas de desenho](https://www.target.com.br/produtos/normas-tecnicas/45083/nbr16752-desenho-tecnico-requisitos-para-apresentacao-em-folhas-de-desenho)
- [EnergyPlus: arquivos, linha de comando e licença (CASRAI)](https://casrai.org/guides/energyplus)
- [OpenStudio (Departamento de Energia dos EUA)](https://www.energy.gov/node/951324)
- [Arquivos climáticos para simulação (LabEEE/UFSC)](https://labeee.ufsc.br/downloads/arquivos-climaticos)
- [Conversão de IFC para EnergyPlus e fronteiras de espaço (UCL)](https://discovery-pp.ucl.ac.uk/id/eprint/10063047/1/C39.pdf)
