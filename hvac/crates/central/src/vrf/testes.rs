//! Testes do VRF com uma rede pequena e números fáceis de conferir à mão.

use super::*;
use hvac_model::{ItemCadastro, RamoVrf};

/// Cadastro: condensadora de 30 000 kcal/h com três faixas e evaporadora de 9 000 kcal/h.
fn cadastro() -> Cadastro {
    let faixa = |ate: f64, liq: &str, gas: &str, der: &str, g: f64| FaixaVrf {
        ate_kcal_h: ate,
        liquido: liq.into(),
        gas: gas.into(),
        derivacao: der.into(),
        carga_g_m: g,
    };
    let cond = ItemCadastro {
        id: 1,
        tipo: TipoItem::CondensadoraVrf,
        fabricante: "X".into(),
        modelo: "C30".into(),
        capacidade_kcal_h: 30000.0,
        vrf: DadosVrf {
            maior_max_m: 50.0,
            apos_primeira_max_m: 40.0,
            faixas: vec![
                faixa(10000.0, "1/4\"", "1/2\"", "Y1", 22.0),
                faixa(20000.0, "3/8\"", "5/8\"", "Y2", 54.0),
                faixa(40000.0, "1/2\"", "7/8\"", "Y3", 110.0),
            ],
            ..DadosVrf::default()
        },
        ..ItemCadastro::default()
    };
    let evap = ItemCadastro {
        id: 2,
        tipo: TipoItem::Evaporadora,
        capacidade_kcal_h: 9000.0,
        ..ItemCadastro::default()
    };
    Cadastro {
        itens: vec![cond, evap],
        ..Cadastro::default()
    }
}

fn ramo(id: u32, pai: u32, m: f64, amb: Option<u64>) -> RamoVrf {
    RamoVrf {
        id,
        pai,
        comprimento_m: m,
        ambiente: amb,
        evaporadora: amb.map(|_| 2),
        quantidade: 1,
    }
}

/// Principal 1 (20 m) → nó com 2 (10 m, amb 10) e 3 (5 m) → nó com 4 (8 m, amb 11) e 5 (12 m, amb 12).
fn sistema() -> SistemaVrf {
    SistemaVrf {
        nome: "VRF-01".into(),
        condensadora: Some(1),
        ramos: vec![
            ramo(1, 0, 20.0, None),
            ramo(2, 1, 10.0, Some(10)),
            ramo(3, 1, 5.0, None),
            ramo(4, 3, 8.0, Some(11)),
            ramo(5, 3, 12.0, Some(12)),
        ],
        ..SistemaVrf::default()
    }
}

#[test]
fn diametros_derivacoes_comprimentos_e_carga() {
    let h = [8000.0; 24];
    let cargas: Vec<CargaAmbiente> = [10, 11, 12]
        .iter()
        .map(|&id| CargaAmbiente {
            id,
            nome: "Sala",
            horaria: &h,
        })
        .collect();
    let r = calcular_vrf(&sistema(), &cadastro(), &cargas);
    assert!(r.alertas.is_empty(), "{:?}", r.alertas);
    // Taxa: 27 000 / 30 000 = 90 %.
    assert!((r.taxa_pct - 90.0).abs() < 1e-9);
    // Principal pela condensadora (30 000 → faixa 3); trecho 3 leva 18 000 (faixa 2); pontas 9 000 (faixa 1).
    let t = |id: u32| r.trechos.iter().find(|t| t.id == id).unwrap();
    assert_eq!(t(1).liquido, "1/2\"");
    assert_eq!(t(3).capacidade_kcal_h, 18000.0);
    assert_eq!(t(3).gas, "5/8\"");
    assert_eq!(t(5).liquido, "1/4\"");
    // Duas derivações: após 1 (27 000 → Y3) e após 3 (18 000 → Y2).
    assert_eq!(r.derivacoes.len(), 2);
    assert_eq!(r.derivacoes[0].modelo, "Y3");
    assert_eq!(r.derivacoes[1].modelo, "Y2");
    // Comprimentos: total 55; maior 20 + 5 + 12 = 37; após a 1ª derivação 17.
    assert_eq!(r.total_m, 55.0);
    assert_eq!(r.maior_m, 37.0);
    assert_eq!(r.apos_primeira_m, 17.0);
    // Carga: 20 × 0,110 + 5 × 0,054 + (10 + 8 + 12) × 0,022 = 3,13 kg.
    assert!((r.carga_adicional_kg - 3.13).abs() < 1e-9);
    // Pico simultâneo 24 000 kcal/h.
    assert_eq!(r.simultanea_kcal_h, 24000.0);
}

#[test]
fn avisa_capacidade_taxa_e_limites() {
    let h = [12000.0; 24];
    let cargas: Vec<CargaAmbiente> = [10, 11, 12]
        .iter()
        .map(|&id| CargaAmbiente {
            id,
            nome: "Sala",
            horaria: &h,
        })
        .collect();
    let mut s = sistema();
    s.ramos[0].comprimento_m = 40.0; // maior real 57 m > 50 m
    let r = calcular_vrf(&s, &cadastro(), &cargas);
    let tem = |t: &str| r.alertas.iter().any(|a| a.contains(t));
    assert!(tem("pico simultâneo"), "{:?}", r.alertas); // 36 000 > 30 000
    assert!(tem("não cobrem o pico do ambiente")); // 12 000 > 9 000
    assert!(tem("maior comprimento real"));
    // Sem condensadora: alerta e nada quebra.
    let r = calcular_vrf(
        &SistemaVrf {
            condensadora: None,
            ..sistema()
        },
        &cadastro(),
        &cargas,
    );
    assert!(r
        .alertas
        .iter()
        .any(|a| a.contains("escolha a condensadora")));
}
