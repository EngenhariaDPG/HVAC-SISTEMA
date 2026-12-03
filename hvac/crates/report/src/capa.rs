//! Capa, objetivo, normas usadas, metodologia e encerramento (conclusão e assinatura) do
//! memorial. As seções de cálculo ficam em `secoes*.rs` e `ambiente.rs`.

use crate::formato::{br, esc};
use crate::secoes::{cabecalho, linha};
use hvac_calc::{Gravidade, ResultadoProjeto};
use hvac_model::{MetodoCarga, Projeto};

/// Data de emissão (dd/mm/aaaa).
fn hoje() -> String {
    chrono::Local::now().format("%d/%m/%Y").to_string()
}

/// A capa: empresa, título, obra, cliente, local, responsável e revisão, numa página só.
pub fn capa(h: &mut String, p: &Projeto) {
    let o = &p.obra;
    let local = [o.cidade.as_str(), o.uf.as_str()]
        .iter()
        .filter(|s| !s.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join(" / ");
    let empresa = if p.folhas.empresa.is_empty() {
        o.responsavel.as_str()
    } else {
        p.folhas.empresa.as_str()
    };
    h.push_str(&format!("<section class=\"capa\"><div class=\"capa-faixa\"><div class=\"capa-empresa\">{}</div></div>", esc(empresa)));
    h.push_str("<div class=\"capa-conteudo\"><div class=\"capa-topo\">MEMORIAL DE CÁLCULO</div><h1>Sistema de climatização</h1>");
    h.push_str(&format!(
        "<div class=\"capa-obra\">{}</div>",
        esc(if o.obra.is_empty() {
            "Obra sem nome"
        } else {
            &o.obra
        })
    ));
    h.push_str("<table class=\"ident\"><tbody>");
    // só as linhas preenchidas (uma capa com campos vazios parece rascunho)
    for (k, v) in [
        ("Cliente", o.cliente.as_str()),
        ("Endereço", &o.endereco),
        ("Município / UF", &local),
        ("Responsável técnico", &o.responsavel),
        ("CREA", &o.crea),
        ("ART", &o.art),
        ("Revisão", &o.revisao),
    ]
    .into_iter()
    .filter(|(_, v)| !v.trim().is_empty())
    {
        linha(h, &[(k, false), (&esc(v), false)]);
    }
    h.push_str("</tbody></table></div>");
    h.push_str(&format!(
        "<div class=\"capa-rodape\"><span>ABNT NBR 16401</span><span>Emitido em {}</span></div></section>",
        hoje()
    ));
}

/// O sumário, com os títulos das seções já numerados.
pub fn sumario(h: &mut String, titulos: &[String]) {
    h.push_str("<section class=\"sumario\"><h2 class=\"sem-numero\">Sumário</h2><ul>");
    for (i, t) in titulos.iter().enumerate() {
        h.push_str(&format!(
            "<li><span class=\"num\">{}</span><a href=\"#s{}\">{}</a></li>",
            i + 1,
            i + 1,
            esc(t)
        ));
    }
    h.push_str("</ul></section>");
}

/// Objetivo e escopo.
pub fn objetivo(h: &mut String, p: &Projeto, r: &ResultadoProjeto) {
    let climatizados = r.ambientes.iter().filter(|a| a.carga.is_some()).count();
    let obra = if p.obra.obra.is_empty() {
        "da obra"
    } else {
        &p.obra.obra
    };
    h.push_str(&format!(
        "<p>Este memorial apresenta os critérios, as premissas, a metodologia e os cálculos do sistema de \
         climatização {}{}, conforme a ABNT NBR 16401-1, que pede que o projeto contenha o memorial de cálculo \
         com as cargas térmicas, as vazões de ar e a seleção dos equipamentos.</p>",
        if p.obra.obra.is_empty() { "" } else { "da obra " },
        esc(obra)
    ));
    h.push_str(&format!(
        "<p>O escopo compreende {} ambiente(s), dos quais {} climatizado(s), com área climatizada de {} m², \
         carga térmica simultânea de {} TR e vazão total de ar externo de {} m³/h.</p>",
        p.ambientes.len(),
        climatizados,
        br(r.area_climatizada_m2, 2),
        br(r.simultaneo.tr, 2),
        br(r.ar_externo_m3h, 0)
    ));
}

/// As normas que este projeto usou: as sempre aplicáveis, as citadas nas regras dos tipos de
/// uso dos ambientes e as dos sistemas presentes (dutos, escadas, cozinhas).
pub fn normas(h: &mut String, p: &Projeto) {
    let mut usados: Vec<&str> = p.ambientes.iter().map(|a| a.tipo_uso.as_str()).collect();
    usados.sort();
    usados.dedup();
    let fontes: String = usados
        .iter()
        .filter_map(|id| p.categoria(id))
        .map(|c| c.fonte.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    let citada = |codigo: &str| -> bool {
        match codigo {
            "ABNT NBR 16401-1" | "ABNT NBR 16401-2" => true,
            "ABNT NBR 16255" => !p.redes.is_empty(),
            "ABNT NBR 14518" => !p.coifas.is_empty(),
            "ABNT NBR 14880" => !p.escadas.is_empty(),
            c if c.starts_with("Instrução técnica") => !p.escadas.is_empty(),
            // as outras entram quando a regra de algum tipo de uso cita o número
            c => c
                .split_whitespace()
                .last()
                .is_some_and(|num| fontes.contains(num)),
        }
    };
    cabecalho(
        h,
        &[
            ("Norma", false),
            ("Título", false),
            ("Uso neste projeto", false),
        ],
    );
    for n in hvac_norms::biblioteca()
        .normas
        .iter()
        .filter(|n| citada(&n.codigo))
    {
        linha(
            h,
            &[
                (&esc(&n.codigo), false),
                (&esc(&n.titulo), false),
                (&esc(&n.uso), false),
            ],
        );
    }
    let (ref_metodo, uso) = match p.metodo {
        MetodoCarga::Carrier => (
            "Carrier, Manual de Aire Acondicionado",
            "Tabelas de insolação e de diferença de temperatura equivalente (método Carrier).",
        ),
        MetodoCarga::Rts => (
            "ASHRAE Handbook — Fundamentals",
            "Método RTS (Radiant Time Series), céu claro ASHRAE e psicrometria.",
        ),
    };
    linha(
        h,
        &[
            (ref_metodo, false),
            ("Referência do método de carga térmica", false),
            (uso, false),
        ],
    );
    h.push_str("</tbody></table>");
    regras_por_uso(h, p, &usados);
}

/// As regras de ar externo, pressão e filtragem de cada tipo de uso presente.
fn regras_por_uso(h: &mut String, p: &Projeto, usados: &[&str]) {
    h.push_str("<h3>Regras por tipo de uso</h3>");
    cabecalho(
        h,
        &[
            ("Tipo de uso", false),
            ("Ar externo", false),
            ("Pressão", false),
            ("Filtragem", false),
            ("Fonte", false),
        ],
    );
    for c in usados.iter().filter_map(|id| p.categoria(id)) {
        let mut ar = Vec::new();
        let i = (p.nivel_ar_externo.clamp(1, 3) - 1) as usize;
        if let (Some(fp), Some(fa)) = (
            c.fp_l_s_pessoa.get(i).or(c.fp_l_s_pessoa.first()),
            c.fa_l_s_m2.get(i).or(c.fa_l_s_m2.first()),
        ) {
            ar.push(format!(
                "Fp {} L/s·pessoa, Fa {} L/s·m² (nível {})",
                br(*fp, 1),
                br(*fa, 2),
                p.nivel_ar_externo
            ));
        }
        if let Some(m) = c.ar_minimo_m3h_pessoa {
            ar.push(format!("mín. {} m³/h·pessoa", br(m, 0)));
        }
        if let Some(m) = c.ar_externo_m3h_m2 {
            ar.push(format!("mín. {} m³/h·m²", br(m, 0)));
        }
        let pressao = format!("{:?}", c.pressao).to_lowercase();
        let fonte = if c.conferido {
            esc(&c.fonte)
        } else {
            format!("{} <span class=\"erro\">(a conferir)</span>", esc(&c.fonte))
        };
        linha(
            h,
            &[
                (&esc(&c.nome), false),
                (&esc(&ar.join("; ")), false),
                (&pressao, false),
                (&esc(&c.filtragem), false),
                (&fonte, false),
            ],
        );
    }
    h.push_str("</tbody></table>");
}

/// A metodologia, com as equações do método escolhido.
pub fn metodologia(h: &mut String, p: &Projeto) {
    let eq = |h: &mut String, t: &str| h.push_str(&format!("<div class=\"eq\">{t}</div>"));
    h.push_str("<h3>Carga térmica</h3>");
    match p.metodo {
        MetodoCarga::Carrier => {
            h.push_str("<p>Carga calculada hora a hora (6 h a 5 h) pelo método Carrier, componente a componente:</p>");
            eq(
                h,
                "Q<sub>parede</sub> = Σ(A × U) × ΔT<sub>e</sub>(rumo, hora)",
            );
            eq(h, "Q<sub>vidro</sub> = A × I(rumo, hora) × f<sub>persiana</sub> × f<sub>marco</sub> × f<sub>altitude</sub> + A × U<sub>vidro</sub> × ΔT<sub>e</sub>");
            eq(h, "Q<sub>cobertura</sub> = A × U × (f<sub>sol</sub> × ΔT<sub>e,sol</sub> + f<sub>sombra</sub> × ΔT<sub>e,sombra</sub>)");
        }
        MetodoCarga::Rts => {
            h.push_str(
                "<p>Carga calculada hora a hora pelo método RTS (ASHRAE): o ganho de calor de cada superfície \
                 opaca é a condução pela temperatura sol-ar, distribuída no tempo pela série CTS; a parte radiante \
                 de todos os ganhos é convertida em carga pela série RTS da zona.</p>",
            );
            eq(
                h,
                "t<sub>sol-ar</sub> = t<sub>ext</sub> + α × E<sub>t</sub> / h<sub>o</sub>",
            );
            eq(h, "q<sub>θ</sub> = Σ<sub>j</sub> c<sub>j</sub> × A × U × (t<sub>sol-ar,θ−j</sub> − t<sub>int</sub>)  (série CTS)");
            eq(h, "Q<sub>θ</sub> = Σ<sub>j</sub> r<sub>j</sub> × q<sub>rad,θ−j</sub> + q<sub>conv,θ</sub>  (série RTS)");
        }
    }
    eq(
        h,
        "Q = A × U × ΔT  (paredes internas, piso, portas e forro com vizinho não condicionado)",
    );
    eq(h, "Q<sub>pessoas</sub> = n × perfil × q<sub>pessoa</sub>;  Q<sub>iluminação</sub> = W × 0,86 × f<sub>reator</sub> × perfil;  Q<sub>equipamentos</sub> = W × 0,86 × perfil");
    eq(
        h,
        "Q<sub>ventilação</sub> = V<sub>ar ext</sub> × (h<sub>ext</sub> − h<sub>int</sub>) × ρ",
    );
    eq(h, "Q<sub>total</sub> = Σ Q × (1 + FS);  Q<sub>lat</sub> = V<sub>ar ext</sub> × 0,7 × 1000 × Δw + n × 70;  Q<sub>sens</sub> = Q<sub>total</sub> − Q<sub>lat</sub>");
    eq(h, "V<sub>insuflamento</sub> = Q<sub>sens</sub> / ((c<sub>p</sub> × t)<sub>int</sub> − (c<sub>p</sub> × t)<sub>ins</sub>) / ρ;  1 TR = 3 024 kcal/h");
    h.push_str(
        "<p>A capacidade de cada ambiente é a do seu pico; a dos sistemas que atendem vários ambientes, o pico \
         simultâneo (a maior soma hora a hora).</p><h3>Ar externo</h3>",
    );
    eq(h, "V<sub>ef</sub> = (P<sub>z</sub> × F<sub>p</sub> + A<sub>z</sub> × F<sub>a</sub>) / E<sub>z</sub>  (ABNT NBR 16401-3)");
    h.push_str(
        "<p>P<sub>z</sub> é o número de pessoas, A<sub>z</sub> a área de piso e F<sub>p</sub>, F<sub>a</sub> as vazões \
         por pessoa e por área do tipo de uso e E<sub>z</sub> a eficiência de distribuição do ar no \
         ambiente (Tabela 2 da norma: 1,0 para ar frio insuflado pelo forro). Prevalece a maior das exigências aplicáveis ao ambiente (seção de \
         normas). As propriedades do ar (entalpia, umidade absoluta, densidade) são calculadas na pressão \
         atmosférica do local.</p>",
    );
}

/// Conclusão, pendências e o bloco de assinatura do responsável técnico.
pub fn encerramento(h: &mut String, p: &Projeto, r: &ResultadoProjeto) {
    let erros = r
        .alertas
        .iter()
        .filter(|a| a.gravidade == Gravidade::Erro)
        .count();
    h.push_str(&format!(
        "<p>A carga térmica simultânea do conjunto é de <b>{} TR ({} kcal/h)</b>, às {} h, e a soma dos picos \
         individuais é de {} TR. A vazão total de ar externo é de {} m³/h e a de exaustão, {} m³/h. Os \
         equipamentos e terminais indicados atendem às cargas e vazões calculadas, nas condições de projeto \
         adotadas.</p>",
        br(r.simultaneo.tr, 2),
        br(r.simultaneo.kcal_h, 0),
        r.simultaneo.hora,
        br(r.soma_picos_tr, 2),
        br(r.ar_externo_m3h, 0),
        br(r.exaustao_m3h, 0)
    ));
    if !r.alertas.is_empty() {
        h.push_str(&format!(
            "<p class=\"erro\">Há {} pendência(s) listada(s) neste memorial ({} impeditiva(s)) a resolver antes da \
             emissão final.</p>",
            r.alertas.len(),
            erros
        ));
    }
    let o = &p.obra;
    let local = if o.cidade.is_empty() {
        String::new()
    } else {
        format!("{}, ", esc(&o.cidade))
    };
    h.push_str(&format!(
        "<div class=\"assinatura\"><p>{local}{}</p><div class=\"linha-assinatura\"></div><p><b>{}</b><br>Responsável \
         técnico — CREA {}<br>ART {}</p></div>",
        hoje(),
        esc(if o.responsavel.is_empty() { "Responsável técnico" } else { &o.responsavel }),
        esc(&o.crea),
        esc(&o.art)
    ));
}
