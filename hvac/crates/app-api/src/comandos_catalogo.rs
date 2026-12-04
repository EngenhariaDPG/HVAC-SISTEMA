//! Comandos do catálogo de fabricantes: procurar e copiar modelos para o cadastro do usuário.
//!
//! O catálogo é só de leitura (vem com o programa); copiar cria itens novos no cadastro, com a
//! origem anotada. Um modelo que já está no cadastro (mesmo tipo, fabricante e modelo) não é
//! copiado de novo, para não duplicar nem apagar o que o usuário corrigiu.

use crate::Hvac;
use eng_plataforma::comando::Registro;
use eng_plataforma::erro::Erro;
use hvac_catalogo::{FiltroCatalogo, ResultadoCatalogo};
use hvac_model::Cadastro;

/// Registra os comandos deste arquivo no módulo `hvac`.
pub fn registrar(r: &mut Registro<Hvac>, modulo: &'static str) {
    r.registrar::<HvacCatalogo>(modulo)
        .registrar::<HvacImportarCatalogo>(modulo);
}

/// Copia os itens do catálogo com estas chaves para o cadastro; devolve quantos entraram.
pub fn importar(c: &mut Cadastro, chaves: &[String]) -> usize {
    let mut novos = 0;
    for origem in hvac_catalogo::por_chaves(chaves) {
        let ja_tem = c.itens.iter().any(|i| {
            i.tipo == origem.item.tipo
                && i.fabricante.eq_ignore_ascii_case(&origem.item.fabricante)
                && i.modelo.eq_ignore_ascii_case(&origem.item.modelo)
        });
        if ja_tem {
            continue;
        }
        c.proximo_id = c.proximo_id.max(1);
        let mut item = origem.item.clone();
        item.id = c.proximo_id;
        c.proximo_id += 1;
        c.itens.push(item);
        novos += 1;
    }
    novos
}

comando!(
    /// Procura no catálogo de fabricantes (texto, fabricante, categoria e faixa de capacidade).
    HvacCatalogo, "hvac_catalogo", ResultadoCatalogo, {
        /// O filtro da tela.
        filtro: FiltroCatalogo,
    }, |s, h| Ok(hvac_catalogo::buscar(&s.filtro))
);
comando!(
    /// Copia modelos do catálogo para o cadastro do usuário (os que já estão lá ficam como estão).
    HvacImportarCatalogo, "hvac_importar_catalogo", Cadastro, {
        /// Chaves dos itens do catálogo (`ItemCatalogo::chave`).
        chaves: Vec<String>,
    }, |s, h| h.alterar_cadastro(|c| {
        if importar(c, &s.chaves) == 0 && !s.chaves.is_empty() {
            return Err(Erro::Regra("Esses modelos já estão no seu cadastro".into()));
        }
        Ok(())
    })
);
