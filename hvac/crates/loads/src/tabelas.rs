//! Tabelas do método Carrier (insolação e diferença de temperatura equivalente).
//!
//! Vêm de `hvac/dados/carrier_<latitude>.json`, extraídas da planilha de referência pelo
//! `hvac/ferramentas/extrair_referencia.py`. Para acrescentar outra latitude: gere o JSON, inclua
//! em [`TABELAS`] e ela aparece na escolha do clima.

use hvac_model::Rumo;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// As latitudes disponíveis e o JSON de cada uma.
const TABELAS: &[(&str, &str)] = &[("20S", include_str!("../../../dados/carrier_20S.json"))];

/// As tabelas de uma latitude.
#[derive(Debug, Clone, Deserialize)]
pub struct TabelasCarrier {
    /// Latitude ("20S").
    pub latitude: String,
    /// Insolação através de vidro simples (kcal/h·m²), por rumo e por "HORIZONTAL".
    #[serde(rename = "insolacao_kcal_h_m2")]
    pub insolacao: BTreeMap<String, Vec<f64>>,
    /// Diferença de temperatura equivalente das paredes (°C), por rumo.
    #[serde(rename = "dt_equivalente_parede_c")]
    pub dt_parede: BTreeMap<String, Vec<f64>>,
    /// Diferença de temperatura equivalente de tetos e telhados: "ENSOLARADO" e "SOMBRA".
    #[serde(rename = "dt_equivalente_teto_c")]
    pub dt_teto: BTreeMap<String, Vec<f64>>,
}

impl TabelasCarrier {
    /// Insolação do rumo na hora `h` (índice de 0 a 23, começando às 6 h).
    pub fn insolacao(&self, rumo: Rumo, h: usize) -> f64 {
        self.insolacao.get(rumo.nome()).map_or(0.0, |v| v[h])
    }

    /// Diferença de temperatura equivalente da parede do rumo na hora `h`.
    pub fn dt_parede(&self, rumo: Rumo, h: usize) -> f64 {
        self.dt_parede.get(rumo.nome()).map_or(0.0, |v| v[h])
    }

    /// Diferença de temperatura equivalente do teto ao sol (`sol = true`) ou à sombra.
    pub fn dt_teto(&self, sol: bool, h: usize) -> f64 {
        let chave = if sol { "ENSOLARADO" } else { "SOMBRA" };
        self.dt_teto.get(chave).map_or(0.0, |v| v[h])
    }

    fn valida(&self) -> bool {
        let ok = |m: &BTreeMap<String, Vec<f64>>| m.values().all(|v| v.len() == 24);
        ok(&self.insolacao)
            && ok(&self.dt_parede)
            && ok(&self.dt_teto)
            && Rumo::TODOS.iter().all(|r| {
                self.insolacao.contains_key(r.nome()) && self.dt_parede.contains_key(r.nome())
            })
    }
}

/// As tabelas da latitude pedida (`None` se não houver).
pub fn tabelas(latitude: &str) -> Option<&'static TabelasCarrier> {
    static TODAS: OnceLock<Vec<TabelasCarrier>> = OnceLock::new();
    let todas = TODAS.get_or_init(|| {
        TABELAS
            .iter()
            .map(|(_, json)| {
                let t: TabelasCarrier =
                    serde_json::from_str(json).expect("tabela Carrier inválida");
                assert!(t.valida(), "tabela Carrier {} incompleta", t.latitude);
                t
            })
            .collect()
    });
    todas.iter().find(|t| t.latitude == latitude)
}

/// As latitudes com tabela.
pub fn latitudes() -> Vec<&'static str> {
    TABELAS.iter().map(|(l, _)| *l).collect()
}
