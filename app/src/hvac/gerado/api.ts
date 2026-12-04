// Gerado de `hvac-app-api` (comandos tipados, ADR 0022). NÃO EDITE À MÃO:
// ENG_GERAR_TIPOS=1 cargo test -p hvac-app-api tipos_das_telas_em_dia

export type Abertura = { 
/**
 * Identificador (único no projeto).
 */
id: number, 
/**
 * Índice da parede no ambiente.
 */
parede: number, 
/**
 * Janela ou porta.
 */
tipo: TipoAbertura, 
/**
 * Distância do início da parede até o começo da abertura (m).
 */
posicao_m: number, 
/**
 * Largura (m).
 */
largura_m: number, 
/**
 * Altura digitada pelo usuário (m).
 */
altura_m: number, 
/**
 * Peitoril (m). Só para conferir se a abertura cabe no pé-direito.
 */
peitoril_m: number, };

export type Alerta = { 
/**
 * Gravidade.
 */
gravidade: Gravidade, 
/**
 * Ambiente a que se refere (`None` = projeto).
 */
ambiente: number | null, 
/**
 * Texto para o engenheiro.
 */
mensagem: string, };

export type Ambiente = { 
/**
 * Identificador (único no projeto, dado pelo programa).
 */
id: number, 
/**
 * Nome ("Sala de cirurgia 1").
 */
nome: string, 
/**
 * Tipo de uso: id da categoria em `hvac-norms` ("escritorio", "laboratorio"…).
 */
tipo_uso: string, 
/**
 * O que o ambiente precisa (climatização, renovação, exaustão).
 */
classificacao: Classificacao, 
/**
 * Contorno em metros, na ordem dos cliques (o último liga no primeiro). Vazio = áreas manuais.
 */
contorno: Array<Ponto>, 
/**
 * Uma parede por lado do contorno: a parede `i` vai do ponto `i` ao ponto `i + 1`.
 */
paredes: Array<Parede>, 
/**
 * Janelas e portas desenhadas sobre as paredes.
 */
aberturas: Array<Abertura>, 
/**
 * Áreas digitadas quando não há contorno.
 */
areas_manuais: AreasManuais, 
/**
 * Pé-direito (m).
 */
pe_direito_m: number, 
/**
 * Diferenças de temperatura com os vizinhos não condicionados.
 */
vizinhos: Vizinhos, 
/**
 * O que há em cima do ambiente.
 */
cobertura: Cobertura, 
/**
 * Ocupação.
 */
pessoas: Pessoas, 
/**
 * Iluminação.
 */
iluminacao: Iluminacao, 
/**
 * Equipamentos que dissipam calor no ambiente.
 */
equipamentos: Array<EquipamentoInterno>, 
/**
 * Perfil de uso dos equipamentos.
 */
perfil_equipamentos: Array<number>, 
/**
 * Ar externo por pessoa (m³/h) digitado pelo usuário. `None` = o da norma (`hvac-air`).
 */
ar_externo_m3h_pessoa: number | null, 
/**
 * Como o ar é insuflado e retirado: dá o `Ez` da NBR 16401-3 (Tabela 2).
 */
distribuicao_ar: DistribuicaoAr, 
/**
 * Fator de segurança sobre a carga (%).
 */
fator_seguranca_pct: number, 
/**
 * Equipamento escolhido pelo usuário (`None` = o programa sugere pelo cadastro).
 */
equipamento: Escolha | null, 
/**
 * Linha frigorígena e dreno do equipamento do ambiente.
 */
frigorigena: LinhaFrigorigena, };

export type AreasManuais = { 
/**
 * Área de piso (m²).
 */
area_piso_m2: number, 
/**
 * Fachadas: alvenaria e vidro por rumo.
 */
fachadas: Array<FachadaManual>, 
/**
 * Alvenaria de paredes internas com vizinho não condicionado (m²).
 */
parede_interna_m2: number, 
/**
 * Vidro em paredes internas (m²).
 */
vidro_interno_m2: number, 
/**
 * Portas (m²).
 */
portas_m2: number, };

export type Biblioteca = { 
/**
 * Quadro de normas.
 */
normas: Array<Norma>, 
/**
 * Exigências por tipo de uso.
 */
categorias: Array<CategoriaUso>, };

export type Cadastro = { 
/**
 * Itens, na ordem em que foram cadastrados.
 */
itens: Array<ItemCadastro>, 
/**
 * Detalhes típicos importados pelo usuário (valem para todos os projetos).
 */
detalhes: Array<DetalheTipico>, 
/**
 * Próximo id livre.
 */
proximo_id: number, };

export type Camada = { 
/**
 * Identificador interno (fixo: o programa sabe o que vai em cada uma).
 */
id: string, 
/**
 * Nome da camada no DXF (editável).
 */
nome: string, 
/**
 * Cor do AutoCAD (índice ACI, 1 a 255).
 */
cor: number, 
/**
 * Aparece na folha?
 */
visivel: boolean, };

export type CampoCarimbo = { 
/**
 * Rótulo ("Obra", "Responsável técnico").
 */
rotulo: string, 
/**
 * Texto fixo. Vazio = o dado do projeto indicado em `chave`.
 */
valor: string, 
/**
 * De onde vem o dado quando `valor` está vazio: `obra`, `cliente`, `endereco`, `responsavel`,
 * `crea`, `art`, `revisao`, `data`, `escala`, `folha`, `titulo`.
 */
chave: string, };

export type CategoriaUso = { 
/**
 * Identificador ("escritorio").
 */
id: string, 
/**
 * Nome para mostrar.
 */
nome: string, 
/**
 * Grupo (Comercial, Saúde, Educação, Indústria, Apoio…).
 */
grupo: string, 
/**
 * Vazão por pessoa da NBR 16401-3 (L/s·pessoa) nos níveis 1, 2 e 3. Vazio = sem valor.
 */
fp_l_s_pessoa: Array<number>, 
/**
 * Vazão por área da NBR 16401-3 (L/s·m²) nos níveis 1, 2 e 3. Vazio = sem valor.
 */
fa_l_s_m2: Array<number>, 
/**
 * Ar externo mínimo por pessoa (m³/h), quando outra regra pede (ANVISA RE 9: 27).
 */
ar_minimo_m3h_pessoa: number | null, 
/**
 * Ar externo mínimo por área (m³/h·m²), quando a norma dá por área (NBR 7256).
 */
ar_externo_m3h_m2: number | null, 
/**
 * Vazão de ar total mínima (m³/h·m²), quando a norma exige (NBR 7256).
 */
ar_total_m3h_m2: number | null, 
/**
 * Exaustão mínima por área (m³/h·m²).
 */
exaustao_m3h_m2: number | null, 
/**
 * Exaustão mínima em renovações por hora do volume.
 */
exaustao_renovacoes_h: number | null, 
/**
 * Pressão relativa exigida.
 */
pressao: Pressao, 
/**
 * Filtragem mínima exigida (texto da norma: "G4", "G3 + F8 + A3"…).
 */
filtragem: string, 
/**
 * Área por pessoa sugerida para estimar a ocupação (m²/pessoa). Zero = sem sugestão.
 */
m2_por_pessoa: number, 
/**
 * Iluminação sugerida (W/m²). Zero = sem sugestão.
 */
iluminacao_w_m2: number, 
/**
 * De onde vêm os números (norma, edição, tabela).
 */
fonte: string, 
/**
 * O valor foi conferido com o texto da norma pelo responsável técnico?
 */
conferido: boolean, 
/**
 * Observação.
 */
observacao: string, };

export type Classificacao = { 
/**
 * Precisa de climatização (carga térmica e equipamento).
 */
climatizacao: boolean, 
/**
 * Precisa de renovação de ar (ar externo).
 */
renovacao: boolean, 
/**
 * Precisa de exaustão.
 */
exaustao: boolean, 
/**
 * Observação livre ("considerar a exaustão da capela na renovação").
 */
observacao: string, };

export type Clima = { 
/**
 * Latitude das tabelas Carrier usadas (hoje só há "20S").
 */
latitude: string, 
/**
 * Temperatura de bulbo seco externa (°C).
 */
tbs_ext: number, 
/**
 * Umidade relativa externa (%).
 */
ur_ext: number, 
/**
 * Temperatura de bulbo seco interna (°C).
 */
tbs_int: number, 
/**
 * Umidade relativa interna (%).
 */
ur_int: number, 
/**
 * Temperatura do ar insuflado (°C).
 */
tbs_insuflamento: number, 
/**
 * Umidade relativa do ar insuflado (%).
 */
ur_insuflamento: number, 
/**
 * Pressão atmosférica do local (Pa). A planilha usa 103 300 Pa; com uma cidade da norma, a da
 * tabela A.2 (Brasília, 89,22 kPa).
 */
pressao_pa: number, 
/**
 * Cidade da NBR 16401-1 de onde vieram as condições externas ("" = digitadas).
 */
cidade: string, 
/**
 * Frequência anual de ocorrência adotada (0,4, 1 ou 2 %), quando veio de uma cidade.
 */
frequencia_pct: number, };

export type Cobertura = { 
/**
 * Tipo.
 */
tipo: TipoCobertura, 
/**
 * Fração da cobertura ao sol (0 a 1); o resto está na sombra.
 */
fracao_sol: number, };

export type Coifa = { 
/**
 * Id (0 = nova, o programa numera).
 */
id: number, 
/**
 * Nome ("Coifa do fogão").
 */
nome: string, 
/**
 * Ambiente onde fica (para o memorial e o balanço da cozinha).
 */
ambiente: number | null, 
/**
 * Tipo.
 */
tipo: TipoCoifa, 
/**
 * Regime dos equipamentos.
 */
servico: ServicoCoifa, 
/**
 * Comprimento da coifa (m).
 */
comprimento_m: number, 
/**
 * Profundidade da coifa (m).
 */
profundidade_m: number, 
/**
 * Vazão por metro digitada (m³/h·m); `None` = a da tabela pelo tipo e regime.
 */
vazao_m3h_por_m: number | null, 
/**
 * Ar de reposição (% da exaustão).
 */
reposicao_pct: number, 
/**
 * Velocidade no duto de gordura (m/s).
 */
velocidade_duto_ms: number, 
/**
 * O engenheiro conferiu os parâmetros com a NBR 14518?
 */
conferido: boolean, };

export type Comparacao = { 
/**
 * O que o EnergyPlus deu.
 */
zona: ZonaSimulada, 
/**
 * Pico do programa (kcal/h).
 */
programa_kcal_h: number, 
/**
 * Hora do pico do programa.
 */
programa_hora: number, 
/**
 * (EnergyPlus − programa) / programa, em %.
 */
diferenca_pct: number, 
/**
 * Carga do programa nas 24 horas (kcal/h), na ordem de `HORAS` (6 h a 5 h).
 */
programa_24h_kcal: Array<number>, 
/**
 * Carga do EnergyPlus nas mesmas horas (kcal/h), para o gráfico lado a lado.
 */
energyplus_24h_kcal: Array<number>, };

export type Componente = { 
/**
 * Nome ("NORTE (VIDROS)", "PESSOAS"…), o mesmo da planilha.
 */
nome: string, 
/**
 * Carga em cada hora (kcal/h), na ordem de [`HORAS`].
 */
kcal_h: Array<number>, };

export type ConfigFolhas = { 
/**
 * Formato.
 */
formato: FormatoFolha, 
/**
 * Escala da planta (1:N). Zero = a menor escala usual que cabe.
 */
escala: number, 
/**
 * Nome da empresa ou do escritório (cabeça do carimbo).
 */
empresa: string, 
/**
 * Campos do carimbo, de cima para baixo.
 */
carimbo: Array<CampoCarimbo>, 
/**
 * Camadas.
 */
camadas: Array<Camada>, 
/**
 * Notas gerais (uma por linha) na folha da planta.
 */
notas: Array<string>, 
/**
 * Mostrar o quadro de cargas na folha da planta.
 */
quadro_de_cargas: boolean, 
/**
 * Os detalhes típicos das folhas de detalhes, na ordem (seis por folha).
 */
detalhes: Array<DetalheEscolhido>, };

export type ConfigMemorial = { 
/**
 * Tema.
 */
tema: TemaMemorial, 
/**
 * Cor de destaque, em hexadecimal (#0f6e6e).
 */
cor: string, };

export type ConfigSimulacao = { 
/**
 * Arquivo climático (.epw) para a simulação anual. Vazio = só o dia de projeto.
 */
epw: string, 
/**
 * A última simulação feita (vai para o memorial); vazia = nunca simulado.
 */
ultima: Array<PicoSimulado>, 
/**
 * Quando foi a última simulação (dd/mm/aaaa hh:mm).
 */
data_ultima: string, };

export type ConstrucaoRts = { 
/**
 * Número na tabela.
 */
numero: number, 
/**
 * Descrição (de fora para dentro).
 */
descricao: string, 
/**
 * U (W/m²·K).
 */
u_w_m2k: number, 
/**
 * Massa (kg/m²).
 */
massa_kg_m2: number, };

export type DadosObra = { 
/**
 * Nome da obra.
 */
obra: string, 
/**
 * Cliente.
 */
cliente: string, 
/**
 * Endereço.
 */
endereco: string, 
/**
 * Cidade.
 */
cidade: string, 
/**
 * UF.
 */
uf: string, 
/**
 * Responsável técnico.
 */
responsavel: string, 
/**
 * Registro no CREA.
 */
crea: string, 
/**
 * Número da ART.
 */
art: string, 
/**
 * Revisão atual ("R00", "R01"…).
 */
revisao: string, };

export type DadosVrf = { 
/**
 * Taxa de combinação mínima (% da capacidade da condensadora).
 */
taxa_min_pct: number, 
/**
 * Taxa de combinação máxima (%).
 */
taxa_max_pct: number, 
/**
 * Comprimento total de tubulação máximo (m, soma de todos os trechos). Zero = não informado.
 */
total_max_m: number, 
/**
 * Maior comprimento real, da condensadora à evaporadora mais distante (m).
 */
maior_max_m: number, 
/**
 * Da primeira derivação à evaporadora mais distante (m).
 */
apos_primeira_max_m: number, 
/**
 * Desnível máximo entre condensadora e evaporadoras (m).
 */
desnivel_max_m: number, 
/**
 * Desnível máximo entre evaporadoras (m).
 */
desnivel_internas_max_m: number, 
/**
 * Tabela de diâmetros por capacidade, em ordem crescente de `ate_kcal_h`.
 */
faixas: Array<FaixaVrf>, };

export type DerivacaoVrf = { 
/**
 * Depois de qual trecho (0 = na saída da condensadora).
 */
apos_trecho: number, 
/**
 * Quantas saídas o nó tem.
 */
saidas: number, 
/**
 * Quantas juntas Y (saídas − 1).
 */
juntas: number, 
/**
 * Modelo da junta, da tabela do fabricante.
 */
modelo: string, 
/**
 * Capacidade a jusante do nó (kcal/h).
 */
capacidade_kcal_h: number, };

export type DetalheEscolhido = { "tipo": "padrao", "detalhe": string } | { "tipo": "proprio", "detalhe": DetalheTipico };

export type DetalheTipico = { 
/**
 * Identificador no cadastro.
 */
id: number, 
/**
 * Título ("SUPORTE DE DUTO").
 */
titulo: string, 
/**
 * Nota embaixo do título.
 */
nota: string, 
/**
 * Escala escrita ("SEM ESCALA", "1:10").
 */
escala: string, 
/**
 * Segmentos `[x1, y1, x2, y2]` (mm, com a origem no canto de baixo à esquerda).
 */
linhas: Array<[number, number, number, number]>, 
/**
 * Textos.
 */
textos: Array<TextoDetalhe>, };

export type DistribuicaoAr = "frio_pelo_forro" | "quente_forro_retorno_piso" | "quente_forro_retorno_forro" | "quente_forro_jato_ate_piso" | "frio_piso_retorno_forro" | "frio_piso_deslocamento" | "quente_piso_retorno_piso" | "quente_piso_retorno_forro" | "reposicao_oposta" | "reposicao_perto_do_retorno";

export type EquipamentoInterno = { 
/**
 * Nome ("Computador", "Centrífuga").
 */
nome: string, 
/**
 * Potência dissipada por unidade (W).
 */
potencia_w: number, 
/**
 * Quantidade.
 */
quantidade: number, };

export type Escada = { 
/**
 * Id (0 = nova, o programa numera).
 */
id: number, 
/**
 * Nome ("Escada 1").
 */
nome: string, 
/**
 * Pavimentos atendidos (uma porta de acesso por pavimento, contando a descarga).
 */
pavimentos: number, 
/**
 * Portas de acesso à escada por pavimento.
 */
portas_por_pavimento: number, 
/**
 * Largura da folha da porta (m).
 */
porta_largura_m: number, 
/**
 * Altura da porta (m).
 */
porta_altura_m: number, 
/**
 * Área de vazamento de uma porta fechada (m²): frestas em volta da folha.
 */
fresta_porta_m2: number, 
/**
 * Outras frestas da caixa da escada (paredes, janelas fixas, shafts), em m².
 */
outras_frestas_m2: number, 
/**
 * Diferença de pressão com todas as portas fechadas (Pa).
 */
dp_fechadas_pa: number, 
/**
 * Diferença de pressão que fica nas portas fechadas quando há porta aberta (Pa).
 */
dp_com_aberta_pa: number, 
/**
 * Portas abertas ao mesmo tempo (a da descarga e a do pavimento do incêndio, em geral).
 */
portas_abertas: number, 
/**
 * Velocidade mínima do ar pela porta aberta (m/s).
 */
velocidade_porta_ms: number, 
/**
 * Fator de segurança sobre a vazão (vazamentos não previstos).
 */
fator_seguranca: number, 
/**
 * Força da mola do fecha-porta (N).
 */
forca_mola_n: number, 
/**
 * Força máxima para abrir a porta (N).
 */
forca_max_n: number, 
/**
 * Perda de pressão da tomada, dutos e grelhas até a escada (Pa), para o ventilador.
 */
perdas_pa: number, 
/**
 * O engenheiro conferiu os parâmetros com a NBR 14880 e a IT do estado?
 */
conferido: boolean, };

export type Escolha = { 
/**
 * Id do item no cadastro.
 */
item: number, 
/**
 * Quantidade de unidades.
 */
quantidade: number, };

export type Fachada = { 
/**
 * Rumo.
 */
rumo: Rumo, 
/**
 * Alvenaria (m²).
 */
alvenaria_m2: number, 
/**
 * U médio da alvenaria, ponderado pela área.
 */
u_alvenaria: number, 
/**
 * Vidro (m²).
 */
vidro_m2: number, };

export type FachadaManual = { 
/**
 * Para onde a fachada olha.
 */
rumo: Rumo, 
/**
 * Alvenaria (m², já sem o vidro).
 */
alvenaria_m2: number, 
/**
 * Vidro (m²).
 */
vidro_m2: number, };

export type FaixaVrf = { 
/**
 * Capacidade a jusante máxima desta faixa (kcal/h).
 */
ate_kcal_h: number, 
/**
 * Diâmetro do tubo de líquido ("3/8\"").
 */
liquido: string, 
/**
 * Diâmetro do tubo de gás ("5/8\"").
 */
gas: string, 
/**
 * Modelo da derivação (refnet/junta Y) para esta capacidade.
 */
derivacao: string, 
/**
 * Carga adicional de fluido por metro do tubo de líquido desta faixa (g/m).
 */
carga_g_m: number, };

export type FatoresVidro = { 
/**
 * Proteção (persiana, película…).
 */
persiana: number, 
/**
 * Marco (caixilho metálico).
 */
marco: number, 
/**
 * Altitude.
 */
altitude: number, };

export type FiltroCatalogo = { 
/**
 * Texto livre: procura no fabricante, na linha e no modelo (sem diferenciar maiúsculas).
 */
texto: string, 
/**
 * Só deste fabricante (vazio = todos).
 */
fabricante: string, 
/**
 * Só desta categoria (vazio = todas).
 */
categoria: string, 
/**
 * Capacidade mínima (kcal/h); zero = sem mínimo.
 */
capacidade_min: number, 
/**
 * Capacidade máxima (kcal/h); zero = sem máximo.
 */
capacidade_max: number, 
/**
 * Quantos itens devolver no máximo (zero = 200).
 */
limite: number, };

export type FolhaDesenhada = { 
/**
 * O SVG da folha (tamanho do papel em mm).
 */
svg: string, 
/**
 * Avisos do desenho.
 */
alertas: Array<string>, 
/**
 * Largura do papel (mm).
 */
largura_mm: number, 
/**
 * Altura do papel (mm).
 */
altura_mm: number, };

export type FonteCatalogo = { 
/**
 * Identificador (o nome do arquivo sem `.json`).
 */
id: string, 
/**
 * Fabricante ("Vários" na tabela do Inmetro).
 */
fabricante: string, 
/**
 * Nome do documento.
 */
documento: string, 
/**
 * Endereço público do documento.
 */
url: string, 
/**
 * Data em que o documento foi lido (AAAA-MM-DD).
 */
consultado_em: string, };

export type FormaDuto = "retangular" | "circular";

export type FormatoFolha = "a0" | "a1" | "a2" | "a3";

export type Gravidade = "erro" | "aviso";

export type HvacAbrir = { 
/**
 * Caminho do arquivo.
 */
caminho: string, };

export type HvacAbrirRelatorio = Record<symbol, never>;

export type HvacAdicionarAbertura = { 
/**
 * Id do ambiente.
 */
id: number, 
/**
 * A abertura (o id mandado é ignorado).
 */
abertura: Abertura, };

export type HvacAdicionarTerminal = { 
/**
 * Rede.
 */
rede: number, 
/**
 * Trecho.
 */
trecho: number, 
/**
 * O terminal (o id mandado é ignorado).
 */
terminal: Terminal, };

export type HvacAlterarAmbiente = { 
/**
 * O ambiente, com o id de um que já existe.
 */
ambiente: Ambiente, };

export type HvacAlterarRede = { 
/**
 * A rede.
 */
rede: Rede, };

export type HvacAlterarTrecho = { 
/**
 * Rede.
 */
rede: number, 
/**
 * O trecho.
 */
trecho: Trecho, };

export type HvacAplicarCidade = { 
/**
 * Nome da cidade da norma.
 */
cidade: string, 
/**
 * Frequência anual (%).
 */
frequencia_pct: number, };

export type HvacCadastro = Record<symbol, never>;

export type HvacCamadasOcultas = { 
/**
 * Camadas escondidas.
 */
camadas: Array<string>, };

export type HvacCarta = Record<symbol, never>;

export type HvacCatalogo = { 
/**
 * O filtro da tela.
 */
filtro: FiltroCatalogo, };

export type HvacCidadesClima = Record<symbol, never>;

export type HvacCriarAmbiente = { 
/**
 * Nome.
 */
nome: string, 
/**
 * Contorno em metros (vazio = áreas manuais).
 */
contorno?: Array<Ponto> | null, 
/**
 * Tipo de uso (id da regra); vazio = o primeiro da lista.
 */
tipo_uso?: string | null, };

export type HvacCriarRede = { 
/**
 * Nome.
 */
nome: string, 
/**
 * Tipo (insuflamento, retorno, ar externo, exaustão).
 */
tipo: TipoRede, };

export type HvacCriarTrecho = { 
/**
 * Rede.
 */
rede: number, 
/**
 * Trecho de onde vem.
 */
pai?: number | null, 
/**
 * Percurso desenhado (m).
 */
percurso?: Array<Ponto> | null, };

export type HvacDefinirClima = { 
/**
 * As condições.
 */
clima: Clima, };

export type HvacDefinirContorno = { 
/**
 * Id do ambiente.
 */
id: number, 
/**
 * Cantos em metros.
 */
contorno: Array<Ponto>, };

export type HvacDefinirDetalhes = { 
/**
 * A lista.
 */
detalhes: Array<DetalheEscolhido>, };

export type HvacDefinirEnergyplus = { 
/**
 * Caminho do executável.
 */
caminho: string, };

export type HvacDefinirFolhas = { 
/**
 * A configuração.
 */
config: ConfigFolhas, };

export type HvacDefinirFrigorigena = { 
/**
 * Ambiente.
 */
id: number, 
/**
 * Os dados.
 */
linha: LinhaFrigorigena, };

export type HvacDefinirLocal = { 
/**
 * Município.
 */
municipio: string, 
/**
 * Estado.
 */
uf: string, 
/**
 * Altitude digitada (m), para corrigir a da base.
 */
altitude_m: number | null, };

export type HvacDefinirMateriais = { 
/**
 * Transmitâncias padrão.
 */
materiais: Materiais, 
/**
 * Fatores do vidro.
 */
vidro: FatoresVidro, };

export type HvacDefinirMemorial = { 
/**
 * A configuração.
 */
config: ConfigMemorial, };

export type HvacDefinirMetodo = { 
/**
 * Método.
 */
metodo: MetodoCarga, 
/**
 * Parâmetros do RTS (guardados mesmo com o Carrier escolhido).
 */
rts: ParametrosRts, };

export type HvacDefinirObra = { 
/**
 * Os dados.
 */
obra: DadosObra, };

export type HvacDefinirOpcoes = { 
/**
 * Ângulo do norte (graus a partir do +Y da planta, sentido horário).
 */
norte_graus: number, 
/**
 * Nível de ar externo da NBR 16401-3 (1 a 3).
 */
nivel_ar_externo: number, 
/**
 * Perfil normativo.
 */
perfil_normativo: string, };

export type HvacDefinirParede = { 
/**
 * Id do ambiente.
 */
id: number, 
/**
 * Índice da parede.
 */
indice: number, 
/**
 * A parede.
 */
parede: Parede, };

export type HvacDefinirSimulacao = { 
/**
 * A configuração.
 */
config: ConfigSimulacao, };

export type HvacDesfazer = Record<symbol, never>;

export type HvacDistribuicoesAr = Record<symbol, never>;

export type HvacDuplicarAmbiente = { 
/**
 * Id do original.
 */
id: number, };

export type HvacEnergyplus = Record<symbol, never>;

export type HvacEscalarPlanta = { 
/**
 * Fator (maior que zero).
 */
fator: number, 
/**
 * Escalar também ambientes, aberturas, dutos e linhas frigorígenas.
 */
desenho: boolean, };

export type HvacEscolherEquipamento = { 
/**
 * Ambiente.
 */
id: number, 
/**
 * Modelo e quantidade.
 */
escolha?: Escolha | null, };

export type HvacExcluirAbertura = { 
/**
 * Id do ambiente.
 */
id: number, 
/**
 * Id da abertura.
 */
abertura: number, };

export type HvacExcluirAguaGelada = { 
/**
 * Id.
 */
id: number, };

export type HvacExcluirAmbiente = { 
/**
 * Id.
 */
id: number, };

export type HvacExcluirCategoria = { 
/**
 * Id da regra.
 */
id: string, };

export type HvacExcluirCoifa = { 
/**
 * Id.
 */
id: number, };

export type HvacExcluirDetalhe = { 
/**
 * Id.
 */
id: number, };

export type HvacExcluirEscada = { 
/**
 * Id.
 */
id: number, };

export type HvacExcluirItem = { 
/**
 * Id.
 */
id: number, };

export type HvacExcluirRede = { 
/**
 * Id.
 */
id: number, };

export type HvacExcluirTerminal = { 
/**
 * Rede.
 */
rede: number, 
/**
 * Trecho.
 */
trecho: number, 
/**
 * Terminal.
 */
id: number, };

export type HvacExcluirTrecho = { 
/**
 * Rede.
 */
rede: number, 
/**
 * Trecho.
 */
id: number, };

export type HvacExcluirVrf = { 
/**
 * Id.
 */
id: number, };

export type HvacExportarCsv = { 
/**
 * Caminho do arquivo.
 */
caminho: string, };

export type HvacExportarFolha = { 
/**
 * Número da folha.
 */
numero: number, 
/**
 * Caminho (.dxf ou .svg).
 */
caminho: string, };

export type HvacExportarMemorial = { 
/**
 * Caminho do arquivo.
 */
caminho: string, };

export type HvacFolha = { 
/**
 * Número da folha.
 */
numero: number, };

export type HvacGerarIdf = { 
/**
 * Caminho do .idf.
 */
caminho: string, };

export type HvacImportarCatalogo = { 
/**
 * Chaves dos itens do catálogo (`ItemCatalogo::chave`).
 */
chaves: Array<string>, };

export type HvacImportarDetalhe = { 
/**
 * Caminho do .dxf.
 */
caminho: string, 
/**
 * Título do detalhe.
 */
titulo: string, };

export type HvacImportarDxf = { 
/**
 * Caminho do DXF.
 */
caminho: string, };

export type HvacImportarIfc = { 
/**
 * Caminho do IFC.
 */
caminho: string, 
/**
 * Pavimento ("" = os espaços sem pavimento).
 */
pavimento: string, };

export type HvacImportarPlanilha = { 
/**
 * Caminho da planilha.
 */
caminho: string, };

export type HvacLerIfc = { 
/**
 * Caminho do IFC.
 */
caminho: string, };

export type HvacMemorial = Record<symbol, never>;

export type HvacMunicipios = Record<symbol, never>;

export type HvacNormas = Record<symbol, never>;

export type HvacNovo = Record<symbol, never>;

export type HvacPainel = Record<symbol, never>;

export type HvacPlanta = Record<symbol, never>;

export type HvacRefazer = Record<symbol, never>;

export type HvacRemoverPlanta = Record<symbol, never>;

export type HvacRestaurarCategorias = Record<symbol, never>;

export type HvacSalvar = { 
/**
 * Caminho do arquivo ("Salvar como").
 */
caminho?: string | null, };

export type HvacSalvarAguaGelada = { 
/**
 * O sistema.
 */
sistema: SistemaAguaGelada, };

export type HvacSalvarCategoria = { 
/**
 * A regra.
 */
categoria: CategoriaUso, };

export type HvacSalvarCoifa = { 
/**
 * A coifa.
 */
coifa: Coifa, };

export type HvacSalvarEscada = { 
/**
 * A escada.
 */
escada: Escada, };

export type HvacSalvarItem = { 
/**
 * O item.
 */
item: ItemCadastro, };

export type HvacSalvarVrf = { 
/**
 * O sistema.
 */
sistema: SistemaVrf, };

export type HvacSeriesRts = Record<symbol, never>;

export type HvacSimular = Record<symbol, never>;

export type HvacVersao = Record<symbol, never>;

export type Iluminacao = { 
/**
 * Densidade (W/m²).
 */
w_m2: number, 
/**
 * Fator do reator (1,25 para fluorescente; 1,0 para LED com driver incluso).
 */
fator_reator: number, 
/**
 * Perfil de uso.
 */
perfil: Array<number>, };

export type ItemCadastro = { 
/**
 * Identificador (dado pelo programa).
 */
id: number, 
/**
 * Tipo.
 */
tipo: TipoItem, 
/**
 * Fabricante (digitado pelo usuário).
 */
fabricante: string, 
/**
 * Modelo ou código de catálogo.
 */
modelo: string, 
/**
 * Capacidade de refrigeração (kcal/h). Zero quando não se aplica.
 */
capacidade_kcal_h: number, 
/**
 * Vazão nominal (m³/h). Zero quando não se aplica.
 */
vazao_m3_h: number, 
/**
 * Potência elétrica (W). Zero quando não se aplica.
 */
potencia_w: number, 
/**
 * Pressão estática disponível ou perda (Pa). Zero quando não se aplica.
 */
pressao_pa: number, 
/**
 * Observações livres (tensão, gás, classe de filtro…).
 */
observacao: string, 
/**
 * Tubo de líquido (diâmetro, texto do catálogo: "1/4\"").
 */
tubo_liquido: string, 
/**
 * Tubo de sucção ("1/2\"").
 */
tubo_succao: string, 
/**
 * Comprimento máximo da linha (m). Zero = não informado.
 */
comprimento_max_m: number, 
/**
 * Desnível máximo entre unidades (m). Zero = não informado.
 */
desnivel_max_m: number, 
/**
 * Comprimento já carregado de fábrica (m).
 */
comprimento_com_carga_m: number, 
/**
 * Carga adicional de fluido por metro além do de fábrica (g/m).
 */
carga_adicional_g_m: number, 
/**
 * Diâmetro da conexão do dreno ("3/4\""), do manual do fabricante. Vazio = não informado.
 */
dreno: string, 
/**
 * Inclinação mínima do dreno (%), do manual do fabricante.
 */
inclinacao_dreno_pct: number, 
/**
 * Vazão de água nominal (m³/h) de fancoil, chiller ou bomba. Zero = não informado.
 */
vazao_agua_m3h: number, 
/**
 * Perda de carga do lado da água (kPa) de fancoil ou chiller.
 */
perda_agua_kpa: number, 
/**
 * Altura manométrica da bomba na vazão nominal (mca).
 */
altura_mca: number, 
/**
 * Limites e tabela de tubulação da condensadora VRF.
 */
vrf: DadosVrf, 
/**
 * De onde veio o item: vazio quando o usuário digitou; o documento quando foi copiado do
 * catálogo de fabricantes (para conferir no manual antes de usar no projeto).
 */
origem: string, };

export type ItemCatalogo = { 
/**
 * Chave estável: `fonte/linha/modelo` (é o que a tela manda para importar).
 */
chave: string, 
/**
 * Id da fonte (ver [`FonteCatalogo`]).
 */
fonte: string, 
/**
 * Categoria ("Split hi-wall", "VRF", "Chiller a ar"…).
 */
categoria: string, 
/**
 * Linha de produto ("VRF V8 380 V").
 */
linha: string, 
/**
 * O item no formato do cadastro (id 0: ganha id ao entrar no cadastro).
 */
item: ItemCadastro, };

export type Levantamento = { 
/**
 * Área de piso (m²).
 */
area_piso_m2: number, 
/**
 * Perímetro (m).
 */
perimetro_m: number, 
/**
 * Volume (m³).
 */
volume_m3: number, 
/**
 * As paredes, uma a uma (vazio quando o ambiente usa áreas manuais).
 */
paredes: Array<ParedeLevantada>, 
/**
 * As oito fachadas, na ordem das tabelas (as sem área também aparecem, com zero).
 */
fachadas: Array<Fachada>, 
/**
 * Alvenaria das paredes internas com troca de calor (m²).
 */
interna_alvenaria_m2: number, 
/**
 * U médio dessas paredes.
 */
u_interna: number, 
/**
 * Vidro em paredes internas (m²).
 */
interna_vidro_m2: number, 
/**
 * Portas (m²), externas e internas.
 */
portas_m2: number, 
/**
 * Avisos do levantamento (o cálculo continua).
 */
alertas: Array<string>, };

export type LinhaFrigorigena = { 
/**
 * Comprimento equivalente da linha (m), da evaporadora à condensadora.
 */
comprimento_m: number, 
/**
 * Desnível entre as unidades (m), positivo com a condensadora acima.
 */
desnivel_m: number, 
/**
 * Comprimento do dreno até o ponto de descarga (m).
 */
comprimento_dreno_m: number, 
/**
 * Percurso da linha desenhado na planta (m). Com ele, o comprimento sai do desenho.
 */
percurso: Array<Ponto>, };

export type LinhaMemoria = { 
/**
 * Componente ("NORTE (VIDROS)", "PESSOAS"…), o mesmo nome da tabela de componentes.
 */
componente: string, 
/**
 * Fórmula ("Q = A × U × ΔTe").
 */
formula: string, 
/**
 * A fórmula com os valores ("12,40 m² × 2,00 × 8,2 °C").
 */
valores: string, 
/**
 * Resultado (kcal/h), sem o fator de segurança.
 */
kcal_h: number, };

export type LocalObra = { 
/**
 * Município ("" = não escolhido).
 */
municipio: string, 
/**
 * Estado.
 */
uf: string, 
/**
 * Latitude (graus; sul negativo).
 */
latitude: number, 
/**
 * Longitude (graus; oeste negativo).
 */
longitude: number, 
/**
 * Altitude da sede (m).
 */
altitude_m: number, 
/**
 * Fuso horário (h).
 */
fuso_h: number, };

export type Materiais = { 
/**
 * Parede externa (concreto, na planilha).
 */
u_parede_externa: number, 
/**
 * Parede interna (tijolo, na planilha).
 */
u_parede_interna: number, 
/**
 * Vidro.
 */
u_vidro: number, 
/**
 * Piso (tijolo, na planilha).
 */
u_piso: number, 
/**
 * Teto (laje).
 */
u_teto: number, 
/**
 * Telhado.
 */
u_telhado: number, 
/**
 * Porta.
 */
u_porta: number, };

export type Material = { 
/**
 * O que é ("Chapa galvanizada #24").
 */
nome: string, 
/**
 * Quantidade.
 */
quantidade: number, 
/**
 * Unidade ("kg", "m²").
 */
unidade: string, };

export type MaterialTubo = "aco_sch40" | "pvc_soldavel";

export type MetodoCarga = "carrier" | "rts";

export type Norma = { 
/**
 * Identificador ("nbr16401-3").
 */
id: string, 
/**
 * Código ("ABNT NBR 16401-3").
 */
codigo: string, 
/**
 * Título.
 */
titulo: string, 
/**
 * O que o programa usa dela.
 */
uso: string, };

export type NormaChapa = "abnt" | "smacna";

export type OpcaoCidade = { 
/**
 * Nome (chave para [`HvacAplicarCidade`]).
 */
nome: string, 
/**
 * Estado.
 */
uf: string, 
/**
 * Distância até a obra (km).
 */
distancia_km: number, 
/**
 * Altitude da cidade menos a da obra (m).
 */
diferenca_altitude_m: number, 
/**
 * A sugerida pelo programa.
 */
sugerida: boolean, 
/**
 * Bulbo seco máximo e úmido coincidente nas frequências 0,4, 1 e 2 % (°C).
 */
tbs_tbuc: [[number, number], [number, number], [number, number]], 
/**
 * Pressão atmosférica (kPa).
 */
pressao_kpa: number, 
/**
 * Observação sobre o dado.
 */
nota: string, };

export type OpcaoDistribuicao = { 
/**
 * Valor gravado no ambiente.
 */
valor: DistribuicaoAr, 
/**
 * Texto da opção.
 */
descricao: string, 
/**
 * Eficiência `Ez`.
 */
ez: number, };

export type Painel = { 
/**
 * O projeto (a planta vai sem as linhas; elas vêm de `hvac_planta`).
 */
projeto: Projeto, 
/**
 * O cálculo do projeto.
 */
resultado: ResultadoProjeto, 
/**
 * Onde o projeto está gravado (`None` = ainda sem nome).
 */
caminho: string | null, 
/**
 * Alterado desde o último "Salvar".
 */
alterado: boolean, 
/**
 * O que o "Desfazer" vai desfazer.
 */
desfazer: string | null, 
/**
 * O que o "Refazer" vai refazer.
 */
refazer: string | null, 
/**
 * Quantos segmentos a planta de fundo tem.
 */
linhas_planta: number, };

export type ParametrosRts = { 
/**
 * Latitude (graus; negativa ao sul do equador).
 */
latitude_graus: number, 
/**
 * Mês do dia de projeto (1 a 12).
 */
mes: number, 
/**
 * Amplitude diária da temperatura externa (°C): a máxima é a TBS externa do projeto.
 */
amplitude_c: number, 
/**
 * Número de claridade do céu (1 = céu limpo padrão).
 */
claridade: number, 
/**
 * Refletância do solo.
 */
refletancia_solo: number, 
/**
 * Absortância solar das paredes externas.
 */
absortancia_parede: number, 
/**
 * Absortância solar das coberturas.
 */
absortancia_cobertura: number, 
/**
 * Fator solar (SHGC) do vidro com a proteção. `None` = 0,87 × fator de proteção do Carrier.
 */
shgc: number | null, 
/**
 * Peso da construção (escolhe a coluna da RTS e, sem escolha, a parede e a cobertura).
 */
peso: PesoConstrucao, 
/**
 * Piso com carpete (coluna da RTS).
 */
carpete: boolean, 
/**
 * Porcentagem de vidro das fachadas (10, 50 ou 90 %: a coluna mais próxima da RTS).
 */
vidro_pct: number, 
/**
 * Parede da Tabela 20 (1 a 35); 0 = a do peso.
 */
parede_ashrae: number, 
/**
 * Cobertura da Tabela 21 (1 a 19); 0 = a do peso.
 */
cobertura_ashrae: number, 
/**
 * Série RTS não solar (24 valores somando 1). Vazia = a de fábrica do peso.
 */
rts_nao_solar: Array<number>, 
/**
 * Série RTS solar (24 valores somando 1). Vazia = a de fábrica do peso.
 */
rts_solar: Array<number>, 
/**
 * Série CTS das paredes (24 valores somando 1). Vazia = a de fábrica do peso.
 */
cts_parede: Array<number>, 
/**
 * Série CTS das coberturas (24 valores somando 1). Vazia = a de fábrica do peso.
 */
cts_cobertura: Array<number>, 
/**
 * Frações radiantes: pessoas (sensível), iluminação, equipamentos, condução de paredes,
 * de coberturas e de vidros.
 */
radiante_pessoas: number, 
/**
 * Iluminação.
 */
radiante_iluminacao: number, 
/**
 * Equipamentos.
 */
radiante_equipamentos: number, 
/**
 * Condução das paredes.
 */
radiante_parede: number, 
/**
 * Condução das coberturas.
 */
radiante_cobertura: number, 
/**
 * Condução dos vidros.
 */
radiante_vidro: number, 
/**
 * As séries foram conferidas pelo responsável técnico?
 */
conferido: boolean, };

export type ParcelaAr = { 
/**
 * O que é ("NBR 16401-3, nível 1: 6 × 2,5 + 20 × 0,3 L/s").
 */
descricao: string, 
/**
 * Vazão (m³/h).
 */
m3h: number, };

export type Parede = { 
/**
 * Externa, interna ou sem troca de calor.
 */
tipo: TipoParede, 
/**
 * U próprio desta parede (kcal/h·m²·°C). `None` = o padrão do projeto.
 */
u: number | null, };

export type ParedeLevantada = { 
/**
 * Índice da parede no ambiente.
 */
indice: number, 
/**
 * Externa, interna ou sem troca de calor.
 */
tipo: TipoParede, 
/**
 * Comprimento (m).
 */
comprimento_m: number, 
/**
 * Rumo da fachada (só para externas).
 */
rumo: Rumo | null, 
/**
 * Azimute da normal externa (graus a partir do norte).
 */
azimute: number, 
/**
 * Área bruta: comprimento × pé-direito (m²).
 */
area_bruta_m2: number, 
/**
 * Janelas (m²).
 */
area_vidro_m2: number, 
/**
 * Portas (m²).
 */
area_porta_m2: number, 
/**
 * Alvenaria que sobra (m²).
 */
area_alvenaria_m2: number, 
/**
 * U usado na alvenaria.
 */
u: number, };

export type PesoConstrucao = "leve" | "media" | "pesada";

export type Pessoas = { 
/**
 * Número de pessoas no pico.
 */
quantidade: number, 
/**
 * Calor total por pessoa (kcal/h): 120 na planilha (atividade leve sentada).
 */
calor_total_kcal_h: number, 
/**
 * Perfil de ocupação.
 */
perfil: Array<number>, };

export type Pico = { 
/**
 * Índice da hora do pico (0 = 6 h).
 */
indice: number, 
/**
 * Hora do pico (6 a 24, 1 a 5).
 */
hora: number, 
/**
 * Carga total no pico (kcal/h).
 */
total_kcal_h: number, 
/**
 * Em TR.
 */
tr: number, 
/**
 * Maior sensível do dia (kcal/h).
 */
sensivel_max_kcal_h: number, 
/**
 * Maior latente do dia (kcal/h).
 */
latente_max_kcal_h: number, 
/**
 * Fator de calor sensível: sensível máximo / (sensível máximo + latente máximo).
 */
fcs: number, 
/**
 * Maior vazão de insuflamento do dia (m³/h).
 */
insuflamento_max_m3h: number, 
/**
 * Maior vazão de ar externo do dia (m³/h).
 */
ar_externo_max_m3h: number, };

export type PicoSimulado = { 
/**
 * Id do ambiente.
 */
ambiente: number, 
/**
 * Pico de resfriamento no dia de projeto (kcal/h).
 */
pico_kcal_h: number, 
/**
 * Hora do pico.
 */
hora: number, 
/**
 * Pico do programa na mesma ocasião (kcal/h), para a comparação.
 */
programa_kcal_h: number, 
/**
 * Energia de resfriamento no ano (kWh), quando houve arquivo climático.
 */
anual_kwh: number | null, };

export type Planta = { 
/**
 * Nome do arquivo de origem (só para mostrar).
 */
arquivo: string, 
/**
 * Segmentos `[x1, y1, x2, y2]` em metros.
 */
linhas: Array<[number, number, number, number]>, 
/**
 * Nome da camada (layer) de cada segmento, na mesma ordem de `linhas`.
 */
camadas: Array<string>, 
/**
 * Camadas escondidas pelo usuário.
 */
camadas_ocultas: Array<string>, 
/**
 * Metros por unidade do desenho original (0,001 = desenhado em milímetros). Mostra ao usuário
 * em que unidade o DXF foi lido; muda quando ele corrige a escala.
 */
fator_para_metro: number, };

export type Ponto = { 
/**
 * Coordenada horizontal (m).
 */
x: number, 
/**
 * Coordenada vertical (m).
 */
y: number, };

export type Pressao = "indiferente" | "positiva" | "negativa";

export type Projeto = { 
/**
 * Versão do formato em que foi gravado ([`VERSAO_FORMATO`]).
 */
versao_formato: number, 
/**
 * Dados da obra e do responsável técnico.
 */
obra: DadosObra, 
/**
 * Condições de projeto (externas, internas e de insuflamento).
 */
clima: Clima, 
/**
 * Método de cálculo da carga térmica.
 */
metodo: MetodoCarga, 
/**
 * Parâmetros do método RTS.
 */
rts: ParametrosRts, 
/**
 * Transmitâncias (U) padrão das construções.
 */
materiais: Materiais, 
/**
 * Fatores de correção da insolação nos vidros.
 */
vidro: FatoresVidro, 
/**
 * Ângulo do norte na planta, em graus, medido a partir do eixo +Y da planta no sentido
 * horário (0 = norte para cima da folha).
 */
norte_graus: number, 
/**
 * Perfil normativo do projeto (id de `hvac-norms`, ex.: `comercial`, `saude`).
 */
perfil_normativo: string, 
/**
 * Nível de qualidade do ar externo da NBR 16401-3 (1, 2 ou 3).
 */
nivel_ar_externo: number, 
/**
 * Regras por tipo de uso, copiadas da biblioteca ao criar o projeto (editáveis).
 */
categorias: Array<CategoriaUso>, 
/**
 * Planta de fundo (DXF importado), se houver.
 */
planta: Planta | null, 
/**
 * Ambientes, na ordem em que o usuário criou.
 */
ambientes: Array<Ambiente>, 
/**
 * Redes de dutos.
 */
redes: Array<Rede>, 
/**
 * Escadas de segurança pressurizadas.
 */
escadas: Array<Escada>, 
/**
 * Coifas de cozinha profissional.
 */
coifas: Array<Coifa>, 
/**
 * Sistemas VRF (cálculo em `hvac-central`).
 */
vrf: Array<SistemaVrf>, 
/**
 * Sistemas de água gelada (cálculo em `hvac-central`).
 */
agua_gelada: Array<SistemaAguaGelada>, 
/**
 * Folhas de desenho: formato, escala, carimbo e camadas.
 */
folhas: ConfigFolhas, 
/**
 * Simulação no EnergyPlus.
 */
simulacao: ConfigSimulacao, 
/**
 * Onde fica a obra (município, coordenadas, altitude, fuso).
 */
local: LocalObra, 
/**
 * Tema e cor do memorial.
 */
memorial: ConfigMemorial, 
/**
 * Próximo id livre (ambientes, aberturas, redes, trechos, terminais). Nunca volta para trás.
 */
proximo_id: number, };

export type RamoVrf = { 
/**
 * Número do trecho no sistema (1, 2, 3…).
 */
id: number, 
/**
 * Trecho de onde este sai (0 = sai da condensadora).
 */
pai: number, 
/**
 * Comprimento real (m).
 */
comprimento_m: number, 
/**
 * Ambiente atendido na ponta (só nos trechos que terminam numa evaporadora).
 */
ambiente: number | null, 
/**
 * Evaporadora do cadastro na ponta.
 */
evaporadora: number | null, 
/**
 * Quantas evaporadoras iguais na ponta.
 */
quantidade: number, };

export type Rede = { 
/**
 * Identificador (único no projeto).
 */
id: number, 
/**
 * Nome ("Renovação 1", "VT-001/002").
 */
nome: string, 
/**
 * O que a rede leva.
 */
tipo: TipoRede, 
/**
 * Perda de carga unitária do método de igual perda (mmca/m): 0,09 na planilha.
 */
perda_mmca_m: number, 
/**
 * Velocidade máxima admitida (m/s): acima dela o trecho vira alerta.
 */
velocidade_max_m_s: number, 
/**
 * Tabela de bitolas.
 */
norma_chapa: NormaChapa, 
/**
 * Margem sobre a perda total (%): a planilha divide por 0,9 (≈ 11 %).
 */
margem_pct: number, 
/**
 * Trechos (a ordem é a da tabela; a ligação é pelo `pai`).
 */
trechos: Array<Trecho>, };

export type ResultadoAgua = { 
/**
 * Nome do sistema.
 */
nome: string, 
/**
 * Chiller ("Marca Modelo").
 */
chiller: string, 
/**
 * Capacidade do chiller (kcal/h).
 */
capacidade_kcal_h: number, 
/**
 * Pico simultâneo dos ambientes (kcal/h).
 */
simultanea_kcal_h: number, 
/**
 * Hora do pico simultâneo (índice 0 a 23).
 */
hora_indice: number, 
/**
 * Vazão total de água (m³/h).
 */
vazao_m3h: number, 
/**
 * Os trechos.
 */
trechos: Array<TrechoAguaCalc>, 
/**
 * Perda do caminho mais desfavorável, sem margem (kPa).
 */
perda_caminho_kpa: number, 
/**
 * Trecho da ponta do caminho mais desfavorável.
 */
ponta_critica: number, 
/**
 * Altura manométrica exigida da bomba, com margem (mca).
 */
altura_mca: number, 
/**
 * Bomba ("Marca Modelo").
 */
bomba: string, 
/**
 * Calor a rejeitar na torre (kcal/h); zero sem condensação a água.
 */
rejeicao_kcal_h: number, 
/**
 * Torre ("Marca Modelo").
 */
torre: string, 
/**
 * Avisos.
 */
alertas: Array<string>, };

export type ResultadoAmbiente = { 
/**
 * Id do ambiente.
 */
id: number, 
/**
 * Nome.
 */
nome: string, 
/**
 * Geometria.
 */
levantamento: Levantamento, 
/**
 * Vazões normativas.
 */
ar: ResultadoAr, 
/**
 * Carga térmica (só nos climatizados).
 */
carga: ResultadoCarga | null, 
/**
 * Área por TR (m²/TR), quando há carga.
 */
m2_por_tr: number | null, 
/**
 * Equipamento escolhido ou sugerido no cadastro (só nos climatizados).
 */
equipamento: Selecao | null, 
/**
 * Linha frigorígena e dreno (quando há equipamento).
 */
instalacao: ResultadoInstalacao | null, };

export type ResultadoAr = { 
/**
 * Cada regra que tinha valor.
 */
parcelas: Array<ParcelaAr>, 
/**
 * Maior exigência normativa de ar externo (m³/h).
 */
exigido_m3h: number, 
/**
 * Ar externo adotado no cálculo (m³/h): o exigido, ou o digitado pelo usuário.
 */
adotado_m3h: number, 
/**
 * Exaustão mínima (m³/h); zero = sem exigência com valor.
 */
exaustao_m3h: number, 
/**
 * Vazão de ar total mínima (m³/h); zero = sem exigência.
 */
ar_total_min_m3h: number, 
/**
 * Avisos.
 */
alertas: Array<string>, };

export type ResultadoCarga = { 
/**
 * Componentes (já com o fator de segurança).
 */
componentes: Array<Componente>, 
/**
 * Total por hora (kcal/h).
 */
total: Array<number>, 
/**
 * Sensível por hora (kcal/h).
 */
sensivel: Array<number>, 
/**
 * Latente por hora (kcal/h).
 */
latente: Array<number>, 
/**
 * Insuflamento por hora (m³/h).
 */
insuflamento: Array<number>, 
/**
 * Ar externo por hora (m³/h).
 */
ar_externo: Array<number>, 
/**
 * O pico.
 */
pico: Pico, 
/**
 * Memória de cálculo de cada componente na hora do pico (sem o fator de segurança).
 */
memoria: Array<LinhaMemoria>, 
/**
 * Fechamento no pico: soma, fator de segurança, latente, sensível, insuflamento e TR.
 */
fechamento: Array<LinhaMemoria>, };

export type ResultadoCatalogo = { 
/**
 * Quantos itens passam no filtro (pode ser mais que os devolvidos).
 */
total: number, 
/**
 * Os primeiros itens que passam no filtro.
 */
itens: Array<ItemCatalogo>, 
/**
 * Fabricantes do catálogo inteiro (para a lista da tela), em ordem alfabética.
 */
fabricantes: Array<string>, 
/**
 * Categorias do catálogo inteiro, em ordem alfabética.
 */
categorias: Array<string>, 
/**
 * Os documentos de origem.
 */
fontes: Array<FonteCatalogo>, };

export type ResultadoCoifa = { 
/**
 * Id da coifa.
 */
id: number, 
/**
 * Vazão por metro usada (m³/h·m).
 */
vazao_m3h_por_m: number, 
/**
 * Exaustão (m³/h).
 */
exaustao_m3h: number, 
/**
 * Ar de reposição (m³/h).
 */
reposicao_m3h: number, 
/**
 * Área do duto de gordura (m²).
 */
duto_area_m2: number, 
/**
 * Diâmetro equivalente do duto (mm).
 */
duto_diametro_mm: number, 
/**
 * Contas para o memorial.
 */
contas: Array<string>, 
/**
 * Avisos.
 */
alertas: Array<string>, };

export type ResultadoEscada = { 
/**
 * Id da escada.
 */
id: number, 
/**
 * Portas no total.
 */
portas: number, 
/**
 * Vazão com todas as portas fechadas (m³/h).
 */
fechadas_m3h: number, 
/**
 * Vazão com as portas abertas (m³/h).
 */
abertas_m3h: number, 
/**
 * Vazão de projeto do ventilador (m³/h), com o fator de segurança.
 */
projeto_m3h: number, 
/**
 * Pressão estática do ventilador (Pa): a da escada mais as perdas.
 */
pressao_ventilador_pa: number, 
/**
 * Vazão a aliviar com as portas fechadas (m³/h).
 */
alivio_m3h: number, 
/**
 * Área livre do alívio (m²).
 */
alivio_area_m2: number, 
/**
 * Força para abrir uma porta com as portas fechadas (N).
 */
forca_porta_n: number, 
/**
 * Contas, uma por linha, para o memorial.
 */
contas: Array<string>, 
/**
 * Avisos.
 */
alertas: Array<string>, };

export type ResultadoInstalacao = { 
/**
 * Tubo de líquido.
 */
tubo_liquido: string, 
/**
 * Tubo de sucção.
 */
tubo_succao: string, 
/**
 * Comprimento da linha (m).
 */
comprimento_m: number, 
/**
 * Desnível (m).
 */
desnivel_m: number, 
/**
 * Carga adicional de fluido (g), todas as unidades.
 */
carga_adicional_g: number, 
/**
 * Diâmetro do dreno.
 */
dreno: string, 
/**
 * Inclinação mínima do dreno (%).
 */
inclinacao_dreno_pct: number, 
/**
 * Queda mínima do dreno (m).
 */
queda_dreno_m: number, 
/**
 * Avisos.
 */
alertas: Array<string>, };

export type ResultadoProjeto = { 
/**
 * Um por ambiente, na ordem do projeto.
 */
ambientes: Array<ResultadoAmbiente>, 
/**
 * Soma dos picos de cada ambiente (TR).
 */
soma_picos_tr: number, 
/**
 * Pico simultâneo.
 */
simultaneo: Simultaneo, 
/**
 * Soma hora a hora dos ambientes (kcal/h).
 */
total_horario: Array<number>, 
/**
 * Área climatizada (m²).
 */
area_climatizada_m2: number, 
/**
 * Ar externo total (m³/h).
 */
ar_externo_m3h: number, 
/**
 * Exaustão total (m³/h).
 */
exaustao_m3h: number, 
/**
 * Redes de dutos calculadas.
 */
redes: Array<ResultadoRede>, 
/**
 * Difusores, grelhas e venezianas selecionados.
 */
terminais: Array<TerminalSelecionado>, 
/**
 * Ventiladores, exaustores e venezianas de tomada das redes.
 */
ventiladores: Array<VentiladorSelecionado>, 
/**
 * Escadas pressurizadas (NBR 14880).
 */
escadas: Array<ResultadoEscada>, 
/**
 * Coifas de cozinha (NBR 14518).
 */
coifas: Array<ResultadoCoifa>, 
/**
 * Sistemas VRF.
 */
vrf: Array<ResultadoVrf>, 
/**
 * Sistemas de água gelada.
 */
agua_gelada: Array<ResultadoAgua>, 
/**
 * Alertas.
 */
alertas: Array<Alerta>, };

export type ResultadoRede = { 
/**
 * Id da rede.
 */
id: number, 
/**
 * Nome.
 */
nome: string, 
/**
 * Trechos, na ordem da rede.
 */
trechos: Array<ResultadoTrecho>, 
/**
 * Vazão total na saída do equipamento (m³/h).
 */
vazao_total_m3h: number, 
/**
 * Perda do caminho crítico (mmca).
 */
perda_critica_mmca: number, 
/**
 * Pressão do ventilador com a margem (mmca).
 */
pressao_mmca: number, 
/**
 * A mesma em Pa.
 */
pressao_pa: number, 
/**
 * Ids do caminho crítico, do equipamento à ponta.
 */
caminho_critico: Array<number>, 
/**
 * Lista de material.
 */
materiais: Array<Material>, 
/**
 * Avisos.
 */
alertas: Array<string>, };

export type ResultadoSimulacao = { 
/**
 * Uma por zona.
 */
zonas: Array<ZonaSimulada>, 
/**
 * Pasta com os arquivos do EnergyPlus (relatório HTML incluso).
 */
pasta: string, 
/**
 * Avisos graves (Severe) do EnergyPlus.
 */
severos: Array<string>, 
/**
 * Quantidade de avisos (Warning) do EnergyPlus.
 */
avisos: number, 
/**
 * Simplificações do modelo gerado.
 */
simplificacoes: Array<string>, };

export type ResultadoTrecho = { 
/**
 * Id do trecho.
 */
id: number, 
/**
 * Nome.
 */
nome: string, 
/**
 * Vazão (m³/h).
 */
vazao_m3h: number, 
/**
 * Largura adotada (cm); no circular, o diâmetro.
 */
largura_cm: number, 
/**
 * Altura adotada (cm); no circular, o diâmetro.
 */
altura_cm: number, 
/**
 * Largura que o cálculo pediu antes de arredondar (cm).
 */
largura_calculada_cm: number, 
/**
 * Diâmetro equivalente (cm).
 */
diametro_eq_cm: number, 
/**
 * Velocidade real na seção (m/s).
 */
velocidade_m_s: number, 
/**
 * Comprimento (m).
 */
comprimento_m: number, 
/**
 * Perda unitária (mmca/m).
 */
perda_unitaria_mmca_m: number, 
/**
 * Perda distribuída (mmca).
 */
perda_distribuida_mmca: number, 
/**
 * Perdas localizadas (mmca).
 */
perda_localizada_mmca: number, 
/**
 * Perda do trecho (mmca).
 */
perda_mmca: number, 
/**
 * Perda acumulada do equipamento até o fim do trecho (mmca).
 */
acumulada_mmca: number, 
/**
 * Bitola da chapa (`None` = fora da tabela).
 */
bitola: number | null, 
/**
 * Área de chapa (m²).
 */
area_chapa_m2: number, 
/**
 * Vazão de cada terminal (m³/h), na ordem dos terminais.
 */
vazao_terminais_m3h: Array<number>, 
/**
 * Está no caminho crítico?
 */
critico: boolean, };

export type ResultadoVrf = { 
/**
 * Nome do sistema.
 */
nome: string, 
/**
 * Condensadora ("Marca Modelo"); vazio sem condensadora.
 */
condensadora: string, 
/**
 * Capacidade nominal da condensadora (kcal/h).
 */
capacidade_kcal_h: number, 
/**
 * Soma das evaporadoras (kcal/h).
 */
soma_evaporadoras_kcal_h: number, 
/**
 * Taxa de combinação (%).
 */
taxa_pct: number, 
/**
 * Pico simultâneo dos ambientes atendidos (kcal/h).
 */
simultanea_kcal_h: number, 
/**
 * Hora do pico simultâneo (índice 0 a 23).
 */
hora_indice: number, 
/**
 * Os trechos.
 */
trechos: Array<TrechoVrf>, 
/**
 * As derivações.
 */
derivacoes: Array<DerivacaoVrf>, 
/**
 * Comprimento total (m).
 */
total_m: number, 
/**
 * Maior comprimento real (m).
 */
maior_m: number, 
/**
 * Da primeira derivação à evaporadora mais distante (m).
 */
apos_primeira_m: number, 
/**
 * Carga adicional de fluido (kg).
 */
carga_adicional_kg: number, 
/**
 * Avisos.
 */
alertas: Array<string>, };

export type ResumoIfc = { 
/**
 * Pavimentos.
 */
pavimentos: Array<string>, 
/**
 * Espaços por pavimento (mesma ordem).
 */
espacos: Array<number>, 
/**
 * Avisos da leitura.
 */
alertas: Array<string>, };

export type Rumo = "SUL" | "SUDESTE" | "LESTE" | "NORDESTE" | "NORTE" | "NOROESTE" | "OESTE" | "SUDOESTE";

export type Selecao = { 
/**
 * O modelo (`None` = nada no cadastro serve).
 */
item: ItemCadastro | null, 
/**
 * Quantidade de unidades.
 */
quantidade: number, 
/**
 * Necessário (kcal/h ou m³/h, conforme o caso).
 */
necessario: number, 
/**
 * Oferecido pelas unidades (mesma unidade).
 */
oferecido: number, 
/**
 * Folga (%).
 */
folga_pct: number, 
/**
 * Veio da sugestão automática (`false` = escolha do usuário).
 */
automatica: boolean, 
/**
 * Avisos e erros (o texto diz qual).
 */
alertas: Array<string>, };

export type SeriesRts = { 
/**
 * RTS não solar em uso.
 */
rts_nao_solar: Array<number>, 
/**
 * RTS solar em uso.
 */
rts_solar: Array<number>, 
/**
 * CTS da parede em uso.
 */
cts_parede: Array<number>, 
/**
 * CTS da cobertura em uso.
 */
cts_cobertura: Array<number>, 
/**
 * Parede e cobertura em uso (números das tabelas).
 */
parede: number, 
/**
 * Cobertura em uso.
 */
cobertura: number, 
/**
 * Paredes da Tabela 20.
 */
paredes: Array<ConstrucaoRts>, 
/**
 * Coberturas da Tabela 21.
 */
coberturas: Array<ConstrucaoRts>, };

export type ServicoCoifa = "leve" | "medio" | "pesado" | "extra_pesado";

export type SimulacaoComparada = { 
/**
 * O que veio do EnergyPlus.
 */
resultado: ResultadoSimulacao, 
/**
 * Zona a zona.
 */
comparacao: Array<Comparacao>, 
/**
 * Vista 3D (SVG) do modelo mandado ao EnergyPlus.
 */
vista_svg: string, };

export type Simultaneo = { 
/**
 * Hora do pico.
 */
hora: number, 
/**
 * Carga (kcal/h).
 */
kcal_h: number, 
/**
 * Em TR.
 */
tr: number, };

export type Singularidade = { 
/**
 * Nome ("Curva 90° raio longo").
 */
nome: string, 
/**
 * Coeficiente de perda (Co), multiplica a pressão dinâmica.
 */
coeficiente: number, 
/**
 * Quantidade.
 */
quantidade: number, };

export type SistemaAguaGelada = { 
/**
 * Identificador (dado pelo programa).
 */
id: number, 
/**
 * Nome ("AG-01").
 */
nome: string, 
/**
 * Chiller do cadastro.
 */
chiller: number | null, 
/**
 * Bomba de água gelada do cadastro.
 */
bomba: number | null, 
/**
 * Torre de resfriamento do cadastro (chiller com condensação a água).
 */
torre: number | null, 
/**
 * O chiller é de condensação a água (precisa de torre)?
 */
condensacao_agua: boolean, 
/**
 * Material dos tubos (tabela de diâmetros e rugosidade).
 */
material: MaterialTubo, 
/**
 * Diferença de temperatura da água entre ida e volta (°C).
 */
dt_agua_c: number, 
/**
 * Velocidade máxima da água nos tubos (m/s).
 */
velocidade_max_m_s: number, 
/**
 * Perda de carga máxima nos tubos (Pa/m).
 */
perda_max_pa_m: number, 
/**
 * Margem sobre a altura manométrica da bomba (%).
 */
margem_bomba_pct: number, 
/**
 * Os trechos da rede.
 */
trechos: Array<TrechoAgua>, };

export type SistemaVrf = { 
/**
 * Identificador (dado pelo programa).
 */
id: number, 
/**
 * Nome ("VRF-01 — 2º pavimento").
 */
nome: string, 
/**
 * Condensadora VRF do cadastro.
 */
condensadora: number | null, 
/**
 * Desnível entre a condensadora e a evaporadora mais distante na vertical (m).
 */
desnivel_m: number, 
/**
 * Maior desnível entre evaporadoras (m).
 */
desnivel_internas_m: number, 
/**
 * Os trechos da rede.
 */
ramos: Array<RamoVrf>, };

export type TemaMemorial = "moderno" | "classico" | "corporativo";

export type Terminal = { 
/**
 * Identificador (único no projeto).
 */
id: number, 
/**
 * Ambiente atendido (`None` = vazão digitada).
 */
ambiente: number | null, 
/**
 * Vazão digitada (m³/h). Zero com ambiente = a parte do ambiente.
 */
vazao_m3h: number, 
/**
 * Modelo escolhido do cadastro (`None` = o programa sugere).
 */
item: number | null, 
/**
 * Posição na planta (opcional).
 */
posicao: Ponto | null, };

export type TerminalSelecionado = { 
/**
 * Rede.
 */
rede: number, 
/**
 * Trecho.
 */
trecho: number, 
/**
 * Terminal.
 */
terminal: number, 
/**
 * Vazão do terminal (m³/h).
 */
vazao_m3h: number, 
/**
 * A seleção.
 */
selecao: Selecao, };

export type TextoDetalhe = { 
/**
 * Posição (mm).
 */
x: number, 
/**
 * Posição (mm).
 */
y: number, 
/**
 * Altura da letra (mm).
 */
altura: number, 
/**
 * Rotação (graus).
 */
rotacao: number, 
/**
 * Conteúdo.
 */
texto: string, };

export type TipoAbertura = "janela" | "porta";

export type TipoCobertura = "condicionado" | "laje_exposta" | "telhado" | "forro_nao_condicionado";

export type TipoCoifa = "parede" | "ilha_simples" | "ilha_dupla";

export type TipoItem = "evaporadora" | "condensadora" | "difusor" | "grelha" | "veneziana" | "filtro" | "ventilador" | "exaustor" | "condensadora_vrf" | "fancoil" | "chiller" | "bomba" | "torre";

export type TipoParede = "externa" | "interna" | "adiabatica";

export type TipoRede = "insuflamento" | "retorno" | "ar_externo" | "exaustao";

export type Trecho = { 
/**
 * Identificador (único no projeto).
 */
id: number, 
/**
 * Nome ou número na tabela.
 */
nome: string, 
/**
 * Trecho de onde este vem (`None` = sai do equipamento).
 */
pai: number | null, 
/**
 * Vazão digitada (m³/h). `None` = soma dos terminais e dos trechos filhos.
 */
vazao_m3h: number | null, 
/**
 * Terminais na ponta.
 */
terminais: Array<Terminal>, 
/**
 * Seção.
 */
forma: FormaDuto, 
/**
 * Altura fixada (cm). Zero = o programa escolhe (quadrado equivalente até a altura máxima).
 */
altura_cm: number, 
/**
 * Largura digitada (cm). `None` = a do cálculo arredondada para cima ao centímetro.
 */
largura_cm: number | null, 
/**
 * Comprimento digitado (m); vale quando não há percurso desenhado.
 */
comprimento_m: number, 
/**
 * Percurso desenhado na planta (m).
 */
percurso: Array<Ponto>, 
/**
 * Perdas localizadas.
 */
singularidades: Array<Singularidade>, 
/**
 * Isolamento térmico.
 */
isolamento_termico: boolean, 
/**
 * Isolamento acústico.
 */
isolamento_acustico: boolean, };

export type TrechoAgua = { 
/**
 * Número do trecho (1, 2, 3…).
 */
id: number, 
/**
 * Trecho de onde este sai (0 = sai do chiller).
 */
pai: number, 
/**
 * Comprimento real (m), só a ida.
 */
comprimento_m: number, 
/**
 * Perdas localizadas (curvas, registros, tês) como % do comprimento real.
 */
acessorios_pct: number, 
/**
 * Ambiente atendido na ponta (trecho que termina num fancoil).
 */
ambiente: number | null, 
/**
 * Fancoil do cadastro na ponta.
 */
fancoil: number | null, 
/**
 * Quantos fancoils iguais na ponta.
 */
quantidade: number, };

export type TrechoAguaCalc = { 
/**
 * Número do trecho.
 */
id: number, 
/**
 * Trecho de onde sai (0 = chiller).
 */
pai: number, 
/**
 * Comprimento (m, só a ida).
 */
comprimento_m: number, 
/**
 * Vazão (m³/h).
 */
vazao_m3h: number, 
/**
 * Diâmetro nominal: DN no aço, diâmetro externo (mm) no PVC.
 */
dn: number, 
/**
 * O diâmetro escrito como se compra ("DN 50", "PVC DE 60").
 */
diametro: string, 
/**
 * Velocidade (m/s).
 */
velocidade_m_s: number, 
/**
 * Perda por metro (Pa/m).
 */
perda_pa_m: number, 
/**
 * Perda do trecho, ida e volta, com acessórios (kPa).
 */
perda_kpa: number, 
/**
 * Ambiente na ponta.
 */
ambiente: string | null, 
/**
 * Fancoils na ponta ("2 × Marca Modelo").
 */
fancoil: string | null, };

export type TrechoVrf = { 
/**
 * Número do trecho.
 */
id: number, 
/**
 * Trecho de onde sai (0 = condensadora).
 */
pai: number, 
/**
 * Comprimento (m).
 */
comprimento_m: number, 
/**
 * Capacidade a jusante (kcal/h).
 */
capacidade_kcal_h: number, 
/**
 * Tubo de líquido.
 */
liquido: string, 
/**
 * Tubo de gás.
 */
gas: string, 
/**
 * Carga adicional deste trecho (kg).
 */
carga_kg: number, 
/**
 * Ambiente na ponta.
 */
ambiente: string | null, 
/**
 * Evaporadoras na ponta ("2 × Marca Modelo").
 */
evaporadora: string | null, };

export type VentiladorSelecionado = { 
/**
 * Rede.
 */
rede: number, 
/**
 * Tipo procurado no cadastro.
 */
tipo: TipoItem, 
/**
 * A seleção.
 */
selecao: Selecao, };

export type Vizinhos = { 
/**
 * Paredes internas e vidros internos.
 */
dt_parede_interna: number, 
/**
 * Piso.
 */
dt_piso: number, 
/**
 * Portas.
 */
dt_porta: number, 
/**
 * Forro sob ambiente não condicionado.
 */
dt_forro: number, 
/**
 * O piso troca calor (está sobre ambiente não condicionado ou sobre o solo)?
 */
piso_troca_calor: boolean, };

export type ZonaSimulada = { 
/**
 * Id do ambiente.
 */
ambiente: number, 
/**
 * Nome da zona.
 */
zona: string, 
/**
 * Pico de resfriamento no dia de projeto (W).
 */
pico_w: number, 
/**
 * O mesmo em kcal/h.
 */
pico_kcal_h: number, 
/**
 * Hora do pico (1 a 24).
 */
hora: number, 
/**
 * Energia de resfriamento no ano (kWh), quando há arquivo climático.
 */
anual_kwh: number | null, 
/**
 * Carga de resfriamento de cada hora do dia de projeto (W), da hora 1 (0 h a 1 h) à 24.
 */
horas_w: Array<number>, };

/** Cada comando tipado: o que a tela manda e o que volta. */
export interface Comandos {
  hvac_abrir: { entrada: HvacAbrir; saida: Painel };
  hvac_abrir_relatorio: { entrada: HvacAbrirRelatorio; saida: string };
  hvac_adicionar_abertura: { entrada: HvacAdicionarAbertura; saida: Painel };
  hvac_adicionar_terminal: { entrada: HvacAdicionarTerminal; saida: Painel };
  hvac_alterar_ambiente: { entrada: HvacAlterarAmbiente; saida: Painel };
  hvac_alterar_rede: { entrada: HvacAlterarRede; saida: Painel };
  hvac_alterar_trecho: { entrada: HvacAlterarTrecho; saida: Painel };
  hvac_aplicar_cidade: { entrada: HvacAplicarCidade; saida: Painel };
  hvac_cadastro: { entrada: HvacCadastro; saida: Cadastro };
  hvac_camadas_ocultas: { entrada: HvacCamadasOcultas; saida: Painel };
  hvac_carta: { entrada: HvacCarta; saida: string };
  hvac_catalogo: { entrada: HvacCatalogo; saida: ResultadoCatalogo };
  hvac_cidades_clima: { entrada: HvacCidadesClima; saida: Array<OpcaoCidade> };
  hvac_criar_ambiente: { entrada: HvacCriarAmbiente; saida: Painel };
  hvac_criar_rede: { entrada: HvacCriarRede; saida: Painel };
  hvac_criar_trecho: { entrada: HvacCriarTrecho; saida: Painel };
  hvac_definir_clima: { entrada: HvacDefinirClima; saida: Painel };
  hvac_definir_contorno: { entrada: HvacDefinirContorno; saida: Painel };
  hvac_definir_detalhes: { entrada: HvacDefinirDetalhes; saida: Painel };
  hvac_definir_energyplus: { entrada: HvacDefinirEnergyplus; saida: string };
  hvac_definir_folhas: { entrada: HvacDefinirFolhas; saida: Painel };
  hvac_definir_frigorigena: { entrada: HvacDefinirFrigorigena; saida: Painel };
  hvac_definir_local: { entrada: HvacDefinirLocal; saida: Painel };
  hvac_definir_materiais: { entrada: HvacDefinirMateriais; saida: Painel };
  hvac_definir_memorial: { entrada: HvacDefinirMemorial; saida: Painel };
  hvac_definir_metodo: { entrada: HvacDefinirMetodo; saida: Painel };
  hvac_definir_obra: { entrada: HvacDefinirObra; saida: Painel };
  hvac_definir_opcoes: { entrada: HvacDefinirOpcoes; saida: Painel };
  hvac_definir_parede: { entrada: HvacDefinirParede; saida: Painel };
  hvac_definir_simulacao: { entrada: HvacDefinirSimulacao; saida: Painel };
  hvac_desfazer: { entrada: HvacDesfazer; saida: Painel };
  hvac_distribuicoes_ar: { entrada: HvacDistribuicoesAr; saida: Array<OpcaoDistribuicao> };
  hvac_duplicar_ambiente: { entrada: HvacDuplicarAmbiente; saida: Painel };
  hvac_energyplus: { entrada: HvacEnergyplus; saida: string | null };
  hvac_escalar_planta: { entrada: HvacEscalarPlanta; saida: Painel };
  hvac_escolher_equipamento: { entrada: HvacEscolherEquipamento; saida: Painel };
  hvac_excluir_abertura: { entrada: HvacExcluirAbertura; saida: Painel };
  hvac_excluir_agua_gelada: { entrada: HvacExcluirAguaGelada; saida: Painel };
  hvac_excluir_ambiente: { entrada: HvacExcluirAmbiente; saida: Painel };
  hvac_excluir_categoria: { entrada: HvacExcluirCategoria; saida: Painel };
  hvac_excluir_coifa: { entrada: HvacExcluirCoifa; saida: Painel };
  hvac_excluir_detalhe: { entrada: HvacExcluirDetalhe; saida: Cadastro };
  hvac_excluir_escada: { entrada: HvacExcluirEscada; saida: Painel };
  hvac_excluir_item: { entrada: HvacExcluirItem; saida: Cadastro };
  hvac_excluir_rede: { entrada: HvacExcluirRede; saida: Painel };
  hvac_excluir_terminal: { entrada: HvacExcluirTerminal; saida: Painel };
  hvac_excluir_trecho: { entrada: HvacExcluirTrecho; saida: Painel };
  hvac_excluir_vrf: { entrada: HvacExcluirVrf; saida: Painel };
  hvac_exportar_csv: { entrada: HvacExportarCsv; saida: string };
  hvac_exportar_folha: { entrada: HvacExportarFolha; saida: string };
  hvac_exportar_memorial: { entrada: HvacExportarMemorial; saida: string };
  hvac_folha: { entrada: HvacFolha; saida: FolhaDesenhada };
  hvac_gerar_idf: { entrada: HvacGerarIdf; saida: string };
  hvac_importar_catalogo: { entrada: HvacImportarCatalogo; saida: Cadastro };
  hvac_importar_detalhe: { entrada: HvacImportarDetalhe; saida: Cadastro };
  hvac_importar_dxf: { entrada: HvacImportarDxf; saida: Painel };
  hvac_importar_ifc: { entrada: HvacImportarIfc; saida: Painel };
  hvac_importar_planilha: { entrada: HvacImportarPlanilha; saida: Painel };
  hvac_ler_ifc: { entrada: HvacLerIfc; saida: ResumoIfc };
  hvac_memorial: { entrada: HvacMemorial; saida: string };
  hvac_municipios: { entrada: HvacMunicipios; saida: Array<string> };
  hvac_normas: { entrada: HvacNormas; saida: Biblioteca };
  hvac_novo: { entrada: HvacNovo; saida: Painel };
  hvac_painel: { entrada: HvacPainel; saida: Painel };
  hvac_planta: { entrada: HvacPlanta; saida: Planta | null };
  hvac_refazer: { entrada: HvacRefazer; saida: Painel };
  hvac_remover_planta: { entrada: HvacRemoverPlanta; saida: Painel };
  hvac_restaurar_categorias: { entrada: HvacRestaurarCategorias; saida: Painel };
  hvac_salvar: { entrada: HvacSalvar; saida: Painel };
  hvac_salvar_agua_gelada: { entrada: HvacSalvarAguaGelada; saida: Painel };
  hvac_salvar_categoria: { entrada: HvacSalvarCategoria; saida: Painel };
  hvac_salvar_coifa: { entrada: HvacSalvarCoifa; saida: Painel };
  hvac_salvar_escada: { entrada: HvacSalvarEscada; saida: Painel };
  hvac_salvar_item: { entrada: HvacSalvarItem; saida: Cadastro };
  hvac_salvar_vrf: { entrada: HvacSalvarVrf; saida: Painel };
  hvac_series_rts: { entrada: HvacSeriesRts; saida: SeriesRts };
  hvac_simular: { entrada: HvacSimular; saida: SimulacaoComparada };
  hvac_versao: { entrada: HvacVersao; saida: string };
}
