//! A folha: moldura (NBR 10068: margem de 25 mm à esquerda e 10 mm nas outras), carimbo no canto
//! de baixo à direita, e o conteúdo de cada folha no espaço que sobra.

use crate::{detalhes, planta, Alinhamento, Desenho};
use hvac_calc::ResultadoProjeto;
use hvac_model::Projeto;

/// Largura do carimbo (mm).
const LARGURA_CARIMBO: f64 = 180.0;
/// Altura de cada linha do carimbo (mm).
const LINHA_CARIMBO: f64 = 7.0;
/// Altura da cabeça do carimbo (nome da empresa).
const CABECA_CARIMBO: f64 = 12.0;

/// Quantas folhas o projeto tem: a planta e uma de detalhes para cada seis detalhes escolhidos.
pub fn quantidade_de_folhas(p: &Projeto) -> u32 {
    1 + p.folhas.detalhes.len().div_ceil(detalhes::POR_FOLHA) as u32
}

/// Título da folha `numero`.
pub fn titulo_da_folha(numero: u32) -> &'static str {
    if numero <= 1 {
        "Planta de climatização"
    } else {
        "Detalhes típicos"
    }
}

/// A área livre para o conteúdo: (x0, y0, x1, y1) em mm.
pub type Area = (f64, f64, f64, f64);

/// O valor de um campo do carimbo: o texto fixo ou o dado do projeto.
fn valor_campo(p: &Projeto, chave: &str, numero: u32, escala: &str) -> String {
    let o = &p.obra;
    match chave {
        "obra" => o.obra.clone(),
        "cliente" => o.cliente.clone(),
        "endereco" => [o.endereco.as_str(), o.cidade.as_str(), o.uf.as_str()]
            .iter()
            .filter(|s| !s.is_empty())
            .copied()
            .collect::<Vec<_>>()
            .join(" — "),
        "responsavel" => o.responsavel.clone(),
        "crea" => o.crea.clone(),
        "art" => o.art.clone(),
        "revisao" => o.revisao.clone(),
        "data" => chrono::Local::now().format("%d/%m/%Y").to_string(),
        "escala" => escala.to_string(),
        "folha" => format!("{numero}/{}", quantidade_de_folhas(p)),
        "titulo" => titulo_da_folha(numero).to_string(),
        _ => String::new(),
    }
}

/// Desenha o carimbo e devolve a altura dele.
fn carimbo(d: &mut Desenho, p: &Projeto, numero: u32, escala: &str, x1: f64, y0: f64) -> f64 {
    let cfg = &p.folhas;
    let n = cfg.carimbo.len() as f64;
    let altura = CABECA_CARIMBO + n * LINHA_CARIMBO;
    let x0 = x1 - LARGURA_CARIMBO;
    d.retangulo("folha", (x0, y0), (x1, y0 + altura));
    let topo = y0 + altura;
    d.linha(
        "folha",
        (x0, topo - CABECA_CARIMBO),
        (x1, topo - CABECA_CARIMBO),
    );
    let empresa = if cfg.empresa.is_empty() {
        "Eng HVAC"
    } else {
        cfg.empresa.as_str()
    };
    d.texto(
        "folha",
        (x0 + 4.0, topo - 8.0),
        4.0,
        empresa,
        Alinhamento::Esquerda,
    );
    for (i, c) in cfg.carimbo.iter().enumerate() {
        let y = topo - CABECA_CARIMBO - (i as f64 + 1.0) * LINHA_CARIMBO;
        d.linha("folha", (x0, y), (x1, y));
        d.linha("folha", (x0 + 45.0, y), (x0 + 45.0, y + LINHA_CARIMBO));
        d.texto(
            "folha",
            (x0 + 2.0, y + 2.2),
            2.2,
            c.rotulo.clone(),
            Alinhamento::Esquerda,
        );
        let v = if c.valor.is_empty() {
            valor_campo(p, &c.chave, numero, escala)
        } else {
            c.valor.clone()
        };
        d.texto("folha", (x0 + 47.0, y + 2.2), 2.8, v, Alinhamento::Esquerda);
    }
    altura
}

/// Monta a folha `numero` (1 = planta; 2 em diante, os detalhes, seis por folha).
pub fn folha(p: &Projeto, r: &ResultadoProjeto, numero: u32) -> Desenho {
    let (w, h) = p.folhas.formato.tamanho_mm();
    let mut d = Desenho::novo(w, h);
    let (x0, y0, x1, y1) = (25.0, 10.0, w - 10.0, h - 10.0);
    d.retangulo("folha", (5.0, 5.0), (w - 5.0, h - 5.0));
    d.retangulo("folha", (x0, y0), (x1, y1));
    match numero {
        1 => {
            // a escala depende do espaço; o carimbo é desenhado depois, com ela escrita
            let livre = (x0 + 5.0, y0 + 5.0, x1 - LARGURA_CARIMBO - 8.0, y1 - 5.0);
            let escala = planta::desenhar(&mut d, p, r, livre);
            let texto = if escala > 0.0 {
                format!("1:{}", escala.round())
            } else {
                "indicada".into()
            };
            let alt = carimbo(&mut d, p, numero, &texto, x1, y0);
            planta::quadro_e_notas(
                &mut d,
                p,
                r,
                (x1 - LARGURA_CARIMBO, y0 + alt + 6.0, x1, y1 - 5.0),
            );
        }
        _ => {
            carimbo(&mut d, p, numero, "sem escala", x1, y0);
            // os seis detalhes desta folha (a 2 tem os primeiros, a 3 os seguintes…)
            let ini = (numero.saturating_sub(2) as usize) * detalhes::POR_FOLHA;
            let fim = (ini + detalhes::POR_FOLHA).min(p.folhas.detalhes.len());
            if ini < fim {
                detalhes::desenhar(
                    &mut d,
                    (x0 + 10.0, y0 + 10.0, x1 - LARGURA_CARIMBO - 10.0, y1 - 10.0),
                    &p.folhas.detalhes[ini..fim],
                    ini as u32 + 1,
                );
            }
        }
    }
    d
}
