//! Sol e clima do dia de projeto para o RTS (ASHRAE Fundamentals, capítulos de clima e de carga).
//!
//! - Posição do sol pela declinação e pelo ângulo horário (hora solar aparente).
//! - Irradiância de céu claro pelo modelo ASHRAE de 1985: `E_DN = A / exp(B / sen β)`, difusa
//!   `C · E_DN` (vertical com o fator Y), refletida pelo solo `E_DN (C + sen β) ρ (1 − cos Σ) / 2`.
//! - Temperatura externa: `T = T_máx − amplitude × fração[h]` (perfil horário da ASHRAE).

use hvac_model::HORAS;

/// Constantes A (W/m²), B e C do céu claro da ASHRAE, dia 21 de cada mês.
const CEU_CLARO: [(f64, f64, f64); 12] = [
    (1202.0, 0.141, 0.103),
    (1187.0, 0.142, 0.104),
    (1164.0, 0.149, 0.109),
    (1130.0, 0.164, 0.120),
    (1106.0, 0.177, 0.130),
    (1092.0, 0.185, 0.137),
    (1093.0, 0.186, 0.138),
    (1107.0, 0.182, 0.134),
    (1136.0, 0.165, 0.121),
    (1166.0, 0.152, 0.111),
    (1190.0, 0.144, 0.106),
    (1204.0, 0.141, 0.103),
];

/// Fração da amplitude diária abaixo da máxima, hora 1 a 24 (ASHRAE).
const FRACAO_AMPLITUDE: [f64; 24] = [
    0.87, 0.92, 0.96, 0.99, 1.00, 0.98, 0.93, 0.84, 0.71, 0.56, 0.39, 0.23, 0.11, 0.03, 0.00, 0.03,
    0.10, 0.21, 0.34, 0.47, 0.58, 0.68, 0.76, 0.82,
];

/// Dia do ano do dia 21 de cada mês.
fn dia_do_ano(mes: u8) -> f64 {
    const ACUM: [f64; 12] = [
        0.0, 31.0, 59.0, 90.0, 120.0, 151.0, 181.0, 212.0, 243.0, 273.0, 304.0, 334.0,
    ];
    ACUM[(mes.clamp(1, 12) - 1) as usize] + 21.0
}

/// O sol numa hora solar: vetor unitário (leste, norte, cima) e a altura.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sol {
    /// Componente leste.
    pub leste: f64,
    /// Componente norte.
    pub norte: f64,
    /// Componente para cima (= seno da altura).
    pub cima: f64,
}

/// Posição do sol na `hora` solar (0 a 24) do dia 21 do `mes`, na latitude (graus, sul negativo).
pub fn posicao_sol(latitude: f64, mes: u8, hora: f64) -> Sol {
    let n = dia_do_ano(mes);
    let dec = (23.45 * (360.0 * (284.0 + n) / 365.0).to_radians().sin()).to_radians();
    let h = (15.0 * (hora - 12.0)).to_radians();
    let l = latitude.to_radians();
    Sol {
        leste: -dec.cos() * h.sin(),
        norte: dec.sin() * l.cos() - dec.cos() * l.sin() * h.cos(),
        cima: l.cos() * dec.cos() * h.cos() + l.sin() * dec.sin(),
    }
}

/// Irradiância numa superfície (W/m²).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Irradiancia {
    /// Direta (feixe) na superfície.
    pub direta: f64,
    /// Difusa do céu mais a refletida pelo solo.
    pub difusa: f64,
    /// Cosseno do ângulo de incidência (0 = o sol não bate).
    pub cos_incidencia: f64,
}

impl Irradiancia {
    /// Total.
    pub fn total(&self) -> f64 {
        self.direta + self.difusa
    }
}

/// Irradiância de céu claro numa superfície de normal `(leste, norte, cima)`.
pub fn irradiancia(
    sol: Sol,
    mes: u8,
    claridade: f64,
    refletancia: f64,
    normal: (f64, f64, f64),
) -> Irradiancia {
    if sol.cima <= 0.0 {
        return Irradiancia::default();
    }
    let (a, b, c) = CEU_CLARO[(mes.clamp(1, 12) - 1) as usize];
    let edn = claridade * a / (b / sol.cima).exp();
    let cos_t = (sol.leste * normal.0 + sol.norte * normal.1 + sol.cima * normal.2).max(0.0);
    let cos_inclinacao = normal.2; // 1 = horizontal, 0 = vertical
    let difusa_ceu = if cos_inclinacao > 0.99 {
        c * edn
    } else {
        // fator Y da ASHRAE para paredes verticais (mais difusa do lado do sol)
        let ct = sol.leste * normal.0 + sol.norte * normal.1 + sol.cima * normal.2;
        c * edn * (0.55 + 0.437 * ct + 0.313 * ct * ct).max(0.45)
    };
    let refletida = edn * (c + sol.cima) * refletancia * (1.0 - cos_inclinacao) / 2.0;
    Irradiancia {
        direta: edn * cos_t,
        difusa: difusa_ceu + refletida,
        cos_incidencia: cos_t,
    }
}

/// Temperatura externa (°C) em cada hora, na ordem de [`HORAS`] (6 h, 7 h…).
pub fn temperatura_externa(maxima: f64, amplitude: f64) -> Vec<f64> {
    HORAS
        .iter()
        .map(|&h| maxima - amplitude * FRACAO_AMPLITUDE[(h as usize + 23) % 24])
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn sol_ao_meio_dia_no_verao_do_sul() {
        // fevereiro a 20° S: declinação perto de −11°, o sol passa um pouco ao norte do zênite
        let s = posicao_sol(-20.0, 2, 12.0);
        assert!(s.cima > 0.98 && s.norte > 0.0 && s.leste.abs() < 1e-12);
        // de manhã o sol está a leste, à tarde a oeste
        assert!(posicao_sol(-20.0, 2, 8.0).leste > 0.0);
        assert!(posicao_sol(-20.0, 2, 16.0).leste < 0.0);
        // à meia-noite está abaixo do horizonte
        assert!(posicao_sol(-20.0, 2, 0.0).cima < 0.0);
    }

    #[test]
    fn irradiancia_de_ceu_claro() {
        let s = posicao_sol(-20.0, 2, 12.0);
        let h = irradiancia(s, 2, 1.0, 0.2, (0.0, 0.0, 1.0));
        // por volta de 1000 a 1100 W/m² no plano horizontal ao meio-dia de verão (céu claro ASHRAE)
        assert!(h.total() > 900.0 && h.total() < 1200.0, "{}", h.total());
        // parede sul ao meio-dia de fevereiro a 20° S: o sol está ao norte, não bate direto
        let sul = irradiancia(s, 2, 1.0, 0.2, (0.0, -1.0, 0.0));
        assert_eq!(sul.direta, 0.0);
        assert!(sul.difusa > 0.0);
        // a leste às 8 h recebe sol direto
        assert!(
            irradiancia(posicao_sol(-20.0, 2, 8.0), 2, 1.0, 0.2, (1.0, 0.0, 0.0)).direta > 300.0
        );
    }

    #[test]
    fn temperatura_tem_a_maxima_as_15_h() {
        let t = temperatura_externa(35.0, 10.0);
        let i15 = HORAS.iter().position(|&h| h == 15).unwrap();
        assert_eq!(t[i15], 35.0);
        assert!((t[HORAS.iter().position(|&h| h == 5).unwrap()] - 25.0).abs() < 1e-12);
    }
}
