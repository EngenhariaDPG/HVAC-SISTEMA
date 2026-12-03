//! Sistemas centrais do Eng HVAC.
//!
//! - [`vrf`]: taxa de combinação, capacidade da condensadora contra o pico simultâneo dos
//!   ambientes atendidos, diâmetros e derivações de cada trecho pela tabela do fabricante,
//!   limites de comprimento e desnível e a carga adicional de fluido;
//! - [`agua`]: vazões de água, diâmetro de cada trecho (aço, limites de velocidade e de perda),
//!   altura manométrica da bomba pelo caminho mais desfavorável, chiller e torre.
//!
//! As redes são árvores de trechos ([`arvore`]); a carga de cada ambiente vem do cálculo do
//! projeto ([`CargaAmbiente`]), com as 24 horas, para somar hora a hora.

pub mod agua;
pub mod arvore;
pub mod vrf;

pub use agua::{calcular_agua, ResultadoAgua};
pub use vrf::{calcular_vrf, ResultadoVrf};

use hvac_model::{Cadastro, ItemCadastro};

/// A carga de um ambiente vinda do cálculo do projeto.
#[derive(Debug, Clone, Copy)]
pub struct CargaAmbiente<'a> {
    /// Id do ambiente.
    pub id: u64,
    /// Nome (alertas e memorial).
    pub nome: &'a str,
    /// Carga total hora a hora (kcal/h), 24 valores.
    pub horaria: &'a [f64],
}

impl CargaAmbiente<'_> {
    /// O pico do ambiente (kcal/h).
    pub fn pico(&self) -> f64 {
        self.horaria.iter().copied().fold(0.0, f64::max)
    }
}

/// Pico simultâneo de um conjunto de ambientes: a maior soma hora a hora. Devolve
/// (índice da hora, kcal/h); cada ambiente conta uma vez mesmo que apareça repetido.
pub fn simultaneo(cargas: &[CargaAmbiente], ids: &[u64]) -> (usize, f64) {
    let mut ids = ids.to_vec();
    ids.sort_unstable();
    ids.dedup();
    let mut soma = [0.0; 24];
    for c in cargas.iter().filter(|c| ids.contains(&c.id)) {
        soma.iter_mut().zip(c.horaria).for_each(|(s, v)| *s += v);
    }
    soma.iter()
        .enumerate()
        .fold((0, 0.0), |m, (i, v)| if *v > m.1 { (i, *v) } else { m })
}

/// O item do cadastro com esse id, se existir.
pub(crate) fn item(cad: &Cadastro, id: Option<u64>) -> Option<&ItemCadastro> {
    id.and_then(|id| cad.itens.iter().find(|i| i.id == id))
}

/// Nome de exibição do item ("Fabricante Modelo").
pub(crate) fn nome_item(i: &ItemCadastro) -> String {
    format!("{} {}", i.fabricante, i.modelo).trim().to_string()
}

/// Número com vírgula e as casas pedidas (texto dos alertas).
pub(crate) fn br(v: f64, casas: usize) -> String {
    format!("{v:.casas$}").replace('.', ",")
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn simultaneo_soma_hora_a_hora_sem_repetir() {
        let a = [100.0; 24];
        let mut b = [0.0; 24];
        b[5] = 50.0;
        let cargas = [
            CargaAmbiente {
                id: 1,
                nome: "A",
                horaria: &a,
            },
            CargaAmbiente {
                id: 2,
                nome: "B",
                horaria: &b,
            },
        ];
        assert_eq!(simultaneo(&cargas, &[1, 2, 2]), (5, 150.0));
        assert_eq!(cargas[1].pico(), 50.0);
    }
}
