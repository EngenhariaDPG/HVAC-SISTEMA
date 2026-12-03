//! Linha frigorígena e dreno de um equipamento.
//!
//! Os diâmetros dos tubos e os limites vêm do **cadastro** (manual do fabricante: cada modelo tem
//! os seus). O programa confere comprimento e desnível contra os máximos e calcula a carga
//! adicional de fluido: `(L − L de fábrica) × g/m × unidades`. O dreno também é do modelo
//! (diâmetro e inclinação mínima do manual) e a queda é `comprimento × inclinação`.

use hvac_model::{ItemCadastro, LinhaFrigorigena};
use serde::Serialize;
use ts_rs::TS;

/// O resultado da instalação de um ambiente.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
pub struct ResultadoInstalacao {
    /// Tubo de líquido.
    pub tubo_liquido: String,
    /// Tubo de sucção.
    pub tubo_succao: String,
    /// Comprimento da linha (m).
    pub comprimento_m: f64,
    /// Desnível (m).
    pub desnivel_m: f64,
    /// Carga adicional de fluido (g), todas as unidades.
    pub carga_adicional_g: f64,
    /// Diâmetro do dreno.
    pub dreno: String,
    /// Inclinação mínima do dreno (%).
    pub inclinacao_dreno_pct: f64,
    /// Queda mínima do dreno (m).
    pub queda_dreno_m: f64,
    /// Avisos.
    pub alertas: Vec<String>,
}

/// A instalação do equipamento `item` (× `unidades`) no ambiente `nome`.
pub fn instalacao(
    nome: &str,
    item: &ItemCadastro,
    unidades: u32,
    linha: &LinhaFrigorigena,
) -> ResultadoInstalacao {
    let l = linha.comprimento();
    let mut alertas = Vec::new();
    if item.comprimento_max_m > 0.0 && l > item.comprimento_max_m {
        alertas.push(format!(
            "{nome}: linha de {l:.1} m passa do máximo do modelo ({:.1} m)",
            item.comprimento_max_m
        ));
    }
    if item.desnivel_max_m > 0.0 && linha.desnivel_m.abs() > item.desnivel_max_m {
        alertas.push(format!(
            "{nome}: desnível de {:.1} m passa do máximo do modelo ({:.1} m)",
            linha.desnivel_m.abs(),
            item.desnivel_max_m
        ));
    }
    if item.tubo_liquido.is_empty() || item.tubo_succao.is_empty() {
        alertas.push(format!(
            "{nome}: o modelo {} não tem os diâmetros dos tubos no cadastro",
            item.modelo
        ));
    }
    if item.dreno.trim().is_empty() {
        alertas.push(format!(
            "{nome}: o modelo {} não tem o diâmetro do dreno no cadastro",
            item.modelo
        ));
    }
    if l <= 0.0 {
        alertas.push(format!(
            "{nome}: digite ou desenhe o comprimento da linha frigorígena"
        ));
    }
    ResultadoInstalacao {
        tubo_liquido: item.tubo_liquido.clone(),
        tubo_succao: item.tubo_succao.clone(),
        comprimento_m: l,
        desnivel_m: linha.desnivel_m,
        carga_adicional_g: (l - item.comprimento_com_carga_m).max(0.0)
            * item.carga_adicional_g_m
            * unidades as f64,
        dreno: item.dreno.clone(),
        inclinacao_dreno_pct: item.inclinacao_dreno_pct,
        queda_dreno_m: linha.comprimento_dreno_m.max(0.0) * item.inclinacao_dreno_pct / 100.0,
        alertas,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn carga_adicional_e_limites() {
        let item = ItemCadastro {
            modelo: "X".into(),
            tubo_liquido: "1/4\"".into(),
            tubo_succao: "1/2\"".into(),
            comprimento_max_m: 15.0,
            desnivel_max_m: 7.0,
            comprimento_com_carga_m: 5.0,
            carga_adicional_g_m: 20.0,
            dreno: "3/4\"".into(),
            ..ItemCadastro::default()
        };
        let linha = LinhaFrigorigena {
            comprimento_m: 12.0,
            desnivel_m: 3.0,
            comprimento_dreno_m: 10.0,
            ..LinhaFrigorigena::default()
        };
        let r = instalacao("Sala", &item, 2, &linha);
        assert!((r.carga_adicional_g - 280.0).abs() < 1e-9); // (12 − 5) × 20 × 2
        assert_eq!(r.dreno, "3/4\"");
        assert!((r.queda_dreno_m - 0.1).abs() < 1e-12);
        assert!(r.alertas.is_empty(), "{:?}", r.alertas);
        let longe = LinhaFrigorigena {
            comprimento_m: 20.0,
            desnivel_m: -8.0,
            ..linha
        };
        assert_eq!(instalacao("Sala", &item, 1, &longe).alertas.len(), 2);
    }

    #[test]
    fn sem_dreno_no_cadastro_avisa() {
        let item = ItemCadastro {
            modelo: "Y".into(),
            tubo_liquido: "1/4\"".into(),
            tubo_succao: "3/8\"".into(),
            ..ItemCadastro::default()
        };
        let linha = LinhaFrigorigena {
            comprimento_m: 5.0,
            ..LinhaFrigorigena::default()
        };
        let r = instalacao("Sala", &item, 1, &linha);
        assert!(r.alertas.iter().any(|a| a.contains("dreno")));
    }
}
