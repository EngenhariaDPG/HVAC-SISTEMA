//! Regras normativas por tipo de uso do ambiente.
//!
//! A biblioteca inicial vem de `hvac/dados/normas.json` (crate `hvac-norms`). Ao criar um projeto,
//! as categorias são **copiadas** para dentro dele: uma regra editada depois na biblioteca não muda
//! sozinha um projeto já calculado. O usuário pode editar qualquer valor; quem muda um valor marca
//! se conferiu com o texto da norma (`conferido`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Pressão relativa exigida para o ambiente.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum Pressao {
    /// Sem exigência.
    #[default]
    Indiferente,
    /// Positiva em relação aos vizinhos (ar sai do ambiente).
    Positiva,
    /// Negativa (ar entra no ambiente).
    Negativa,
}

/// As exigências de um tipo de uso.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct CategoriaUso {
    /// Identificador ("escritorio").
    pub id: String,
    /// Nome para mostrar.
    pub nome: String,
    /// Grupo (Comercial, Saúde, Educação, Indústria, Apoio…).
    pub grupo: String,
    /// Vazão por pessoa da NBR 16401-3 (L/s·pessoa) nos níveis 1, 2 e 3. Vazio = sem valor.
    pub fp_l_s_pessoa: Vec<f64>,
    /// Vazão por área da NBR 16401-3 (L/s·m²) nos níveis 1, 2 e 3. Vazio = sem valor.
    pub fa_l_s_m2: Vec<f64>,
    /// Ar externo mínimo por pessoa (m³/h), quando outra regra pede (ANVISA RE 9: 27).
    pub ar_minimo_m3h_pessoa: Option<f64>,
    /// Ar externo mínimo por área (m³/h·m²), quando a norma dá por área (NBR 7256).
    pub ar_externo_m3h_m2: Option<f64>,
    /// Vazão de ar total mínima (m³/h·m²), quando a norma exige (NBR 7256).
    pub ar_total_m3h_m2: Option<f64>,
    /// Exaustão mínima por área (m³/h·m²).
    pub exaustao_m3h_m2: Option<f64>,
    /// Exaustão mínima em renovações por hora do volume.
    pub exaustao_renovacoes_h: Option<f64>,
    /// Pressão relativa exigida.
    pub pressao: Pressao,
    /// Filtragem mínima exigida (texto da norma: "G4", "G3 + F8 + A3"…).
    pub filtragem: String,
    /// Área por pessoa sugerida para estimar a ocupação (m²/pessoa). Zero = sem sugestão.
    pub m2_por_pessoa: f64,
    /// Iluminação sugerida (W/m²). Zero = sem sugestão.
    pub iluminacao_w_m2: f64,
    /// De onde vêm os números (norma, edição, tabela).
    pub fonte: String,
    /// O valor foi conferido com o texto da norma pelo responsável técnico?
    pub conferido: bool,
    /// Observação.
    pub observacao: String,
}

impl Default for CategoriaUso {
    fn default() -> Self {
        CategoriaUso {
            id: String::new(),
            nome: String::new(),
            grupo: String::new(),
            fp_l_s_pessoa: Vec::new(),
            fa_l_s_m2: Vec::new(),
            ar_minimo_m3h_pessoa: None,
            ar_externo_m3h_m2: None,
            ar_total_m3h_m2: None,
            exaustao_m3h_m2: None,
            exaustao_renovacoes_h: None,
            pressao: Pressao::Indiferente,
            filtragem: String::new(),
            m2_por_pessoa: 0.0,
            iluminacao_w_m2: 0.0,
            fonte: String::new(),
            conferido: false,
            observacao: String::new(),
        }
    }
}

impl CategoriaUso {
    /// O valor do nível pedido (1 a 3) numa lista de três níveis. Lista com um valor só vale para
    /// todos os níveis.
    pub fn do_nivel(lista: &[f64], nivel: u8) -> Option<f64> {
        let i = (nivel.clamp(1, 3) - 1) as usize;
        lista.get(i).or_else(|| lista.first()).copied()
    }
}
