//! Carta psicrométrica do projeto, em SVG: curvas de umidade relativa de 10 % a 100 %, linhas de
//! entalpia e os pontos do processo de resfriamento: externo (E), interno (I), mistura (M) e
//! insuflamento (S), ligados como no ciclo E → M ← I, M → S (serpentina), S → I (ambiente).
//!
//! As curvas saem do mesmo `hvac-psy` do cálculo, na pressão atmosférica do local: a carta muda
//! com a altitude, como deve.

use crate::formato::br;
use crate::secoes::{cabecalho, linha};
use hvac_calc::ResultadoProjeto;
use hvac_model::Projeto;
use hvac_psy::{estado_em, pressao_saturacao};

/// Faixas da carta: bulbo seco (°C) e umidade absoluta (g/kg).
const T_MIN: f64 = 0.0;
const T_MAX: f64 = 50.0;
const W_MAX: f64 = 30.0;
/// Área do gráfico dentro do SVG (px): esquerda, topo, largura, altura.
const X0: f64 = 50.0;
const Y0: f64 = 20.0;
const LARG: f64 = 620.0;
const ALT: f64 = 400.0;

/// Um ponto do processo.
#[derive(Debug, Clone, PartialEq)]
pub struct PontoCarta {
    /// Letra no gráfico.
    pub letra: &'static str,
    /// Nome na tabela.
    pub nome: &'static str,
    /// Bulbo seco (°C).
    pub tbs: f64,
    /// Umidade relativa (%).
    pub ur: f64,
    /// Umidade absoluta (g/kg).
    pub w_g_kg: f64,
    /// Entalpia (kcal/kg).
    pub entalpia: f64,
}

/// Umidade absoluta (g/kg) em `t` °C e `ur` % na pressão `p` (Pa).
fn w(t: f64, ur: f64, p: f64) -> f64 {
    let pv = ur / 100.0 * pressao_saturacao(t);
    pv / (p - pv) * 18.016 / 28.96 * 1000.0
}

fn x(t: f64) -> f64 {
    X0 + (t - T_MIN) / (T_MAX - T_MIN) * LARG
}

fn y(w_g_kg: f64) -> f64 {
    Y0 + ALT - w_g_kg.min(W_MAX) / W_MAX * ALT
}

/// Os pontos do processo: externo, interno, insuflamento e a mistura pela proporção de ar externo
/// no insuflamento simultâneo do projeto (sem insuflamento calculado, sem mistura).
pub fn pontos(p: &Projeto, r: &ResultadoProjeto) -> Vec<PontoCarta> {
    let c = &p.clima;
    let pa = c.pressao_pa;
    let ponto = |letra, nome, t: f64, ur: f64| {
        let e = estado_em(t, ur, pa);
        PontoCarta {
            letra,
            nome,
            tbs: t,
            ur,
            w_g_kg: e.w * 1000.0,
            entalpia: e.entalpia,
        }
    };
    let ext = ponto("E", "Externo", c.tbs_ext, c.ur_ext);
    let int = ponto("I", "Interno", c.tbs_int, c.ur_int);
    let ins = ponto("S", "Insuflamento", c.tbs_insuflamento, c.ur_insuflamento);
    let insuflamento: f64 = r
        .ambientes
        .iter()
        .filter_map(|a| a.carga.as_ref())
        .map(|k| k.pico.insuflamento_max_m3h)
        .sum();
    let mut v = vec![ext.clone(), int.clone()];
    if insuflamento > 0.0 {
        // fração de ar externo na mistura (limitada a 100 %: sistema só de ar externo)
        let f = (r.ar_externo_m3h / insuflamento).clamp(0.0, 1.0);
        let t = int.tbs + f * (ext.tbs - int.tbs);
        let wm = int.w_g_kg + f * (ext.w_g_kg - int.w_g_kg);
        // a UR da mistura vem do w e da temperatura misturados
        let pv = wm / 1000.0 * pa / (18.016 / 28.96 + wm / 1000.0);
        let ur = (pv / pressao_saturacao(t) * 100.0).clamp(0.0, 100.0);
        v.push(ponto("M", "Mistura", t, ur));
    }
    v.push(ins);
    v
}

/// A carta em SVG (para a tela e para o memorial).
pub fn svg(p: &Projeto, r: &ResultadoProjeto) -> String {
    let pa = p.clima.pressao_pa;
    let mut s = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {} {}\" font-family=\"Segoe UI, Arial, sans-serif\" font-size=\"10\">",
        X0 + LARG + 40.0,
        Y0 + ALT + 40.0
    );
    s.push_str(&format!("<rect x=\"{X0}\" y=\"{Y0}\" width=\"{LARG}\" height=\"{ALT}\" fill=\"white\" stroke=\"#333\"/>"));
    // as curvas ficam recortadas na área do gráfico
    s.push_str(&format!("<clipPath id=\"area-carta\"><rect x=\"{X0}\" y=\"{Y0}\" width=\"{LARG}\" height=\"{ALT}\"/></clipPath>"));
    // grade de temperatura e de umidade absoluta
    for t in (0..=50).step_by(5) {
        let xt = x(t as f64);
        s.push_str(&format!(
            "<line x1=\"{xt:.1}\" y1=\"{Y0}\" x2=\"{xt:.1}\" y2=\"{}\" stroke=\"#e3e3e3\"/>",
            Y0 + ALT
        ));
        s.push_str(&format!(
            "<text x=\"{xt:.1}\" y=\"{}\" text-anchor=\"middle\">{t}</text>",
            Y0 + ALT + 14.0
        ));
    }
    for wg in (0..=30).step_by(5) {
        let yw = y(wg as f64);
        s.push_str(&format!(
            "<line x1=\"{X0}\" y1=\"{yw:.1}\" x2=\"{}\" y2=\"{yw:.1}\" stroke=\"#e3e3e3\"/>",
            X0 + LARG
        ));
        s.push_str(&format!(
            "<text x=\"{}\" y=\"{:.1}\">{wg}</text>",
            X0 + LARG + 6.0,
            yw + 3.0
        ));
    }
    s.push_str("<g clip-path=\"url(#area-carta)\">");
    curvas(&mut s, pa);
    s.push_str("</g>");
    processo(&mut s, &pontos(p, r));
    s.push_str(&format!(
        "<text x=\"{}\" y=\"{}\" text-anchor=\"middle\">Temperatura de bulbo seco (°C)</text>\
         <text transform=\"translate({} {}) rotate(90)\" text-anchor=\"middle\">Umidade absoluta (g/kg de ar seco)</text>\
         <text x=\"{}\" y=\"{}\" fill=\"#555\">Pressão {} kPa</text></svg>",
        X0 + LARG / 2.0,
        Y0 + ALT + 30.0,
        X0 + LARG + 30.0,
        Y0 + ALT / 2.0,
        X0 + 6.0,
        Y0 + 14.0,
        br(pa / 1000.0, 2)
    ));
    s
}

/// Curvas de umidade relativa (10 % a 100 %) e linhas de entalpia constante.
fn curvas(s: &mut String, pa: f64) {
    for ur in (10..=100).step_by(10) {
        let pts: Vec<String> = (0..=100)
            .map(|i| T_MIN + i as f64 * 0.5)
            .take_while(|&t| w(t, ur as f64, pa) <= W_MAX)
            .map(|t| format!("{:.1},{:.1}", x(t), y(w(t, ur as f64, pa))))
            .collect();
        let (cor, larg) = if ur == 100 {
            ("#222", 1.6)
        } else {
            ("#9bb", 0.7)
        };
        s.push_str(&format!(
            "<polyline points=\"{}\" fill=\"none\" stroke=\"{cor}\" stroke-width=\"{larg}\"/>",
            pts.join(" ")
        ));
        // o rótulo vai a 38 °C, se a curva ainda estiver dentro da carta ali
        let wl = w(38.0, ur as f64, pa);
        if ur < 100 && wl < W_MAX - 1.0 {
            s.push_str(&format!(
                "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"#577\" font-size=\"8\" dx=\"2\" dy=\"-2\">{ur}%</text>",
                x(38.0),
                y(wl)
            ));
        }
    }
    // entalpia constante (kcal/kg): h = 0,24 t + w (597,3 + 0,441 t), com w em kg/kg
    for hk in (5..=30).step_by(5) {
        let hk = hk as f64;
        let w_em = |t: f64| (hk - 0.24 * t) / (597.3 + 0.441 * t) * 1000.0;
        // de onde corta a saturação até w = 0
        let t_fim = hk / 0.24;
        let t_ini = (0..=500)
            .map(|i| i as f64 * 0.1)
            .find(|&t| w_em(t) <= w(t, 100.0, pa))
            .unwrap_or(0.0);
        // só as linhas que nascem dentro da carta (abaixo do topo)
        if t_ini >= T_MAX || w_em(t_ini) > W_MAX - 1.0 {
            continue;
        }
        let t2 = t_fim.min(T_MAX);
        s.push_str(&format!(
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#d9c7a0\" stroke-dasharray=\"4 3\"/>\
             <text x=\"{:.1}\" y=\"{:.1}\" fill=\"#a08040\" font-size=\"8\" text-anchor=\"end\">{} kcal/kg</text>",
            x(t_ini),
            y(w_em(t_ini)),
            x(t2),
            y(w_em(t2).max(0.0)),
            x(t_ini) - 2.0,
            y(w_em(t_ini)) - 2.0,
            hk
        ));
    }
}

/// Os pontos e as linhas do processo.
fn processo(s: &mut String, v: &[PontoCarta]) {
    let achar = |l: &str| v.iter().find(|p| p.letra == l);
    let seta = |s: &mut String, a: &PontoCarta, b: &PontoCarta| {
        s.push_str(&format!(
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#c0392b\" stroke-width=\"1.4\"/>",
            x(a.tbs),
            y(a.w_g_kg),
            x(b.tbs),
            y(b.w_g_kg)
        ));
    };
    if let (Some(e), Some(i), Some(sup)) = (achar("E"), achar("I"), achar("S")) {
        match achar("M") {
            Some(m) => {
                seta(s, e, m);
                seta(s, i, m);
                seta(s, m, sup);
            }
            None => seta(s, e, sup),
        }
        seta(s, sup, i);
    }
    for p in v {
        s.push_str(&format!(
            "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"4\" fill=\"#c0392b\"/><text x=\"{:.1}\" y=\"{:.1}\" font-weight=\"700\" font-size=\"12\">{}</text>",
            x(p.tbs),
            y(p.w_g_kg),
            x(p.tbs) + 6.0,
            y(p.w_g_kg) - 6.0,
            p.letra
        ));
    }
}

/// A seção do memorial: a carta e a tabela dos pontos.
pub fn secao(h: &mut String, p: &Projeto, r: &ResultadoProjeto) {
    h.push_str(
        "<p>Processo de resfriamento e desumidificação na carta psicrométrica, na pressão atmosférica do local. \
         A mistura (M) usa a proporção entre o ar externo total e a vazão de insuflamento dos ambientes.</p>",
    );
    h.push_str(&format!("<div class=\"carta\">{}</div>", svg(p, r)));
    cabecalho(
        h,
        &[
            ("Ponto", false),
            ("TBS (°C)", true),
            ("UR (%)", true),
            ("w (g/kg)", true),
            ("h (kcal/kg)", true),
        ],
    );
    for pt in pontos(p, r) {
        linha(
            h,
            &[
                (&format!("{} — {}", pt.letra, pt.nome), false),
                (&br(pt.tbs, 1), true),
                (&br(pt.ur, 0), true),
                (&br(pt.w_g_kg, 2), true),
                (&br(pt.entalpia, 2), true),
            ],
        );
    }
    h.push_str("</tbody></table>");
}
