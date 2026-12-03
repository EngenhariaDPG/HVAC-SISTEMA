//! Teste de referência: o motor contra a planilha do Laboratório Veterinário (26 ambientes).
//!
//! O JSON `hvac/testes/referencia/laboratorio-veterinario.json` foi extraído da planilha por
//! `hvac/ferramentas/extrair_referencia.py`: as entradas efetivas de cada aba e os valores que a
//! planilha calculou, hora a hora. Cada componente tem de bater em até 0,1 % do maior valor do dia.
//!
//! Ficam de fora só os componentes da lista `desvios` de cada ambiente: são fórmulas da planilha
//! que fogem do método (resumo que soma a linha de outra orientação, tabela da orientação vizinha,
//! iluminação convertida de W para kcal/h duas vezes, número digitado por cima da fórmula). O extrator acha esses desvios lendo as
//! fórmulas; o motor segue o método, não o erro.

use hvac_loads::{
    carga_carrier, pico_simultaneo, tabelas, Cobertura, EntradaCarga, FachadaCarga, SuperficieDt,
};
use hvac_model::{Clima, FatoresVidro, Rumo};
use serde_json::Value;

const JSON: &str = include_str!("../../../testes/referencia/laboratorio-veterinario.json");

fn f(v: &Value, k: &str) -> f64 {
    v[k].as_f64().unwrap_or_else(|| panic!("campo {k} ausente"))
}

fn lista(v: &Value) -> Vec<f64> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_f64().unwrap())
        .collect()
}

fn rumo(nome: &str) -> Rumo {
    *Rumo::TODOS.iter().find(|r| r.nome() == nome).unwrap()
}

/// Monta a entrada do motor com as entradas efetivas de uma aba da planilha.
fn entrada(a: &Value) -> EntradaCarga {
    let (c, u, fa) = (&a["condicoes"], &a["u"], &a["fatores"]);
    let pessoas = &a["pessoas"];
    let il = &a["iluminacao"];
    let (te, tl) = (&a["teto"], &a["telhado"]);
    let n = f(pessoas, "quantidade");
    EntradaCarga {
        clima: Clima {
            latitude: "20S".into(),
            tbs_ext: f(c, "tbs_ext"),
            ur_ext: f(c, "ur_ext"),
            tbs_int: f(c, "tbs_int"),
            ur_int: f(c, "ur_int"),
            tbs_insuflamento: f(c, "tbs_insuflamento"),
            ur_insuflamento: 55.0,
            ..Clima::default()
        },
        vidro: FatoresVidro {
            persiana: f(fa, "persiana"),
            marco: f(fa, "marco"),
            altitude: f(fa, "altitude"),
        },
        u_vidro: f(u, "vidro"),
        fachadas: a["fachadas"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| FachadaCarga {
                rumo: rumo(x["orientacao"].as_str().unwrap()),
                alvenaria_m2: f(x, "alvenaria"),
                u_alvenaria: f(u, "concreto"),
                vidro_m2: f(x, "vidro"),
            })
            .collect(),
        interna: SuperficieDt {
            area_m2: f(&a["parede_interna"], "alvenaria"),
            u: f(&a["parede_interna"], "u"),
            dt: f(&a["parede_interna"], "dt"),
        },
        vidro_interno_m2: f(&a["parede_interna"], "vidro"),
        piso: SuperficieDt {
            area_m2: f(&a["piso"], "area"),
            u: f(u, "tijolo"),
            dt: f(&a["piso"], "dt"),
        },
        portas: SuperficieDt {
            area_m2: f(&a["portas"], "area"),
            u: f(u, "porta"),
            dt: f(&a["portas"], "dt"),
        },
        forro: SuperficieDt {
            area_m2: f(te, "area") * f(te, "interno"),
            u: f(u, "teto"),
            dt: f(te, "dt_interno"),
        },
        teto: Cobertura {
            area_m2: f(te, "area"),
            u: f(u, "teto"),
            sol: f(te, "ensolarado"),
            sombra: f(te, "sombra"),
        },
        telhado: Cobertura {
            area_m2: f(tl, "area"),
            u: f(u, "telhado"),
            sol: f(tl, "ensolarado"),
            sombra: f(tl, "sombra"),
        },
        pessoas: n,
        calor_pessoa_kcal_h: f(pessoas, "calor_total"),
        perfil_pessoas: lista(&pessoas["perfil"]),
        // a planilha multiplica W/m² × área × 0,86 × reator; o motor recebe a potência em W
        iluminacao_w: f(il, "w_m2") * f(il, "area") * f(il, "fator_lampada") / 0.86,
        fator_reator: f(il, "fator_reator"),
        perfil_iluminacao: lista(&il["perfil"]),
        equipamentos_w: f(&a["equipamentos"], "potencia_w"),
        perfil_equipamentos: lista(&a["equipamentos"]["perfil"]),
        ar_externo_m3h: f(a, "ar_externo_m3h_pessoa") * n,
        fator_seguranca_pct: f(a, "fator_seguranca_pct"),
    }
}

fn compara(nome: &str, comp: &str, nosso: &[f64], planilha: &[f64]) {
    let escala = planilha.iter().fold(1.0_f64, |m, v| m.max(v.abs()));
    for (h, (x, y)) in nosso.iter().zip(planilha).enumerate() {
        assert!(
            (x - y).abs() <= 1e-3 * escala,
            "{nome} / {comp} / hora {h}: motor {x:.3}, planilha {y:.3}"
        );
    }
}

#[test]
fn laboratorio_veterinario_componente_a_componente() {
    let r: Value = serde_json::from_str(JSON).unwrap();
    let t = tabelas("20S").unwrap();
    let mut conferidos = 0;
    for a in r["ambientes"].as_array().unwrap() {
        let nome = a["nome"].as_str().unwrap();
        let desvios: Vec<&str> = a["desvios"]
            .as_array()
            .unwrap()
            .iter()
            .map(|d| d.as_str().unwrap())
            .collect();
        let res = carga_carrier(&entrada(a), t);
        for (comp, valores) in a["esperado"]["componentes_kcal_h"].as_object().unwrap() {
            if desvios.contains(&comp.as_str()) {
                continue;
            }
            let nosso = res
                .componentes
                .iter()
                .find(|c| &c.nome == comp)
                .unwrap_or_else(|| panic!("{nome}: o motor não tem o componente {comp}"));
            compara(nome, comp, &nosso.kcal_h, &lista(valores));
            conferidos += 1;
        }
        if !desvios.contains(&"LATENTE") {
            compara(
                nome,
                "LATENTE",
                &res.latente,
                &lista(&a["esperado"]["latente_kcal_h"]),
            );
        }
    }
    // 26 ambientes × 25 componentes, menos os desvios da planilha
    assert!(
        conferidos > 26 * 20,
        "só {conferidos} componentes conferidos"
    );
}

/// A vazão de insuflamento: a mesma conta da planilha a partir do sensível dela.
#[test]
fn insuflamento_pela_conta_da_planilha() {
    let r: Value = serde_json::from_str(JSON).unwrap();
    let int = hvac_psy::estado(22.0, 50.0);
    let ins = hvac_psy::estado(11.0, 55.0);
    let div = (int.cp_ar * 22.0 - ins.cp_ar * 11.0) * (int.densidade + ins.densidade) / 2.0;
    for a in r["ambientes"].as_array().unwrap() {
        let sens = lista(&a["esperado"]["sensivel_kcal_h"]);
        let vaz: Vec<f64> = sens.iter().map(|s| s / div).collect();
        compara(
            a["nome"].as_str().unwrap(),
            "INSUFLAMENTO",
            &vaz,
            &lista(&a["esperado"]["insuflamento_m3_h"]),
        );
    }
}

/// O pico simultâneo do projeto (25,496 TR na planilha) sai da soma hora a hora dos totais.
#[test]
fn simultaneidade_do_projeto() {
    let r: Value = serde_json::from_str(JSON).unwrap();
    let totais: Vec<Vec<f64>> = r["ambientes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| lista(&a["esperado"]["total_kcal_h"]))
        .collect();
    let (_, soma) = pico_simultaneo(totais.iter().map(|v| v.as_slice()));
    let esperado = f(&r["esperado_projeto"], "simultaneo_tr");
    assert!(
        (soma / 3024.0 - esperado).abs() < 1e-6,
        "{} × {esperado}",
        soma / 3024.0
    );
}
