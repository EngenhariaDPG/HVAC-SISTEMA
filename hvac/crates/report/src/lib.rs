//! Saídas em texto do projeto: o memorial de cálculo e as tabelas.
//!
//! O memorial é **um HTML só**, com o estilo embutido e pronto para imprimir em A4: a tela mostra
//! a prévia e o botão "Imprimir / salvar PDF" usa a impressão do próprio Windows. Assim não há
//! programa de PDF a instalar, e o mesmo HTML serve de base para o `.tex` do Eng LaTeX e o
//! `.docx` das próximas fases.
//!
//! O memorial ([`memorial`]) é um documento técnico completo: capa, sumário, objetivo, normas
//! usadas, premissas, metodologia com as equações, o cálculo de cada ambiente com a memória
//! (fórmula e valores substituídos de cada componente no pico), resumo, equipamentos, dutos,
//! sistemas especiais, pendências, conclusão e assinatura.

mod ambiente;
mod capa;
mod carta;
mod estilo;
mod formato;
mod secoes;
mod secoes_centrais;
mod secoes_especiais;
mod secoes_redes;

pub use formato::{br, esc};

use hvac_calc::ResultadoProjeto;
use hvac_model::Projeto;

/// A carta psicrométrica do projeto em SVG (pontos externo, interno, mistura e insuflamento).
pub fn carta_psicrometrica(p: &Projeto, r: &ResultadoProjeto) -> String {
    carta::svg(p, r)
}

/// Uma seção numerada do memorial: o título e o corpo (vazio = a seção não entra).
type Secao = (String, String);

/// Escreve uma seção com `f` num texto à parte; devolve-a só se tiver conteúdo.
fn secao(titulo: &str, f: impl FnOnce(&mut String)) -> Option<Secao> {
    let mut corpo = String::new();
    f(&mut corpo);
    (!corpo.is_empty()).then(|| (titulo.to_string(), corpo))
}

/// O memorial de cálculo completo, em HTML.
///
/// Ordem: capa, sumário, objetivo, normas, premissas, metodologia, cálculo por ambiente, resumo,
/// equipamentos, dutos, VRF, água gelada, escadas, cozinhas, conferência no EnergyPlus, pendências e conclusão. As
/// seções sem conteúdo (sem dutos, sem escada…) não entram e a numeração se ajusta.
pub fn memorial(p: &Projeto, r: &ResultadoProjeto) -> String {
    let titulo = if p.obra.obra.is_empty() {
        "Projeto sem nome"
    } else {
        &p.obra.obra
    };
    let secoes: Vec<Secao> = [
        secao("Objetivo e escopo", |h| capa::objetivo(h, p, r)),
        secao("Normas e referências", |h| capa::normas(h, p)),
        secao("Premissas de projeto", |h| secoes::condicoes(h, p)),
        secao("Metodologia", |h| capa::metodologia(h, p)),
        secao("Cálculo por ambiente", |_| {}),
        secao("Resumo das cargas", |h| secoes::resumo(h, r)),
        secao("Processo psicrométrico", |h| carta::secao(h, p, r)),
        secao("Equipamentos, linha frigorígena e dreno", |h| {
            secoes_redes::equipamentos(h, p, r)
        }),
        secao("Redes de dutos", |h| secoes_redes::redes(h, p, r)),
        secao("Sistemas VRF", |h| secoes_centrais::vrf(h, r)),
        secao("Água gelada", |h| secoes_centrais::agua(h, r)),
        secao("Pressurização de escadas de segurança", |h| {
            secoes_especiais::escadas(h, p, r)
        }),
        secao("Exaustão de cozinhas profissionais", |h| {
            secoes_especiais::coifas(h, p, r)
        }),
        secao("Conferência por simulação (EnergyPlus)", |h| {
            secoes_redes::simulacao(h, p)
        }),
        secao("Pendências", |h| secoes::alertas(h, r)),
        secao("Conclusão", |h| capa::encerramento(h, p, r)),
    ]
    .into_iter()
    .enumerate()
    .filter_map(|(i, s)| {
        // o cálculo por ambiente é montado à parte (precisa do número da seção)
        if i == 4 {
            Some(("Cálculo por ambiente".to_string(), String::new()))
        } else {
            s
        }
    })
    .collect();
    let mut h = String::with_capacity(128 * 1024);
    h.push_str(
        "<!DOCTYPE html><html lang=\"pt-BR\"><head><meta charset=\"utf-8\"><title>Memorial — ",
    );
    h.push_str(&esc(titulo));
    let css = estilo::css(
        &p.memorial,
        &format!("Memorial de cálculo — {}", esc(titulo)),
    );
    h.push_str(&format!("</title><style>{css}</style></head><body>"));
    capa::capa(&mut h, p);
    let titulos: Vec<String> = secoes.iter().map(|(t, _)| t.clone()).collect();
    capa::sumario(&mut h, &titulos);
    for (i, (t, corpo)) in secoes.iter().enumerate() {
        h.push_str(&format!("<h2 id=\"s{}\">{}. {}</h2>", i + 1, i + 1, esc(t)));
        if t == "Cálculo por ambiente" {
            for (k, (a, ra)) in p.ambientes.iter().zip(&r.ambientes).enumerate() {
                ambiente::ambiente(
                    &mut h,
                    &format!("{}.{}", i + 1, k + 1),
                    k == 0,
                    p.categoria(&a.tipo_uso)
                        .map_or(a.tipo_uso.as_str(), |c| c.nome.as_str()),
                    a,
                    ra,
                );
            }
        } else {
            h.push_str(corpo);
        }
    }
    h.push_str("</body></html>");
    h
}

/// A tabela-resumo por ambiente em CSV (separador `;` e vírgula decimal, como o Excel brasileiro
/// abre direto).
pub fn resumo_csv(p: &Projeto, r: &ResultadoProjeto) -> String {
    let mut s = String::from(
        "Ambiente;Tipo de uso;Área (m²);Pessoas;Carga (kcal/h);Carga (TR);m²/TR;Hora do pico;Insuflamento (m³/h);Ar externo (m³/h);Exaustão (m³/h)\n",
    );
    for (a, ra) in p.ambientes.iter().zip(&r.ambientes) {
        let campo = |t: &str| t.replace(';', ",");
        let (kcal, tr, hora, insu) = match &ra.carga {
            Some(c) => (
                br(c.pico.total_kcal_h, 0),
                br(c.pico.tr, 2),
                c.pico.hora.to_string(),
                br(c.pico.insuflamento_max_m3h, 0),
            ),
            None => (String::new(), String::new(), String::new(), String::new()),
        };
        s.push_str(&format!(
            "{};{};{};{};{kcal};{tr};{};{hora};{insu};{};{}\n",
            campo(&a.nome),
            campo(&a.tipo_uso),
            br(ra.levantamento.area_piso_m2, 2),
            br(a.pessoas.quantidade, 0),
            ra.m2_por_tr.map(|v| br(v, 1)).unwrap_or_default(),
            br(ra.ar.adotado_m3h, 0),
            br(ra.ar.exaustao_m3h, 0),
        ));
    }
    s
}

#[cfg(test)]
mod testes;
