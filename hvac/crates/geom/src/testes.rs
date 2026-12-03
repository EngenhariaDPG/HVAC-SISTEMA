//! Testes da geometria com uma sala retangular simples.

use super::*;
use hvac_model::{Abertura, Ambiente, Parede};

/// Sala de 5 m (x) por 4 m (y), anti-horária, começando no canto de baixo à esquerda.
fn sala() -> Ambiente {
    let p = |x, y| Ponto { x, y };
    let mut a = Ambiente {
        nome: "Sala".into(),
        contorno: vec![p(0.0, 0.0), p(5.0, 0.0), p(5.0, 4.0), p(0.0, 4.0)],
        pe_direito_m: 3.0,
        ..Ambiente::default()
    };
    a.ajustar_paredes();
    a
}

#[test]
fn area_e_perimetro() {
    let a = sala();
    assert!((area(&a.contorno) - 20.0).abs() < 1e-9);
    // o mesmo contorno no sentido horário tem a mesma área
    let mut inv = a.contorno.clone();
    inv.reverse();
    assert!((area(&inv) - 20.0).abs() < 1e-9);
}

#[test]
fn orientacao_com_norte_para_cima() {
    let a = sala();
    // lado 0 (embaixo) olha para o sul; lado 1 (direita) para o leste; 2 norte; 3 oeste
    assert_eq!(rumo_da_parede(&a.contorno, 0, 0.0), Rumo::Sul);
    assert_eq!(rumo_da_parede(&a.contorno, 1, 0.0), Rumo::Leste);
    assert_eq!(rumo_da_parede(&a.contorno, 2, 0.0), Rumo::Norte);
    assert_eq!(rumo_da_parede(&a.contorno, 3, 0.0), Rumo::Oeste);
    // sentido horário dá o mesmo resultado para o mesmo lado físico
    let mut inv = a.contorno.clone();
    inv.reverse(); // agora o lado 0 vai de (0,4) a (5,4): o lado de cima, que olha para o norte
    assert_eq!(rumo_da_parede(&inv, 0, 0.0), Rumo::Norte);
    assert_eq!(rumo_da_parede(&inv, 3, 0.0), Rumo::Oeste);
}

#[test]
fn norte_girado() {
    let a = sala();
    // norte apontando para a direita da folha (90°): o lado de cima passa a olhar para o oeste
    assert_eq!(rumo_da_parede(&a.contorno, 2, 90.0), Rumo::Oeste);
    // norte a 45° (para cima e à direita): o sul fica embaixo à esquerda, e o lado de baixo da
    // folha olha entre o sul e o leste, para o sudeste
    assert_eq!(rumo_da_parede(&a.contorno, 0, 45.0), Rumo::Sudeste);
}

#[test]
fn levantamento_desconta_aberturas() {
    let mut a = sala();
    a.paredes[2] = Parede {
        tipo: TipoParede::Externa,
        u: None,
    };
    a.aberturas.push(Abertura {
        id: 1,
        parede: 2,
        largura_m: 2.0,
        altura_m: 1.2,
        peitoril_m: 1.0,
        ..Abertura::default()
    });
    a.aberturas.push(Abertura {
        id: 2,
        parede: 1,
        tipo: TipoAbertura::Porta,
        largura_m: 0.9,
        altura_m: 2.1,
        ..Abertura::default()
    });
    let l = levantar(&a, &Materiais::default(), 0.0);
    let norte = l.fachadas.iter().find(|f| f.rumo == Rumo::Norte).unwrap();
    assert!((norte.vidro_m2 - 2.4).abs() < 1e-9);
    assert!((norte.alvenaria_m2 - (15.0 - 2.4)).abs() < 1e-9);
    assert!((l.portas_m2 - 1.89).abs() < 1e-9);
    // paredes internas: lados 0, 1 e 3 (3 × 3 m de pé-direito), menos a porta
    let bruta = (5.0 + 4.0 + 4.0) * 3.0;
    assert!((l.interna_alvenaria_m2 - (bruta - 1.89)).abs() < 1e-9);
    assert!(l.alertas.is_empty(), "{:?}", l.alertas);
}

#[test]
fn alerta_de_abertura_fora_da_parede_e_contorno_cruzado() {
    let mut a = sala();
    a.aberturas.push(Abertura {
        id: 7,
        parede: 0,
        posicao_m: 4.5,
        largura_m: 1.0,
        altura_m: 3.5,
        ..Abertura::default()
    });
    let l = levantar(&a, &Materiais::default(), 0.0);
    assert_eq!(l.alertas.len(), 2, "{:?}", l.alertas);
    let p = |x, y| Ponto { x, y };
    let gravata = [p(0.0, 0.0), p(2.0, 2.0), p(2.0, 0.0), p(0.0, 2.0)];
    assert!(contorno_se_cruza(&gravata));
    assert!(!contorno_se_cruza(&a.contorno));
}
