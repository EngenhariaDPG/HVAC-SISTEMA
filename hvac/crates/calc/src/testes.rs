//! Testes do cálculo do projeto: um ambiente desenhado e um por áreas manuais.

use super::*;
use hvac_model::{Abertura, Cadastro, Parede, Ponto, TipoParede};

fn projeto() -> Projeto {
    Projeto {
        categorias: hvac_norms::categorias_padrao(),
        ..Projeto::default()
    }
}

fn sala(p: &mut Projeto) -> Ambiente {
    let pt = |x, y| Ponto { x, y };
    let mut a = Ambiente {
        id: p.novo_id(),
        nome: "Escritório 1".into(),
        tipo_uso: "escritorio".into(),
        contorno: vec![pt(0.0, 0.0), pt(5.0, 0.0), pt(5.0, 4.0), pt(0.0, 4.0)],
        ..Ambiente::default()
    };
    a.ajustar_paredes();
    a.paredes[2] = Parede {
        tipo: TipoParede::Externa,
        u: None,
    };
    a.aberturas.push(Abertura {
        id: 99,
        parede: 2,
        largura_m: 2.0,
        altura_m: 1.2,
        peitoril_m: 1.0,
        ..Abertura::default()
    });
    a.pessoas.quantidade = 4.0;
    a
}

#[test]
fn ambiente_desenhado_tem_carga_e_ar_externo() {
    let mut p = projeto();
    let a = sala(&mut p);
    p.ambientes.push(a);
    let r = calcular(&p, &Cadastro::default());
    let ra = &r.ambientes[0];
    let c = ra.carga.as_ref().unwrap();
    // norte com vidro: o componente aparece e tem valor
    let norte = c
        .componentes
        .iter()
        .find(|c| c.nome == "NORTE (VIDROS)")
        .unwrap();
    assert!(norte.maximo() > 0.0);
    // ar externo: o maior entre NBR 16401-3 (4 × 2,5 + 20 × 0,3 = 16 L/s = 57,6) e 4 × 27 = 108
    assert!((ra.ar.adotado_m3h - 108.0).abs() < 1e-9);
    assert!(r.simultaneo.tr > 0.0 && (r.soma_picos_tr - r.simultaneo.tr).abs() < 1e-9);
    assert!(ra.m2_por_tr.unwrap() > 0.0);
    // só o aviso de regra não conferida
    assert!(
        r.alertas.iter().all(|a| a.gravidade == Gravidade::Aviso),
        "{:?}",
        r.alertas
    );
}

#[test]
fn nao_climatizado_nao_tem_carga_e_tipo_inexistente_e_erro() {
    let mut p = projeto();
    let mut a = sala(&mut p);
    a.classificacao.climatizacao = false;
    a.tipo_uso = "nao_existe".into();
    p.ambientes.push(a);
    let r = calcular(&p, &Cadastro::default());
    assert!(r.ambientes[0].carga.is_none());
    assert!(r
        .alertas
        .iter()
        .any(|a| a.gravidade == Gravidade::Erro && a.mensagem.contains("nao_existe")));
    assert_eq!(r.simultaneo.tr, 0.0);
}

#[test]
fn simultaneo_nunca_passa_da_soma_dos_picos() {
    let mut p = projeto();
    for i in 0..3 {
        let mut a = sala(&mut p);
        a.nome = format!("Sala {i}");
        // cada sala com a janela numa parede diferente, para os picos caírem em horas diferentes
        a.paredes = vec![Parede::default(); 4];
        a.paredes[i] = Parede {
            tipo: TipoParede::Externa,
            u: None,
        };
        a.aberturas[0].parede = i as u32;
        p.ambientes.push(a);
    }
    let r = calcular(&p, &Cadastro::default());
    assert!(r.simultaneo.tr <= r.soma_picos_tr + 1e-9);
}

#[test]
fn rts_troca_so_o_metodo() {
    let mut p = projeto();
    let a = sala(&mut p);
    p.ambientes.push(a);
    let carrier = calcular(&p, &Cadastro::default());
    p.metodo = hvac_model::MetodoCarga::Rts;
    let rts = calcular(&p, &Cadastro::default());
    let (c, r) = (
        carrier.ambientes[0].carga.as_ref().unwrap(),
        rts.ambientes[0].carga.as_ref().unwrap(),
    );
    assert_ne!(c.total, r.total);
    assert!(r.pico.tr > 0.0);
    // com as séries tabeladas do ASHRAE (padrão), o RTS não pede conferência; com conferido
    // desmarcado, pede
    assert!(!rts.alertas.iter().any(|a| a.mensagem.starts_with("RTS")));
    p.rts.conferido = false;
    let rts = calcular(&p, &Cadastro::default());
    assert!(rts.alertas.iter().any(|a| a.mensagem.starts_with("RTS")));
}
