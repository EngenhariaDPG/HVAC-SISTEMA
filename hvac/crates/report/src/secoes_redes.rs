//! Seções do memorial depois da carga: equipamentos, instalação (frigorígena e dreno) e redes de
//! dutos com a lista de material.

use crate::formato::{br, esc};
use crate::secoes::{cabecalho, linha};
use hvac_calc::ResultadoProjeto;
use hvac_model::Projeto;
use hvac_select::Selecao;

/// "Fabricante Modelo" do item selecionado, ou o motivo de não haver.
fn modelo(s: &Selecao) -> String {
    match &s.item {
        Some(i) => esc(format!("{} {}", i.fabricante, i.modelo).trim()),
        None => "<span class=\"erro\">sem modelo no cadastro</span>".into(),
    }
}

/// 4. Equipamentos e instalação, um por ambiente climatizado.
pub fn equipamentos(h: &mut String, p: &Projeto, r: &ResultadoProjeto) {
    let com: Vec<_> = p
        .ambientes
        .iter()
        .zip(&r.ambientes)
        .filter(|(_, ra)| ra.equipamento.is_some())
        .collect();
    if com.is_empty() {
        return;
    }
    cabecalho(
        h,
        &[
            ("Ambiente", false),
            ("Modelo", false),
            ("Qtd.", true),
            ("Carga (kcal/h)", true),
            ("Capacidade (kcal/h)", true),
            ("Folga", true),
            ("Escolha", false),
        ],
    );
    for (a, ra) in &com {
        let s = ra.equipamento.as_ref().unwrap();
        linha(
            h,
            &[
                (&esc(&a.nome), false),
                (&modelo(s), false),
                (&s.quantidade.to_string(), true),
                (&br(s.necessario, 0), true),
                (&br(s.oferecido, 0), true),
                (&format!("{} %", br(s.folga_pct, 0)), true),
                (
                    if s.automatica {
                        "sugerida"
                    } else {
                        "do projetista"
                    },
                    false,
                ),
            ],
        );
    }
    h.push_str("</tbody></table>");
    instalacao(h, &com);
}

/// A tabela da linha frigorígena e do dreno.
fn instalacao(h: &mut String, com: &[(&hvac_model::Ambiente, &hvac_calc::ResultadoAmbiente)]) {
    // só os ambientes com a linha calculada (modelo escolhido no cadastro)
    if com.iter().all(|(_, ra)| ra.instalacao.is_none()) {
        return;
    }
    h.push_str("<h3>Linha frigorígena e dreno</h3>");
    cabecalho(
        h,
        &[
            ("Ambiente", false),
            ("Líquido", false),
            ("Sucção", false),
            ("Linha (m)", true),
            ("Desnível (m)", true),
            ("Carga adicional (g)", true),
            ("Dreno", false),
            ("Queda do dreno (m)", true),
        ],
    );
    for (a, ra) in com {
        if let Some(i) = &ra.instalacao {
            linha(
                h,
                &[
                    (&esc(&a.nome), false),
                    (&esc(&i.tubo_liquido), false),
                    (&esc(&i.tubo_succao), false),
                    (&br(i.comprimento_m, 1), true),
                    (&br(i.desnivel_m, 1), true),
                    (&br(i.carga_adicional_g, 0), true),
                    (&esc(&i.dreno), false),
                    (&br(i.queda_dreno_m, 2), true),
                ],
            );
        }
    }
    h.push_str("</tbody></table>");
    h.push_str(
        "<p class=\"nota\">Diâmetros dos tubos e do dreno, inclinação mínima do dreno, limites de comprimento e desnível e carga de fluido conforme o manual do fabricante de cada modelo (cadastro).</p>",
    );
}

/// 5. Redes de dutos.
pub fn redes(h: &mut String, p: &Projeto, r: &ResultadoProjeto) {
    if r.redes.is_empty() {
        return;
    }
    h.push_str("<p>Método de igual perda de carga. Diâmetro equivalente de Huebscher; atrito de Altshul-Tsal (rugosidade 0,15 mm); pressão dinâmica (v/1,3)²/10 mmca. A pressão do ventilador é a perda do caminho crítico mais a margem da rede.</p>");
    for (rede, rr) in p.redes.iter().zip(&r.redes) {
        uma_rede(h, rede, rr, r);
    }
    terminais(h, p, r);
}

/// Uma rede: parâmetros, tabela de trechos, ventilador e material.
fn uma_rede(
    h: &mut String,
    rede: &hvac_model::Rede,
    rr: &hvac_ducts::ResultadoRede,
    r: &ResultadoProjeto,
) {
    h.push_str(&format!(
            "<h3>{} — {:?}</h3><p>Vazão {} m³/h; perda unitária {} mmca/m; caminho crítico {} mmca; pressão com margem de {} %: <b>{} mmca ({} Pa)</b>.</p>",
            esc(&rede.nome), rede.tipo, br(rr.vazao_total_m3h, 0), br(rede.perda_mmca_m, 3), br(rr.perda_critica_mmca, 2), br(rede.margem_pct, 0), br(rr.pressao_mmca, 2), br(rr.pressao_pa, 0)
        ));
    cabecalho(
        h,
        &[
            ("Trecho", false),
            ("Vazão (m³/h)", true),
            ("Seção (cm)", true),
            ("De (cm)", true),
            ("v (m/s)", true),
            ("L (m)", true),
            ("Distribuída (mmca)", true),
            ("Localizada (mmca)", true),
            ("Acumulada (mmca)", true),
            ("Chapa", true),
        ],
    );
    for t in &rr.trechos {
        let nome = if t.critico {
            format!("<b>{}</b> *", esc(&t.nome))
        } else {
            esc(&t.nome)
        };
        let secao = format!("{} × {}", br(t.largura_cm, 0), br(t.altura_cm, 0));
        let chapa = t
            .bitola
            .map_or("—".to_string(), |b| format!("#{}", b.trunc()));
        linha(
            h,
            &[
                (&nome, false),
                (&br(t.vazao_m3h, 0), true),
                (&secao, true),
                (&br(t.diametro_eq_cm, 1), true),
                (&br(t.velocidade_m_s, 2), true),
                (&br(t.comprimento_m, 2), true),
                (&br(t.perda_distribuida_mmca, 2), true),
                (&br(t.perda_localizada_mmca, 2), true),
                (&br(t.acumulada_mmca, 2), true),
                (&chapa, true),
            ],
        );
    }
    h.push_str("</tbody></table><p class=\"nota\">* caminho crítico.</p>");
    for v in r.ventiladores.iter().filter(|v| v.rede == rede.id) {
        h.push_str(&format!("<p>{:?}: {}.</p>", v.tipo, modelo(&v.selecao)));
    }
    cabecalho(
        h,
        &[
            ("Material", false),
            ("Quantidade", true),
            ("Unidade", false),
        ],
    );
    for m in &rr.materiais {
        linha(
            h,
            &[
                (&esc(&m.nome), false),
                (&br(m.quantidade, 1), true),
                (&esc(&m.unidade), false),
            ],
        );
    }
    h.push_str("</tbody></table>");
}

/// A tabela dos terminais com o modelo selecionado.
fn terminais(h: &mut String, p: &Projeto, r: &ResultadoProjeto) {
    let terms: Vec<_> = r.terminais.iter().filter(|t| t.vazao_m3h > 0.0).collect();
    if !terms.is_empty() {
        h.push_str("<h3>Terminais</h3>");
        cabecalho(
            h,
            &[
                ("Rede", false),
                ("Trecho", false),
                ("Vazão (m³/h)", true),
                ("Modelo", false),
                ("Nominal (m³/h)", true),
            ],
        );
        for t in terms {
            let rede = p.redes.iter().find(|x| x.id == t.rede);
            let trecho = rede.and_then(|x| x.trechos.iter().find(|y| y.id == t.trecho));
            linha(
                h,
                &[
                    (&esc(rede.map_or("", |x| x.nome.as_str())), false),
                    (&esc(trecho.map_or("", |x| x.nome.as_str())), false),
                    (&br(t.vazao_m3h, 0), true),
                    (&modelo(&t.selecao), false),
                    (&br(t.selecao.oferecido, 0), true),
                ],
            );
        }
        h.push_str("</tbody></table>");
    }
}

/// 8. Conferência por simulação no EnergyPlus (só quando o projeto já foi simulado).
pub fn simulacao(h: &mut String, p: &Projeto) {
    let s = &p.simulacao;
    if s.ultima.is_empty() {
        return;
    }
    h.push_str(&format!(
        "<p>Simulação horária do dia de projeto no EnergyPlus (DOE/EUA), feita em {}{}. Modelo \
         simplificado gerado pelo programa: superfícies pelo coeficiente U (sem massa térmica), \
         vizinhos não condicionados à temperatura interna mais o ΔT do ambiente, cargas internas com \
         os mesmos perfis e sistema ideal. A comparação confere a ordem de grandeza e o horário do \
         pico; o dimensionamento segue o cálculo das seções anteriores. Se o projeto mudou depois \
         dessa data, simule de novo.</p>",
        esc(&s.data_ultima),
        if s.epw.is_empty() { "" } else { ", com arquivo climático para a energia anual" }
    ));
    let anual = s.ultima.iter().any(|z| z.anual_kwh.is_some());
    let mut colunas = vec![
        ("Ambiente", false),
        ("Programa (kcal/h)", true),
        ("EnergyPlus (kcal/h)", true),
        ("Hora", true),
        ("Diferença", true),
    ];
    if anual {
        colunas.push(("Ano (kWh térmicos)", true));
    }
    cabecalho(h, &colunas);
    for z in &s.ultima {
        let nome = p
            .ambiente(z.ambiente)
            .map(|a| esc(&a.nome))
            .unwrap_or_else(|| "(ambiente excluído)".into());
        let dif = if z.programa_kcal_h > 0.0 {
            format!(
                "{}%",
                br(
                    (z.pico_kcal_h - z.programa_kcal_h) / z.programa_kcal_h * 100.0,
                    1
                )
            )
        } else {
            "—".into()
        };
        let mut c = vec![
            (nome, false),
            (br(z.programa_kcal_h, 0), true),
            (br(z.pico_kcal_h, 0), true),
            (format!("{} h", z.hora), true),
            (dif, true),
        ];
        if anual {
            c.push((z.anual_kwh.map(|k| br(k, 0)).unwrap_or_default(), true));
        }
        let celulas: Vec<(&str, bool)> = c.iter().map(|(t, n)| (t.as_str(), *n)).collect();
        linha(h, &celulas);
    }
    h.push_str("</tbody></table>");
}
