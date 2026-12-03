//! Testes das folhas: um projeto com ambiente, rede e planta vira DXF e SVG válidos.

use super::*;
use hvac_model::{Ambiente, Cadastro, Planta, Ponto, Projeto, Rede, Trecho};

fn projeto() -> Projeto {
    let mut p = Projeto::default();
    p.obra.obra = "Laboratório Ação".into();
    let pt = |x, y| Ponto { x, y };
    let mut a = Ambiente {
        id: p.novo_id(),
        nome: "Sala 1".into(),
        contorno: vec![pt(0.0, 0.0), pt(8.0, 0.0), pt(8.0, 6.0), pt(0.0, 6.0)],
        ..Ambiente::default()
    };
    a.ajustar_paredes();
    p.ambientes.push(a);
    let (r, t) = (p.novo_id(), p.novo_id());
    p.redes.push(Rede {
        id: r,
        nome: "Insuflamento".into(),
        trechos: vec![Trecho {
            id: t,
            nome: "1".into(),
            vazao_m3h: Some(800.0),
            altura_cm: 25.0,
            percurso: vec![pt(1.0, 3.0), pt(7.0, 3.0)],
            ..Trecho::default()
        }],
        ..Rede::default()
    });
    p.planta = Some(Planta {
        linhas: vec![[0.0, 0.0, 8.0, 0.0]],
        camadas: vec!["PAREDE".into()],
        ..Planta::default()
    });
    p
}

#[test]
fn planta_escolhe_escala_e_tem_tudo() {
    let p = projeto();
    let r = hvac_calc::calcular(&p, &Cadastro::default());
    let d = folha(&p, &r, 1);
    assert_eq!((d.largura, d.altura), (841.0, 594.0));
    let textos: Vec<String> = d
        .entidades
        .iter()
        .filter_map(|e| {
            if let Forma::Texto { texto, .. } = &e.forma {
                Some(texto.clone())
            } else {
                None
            }
        })
        .collect();
    // 8 m cabem com folga em 1:20 num A1
    assert!(textos.iter().any(|t| t == "1:20"), "{textos:?}");
    assert!(textos.iter().any(|t| t == "SALA 1"));
    assert!(textos.iter().any(|t| t.contains("m³/h") && t.contains('x')));
    assert!(textos.iter().any(|t| t == "QUADRO DE CARGAS"));
    assert!(d.entidades.iter().any(|e| e.camada == "duto"));
    assert!(d.alertas.is_empty(), "{:?}", d.alertas);
}

#[test]
fn dxf_tem_camadas_e_acentos_escapados() {
    let p = projeto();
    let r = hvac_calc::calcular(&p, &Cadastro::default());
    let txt = dxf(&folha(&p, &r, 1), &p.folhas);
    assert!(txt.starts_with("0\nSECTION\n2\nHEADER"));
    assert!(txt.trim_end().ends_with("0\nEOF"));
    assert!(txt.contains("HVAC-DUTO"));
    assert!(txt.contains("Laborat\\U+00F3rio A\\U+00E7\\U+00E3o"));
    assert!(txt.is_ascii());
    // o próprio leitor de DXF do programa lê a folha de volta (folha em mm → lida como mm)
    let lida = hvac_io_dxf::ler(&txt).unwrap();
    assert!(lida.linhas.len() > 50);
    assert!(lida.camadas.iter().any(|c| c == "HVAC-DUTO"));
}

#[test]
fn svg_e_detalhes() {
    let p = projeto();
    let r = hvac_calc::calcular(&p, &Cadastro::default());
    let s = svg(&folha(&p, &r, 2), &p.folhas);
    assert!(s.starts_with("<svg") && s.ends_with("</svg>"));
    assert!(s.contains("DETALHE 1") && s.contains("DETALHE 3"));
    // camada desligada some do SVG
    let mut p2 = p.clone();
    p2.folhas.camadas.iter_mut().for_each(|c| {
        if c.id == "detalhe" {
            c.visivel = false
        }
    });
    assert!(!svg(&folha(&p2, &r, 2), &p2.folhas).contains("DETALHE 1"));
}

#[test]
fn sem_nada_desenhado_avisa() {
    let p = Projeto::default();
    let r = hvac_calc::calcular(&p, &Cadastro::default());
    assert!(!folha(&p, &r, 1).alertas.is_empty());
}

/// Grava a folha 1 do projeto de teste em `HVAC_SVG_TESTE` (para olhar o desenho).
#[test]
fn grava_svg_para_olhar() {
    if let Ok(caminho) = std::env::var("HVAC_SVG_TESTE") {
        let p = projeto();
        let r = hvac_calc::calcular(&p, &Cadastro::default());
        std::fs::write(caminho, svg(&folha(&p, &r, 1), &p.folhas)).unwrap();
    }
}
