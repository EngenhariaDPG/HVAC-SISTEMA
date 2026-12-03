//! Testes do memorial e da tabela CSV.

use super::*;
use hvac_model::{Ambiente, Ponto};

fn exemplo() -> (Projeto, ResultadoProjeto) {
    let mut p = Projeto {
        categorias: hvac_norms::categorias_padrao(),
        ..Projeto::default()
    };
    p.obra.obra = "Obra <teste> & cia".into();
    let pt = |x, y| Ponto { x, y };
    let mut a = Ambiente {
        id: p.novo_id(),
        nome: "Sala; 1".into(),
        contorno: vec![pt(0.0, 0.0), pt(4.0, 0.0), pt(4.0, 4.0), pt(0.0, 4.0)],
        ..Ambiente::default()
    };
    a.pessoas.quantidade = 3.0;
    a.ajustar_paredes();
    p.ambientes.push(a);
    let r = hvac_calc::calcular(&p, &hvac_model::Cadastro::default());
    (p, r)
}

#[test]
fn memorial_tem_as_secoes_e_escapa_o_texto() {
    let (p, r) = exemplo();
    let h = memorial(&p, &r);
    assert!(h.contains("Obra &lt;teste&gt; &amp; cia"));
    for s in [
        "Sumário",
        "Objetivo",
        "Normas e referências",
        "Premissas de projeto",
        "Metodologia",
        "Cálculo por ambiente",
        "Sala; 1",
        "VENTILAÇÃO",
        "Q = n × perfil × calor total por pessoa",
        "3 × 1,00 × ",
        "Responsável técnico",
        "Processo psicrométrico",
        "<svg",
    ] {
        assert!(h.contains(s), "falta {s}");
    }
    assert!(!h.contains("<teste>"));
}

#[test]
fn memorial_com_rede_tem_trechos_e_material() {
    let (mut p, _) = exemplo();
    let id = p.novo_id();
    let t = p.novo_id();
    p.redes.push(hvac_model::Rede {
        id,
        nome: "Renovação 1".into(),
        tipo: hvac_model::TipoRede::ArExterno,
        trechos: vec![hvac_model::Trecho {
            id: t,
            nome: "T1".into(),
            vazao_m3h: Some(500.0),
            altura_cm: 20.0,
            comprimento_m: 6.0,
            ..Default::default()
        }],
        ..Default::default()
    });
    let r = hvac_calc::calcular(&p, &hvac_model::Cadastro::default());
    let h = memorial(&p, &r);
    for s in ["Redes de dutos", "Renovação 1", "T1", "Chapa galvanizada"] {
        assert!(h.contains(s), "falta {s}");
    }
}

#[test]
fn memorial_com_simulacao() {
    let (mut p, r) = exemplo();
    assert!(!memorial(&p, &r).contains("EnergyPlus"));
    let id = p.ambientes[0].id;
    p.simulacao.data_ultima = "21/11/2026 10:00".into();
    p.simulacao.ultima.push(hvac_model::PicoSimulado {
        ambiente: id,
        pico_kcal_h: 900.0,
        hora: 15,
        programa_kcal_h: 1000.0,
        anual_kwh: None,
    });
    let h = memorial(&p, &r);
    for s in [
        "Conferência por simulação",
        "21/11/2026",
        "-10,0%",
        "Sala; 1",
    ] {
        assert!(h.contains(s), "falta {s}");
    }
}

#[test]
fn memorial_com_escada_e_coifa() {
    let (mut p, _) = exemplo();
    p.escadas.push(hvac_model::Escada {
        id: 50,
        ..Default::default()
    });
    p.coifas.push(hvac_model::Coifa {
        id: 51,
        ambiente: Some(p.ambientes[0].id),
        ..Default::default()
    });
    let r = hvac_calc::calcular(&p, &hvac_model::Cadastro::default());
    let h = memorial(&p, &r);
    for s in [
        "Pressurização de escadas de segurança",
        "NBR 14880",
        "Exaustão de cozinhas profissionais",
        "parede, médio",
        "Q = 0,827 × 0,050",
    ] {
        assert!(h.contains(s), "falta {s}");
    }
}

#[test]
fn csv_uma_linha_por_ambiente() {
    let (p, r) = exemplo();
    let c = resumo_csv(&p, &r);
    assert_eq!(c.lines().count(), 2);
    // o ponto e vírgula do nome não quebra as colunas
    assert_eq!(c.lines().nth(1).unwrap().split(';').count(), 11);
    assert!(c.contains("16,00"));
}

/// O quadro de normas só traz as que o projeto usa: sem rede, sem escada e sem coifa, não cita a
/// NBR 16255, a 14880 nem a 14518.
#[test]
fn normas_so_as_usadas() {
    let (p, r) = exemplo();
    let h = memorial(&p, &r);
    assert!(h.contains("ABNT NBR 16401-1") && h.contains("ABNT NBR 16401-2"));
    for n in ["NBR 16255", "NBR 14880", "NBR 14518", "ISO 14644"] {
        assert!(!h.contains(n), "não devia citar {n}");
    }
}

/// Com `HVAC_MEMORIAL_EXEMPLO=<arquivo.html>`, grava o memorial de um projeto de exemplo para
/// ver a diagramação (não é conferência; sem a variável, não faz nada).
#[test]
fn grava_exemplo_para_ver() {
    let Ok(saida) = std::env::var("HVAC_MEMORIAL_EXEMPLO") else {
        return;
    };
    let (mut p, _) = exemplo();
    p.obra.obra = "Clínica Exemplo".into();
    p.obra.cliente = "Cliente Exemplo Ltda.".into();
    p.obra.responsavel = "Eng. Fulano de Tal".into();
    p.obra.crea = "MG-000000/D".into();
    p.obra.art = "MG2026000000".into();
    p.obra.revisao = "00".into();
    p.local = hvac_norms::clima::local_do_municipio("Juiz de Fora", "MG").unwrap();
    p.obra.cidade = "Juiz de Fora".into();
    p.obra.uf = "MG".into();
    let bh = hvac_norms::clima::dados()
        .cidades
        .iter()
        .find(|c| c.nome == "Belo Horizonte")
        .unwrap();
    hvac_norms::clima::aplicar(bh, 1.0, &mut p.clima);
    let a = &mut p.ambientes[0];
    a.paredes[0].tipo = hvac_model::TipoParede::Externa;
    a.paredes[1].tipo = hvac_model::TipoParede::Externa;
    a.aberturas.push(hvac_model::Abertura {
        id: 99,
        parede: 1,
        posicao_m: 1.0,
        largura_m: 1.5,
        altura_m: 1.2,
        peitoril_m: 1.0,
        ..Default::default()
    });
    a.iluminacao.w_m2 = 12.0;
    p.folhas.empresa = "DPG Engenharia Mecânica".into();
    let r = hvac_calc::calcular(&p, &hvac_model::Cadastro::default());
    // um arquivo por tema: <saida>-moderno.html, -classico.html, -corporativo.html
    for (nome, tema) in [
        ("moderno", hvac_model::TemaMemorial::Moderno),
        ("classico", hvac_model::TemaMemorial::Classico),
        ("corporativo", hvac_model::TemaMemorial::Corporativo),
    ] {
        p.memorial.tema = tema;
        std::fs::write(format!("{saida}-{nome}.html"), memorial(&p, &r)).unwrap();
    }
}

/// Os pontos da carta: a mistura fica entre o externo e o interno.
#[test]
fn carta_tem_a_mistura_entre_externo_e_interno() {
    let (p, r) = exemplo();
    let v = super::carta::pontos(&p, &r);
    let (e, i, m) = (&v[0], &v[1], v.iter().find(|x| x.letra == "M").unwrap());
    assert!(m.tbs > i.tbs.min(e.tbs) && m.tbs < i.tbs.max(e.tbs));
    assert!(super::carta::svg(&p, &r).contains("<polyline"));
}

#[test]
fn memorial_com_vrf_e_agua_gelada() {
    // Um sistema de cada, sem equipamentos escolhidos: as seções entram com as pendências.
    let (mut p, _) = exemplo();
    let amb = p.ambientes[0].id;
    p.vrf.push(hvac_model::SistemaVrf {
        id: 1,
        nome: "VRF-01".into(),
        ramos: vec![hvac_model::RamoVrf {
            id: 1,
            comprimento_m: 12.0,
            ambiente: Some(amb),
            quantidade: 1,
            ..Default::default()
        }],
        ..Default::default()
    });
    p.agua_gelada.push(hvac_model::SistemaAguaGelada {
        id: 2,
        nome: "AG-01".into(),
        trechos: vec![hvac_model::TrechoAgua {
            id: 1,
            comprimento_m: 20.0,
            ambiente: Some(amb),
            ..Default::default()
        }],
        ..Default::default()
    });
    let r = hvac_calc::calcular(&p, &hvac_model::Cadastro::default());
    let h = memorial(&p, &r);
    for s in [
        "Sistemas VRF",
        "VRF-01",
        "taxa de",
        "Água gelada",
        "AG-01",
        "DN ",
        "escolha o chiller",
    ] {
        assert!(h.contains(s), "falta {s}");
    }
    // A vazão de água sem fancoil vem da carga do ambiente (kcal/h ÷ 5000).
    let pico = r.ambientes[0].carga.as_ref().unwrap().pico.total_kcal_h;
    assert!((r.agua_gelada[0].vazao_m3h - pico / 5000.0).abs() < 1e-9);
}
