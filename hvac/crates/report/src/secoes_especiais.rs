//! Seções do memorial dos sistemas especiais: pressurização de escadas e exaustão de cozinhas.

use crate::formato::{br, esc};
use crate::secoes::{cabecalho, linha};
use hvac_calc::ResultadoProjeto;
use hvac_model::{Projeto, ServicoCoifa, TipoCoifa};

/// As contas de um item, uma por linha, como lista.
fn contas(h: &mut String, contas: &[String]) {
    h.push_str("<ul>");
    for c in contas {
        h.push_str(&format!("<li>{}</li>", esc(c)));
    }
    h.push_str("</ul>");
}

/// 6. Pressurização das escadas de segurança.
pub fn escadas(h: &mut String, p: &Projeto, r: &ResultadoProjeto) {
    if p.escadas.is_empty() {
        return;
    }
    h.push_str(
        "<p class=\"nota\">ABNT NBR 14880 e instrução técnica do Corpo de Bombeiros do estado \
         (IT 10 do CBMMG em Minas Gerais). Vazão pelas frestas com as portas fechadas \
         (Q = 0,827·A·√ΔP) e pelas portas abertas com a velocidade mínima; vale a maior, com o \
         fator de segurança.</p>",
    );
    cabecalho(
        h,
        &[
            ("Escada", false),
            ("Portas", true),
            ("Fechadas (m³/h)", true),
            ("Abertas (m³/h)", true),
            ("Ventilador (m³/h)", true),
            ("Pressão (Pa)", true),
            ("Alívio (m²)", true),
            ("Força na porta (N)", true),
        ],
    );
    for (e, re) in p.escadas.iter().zip(&r.escadas) {
        let c = [
            esc(&e.nome),
            re.portas.to_string(),
            br(re.fechadas_m3h, 0),
            br(re.abertas_m3h, 0),
            br(re.projeto_m3h, 0),
            br(re.pressao_ventilador_pa, 0),
            br(re.alivio_area_m2, 3),
            br(re.forca_porta_n, 0),
        ];
        let celulas: Vec<(&str, bool)> = c
            .iter()
            .enumerate()
            .map(|(i, t)| (t.as_str(), i > 0))
            .collect();
        linha(h, &celulas);
    }
    h.push_str("</tbody></table>");
    for (e, re) in p.escadas.iter().zip(&r.escadas) {
        h.push_str(&format!("<h3>{}</h3>", esc(&e.nome)));
        contas(h, &re.contas);
        if !e.conferido {
            h.push_str(
                "<p class=\"erro\">Parâmetros de fábrica, ainda não conferidos com a norma.</p>",
            );
        }
    }
}

fn nome_tipo(t: TipoCoifa) -> &'static str {
    match t {
        TipoCoifa::Parede => "parede",
        TipoCoifa::IlhaSimples => "ilha simples",
        TipoCoifa::IlhaDupla => "ilha dupla",
    }
}

fn nome_servico(s: ServicoCoifa) -> &'static str {
    match s {
        ServicoCoifa::Leve => "leve",
        ServicoCoifa::Medio => "médio",
        ServicoCoifa::Pesado => "pesado",
        ServicoCoifa::ExtraPesado => "extrapesado",
    }
}

/// 7. Exaustão das cozinhas profissionais.
pub fn coifas(h: &mut String, p: &Projeto, r: &ResultadoProjeto) {
    if p.coifas.is_empty() {
        return;
    }
    h.push_str(
        "<p class=\"nota\">ABNT NBR 14518. Vazão de exaustão pelo comprimento da coifa e pelo regime \
         dos equipamentos de cocção; ar de reposição em fração da exaustão (a cozinha fica em leve \
         depressão); duto de gordura dimensionado pela velocidade.</p>",
    );
    cabecalho(
        h,
        &[
            ("Coifa", false),
            ("Ambiente", false),
            ("Tipo e regime", false),
            ("Comprimento (m)", true),
            ("Exaustão (m³/h)", true),
            ("Reposição (m³/h)", true),
            ("Duto Ø (mm)", true),
        ],
    );
    for (c, rc) in p.coifas.iter().zip(&r.coifas) {
        let amb = c
            .ambiente
            .and_then(|id| p.ambiente(id))
            .map(|a| esc(&a.nome))
            .unwrap_or_default();
        let t = [
            esc(&c.nome),
            amb,
            format!("{}, {}", nome_tipo(c.tipo), nome_servico(c.servico)),
            br(c.comprimento_m, 2),
            br(rc.exaustao_m3h, 0),
            br(rc.reposicao_m3h, 0),
            br(rc.duto_diametro_mm, 0),
        ];
        let celulas: Vec<(&str, bool)> = t
            .iter()
            .enumerate()
            .map(|(i, x)| (x.as_str(), i > 2))
            .collect();
        linha(h, &celulas);
    }
    h.push_str("</tbody></table>");
    for (c, rc) in p.coifas.iter().zip(&r.coifas) {
        h.push_str(&format!("<h3>{}</h3>", esc(&c.nome)));
        contas(h, &rc.contas);
    }
}
