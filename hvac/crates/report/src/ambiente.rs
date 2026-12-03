//! O cálculo de cada ambiente no memorial: dados de entrada, ar externo, a memória de cálculo
//! da carga no pico (fórmula e valores substituídos, componente a componente), o fechamento e
//! a carga nas 24 horas.

use crate::formato::{br, esc};
use crate::secoes::{cabecalho, linha};
use hvac_calc::ResultadoAmbiente;
use hvac_loads::{LinhaMemoria, ResultadoCarga};
use hvac_model::{Ambiente, HORAS};

/// Os dados de entrada do ambiente: classificação, áreas, fachadas e cargas internas.
fn dados(h: &mut String, tipo: &str, a: &Ambiente, ra: &ResultadoAmbiente) {
    let cl = &a.classificacao;
    let sim = |b: bool| if b { "sim" } else { "não" };
    let l = &ra.levantamento;
    h.push_str(&format!(
        "<p>Tipo de uso: {}. Climatização: {}; renovação: {}; exaustão: {}. {}</p>",
        esc(tipo),
        sim(cl.climatizacao),
        sim(cl.renovacao),
        sim(cl.exaustao),
        esc(&cl.observacao)
    ));
    cabecalho(h, &[("Dado", false), ("Valor", true)]);
    let eq = a.potencia_equipamentos_w();
    for (k, v) in [
        ("Área de piso (m²)", br(l.area_piso_m2, 2)),
        (
            "Pé-direito (m) / volume (m³)",
            format!("{} / {}", br(a.pe_direito_m, 2), br(l.volume_m3, 1)),
        ),
        (
            "Pessoas × calor total por pessoa (kcal/h)",
            format!(
                "{} × {}",
                br(a.pessoas.quantidade, 0),
                br(a.pessoas.calor_total_kcal_h, 0)
            ),
        ),
        (
            "Iluminação (W/m² → W)",
            format!(
                "{} → {}",
                br(a.iluminacao.w_m2, 1),
                br(a.iluminacao.w_m2 * l.area_piso_m2, 0)
            ),
        ),
        ("Equipamentos (W)", br(eq, 0)),
        (
            "Paredes internas com vizinho não condicionado (m²; U)",
            format!("{}; {}", br(l.interna_alvenaria_m2, 2), br(l.u_interna, 2)),
        ),
        (
            "Vidro interno / portas (m²)",
            format!("{} / {}", br(l.interna_vidro_m2, 2), br(l.portas_m2, 2)),
        ),
    ] {
        linha(h, &[(k, false), (&v, true)]);
    }
    h.push_str("</tbody></table>");
    let fachadas: Vec<_> = l
        .fachadas
        .iter()
        .filter(|f| f.alvenaria_m2 + f.vidro_m2 > 0.0)
        .collect();
    if !fachadas.is_empty() {
        cabecalho(
            h,
            &[
                ("Fachada", false),
                ("Alvenaria (m²)", true),
                ("U alvenaria", true),
                ("Vidro (m²)", true),
            ],
        );
        for f in fachadas {
            linha(
                h,
                &[
                    (f.rumo.nome(), false),
                    (&br(f.alvenaria_m2, 2), true),
                    (&br(f.u_alvenaria, 2), true),
                    (&br(f.vidro_m2, 2), true),
                ],
            );
        }
        h.push_str("</tbody></table>");
    }
}

/// O ar externo: cada exigência com a conta e o adotado.
fn ar_externo(h: &mut String, ra: &ResultadoAmbiente) {
    if ra.ar.parcelas.is_empty() {
        return;
    }
    h.push_str("<h4>Ar externo</h4>");
    cabecalho(h, &[("Exigência", false), ("m³/h", true)]);
    for pa in &ra.ar.parcelas {
        linha(h, &[(&esc(&pa.descricao), false), (&br(pa.m3h, 1), true)]);
    }
    linha(
        h,
        &[
            ("<b>Adotado (a maior)</b>", false),
            (&format!("<b>{}</b>", br(ra.ar.adotado_m3h, 1)), true),
        ],
    );
    if ra.ar.exaustao_m3h > 0.0 {
        linha(
            h,
            &[
                ("Exaustão mínima", false),
                (&br(ra.ar.exaustao_m3h, 1), true),
            ],
        );
    }
    h.push_str("</tbody></table>");
}

/// Uma tabela de memória: componente, fórmula, valores substituídos e resultado.
fn tabela_memoria(h: &mut String, linhas: &[LinhaMemoria], unidade: &str) {
    cabecalho(
        h,
        &[
            ("Componente", false),
            ("Fórmula", false),
            ("Valores", false),
            (unidade, true),
        ],
    );
    for l in linhas {
        let casas = if l.kcal_h.abs() < 10.0 { 2 } else { 0 };
        linha(
            h,
            &[
                (&esc(&l.componente), false),
                (&esc(&l.formula), false),
                (&esc(&l.valores), false),
                (&br(l.kcal_h, casas), true),
            ],
        );
    }
    h.push_str("</tbody></table>");
}

/// A carga: memória no pico, fechamento e as 24 horas.
fn carga(h: &mut String, c: &ResultadoCarga) {
    h.push_str(&format!(
        "<h4>Carga térmica na hora do pico ({} h)</h4>",
        c.pico.hora
    ));
    h.push_str("<p class=\"nota\">Valores sem o fator de segurança, que entra no fechamento.</p>");
    tabela_memoria(h, &c.memoria, "kcal/h");
    h.push_str("<h4>Fechamento</h4>");
    tabela_memoria(h, &c.fechamento, "Resultado");
    let p = &c.pico;
    h.push_str(&format!(
        "<p>Fator de calor sensível {}; maior vazão de insuflamento do dia {} m³/h.</p>",
        br(p.fcs, 3),
        br(p.insuflamento_max_m3h, 0)
    ));
    h.push_str("<h4>Carga nas 24 horas (kcal/h)</h4><table class=\"horas\"><thead><tr>");
    for hr in HORAS {
        h.push_str(&format!("<th class=\"n\">{hr}</th>"));
    }
    h.push_str("</tr></thead><tbody><tr>");
    for (i, v) in c.total.iter().enumerate() {
        let destaque = if i == p.indice {
            " class=\"n pico\""
        } else {
            " class=\"n\""
        };
        h.push_str(&format!("<td{destaque}>{}</td>", br(*v, 0)));
    }
    h.push_str("</tr></tbody></table>");
}

/// Um ambiente: título numerado (`numero`, ex. "5.2"), dados, ar externo e carga. O primeiro
/// fica na mesma página do título da seção; os outros começam página nova.
pub fn ambiente(
    h: &mut String,
    numero: &str,
    primeiro: bool,
    tipo: &str,
    a: &Ambiente,
    ra: &ResultadoAmbiente,
) {
    let classe = if primeiro {
        "ambiente primeiro"
    } else {
        "ambiente"
    };
    h.push_str(&format!(
        "<h3 class=\"{classe}\">{numero} {}</h3>",
        esc(&a.nome)
    ));
    dados(h, tipo, a, ra);
    ar_externo(h, ra);
    match &ra.carga {
        Some(c) => carga(h, c),
        None => h.push_str("<p>Ambiente não climatizado: sem carga térmica.</p>"),
    }
}
