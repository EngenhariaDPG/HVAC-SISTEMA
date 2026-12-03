//! Comandos dos sistemas especiais: escadas pressurizadas (NBR 14880) e coifas (NBR 14518).
//!
//! "Salvar" cria quando o id é 0 e substitui quando já existe; tudo passa pelo desfazer.

use crate::{Hvac, Painel};
use eng_plataforma::comando::Registro;
use eng_plataforma::erro::Erro;
use hvac_model::{Coifa, Escada};

/// Registra os comandos deste arquivo no módulo `hvac`.
pub fn registrar(r: &mut Registro<Hvac>, modulo: &'static str) {
    r.registrar::<HvacSalvarEscada>(modulo)
        .registrar::<HvacExcluirEscada>(modulo)
        .registrar::<HvacSalvarCoifa>(modulo)
        .registrar::<HvacExcluirCoifa>(modulo);
}

/// Põe `novo` na lista: com id 0 ganha id e entra no fim; com id, substitui o que tem o mesmo id.
pub(crate) fn salvar<T>(
    lista: &mut Vec<T>,
    mut novo: T,
    id: impl Fn(&mut T) -> &mut u64,
    proximo: impl FnOnce() -> u64,
) -> Result<(), Erro> {
    if *id(&mut novo) == 0 {
        *id(&mut novo) = proximo();
        lista.push(novo);
        return Ok(());
    }
    let alvo = *id(&mut novo);
    let i = lista
        .iter_mut()
        .position(|x| *id(x) == alvo)
        .ok_or_else(|| Erro::NaoEncontrado("item".into()))?;
    lista[i] = novo;
    Ok(())
}

comando!(
    /// Cria (id 0) ou altera uma escada pressurizada.
    HvacSalvarEscada, "hvac_salvar_escada", Painel, {
        /// A escada.
        escada: Escada,
    }, |s, h| h.alterar(&format!("Salvar {}", s.escada.nome), |p| {
        let id = p.novo_id();
        salvar(&mut p.escadas, s.escada, |e| &mut e.id, || id)
    })
);
comando!(
    /// Exclui uma escada.
    HvacExcluirEscada, "hvac_excluir_escada", Painel, {
        /// Id.
        id: u64,
    }, |s, h| h.alterar("Excluir escada", |p| {
        p.escadas.retain(|e| e.id != s.id);
        Ok(())
    })
);
comando!(
    /// Cria (id 0) ou altera uma coifa.
    HvacSalvarCoifa, "hvac_salvar_coifa", Painel, {
        /// A coifa.
        coifa: Coifa,
    }, |s, h| h.alterar(&format!("Salvar {}", s.coifa.nome), |p| {
        let id = p.novo_id();
        salvar(&mut p.coifas, s.coifa, |c| &mut c.id, || id)
    })
);
comando!(
    /// Exclui uma coifa.
    HvacExcluirCoifa, "hvac_excluir_coifa", Painel, {
        /// Id.
        id: u64,
    }, |s, h| h.alterar("Excluir coifa", |p| {
        p.coifas.retain(|c| c.id != s.id);
        Ok(())
    })
);
