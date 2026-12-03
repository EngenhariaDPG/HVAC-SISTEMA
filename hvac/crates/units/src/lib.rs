//! Conversões de unidade do Eng HVAC.
//!
//! O motor calcula em **kcal/h** (o método Carrier da planilha de referência trabalha assim) e
//! em **m³/h** para vazões. Tudo o que a tela mostra em outra unidade passa por aqui, para que o
//! fator de conversão exista num lugar só. Os fatores são os da planilha de referência:
//! 1 TR = 3024 kcal/h e 1 W = 0,86 kcal/h (aproximação usual no método Carrier).

/// Quilocalorias por hora em uma tonelada de refrigeração (fator da planilha de referência).
pub const KCAL_H_POR_TR: f64 = 3024.0;
/// Quilocalorias por hora em um watt (aproximação usada no método Carrier).
pub const KCAL_H_POR_W: f64 = 0.86;
/// Fator exato de W para kcal/h que a planilha usa nos equipamentos (0,23885 × 3,6).
pub const KCAL_H_POR_W_EXATO: f64 = 0.23885 * 3.6;
/// BTU/h em um watt.
pub const BTU_H_POR_W: f64 = 3.412_141_6;
/// m³/h em um litro por segundo.
pub const M3_H_POR_L_S: f64 = 3.6;

/// kcal/h → TR.
pub fn kcal_h_para_tr(kcal_h: f64) -> f64 {
    kcal_h / KCAL_H_POR_TR
}

/// TR → kcal/h.
pub fn tr_para_kcal_h(tr: f64) -> f64 {
    tr * KCAL_H_POR_TR
}

/// kcal/h → W (com o fator exato).
pub fn kcal_h_para_w(kcal_h: f64) -> f64 {
    kcal_h / KCAL_H_POR_W_EXATO
}

/// kcal/h → BTU/h (passando por W com o fator exato).
pub fn kcal_h_para_btu_h(kcal_h: f64) -> f64 {
    kcal_h_para_w(kcal_h) * BTU_H_POR_W
}

/// L/s → m³/h.
pub fn l_s_para_m3_h(l_s: f64) -> f64 {
    l_s * M3_H_POR_L_S
}

/// m³/h → L/s.
pub fn m3_h_para_l_s(m3_h: f64) -> f64 {
    m3_h / M3_H_POR_L_S
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn tr_e_kcal_vao_e_voltam() {
        assert!((kcal_h_para_tr(tr_para_kcal_h(2.5)) - 2.5).abs() < 1e-12);
        assert!((kcal_h_para_tr(3024.0) - 1.0).abs() < 1e-12);
    }

    #[test]
    fn um_tr_tem_perto_de_12_mil_btu() {
        // 3024 kcal/h ≈ 12 000 BTU/h (a diferença vem do fator 3024 adotado pela planilha)
        let btu = kcal_h_para_btu_h(3024.0);
        assert!((btu - 12_000.0).abs() < 50.0, "{btu}");
    }

    #[test]
    fn litros_por_segundo() {
        assert!((l_s_para_m3_h(10.0) - 36.0).abs() < 1e-12);
        assert!((m3_h_para_l_s(36.0) - 10.0).abs() < 1e-12);
    }
}
