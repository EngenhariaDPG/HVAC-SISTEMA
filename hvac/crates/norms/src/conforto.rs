//! Zona de conforto térmico de verão da ABNT NBR 16401-2:2008 (5.1): roupa típica 0,5 clo,
//! atividade sedentária ou leve, aceitável para 80 % ou mais das pessoas.
//!
//! A zona vai de 22,5 °C a 25,5 °C com 65 % de umidade relativa e de 23,0 °C a 26,0 °C com 35 %;
//! entre as duas umidades, os limites são interpolados em linha reta (a zona é um quadrilátero
//! na carta). A velocidade média do ar na zona de ocupação não deve passar de 0,20 m/s
//! (distribuição convencional) ou 0,25 m/s (deslocamento).

/// Limites de temperatura operativa (°C) da zona de verão na umidade relativa `ur` (%), ou
/// `None` fora da faixa de 35 % a 65 %.
pub fn faixa_verao(ur: f64) -> Option<(f64, f64)> {
    if !(35.0..=65.0).contains(&ur) {
        return None;
    }
    let f = (ur - 35.0) / 30.0;
    Some((23.0 - 0.5 * f, 26.0 - 0.5 * f))
}

/// O aviso quando a condição interna de projeto fica fora da zona de conforto de verão (vale para
/// ambientes de conforto; salas técnicas e de processo têm condição própria).
pub fn aviso_verao(tbs: f64, ur: f64) -> Option<String> {
    let dentro = faixa_verao(ur).is_some_and(|(a, b)| (a..=b).contains(&tbs));
    (!dentro).then(|| {
        let faixa = faixa_verao(ur).map_or("35 % a 65 % de umidade relativa".to_string(), |(a, b)| {
            format!("{a:.1} °C a {b:.1} °C com {ur:.0} %").replace('.', ",")
        });
        format!(
            "Condição interna ({} °C, {ur:.0} %) fora da zona de conforto de verão da NBR 16401-2:2008 ({faixa}); \
             confira se é um ambiente de processo",
            format!("{tbs:.1}").replace('.', ",")
        )
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn limites_da_norma() {
        assert_eq!(faixa_verao(65.0), Some((22.5, 25.5)));
        assert_eq!(faixa_verao(35.0), Some((23.0, 26.0)));
        assert!(aviso_verao(24.0, 50.0).is_none());
        // 22 °C com 50 % fica abaixo de 22,75 °C
        assert!(aviso_verao(22.0, 50.0)
            .unwrap()
            .contains("22,8 °C a 25,8 °C"));
        assert!(aviso_verao(24.0, 70.0).is_some());
    }
}
