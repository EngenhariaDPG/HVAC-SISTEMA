//! Biblioteca normativa do Eng HVAC.
//!
//! Os dados ficam em `hvac/dados/normas.json`, embutido no programa na compilação: para mudar uma
//! regra de fábrica, edite o JSON (não o código). O usuário edita as regras de cada projeto na tela
//! "Projeto e normas"; o projeto guarda a sua cópia ([`hvac_model::Projeto::categorias`]).
//!
//! Este crate só **guarda e entrega** as regras. Quem aplica as regras a um ambiente é o
//! `hvac-air` (vazões) e o `hvac-calc` (lista de não conformidades).

pub mod clima;
pub mod conforto;

use hvac_model::CategoriaUso;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;
use ts_rs::TS;

/// O JSON da biblioteca, embutido.
const NORMAS_JSON: &str = include_str!("../../../dados/normas.json");

/// Uma norma do quadro de normas (vai para o memorial).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
pub struct Norma {
    /// Identificador ("nbr16401-3").
    pub id: String,
    /// Código ("ABNT NBR 16401-3").
    pub codigo: String,
    /// Título.
    pub titulo: String,
    /// O que o programa usa dela.
    pub uso: String,
}

/// A biblioteca inteira.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
pub struct Biblioteca {
    /// Quadro de normas.
    pub normas: Vec<Norma>,
    /// Exigências por tipo de uso.
    pub categorias: Vec<CategoriaUso>,
}

/// A biblioteca de fábrica (lida uma vez).
///
/// # Panics
/// Se o JSON embutido estiver quebrado: é erro de quem editou o arquivo, e o teste
/// [`testes::biblioteca_le`] pega antes de chegar ao usuário.
pub fn biblioteca() -> &'static Biblioteca {
    static B: OnceLock<Biblioteca> = OnceLock::new();
    B.get_or_init(|| serde_json::from_str(NORMAS_JSON).expect("hvac/dados/normas.json inválido"))
}

/// Cópia das categorias de fábrica, para um projeto novo.
pub fn categorias_padrao() -> Vec<CategoriaUso> {
    biblioteca().categorias.clone()
}

/// A norma com este id.
pub fn norma(id: &str) -> Option<&'static Norma> {
    biblioteca().normas.iter().find(|n| n.id == id)
}

/// Tipo de uso sugerido pelo nome do ambiente (o usuário confere na grade de ambientes).
pub fn tipo_pelo_nome(nome: &str) -> &'static str {
    let n = nome.to_uppercase();
    let regras: &[(&[&str], &str)] = &[
        (&["CIRURGIA"], "sala_cirurgia"),
        (&["RECUPERA", "PREPARO"], "recuperacao"),
        (&["EXPURGO", "SUJA"], "expurgo"),
        (&["LIMPA", "ESTERIL"], "area_limpa"),
        (&["CONSULT"], "consultorio"),
        (
            &["ALMOX", "DEPÓSITO", "DEPOSITO", "ARQUIVO"],
            "almoxarifado",
        ),
        (&["SANIT", "WC", "BANHEIRO", "VESTI"], "sanitario"),
        (&["COZINHA", "COPA"], "cozinha"),
        (&["REUNI"], "reuniao"),
        (&["CIRCULA", "CORREDOR", "HALL"], "circulacao"),
        (&["CPD", "SERVIDOR", "RACK"], "cpd"),
        (&["AULA"], "sala_aula"),
        (
            &[
                "LAB", "MICRO", "ANÁLISE", "ANALISE", "CLIVAGEM", "PCR", "CULTURA",
            ],
            "laboratorio",
        ),
    ];
    regras
        .iter()
        .find(|(chaves, _)| chaves.iter().any(|c| n.contains(c)))
        .map_or("escritorio", |(_, t)| t)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn biblioteca_le() {
        let b = biblioteca();
        assert!(b.normas.len() >= 10);
        assert!(b.categorias.iter().any(|c| c.id == "escritorio"));
        assert!(norma("nbr16401-3").is_some());
    }

    #[test]
    fn ids_unicos_e_niveis_completos() {
        let b = biblioteca();
        let mut ids: Vec<&str> = b.categorias.iter().map(|c| c.id.as_str()).collect();
        ids.sort();
        let n = ids.len();
        ids.dedup();
        assert_eq!(ids.len(), n, "id de categoria repetido");
        for c in &b.categorias {
            // Fp e Fa vêm vazios ou com os três níveis, nunca pela metade
            assert!(matches!(c.fp_l_s_pessoa.len(), 0 | 3), "{}", c.id);
            assert!(matches!(c.fa_l_s_m2.len(), 0 | 3), "{}", c.id);
            assert!(!c.fonte.is_empty(), "{} sem fonte", c.id);
        }
    }

    /// Só vem conferido o que foi transcrito do texto da norma (NBR 16401-3:2008, Tabelas 1 e 5,
    /// do PDF fornecido pelo responsável técnico); o resto espera a conferência dele.
    #[test]
    fn so_o_transcrito_da_norma_vem_conferido() {
        for c in &biblioteca().categorias {
            if c.conferido {
                assert!(c.fonte.contains("NBR 16401-3:2008, Tabela 1"), "{}", c.id);
            }
        }
        let escritorio = biblioteca()
            .categorias
            .iter()
            .find(|c| c.id == "escritorio")
            .unwrap();
        assert_eq!(
            (escritorio.fp_l_s_pessoa[0], escritorio.fa_l_s_m2[0]),
            (2.5, 0.3)
        );
        assert_eq!(escritorio.filtragem, "F5");
    }
    #[test]
    fn tipo_de_uso_pelo_nome() {
        assert_eq!(tipo_pelo_nome("Sala de Cirurgia 1"), "sala_cirurgia");
        assert_eq!(tipo_pelo_nome("ALMOXARIFADO 2"), "almoxarifado");
        assert_eq!(tipo_pelo_nome("Microbiologia"), "laboratorio");
        assert_eq!(tipo_pelo_nome("Diretoria"), "escritorio");
    }
}
