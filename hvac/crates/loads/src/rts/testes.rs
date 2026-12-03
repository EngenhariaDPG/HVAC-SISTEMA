//! Testes do RTS: conservação de energia, atraso da massa e ordem de grandeza contra o Carrier.

use super::*;
use crate::{carga_carrier, tabelas, Cobertura, FachadaCarga, SuperficieDt};
use hvac_model::{Clima, FatoresVidro, PesoConstrucao};

fn entrada() -> EntradaCarga {
    EntradaCarga {
        clima: Clima::default(),
        vidro: FatoresVidro::default(),
        u_vidro: 4.5,
        fachadas: vec![
            FachadaCarga {
                rumo: Rumo::Oeste,
                alvenaria_m2: 12.0,
                u_alvenaria: 1.51,
                vidro_m2: 4.0,
            },
            FachadaCarga {
                rumo: Rumo::Norte,
                alvenaria_m2: 10.0,
                u_alvenaria: 1.51,
                vidro_m2: 0.0,
            },
        ],
        interna: SuperficieDt {
            area_m2: 20.0,
            u: 1.81,
            dt: 8.0,
        },
        vidro_interno_m2: 0.0,
        piso: SuperficieDt::default(),
        portas: SuperficieDt::default(),
        forro: SuperficieDt::default(),
        teto: Cobertura::default(),
        telhado: Cobertura {
            area_m2: 30.0,
            u: 2.5,
            sol: 1.0,
            sombra: 0.0,
        },
        pessoas: 4.0,
        calor_pessoa_kcal_h: 120.0,
        perfil_pessoas: hvac_model::perfil_pessoas_padrao(),
        iluminacao_w: 400.0,
        fator_reator: 1.25,
        perfil_iluminacao: hvac_model::perfil_iluminacao_padrao(),
        equipamentos_w: 600.0,
        perfil_equipamentos: hvac_model::perfil_constante(1.0),
        ar_externo_m3h: 108.0,
        fator_seguranca_pct: 0.0,
    }
}

#[test]
fn rts_conserva_a_energia_do_dia() {
    // a convolução só espalha no tempo: a soma do dia do ganho e da carga é a mesma
    let ganho: Vec<f64> = (0..24)
        .map(|h| if (2..12).contains(&h) { 1000.0 } else { 0.0 })
        .collect();
    for peso in [
        PesoConstrucao::Leve,
        PesoConstrucao::Media,
        PesoConstrucao::Pesada,
    ] {
        let c = carga(&ganho, 0.6, &hvac_model::serie_rts(peso, false, 50, false));
        assert!((c.iter().sum::<f64>() - ganho.iter().sum::<f64>()).abs() < 1e-6);
    }
}

#[test]
fn construcao_pesada_atrasa_e_achata_o_pico() {
    let e = entrada();
    let mut leve = ParametrosRts {
        peso: PesoConstrucao::Leve,
        ..ParametrosRts::default()
    };
    leve.shgc = Some(0.5);
    let pesada = ParametrosRts {
        peso: PesoConstrucao::Pesada,
        ..leve.clone()
    };
    let (a, b) = (carga_rts(&e, &leve), carga_rts(&e, &pesada));
    let oeste_vidro = |r: &ResultadoCarga| {
        r.componentes
            .iter()
            .find(|c| c.nome == "OESTE (VIDROS)")
            .unwrap()
            .maximo()
    };
    assert!(oeste_vidro(&b) < oeste_vidro(&a));
    // oeste com vidro: pico de tarde
    assert!(
        a.pico.hora >= 13 && a.pico.hora <= 19,
        "pico às {}",
        a.pico.hora
    );
}

#[test]
fn mesma_ordem_de_grandeza_do_carrier() {
    let e = entrada();
    let rts = carga_rts(&e, &ParametrosRts::default());
    let carrier = carga_carrier(&e, tabelas("20S").unwrap());
    let razao = rts.pico.total_kcal_h / carrier.pico.total_kcal_h;
    assert!(razao > 0.6 && razao < 1.4, "RTS/Carrier = {razao}");
    // os componentes têm os mesmos nomes, na mesma quantidade
    assert_eq!(rts.componentes.len(), carrier.componentes.len());
    for (x, y) in rts.componentes.iter().zip(&carrier.componentes) {
        assert_eq!(x.nome, y.nome);
    }
}
