//! Comandos dos sistemas centrais: VRF e água gelada (cálculo em `hvac-central`).
//!
//! Mesmo jeito das escadas e coifas: "Salvar" cria quando o id é 0 e substitui quando já
//! existe; tudo passa pelo desfazer.

use crate::comandos_especiais::salvar;
use crate::{Hvac, Painel};
use eng_plataforma::comando::Registro;
use hvac_model::{SistemaAguaGelada, SistemaVrf};

/// Registra os comandos deste arquivo no módulo `hvac`.
pub fn registrar(r: &mut Registro<Hvac>, modulo: &'static str) {
    r.registrar::<HvacSalvarVrf>(modulo)
        .registrar::<HvacExcluirVrf>(modulo)
        .registrar::<HvacSalvarAguaGelada>(modulo)
        .registrar::<HvacExcluirAguaGelada>(modulo);
}

comando!(
    /// Cria (id 0) ou altera um sistema VRF.
    HvacSalvarVrf, "hvac_salvar_vrf", Painel, {
        /// O sistema.
        sistema: SistemaVrf,
    }, |s, h| h.alterar(&format!("Salvar {}", s.sistema.nome), |p| {
        let id = p.novo_id();
        salvar(&mut p.vrf, s.sistema, |x| &mut x.id, || id)
    })
);
comando!(
    /// Exclui um sistema VRF.
    HvacExcluirVrf, "hvac_excluir_vrf", Painel, {
        /// Id.
        id: u64,
    }, |s, h| h.alterar("Excluir sistema VRF", |p| {
        p.vrf.retain(|x| x.id != s.id);
        Ok(())
    })
);
comando!(
    /// Cria (id 0) ou altera um sistema de água gelada.
    HvacSalvarAguaGelada, "hvac_salvar_agua_gelada", Painel, {
        /// O sistema.
        sistema: SistemaAguaGelada,
    }, |s, h| h.alterar(&format!("Salvar {}", s.sistema.nome), |p| {
        let id = p.novo_id();
        salvar(&mut p.agua_gelada, s.sistema, |x| &mut x.id, || id)
    })
);
comando!(
    /// Exclui um sistema de água gelada.
    HvacExcluirAguaGelada, "hvac_excluir_agua_gelada", Painel, {
        /// Id.
        id: u64,
    }, |s, h| h.alterar("Excluir sistema de água gelada", |p| {
        p.agua_gelada.retain(|x| x.id != s.id);
        Ok(())
    })
);
