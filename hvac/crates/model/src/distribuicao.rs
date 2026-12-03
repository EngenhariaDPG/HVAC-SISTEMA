//! Como o ar é insuflado e retirado do ambiente: dá a eficiência de distribuição `Ez`
//! da NBR 16401-3:2008 (Tabela 2).
//!
//! A vazão de ar externo na zona de respiração (`Pz·Fp + Az·Fa`) é dividida por `Ez`:
//! com `Ez < 1` parte do ar insuflado "curto-circuita" para o retorno sem ventilar quem está
//! no ambiente, e é preciso insuflar mais ar externo para compensar.
//!
//! Os valores são os da tabela da norma; o padrão é o caso mais comum dos projetos de conforto
//! (ar frio insuflado pelo forro), com `Ez = 1,0`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// A configuração de insuflamento e retorno do ambiente (linhas da Tabela 2 da NBR 16401-3).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum DistribuicaoAr {
    /// Insuflamento de ar frio pelo forro.
    #[default]
    FrioPeloForro,
    /// Insuflamento de ar quente pelo forro, com retorno pelo piso.
    QuenteForroRetornoPiso,
    /// Ar quente pelo forro, 8 °C ou mais acima do ambiente, retorno pelo forro.
    QuenteForroRetornoForro,
    /// Ar quente pelo forro, menos de 8 °C acima, com jato a 0,8 m/s chegando a 1,4 m do piso.
    QuenteForroJatoAtePiso,
    /// Ar frio pelo piso, retorno pelo forro, jato de baixa velocidade (mistura).
    FrioPisoRetornoForro,
    /// Ar frio pelo piso, retorno pelo forro, por deslocamento (estratificação).
    FrioPisoDeslocamento,
    /// Ar quente pelo piso com retorno pelo piso.
    QuentePisoRetornoPiso,
    /// Ar quente pelo piso com retorno pelo forro.
    QuentePisoRetornoForro,
    /// Ar de reposição tomado no lado oposto ao da exaustão/retorno.
    ReposicaoOposta,
    /// Ar de reposição tomado perto da exaustão/retorno.
    ReposicaoPertoDoRetorno,
}

impl DistribuicaoAr {
    /// Todas as opções, na ordem da tabela (para a lista da tela).
    pub const TODAS: [DistribuicaoAr; 10] = [
        DistribuicaoAr::FrioPeloForro,
        DistribuicaoAr::QuenteForroRetornoPiso,
        DistribuicaoAr::QuenteForroRetornoForro,
        DistribuicaoAr::QuenteForroJatoAtePiso,
        DistribuicaoAr::FrioPisoRetornoForro,
        DistribuicaoAr::FrioPisoDeslocamento,
        DistribuicaoAr::QuentePisoRetornoPiso,
        DistribuicaoAr::QuentePisoRetornoForro,
        DistribuicaoAr::ReposicaoOposta,
        DistribuicaoAr::ReposicaoPertoDoRetorno,
    ];

    /// A eficiência de distribuição `Ez` (NBR 16401-3:2008, Tabela 2).
    pub fn ez(self) -> f64 {
        use DistribuicaoAr::*;
        match self {
            FrioPeloForro => 1.0,
            QuenteForroRetornoPiso => 1.0,
            QuenteForroRetornoForro => 0.8,
            QuenteForroJatoAtePiso => 1.0,
            FrioPisoRetornoForro => 1.0,
            FrioPisoDeslocamento => 1.2,
            QuentePisoRetornoPiso => 1.0,
            QuentePisoRetornoForro => 0.7,
            ReposicaoOposta => 0.8,
            ReposicaoPertoDoRetorno => 0.5,
        }
    }

    /// Texto da opção (tela e memorial).
    pub fn descricao(self) -> &'static str {
        use DistribuicaoAr::*;
        match self {
            FrioPeloForro => "Ar frio insuflado pelo forro",
            QuenteForroRetornoPiso => "Ar quente pelo forro, retorno pelo piso",
            QuenteForroRetornoForro => "Ar quente pelo forro (≥ 8 °C acima), retorno pelo forro",
            QuenteForroJatoAtePiso => "Ar quente pelo forro (< 8 °C acima), jato até 1,4 m do piso",
            FrioPisoRetornoForro => "Ar frio pelo piso, retorno pelo forro (mistura)",
            FrioPisoDeslocamento => "Ar frio pelo piso, retorno pelo forro (deslocamento)",
            QuentePisoRetornoPiso => "Ar quente pelo piso, retorno pelo piso",
            QuentePisoRetornoForro => "Ar quente pelo piso, retorno pelo forro",
            ReposicaoOposta => "Reposição no lado oposto ao da exaustão/retorno",
            ReposicaoPertoDoRetorno => "Reposição perto da exaustão/retorno",
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn valores_da_tabela_2() {
        // O padrão é o caso comum de conforto e não muda a vazão.
        assert_eq!(DistribuicaoAr::default().ez(), 1.0);
        assert_eq!(DistribuicaoAr::FrioPisoDeslocamento.ez(), 1.2);
        assert_eq!(DistribuicaoAr::QuentePisoRetornoForro.ez(), 0.7);
        assert_eq!(DistribuicaoAr::ReposicaoPertoDoRetorno.ez(), 0.5);
        // Toda opção tem texto e Ez entre 0,5 e 1,2.
        for d in DistribuicaoAr::TODAS {
            assert!(!d.descricao().is_empty());
            assert!((0.5..=1.2).contains(&d.ez()));
        }
    }
}
