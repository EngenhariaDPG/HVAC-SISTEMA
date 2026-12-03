//! Estilo do memorial: uma base comum (página A4, numeração no rodapé, tabelas, equações, prévia na
//! tela como folhas sobre fundo cinza) e três temas ([`TemaMemorial`]) que mudam fontes, cores e a
//! capa. A cor de destaque é a do projeto (a da empresa); as cores saem impressas no PDF
//! (`print-color-adjust: exact`).

use hvac_model::{ConfigMemorial, TemaMemorial};

/// A cor de destaque, se for um hexadecimal válido (#rgb ou #rrggbb); senão, a de fábrica.
fn cor_valida(c: &str) -> &str {
    let h = c.trim();
    let ok = h.starts_with('#')
        && matches!(h.len(), 4 | 7)
        && h[1..].chars().all(|x| x.is_ascii_hexdigit());
    if ok {
        h
    } else {
        "#0f6e6e"
    }
}

/// Base de todos os temas.
const BASE: &str = "
* { box-sizing: border-box; -webkit-print-color-adjust: exact; print-color-adjust: exact; }
@page { size: A4; margin: 18mm 16mm 20mm 20mm;
  @bottom-left { content: var(--rodape); font: 7.5pt var(--fonte-titulo); color: #777; }
  @bottom-right { content: 'Página ' counter(page) ' de ' counter(pages); font: 7.5pt var(--fonte-titulo); color: #777; } }
@page :first { margin: 0; @bottom-left { content: none; } @bottom-right { content: none; } }
html { background: #fff; }
body { font-family: var(--fonte-texto); font-size: 10.5pt; line-height: 1.5; color: #1b1f23; margin: 0; }
h1, h2, h3, h4, th, .capa, .sumario { font-family: var(--fonte-titulo); }
h2 { font-size: 15pt; font-weight: 600; margin: 0 0 5mm; break-before: page; break-after: avoid; }
h3 { font-size: 11.5pt; font-weight: 600; margin: 7mm 0 2.5mm; break-after: avoid; }
h3.ambiente { break-before: page; }
h3.ambiente.primeiro { break-before: auto; }
h4 { font-size: 10pt; font-weight: 600; margin: 5mm 0 2mm; break-after: avoid; color: #333; }
p { margin: 0 0 2.5mm; text-align: justify; hyphens: auto; }
table { border-collapse: collapse; width: 100%; margin: 2mm 0 5mm; font-size: 8.8pt; line-height: 1.35; }
th, td { padding: 1.4mm 2mm; text-align: left; vertical-align: top; }
th { font-weight: 600; font-size: 8pt; text-transform: uppercase; letter-spacing: 0.02em; }
tr { break-inside: avoid; }
thead { display: table-header-group; }
td.n, th.n { text-align: right; font-variant-numeric: tabular-nums; white-space: nowrap; }
table.horas { font-size: 6.8pt; } table.horas td, table.horas th { padding: 1mm 0.5mm; text-align: center; }
.eq { font-family: 'Cambria Math', Cambria, serif; font-size: 10.5pt; margin: 2mm 0 2mm 6mm; padding: 1.5mm 3mm;
  border-left: 2.5px solid var(--cor); background: var(--cor-fundo); }
.nota { color: #555; font-size: 8.8pt; }
.erro { color: #b3261e; }
.carta { margin: 3mm 0; } .carta svg { width: 100%; height: auto; }
/* capa: página inteira, sem margem (a primeira página não tem margem) */
.capa { height: 297mm; display: flex; flex-direction: column; break-after: page; }
.capa-faixa { padding: 22mm 20mm 0; }
.capa-empresa { font-size: 11pt; font-weight: 600; letter-spacing: 0.08em; text-transform: uppercase; }
.capa-conteudo { flex: 1; display: flex; flex-direction: column; justify-content: center; padding: 0 20mm; }
.capa-topo { letter-spacing: 0.3em; font-size: 9.5pt; font-weight: 600; }
.capa h1 { font-size: 30pt; line-height: 1.15; margin: 3mm 0 4mm; font-weight: 700; }
.capa-obra { font-size: 16pt; margin-bottom: 16mm; }
.ident { width: 70%; font-size: 10pt; }
.ident td { padding: 2.2mm 0; border-bottom: 0.6px solid #d5d9dd; }
.ident td:first-child { width: 42%; color: #667; }
.capa-rodape { padding: 0 20mm 18mm; font-size: 9pt; color: #667; display: flex; justify-content: space-between; }
.sumario h2 { break-before: auto; }
.sumario ul { list-style: none; padding: 0; margin: 0; font-size: 11pt; }
.sumario li { display: flex; padding: 2mm 0; border-bottom: 0.6px dotted #c8cdd2; }
.sumario a { color: inherit; text-decoration: none; }
.sumario .num { width: 10mm; color: var(--cor); font-weight: 700; }
.sumario { break-after: page; }
.assinatura { margin-top: 28mm; text-align: center; break-inside: avoid; }
.linha-assinatura { width: 90mm; margin: 24mm auto 2mm; border-top: 0.8px solid #1b1f23; }
/* na tela (prévia do programa): folhas brancas sobre fundo cinza */
@media screen {
  html { background: #e8eaed; }
  body { width: 210mm; margin: 10mm auto; padding: 18mm 16mm 20mm 20mm; background: #fff; box-shadow: 0 2px 14px rgba(0,0,0,.18); }
  .capa { height: auto; min-height: 250mm; margin: -18mm -16mm 14mm -20mm; }
  h2 { margin-top: 14mm; }
}
";

/// O tema moderno: sem serifa, títulos com barra na cor, cabeçalho de tabela colorido.
const MODERNO: &str = "
:root { --fonte-texto: 'Segoe UI', Calibri, Arial, sans-serif; --fonte-titulo: 'Segoe UI', Calibri, Arial, sans-serif; }
h2 { color: var(--cor); padding-left: 3.5mm; border-left: 4px solid var(--cor); }
h3 { color: #1b1f23; } h3.ambiente { border-bottom: 1.5px solid var(--cor); padding-bottom: 1.5mm; }
th { background: var(--cor); color: #fff; }
td { border-bottom: 0.6px solid #dde1e5; }
tbody tr:nth-child(even) td { background: #f7f9fa; }
td.pico { font-weight: 700; background: var(--cor-fundo) !important; color: var(--cor); }
.capa-faixa { background: var(--cor); color: #fff; padding-bottom: 8mm; }
.capa-topo { color: var(--cor); }
.capa h1 { color: #1b1f23; }
";

/// O tema clássico: serifado, preto e cinza.
const CLASSICO: &str = "
:root { --fonte-texto: Cambria, 'Times New Roman', serif; --fonte-titulo: Cambria, 'Times New Roman', serif; }
h2 { border-bottom: 1.5px solid #1b1f23; padding-bottom: 1.5mm; }
h3.ambiente { border-bottom: 0.8px solid #999; padding-bottom: 1mm; }
th, td { border: 0.6px solid #8a8f94; }
th { background: #eceef0; text-transform: none; letter-spacing: 0; font-size: 8.5pt; }
td.pico { font-weight: 700; background: #f1f1f1; }
.capa { border: 1.5px solid #1b1f23; margin: 0; }
.capa-faixa { border-bottom: 0.8px solid #1b1f23; padding-bottom: 6mm; }
.capa-conteudo { align-items: center; text-align: center; }
.ident { margin: 0 auto; text-align: left; }
.sumario .num { color: #1b1f23; }
.eq { border-left-color: #1b1f23; background: #f5f5f5; }
";

/// O tema corporativo: capa inteira na cor, faixas escuras nos títulos.
const CORPORATIVO: &str = "
:root { --fonte-texto: Calibri, 'Segoe UI', Arial, sans-serif; --fonte-titulo: 'Segoe UI Semibold', 'Segoe UI', Arial, sans-serif; }
h2 { background: var(--cor); color: #fff; padding: 2.5mm 4mm; border-radius: 1.5mm; }
h3.ambiente { background: var(--cor-fundo); color: var(--cor); padding: 2mm 3mm; border-radius: 1mm; }
th { background: #22303c; color: #fff; }
td { border-bottom: 0.6px solid #d5dbe0; }
tbody tr:nth-child(odd) td { background: #f3f6f8; }
td.pico { font-weight: 700; background: var(--cor) !important; color: #fff; }
.capa { background: var(--cor); color: #fff; }
.capa-faixa, .capa-topo, .capa h1, .capa-obra { color: #fff; }
.ident td { color: #fff; background: transparent !important; border-bottom-color: rgba(255,255,255,.35); }
.ident td:first-child { color: rgba(255,255,255,.75); }
.capa-rodape { color: rgba(255,255,255,.8); }
";

/// O CSS completo do memorial com o tema e a cor do projeto e o texto do rodapé.
pub fn css(cfg: &ConfigMemorial, rodape: &str) -> String {
    let cor = cor_valida(&cfg.cor);
    let tema = match cfg.tema {
        TemaMemorial::Moderno => MODERNO,
        TemaMemorial::Classico => CLASSICO,
        TemaMemorial::Corporativo => CORPORATIVO,
    };
    // o rodapé vai numa variável CSS lida pelas caixas de margem da página
    let rodape = rodape.replace(['\'', '\\'], "’");
    format!(
        ":root {{ --cor: {cor}; --cor-fundo: color-mix(in srgb, {cor} 9%, white); --rodape: '{rodape}'; }}{BASE}{tema}"
    )
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn cor_invalida_vira_a_de_fabrica() {
        assert_eq!(cor_valida("#123abc"), "#123abc");
        assert_eq!(cor_valida("vermelho; } body {"), "#0f6e6e");
        let c = css(
            &ConfigMemorial {
                tema: TemaMemorial::Corporativo,
                cor: "#a1b2c3".into(),
            },
            "Obra 'X'",
        );
        assert!(c.contains("--cor: #a1b2c3") && c.contains("Obra ’X’") && c.contains("#22303c"));
    }
}
