//! O projeto inteiro: dados da obra, clima, materiais, planta de fundo e ambientes.

use crate::{
    Ambiente, CategoriaUso, Coifa, ConfigFolhas, ConfigMemorial, Escada, ParametrosRts, Rede,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Versão do formato do projeto. Suba quando mudar um campo de um jeito que um arquivo antigo
/// não leia mais sozinho, e escreva a migração em `hvac-store`.
pub const VERSAO_FORMATO: u32 = 1;

/// Um projeto de climatização (um arquivo `.enghvac`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct Projeto {
    /// Versão do formato em que foi gravado ([`VERSAO_FORMATO`]).
    pub versao_formato: u32,
    /// Dados da obra e do responsável técnico.
    pub obra: DadosObra,
    /// Condições de projeto (externas, internas e de insuflamento).
    pub clima: Clima,
    /// Método de cálculo da carga térmica.
    pub metodo: MetodoCarga,
    /// Parâmetros do método RTS.
    pub rts: ParametrosRts,
    /// Transmitâncias (U) padrão das construções.
    pub materiais: Materiais,
    /// Fatores de correção da insolação nos vidros.
    pub vidro: FatoresVidro,
    /// Ângulo do norte na planta, em graus, medido a partir do eixo +Y da planta no sentido
    /// horário (0 = norte para cima da folha).
    pub norte_graus: f64,
    /// Perfil normativo do projeto (id de `hvac-norms`, ex.: `comercial`, `saude`).
    pub perfil_normativo: String,
    /// Nível de qualidade do ar externo da NBR 16401-3 (1, 2 ou 3).
    pub nivel_ar_externo: u8,
    /// Regras por tipo de uso, copiadas da biblioteca ao criar o projeto (editáveis).
    pub categorias: Vec<CategoriaUso>,
    /// Planta de fundo (DXF importado), se houver.
    pub planta: Option<Planta>,
    /// Ambientes, na ordem em que o usuário criou.
    pub ambientes: Vec<Ambiente>,
    /// Redes de dutos.
    pub redes: Vec<Rede>,
    /// Escadas de segurança pressurizadas.
    pub escadas: Vec<Escada>,
    /// Coifas de cozinha profissional.
    pub coifas: Vec<Coifa>,
    /// Sistemas VRF (cálculo em `hvac-central`).
    pub vrf: Vec<crate::SistemaVrf>,
    /// Sistemas de água gelada (cálculo em `hvac-central`).
    pub agua_gelada: Vec<crate::SistemaAguaGelada>,
    /// Folhas de desenho: formato, escala, carimbo e camadas.
    pub folhas: ConfigFolhas,
    /// Simulação no EnergyPlus.
    pub simulacao: ConfigSimulacao,
    /// Onde fica a obra (município, coordenadas, altitude, fuso).
    pub local: LocalObra,
    /// Tema e cor do memorial.
    pub memorial: ConfigMemorial,
    /// Próximo id livre (ambientes, aberturas, redes, trechos, terminais). Nunca volta para trás.
    pub proximo_id: u64,
}

impl Default for Projeto {
    fn default() -> Self {
        Projeto {
            versao_formato: VERSAO_FORMATO,
            obra: DadosObra::default(),
            clima: Clima::default(),
            metodo: MetodoCarga::Carrier,
            rts: ParametrosRts::default(),
            materiais: Materiais::default(),
            vidro: FatoresVidro::default(),
            norte_graus: 0.0,
            perfil_normativo: "comercial".into(),
            nivel_ar_externo: 1,
            categorias: Vec::new(),
            planta: None,
            ambientes: Vec::new(),
            redes: Vec::new(),
            escadas: Vec::new(),
            coifas: Vec::new(),
            vrf: Vec::new(),
            agua_gelada: Vec::new(),
            folhas: ConfigFolhas::default(),
            simulacao: ConfigSimulacao::default(),
            local: LocalObra::default(),
            memorial: ConfigMemorial::default(),
            proximo_id: 1,
        }
    }
}

impl Projeto {
    /// Reserva um id novo.
    pub fn novo_id(&mut self) -> u64 {
        let id = self.proximo_id.max(1);
        self.proximo_id = id + 1;
        id
    }

    /// O ambiente com este id.
    pub fn ambiente(&self, id: u64) -> Option<&Ambiente> {
        self.ambientes.iter().find(|a| a.id == id)
    }

    /// A categoria de uso com este id.
    pub fn categoria(&self, id: &str) -> Option<&CategoriaUso> {
        self.categorias.iter().find(|c| c.id == id)
    }

    /// A rede com este id, para alterar.
    pub fn rede_mut(&mut self, id: u64) -> Option<&mut Rede> {
        self.redes.iter_mut().find(|r| r.id == id)
    }

    /// O ambiente com este id, para alterar.
    pub fn ambiente_mut(&mut self, id: u64) -> Option<&mut Ambiente> {
        self.ambientes.iter_mut().find(|a| a.id == id)
    }
}

/// Dados da obra e do responsável técnico (vão para o carimbo e para o memorial).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct DadosObra {
    /// Nome da obra.
    pub obra: String,
    /// Cliente.
    pub cliente: String,
    /// Endereço.
    pub endereco: String,
    /// Cidade.
    pub cidade: String,
    /// UF.
    pub uf: String,
    /// Responsável técnico.
    pub responsavel: String,
    /// Registro no CREA.
    pub crea: String,
    /// Número da ART.
    pub art: String,
    /// Revisão atual ("R00", "R01"…).
    pub revisao: String,
}

/// Condições de projeto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct Clima {
    /// Latitude das tabelas Carrier usadas (hoje só há "20S").
    pub latitude: String,
    /// Temperatura de bulbo seco externa (°C).
    pub tbs_ext: f64,
    /// Umidade relativa externa (%).
    pub ur_ext: f64,
    /// Temperatura de bulbo seco interna (°C).
    pub tbs_int: f64,
    /// Umidade relativa interna (%).
    pub ur_int: f64,
    /// Temperatura do ar insuflado (°C).
    pub tbs_insuflamento: f64,
    /// Umidade relativa do ar insuflado (%).
    pub ur_insuflamento: f64,
    /// Pressão atmosférica do local (Pa). A planilha usa 103 300 Pa; com uma cidade da norma, a da
    /// tabela A.2 (Brasília, 89,22 kPa).
    pub pressao_pa: f64,
    /// Cidade da NBR 16401-1 de onde vieram as condições externas ("" = digitadas).
    pub cidade: String,
    /// Frequência anual de ocorrência adotada (0,4, 1 ou 2 %), quando veio de uma cidade.
    pub frequencia_pct: f64,
}

impl Default for Clima {
    /// Os valores da planilha de referência (Laboratório Veterinário).
    fn default() -> Self {
        Clima {
            latitude: "20S".into(),
            tbs_ext: 35.0,
            ur_ext: 35.0,
            // centro da zona de conforto de verão da NBR 16401-2:2008 (5.1)
            tbs_int: 24.0,
            ur_int: 50.0,
            tbs_insuflamento: 11.0,
            ur_insuflamento: 55.0,
            pressao_pa: 103_300.0,
            cidade: String::new(),
            frequencia_pct: 1.0,
        }
    }
}

/// Método de cálculo da carga térmica.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum MetodoCarga {
    /// Método Carrier (insolação e diferença de temperatura equivalente), como na planilha.
    Carrier,
    /// Radiant Time Series (ASHRAE): sol calculado, sol-ar, séries CTS e RTS.
    Rts,
}

/// Transmitâncias térmicas padrão, em kcal/h·m²·°C. Cada parede pode trocar a sua.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct Materiais {
    /// Parede externa (concreto, na planilha).
    pub u_parede_externa: f64,
    /// Parede interna (tijolo, na planilha).
    pub u_parede_interna: f64,
    /// Vidro.
    pub u_vidro: f64,
    /// Piso (tijolo, na planilha).
    pub u_piso: f64,
    /// Teto (laje).
    pub u_teto: f64,
    /// Telhado.
    pub u_telhado: f64,
    /// Porta.
    pub u_porta: f64,
}

impl Default for Materiais {
    fn default() -> Self {
        Materiais {
            u_parede_externa: 1.51,
            u_parede_interna: 1.81,
            u_vidro: 4.5,
            u_piso: 1.81,
            u_teto: 1.37,
            u_telhado: 2.5,
            u_porta: 2.9,
        }
    }
}

/// Fatores que multiplicam a insolação através do vidro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct FatoresVidro {
    /// Proteção (persiana, película…).
    pub persiana: f64,
    /// Marco (caixilho metálico).
    pub marco: f64,
    /// Altitude.
    pub altitude: f64,
}

impl Default for FatoresVidro {
    fn default() -> Self {
        FatoresVidro {
            persiana: 0.28,
            marco: 1.17,
            altitude: 1.021,
        }
    }
}

/// A planta de fundo: as linhas do DXF, já em metros, para desenhar e atrair o cursor.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct Planta {
    /// Nome do arquivo de origem (só para mostrar).
    pub arquivo: String,
    /// Segmentos `[x1, y1, x2, y2]` em metros.
    pub linhas: Vec<[f64; 4]>,
    /// Nome da camada (layer) de cada segmento, na mesma ordem de `linhas`.
    pub camadas: Vec<String>,
    /// Camadas escondidas pelo usuário.
    pub camadas_ocultas: Vec<String>,
    /// Metros por unidade do desenho original (0,001 = desenhado em milímetros). Mostra ao usuário
    /// em que unidade o DXF foi lido; muda quando ele corrige a escala.
    pub fator_para_metro: f64,
}

/// O que a simulação no EnergyPlus precisa além do resto do projeto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct ConfigSimulacao {
    /// Arquivo climático (.epw) para a simulação anual. Vazio = só o dia de projeto.
    pub epw: String,
    /// A última simulação feita (vai para o memorial); vazia = nunca simulado.
    pub ultima: Vec<PicoSimulado>,
    /// Quando foi a última simulação (dd/mm/aaaa hh:mm).
    pub data_ultima: String,
}

/// A localização da obra: escolhida pelo município (lista do IBGE), dá as coordenadas e a
/// altitude da sede, o fuso e a cidade da NBR 16401-1 mais parecida. Alimenta o clima de projeto,
/// o sol do RTS e o EnergyPlus.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct LocalObra {
    /// Município ("" = não escolhido).
    pub municipio: String,
    /// Estado.
    pub uf: String,
    /// Latitude (graus; sul negativo).
    pub latitude: f64,
    /// Longitude (graus; oeste negativo).
    pub longitude: f64,
    /// Altitude da sede (m).
    pub altitude_m: f64,
    /// Fuso horário (h).
    pub fuso_h: f64,
}

impl Default for LocalObra {
    /// Juiz de Fora (MG), até o usuário escolher o município.
    fn default() -> Self {
        LocalObra {
            municipio: String::new(),
            uf: String::new(),
            latitude: -21.7609,
            longitude: -43.3488,
            altitude_m: 695.0,
            fuso_h: -3.0,
        }
    }
}

/// O pico de uma zona na última simulação no EnergyPlus.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct PicoSimulado {
    /// Id do ambiente.
    pub ambiente: u64,
    /// Pico de resfriamento no dia de projeto (kcal/h).
    pub pico_kcal_h: f64,
    /// Hora do pico.
    pub hora: u32,
    /// Pico do programa na mesma ocasião (kcal/h), para a comparação.
    pub programa_kcal_h: f64,
    /// Energia de resfriamento no ano (kWh), quando houve arquivo climático.
    pub anual_kwh: Option<f64>,
}

impl Default for ConfigSimulacao {
    /// Juiz de Fora (MG): a base do escritório.
    fn default() -> Self {
        ConfigSimulacao {
            epw: String::new(),
            ultima: Vec::new(),
            data_ultima: String::new(),
        }
    }
}
