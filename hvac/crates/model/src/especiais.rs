//! Sistemas especiais: pressurização de escadas de segurança (NBR 14880, IT 10 do CBMMG) e
//! exaustão de cozinhas profissionais (NBR 14518).
//!
//! Os valores de fábrica são os usuais da literatura (EN 12101-6 para as frestas, ASHRAE 154 para
//! as vazões de coifa), **não** o texto das normas brasileiras: cada escada e cada coifa vem com
//! `conferido = false` e o programa avisa até o engenheiro conferir com a norma em vigor e a
//! instrução técnica do estado da obra.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Uma escada de segurança pressurizada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct Escada {
    /// Id (0 = nova, o programa numera).
    pub id: u64,
    /// Nome ("Escada 1").
    pub nome: String,
    /// Pavimentos atendidos (uma porta de acesso por pavimento, contando a descarga).
    pub pavimentos: u32,
    /// Portas de acesso à escada por pavimento.
    pub portas_por_pavimento: u32,
    /// Largura da folha da porta (m).
    pub porta_largura_m: f64,
    /// Altura da porta (m).
    pub porta_altura_m: f64,
    /// Área de vazamento de uma porta fechada (m²): frestas em volta da folha.
    pub fresta_porta_m2: f64,
    /// Outras frestas da caixa da escada (paredes, janelas fixas, shafts), em m².
    pub outras_frestas_m2: f64,
    /// Diferença de pressão com todas as portas fechadas (Pa).
    pub dp_fechadas_pa: f64,
    /// Diferença de pressão que fica nas portas fechadas quando há porta aberta (Pa).
    pub dp_com_aberta_pa: f64,
    /// Portas abertas ao mesmo tempo (a da descarga e a do pavimento do incêndio, em geral).
    pub portas_abertas: u32,
    /// Velocidade mínima do ar pela porta aberta (m/s).
    pub velocidade_porta_ms: f64,
    /// Fator de segurança sobre a vazão (vazamentos não previstos).
    pub fator_seguranca: f64,
    /// Força da mola do fecha-porta (N).
    pub forca_mola_n: f64,
    /// Força máxima para abrir a porta (N).
    pub forca_max_n: f64,
    /// Perda de pressão da tomada, dutos e grelhas até a escada (Pa), para o ventilador.
    pub perdas_pa: f64,
    /// O engenheiro conferiu os parâmetros com a NBR 14880 e a IT do estado?
    pub conferido: bool,
}

impl Default for Escada {
    fn default() -> Self {
        Escada {
            id: 0,
            nome: "Escada 1".into(),
            pavimentos: 5,
            portas_por_pavimento: 1,
            porta_largura_m: 0.9,
            porta_altura_m: 2.1,
            fresta_porta_m2: 0.01,
            outras_frestas_m2: 0.0,
            dp_fechadas_pa: 50.0,
            dp_com_aberta_pa: 10.0,
            portas_abertas: 2,
            velocidade_porta_ms: 1.0,
            fator_seguranca: 1.25,
            forca_mola_n: 40.0,
            forca_max_n: 133.0,
            perdas_pa: 150.0,
            conferido: false,
        }
    }
}

/// Como a coifa fica sobre os equipamentos (muda a vazão por metro).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum TipoCoifa {
    /// Encostada na parede (a mais comum).
    #[default]
    Parede,
    /// Ilha central simples (aberta nos quatro lados).
    IlhaSimples,
    /// Ilha dupla (duas fileiras de equipamentos, costas com costas): vazão por lado.
    IlhaDupla,
}

/// O regime dos equipamentos de cocção sob a coifa (ASHRAE 154).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ServicoCoifa {
    /// Fornos, banho-maria, vaporizadores.
    Leve,
    /// Fogões, fritadeiras, frigideiras basculantes.
    #[default]
    Medio,
    /// Chapas, grelhas a gás, char-broilers.
    Pesado,
    /// Fogo de lenha ou carvão.
    ExtraPesado,
}

/// Uma coifa de cozinha profissional.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct Coifa {
    /// Id (0 = nova, o programa numera).
    pub id: u64,
    /// Nome ("Coifa do fogão").
    pub nome: String,
    /// Ambiente onde fica (para o memorial e o balanço da cozinha).
    pub ambiente: Option<u64>,
    /// Tipo.
    pub tipo: TipoCoifa,
    /// Regime dos equipamentos.
    pub servico: ServicoCoifa,
    /// Comprimento da coifa (m).
    pub comprimento_m: f64,
    /// Profundidade da coifa (m).
    pub profundidade_m: f64,
    /// Vazão por metro digitada (m³/h·m); `None` = a da tabela pelo tipo e regime.
    pub vazao_m3h_por_m: Option<f64>,
    /// Ar de reposição (% da exaustão).
    pub reposicao_pct: f64,
    /// Velocidade no duto de gordura (m/s).
    pub velocidade_duto_ms: f64,
    /// O engenheiro conferiu os parâmetros com a NBR 14518?
    pub conferido: bool,
}

impl Default for Coifa {
    fn default() -> Self {
        Coifa {
            id: 0,
            nome: "Coifa 1".into(),
            ambiente: None,
            tipo: TipoCoifa::Parede,
            servico: ServicoCoifa::Medio,
            comprimento_m: 2.0,
            profundidade_m: 1.0,
            vazao_m3h_por_m: None,
            reposicao_pct: 85.0,
            velocidade_duto_ms: 7.6,
            conferido: false,
        }
    }
}
