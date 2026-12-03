//! Pressurização de escada de segurança (NBR 14880; IT 10 do CBMMG).
//!
//! Duas situações, a maior manda (com o fator de segurança):
//! 1. **portas fechadas**: o ar escapa pelas frestas na pressão de projeto,
//!    `Q = 0,827 · A · √ΔP` (m³/s, A em m², ΔP em Pa; 0,827 é o coeficiente de orifício
//!    0,65·√(2/ρ) com ρ = 1,2 kg/m³);
//! 2. **portas abertas**: as portas abertas com a velocidade mínima, `Q = v · A_porta`, mais as frestas
//!    das portas que continuam fechadas na pressão que sobra.
//!
//! Com as portas fechadas e o ventilador na vazão de projeto, o que sobra precisa de alívio
//! (veneziana ou damper de sobrepressão): a área sai da mesma fórmula do orifício. A força para
//! abrir a porta é `F = F_mola + L·A·ΔP / (2·(L − d))`, com d = 7,5 cm do trinco até a borda.

use hvac_model::Escada;
use serde::Serialize;
use ts_rs::TS;

/// Coeficiente da fórmula do orifício (m³/s por m²·√Pa).
pub const COEF_ORIFICIO: f64 = 0.827;
/// Distância do trinco até a borda da folha (m).
const TRINCO_M: f64 = 0.075;

/// O resultado de uma escada.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
pub struct ResultadoEscada {
    /// Id da escada.
    pub id: u64,
    /// Portas no total.
    pub portas: u32,
    /// Vazão com todas as portas fechadas (m³/h).
    pub fechadas_m3h: f64,
    /// Vazão com as portas abertas (m³/h).
    pub abertas_m3h: f64,
    /// Vazão de projeto do ventilador (m³/h), com o fator de segurança.
    pub projeto_m3h: f64,
    /// Pressão estática do ventilador (Pa): a da escada mais as perdas.
    pub pressao_ventilador_pa: f64,
    /// Vazão a aliviar com as portas fechadas (m³/h).
    pub alivio_m3h: f64,
    /// Área livre do alívio (m²).
    pub alivio_area_m2: f64,
    /// Força para abrir uma porta com as portas fechadas (N).
    pub forca_porta_n: f64,
    /// Contas, uma por linha, para o memorial.
    pub contas: Vec<String>,
    /// Avisos.
    pub alertas: Vec<String>,
}

/// Vazão pelo orifício (m³/h).
fn orificio(area_m2: f64, dp_pa: f64) -> f64 {
    COEF_ORIFICIO * area_m2 * dp_pa.max(0.0).sqrt() * 3600.0
}

/// Calcula a pressurização de uma escada.
pub fn pressurizar(e: &Escada) -> ResultadoEscada {
    let portas = e.pavimentos * e.portas_por_pavimento.max(1);
    let abertas = e.portas_abertas.min(portas);
    let a_porta = e.porta_largura_m * e.porta_altura_m;
    let a_fechadas = portas as f64 * e.fresta_porta_m2 + e.outras_frestas_m2;
    let fechadas_m3h = orificio(a_fechadas, e.dp_fechadas_pa);
    let resto = (portas - abertas) as f64 * e.fresta_porta_m2 + e.outras_frestas_m2;
    let pelas_portas = e.velocidade_porta_ms * a_porta * abertas as f64 * 3600.0;
    let abertas_m3h = pelas_portas + orificio(resto, e.dp_com_aberta_pa);
    let projeto_m3h = fechadas_m3h.max(abertas_m3h) * e.fator_seguranca.max(1.0);
    let alivio_m3h = (projeto_m3h - fechadas_m3h).max(0.0);
    let alivio_area_m2 = if e.dp_fechadas_pa > 0.0 {
        alivio_m3h / 3600.0 / (COEF_ORIFICIO * e.dp_fechadas_pa.sqrt())
    } else {
        0.0
    };
    let l = e.porta_largura_m;
    let forca_porta_n = if l > TRINCO_M {
        e.forca_mola_n + l * a_porta * e.dp_fechadas_pa / (2.0 * (l - TRINCO_M))
    } else {
        0.0
    };
    let contas = [
        format!("Portas: {} pavimentos × {} = {portas}; área de cada porta {a_porta:.2} m²", e.pavimentos, e.portas_por_pavimento.max(1)),
        format!("Portas fechadas: Q = 0,827 × {a_fechadas:.3} m² × √{:.0} Pa = {fechadas_m3h:.0} m³/h", e.dp_fechadas_pa),
        format!(
            "Portas abertas: {abertas} × {a_porta:.2} m² × {:.2} m/s = {pelas_portas:.0} m³/h, mais as frestas restantes ({resto:.3} m² a {:.0} Pa) = {abertas_m3h:.0} m³/h",
            e.velocidade_porta_ms, e.dp_com_aberta_pa
        ),
        format!("Projeto: maior × {:.2} = {projeto_m3h:.0} m³/h", e.fator_seguranca.max(1.0)),
        format!("Alívio com as portas fechadas: {alivio_m3h:.0} m³/h, área livre {alivio_area_m2:.3} m²"),
        format!("Força na porta: {:.0} N + {l:.2} × {a_porta:.2} × {:.0} / (2 × ({l:.2} − 0,075)) = {forca_porta_n:.0} N", e.forca_mola_n, e.dp_fechadas_pa),
    ];
    let contas: Vec<String> = contas.iter().map(|c| crate::virgula(c)).collect();
    let mut alertas = Vec::new();
    if forca_porta_n > e.forca_max_n {
        alertas.push(format!("{}: força para abrir a porta {forca_porta_n:.0} N, acima de {:.0} N; reduza a pressão ou a mola do fecha-porta", e.nome, e.forca_max_n));
    }
    if !e.conferido {
        alertas.push(format!("{}: parâmetros de pressurização de fábrica (frestas, pressões, velocidade, fator); confira com a NBR 14880 e a IT do Corpo de Bombeiros do estado", e.nome));
    }
    ResultadoEscada {
        id: e.id,
        portas,
        fechadas_m3h,
        abertas_m3h,
        projeto_m3h,
        pressao_ventilador_pa: e.dp_fechadas_pa + e.perdas_pa,
        alivio_m3h,
        alivio_area_m2,
        forca_porta_n,
        contas,
        alertas,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn escada_de_cinco_pavimentos() {
        let r = pressurizar(&Escada::default());
        // 5 portas × 0,01 m² a 50 Pa: 0,827 × 0,05 × 7,071 × 3600 = 1052,6 m³/h
        assert!((r.fechadas_m3h - 1052.6).abs() < 0.5, "{}", r.fechadas_m3h);
        // 2 × 1,89 m² × 1 m/s × 3600 = 13608 + 3 × 0,01 a 10 Pa (282,4) = 13890
        assert!((r.abertas_m3h - 13890.4).abs() < 0.5, "{}", r.abertas_m3h);
        assert!((r.projeto_m3h - 13890.4 * 1.25).abs() < 1.0);
        assert!(r.alivio_m3h > 0.0 && r.alivio_area_m2 > 0.0);
        // 40 + 0,9 × 1,89 × 50 / (2 × 0,825) = 91,5 N
        assert!((r.forca_porta_n - 91.5).abs() < 0.1, "{}", r.forca_porta_n);
        assert_eq!(r.alertas.len(), 1);
    }

    #[test]
    fn porta_pesada_avisa() {
        let e = Escada {
            dp_fechadas_pa: 120.0,
            conferido: true,
            ..Escada::default()
        };
        assert!(pressurizar(&e).alertas[0].contains("força"));
    }
}
