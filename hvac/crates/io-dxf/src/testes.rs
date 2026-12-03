//! Testes do leitor com DXF montados à mão (o mínimo que o AutoCAD escreve).

use super::*;

/// Monta um DXF a partir de pares (código, valor).
fn dxf(pares: &[(i32, &str)]) -> String {
    pares.iter().map(|(c, v)| format!("{c}\n{v}\n")).collect()
}

fn cabecalho(unidade: &str) -> Vec<(i32, &'static str)> {
    let u: &'static str = Box::leak(unidade.to_string().into_boxed_str());
    vec![
        (0, "SECTION"),
        (2, "HEADER"),
        (9, "$INSUNITS"),
        (70, u),
        (0, "ENDSEC"),
    ]
}

#[test]
fn linha_em_milimetro_vira_metro() {
    let mut p = cabecalho("4");
    p.extend([
        (0, "SECTION"),
        (2, "ENTITIES"),
        (0, "LINE"),
        (8, "PAREDES"),
        (10, "0"),
        (20, "0"),
        (11, "5000"),
        (21, "0"),
        (0, "ENDSEC"),
        (0, "EOF"),
    ]);
    let r = ler(&dxf(&p)).unwrap();
    assert_eq!(r.linhas, vec![[0.0, 0.0, 5.0, 0.0]]);
    assert_eq!(r.camadas, vec!["PAREDES"]);
    assert_eq!(r.fator_para_metro, 0.001);
}

#[test]
fn polilinha_fechada_e_bloco_girado() {
    let p = [
        (0, "SECTION"),
        (2, "BLOCKS"),
        (0, "BLOCK"),
        (2, "PORTA"),
        (10, "0"),
        (20, "0"),
        (0, "LINE"),
        (8, "0"),
        (10, "0"),
        (20, "0"),
        (11, "1"),
        (21, "0"),
        (0, "ENDBLK"),
        (0, "ENDSEC"),
        (0, "SECTION"),
        (2, "ENTITIES"),
        (0, "LWPOLYLINE"),
        (8, "A"),
        (90, "4"),
        (70, "1"),
        (10, "0"),
        (20, "0"),
        (10, "4"),
        (20, "0"),
        (10, "4"),
        (20, "3"),
        (10, "0"),
        (20, "3"),
        (0, "INSERT"),
        (8, "ESQ"),
        (2, "PORTA"),
        (10, "10"),
        (20, "10"),
        (50, "90"),
        (0, "ENDSEC"),
        (0, "EOF"),
    ];
    let r = ler(&dxf(&p)).unwrap();
    // 4 lados da polilinha + 1 linha do bloco
    assert_eq!(r.linhas.len(), 5);
    let porta = r.linhas[4];
    assert!((porta[0] - 10.0).abs() < 1e-9 && (porta[1] - 10.0).abs() < 1e-9);
    // girada 90°: a linha de 1 m em x passa a ir em y
    assert!((porta[2] - 10.0).abs() < 1e-9 && (porta[3] - 11.0).abs() < 1e-9);
    // a linha estava na camada "0": herda a camada do INSERT
    assert_eq!(r.camadas[4], "ESQ");
}

#[test]
fn arco_e_bulge_viram_trechos_no_raio_certo() {
    let p = [
        (0, "SECTION"),
        (2, "ENTITIES"),
        (0, "ARC"),
        (8, "A"),
        (10, "0"),
        (20, "0"),
        (40, "2"),
        (50, "0"),
        (51, "90"),
        // meia-volta de (0,0) a (2,0): bulge 1 = semicírculo de raio 1 centrado em (1,0)
        (0, "LWPOLYLINE"),
        (8, "B"),
        (90, "2"),
        (70, "0"),
        (10, "0"),
        (20, "0"),
        (42, "1"),
        (10, "2"),
        (20, "0"),
        (0, "ENDSEC"),
        (0, "EOF"),
    ];
    let r = ler(&dxf(&p)).unwrap();
    for (l, c) in r.linhas.iter().zip(&r.camadas) {
        let (centro, raio) = if c == "A" {
            ((0.0, 0.0), 2.0)
        } else {
            ((1.0, 0.0), 1.0)
        };
        for (x, y) in [(l[0], l[1]), (l[2], l[3])] {
            let d = ((x - centro.0).powi(2) + (y - centro.1).powi(2)).sqrt();
            assert!((d - raio).abs() < 1e-9, "{c}: {d}");
        }
    }
    assert!(r.camadas.iter().filter(|c| *c == "B").count() >= 18);
}

#[test]
fn dwg_e_binario_sao_recusados() {
    assert_eq!(ler("AC1032 lixo binario"), Err(ErroDxf::NaoTexto));
    assert_eq!(ler("isto nao e dxf\n"), Err(ErroDxf::NaoTexto));
}

/// TEXT e MTEXT vêm com posição e conteúdo, sem os códigos de formatação; dentro de bloco, com a
/// posição transformada.
#[test]
fn le_textos() {
    let dxf = "0\nSECTION\n2\nENTITIES\n0\nTEXT\n8\n0\n10\n1\n20\n2\n40\n0.25\n1\nSuporte\n0\nMTEXT\n8\n0\n10\n5\n20\n6\n40\n0.2\n1\n{\\fArial|b1;Tirante}\\Proscado\n0\nENDSEC\n0\nEOF\n";
    let p = ler(dxf).unwrap();
    assert_eq!(p.textos.len(), 2);
    assert_eq!(p.textos[0].texto, "Suporte");
    assert!((p.textos[0].altura - 0.25).abs() < 1e-9);
    assert_eq!(p.textos[1].texto, "Tirante\nroscado");
    assert!((p.textos[1].x - 5.0).abs() < 1e-9);
}

/// O `$INSUNITS` do cabeçalho vale mesmo num desenho pequeno (aqui 300 mm, que a regra da
/// extensão trataria como metro).
#[test]
fn unidade_do_cabecalho() {
    let p = ler("0\nSECTION\n2\nHEADER\n9\n$INSUNITS\n70\n4\n0\nENDSEC\n0\nSECTION\n2\nENTITIES\n0\nLINE\n8\n0\n10\n100\n20\n100\n11\n400\n21\n100\n0\nENDSEC\n0\nEOF\n").unwrap();
    assert_eq!(p.fator_para_metro, 0.001);
}
