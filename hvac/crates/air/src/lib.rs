//! Vazões de ar exigidas pelas normas para um ambiente.
//!
//! Para cada regra da [`CategoriaUso`] que tem valor, uma conta; o ar externo adotado é o **maior**
//! deles (todas as normas têm de ser atendidas ao mesmo tempo):
//! - NBR 16401-3: `Vef = Pz·Fp + Az·Fa` (L/s → m³/h), no nível de qualidade do projeto;
//! - mínimo por pessoa (ANVISA RE 9: 27 m³/h·pessoa);
//! - mínimo por área (NBR 7256, ambientes de saúde).
//!
//! Se o usuário digitou o ar externo por pessoa do ambiente, vale o dele, com um alerta quando
//! fica abaixo da norma (com 1 % de tolerância de arredondamento). A exaustão é o maior entre a vazão por área e as renovações por hora.
//!
//! Sistemas especiais: [`escada`] (pressurização, NBR 14880) e [`coifa`] (cozinhas, NBR 14518).

pub mod coifa;
pub mod escada;

pub use coifa::{exaurir, ResultadoCoifa};
pub use escada::{pressurizar, ResultadoEscada};

use hvac_model::CategoriaUso;
use hvac_units::l_s_para_m3_h;
use serde::Serialize;
use ts_rs::TS;

/// Uma conta de vazão, com a origem (vai para o memorial).
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
pub struct ParcelaAr {
    /// O que é ("NBR 16401-3, nível 1: 6 × 2,5 + 20 × 0,3 L/s").
    pub descricao: String,
    /// Vazão (m³/h).
    pub m3h: f64,
}

/// As vazões de um ambiente.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
pub struct ResultadoAr {
    /// Cada regra que tinha valor.
    pub parcelas: Vec<ParcelaAr>,
    /// Maior exigência normativa de ar externo (m³/h).
    pub exigido_m3h: f64,
    /// Ar externo adotado no cálculo (m³/h): o exigido, ou o digitado pelo usuário.
    pub adotado_m3h: f64,
    /// Exaustão mínima (m³/h); zero = sem exigência com valor.
    pub exaustao_m3h: f64,
    /// Vazão de ar total mínima (m³/h); zero = sem exigência.
    pub ar_total_min_m3h: f64,
    /// Avisos.
    pub alertas: Vec<String>,
}

/// Os dados do ambiente que as regras usam.
#[derive(Debug, Clone, PartialEq)]
pub struct DadosAr<'a> {
    /// Nome (para os alertas).
    pub nome: &'a str,
    /// Pessoas.
    pub pessoas: f64,
    /// Área de piso (m²).
    pub area_m2: f64,
    /// Volume (m³).
    pub volume_m3: f64,
    /// Ar externo por pessoa digitado (m³/h), se houver.
    pub digitado_m3h_pessoa: Option<f64>,
    /// O ambiente precisa de renovação?
    pub renovacao: bool,
    /// O ambiente precisa de exaustão?
    pub exaustao: bool,
    /// Eficiência de distribuição `Ez` (NBR 16401-3, Tabela 2); 1,0 no caso comum.
    pub ez: f64,
}

/// Formata um número com vírgula decimal e até duas casas.
/// Troca o ponto decimal (entre dois algarismos) pela vírgula, para o texto do memorial.
pub(crate) fn virgula(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    (0..c.len())
        .map(|i| {
            let entre =
                i > 0 && i + 1 < c.len() && c[i - 1].is_ascii_digit() && c[i + 1].is_ascii_digit();
            if c[i] == '.' && entre {
                ','
            } else {
                c[i]
            }
        })
        .collect()
}

fn br(v: f64) -> String {
    let s = format!("{v:.2}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    s.replace('.', ",")
}

/// As parcelas de ar externo que a categoria exige.
fn parcelas(cat: &CategoriaUso, nivel: u8, d: &DadosAr) -> Vec<ParcelaAr> {
    let mut v = Vec::new();
    let fp = CategoriaUso::do_nivel(&cat.fp_l_s_pessoa, nivel);
    let fa = CategoriaUso::do_nivel(&cat.fa_l_s_m2, nivel);
    if fp.is_some() || fa.is_some() {
        let (fp, fa) = (fp.unwrap_or(0.0), fa.unwrap_or(0.0));
        // Ez inválido (zero, negativo) vira 1,0: nunca divide por zero.
        let ez = if d.ez > 0.0 { d.ez } else { 1.0 };
        // Só mostra o "÷ Ez" quando ele muda a conta, para o texto do caso comum ficar limpo.
        let divisor = if (ez - 1.0).abs() > 1e-9 {
            format!(" ÷ Ez {}", br(ez))
        } else {
            String::new()
        };
        v.push(ParcelaAr {
            descricao: format!(
                "NBR 16401-3, nível {nivel}: ({} pessoas × {} L/s + {} m² × {} L/s·m²){divisor}",
                br(d.pessoas),
                br(fp),
                br(d.area_m2),
                br(fa)
            ),
            m3h: l_s_para_m3_h((d.pessoas * fp + d.area_m2 * fa) / ez),
        });
    }
    if let Some(m) = cat.ar_minimo_m3h_pessoa {
        v.push(ParcelaAr {
            descricao: format!("Mínimo por pessoa: {} × {} m³/h", br(d.pessoas), br(m)),
            m3h: d.pessoas * m,
        });
    }
    if let Some(m) = cat.ar_externo_m3h_m2 {
        v.push(ParcelaAr {
            descricao: format!("Mínimo por área: {} m² × {} m³/h·m²", br(d.area_m2), br(m)),
            m3h: d.area_m2 * m,
        });
    }
    v
}

/// As vazões do ambiente pelas regras da categoria.
pub fn vazoes(cat: &CategoriaUso, nivel: u8, d: &DadosAr) -> ResultadoAr {
    let mut alertas = Vec::new();
    let parcelas = if d.renovacao {
        parcelas(cat, nivel, d)
    } else {
        Vec::new()
    };
    let exigido = parcelas.iter().map(|p| p.m3h).fold(0.0, f64::max);
    if d.renovacao && parcelas.is_empty() {
        alertas.push(format!(
            "{}: a categoria \"{}\" não tem valor de ar externo; digite o ar externo por pessoa ou complete a regra",
            d.nome, cat.nome
        ));
    }
    let adotado = match d.digitado_m3h_pessoa {
        Some(v) if d.renovacao => {
            let a = v * d.pessoas;
            // 1 % de tolerância: 26,97 m³/h digitados contra 27 da norma é arredondamento, não erro
            if a < exigido * 0.99 {
                alertas.push(format!(
                    "{}: ar externo digitado ({} m³/h) abaixo do exigido pela norma ({} m³/h)",
                    d.nome,
                    br(a),
                    br(exigido)
                ));
            }
            a
        }
        _ => exigido,
    };
    let exaustao = if d.exaustao {
        let por_area = cat.exaustao_m3h_m2.map_or(0.0, |m| m * d.area_m2);
        let por_volume = cat.exaustao_renovacoes_h.map_or(0.0, |n| n * d.volume_m3);
        if cat.exaustao_m3h_m2.is_none() && cat.exaustao_renovacoes_h.is_none() {
            alertas.push(format!(
                "{}: precisa de exaustão, mas a categoria \"{}\" não tem a vazão; complete a regra",
                d.nome, cat.nome
            ));
        }
        por_area.max(por_volume)
    } else {
        0.0
    };
    ResultadoAr {
        parcelas,
        exigido_m3h: exigido,
        adotado_m3h: adotado,
        exaustao_m3h: exaustao,
        ar_total_min_m3h: cat.ar_total_m3h_m2.map_or(0.0, |m| m * d.area_m2),
        alertas,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn escritorio() -> CategoriaUso {
        CategoriaUso {
            id: "escritorio".into(),
            nome: "Escritório".into(),
            fp_l_s_pessoa: vec![2.5, 3.1, 3.8],
            fa_l_s_m2: vec![0.3, 0.4, 0.5],
            ar_minimo_m3h_pessoa: Some(27.0),
            ..CategoriaUso::default()
        }
    }

    fn dados(pessoas: f64, area: f64) -> DadosAr<'static> {
        DadosAr {
            nome: "Sala",
            pessoas,
            area_m2: area,
            volume_m3: area * 3.0,
            digitado_m3h_pessoa: None,
            renovacao: true,
            exaustao: false,
            ez: 1.0,
        }
    }

    #[test]
    fn ez_divide_a_parcela_da_16401_3() {
        // 6 pessoas, 20 m², nível 1: 21 L/s; com Ez 0,7 → 30 L/s = 108 m³/h.
        let d = DadosAr {
            ez: 0.7,
            ..dados(6.0, 20.0)
        };
        let r = vazoes(&escritorio(), 1, &d);
        assert!((r.parcelas[0].m3h - 108.0).abs() < 1e-9);
        assert!(r.parcelas[0].descricao.contains("÷ Ez 0,7"));
        // Ez zero não quebra a conta: vale 1,0.
        let r = vazoes(
            &escritorio(),
            1,
            &DadosAr {
                ez: 0.0,
                ..dados(6.0, 20.0)
            },
        );
        assert!((r.parcelas[0].m3h - 75.6).abs() < 1e-9);
    }

    #[test]
    fn vale_o_maior_entre_as_regras() {
        // 6 pessoas, 20 m², nível 1: (15 + 6) L/s = 75,6 m³/h; mínimo por pessoa 162 m³/h
        let r = vazoes(&escritorio(), 1, &dados(6.0, 20.0));
        assert_eq!(r.parcelas.len(), 2);
        assert!((r.parcelas[0].m3h - 75.6).abs() < 1e-9);
        assert!((r.exigido_m3h - 162.0).abs() < 1e-9);
        assert_eq!(r.adotado_m3h, r.exigido_m3h);
        // nível 3: (6 × 3,8 + 20 × 0,5) × 3,6 = 118,08 m³/h
        let r3 = vazoes(&escritorio(), 3, &dados(6.0, 20.0));
        assert!((r3.parcelas[0].m3h - 118.08).abs() < 1e-9);
    }

    #[test]
    fn digitado_abaixo_da_norma_avisa() {
        let mut d = dados(6.0, 20.0);
        d.digitado_m3h_pessoa = Some(10.0);
        let r = vazoes(&escritorio(), 1, &d);
        assert!((r.adotado_m3h - 60.0).abs() < 1e-9);
        assert_eq!(r.alertas.len(), 1);
    }

    #[test]
    fn sem_renovacao_nao_ha_ar_externo_e_exaustao_sem_valor_avisa() {
        let mut d = dados(6.0, 20.0);
        d.renovacao = false;
        d.exaustao = true;
        let r = vazoes(&escritorio(), 1, &d);
        assert_eq!(r.adotado_m3h, 0.0);
        assert_eq!(r.alertas.len(), 1, "{:?}", r.alertas);
    }

    #[test]
    fn exaustao_pelo_maior() {
        let cat = CategoriaUso {
            exaustao_m3h_m2: Some(10.0),
            exaustao_renovacoes_h: Some(6.0),
            ..escritorio()
        };
        let mut d = dados(0.0, 10.0);
        d.exaustao = true;
        // 10 m² × 10 = 100; 30 m³ × 6 = 180
        assert!((vazoes(&cat, 1, &d).exaustao_m3h - 180.0).abs() < 1e-9);
    }
}
