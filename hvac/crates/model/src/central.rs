//! Sistemas centrais: **VRF** (uma condensadora para várias evaporadoras, ligadas por uma rede
//! de tubos de cobre com derivações) e **água gelada** (chiller, bomba, torre e fancoils ligados
//! por uma rede de tubos de aço).
//!
//! As duas redes são árvores: cada trecho tem um "pai" (0 = a condensadora ou o chiller) e o
//! trecho que tem ambiente na ponta é o que alimenta a unidade interna daquele ambiente. O
//! cálculo (diâmetros, comprimentos, carga de fluido, altura da bomba) fica em `hvac-central`;
//! aqui só o que o usuário digita.
//!
//! Os limites do VRF (taxa de combinação, comprimentos, desníveis, tabela de diâmetros e
//! derivações) **variam com o fabricante**, por isso ficam no cadastro da condensadora
//! ([`DadosVrf`]), e não fixos no programa.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Uma faixa da tabela de tubulação do fabricante do VRF: vale para os trechos cuja
/// capacidade a jusante fica até `ate_kcal_h`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct FaixaVrf {
    /// Capacidade a jusante máxima desta faixa (kcal/h).
    pub ate_kcal_h: f64,
    /// Diâmetro do tubo de líquido ("3/8\"").
    pub liquido: String,
    /// Diâmetro do tubo de gás ("5/8\"").
    pub gas: String,
    /// Modelo da derivação (refnet/junta Y) para esta capacidade.
    pub derivacao: String,
    /// Carga adicional de fluido por metro do tubo de líquido desta faixa (g/m).
    pub carga_g_m: f64,
}

/// Os limites e a tabela de tubulação de uma condensadora VRF (do manual do fabricante).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct DadosVrf {
    /// Taxa de combinação mínima (% da capacidade da condensadora).
    pub taxa_min_pct: f64,
    /// Taxa de combinação máxima (%).
    pub taxa_max_pct: f64,
    /// Comprimento total de tubulação máximo (m, soma de todos os trechos). Zero = não informado.
    pub total_max_m: f64,
    /// Maior comprimento real, da condensadora à evaporadora mais distante (m).
    pub maior_max_m: f64,
    /// Da primeira derivação à evaporadora mais distante (m).
    pub apos_primeira_max_m: f64,
    /// Desnível máximo entre condensadora e evaporadoras (m).
    pub desnivel_max_m: f64,
    /// Desnível máximo entre evaporadoras (m).
    pub desnivel_internas_max_m: f64,
    /// Tabela de diâmetros por capacidade, em ordem crescente de `ate_kcal_h`.
    pub faixas: Vec<FaixaVrf>,
}

impl Default for DadosVrf {
    fn default() -> Self {
        DadosVrf {
            // Faixa usual dos fabricantes; o usuário corrige pelo manual.
            taxa_min_pct: 50.0,
            taxa_max_pct: 130.0,
            total_max_m: 0.0,
            maior_max_m: 0.0,
            apos_primeira_max_m: 0.0,
            desnivel_max_m: 0.0,
            desnivel_internas_max_m: 0.0,
            faixas: Vec::new(),
        }
    }
}

/// Um trecho da rede de um sistema VRF.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct RamoVrf {
    /// Número do trecho no sistema (1, 2, 3…).
    pub id: u32,
    /// Trecho de onde este sai (0 = sai da condensadora).
    pub pai: u32,
    /// Comprimento real (m).
    pub comprimento_m: f64,
    /// Ambiente atendido na ponta (só nos trechos que terminam numa evaporadora).
    pub ambiente: Option<u64>,
    /// Evaporadora do cadastro na ponta.
    pub evaporadora: Option<u64>,
    /// Quantas evaporadoras iguais na ponta.
    pub quantidade: u32,
}

/// Um sistema VRF.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct SistemaVrf {
    /// Identificador (dado pelo programa).
    pub id: u64,
    /// Nome ("VRF-01 — 2º pavimento").
    pub nome: String,
    /// Condensadora VRF do cadastro.
    pub condensadora: Option<u64>,
    /// Desnível entre a condensadora e a evaporadora mais distante na vertical (m).
    pub desnivel_m: f64,
    /// Maior desnível entre evaporadoras (m).
    pub desnivel_internas_m: f64,
    /// Os trechos da rede.
    pub ramos: Vec<RamoVrf>,
}

/// Um trecho da rede de água gelada (ida; a volta tem o mesmo percurso).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct TrechoAgua {
    /// Número do trecho (1, 2, 3…).
    pub id: u32,
    /// Trecho de onde este sai (0 = sai do chiller).
    pub pai: u32,
    /// Comprimento real (m), só a ida.
    pub comprimento_m: f64,
    /// Perdas localizadas (curvas, registros, tês) como % do comprimento real.
    pub acessorios_pct: f64,
    /// Ambiente atendido na ponta (trecho que termina num fancoil).
    pub ambiente: Option<u64>,
    /// Fancoil do cadastro na ponta.
    pub fancoil: Option<u64>,
    /// Quantos fancoils iguais na ponta.
    pub quantidade: u32,
}

impl Default for TrechoAgua {
    fn default() -> Self {
        TrechoAgua {
            id: 0,
            pai: 0,
            comprimento_m: 0.0,
            // Estimativa usual de anteprojeto quando os acessórios ainda não foram contados.
            acessorios_pct: 50.0,
            ambiente: None,
            fancoil: None,
            quantidade: 1,
        }
    }
}

/// Material da tubulação de água gelada.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum MaterialTubo {
    /// Aço carbono Schedule 40 (rosca, solda ou ranhura), nomeado pelo DN.
    #[default]
    AcoSch40,
    /// PVC rígido soldável para água fria (NBR 5648, PN 750 kPa), nomeado pelo diâmetro externo.
    PvcSoldavel,
}

/// Um sistema de água gelada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct SistemaAguaGelada {
    /// Identificador (dado pelo programa).
    pub id: u64,
    /// Nome ("AG-01").
    pub nome: String,
    /// Chiller do cadastro.
    pub chiller: Option<u64>,
    /// Bomba de água gelada do cadastro.
    pub bomba: Option<u64>,
    /// Torre de resfriamento do cadastro (chiller com condensação a água).
    pub torre: Option<u64>,
    /// O chiller é de condensação a água (precisa de torre)?
    pub condensacao_agua: bool,
    /// Material dos tubos (tabela de diâmetros e rugosidade).
    pub material: MaterialTubo,
    /// Diferença de temperatura da água entre ida e volta (°C).
    pub dt_agua_c: f64,
    /// Velocidade máxima da água nos tubos (m/s).
    pub velocidade_max_m_s: f64,
    /// Perda de carga máxima nos tubos (Pa/m).
    pub perda_max_pa_m: f64,
    /// Margem sobre a altura manométrica da bomba (%).
    pub margem_bomba_pct: f64,
    /// Os trechos da rede.
    pub trechos: Vec<TrechoAgua>,
}

impl Default for SistemaAguaGelada {
    fn default() -> Self {
        SistemaAguaGelada {
            id: 0,
            nome: String::new(),
            chiller: None,
            bomba: None,
            torre: None,
            condensacao_agua: false,
            material: MaterialTubo::AcoSch40,
            // 7 °C → 12 °C, o par mais usado nos catálogos.
            dt_agua_c: 5.0,
            // Limites usuais de projeto (ruído e erosão; perda de 4 mca a cada 100 m).
            velocidade_max_m_s: 2.4,
            perda_max_pa_m: 400.0,
            margem_bomba_pct: 15.0,
            trechos: Vec::new(),
        }
    }
}
