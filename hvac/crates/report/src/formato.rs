//! Formatação de números e texto para o memorial.

/// Escapa texto para HTML.
pub fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '&' => o.push_str("&amp;"),
            '"' => o.push_str("&quot;"),
            _ => o.push(c),
        }
    }
    o
}

/// Número no formato brasileiro, com `casas` decimais e ponto de milhar ("12.345,6").
pub fn br(v: f64, casas: usize) -> String {
    if !v.is_finite() {
        return "—".into();
    }
    let s = format!("{:.*}", casas, v.abs());
    let (inteiro, dec) = s.split_once('.').map_or((s.as_str(), ""), |(i, d)| (i, d));
    let mut com_milhar = String::new();
    for (i, c) in inteiro.chars().enumerate() {
        if i > 0 && (inteiro.len() - i) % 3 == 0 {
            com_milhar.push('.');
        }
        com_milhar.push(c);
    }
    let sinal = if v < 0.0 && s.chars().any(|c| c.is_ascii_digit() && c != '0') {
        "-"
    } else {
        ""
    };
    if dec.is_empty() {
        format!("{sinal}{com_milhar}")
    } else {
        format!("{sinal}{com_milhar},{dec}")
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn numeros_brasileiros() {
        assert_eq!(br(12345.678, 1), "12.345,7");
        assert_eq!(br(999.0, 0), "999");
        assert_eq!(br(1000.0, 0), "1.000");
        assert_eq!(br(-0.0001, 2), "0,00");
        assert_eq!(br(-1234.5, 2), "-1.234,50");
        assert_eq!(br(f64::NAN, 2), "—");
    }
}
