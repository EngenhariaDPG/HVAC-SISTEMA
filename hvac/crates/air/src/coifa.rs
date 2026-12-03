//! Exaustão de coifa de cozinha profissional (NBR 14518).
//!
//! Vazão pelo comprimento da coifa: `Q = q · L`, com q (m³/h por metro) pelo tipo de coifa e pelo
//! regime dos equipamentos (tabela da ASHRAE 154, convertida de cfm/ft: 1 cfm/ft = 5,574 m³/h·m),
//! ou o valor digitado. Ar de reposição como fração da exaustão; duto de gordura pela velocidade.

use hvac_model::{Coifa, ServicoCoifa, TipoCoifa};
use serde::Serialize;
use ts_rs::TS;

/// m³/h por metro para cada cfm por pé.
const M3H_M_POR_CFM_FT: f64 = 1.699_011 / 0.3048;

/// Vazão de tabela (cfm por pé de coifa), ASHRAE 154: leve, médio, pesado, extrapesado.
pub fn cfm_por_pe(tipo: TipoCoifa, servico: ServicoCoifa) -> f64 {
    let linha = match tipo {
        TipoCoifa::Parede => [200.0, 300.0, 400.0, 550.0],
        TipoCoifa::IlhaSimples => [400.0, 500.0, 600.0, 700.0],
        TipoCoifa::IlhaDupla => [250.0, 300.0, 400.0, 550.0],
    };
    linha[servico as usize]
}

/// O resultado de uma coifa.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
pub struct ResultadoCoifa {
    /// Id da coifa.
    pub id: u64,
    /// Vazão por metro usada (m³/h·m).
    pub vazao_m3h_por_m: f64,
    /// Exaustão (m³/h).
    pub exaustao_m3h: f64,
    /// Ar de reposição (m³/h).
    pub reposicao_m3h: f64,
    /// Área do duto de gordura (m²).
    pub duto_area_m2: f64,
    /// Diâmetro equivalente do duto (mm).
    pub duto_diametro_mm: f64,
    /// Contas para o memorial.
    pub contas: Vec<String>,
    /// Avisos.
    pub alertas: Vec<String>,
}

/// Calcula uma coifa.
pub fn exaurir(c: &Coifa) -> ResultadoCoifa {
    let tabela = cfm_por_pe(c.tipo, c.servico) * M3H_M_POR_CFM_FT;
    let q = c.vazao_m3h_por_m.unwrap_or(tabela);
    // ilha dupla: a vazão da tabela é por lado
    let lados = if c.tipo == TipoCoifa::IlhaDupla {
        2.0
    } else {
        1.0
    };
    let exaustao_m3h = q * c.comprimento_m * lados;
    let reposicao_m3h = exaustao_m3h * c.reposicao_pct / 100.0;
    let v = c.velocidade_duto_ms.max(0.1);
    let duto_area_m2 = exaustao_m3h / 3600.0 / v;
    let duto_diametro_mm = (4.0 * duto_area_m2 / std::f64::consts::PI).sqrt() * 1000.0;
    let origem = if c.vazao_m3h_por_m.is_some() {
        "digitada".to_string()
    } else {
        format!("tabela, {:.0} cfm/ft", cfm_por_pe(c.tipo, c.servico))
    };
    let contas = [
        format!(
            "Exaustão: {q:.0} m³/h·m ({origem}) × {:.2} m{} = {exaustao_m3h:.0} m³/h",
            c.comprimento_m,
            if lados > 1.0 { " × 2 lados" } else { "" }
        ),
        format!(
            "Reposição: {:.0} % = {reposicao_m3h:.0} m³/h",
            c.reposicao_pct
        ),
        format!("Duto de gordura a {v:.1} m/s: {duto_area_m2:.3} m² (Ø {duto_diametro_mm:.0} mm)"),
    ];
    let contas: Vec<String> = contas.iter().map(|c| crate::virgula(c)).collect();
    let mut alertas = Vec::new();
    if c.velocidade_duto_ms < 7.6 {
        alertas.push(format!("{}: velocidade no duto de gordura abaixo de 7,6 m/s (a gordura deposita); confira com a NBR 14518", c.nome));
    }
    if !(70.0..=95.0).contains(&c.reposicao_pct) {
        alertas.push(format!("{}: ar de reposição de {:.0} % da exaustão; o usual é 80 a 90 % (cozinha em leve depressão)", c.nome, c.reposicao_pct));
    }
    if !c.conferido {
        alertas.push(format!("{}: vazão por metro de fábrica (ASHRAE 154); confira com a NBR 14518 e o fabricante da coifa", c.nome));
    }
    ResultadoCoifa {
        id: c.id,
        vazao_m3h_por_m: q,
        exaustao_m3h,
        reposicao_m3h,
        duto_area_m2,
        duto_diametro_mm,
        contas,
        alertas,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn coifa_de_parede_media() {
        let r = exaurir(&Coifa::default());
        // 300 cfm/ft = 1672,2 m³/h·m; × 2 m = 3344,5 m³/h
        assert!(
            (r.vazao_m3h_por_m - 1672.2).abs() < 0.5,
            "{}",
            r.vazao_m3h_por_m
        );
        assert!((r.exaustao_m3h - 3344.5).abs() < 1.0);
        assert!((r.reposicao_m3h - 3344.5 * 0.85).abs() < 1.0);
        // 0,929 m³/s ÷ 7,6 m/s = 0,1222 m² → Ø 394 mm
        assert!(
            (r.duto_diametro_mm - 394.0).abs() < 2.0,
            "{}",
            r.duto_diametro_mm
        );
    }

    #[test]
    fn ilha_dupla_conta_os_dois_lados_e_digitada_vale() {
        let c = Coifa {
            tipo: TipoCoifa::IlhaDupla,
            vazao_m3h_por_m: Some(1000.0),
            conferido: true,
            ..Coifa::default()
        };
        let r = exaurir(&c);
        assert!((r.exaustao_m3h - 4000.0).abs() < 1e-9);
        assert!(r.alertas.is_empty());
    }
}
