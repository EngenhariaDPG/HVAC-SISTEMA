//! As seções do memorial, uma função por seção. Cada uma escreve direto no `String` do memorial.

use crate::formato::{br, esc};
use hvac_calc::{Gravidade, ResultadoProjeto};
use hvac_model::Projeto;
use hvac_units::kcal_h_para_btu_h;

/// Uma linha de tabela com as células já formatadas; `n` marca as colunas numéricas.
pub(crate) fn linha(h: &mut String, celulas: &[(&str, bool)]) {
    h.push_str("<tr>");
    for (c, n) in celulas {
        h.push_str(if *n { "<td class=\"n\">" } else { "<td>" });
        h.push_str(c);
        h.push_str("</td>");
    }
    h.push_str("</tr>");
}

/// Cabeçalho de tabela.
pub(crate) fn cabecalho(h: &mut String, colunas: &[(&str, bool)]) {
    h.push_str("<table><thead><tr>");
    for (c, n) in colunas {
        h.push_str(if *n { "<th class=\"n\">" } else { "<th>" });
        h.push_str(c);
        h.push_str("</th>");
    }
    h.push_str("</tr></thead><tbody>");
}

/// O local da obra e de onde vieram as condições externas (a NBR 16401-1, 5.1.3, pede a fonte e
/// o critério no projeto).
fn fonte_do_clima(p: &Projeto) -> String {
    let (l, c) = (&p.local, &p.clima);
    let local = if l.municipio.is_empty() {
        String::new()
    } else {
        format!(
            "Obra em {}/{} (latitude {}°, longitude {}°, altitude {} m, pressão atmosférica {} kPa). ",
            esc(&l.municipio), esc(&l.uf), br(l.latitude, 2), br(l.longitude, 2), br(l.altitude_m, 0), br(c.pressao_pa / 1000.0, 2)
        )
    };
    let fonte = if c.cidade.is_empty() {
        "Condições externas informadas pelo projetista.".to_string()
    } else {
        format!(
            "Condições externas de verão da ABNT NBR 16401-1:2024, Anexo A, cidade de referência {} (a de clima mais \
             parecido com o local, pela distância e pela altitude, conforme 5.1.1.3), frequência anual de {} % \
             (bulbo seco máximo e bulbo úmido coincidente; umidade relativa calculada na pressão do local).",
            esc(&c.cidade), br(c.frequencia_pct, 1)
        )
    };
    format!("<p>{local}{fonte}</p>")
}

/// 3. Condições de projeto, materiais e método.
pub fn condicoes(h: &mut String, p: &Projeto) {
    let c = &p.clima;
    let m = &p.materiais;
    h.push_str(&fonte_do_clima(p));
    match p.metodo {
        hvac_model::MetodoCarga::Carrier => h.push_str(&format!(
            "<p>Método de carga térmica: Carrier, tabelas de insolação e de diferença de temperatura equivalente para \
             latitude {}. Carga calculada hora a hora (6 h a 5 h) e somada para o pico simultâneo. 1 TR = 3.024 kcal/h.</p>",
            esc(&c.latitude)
        )),
        hvac_model::MetodoCarga::Rts => {
            let r = &p.rts;
            let (np, nc) = r.construcoes();
            let digitadas = [&r.rts_nao_solar, &r.rts_solar, &r.cts_parede, &r.cts_cobertura].iter().any(|s| s.len() == 24);
            let peso = format!("{:?}", r.peso).to_lowercase().replace("media", "média");
            h.push_str(&format!(
                "<p>Método de carga térmica: RTS (Radiant Time Series, ASHRAE). Dia de projeto: 21 do mês {}, latitude {}°, \
                 céu claro ASHRAE (claridade {}), amplitude diária {} °C a partir da máxima externa. Séries do ASHRAE \
                 Handbook — Fundamentals 2001, cap. 29: RTS das Tabelas 24 e 25 (construção {peso}, {} carpete, {} % de \
                 vidro); CTS da parede {np} da Tabela 20 ({}) e da cobertura {nc} da Tabela 21 ({}){}. Absortância das \
                 paredes {} e das coberturas {}. 1 TR = 3.024 kcal/h.</p>",
                r.mes, br(r.latitude_graus, 2), br(r.claridade, 2), br(r.amplitude_c, 1),
                if r.carpete { "com" } else { "sem" }, r.vidro_pct,
                esc(hvac_model::rts_ashrae::PAREDES[(np.max(1) - 1) as usize].0),
                esc(hvac_model::rts_ashrae::COBERTURAS[(nc.max(1) - 1) as usize].0),
                if digitadas { "; há séries digitadas pelo projetista no lugar das tabeladas" } else { "" },
                br(r.absortancia_parede, 2), br(r.absortancia_cobertura, 2)
            ));
        }
    }
    cabecalho(
        h,
        &[("Condição", false), ("TBS (°C)", true), ("UR (%)", true)],
    );
    for (k, t, u) in [
        ("Externa", c.tbs_ext, c.ur_ext),
        ("Interna", c.tbs_int, c.ur_int),
        ("Insuflamento", c.tbs_insuflamento, c.ur_insuflamento),
    ] {
        linha(h, &[(k, false), (&br(t, 1), true), (&br(u, 0), true)]);
    }
    h.push_str("</tbody></table>");
    // a condição interna contra a zona de conforto de verão da NBR 16401-2:2008
    h.push_str(&match hvac_norms::conforto::faixa_verao(c.ur_int) {
        Some((a, b)) if (a..=b).contains(&c.tbs_int) => format!(
            "<p>A condição interna está na zona de conforto de verão da ABNT NBR 16401-2:2008 (5.1): de {} °C a {} °C com {} % \
             de umidade relativa, velocidade média do ar na zona de ocupação até 0,20 m/s (distribuição convencional).</p>",
            br(a, 1), br(b, 1), br(c.ur_int, 0)
        ),
        _ => "<p class=\"erro\">A condição interna está fora da zona de conforto de verão da ABNT NBR 16401-2:2008 (5.1); \
              justificar (ambiente de processo ou requisito do cliente).</p>"
            .to_string(),
    });
    cabecalho(h, &[("Construção", false), ("U (kcal/h·m²·°C)", true)]);
    for (k, u) in [
        ("Parede externa", m.u_parede_externa),
        ("Parede interna", m.u_parede_interna),
        ("Vidro", m.u_vidro),
        ("Piso", m.u_piso),
        ("Teto (laje)", m.u_teto),
        ("Telhado", m.u_telhado),
        ("Porta", m.u_porta),
    ] {
        linha(h, &[(k, false), (&br(u, 2), true)]);
    }
    h.push_str("</tbody></table>");
    let v = &p.vidro;
    h.push_str(&format!(
        "<p>Fatores da insolação nos vidros: proteção {}, marco {}, altitude {}. Norte da planta a {}° do eixo vertical.</p>",
        br(v.persiana, 2), br(v.marco, 2), br(v.altitude, 3), br(p.norte_graus, 1)
    ));
}

/// 4. Resumo por ambiente e totais.
pub fn resumo(h: &mut String, r: &ResultadoProjeto) {
    cabecalho(
        h,
        &[
            ("Ambiente", false),
            ("Área (m²)", true),
            ("Carga (kcal/h)", true),
            ("TR", true),
            ("BTU/h", true),
            ("m²/TR", true),
            ("Pico (h)", true),
            ("Insufl. (m³/h)", true),
            ("Ar ext. (m³/h)", true),
            ("Exaustão (m³/h)", true),
        ],
    );
    for ra in &r.ambientes {
        let area = br(ra.levantamento.area_piso_m2, 2);
        let (ar, ex) = (br(ra.ar.adotado_m3h, 0), br(ra.ar.exaustao_m3h, 0));
        match &ra.carga {
            Some(c) => linha(
                h,
                &[
                    (&esc(&ra.nome), false),
                    (&area, true),
                    (&br(c.pico.total_kcal_h, 0), true),
                    (&br(c.pico.tr, 2), true),
                    (&br(kcal_h_para_btu_h(c.pico.total_kcal_h), 0), true),
                    (&ra.m2_por_tr.map(|v| br(v, 1)).unwrap_or_default(), true),
                    (&c.pico.hora.to_string(), true),
                    (&br(c.pico.insuflamento_max_m3h, 0), true),
                    (&ar, true),
                    (&ex, true),
                ],
            ),
            None => linha(
                h,
                &[
                    (&esc(&ra.nome), false),
                    (&area, true),
                    ("não climatizado", false),
                    ("", true),
                    ("", true),
                    ("", true),
                    ("", true),
                    ("", true),
                    (&ar, true),
                    (&ex, true),
                ],
            ),
        }
    }
    h.push_str("</tbody></table>");
    let s = &r.simultaneo;
    h.push_str(&format!(
        "<p><b>Soma dos picos:</b> {} TR. <b>Pico simultâneo:</b> {} TR ({} kcal/h) às {} h. \
         Área climatizada {} m². Ar externo total {} m³/h; exaustão total {} m³/h.</p>",
        br(r.soma_picos_tr, 2),
        br(s.tr, 2),
        br(s.kcal_h, 0),
        s.hora,
        br(r.area_climatizada_m2, 2),
        br(r.ar_externo_m3h, 0),
        br(r.exaustao_m3h, 0)
    ));
}

/// 6. Alertas em aberto.
pub fn alertas(h: &mut String, r: &ResultadoProjeto) {
    if r.alertas.is_empty() {
        h.push_str("<p>Nenhum.</p>");
        return;
    }
    h.push_str("<ul>");
    for a in &r.alertas {
        let classe = if a.gravidade == Gravidade::Erro {
            " class=\"erro\""
        } else {
            ""
        };
        h.push_str(&format!("<li{classe}>{}</li>", esc(&a.mensagem)));
    }
    h.push_str("</ul>");
}
