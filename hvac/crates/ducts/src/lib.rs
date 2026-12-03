//! Redes de dutos pelo método de **igual perda de carga**, como a planilha "Dimensionamento de
//! Dutos" do Denys.
//!
//! As contas de um trecho ([`secao`]):
//! - largura do duto retangular para a altura fixada, a vazão e a perda unitária (fórmula da
//!   planilha, coluna G);
//! - diâmetro equivalente de Huebscher `De = 1,3·(a·b)^0,625 / (a+b)^0,25`;
//! - velocidade no diâmetro equivalente (é ela que entra no atrito) e velocidade real `Q / (a·b)`;
//! - fator de atrito de Altshul com rugosidade 0,15 mm: `f = 0,11·(ε/D + 68/Re)^0,25`, com o
//!   ajuste de Altshul-Tsal (`0,85 f + 0,0028`) abaixo de 0,018;
//! - perda distribuída `f·L/D·Pd` e pressão dinâmica `Pd = (v/1,3)²/10` (mmca);
//! - perdas localizadas `Σ Co·Pd`.
//!
//! Na rede ([`calcular`]): a vazão de cada trecho é a digitada ou a soma dos terminais e dos
//! trechos que saem dele; o caminho crítico é o de maior perda do equipamento até a ponta; a
//! pressão do ventilador é a do caminho crítico mais a margem; a lista de material soma chapa por
//! bitola (com 30 % de perdas, como a planilha), isolamento e área.

mod rede;

pub use rede::{calcular, Material, ResultadoRede, ResultadoTrecho};

use hvac_model::NormaChapa;

/// Pressão dinâmica (mmca) na velocidade `v` (m/s), como a planilha: `(v / 1,3)² / 10`.
pub fn pressao_dinamica(v: f64) -> f64 {
    (v / 1.3).powi(2) / 10.0
}

/// Largura (cm) do duto retangular de altura `altura_cm` que leva `vazao_m3h` com a perda unitária
/// `perda_mmca_m` (fórmula da coluna G da planilha de dutos).
pub fn largura_cm(vazao_m3h: f64, altura_cm: f64, perda_mmca_m: f64) -> f64 {
    if vazao_m3h <= 0.0 || altura_cm <= 0.0 || perda_mmca_m <= 0.0 {
        return 0.0;
    }
    let x = vazao_m3h
        / (altura_cm
            * ((vazao_m3h / 3600.0).powf(0.61) / 0.001026 * perda_mmca_m).powf(1.0 / 2.51));
    (1.0936 * (-1.2 * (altura_cm / 2.54).ln() - 2.3).exp() * x + 1.0) * 2.7778 * x
}

/// Diâmetro equivalente de Huebscher (cm) de um duto `a` × `b` (cm).
pub fn diametro_equivalente(a: f64, b: f64) -> f64 {
    if a <= 0.0 || b <= 0.0 {
        return 0.0;
    }
    1.3 * (a * b).powf(0.625) / (a + b).powf(0.25)
}

/// Velocidade (m/s) de `vazao_m3h` num círculo de diâmetro `d_cm`.
pub fn velocidade_circular(vazao_m3h: f64, d_cm: f64) -> f64 {
    if d_cm <= 0.0 {
        return 0.0;
    }
    vazao_m3h / (3600.0 * std::f64::consts::PI * (d_cm / 100.0).powi(2) / 4.0)
}

/// Fator de atrito de Altshul (rugosidade 0,15 mm), como a coluna U da planilha.
pub fn fator_atrito(d_cm: f64, v: f64) -> f64 {
    if d_cm <= 0.0 || v <= 0.0 {
        return 0.0;
    }
    0.11 * (0.15 / (d_cm * 10.0) + 68.0 / (66.4 * d_cm * 10.0 * v)).powf(0.25)
}

/// Perda distribuída por metro (mmca/m) no diâmetro `d_cm` à velocidade `v`.
pub fn perda_unitaria(d_cm: f64, v: f64) -> f64 {
    let f = fator_atrito(d_cm, v);
    if f == 0.0 {
        return 0.0;
    }
    let f = if f < 0.018 { 0.85 * f + 0.0028 } else { f };
    f * 100.0 / d_cm * pressao_dinamica(v)
}

/// Diâmetro do duto circular (cm) que leva `vazao_m3h` com a perda unitária pedida (bisseção).
pub fn diametro_circular(vazao_m3h: f64, perda_mmca_m: f64) -> f64 {
    if vazao_m3h <= 0.0 || perda_mmca_m <= 0.0 {
        return 0.0;
    }
    let perda = |d: f64| perda_unitaria(d, velocidade_circular(vazao_m3h, d));
    let (mut lo, mut hi) = (1.0_f64, 500.0_f64);
    // a perda cai com o diâmetro: 60 bisseções dão precisão de máquina
    for _ in 0..60 {
        let meio = (lo + hi) / 2.0;
        if perda(meio) > perda_mmca_m {
            lo = meio;
        } else {
            hi = meio;
        }
    }
    (lo + hi) / 2.0
}

/// Bitola da chapa (número da tabela; 26,2 e 26,3 são as faixas da #26 da SMACNA com reforço
/// diferente) pelo maior lado `lado_cm`. `None` = maior que a tabela (precisa de projeto especial).
pub fn bitola(norma: NormaChapa, lado_cm: f64) -> Option<f64> {
    let tabela: &[(f64, f64)] = match norma {
        NormaChapa::Abnt => &[
            (30.0, 26.0),
            (75.0, 24.0),
            (140.0, 22.0),
            (210.0, 20.0),
            (300.0, 18.0),
        ],
        NormaChapa::Smacna => &[
            (30.0, 26.0),
            (45.0, 26.2),
            (120.0, 26.3),
            (150.0, 24.0),
            (180.0, 22.0),
            (210.0, 20.0),
        ],
    };
    tabela
        .iter()
        .find(|(ate, _)| lado_cm <= *ate)
        .map(|(_, b)| *b)
}

/// Peso da chapa galvanizada (kg/m²) por bitola, da planilha de dutos.
pub fn peso_chapa(bitola: f64) -> f64 {
    match bitola.trunc() as u32 {
        26 => 4.42,
        24 => 5.65,
        22 => 6.86,
        20 => 8.08,
        18 => 10.52,
        _ => 0.0,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn circular_acha_a_perda_pedida() {
        let d = diametro_circular(1000.0, 0.09);
        let p = perda_unitaria(d, velocidade_circular(1000.0, d));
        assert!((p - 0.09).abs() < 1e-9, "{p}");
        // vazão maior, duto maior
        assert!(diametro_circular(2000.0, 0.09) > d);
    }

    #[test]
    fn bitolas() {
        assert_eq!(bitola(NormaChapa::Abnt, 30.0), Some(26.0));
        assert_eq!(bitola(NormaChapa::Abnt, 76.0), Some(22.0));
        assert_eq!(bitola(NormaChapa::Smacna, 40.0), Some(26.2));
        assert_eq!(bitola(NormaChapa::Smacna, 250.0), None);
        assert_eq!(peso_chapa(26.3), 4.42);
    }

    #[test]
    fn retangular_tem_a_mesma_perda_do_circular_equivalente() {
        // a largura da planilha deve dar, no diâmetro equivalente, perto da perda pedida
        let (q, h) = (1461.0, 25.0);
        let b = largura_cm(q, h, 0.09);
        let de = diametro_equivalente(b, h);
        let p = perda_unitaria(de, velocidade_circular(q, de));
        assert!((p - 0.09).abs() < 0.01, "{p}");
    }
}
