//! Redes de dutos: insuflamento, retorno, ar externo (renovação) e exaustão.
//!
//! Uma rede é uma árvore de **trechos**: cada trecho sabe o trecho de onde vem (`pai`); o trecho
//! sem pai sai do equipamento (ventilador, evaporadora, caixa de ar externo). A vazão de um trecho é
//! a digitada ou, sem valor digitado, a soma dos terminais dele e dos trechos que saem dele. Um
//! terminal ligado a um ambiente puxa a vazão do ambiente (insuflamento, ar externo ou exaustão,
//! pelo tipo da rede), dividida pelos terminais daquele ambiente na rede.
//!
//! O percurso desenhado na planta é opcional: com ele, o comprimento sai do desenho; sem ele, vale o
//! comprimento digitado. Tudo continua editável à mão.

use crate::Ponto;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// O que a rede leva.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum TipoRede {
    /// Ar tratado para os ambientes.
    #[default]
    Insuflamento,
    /// Ar que volta ao equipamento.
    Retorno,
    /// Ar externo (renovação).
    ArExterno,
    /// Exaustão.
    Exaustao,
}

/// Tabela de bitolas de chapa.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum NormaChapa {
    /// Tabela ABNT da planilha de dutos (até 30 cm #26; 75 #24; 140 #22; 210 #20; 300 #18).
    Abnt,
    /// Tabela SMACNA da planilha (até 30 cm #26; 45 #26; 120 #26; 150 #24; 180 #22; 210 #20).
    #[default]
    Smacna,
}

/// Uma rede de dutos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct Rede {
    /// Identificador (único no projeto).
    pub id: u64,
    /// Nome ("Renovação 1", "VT-001/002").
    pub nome: String,
    /// O que a rede leva.
    pub tipo: TipoRede,
    /// Perda de carga unitária do método de igual perda (mmca/m): 0,09 na planilha.
    pub perda_mmca_m: f64,
    /// Velocidade máxima admitida (m/s): acima dela o trecho vira alerta.
    pub velocidade_max_m_s: f64,
    /// Tabela de bitolas.
    pub norma_chapa: NormaChapa,
    /// Margem sobre a perda total (%): a planilha divide por 0,9 (≈ 11 %).
    pub margem_pct: f64,
    /// Trechos (a ordem é a da tabela; a ligação é pelo `pai`).
    pub trechos: Vec<Trecho>,
}

impl Default for Rede {
    fn default() -> Self {
        Rede {
            id: 0,
            nome: String::new(),
            tipo: TipoRede::Insuflamento,
            perda_mmca_m: 0.09,
            velocidade_max_m_s: 7.5,
            norma_chapa: NormaChapa::Smacna,
            margem_pct: 100.0 / 0.9 - 100.0,
            trechos: Vec::new(),
        }
    }
}

/// Seção do duto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum FormaDuto {
    /// Retangular: a altura é fixada e a largura sai do cálculo (ou é digitada).
    #[default]
    Retangular,
    /// Circular: o diâmetro sai do cálculo (ou é digitado em `altura_cm`).
    Circular,
}

/// Uma perda localizada (curva, derivação, registro…).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct Singularidade {
    /// Nome ("Curva 90° raio longo").
    pub nome: String,
    /// Coeficiente de perda (Co), multiplica a pressão dinâmica.
    pub coeficiente: f64,
    /// Quantidade.
    pub quantidade: f64,
}

impl Default for Singularidade {
    fn default() -> Self {
        Singularidade {
            nome: String::new(),
            coeficiente: 0.0,
            quantidade: 1.0,
        }
    }
}

/// Um difusor, grelha ou veneziana na ponta do trecho.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct Terminal {
    /// Identificador (único no projeto).
    pub id: u64,
    /// Ambiente atendido (`None` = vazão digitada).
    pub ambiente: Option<u64>,
    /// Vazão digitada (m³/h). Zero com ambiente = a parte do ambiente.
    pub vazao_m3h: f64,
    /// Modelo escolhido do cadastro (`None` = o programa sugere).
    pub item: Option<u64>,
    /// Posição na planta (opcional).
    pub posicao: Option<Ponto>,
}

/// Um trecho de duto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct Trecho {
    /// Identificador (único no projeto).
    pub id: u64,
    /// Nome ou número na tabela.
    pub nome: String,
    /// Trecho de onde este vem (`None` = sai do equipamento).
    pub pai: Option<u64>,
    /// Vazão digitada (m³/h). `None` = soma dos terminais e dos trechos filhos.
    pub vazao_m3h: Option<f64>,
    /// Terminais na ponta.
    pub terminais: Vec<Terminal>,
    /// Seção.
    pub forma: FormaDuto,
    /// Altura fixada (cm). Zero = o programa escolhe (quadrado equivalente até a altura máxima).
    pub altura_cm: f64,
    /// Largura digitada (cm). `None` = a do cálculo arredondada para cima ao centímetro.
    pub largura_cm: Option<f64>,
    /// Comprimento digitado (m); vale quando não há percurso desenhado.
    pub comprimento_m: f64,
    /// Percurso desenhado na planta (m).
    pub percurso: Vec<Ponto>,
    /// Perdas localizadas.
    pub singularidades: Vec<Singularidade>,
    /// Isolamento térmico.
    pub isolamento_termico: bool,
    /// Isolamento acústico.
    pub isolamento_acustico: bool,
}

impl Default for Trecho {
    fn default() -> Self {
        Trecho {
            id: 0,
            nome: String::new(),
            pai: None,
            vazao_m3h: None,
            terminais: Vec::new(),
            forma: FormaDuto::Retangular,
            altura_cm: 0.0,
            largura_cm: None,
            comprimento_m: 0.0,
            percurso: Vec::new(),
            singularidades: Vec::new(),
            isolamento_termico: false,
            isolamento_acustico: false,
        }
    }
}

impl Trecho {
    /// Comprimento: o do percurso desenhado, se houver; senão, o digitado.
    pub fn comprimento(&self) -> f64 {
        if self.percurso.len() >= 2 {
            self.percurso
                .windows(2)
                .map(|w| ((w[1].x - w[0].x).powi(2) + (w[1].y - w[0].y).powi(2)).sqrt())
                .sum()
        } else {
            self.comprimento_m.max(0.0)
        }
    }
}
