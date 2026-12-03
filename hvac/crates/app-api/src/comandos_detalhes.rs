//! Comandos da biblioteca de detalhes típicos: importar um DXF para o cadastro (vale para todos
//! os projetos), excluir do cadastro e escolher quais entram nas folhas do projeto.
//!
//! Escolher um detalhe do cadastro copia o desenho para dentro do projeto: o arquivo .enghvac
//! abre igual em outra máquina, mesmo sem aquele cadastro.

use crate::{Hvac, Painel};
use eng_plataforma::comando::Registro;
use eng_plataforma::erro::Erro;
use hvac_model::{Cadastro, DetalheEscolhido, DetalheTipico, TextoDetalhe};

/// Registra os comandos deste arquivo no módulo `hvac`.
pub fn registrar(r: &mut Registro<Hvac>, modulo: &'static str) {
    r.registrar::<HvacImportarDetalhe>(modulo)
        .registrar::<HvacExcluirDetalhe>(modulo)
        .registrar::<HvacDefinirDetalhes>(modulo);
}

/// O desenho de um DXF como detalhe: em milímetros, com a origem no canto de baixo à esquerda.
pub fn detalhe_do_dxf(texto: &str, titulo: &str) -> Result<DetalheTipico, Erro> {
    let lido = hvac_io_dxf::ler(texto).map_err(|e| Erro::Regra(e.to_string()))?;
    if lido.linhas.is_empty() && lido.textos.is_empty() {
        return Err(Erro::Regra("O DXF não tem linhas nem textos".into()));
    }
    let xs = lido
        .linhas
        .iter()
        .flat_map(|l| [l[0], l[2]])
        .chain(lido.textos.iter().map(|t| t.x));
    let ys = lido
        .linhas
        .iter()
        .flat_map(|l| [l[1], l[3]])
        .chain(lido.textos.iter().map(|t| t.y));
    let (x0, y0) = (xs.fold(f64::MAX, f64::min), ys.fold(f64::MAX, f64::min));
    let mm = |v: f64, o: f64| (v - o) * 1000.0;
    Ok(DetalheTipico {
        id: 0,
        titulo: titulo.trim().to_string(),
        nota: String::new(),
        escala: "SEM ESCALA".into(),
        linhas: lido
            .linhas
            .iter()
            .map(|l| [mm(l[0], x0), mm(l[1], y0), mm(l[2], x0), mm(l[3], y0)])
            .collect(),
        textos: lido
            .textos
            .iter()
            .map(|t| TextoDetalhe {
                x: mm(t.x, x0),
                y: mm(t.y, y0),
                altura: t.altura * 1000.0,
                rotacao: t.rotacao,
                texto: t.texto.clone(),
            })
            .collect(),
    })
}

comando!(
    /// Importa um DXF como detalhe típico do cadastro (um arquivo = um detalhe).
    HvacImportarDetalhe, "hvac_importar_detalhe", Cadastro, {
        /// Caminho do .dxf.
        caminho: String,
        /// Título do detalhe.
        titulo: String,
    }, |s, h| {
        // UTF-8 ou Latin-1 (DXF antigo do AutoCAD), como na planta de fundo
        let texto = crate::comandos::ler_texto(std::path::Path::new(&s.caminho))?;
        let titulo = if s.titulo.trim().is_empty() {
            std::path::Path::new(&s.caminho).file_stem().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()
        } else {
            s.titulo
        };
        let mut d = detalhe_do_dxf(&texto, &titulo)?;
        h.alterar_cadastro(|c| {
            c.proximo_id = c.proximo_id.max(1);
            d.id = c.proximo_id;
            c.proximo_id += 1;
            c.detalhes.push(d);
            Ok(())
        })
    }
);
comando!(
    /// Exclui um detalhe do cadastro (os projetos que já têm a cópia continuam com ela).
    HvacExcluirDetalhe, "hvac_excluir_detalhe", Cadastro, {
        /// Id.
        id: u64,
    }, |s, h| h.alterar_cadastro(|c| {
        c.detalhes.retain(|d| d.id != s.id);
        Ok(())
    })
);
comando!(
    /// Os detalhes das folhas do projeto, na ordem.
    HvacDefinirDetalhes, "hvac_definir_detalhes", Painel, {
        /// A lista.
        detalhes: Vec<DetalheEscolhido>,
    }, |s, h| h.alterar("Alterar detalhes típicos", |p| {
        p.folhas.detalhes = s.detalhes;
        Ok(())
    })
);
