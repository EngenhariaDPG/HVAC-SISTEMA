//! Seções do memorial dos sistemas centrais: VRF e água gelada (cálculo em `hvac-central`).

use crate::formato::{br, esc};
use crate::secoes::{cabecalho, linha};
use hvac_calc::ResultadoProjeto;
use hvac_model::HORAS;

/// Uma tabela com a primeira coluna em texto e as demais numéricas (à direita).
fn tabela(h: &mut String, colunas: &[&str], linhas: &[Vec<String>]) {
    let cab: Vec<(&str, bool)> = colunas
        .iter()
        .enumerate()
        .map(|(i, c)| (*c, i > 0))
        .collect();
    cabecalho(h, &cab);
    for l in linhas {
        let c: Vec<(&str, bool)> = l
            .iter()
            .enumerate()
            .map(|(i, t)| (t.as_str(), i > 0))
            .collect();
        linha(h, &c);
    }
    h.push_str("</tbody></table>");
}

/// Os avisos do sistema, se houver.
fn avisos(h: &mut String, alertas: &[String]) {
    if alertas.is_empty() {
        return;
    }
    h.push_str("<p class=\"nota\">Pendências deste sistema:</p><ul>");
    for a in alertas {
        h.push_str(&format!("<li>{}</li>", esc(a)));
    }
    h.push_str("</ul>");
}

/// A tabela de trechos e a de derivações de um sistema VRF.
fn trechos_vrf(h: &mut String, s: &hvac_central::ResultadoVrf) {
    let linhas: Vec<Vec<String>> = s
        .trechos
        .iter()
        .map(|t| {
            vec![
                format!("{} (de {})", t.id, t.pai),
                br(t.comprimento_m, 1),
                br(t.capacidade_kcal_h, 0),
                esc(&t.liquido),
                esc(&t.gas),
                br(t.carga_kg, 2),
                esc(&t.ambiente.clone().unwrap_or_default()),
                esc(&t.evaporadora.clone().unwrap_or_default()),
            ]
        })
        .collect();
    tabela(
        h,
        &[
            "Trecho",
            "m",
            "kcal/h",
            "Líquido",
            "Gás",
            "Carga (kg)",
            "Ambiente",
            "Unidade interna",
        ],
        &linhas,
    );
    if !s.derivacoes.is_empty() {
        let d: Vec<Vec<String>> = s
            .derivacoes
            .iter()
            .map(|d| {
                vec![
                    if d.apos_trecho == 0 {
                        "Saída da condensadora".into()
                    } else {
                        format!("Após o trecho {}", d.apos_trecho)
                    },
                    d.saidas.to_string(),
                    d.juntas.to_string(),
                    esc(&d.modelo),
                    br(d.capacidade_kcal_h, 0),
                ]
            })
            .collect();
        tabela(
            h,
            &[
                "Derivação",
                "Saídas",
                "Juntas Y",
                "Modelo",
                "kcal/h a jusante",
            ],
            &d,
        );
    }
}

/// Sistemas VRF: verificação da condensadora, tabela de trechos, derivações e limites.
pub fn vrf(h: &mut String, r: &ResultadoProjeto) {
    if r.vrf.is_empty() {
        return;
    }
    h.push_str(
        "<p class=\"nota\">Diâmetros e derivações pela tabela do manual do fabricante, em função da \
         capacidade nominal das unidades internas a jusante de cada trecho (a linha principal segue a \
         capacidade da condensadora). A condensadora é verificada contra o pico simultâneo dos \
         ambientes atendidos (maior soma hora a hora) e a taxa de combinação contra a faixa do \
         fabricante. Carga adicional de fluido = Σ comprimento do tubo de líquido × carga por metro \
         da faixa.</p>",
    );
    for s in &r.vrf {
        h.push_str(&format!("<h3>{}</h3>", esc(&s.nome)));
        h.push_str(&format!(
            "<p>Condensadora <b>{}</b>, {} kcal/h. Soma das unidades internas {} kcal/h, taxa de \
             combinação <b>{} %</b>. Pico simultâneo dos ambientes {} kcal/h às {} h. Comprimento \
             total {} m; maior comprimento real {} m; da primeira derivação à unidade mais distante \
             {} m. Carga adicional de fluido <b>{} kg</b>.</p>",
            esc(if s.condensadora.is_empty() { "não escolhida" } else { &s.condensadora }),
            br(s.capacidade_kcal_h, 0),
            br(s.soma_evaporadoras_kcal_h, 0),
            br(s.taxa_pct, 0),
            br(s.simultanea_kcal_h, 0),
            HORAS[s.hora_indice.min(23)],
            br(s.total_m, 1),
            br(s.maior_m, 1),
            br(s.apos_primeira_m, 1),
            br(s.carga_adicional_kg, 2),
        ));
        trechos_vrf(h, s);
        avisos(h, &s.alertas);
    }
}

/// Sistemas de água gelada: vazões, diâmetros, bomba, chiller e torre.
pub fn agua(h: &mut String, r: &ResultadoProjeto) {
    if r.agua_gelada.is_empty() {
        return;
    }
    h.push_str(
        "<p class=\"nota\">Vazão de água V = Q / (ρ·c·ΔT) (ou a de catálogo do fancoil). Tubos de aço \
         Schedule 40 ou de PVC soldável (ABNT NBR 5648, PN 750 kPa), conforme o sistema: o menor \
         diâmetro dentro dos limites de velocidade e de perda por metro. Perda distribuída por \
         Darcy-Weisbach com o fator de atrito de Swamee-Jain (rugosidade 0,045 mm no aço e \
         0,0015 mm no PVC; água a 10 °C); as perdas localizadas entram como porcentagem do comprimento. A altura da \
         bomba é a do caminho mais desfavorável (ida e volta, fancoil da ponta e chiller), com a \
         margem do sistema. A torre rejeita 1,25 × a capacidade do chiller.</p>",
    );
    for s in &r.agua_gelada {
        h.push_str(&format!("<h3>{}</h3>", esc(&s.nome)));
        h.push_str(&format!(
            "<p>Chiller <b>{}</b>, {} kcal/h, contra o pico simultâneo de {} kcal/h às {} h. Vazão \
             total de água <b>{} m³/h</b>. Caminho mais desfavorável até o trecho {}: {} kPa; altura \
             manométrica da bomba <b>{} mca</b>{}.{}</p>",
            esc(if s.chiller.is_empty() { "não escolhido" } else { &s.chiller }),
            br(s.capacidade_kcal_h, 0),
            br(s.simultanea_kcal_h, 0),
            HORAS[s.hora_indice.min(23)],
            br(s.vazao_m3h, 2),
            s.ponta_critica,
            br(s.perda_caminho_kpa, 1),
            br(s.altura_mca, 1),
            if s.bomba.is_empty() { String::new() } else { format!(" (bomba {})", esc(&s.bomba)) },
            if s.rejeicao_kcal_h > 0.0 {
                format!(" Calor a rejeitar na torre: {} kcal/h.", br(s.rejeicao_kcal_h, 0))
            } else {
                String::new()
            },
        ));
        let linhas: Vec<Vec<String>> = s
            .trechos
            .iter()
            .map(|t| {
                vec![
                    format!("{} (de {})", t.id, t.pai),
                    br(t.comprimento_m, 1),
                    br(t.vazao_m3h, 2),
                    esc(&t.diametro),
                    br(t.velocidade_m_s, 2),
                    br(t.perda_pa_m, 0),
                    br(t.perda_kpa, 2),
                    esc(&t.ambiente.clone().unwrap_or_default()),
                    esc(&t.fancoil.clone().unwrap_or_default()),
                ]
            })
            .collect();
        tabela(
            h,
            &[
                "Trecho",
                "m",
                "m³/h",
                "Diâmetro",
                "m/s",
                "Pa/m",
                "kPa (ida e volta)",
                "Ambiente",
                "Fancoil",
            ],
            &linhas,
        );
        avisos(h, &s.alertas);
    }
}
