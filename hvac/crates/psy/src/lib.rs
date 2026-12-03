//! Psicrometria do ar úmido.
//!
//! As fórmulas são as da planilha de referência (Laboratório Veterinário), para o programa dar o
//! mesmo número que o engenheiro já confere à mão:
//! - pressão de saturação pela equação de Antoine: `exp(23,1964 − 3816,44 / (T − 46,13))` (Pa);
//! - umidade absoluta `w = 0,622·pv / (p − pv)` com `p = 103 300 Pa` e `0,622 = 18,016 / 28,96`;
//! - densidade `ρ = 3,4833·p / T / 1000` (kg/m³), com `T` em kelvin;
//! - calores específicos médios entre 0 °C e `T` (ar seco, vapor e água líquida), integrando os
//!   polinômios em `T` e dividindo por 4,186 para ficar em kcal/kg·°C;
//! - entalpia `h = ((cp_vapor − cp_liquido)·t + 2500)·w / 4,186 + cp_ar·t` (kcal/kg de ar seco).

use serde::Serialize;
use ts_rs::TS;

/// Pressão atmosférica usada pela planilha (Pa).
pub const PRESSAO_PA: f64 = 103_300.0;
/// Zero da escala Celsius em kelvin.
const K0: f64 = 273.15;
/// kJ → kcal.
const KJ_POR_KCAL: f64 = 4.186;

/// O estado do ar numa temperatura e umidade.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, TS)]
pub struct EstadoAr {
    /// Temperatura de bulbo seco (°C).
    pub tbs: f64,
    /// Umidade relativa (%).
    pub ur: f64,
    /// Umidade absoluta (kg de vapor por kg de ar seco).
    pub w: f64,
    /// Densidade (kg/m³).
    pub densidade: f64,
    /// Calor específico médio do ar seco (kcal/kg·°C).
    pub cp_ar: f64,
    /// Calor específico médio do vapor (kcal/kg·°C).
    pub cp_vapor: f64,
    /// Calor específico da água líquida (kcal/kg·°C).
    pub cp_liquido: f64,
    /// Entalpia (kcal/kg de ar seco).
    pub entalpia: f64,
}

/// Pressão de vapor de saturação (Pa) na temperatura `t` (°C).
pub fn pressao_saturacao(t: f64) -> f64 {
    (23.1964 - 3816.44 / (t + K0 - 46.13)).exp()
}

/// Média de um polinômio `a + b·T + c·T² + d·T³` entre 0 °C e `t` (°C), como a planilha faz:
/// integral de 273,15 K até `T`, dividida pelo intervalo e por 4,186.
fn cp_medio(t: f64, a: f64, b: f64, c: f64, d: f64) -> f64 {
    let k = t + K0;
    if t.abs() < 1e-9 {
        // no limite t → 0 a média é o próprio polinômio em 273,15 K
        return (a + b * K0 + c * K0 * K0 + d * K0.powi(3)) / KJ_POR_KCAL;
    }
    let integral = a * (k - K0)
        + b * (k * k - K0 * K0) / 2.0
        + c * (k.powi(3) - K0.powi(3)) / 3.0
        + d * (k.powi(4) - K0.powi(4)) / 4.0;
    integral / (k - K0) / KJ_POR_KCAL
}

/// O estado do ar em `tbs` (°C) e `ur` (%), na pressão da planilha ([`PRESSAO_PA`]).
pub fn estado(tbs: f64, ur: f64) -> EstadoAr {
    estado_em(tbs, ur, PRESSAO_PA)
}

/// O estado do ar em `tbs` (°C) e `ur` (%) na pressão atmosférica `p` (Pa) do local: numa cidade
/// alta (Brasília, 89 kPa) o mesmo ar tem mais umidade absoluta e menos densidade.
pub fn estado_em(tbs: f64, ur: f64, p: f64) -> EstadoAr {
    let k = tbs + K0;
    let pv = ur / 100.0 * pressao_saturacao(tbs);
    let w = pv / (p - pv) * 18.016 / 28.96;
    let densidade = 3.4833 * p / k / 1000.0;
    let cp_ar = cp_medio(tbs, 0.9774, 0.000_112_4, 0.000_000_019_035, 0.0);
    let cp_vapor = cp_medio(
        tbs,
        1.883,
        0.000_167_7,
        0.000_000_843_86,
        -0.000_000_000_269_66,
    );
    let cp_liquido = (4.0204 + 0.000_576_8 * k - 0.000_000_083 * k * k) / KJ_POR_KCAL;
    let entalpia = ((cp_vapor - cp_liquido) * tbs + 2500.0) * w / KJ_POR_KCAL + cp_ar * tbs;
    EstadoAr {
        tbs,
        ur,
        w,
        densidade,
        cp_ar,
        cp_vapor,
        cp_liquido,
        entalpia,
    }
}

/// Pressão de vapor de saturação sobre água líquida (Pa), equação de Hyland e Wexler (ASHRAE
/// Fundamentals 2001, cap. 6, equação 6). Mais exata que a de Antoine da planilha; usada onde a
/// diferença pesa (o bulbo úmido, que depende da inclinação da curva).
pub fn pressao_saturacao_hw(t: f64) -> f64 {
    let k = t + K0;
    let c = [
        -5.800_220_6e3,
        1.391_499_3,
        -4.864_023_9e-2,
        4.176_476_8e-5,
        -1.445_209_3e-8,
        6.545_967_3,
    ];
    (c[0] / k + c[1] + c[2] * k + c[3] * k * k + c[4] * k.powi(3) + c[5] * k.ln()).exp()
}

/// Umidade absoluta (kg/kg) pelo bulbo seco e pelo bulbo úmido (°C), na pressão `p` (Pa).
/// ASHRAE Fundamentals 2001, cap. 6, equação 35 (acima de 0 °C).
pub fn w_por_bulbo_umido(tbs: f64, tbu: f64, p: f64) -> f64 {
    let pws = pressao_saturacao_hw(tbu);
    let ws = 0.621_945 * pws / (p - pws);
    ((2501.0 - 2.326 * tbu) * ws - 1.006 * (tbs - tbu)) / (2501.0 + 1.86 * tbs - 4.186 * tbu)
}

/// Umidade relativa (%) com a umidade absoluta `w` (kg/kg) em `tbs` (°C) e pressão `p` (Pa).
/// Usa a mesma pressão de saturação de [`estado_em`], para `estado_em(tbs, ur_por_w(..), p).w`
/// devolver o mesmo `w`.
pub fn ur_por_w(tbs: f64, w: f64, p: f64) -> f64 {
    let pv = w * p / (18.016 / 28.96 + w);
    (pv / pressao_saturacao(tbs) * 100.0).clamp(0.0, 100.0)
}

/// Umidade relativa (%) pelo bulbo seco e pelo bulbo úmido (°C), na pressão `p` (Pa).
pub fn ur_por_bulbo_umido(tbs: f64, tbu: f64, p: f64) -> f64 {
    ur_por_w(tbs, w_por_bulbo_umido(tbs, tbu, p), p)
}

/// Pressão atmosférica padrão (Pa) na altitude `z` (m): ASHRAE 2001, cap. 6, equação 3.
pub fn pressao_na_altitude(z: f64) -> f64 {
    101_325.0 * (1.0 - 2.255_77e-5 * z).powf(5.2559)
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Os números das células F9..K10 da planilha de referência (35 °C / 35 % e 22 °C / 50 %).
    #[test]
    fn bate_com_a_planilha() {
        let ext = estado(35.0, 35.0);
        assert!((ext.w - 0.012_037_136_323_377_1).abs() < 1e-12, "{}", ext.w);
        assert!((ext.densidade - 1.167_693_947_752_72).abs() < 1e-12);
        assert!((ext.cp_ar - 0.241_681_564_953_067).abs() < 1e-12);
        assert!((ext.cp_vapor - 0.476_939_848_090_909).abs() < 1e-9);
        assert!((ext.cp_liquido - 1.001_017_567_351_29).abs() < 1e-12);
        let int = estado(22.0, 50.0);
        assert!((int.w - 0.007_987_523_333_958_34).abs() < 1e-12);
        assert!((int.densidade - 1.219_125_495_510_76).abs() < 1e-12);
        assert!((int.cp_ar - 0.241_489_760_371_545).abs() < 1e-12);
    }

    #[test]
    fn ar_mais_quente_e_umido_tem_mais_entalpia() {
        assert!(estado(35.0, 35.0).entalpia > estado(22.0, 50.0).entalpia);
        assert!(estado(25.0, 80.0).w > estado(25.0, 40.0).w);
    }

    /// ASHRAE 2001, cap. 6, exemplo 1: 40 °C de bulbo seco e 20 °C de bulbo úmido a 101,325 kPa
    /// dão W = 6,5 g/kg e 14 % de umidade relativa (lidos na carta).
    #[test]
    fn exemplo_do_ashrae() {
        let w = w_por_bulbo_umido(40.0, 20.0, 101_325.0);
        assert!((w - 0.0065).abs() < 0.0001, "{w}");
        let ur = ur_por_bulbo_umido(40.0, 20.0, 101_325.0);
        assert!((ur - 14.0).abs() < 0.6, "{ur}");
        // a volta pelo estado devolve o mesmo w
        assert!((estado_em(40.0, ur, 101_325.0).w - w).abs() < 1e-9);
        // tabela 3 do capítulo: pws(20 °C) = 2,3392 kPa
        assert!((pressao_saturacao_hw(20.0) - 2339.2).abs() < 1.0);
        // 1 500 m: 84,556 kPa (tabela 1 do capítulo)
        assert!((pressao_na_altitude(1500.0) - 84_556.0).abs() < 60.0);
    }

    #[test]
    fn zero_grau_nao_divide_por_zero() {
        let e = estado(0.0, 50.0);
        assert!(e.cp_ar.is_finite() && e.entalpia.is_finite());
    }
}
