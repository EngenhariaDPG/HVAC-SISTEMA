//! Seleção no cadastro do usuário (só o que ele pôs lá; o catálogo de fabricantes serve para copiar).
//!
//! - **Equipamento do ambiente**: sem escolha do usuário, o menor modelo de evaporadora que sozinho
//!   cobre a carga; se nenhum cobre, o maior modelo em quantas unidades forem precisas. Com escolha,
//!   o programa só confere: abaixo da carga é erro; folga acima de [`FOLGA_AVISO_PCT`] é aviso.
//! - **Terminal** (difusor, grelha, veneziana): o menor modelo do tipo com vazão nominal que cobre a
//!   vazão do terminal.
//! - **Ventilador, exaustor, veneziana de tomada**: vazão e pressão da rede.

use hvac_model::{Escolha, ItemCadastro, TipoItem};
use serde::Serialize;
use ts_rs::TS;

/// Folga acima da qual a escolha vira aviso de superdimensionamento (%).
pub const FOLGA_AVISO_PCT: f64 = 30.0;

/// O resultado de uma seleção.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
pub struct Selecao {
    /// O modelo (`None` = nada no cadastro serve).
    pub item: Option<ItemCadastro>,
    /// Quantidade de unidades.
    pub quantidade: u32,
    /// Necessário (kcal/h ou m³/h, conforme o caso).
    pub necessario: f64,
    /// Oferecido pelas unidades (mesma unidade).
    pub oferecido: f64,
    /// Folga (%).
    pub folga_pct: f64,
    /// Veio da sugestão automática (`false` = escolha do usuário).
    pub automatica: bool,
    /// Avisos e erros (o texto diz qual).
    pub alertas: Vec<String>,
}

impl Selecao {
    fn nova(
        item: Option<ItemCadastro>,
        quantidade: u32,
        necessario: f64,
        valor: impl Fn(&ItemCadastro) -> f64,
        automatica: bool,
    ) -> Self {
        let oferecido = item.as_ref().map_or(0.0, |i| valor(i) * quantidade as f64);
        Selecao {
            folga_pct: if necessario > 0.0 {
                (oferecido / necessario - 1.0) * 100.0
            } else {
                0.0
            },
            item,
            quantidade,
            necessario,
            oferecido,
            automatica,
            alertas: Vec::new(),
        }
    }
}

/// O menor item (por `valor`) do tipo que cobre `necessario`, ou o maior em várias unidades.
fn sugerir(
    cadastro: &[ItemCadastro],
    tipo: TipoItem,
    necessario: f64,
    valor: impl Fn(&ItemCadastro) -> f64 + Copy,
) -> Selecao {
    let mut opcoes: Vec<&ItemCadastro> = cadastro
        .iter()
        .filter(|i| i.tipo == tipo && valor(i) > 0.0)
        .collect();
    opcoes.sort_by(|a, b| valor(a).total_cmp(&valor(b)));
    if necessario <= 0.0 {
        return Selecao::nova(None, 0, necessario, valor, true);
    }
    if let Some(i) = opcoes.iter().find(|i| valor(i) >= necessario) {
        return Selecao::nova(Some((*i).clone()), 1, necessario, valor, true);
    }
    match opcoes.last() {
        Some(maior) => {
            let n = (necessario / valor(maior)).ceil() as u32;
            Selecao::nova(Some((*maior).clone()), n, necessario, valor, true)
        }
        None => {
            let mut s = Selecao::nova(None, 0, necessario, valor, true);
            s.alertas.push(
                format!(
                    "Nenhum modelo do tipo {tipo:?} no cadastro: cadastre os modelos do fabricante"
                )
                .to_lowercase(),
            );
            s
        }
    }
}

/// O equipamento de um ambiente com `carga_kcal_h`.
pub fn equipamento(
    nome: &str,
    carga_kcal_h: f64,
    cadastro: &[ItemCadastro],
    escolha: Option<&Escolha>,
) -> Selecao {
    let cap = |i: &ItemCadastro| i.capacidade_kcal_h;
    let Some(e) = escolha else {
        return sugerir(cadastro, TipoItem::Evaporadora, carga_kcal_h, cap);
    };
    let item = cadastro.iter().find(|i| i.id == e.item).cloned();
    let mut s = Selecao::nova(item, e.quantidade.max(1), carga_kcal_h, cap, false);
    match &s.item {
        None => s
            .alertas
            .push(format!("{nome}: o equipamento escolhido saiu do cadastro")),
        Some(_) if s.oferecido + 1e-6 < carga_kcal_h => s.alertas.push(format!(
            "{nome}: equipamento escolhido abaixo da carga ({:.0} de {:.0} kcal/h)",
            s.oferecido, carga_kcal_h
        )),
        Some(_) if s.folga_pct > FOLGA_AVISO_PCT => s.alertas.push(format!(
            "{nome}: folga de {:.0} % no equipamento escolhido",
            s.folga_pct
        )),
        _ => {}
    }
    s
}

/// Um terminal (difusor, grelha ou veneziana) para `vazao_m3h`; `escolhido` = id no cadastro.
pub fn terminal(
    tipo: TipoItem,
    vazao_m3h: f64,
    cadastro: &[ItemCadastro],
    escolhido: Option<u64>,
) -> Selecao {
    let vz = |i: &ItemCadastro| i.vazao_m3_h;
    match escolhido {
        None => sugerir(cadastro, tipo, vazao_m3h, vz),
        Some(id) => {
            let item = cadastro.iter().find(|i| i.id == id).cloned();
            let mut s = Selecao::nova(item, 1, vazao_m3h, vz, false);
            if s.item.is_some() && s.oferecido + 1e-6 < vazao_m3h {
                s.alertas.push(format!(
                    "terminal abaixo da vazão ({:.0} de {:.0} m³/h)",
                    s.oferecido, vazao_m3h
                ));
            }
            s
        }
    }
}

/// Ventilador ou exaustor para a vazão e a pressão (Pa) da rede: o menor que cobre as duas.
pub fn ventilador(
    tipo: TipoItem,
    vazao_m3h: f64,
    pressao_pa: f64,
    cadastro: &[ItemCadastro],
) -> Selecao {
    let mut opcoes: Vec<&ItemCadastro> = cadastro
        .iter()
        .filter(|i| i.tipo == tipo && i.vazao_m3_h >= vazao_m3h && i.pressao_pa >= pressao_pa)
        .collect();
    opcoes.sort_by(|a, b| {
        a.vazao_m3_h
            .total_cmp(&b.vazao_m3_h)
            .then(a.pressao_pa.total_cmp(&b.pressao_pa))
    });
    let mut s = Selecao::nova(
        opcoes.first().map(|i| (*i).clone()),
        1,
        vazao_m3h,
        |i| i.vazao_m3_h,
        true,
    );
    if s.item.is_none() && vazao_m3h > 0.0 {
        s.quantidade = 0;
        s.alertas.push(format!("nenhum modelo de {tipo:?} no cadastro cobre {vazao_m3h:.0} m³/h a {pressao_pa:.0} Pa").to_lowercase());
    }
    s
}

#[cfg(test)]
mod testes {
    use super::*;

    fn evap(id: u64, kcal: f64) -> ItemCadastro {
        ItemCadastro {
            id,
            tipo: TipoItem::Evaporadora,
            modelo: format!("E{id}"),
            capacidade_kcal_h: kcal,
            ..ItemCadastro::default()
        }
    }

    #[test]
    fn menor_que_cobre_ou_o_maior_repetido() {
        let c = vec![evap(1, 3024.0), evap(2, 9072.0), evap(3, 6048.0)];
        let s = equipamento("Sala", 5000.0, &c, None);
        assert_eq!(s.item.unwrap().id, 3);
        assert_eq!(s.quantidade, 1);
        let s = equipamento("Galpão", 20000.0, &c, None);
        assert_eq!((s.item.unwrap().id, s.quantidade), (2, 3));
        assert!(equipamento("X", 1000.0, &[], None).alertas.len() == 1);
    }

    #[test]
    fn escolha_do_usuario_e_conferida() {
        let c = vec![evap(1, 3024.0)];
        let baixo = equipamento(
            "Sala",
            5000.0,
            &c,
            Some(&Escolha {
                item: 1,
                quantidade: 1,
            }),
        );
        assert!(!baixo.automatica && baixo.alertas[0].contains("abaixo"));
        let folga = equipamento(
            "Sala",
            2000.0,
            &c,
            Some(&Escolha {
                item: 1,
                quantidade: 1,
            }),
        );
        assert!(folga.alertas[0].contains("folga"));
        let ok = equipamento(
            "Sala",
            5000.0,
            &c,
            Some(&Escolha {
                item: 1,
                quantidade: 2,
            }),
        );
        assert!(ok.alertas.is_empty());
    }

    #[test]
    fn terminal_e_ventilador() {
        let d = |id, v| ItemCadastro {
            id,
            tipo: TipoItem::Difusor,
            vazao_m3_h: v,
            ..ItemCadastro::default()
        };
        let c = vec![d(1, 200.0), d(2, 400.0)];
        assert_eq!(
            terminal(TipoItem::Difusor, 250.0, &c, None)
                .item
                .unwrap()
                .id,
            2
        );
        let v = ItemCadastro {
            id: 9,
            tipo: TipoItem::Ventilador,
            vazao_m3_h: 2000.0,
            pressao_pa: 150.0,
            ..ItemCadastro::default()
        };
        assert_eq!(
            ventilador(
                TipoItem::Ventilador,
                1500.0,
                120.0,
                std::slice::from_ref(&v)
            )
            .item
            .unwrap()
            .id,
            9
        );
        assert!(ventilador(TipoItem::Ventilador, 1500.0, 200.0, &[v])
            .item
            .is_none());
    }
}
