//! Saídas do desenho: DXF R12 (AutoCAD) e SVG (prévia e impressão).

use crate::{Alinhamento, Desenho, Forma};
use hvac_model::ConfigFolhas;
use std::fmt::Write;

/// Texto para DXF R12: o que não é ASCII vira `\U+XXXX` (o AutoCAD entende em qualquer página de
/// código), e quebras de linha viram espaço.
fn texto_dxf(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\n' | '\r' => o.push(' '),
            c if c.is_ascii() => o.push(c),
            c => {
                let _ = write!(o, "\\U+{:04X}", c as u32);
            }
        }
    }
    o
}

/// Um par (código, valor) do DXF.
fn par(o: &mut String, codigo: i32, valor: impl std::fmt::Display) {
    let _ = writeln!(o, "{codigo}\n{valor}");
}

fn ponto(o: &mut String, base: i32, p: (f64, f64)) {
    par(o, base, format!("{:.4}", p.0));
    par(o, base + 10, format!("{:.4}", p.1));
    par(o, base + 20, "0.0");
}

/// Tabelas de tipos de linha e de camadas.
fn tabelas(o: &mut String, cfg: &ConfigFolhas) {
    par(o, 0, "SECTION");
    par(o, 2, "TABLES");
    par(o, 0, "TABLE");
    par(o, 2, "LTYPE");
    par(o, 70, 2);
    for (nome, desc, partes) in [
        ("CONTINUOUS", "Contínua", vec![]),
        ("DASHED", "Tracejada", vec![4.0, -2.0]),
    ] {
        par(o, 0, "LTYPE");
        par(o, 2, nome);
        par(o, 70, 0);
        par(o, 3, texto_dxf(desc));
        par(o, 72, 65);
        par(o, 73, partes.len());
        par(
            o,
            40,
            format!("{:.1}", partes.iter().map(|x: &f64| x.abs()).sum::<f64>()),
        );
        for p in partes {
            par(o, 49, format!("{p:.1}"));
        }
    }
    par(o, 0, "ENDTAB");
    par(o, 0, "TABLE");
    par(o, 2, "LAYER");
    par(o, 70, cfg.camadas.len());
    for c in &cfg.camadas {
        par(o, 0, "LAYER");
        par(o, 2, texto_dxf(&c.nome));
        par(o, 70, 0);
        // cor negativa = camada desligada
        par(
            o,
            62,
            if c.visivel {
                c.cor as i32
            } else {
                -(c.cor as i32)
            },
        );
        par(o, 6, "CONTINUOUS");
    }
    par(o, 0, "ENDTAB");
    par(o, 0, "ENDSEC");
}

/// Uma entidade no DXF.
fn entidade(o: &mut String, camada: &str, f: &Forma) {
    match f {
        Forma::Linha(a, b) => {
            par(o, 0, "LINE");
            par(o, 8, camada);
            ponto(o, 10, *a);
            ponto(o, 11, *b);
        }
        Forma::Circulo(c, r) => {
            par(o, 0, "CIRCLE");
            par(o, 8, camada);
            ponto(o, 10, *c);
            par(o, 40, format!("{r:.4}"));
        }
        Forma::Polilinha {
            pontos,
            fechada,
            tracejada,
        } => {
            par(o, 0, "POLYLINE");
            par(o, 8, camada);
            if *tracejada {
                par(o, 6, "DASHED");
            }
            par(o, 66, 1);
            par(o, 70, if *fechada { 1 } else { 0 });
            ponto(o, 10, (0.0, 0.0));
            for p in pontos {
                par(o, 0, "VERTEX");
                par(o, 8, camada);
                ponto(o, 10, *p);
            }
            par(o, 0, "SEQEND");
            par(o, 8, camada);
        }
        Forma::Texto {
            p,
            altura,
            texto,
            rotacao,
            alinhamento,
        } => {
            par(o, 0, "TEXT");
            par(o, 8, camada);
            ponto(o, 10, *p);
            par(o, 40, format!("{altura:.3}"));
            par(o, 1, texto_dxf(texto));
            par(o, 50, format!("{rotacao:.2}"));
            let h = match alinhamento {
                Alinhamento::Esquerda => 0,
                Alinhamento::Centro => 1,
                Alinhamento::Direita => 2,
            };
            if h != 0 {
                par(o, 72, h);
                ponto(o, 11, *p);
            }
        }
    }
}

/// O desenho em DXF R12 (unidade: milímetro de papel, escala 1:1 na folha).
pub fn dxf(d: &Desenho, cfg: &ConfigFolhas) -> String {
    let mut o = String::with_capacity(64 * 1024 + d.entidades.len() * 120);
    par(&mut o, 0, "SECTION");
    par(&mut o, 2, "HEADER");
    par(&mut o, 9, "$ACADVER");
    par(&mut o, 1, "AC1009");
    par(&mut o, 9, "$INSUNITS");
    par(&mut o, 70, 4);
    par(&mut o, 9, "$EXTMIN");
    ponto(&mut o, 10, (0.0, 0.0));
    par(&mut o, 9, "$EXTMAX");
    ponto(&mut o, 10, (d.largura, d.altura));
    par(&mut o, 0, "ENDSEC");
    tabelas(&mut o, cfg);
    par(&mut o, 0, "SECTION");
    par(&mut o, 2, "ENTITIES");
    for e in &d.entidades {
        entidade(&mut o, &texto_dxf(&cfg.camada(e.camada).nome), &e.forma);
    }
    par(&mut o, 0, "ENDSEC");
    par(&mut o, 0, "EOF");
    o
}

/// Escapa texto para XML.
fn xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// O desenho em SVG, do tamanho do papel (mm), em preto sobre branco para imprimir; a arquitetura
/// de fundo sai em cinza. Camadas desligadas não aparecem.
pub fn svg(d: &Desenho, cfg: &ConfigFolhas) -> String {
    let (w, h) = (d.largura, d.altura);
    let mut o = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}mm\" height=\"{h}mm\" viewBox=\"0 0 {w} {h}\" font-family=\"Arial, sans-serif\">\
         <rect width=\"{w}\" height=\"{h}\" fill=\"#fff\"/>"
    );
    let y = |v: f64| h - v;
    for e in &d.entidades {
        let c = cfg.camada(e.camada);
        if !c.visivel {
            continue;
        }
        let (cor, larg) = match e.camada {
            "fundo" => ("#9a9a9a", 0.13),
            "folha" => ("#000", 0.35),
            "duto" | "ambiente" => ("#000", 0.3),
            _ => ("#000", 0.2),
        };
        match &e.forma {
            Forma::Linha(a, b) => {
                let _ = write!(o, "<line x1=\"{:.3}\" y1=\"{:.3}\" x2=\"{:.3}\" y2=\"{:.3}\" stroke=\"{cor}\" stroke-width=\"{larg}\"/>", a.0, y(a.1), b.0, y(b.1));
            }
            Forma::Circulo(c, r) => {
                let _ = write!(o, "<circle cx=\"{:.3}\" cy=\"{:.3}\" r=\"{r:.3}\" fill=\"none\" stroke=\"{cor}\" stroke-width=\"{larg}\"/>", c.0, y(c.1));
            }
            Forma::Polilinha {
                pontos,
                fechada,
                tracejada,
            } => {
                let pts: Vec<String> = pontos
                    .iter()
                    .map(|p| format!("{:.3},{:.3}", p.0, y(p.1)))
                    .collect();
                let tag = if *fechada { "polygon" } else { "polyline" };
                let traco = if *tracejada {
                    " stroke-dasharray=\"2 1\""
                } else {
                    ""
                };
                let _ = write!(o, "<{tag} points=\"{}\" fill=\"none\" stroke=\"{cor}\" stroke-width=\"{larg}\"{traco}/>", pts.join(" "));
            }
            Forma::Texto {
                p,
                altura,
                texto,
                rotacao,
                alinhamento,
            } => {
                let ancora = match alinhamento {
                    Alinhamento::Esquerda => "start",
                    Alinhamento::Centro => "middle",
                    Alinhamento::Direita => "end",
                };
                let gira = if *rotacao != 0.0 {
                    format!(
                        " transform=\"rotate({:.2} {:.3} {:.3})\"",
                        -rotacao,
                        p.0,
                        y(p.1)
                    )
                } else {
                    String::new()
                };
                // a altura do DXF é a da maiúscula; a fonte do SVG é ~1,4 vez maior
                let _ = write!(o, "<text x=\"{:.3}\" y=\"{:.3}\" font-size=\"{:.3}\" text-anchor=\"{ancora}\" fill=\"{cor}\"{gira}>{}</text>", p.0, y(p.1), altura * 1.4, xml(texto));
            }
        }
    }
    o.push_str("</svg>");
    o
}
