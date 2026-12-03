//! O leitor: pares (código de grupo, valor) → entidades → segmentos em metros.

use crate::geometria::{arco, trecho_bulge, Transformacao, P};
use crate::{ErroDxf, PlantaDxf, PROFUNDIDADE_BLOCOS};
use std::collections::HashMap;

/// Uma entidade já entendida.
#[derive(Debug, Clone)]
enum Forma {
    Linha(P, P),
    /// Vértices com o *bulge* do trecho que sai de cada um; `fechada` liga o último no primeiro.
    Poli(Vec<(P, f64)>, bool),
    Arco(P, f64, f64, f64),
    Circulo(P, f64),
    Insert(String, Transformacao),
    /// Texto: posição, altura, rotação (graus) e o conteúdo já limpo.
    Texto(P, f64, f64, String),
}

/// Entidade com a camada.
#[derive(Debug, Clone)]
struct Entidade {
    camada: String,
    forma: Forma,
}

/// Os pares de grupo de uma entidade.
type Pares<'a> = Vec<(i32, &'a str)>;

fn num(pares: &Pares, codigo: i32) -> f64 {
    pares
        .iter()
        .find(|(c, _)| *c == codigo)
        .and_then(|(_, v)| v.trim().parse().ok())
        .unwrap_or(0.0)
}

fn num_ou(pares: &Pares, codigo: i32, padrao: f64) -> f64 {
    pares
        .iter()
        .find(|(c, _)| *c == codigo)
        .and_then(|(_, v)| v.trim().parse().ok())
        .unwrap_or(padrao)
}

fn texto<'a>(pares: &Pares<'a>, codigo: i32) -> &'a str {
    pares
        .iter()
        .find(|(c, _)| *c == codigo)
        .map_or("", |(_, v)| v.trim())
}

/// Lê o arquivo em pares (código, valor).
fn pares(conteudo: &str) -> Result<Vec<(i32, &str)>, ErroDxf> {
    if conteudo.starts_with("AutoCAD Binary DXF") || conteudo.starts_with("AC10") {
        return Err(ErroDxf::NaoTexto);
    }
    let linhas: Vec<&str> = conteudo.lines().collect();
    let mut v = Vec::with_capacity(linhas.len() / 2);
    for (i, par) in linhas.chunks(2).enumerate() {
        if par.len() < 2 {
            break;
        }
        let codigo = match par[0].trim().parse::<i32>() {
            Ok(c) => c,
            // nem a primeira linha é um código de grupo: não é DXF em texto
            Err(_) if i == 0 => return Err(ErroDxf::NaoTexto),
            Err(_) => return Err(ErroDxf::Quebrado(i * 2 + 1)),
        };
        v.push((codigo, par[1]));
    }
    if !v.iter().any(|(c, s)| *c == 0 && s.trim() == "SECTION") {
        return Err(ErroDxf::NaoTexto);
    }
    Ok(v)
}

/// Polilinha leve: vértices em 10/20 repetidos, bulge em 42 logo depois do vértice.
fn lwpolyline(p: &Pares) -> Forma {
    let mut pts: Vec<(P, f64)> = Vec::new();
    let mut x = None;
    for (c, v) in p {
        let n = v.trim().parse::<f64>().unwrap_or(0.0);
        match c {
            10 => x = Some(n),
            20 => {
                if let Some(x) = x.take() {
                    pts.push(((x, n), 0.0));
                }
            }
            42 => {
                if let Some(u) = pts.last_mut() {
                    u.1 = n;
                }
            }
            _ => {}
        }
    }
    Forma::Poli(pts, (num(p, 70) as i64) & 1 == 1)
}

/// O texto de um MTEXT: os pedaços (códigos 3 e o 1 final) juntos, sem os códigos de formatação
/// (`\P` vira quebra de linha; `{\fArial|b0;texto}` vira `texto`).
fn mtext(p: &Pares) -> String {
    let bruto: String = p
        .iter()
        .filter(|(c, _)| *c == 3 || *c == 1)
        .map(|(_, v)| *v)
        .collect();
    let mut s = String::with_capacity(bruto.len());
    let mut it = bruto.chars().peekable();
    while let Some(c) = it.next() {
        match c {
            '{' | '}' => {}
            '\\' => match it.next() {
                Some('P') => s.push('\n'),
                Some('\\') => s.push('\\'),
                // códigos com argumento até o ';' (fonte, altura, cor…)
                Some(_) => {
                    for x in it.by_ref() {
                        if x == ';' {
                            break;
                        }
                    }
                }
                None => {}
            },
            _ => s.push(c),
        }
    }
    s
}

/// Uma entidade a partir do tipo e dos pares (POLYLINE é tratada à parte).
fn forma(tipo: &str, p: &Pares) -> Option<Forma> {
    let ponto = |cx, cy| (num(p, cx), num(p, cy));
    Some(match tipo {
        "LINE" => Forma::Linha(ponto(10, 20), ponto(11, 21)),
        "LWPOLYLINE" => lwpolyline(p),
        "ARC" => Forma::Arco(ponto(10, 20), num(p, 40), num(p, 50), num(p, 51)),
        "CIRCLE" => Forma::Circulo(ponto(10, 20), num(p, 40)),
        "TEXT" => Forma::Texto(
            ponto(10, 20),
            num(p, 40),
            num(p, 50),
            texto(p, 1).to_string(),
        ),
        "MTEXT" => Forma::Texto(ponto(10, 20), num(p, 40), num(p, 50), mtext(p)),
        "INSERT" => Forma::Insert(
            texto(p, 2).to_string(),
            Transformacao {
                sx: num_ou(p, 41, 1.0),
                sy: num_ou(p, 42, 1.0),
                rotacao: num(p, 50),
                origem: ponto(10, 20),
                base: (0.0, 0.0),
            },
        ),
        _ => return None,
    })
}

/// O que a leitura das seções devolve.
#[derive(Default)]
struct Desenho {
    unidades: i64,
    entidades: Vec<Entidade>,
    /// Blocos: entidades e ponto base.
    blocos: HashMap<String, (Vec<Entidade>, P)>,
}

/// Polilinha antiga (POLYLINE) sendo montada: camada, vértices com bulge, fechada.
type PoliAberta = (String, Vec<(P, f64)>, bool);
/// Bloco sendo lido: nome, ponto base, entidades.
type BlocoAberto = (String, P, Vec<Entidade>);

/// Percorre a lista de pares, montando as entidades de cada seção.
fn ler_secoes(v: &[(i32, &str)]) -> Desenho {
    let mut d = Desenho::default();
    let (mut secao, mut i) = ("", 0);
    let mut bloco: Option<BlocoAberto> = None;
    let mut poli: Option<PoliAberta> = None;
    // a unidade do cabeçalho: as variáveis ficam dentro da sequência de pares do SECTION, que o
    // laço abaixo pula de uma vez, então a procura é à parte
    if let Some(k) = v
        .iter()
        .position(|(c, s)| *c == 9 && s.trim() == "$INSUNITS")
    {
        d.unidades = v
            .get(k + 1)
            .and_then(|(_, s)| s.trim().parse().ok())
            .unwrap_or(0);
    }
    while i < v.len() {
        let (c, val) = (v[i].0, v[i].1.trim());
        if c != 0 {
            i += 1;
            continue;
        }
        // junta os pares até o próximo código 0
        let mut j = i + 1;
        while j < v.len() && v[j].0 != 0 {
            j += 1;
        }
        let p: Pares = v[i + 1..j].to_vec();
        let camada = texto(&p, 8).to_string();
        let destino = |d: &mut Desenho, bloco: &mut Option<BlocoAberto>, e: Entidade| match bloco {
            Some((_, _, ents)) => ents.push(e),
            None => d.entidades.push(e),
        };
        match val {
            "SECTION" => secao = texto(&p, 2),
            "BLOCK" if secao == "BLOCKS" => {
                bloco = Some((
                    texto(&p, 2).to_string(),
                    (num(&p, 10), num(&p, 20)),
                    Vec::new(),
                ))
            }
            "ENDBLK" => {
                if let Some((nome, base, ents)) = bloco.take() {
                    d.blocos.insert(nome, (ents, base));
                }
            }
            "POLYLINE" => poli = Some((camada, Vec::new(), (num(&p, 70) as i64) & 1 == 1)),
            "VERTEX" => {
                if let Some((_, pts, _)) = &mut poli {
                    pts.push(((num(&p, 10), num(&p, 20)), num(&p, 42)));
                }
            }
            "SEQEND" => {
                if let Some((camada, pts, fechada)) = poli.take() {
                    destino(
                        &mut d,
                        &mut bloco,
                        Entidade {
                            camada,
                            forma: Forma::Poli(pts, fechada),
                        },
                    );
                }
            }
            tipo if secao == "ENTITIES" || bloco.is_some() => {
                if let Some(forma) = forma(tipo, &p) {
                    destino(&mut d, &mut bloco, Entidade { camada, forma });
                }
            }
            _ => {}
        }
        i = j;
    }
    d
}

/// Saída: segmentos, camadas e textos, na unidade do desenho.
struct Saida {
    linhas: Vec<[f64; 4]>,
    camadas: Vec<String>,
    textos: Vec<crate::TextoDxf>,
}

impl Saida {
    fn seg(&mut self, a: P, b: P, camada: &str) {
        self.linhas.push([a.0, a.1, b.0, b.1]);
        self.camadas.push(camada.to_string());
    }

    fn cadeia(&mut self, pts: &[P], camada: &str) {
        for w in pts.windows(2) {
            self.seg(w[0], w[1], camada);
        }
    }
}

/// Transforma as entidades em segmentos, expandindo os blocos.
fn emitir(
    d: &Desenho,
    ents: &[Entidade],
    t: &dyn Fn(P) -> P,
    camada_pai: &str,
    nivel: usize,
    s: &mut Saida,
) {
    for e in ents {
        // entidade na camada "0" dentro de bloco herda a camada do INSERT
        let camada = if e.camada == "0" && !camada_pai.is_empty() {
            camada_pai
        } else {
            &e.camada
        };
        match &e.forma {
            Forma::Linha(a, b) => s.seg(t(*a), t(*b), camada),
            Forma::Arco(c, r, a0, a1) => s.cadeia(
                &arco(*c, *r, *a0, *a1)
                    .into_iter()
                    .map(t)
                    .collect::<Vec<_>>(),
                camada,
            ),
            Forma::Circulo(c, r) => s.cadeia(
                &arco(*c, *r, 0.0, 360.0)
                    .into_iter()
                    .map(t)
                    .collect::<Vec<_>>(),
                camada,
            ),
            Forma::Poli(pts, fechada) => {
                let n = pts.len();
                let fim = if *fechada { n } else { n.saturating_sub(1) };
                let mut cadeia: Vec<P> = Vec::new();
                for k in 0..fim {
                    let (p0, b) = pts[k];
                    cadeia.extend(trecho_bulge(p0, pts[(k + 1) % n].0, b));
                }
                if let Some(ult) = pts.get(if *fechada { 0 } else { n.wrapping_sub(1) }) {
                    cadeia.push(ult.0);
                }
                s.cadeia(&cadeia.into_iter().map(t).collect::<Vec<_>>(), camada);
            }
            Forma::Texto(pos, altura, rot, conteudo) => {
                // altura e rotação pelo efeito da transformação num vetor vertical
                let (a, b) = (t(*pos), t((pos.0, pos.1 + altura)));
                let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                let giro = dy.atan2(dx).to_degrees() - 90.0;
                s.textos.push(crate::TextoDxf {
                    x: a.0,
                    y: a.1,
                    altura: (dx * dx + dy * dy).sqrt(),
                    rotacao: rot + giro,
                    texto: conteudo.clone(),
                });
            }
            Forma::Insert(nome, ti) => {
                let Some((filhas, base)) = d.blocos.get(nome) else {
                    continue;
                };
                if nivel >= PROFUNDIDADE_BLOCOS {
                    continue;
                }
                let ti = Transformacao { base: *base, ..*ti };
                let composta = move |p: P| t(ti.aplicar(p));
                emitir(d, filhas, &composta, camada, nivel + 1, s);
            }
        }
    }
}

/// Fator para metro pela unidade do cabeçalho, ou pela extensão do desenho.
fn fator(unidades: i64, linhas: &[[f64; 4]]) -> f64 {
    match unidades {
        1 => 0.0254,
        2 => 0.3048,
        4 => 0.001,
        5 => 0.01,
        6 => 1.0,
        _ => {
            let (mut min, mut max) = (f64::MAX, f64::MIN);
            for l in linhas {
                for v in l {
                    min = min.min(*v);
                    max = max.max(*v);
                }
            }
            if !linhas.is_empty() && max - min > 2000.0 {
                0.001
            } else {
                1.0
            }
        }
    }
}

/// Lê o conteúdo de um DXF em texto.
pub fn ler(conteudo: &str) -> Result<PlantaDxf, ErroDxf> {
    let v = pares(conteudo)?;
    let d = ler_secoes(&v);
    let mut s = Saida {
        linhas: Vec::new(),
        camadas: Vec::new(),
        textos: Vec::new(),
    };
    emitir(&d, &d.entidades, &|p| p, "", 0, &mut s);
    let k = fator(d.unidades, &s.linhas);
    for l in &mut s.linhas {
        l.iter_mut().for_each(|v| *v *= k);
    }
    for t in &mut s.textos {
        (t.x, t.y, t.altura) = (t.x * k, t.y * k, t.altura * k);
    }
    Ok(PlantaDxf {
        linhas: s.linhas,
        camadas: s.camadas,
        textos: s.textos,
        fator_para_metro: k,
    })
}
