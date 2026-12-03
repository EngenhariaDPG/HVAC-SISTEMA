//! Testes com um IFC montado à mão no formato que o Revit exporta.

use super::*;

/// Um pavimento a 0 m com: espaço A (extrusão de polilinha 5 × 4 m, deslocado 10 m em x e girado
/// 90°), espaço B (retângulo 3 × 2 m), espaço C (brep: piso em dois triângulos) e uma parede.
const IFC: &str = include_str!("../../../testes/ifc/exemplo.ifc");

fn area(c: &[Ponto]) -> f64 {
    (0..c.len())
        .map(|i| c[i].x * c[(i + 1) % c.len()].y - c[(i + 1) % c.len()].x * c[i].y)
        .sum::<f64>()
        .abs()
        / 2.0
}

#[test]
fn espacos_com_posicao_rotacao_e_unidade() {
    let m = ler(IFC).unwrap();
    assert_eq!(m.pavimentos, vec!["Térreo".to_string()]);
    assert_eq!(m.espacos.len(), 3, "{:?}", m.alertas);
    let a = &m.espacos[0];
    assert_eq!(a.nome, "Sala d'Espera");
    assert_eq!(a.numero, "101");
    assert_eq!(a.pavimento, "Térreo");
    assert!((a.altura_m - 2.8).abs() < 1e-9);
    assert!((area(&a.contorno) - 20.0).abs() < 1e-9);
    // girado 90° e deslocado 10 m: o canto (5, 0) do perfil vai para (10, 5)
    assert!(
        a.contorno
            .iter()
            .any(|p| (p.x - 10.0).abs() < 1e-9 && (p.y - 5.0).abs() < 1e-9),
        "{:?}",
        a.contorno
    );
    let b = &m.espacos[1];
    assert_eq!(b.nome, "102");
    assert!((area(&b.contorno) - 6.0).abs() < 1e-9);
}

#[test]
fn brep_vira_contorno_pelas_arestas_do_piso() {
    let m = ler(IFC).unwrap();
    let c = &m.espacos[2];
    assert_eq!(c.nome, "Depósito");
    assert_eq!(c.contorno.len(), 4, "{:?}", c.contorno);
    assert!((area(&c.contorno) - 4.0).abs() < 1e-9);
    assert!((c.altura_m - 2.5).abs() < 1e-9);
}

#[test]
fn paredes_viram_linhas_e_arquivo_errado_e_recusado() {
    let m = ler(IFC).unwrap();
    assert_eq!(m.paredes.len(), 4);
    assert!(m.paredes.iter().all(|(_, p)| p == "Térreo"));
    assert_eq!(ler("<xml/>"), Err(ErroIfc::NaoIfc));
}

#[test]
fn lados_encostados_nao_sao_externos() {
    let p = |x, y| Ponto { x, y };
    let espaco = |nome: &str, x0: f64| EspacoIfc {
        nome: nome.into(),
        numero: String::new(),
        pavimento: "T".into(),
        contorno: vec![p(x0, 0.0), p(x0 + 4.0, 0.0), p(x0 + 4.0, 3.0), p(x0, 3.0)],
        altura_m: 2.8,
    };
    // dois quartos lado a lado com parede de 15 cm entre eles
    let s = sugerir_externas(&[espaco("A", 0.0), espaco("B", 4.15)], 0.4);
    assert_eq!(s[0], vec![true, false, true, true]);
    assert_eq!(s[1], vec![true, true, true, false]);
}
