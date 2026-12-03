//! Detalhes típicos (sem escala) nas folhas de detalhes, seis por folha: os três do programa
//! (suporte de duto, dreno com sifão, instalação de split) e os do usuário, importados de DXF
//! para o cadastro e copiados para o projeto ([`DetalheEscolhido`]).

use crate::folha::Area;
use crate::{Alinhamento, Desenho, P};
use hvac_model::{DetalheEscolhido, DetalheTipico};

/// Tamanho do quadro de cada detalhe (mm, antes de ampliar): o desenho fica de 30 mm para cima
/// e o título embaixo.
const LARGURA_DETALHE: f64 = 200.0;
const ALTURA_DETALHE: f64 = 180.0;
/// Detalhes por folha: três colunas e duas linhas.
pub const POR_FOLHA: usize = 6;

/// Desenha os detalhes `lista` em grade (3 × 2) na área, ampliados para ocupar a folha;
/// `primeiro` é o número do primeiro (os seguintes contam a partir dele).
pub fn desenhar(d: &mut Desenho, area: Area, lista: &[DetalheEscolhido], primeiro: u32) {
    let (x0, y0, x1, y1) = area;
    let linhas = if lista.len() > 3 { 2 } else { 1 };
    let (w, h) = ((x1 - x0) / 3.0, (y1 - y0) / linhas as f64);
    let s = (w / LARGURA_DETALHE).min(h / ALTURA_DETALHE).max(0.3);
    for (i, det) in lista.iter().take(POR_FOLHA).enumerate() {
        let mut parte = Desenho::novo(LARGURA_DETALHE, ALTURA_DETALHE);
        let n = primeiro + i as u32;
        let o = (0.0, 30.0);
        match det {
            DetalheEscolhido::Padrao(chave) => {
                let (f, t): (fn(&mut Desenho, P), &str) = match chave.as_str() {
                    "dreno" => (dreno, "DRENO COM SIFÃO"),
                    "split" => (split, "INSTALAÇÃO DE SPLIT"),
                    _ => (suporte, "SUPORTE DE DUTO"),
                };
                f(&mut parte, o);
                titulo(&mut parte, o, n, t, "SEM ESCALA");
            }
            DetalheEscolhido::Proprio(dt) => {
                proprio(&mut parte, dt);
                let escala = if dt.escala.is_empty() {
                    "SEM ESCALA"
                } else {
                    &dt.escala
                };
                titulo(&mut parte, o, n, &dt.titulo.to_uppercase(), escala);
                if !dt.nota.is_empty() {
                    parte.texto(
                        "detalhe",
                        (o.0, o.1 - 27.0),
                        2.2,
                        dt.nota.clone(),
                        Alinhamento::Esquerda,
                    );
                }
            }
        }
        // linha e coluna da grade (a primeira linha em cima)
        let (col, lin) = ((i % 3) as f64, (i / 3) as f64);
        let oy = y1 - (lin + 1.0) * h + (h - ALTURA_DETALHE * s) / 2.0;
        let ox = x0 + col * w;
        d.entidades.extend(
            parte
                .entidades
                .into_iter()
                .map(|e| e.transformada(s, (ox, oy))),
        );
    }
}

/// Um detalhe do usuário, reduzido ou ampliado para o quadro acima do título.
fn proprio(d: &mut Desenho, dt: &DetalheTipico) {
    let (mut min, mut max) = ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN));
    for l in &dt.linhas {
        for (x, y) in [(l[0], l[1]), (l[2], l[3])] {
            min = (min.0.min(x), min.1.min(y));
            max = (max.0.max(x), max.1.max(y));
        }
    }
    for t in &dt.textos {
        min = (min.0.min(t.x), min.1.min(t.y));
        max = (max.0.max(t.x), max.1.max(t.y + t.altura));
    }
    if min.0 > max.0 {
        return;
    }
    // quadro útil: de 5 a 195 mm na horizontal e de 35 a 175 mm na vertical
    let (lw, lh) = ((max.0 - min.0).max(1e-6), (max.1 - min.1).max(1e-6));
    let k = (190.0 / lw).min(140.0 / lh);
    let ox = 5.0 + (190.0 - lw * k) / 2.0;
    let t = |x: f64, y: f64| (ox + (x - min.0) * k, 35.0 + (y - min.1) * k);
    for l in &dt.linhas {
        d.linha("detalhe", t(l[0], l[1]), t(l[2], l[3]));
    }
    for tx in &dt.textos {
        // cada linha do texto (MTEXT) uma embaixo da outra
        for (j, linha) in tx.texto.lines().enumerate() {
            let a = (tx.altura * k).clamp(1.5, 8.0);
            let p = t(tx.x, tx.y);
            d.texto_girado(
                "detalhe",
                (p.0, p.1 - j as f64 * a * 1.5),
                a,
                linha.to_string(),
                tx.rotacao,
            );
        }
    }
}

/// Título e linha de baixo de um detalhe.
fn titulo(d: &mut Desenho, o: P, numero: u32, texto: &str, escala: &str) {
    d.texto(
        "detalhe",
        (o.0, o.1 - 15.0),
        4.0,
        format!("DETALHE {numero} — {texto}"),
        Alinhamento::Esquerda,
    );
    d.linha("detalhe", (o.0, o.1 - 17.0), (o.0 + 120.0, o.1 - 17.0));
    d.texto(
        "detalhe",
        (o.0, o.1 - 22.0),
        2.5,
        escala.to_string(),
        Alinhamento::Esquerda,
    );
}

/// Nota com chamada: texto na posição `t` e linha até o ponto `alvo`.
fn chamada(d: &mut Desenho, t: P, alvo: P, texto: &str) {
    d.linha("detalhe", alvo, (t.0 - 1.0, t.1 + 1.0));
    d.texto("detalhe", t, 2.5, texto, Alinhamento::Esquerda);
}

/// 1. Suporte de duto retangular com tirantes e cantoneira.
fn suporte(d: &mut Desenho, o: P) {
    let (x, y) = (o.0 + 20.0, o.1 + 20.0);
    // laje
    d.linha("detalhe", (x - 15.0, y + 110.0), (x + 95.0, y + 110.0));
    for i in 0..11 {
        let xi = x - 15.0 + i as f64 * 10.0;
        d.linha("detalhe", (xi, y + 110.0), (xi + 6.0, y + 116.0));
    }
    // tirantes, cantoneira e duto
    for xt in [x, x + 80.0] {
        d.linha("detalhe", (xt, y + 110.0), (xt, y - 4.0));
        d.retangulo("detalhe", (xt - 3.0, y - 7.0), (xt + 3.0, y - 4.0));
    }
    d.poli(
        "detalhe",
        vec![
            (x - 8.0, y - 4.0),
            (x + 88.0, y - 4.0),
            (x + 88.0, y),
            (x - 8.0, y),
        ],
        true,
        false,
    );
    d.retangulo("duto", (x + 10.0, y), (x + 70.0, y + 35.0));
    d.poli(
        "duto",
        vec![
            (x + 8.0, y),
            (x + 8.0, y + 37.0),
            (x + 72.0, y + 37.0),
            (x + 72.0, y),
        ],
        false,
        true,
    );
    chamada(
        d,
        (x + 100.0, y + 80.0),
        (x + 80.0, y + 70.0),
        "Tirante roscado com porcas e arruelas",
    );
    chamada(
        d,
        (x + 100.0, y + 50.0),
        (x + 70.0, y + 20.0),
        "Duto em chapa galvanizada (seção no desenho)",
    );
    chamada(
        d,
        (x + 100.0, y + 30.0),
        (x + 72.0, y + 37.0),
        "Isolamento térmico, quando indicado",
    );
    chamada(
        d,
        (x + 100.0, y + 5.0),
        (x + 88.0, y - 2.0),
        "Cantoneira de apoio",
    );
    chamada(
        d,
        (x + 100.0, y + 112.0),
        (x + 90.0, y + 112.0),
        "Laje ou estrutura",
    );
    d.texto(
        "detalhe",
        (o.0, o.1 - 28.0),
        2.5,
        "Espaçamento e bitolas conforme ABNT NBR 16401-1 e SMACNA.",
        Alinhamento::Esquerda,
    );
}

/// 2. Dreno da evaporadora com sifão.
fn dreno(d: &mut Desenho, o: P) {
    let (x, y) = (o.0 + 20.0, o.1 + 40.0);
    d.retangulo("detalhe", (x, y + 70.0), (x + 70.0, y + 95.0));
    d.texto(
        "detalhe",
        (x + 35.0, y + 80.0),
        3.0,
        "EVAPORADORA",
        Alinhamento::Centro,
    );
    // saída, descida, sifão em U e trecho inclinado até o ralo
    let tubo = vec![
        (x + 60.0, y + 70.0),
        (x + 60.0, y + 40.0),
        (x + 60.0, y + 20.0),
        (x + 72.0, y + 20.0),
        (x + 72.0, y + 40.0),
        (x + 84.0, y + 40.0),
        (x + 150.0, y + 30.0),
        (x + 150.0, y + 5.0),
    ];
    d.poli("detalhe", tubo, false, false);
    d.linha("detalhe", (x + 140.0, y), (x + 160.0, y));
    chamada(
        d,
        (x + 90.0, y + 15.0),
        (x + 66.0, y + 20.0),
        "Sifão (altura maior que a pressão no ponto de saída)",
    );
    chamada(
        d,
        (x + 110.0, y + 50.0),
        (x + 117.0, y + 35.0),
        "Inclinação mínima conforme as regras do projeto",
    );
    chamada(
        d,
        (x + 165.0, y + 3.0),
        (x + 152.0, y + 3.0),
        "Ralo sifonado ou ponto de descarga",
    );
    d.texto(
        "detalhe",
        (o.0, o.1 - 28.0),
        2.5,
        "Diâmetro do dreno pela tabela do memorial; tubo de PVC rígido com isolamento até o sifão.",
        Alinhamento::Esquerda,
    );
}

/// 3. Instalação de split: evaporadora, condensadora, linhas e dreno.
fn split(d: &mut Desenho, o: P) {
    let (x, y) = (o.0 + 10.0, o.1 + 30.0);
    // parede
    d.retangulo("detalhe", (x + 80.0, y - 10.0), (x + 90.0, y + 120.0));
    d.retangulo("detalhe", (x, y + 85.0), (x + 70.0, y + 105.0));
    d.texto(
        "detalhe",
        (x + 35.0, y + 93.0),
        3.0,
        "EVAPORADORA",
        Alinhamento::Centro,
    );
    d.retangulo("detalhe", (x + 110.0, y), (x + 170.0, y + 50.0));
    d.circulo("detalhe", (x + 140.0, y + 25.0), 18.0);
    d.texto(
        "detalhe",
        (x + 140.0, y - 6.0),
        3.0,
        "CONDENSADORA",
        Alinhamento::Centro,
    );
    // linhas frigorígenas (líquido e sucção) com isolamento
    for (dy, nome) in [
        (0.0, "Linha de sucção isolada"),
        (4.0, "Linha de líquido isolada"),
    ] {
        d.poli(
            "frigorigena",
            vec![
                (x + 70.0, y + 90.0 + dy),
                (x + 100.0, y + 90.0 + dy),
                (x + 100.0, y + 35.0 + dy),
                (x + 110.0, y + 35.0 + dy),
            ],
            false,
            false,
        );
        chamada(
            d,
            (x + 115.0, y + 70.0 + dy * 3.0),
            (x + 100.0, y + 60.0 + dy),
            nome,
        );
    }
    d.poli(
        "detalhe",
        vec![
            (x + 10.0, y + 85.0),
            (x + 10.0, y + 30.0),
            (x + 40.0, y + 30.0),
        ],
        false,
        true,
    );
    chamada(
        d,
        (x + 5.0, y + 20.0),
        (x + 10.0, y + 40.0),
        "Dreno (detalhe 2)",
    );
    d.texto("detalhe", (o.0, o.1 - 28.0), 2.5, "Diâmetros, comprimento e desnível máximos e carga de fluido: manual do fabricante (memorial).", Alinhamento::Esquerda);
}
