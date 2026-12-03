//! Depois da carga: seleção no cadastro, linha frigorígena e dreno, redes de dutos.

use crate::{Alerta, Gravidade, ResultadoAmbiente};
use hvac_ducts::ResultadoRede;
use hvac_model::{Cadastro, Projeto, TipoItem, TipoRede};
use hvac_select::Selecao;
use serde::Serialize;
use std::collections::HashMap;
use ts_rs::TS;

/// Um terminal com o modelo selecionado.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
pub struct TerminalSelecionado {
    /// Rede.
    pub rede: u64,
    /// Trecho.
    pub trecho: u64,
    /// Terminal.
    pub terminal: u64,
    /// Vazão do terminal (m³/h).
    pub vazao_m3h: f64,
    /// A seleção.
    pub selecao: Selecao,
}

/// O ventilador (ou exaustor, ou veneziana de tomada) de uma rede.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
pub struct VentiladorSelecionado {
    /// Rede.
    pub rede: u64,
    /// Tipo procurado no cadastro.
    pub tipo: TipoItem,
    /// A seleção.
    pub selecao: Selecao,
}

fn alertar(alertas: &mut Vec<Alerta>, ambiente: Option<u64>, mensagens: &[String]) {
    for m in mensagens {
        // abaixo da carga ou da vazão é erro; folga ou cadastro vazio é aviso
        let gravidade = if m.contains("abaixo") || m.contains("saiu do cadastro") {
            Gravidade::Erro
        } else {
            Gravidade::Aviso
        };
        alertas.push(Alerta {
            gravidade,
            ambiente,
            mensagem: m.clone(),
        });
    }
}

/// Equipamento, linha frigorígena e dreno de cada ambiente climatizado.
pub fn selecionar(
    p: &Projeto,
    cad: &Cadastro,
    ambientes: &mut [ResultadoAmbiente],
    alertas: &mut Vec<Alerta>,
) {
    // Ambientes atendidos por VRF ou água gelada: a unidade interna é a da rede central
    // (tela VRF e água gelada), não a sugestão de split individual.
    let centrais: Vec<u64> = p
        .vrf
        .iter()
        .flat_map(|s| s.ramos.iter().filter_map(|r| r.ambiente))
        .chain(
            p.agua_gelada
                .iter()
                .flat_map(|s| s.trechos.iter().filter_map(|t| t.ambiente)),
        )
        .collect();
    for (a, r) in p.ambientes.iter().zip(ambientes.iter_mut()) {
        let Some(c) = &r.carga else { continue };
        if centrais.contains(&a.id) {
            continue;
        }
        let s = hvac_select::equipamento(
            &a.nome,
            c.pico.total_kcal_h,
            &cad.itens,
            a.equipamento.as_ref(),
        );
        // cadastro vazio vira um aviso só, no fim (não um por ambiente)
        if !cad.itens.is_empty() {
            alertar(alertas, Some(a.id), &s.alertas);
        }
        if let Some(item) = &s.item {
            let inst = hvac_refrig::instalacao(&a.nome, item, s.quantidade, &a.frigorigena);
            if a.frigorigena.comprimento() > 0.0
                || !inst
                    .alertas
                    .iter()
                    .any(|m| m.contains("comprimento da linha"))
            {
                alertar(alertas, Some(a.id), &inst.alertas);
            }
            r.instalacao = Some(inst);
        }
        r.equipamento = Some(s);
    }
    if cad.itens.iter().all(|i| i.tipo != TipoItem::Evaporadora)
        && ambientes.iter().any(|r| r.carga.is_some())
    {
        alertas.push(Alerta {
            gravidade: Gravidade::Aviso,
            ambiente: None,
            mensagem: "Cadastro sem evaporadoras: cadastre os modelos (tela Cadastro) para o programa selecionar os equipamentos".into(),
        });
    }
}

/// A vazão que cada tipo de rede leva a cada ambiente (m³/h).
fn alvos(tipo: TipoRede, ambientes: &[ResultadoAmbiente]) -> HashMap<u64, f64> {
    ambientes
        .iter()
        .map(|r| {
            let insu = r
                .carga
                .as_ref()
                .map_or(0.0, |c| c.pico.insuflamento_max_m3h);
            let v = match tipo {
                TipoRede::Insuflamento => insu,
                TipoRede::Retorno => (insu - r.ar.adotado_m3h).max(0.0),
                TipoRede::ArExterno => r.ar.adotado_m3h,
                TipoRede::Exaustao => r.ar.exaustao_m3h,
            };
            (r.id, v)
        })
        .collect()
}

/// O que a ponta de cada tipo de rede procura no cadastro.
fn tipo_terminal(t: TipoRede) -> TipoItem {
    match t {
        TipoRede::Insuflamento | TipoRede::ArExterno => TipoItem::Difusor,
        TipoRede::Retorno | TipoRede::Exaustao => TipoItem::Grelha,
    }
}

/// Redes de dutos, terminais e ventiladores.
pub fn redes(
    p: &Projeto,
    cad: &Cadastro,
    ambientes: &[ResultadoAmbiente],
    alertas: &mut Vec<Alerta>,
) -> (
    Vec<ResultadoRede>,
    Vec<TerminalSelecionado>,
    Vec<VentiladorSelecionado>,
) {
    let (mut redes, mut terminais, mut ventiladores) = (Vec::new(), Vec::new(), Vec::new());
    for rede in &p.redes {
        let alvo = alvos(rede.tipo, ambientes);
        let r = hvac_ducts::calcular(rede, &|a| alvo.get(&a).copied().unwrap_or(0.0));
        alertar(alertas, None, &r.alertas);
        for (t, rt) in rede.trechos.iter().zip(&r.trechos) {
            for (term, v) in t.terminais.iter().zip(&rt.vazao_terminais_m3h) {
                let s = hvac_select::terminal(tipo_terminal(rede.tipo), *v, &cad.itens, term.item);
                terminais.push(TerminalSelecionado {
                    rede: rede.id,
                    trecho: t.id,
                    terminal: term.id,
                    vazao_m3h: *v,
                    selecao: s,
                });
            }
        }
        let tipos: &[TipoItem] = match rede.tipo {
            TipoRede::ArExterno => &[TipoItem::Ventilador, TipoItem::Veneziana],
            TipoRede::Exaustao => &[TipoItem::Exaustor],
            _ => &[],
        };
        for tipo in tipos {
            let s = match tipo {
                TipoItem::Veneziana => {
                    hvac_select::terminal(*tipo, r.vazao_total_m3h, &cad.itens, None)
                }
                _ => hvac_select::ventilador(*tipo, r.vazao_total_m3h, r.pressao_pa, &cad.itens),
            };
            ventiladores.push(VentiladorSelecionado {
                rede: rede.id,
                tipo: *tipo,
                selecao: s,
            });
        }
        redes.push(r);
    }
    (redes, terminais, ventiladores)
}
