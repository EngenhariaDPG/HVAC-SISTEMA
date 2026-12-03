//! Os 39 trechos da planilha de dutos de renovação do Laboratório Veterinário: largura, diâmetro
//! equivalente, velocidade, fator de atrito e bitola SMACNA, igual à planilha (1e-9 relativo).

use hvac_ducts::{bitola, diametro_equivalente, fator_atrito, largura_cm, velocidade_circular};
use hvac_model::NormaChapa;
use serde_json::Value;

const JSON: &str = include_str!("../../../testes/referencia/dutos-laboratorio.json");

fn perto(nome: &str, a: f64, b: f64) {
    assert!(
        (a - b).abs() <= 1e-9 * b.abs().max(1.0),
        "{nome}: motor {a}, planilha {b}"
    );
}

#[test]
fn trechos_da_planilha() {
    let r: Value = serde_json::from_str(JSON).unwrap();
    let perda = r["perda_mmca_m"].as_f64().unwrap();
    let trechos = r["trechos"].as_array().unwrap();
    assert_eq!(trechos.len(), 39);
    for t in trechos {
        let f = |k: &str| t[k].as_f64().unwrap();
        let id = format!("{} linha {}", t["aba"].as_str().unwrap(), t["linha"]);
        let (q, h) = (f("vazao_m3h"), f("altura_cm"));
        let b = largura_cm(q, h, perda);
        perto(&format!("{id} largura"), b, f("largura_cm"));
        let de = diametro_equivalente(b, h);
        perto(&format!("{id} diâmetro"), de, f("diametro_eq_cm"));
        let v = velocidade_circular(q, de);
        perto(&format!("{id} velocidade"), v, f("velocidade_m_s"));
        perto(
            &format!("{id} atrito"),
            fator_atrito(de, v),
            f("fator_atrito"),
        );
        assert_eq!(
            bitola(NormaChapa::Smacna, b.max(h)),
            Some(f("chapa_smacna")),
            "{id} chapa"
        );
    }
}
