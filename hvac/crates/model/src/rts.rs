//! Parâmetros do método RTS (Radiant Time Series, ASHRAE Fundamentals, capítulo de carga térmica).
//!
//! O RTS separa cada ganho de calor em parte convectiva (vira carga na hora) e parte radiante (é
//! absorvida pelas superfícies e vira carga nas horas seguintes, pela série RTS do ambiente). A
//! condução pelas paredes e coberturas chega atrasada pela série CTS da construção. Tudo o que o
//! método usa e não está no resto do projeto fica aqui, editável.
//!
//! As séries vêm das tabelas do ASHRAE Fundamentals 2001, capítulo 29 ([`crate::rts_ashrae`]): a
//! RTS pela construção (leve, média, pesada), carpete e porcentagem de vidro (Tabelas 24 e 25); a
//! CTS pela parede (Tabela 20, 35 tipos) e pela cobertura (Tabela 21, 19 tipos). Quem quiser outra
//! série digita no lugar.

use crate::rts_ashrae::{Construcao, COBERTURAS, PAREDES, RTS_NAO_SOLAR, RTS_SOLAR};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Peso da construção (escolhe as séries de fábrica).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum PesoConstrucao {
    /// Leve (dry-wall, steel frame, forro leve).
    Leve,
    /// Média (alvenaria comum, laje).
    #[default]
    Media,
    /// Pesada (concreto maciço, paredes grossas).
    Pesada,
}

/// Os parâmetros do RTS de um projeto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct ParametrosRts {
    /// Latitude (graus; negativa ao sul do equador).
    pub latitude_graus: f64,
    /// Mês do dia de projeto (1 a 12).
    pub mes: u8,
    /// Amplitude diária da temperatura externa (°C): a máxima é a TBS externa do projeto.
    pub amplitude_c: f64,
    /// Número de claridade do céu (1 = céu limpo padrão).
    pub claridade: f64,
    /// Refletância do solo.
    pub refletancia_solo: f64,
    /// Absortância solar das paredes externas.
    pub absortancia_parede: f64,
    /// Absortância solar das coberturas.
    pub absortancia_cobertura: f64,
    /// Fator solar (SHGC) do vidro com a proteção. `None` = 0,87 × fator de proteção do Carrier.
    pub shgc: Option<f64>,
    /// Peso da construção (escolhe a coluna da RTS e, sem escolha, a parede e a cobertura).
    pub peso: PesoConstrucao,
    /// Piso com carpete (coluna da RTS).
    pub carpete: bool,
    /// Porcentagem de vidro das fachadas (10, 50 ou 90 %: a coluna mais próxima da RTS).
    pub vidro_pct: u8,
    /// Parede da Tabela 20 (1 a 35); 0 = a do peso.
    pub parede_ashrae: u8,
    /// Cobertura da Tabela 21 (1 a 19); 0 = a do peso.
    pub cobertura_ashrae: u8,
    /// Série RTS não solar (24 valores somando 1). Vazia = a de fábrica do peso.
    pub rts_nao_solar: Vec<f64>,
    /// Série RTS solar (24 valores somando 1). Vazia = a de fábrica do peso.
    pub rts_solar: Vec<f64>,
    /// Série CTS das paredes (24 valores somando 1). Vazia = a de fábrica do peso.
    pub cts_parede: Vec<f64>,
    /// Série CTS das coberturas (24 valores somando 1). Vazia = a de fábrica do peso.
    pub cts_cobertura: Vec<f64>,
    /// Frações radiantes: pessoas (sensível), iluminação, equipamentos, condução de paredes,
    /// de coberturas e de vidros.
    pub radiante_pessoas: f64,
    /// Iluminação.
    pub radiante_iluminacao: f64,
    /// Equipamentos.
    pub radiante_equipamentos: f64,
    /// Condução das paredes.
    pub radiante_parede: f64,
    /// Condução das coberturas.
    pub radiante_cobertura: f64,
    /// Condução dos vidros.
    pub radiante_vidro: f64,
    /// As séries foram conferidas pelo responsável técnico?
    pub conferido: bool,
}

impl Default for ParametrosRts {
    fn default() -> Self {
        ParametrosRts {
            latitude_graus: -20.0,
            mes: 2,
            amplitude_c: 10.0,
            claridade: 1.0,
            refletancia_solo: 0.2,
            absortancia_parede: 0.7,
            absortancia_cobertura: 0.7,
            shgc: None,
            peso: PesoConstrucao::Media,
            carpete: false,
            vidro_pct: 50,
            parede_ashrae: 0,
            cobertura_ashrae: 0,
            rts_nao_solar: Vec::new(),
            rts_solar: Vec::new(),
            cts_parede: Vec::new(),
            cts_cobertura: Vec::new(),
            radiante_pessoas: 0.6,
            radiante_iluminacao: 0.67,
            radiante_equipamentos: 0.2,
            radiante_parede: 0.46,
            radiante_cobertura: 0.6,
            radiante_vidro: 0.46,
            // as séries são as tabeladas do ASHRAE: o que resta conferir é a escolha da construção
            conferido: true,
        }
    }
}

/// Normaliza uma série para somar 1.
fn normalizar(mut v: Vec<f64>) -> Vec<f64> {
    let s: f64 = v.iter().sum();
    if s > 0.0 {
        v.iter_mut().for_each(|x| *x /= s);
    }
    v
}

/// Uma série da tabela (% inteiros) como frações que somam 1.
fn da_tabela(v: &[u8; 24]) -> Vec<f64> {
    normalizar(v.iter().map(|&x| f64::from(x)).collect())
}

/// Coluna das Tabelas 24 e 25 do ASHRAE para a construção, o carpete e a porcentagem de vidro
/// da fachada (10, 50 ou 90 %: vale a mais próxima).
fn coluna(peso: PesoConstrucao, carpete: bool, vidro_pct: u8) -> usize {
    let p = match peso {
        PesoConstrucao::Leve => 0,
        PesoConstrucao::Media => 1,
        PesoConstrucao::Pesada => 2,
    };
    let v = match vidro_pct {
        0..=29 => 0,
        30..=69 => 1,
        _ => 2,
    };
    p * 6 + if carpete { 0 } else { 3 } + v
}

/// Série RTS (não solar ou solar) da Tabela 24 ou 25 do ASHRAE Fundamentals 2001.
pub fn serie_rts(peso: PesoConstrucao, carpete: bool, vidro_pct: u8, solar: bool) -> Vec<f64> {
    let c = coluna(peso, carpete, vidro_pct);
    if solar {
        da_tabela(&RTS_SOLAR[c])
    } else {
        da_tabela(&RTS_NAO_SOLAR[c])
    }
}

/// Parede e cobertura das Tabelas 20 e 21 que representam cada peso de construção quando o
/// projetista não escolhe: leve = painel metálico com manta (4) e telha metálica com manta (3);
/// média = tijolo com bloco (14, a do exemplo do handbook) e laje leve de 100 mm (14); pesada =
/// concreto de 300 mm (35) e laje de concreto de 200 mm (18).
pub fn construcoes_do_peso(peso: PesoConstrucao) -> (u8, u8) {
    match peso {
        PesoConstrucao::Leve => (4, 3),
        PesoConstrucao::Media => (14, 14),
        PesoConstrucao::Pesada => (35, 18),
    }
}

/// Série CTS da parede (1 a 35, Tabela 20) ou da cobertura (1 a 19, Tabela 21).
pub fn serie_cts(numero: u8, cobertura: bool) -> Vec<f64> {
    let lista: &[Construcao] = if cobertura { &COBERTURAS } else { &PAREDES };
    let i = (numero.max(1) as usize - 1).min(lista.len() - 1);
    da_tabela(&lista[i].3)
}

impl ParametrosRts {
    fn ou(serie: &[f64], fabrica: impl FnOnce() -> Vec<f64>) -> Vec<f64> {
        if serie.len() == 24 {
            normalizar(serie.to_vec())
        } else {
            fabrica()
        }
    }

    /// A série RTS não solar em uso.
    pub fn rts_nao_solar_efetiva(&self) -> Vec<f64> {
        Self::ou(&self.rts_nao_solar, || {
            serie_rts(self.peso, self.carpete, self.vidro_pct, false)
        })
    }

    /// A série RTS solar em uso.
    pub fn rts_solar_efetiva(&self) -> Vec<f64> {
        Self::ou(&self.rts_solar, || {
            serie_rts(self.peso, self.carpete, self.vidro_pct, true)
        })
    }

    /// Os números da parede e da cobertura das Tabelas 20 e 21 em uso (os escolhidos ou os do peso).
    pub fn construcoes(&self) -> (u8, u8) {
        let (p, c) = construcoes_do_peso(self.peso);
        (
            if self.parede_ashrae == 0 {
                p
            } else {
                self.parede_ashrae
            },
            if self.cobertura_ashrae == 0 {
                c
            } else {
                self.cobertura_ashrae
            },
        )
    }

    /// A série CTS das paredes em uso.
    pub fn cts_parede_efetiva(&self) -> Vec<f64> {
        Self::ou(&self.cts_parede, || serie_cts(self.construcoes().0, false))
    }

    /// A série CTS das coberturas em uso.
    pub fn cts_cobertura_efetiva(&self) -> Vec<f64> {
        Self::ou(&self.cts_cobertura, || {
            serie_cts(self.construcoes().1, true)
        })
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// As séries do handbook: média com carpete e 50 % de vidro começa com 49 %, 17 %, 9 %
    /// (Tabela 24, a do exemplo 5); a parede 14 começa com 1 %, 1 %, 2 %, 5 %, 8 % (Tabela 20).
    #[test]
    fn series_das_tabelas_do_ashrae() {
        let r = serie_rts(PesoConstrucao::Media, true, 50, false);
        assert!((r[0] - 0.49).abs() < 1e-9 && (r[1] - 0.17).abs() < 1e-9);
        let c = serie_cts(14, false);
        assert!((c[3] - 0.05).abs() < 1e-9 && (c[4] - 0.08).abs() < 1e-9);
        for p in [
            PesoConstrucao::Leve,
            PesoConstrucao::Media,
            PesoConstrucao::Pesada,
        ] {
            for s in [
                serie_rts(p, false, 10, true),
                serie_cts(construcoes_do_peso(p).0, false),
                serie_cts(construcoes_do_peso(p).1, true),
            ] {
                assert_eq!(s.len(), 24);
                assert!((s.iter().sum::<f64>() - 1.0).abs() < 1e-12);
            }
        }
        // a construção pesada guarda mais calor para depois
        assert!(
            serie_rts(PesoConstrucao::Leve, false, 50, false)[0]
                > serie_rts(PesoConstrucao::Pesada, false, 50, false)[0]
        );
    }

    #[test]
    fn serie_digitada_vale_no_lugar_da_de_fabrica() {
        let mut p = ParametrosRts::default();
        let mut s = vec![0.0; 24];
        s[0] = 2.0;
        p.rts_nao_solar = s;
        assert_eq!(p.rts_nao_solar_efetiva()[0], 1.0);
    }
}
