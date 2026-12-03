//! Testes da água gelada: escoamento conferido à mão e uma rede de três fancoils.

use super::*;
use hvac_model::ItemCadastro;

#[test]
fn escoamento_confere_com_a_conta_manual() {
    // 10 m³/h em DN 50 (52,5 mm): v = 1,283 m/s; Re ≈ 51 000; f ≈ 0,0225 → ≈ 350 Pa/m.
    let (v, j) = escoamento(10.0, 52.5, 0.045e-3);
    assert!((v - 1.283).abs() < 0.005, "{v}");
    assert!((330.0..380.0).contains(&j), "{j}");
    assert_eq!(escoamento(0.0, 52.5, 0.045e-3), (0.0, 0.0));
}

fn cadastro() -> Cadastro {
    let it = |id, tipo, cap: f64, vazao: f64, perda: f64, altura: f64| ItemCadastro {
        id,
        tipo,
        capacidade_kcal_h: cap,
        vazao_agua_m3h: vazao,
        perda_agua_kpa: perda,
        altura_mca: altura,
        ..ItemCadastro::default()
    };
    Cadastro {
        itens: vec![
            it(1, TipoItem::Chiller, 30000.0, 0.0, 50.0, 0.0),
            // Sem vazão de catálogo: 10 000 / (1000 × 5) = 2 m³/h.
            it(2, TipoItem::Fancoil, 10000.0, 0.0, 20.0, 0.0),
            it(3, TipoItem::Bomba, 0.0, 6.0, 0.0, 100.0),
        ],
        ..Cadastro::default()
    }
}

fn sistema() -> SistemaAguaGelada {
    let t = |id, pai, m: f64, amb: Option<u64>| TrechoAgua {
        id,
        pai,
        comprimento_m: m,
        ambiente: amb,
        fancoil: amb.map(|_| 2),
        ..TrechoAgua::default()
    };
    SistemaAguaGelada {
        nome: "AG-01".into(),
        chiller: Some(1),
        bomba: Some(3),
        trechos: vec![
            t(1, 0, 30.0, None),
            t(2, 1, 10.0, Some(10)),
            t(3, 1, 20.0, Some(11)),
            t(4, 1, 5.0, Some(12)),
        ],
        ..SistemaAguaGelada::default()
    }
}

#[test]
fn rede_de_tres_fancoils() {
    let h = [9000.0; 24];
    let cargas: Vec<CargaAmbiente> = [10, 11, 12]
        .iter()
        .map(|&id| CargaAmbiente {
            id,
            nome: "Sala",
            horaria: &h,
        })
        .collect();
    let r = calcular_agua(&sistema(), &cadastro(), &cargas);
    assert!(r.alertas.is_empty(), "{:?}", r.alertas);
    assert!((r.vazao_m3h - 6.0).abs() < 1e-9);
    // Todo trecho escolhido respeita os limites, e o principal é maior que os ramais.
    for t in &r.trechos {
        assert!(t.velocidade_m_s <= 2.4 && t.perda_pa_m <= 400.0, "{t:?}");
    }
    assert!(r.trechos[0].dn > r.trechos[1].dn);
    // O caminho crítico é o ramal mais longo (20 m) e a altura fecha com a soma.
    assert_eq!(r.ponta_critica, 3);
    let soma = r.trechos[0].perda_kpa + r.trechos[2].perda_kpa + 20.0 + 50.0;
    assert!((r.perda_caminho_kpa - soma).abs() < 1e-9);
    assert!((r.altura_mca - soma * 1.15 / 9.80665).abs() < 1e-9);
    assert_eq!(r.simultanea_kcal_h, 27000.0);
}

#[test]
fn avisa_torre_chiller_e_bomba() {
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
    s.condensacao_agua = true;
    let mut cad = cadastro();
    cad.itens[2].altura_mca = 1.0;
    let r = calcular_agua(&s, &cad, &cargas);
    let tem = |t: &str| r.alertas.iter().any(|a| a.contains(t));
    assert!(tem("não cobre o pico simultâneo"), "{:?}", r.alertas); // 36 000 > 30 000
    assert!(tem("a bomba"));
    assert!(tem("sem torre"));
    assert_eq!(r.rejeicao_kcal_h, 37500.0);
}

#[test]
fn rede_em_pvc() {
    let h = [9000.0; 24];
    let cargas: Vec<CargaAmbiente> = [10, 11, 12]
        .iter()
        .map(|&id| CargaAmbiente {
            id,
            nome: "Sala",
            horaria: &h,
        })
        .collect();
    let s = SistemaAguaGelada {
        material: MaterialTubo::PvcSoldavel,
        ..sistema()
    };
    let r = calcular_agua(&s, &cadastro(), &cargas);
    // Diâmetros da NBR 5648 e dentro dos limites.
    for t in &r.trechos {
        assert!(TUBOS_PVC.iter().any(|x| x.0 == t.dn), "{t:?}");
        assert!(t.diametro.starts_with("PVC DE "));
        assert!(t.velocidade_m_s <= 2.4 && t.perda_pa_m <= 400.0);
    }
    // PVC é mais liso: no mesmo diâmetro interno perde menos que o aço.
    assert!(escoamento(6.0, 44.0, 0.0015e-3).1 < escoamento(6.0, 44.0, 0.045e-3).1);
    // Lembra de conferir a pressão nominal.
    assert!(
        r.alertas.iter().any(|a| a.contains("PN 75 mca")),
        "{:?}",
        r.alertas
    );
    // Vazão grande demais para o PVC: alerta de maior tubo.
    let mut cad = cadastro();
    cad.itens[1].vazao_agua_m3h = 40.0;
    let r = calcular_agua(&s, &cad, &cargas);
    assert!(
        r.alertas
            .iter()
            .any(|a| a.contains("maior tubo (PVC DE 110)")),
        "{:?}",
        r.alertas
    );
}
