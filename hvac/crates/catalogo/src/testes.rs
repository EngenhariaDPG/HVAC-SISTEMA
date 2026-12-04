//! Testes do catálogo: os arquivos leem, os números batem com os documentos de origem e a busca
//! filtra como a tela espera.

use super::*;

/// Todos os JSON embutidos leem e têm modelos.
#[test]
fn catalogo_le() {
    let c = catalogo();
    assert_eq!(c.fontes.len(), ARQUIVOS.len());
    assert!(c.itens.len() > 1500, "itens: {}", c.itens.len());
    for i in &c.itens {
        assert!(!i.item.modelo.is_empty(), "{}", i.chave);
        assert!(i.item.capacidade_kcal_h > 0.0, "{}", i.chave);
        assert!(
            i.item.origem.starts_with("Catálogo Eng HVAC"),
            "{}",
            i.chave
        );
        assert_eq!(i.item.id, 0, "o id só nasce no cadastro");
    }
}

/// Cada arquivo de `hvac/dados/catalogo/` está na lista `ARQUIVOS` (senão não entra no programa).
#[test]
fn todos_os_arquivos_embutidos() {
    let pasta = concat!(env!("CARGO_MANIFEST_DIR"), "/../../dados/catalogo");
    let mut no_disco: Vec<String> = std::fs::read_dir(pasta)
        .expect("pasta do catálogo")
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".json"))
        .collect();
    no_disco.sort();
    let mut na_lista: Vec<String> = ARQUIVOS.iter().map(|(n, _)| n.to_string()).collect();
    na_lista.sort();
    assert_eq!(no_disco, na_lista);
}

/// As chaves são únicas (a importação usa a chave).
#[test]
fn chaves_unicas() {
    let c = catalogo();
    let mut chaves: Vec<&str> = c.itens.iter().map(|i| i.chave.as_str()).collect();
    chaves.sort();
    let antes = chaves.len();
    chaves.dedup();
    assert_eq!(antes, chaves.len());
}

/// Midea V8 380 V 8 HP: 25,2 kW e 4,79 kW de entrada (manual de projeto, "1. Especificações"),
/// conexões 1/2" e 1"; a tabela de tubulação vem da Tabela 3-4.6.
#[test]
fn midea_v8_bate_com_o_manual() {
    let i = por_chaves(&["midea-v8/VRF V8 380 V/MV8-252WV2GN1M".into()]);
    let it = &i.first().expect("MV8-252 no catálogo").item;
    assert_eq!(it.tipo, TipoItem::CondensadoraVrf);
    assert_eq!(it.capacidade_kcal_h, (25.2_f64 * 860.0).round());
    assert_eq!(it.potencia_w, 4790.0);
    assert!(it.tubo_liquido.contains("1/2"), "{}", it.tubo_liquido);
    assert!(it.tubo_succao.contains("(1)"), "{}", it.tubo_succao);
    assert_eq!(it.vrf.total_max_m, 1100.0);
    assert_eq!(it.vrf.desnivel_max_m, 110.0);
    assert_eq!(it.vrf.faixas.len(), 12);
    // primeira faixa: índice < 168 (16,8 kW) → 5/8" e 3/8", junta FQZHN-01D, 57 g/m
    let f0 = &it.vrf.faixas[0];
    assert!(f0.gas.contains("5/8") && f0.liquido.contains("3/8"));
    assert_eq!(f0.derivacao, "FQZHN-01D");
    assert_eq!(f0.carga_g_m, 57.0);
    assert!((f0.ate_kcal_h - 16.8 * 860.0).abs() < 1.0);
}

/// Mini VRF: os limites mudam com o tamanho (Tabela 3-3.2 do Mini V6 Dura).
#[test]
fn mini_vrf_limites_por_tamanho() {
    let c = catalogo();
    let achar = |m: &str| &c.itens.iter().find(|i| i.item.modelo == m).expect(m).item;
    assert_eq!(achar("MDV-V8W/DHN1(D)").vrf.total_max_m, 70.0);
    assert_eq!(achar("MDV-V12W/DHN1(D)").vrf.total_max_m, 90.0);
    assert_eq!(achar("MDV-V18W/DHN1(D)").vrf.total_max_m, 130.0);
}

/// LG Multi V 5 PRO II 380 V 8 HP: 22,4 kW, 5,1 kW, 3/8" e 3/4" (PDB, "1. Specifications").
#[test]
fn lg_bate_com_o_pdb() {
    let c = catalogo();
    let it = &c
        .itens
        .iter()
        .find(|i| i.item.modelo == "ARUN081LLS5")
        .expect("ARUN081LLS5")
        .item;
    assert_eq!(it.fabricante, "LG");
    assert_eq!(it.capacidade_kcal_h, (22.4_f64 * 860.0).round());
    assert_eq!(it.potencia_w, 5100.0);
    assert!(it.tubo_liquido.contains("3/8") && it.tubo_succao.contains("3/4"));
}

/// Chiller Carrier 30RSB045: 142,8 kW, 46,3 kW, 6,14 l/s e 15,1 kPa (catálogo técnico, Tabela 1).
#[test]
fn chiller_30rsb_bate_com_o_catalogo() {
    let c = catalogo();
    let it = &c
        .itens
        .iter()
        .find(|i| i.item.modelo == "30RSB045")
        .expect("30RSB045")
        .item;
    assert_eq!(it.tipo, TipoItem::Chiller);
    assert_eq!(it.potencia_w, 46300.0);
    assert!((it.vazao_agua_m3h - 6.14 * 3.6).abs() < 0.01);
    assert_eq!(it.perda_agua_kpa, 15.1);
}

/// A tabela do Inmetro traz as marcas pedidas, com os splits como evaporadora (conjunto).
#[test]
fn inmetro_tem_as_marcas_principais() {
    let r = buscar(&FiltroCatalogo::default());
    for m in [
        "Carrier", "Daikin", "Elgin", "Fujitsu", "Gree", "Hitachi", "LG", "Midea", "Samsung",
    ] {
        assert!(r.fabricantes.iter().any(|f| f == m), "falta {m}");
    }
    let split = buscar(&FiltroCatalogo {
        fabricante: "Samsung".into(),
        categoria: "Split hi-wall".into(),
        ..Default::default()
    });
    assert!(split.total > 10);
    assert!(split
        .itens
        .iter()
        .all(|i| i.item.tipo == TipoItem::Evaporadora));
    assert!(split.itens[0].item.observacao.contains("registro Inmetro"));
}

/// A busca combina texto (todas as palavras), fabricante, categoria, faixa de capacidade e limite.
#[test]
fn busca_filtra() {
    let r = buscar(&FiltroCatalogo {
        texto: "v8 380".into(),
        capacidade_min: 30.0 * 860.0,
        capacidade_max: 60.0 * 860.0,
        limite: 3,
        ..Default::default()
    });
    assert!(r.total >= 5, "total {}", r.total);
    assert_eq!(r.itens.len(), 3);
    for i in &r.itens {
        assert!(i.linha.contains("V8 380"));
        assert!(
            i.item.capacidade_kcal_h >= 30.0 * 860.0 && i.item.capacidade_kcal_h <= 60.0 * 860.0
        );
    }
    assert!(buscar(&FiltroCatalogo {
        texto: "nao-existe-xyz".into(),
        ..Default::default()
    })
    .itens
    .is_empty());
}

/// Busca um item pelo modelo exato (o primeiro, se houver mais de uma linha com o mesmo código).
fn achar(modelo: &str) -> &'static ItemCadastro {
    &catalogo()
        .itens
        .iter()
        .find(|i| i.item.modelo == modelo)
        .unwrap_or_else(|| panic!("{modelo} não está no catálogo"))
        .item
}

/// Samsung DVM S2 (TDB América Latina) 8 HP: 22,4 kW, 4,28 kW, 3/8" e 3/4", limites do TDB.
#[test]
fn samsung_bate_com_o_tdb() {
    let it = achar("AM080CXVAFH/AZ");
    assert_eq!(it.capacidade_kcal_h, (22.4_f64 * 860.0).round());
    assert_eq!(it.potencia_w, 4280.0);
    assert!(it.tubo_liquido.contains("9,52") && it.tubo_succao.contains("19,05"));
    assert_eq!(it.vrf.total_max_m, 1000.0);
    assert_eq!(it.vrf.maior_max_m, 200.0);
    assert_eq!(it.vrf.desnivel_internas_max_m, 50.0);
}

/// Daikin: VRV FIT 12 HP (transcrito) e VRV 6 8 HP (lido), e uma unidade interna conferida pela classe.
#[test]
fn daikin_bate_com_os_catalogos() {
    let fit = achar("RMXYQ12AYL");
    assert_eq!(fit.capacidade_kcal_h, (33.5_f64 * 860.0).round());
    assert!(fit.tubo_liquido.contains("12,7") && fit.tubo_succao.contains("25,4"));
    assert_eq!(fit.vrf.maior_max_m, 120.0);
    let vrv6 = achar("RXYQ8BRYM/BTL");
    assert_eq!(vrv6.potencia_w, 4260.0);
    assert_eq!(vrv6.vrf.desnivel_max_m, 110.0);
    let ui = achar("FXSQ100PAVE");
    assert_eq!(ui.tipo, TipoItem::Evaporadora);
    assert_eq!(ui.capacidade_kcal_h, (11.2_f64 * 860.0).round());
}

/// Mitsubishi City Multi (catálogo brasileiro): PUHY-P200TKA 22,4 kW e 5,19 kW.
#[test]
fn mitsubishi_bate_com_o_catalogo() {
    let it = achar("PUHY-P200TKA");
    assert_eq!(it.fabricante, "Mitsubishi Electric");
    assert_eq!(it.potencia_w, 5190.0);
}

/// Fujitsu AIRSTAGE V-III 8 HP (catálogo europeu): 22,4 kW, 5,58 kW, 3/8" e 5/8"; avisa que é 50 Hz.
#[test]
fn fujitsu_bate_com_o_catalogo() {
    let it = achar("AJY072HALAH");
    assert_eq!(it.potencia_w, 5580.0);
    assert!(it.tubo_liquido.contains("9,52") && it.tubo_succao.contains("15,88"));
    assert!(it.observacao.contains("50 Hz"));
}

/// Fancoil Carrier 42BDA01: 4.309 W e 0,7 m³/h de água; unidade interna Midea com conexões separadas.
#[test]
fn fancoil_e_unidade_interna() {
    let fc = achar("42BDA01");
    assert_eq!(fc.tipo, TipoItem::Fancoil);
    assert_eq!(fc.capacidade_kcal_h, (4.309_f64 * 860.0).round());
    assert_eq!(fc.vazao_agua_m3h, 0.7);
    let ui = achar("MI2-56T2DHN1(A)");
    assert_eq!(ui.tubo_liquido, "Ø9,53 (3/8)");
    assert_eq!(ui.tubo_succao, "Ø15,9 (5/8)");
}

/// Split cassete Carrier 40KVQD24: diâmetros e limites da linha vindos do manual (o Inmetro não traz).
#[test]
fn split_carrier_ganha_a_linha_do_manual() {
    let r = buscar(&FiltroCatalogo {
        texto: "40KVQD24C5".into(),
        ..Default::default()
    });
    let it = &r.itens.first().expect("40KVQD24C5").item;
    assert_eq!(it.tubo_liquido, "Ø6,35 (1/4)");
    assert_eq!(it.tubo_succao, "Ø15,87 (5/8)");
    assert_eq!(it.comprimento_max_m, 30.0);
    assert_eq!(it.desnivel_max_m, 20.0);
}
