//! Leitura da planta de fundo em DXF.
//!
//! A planta só serve de **fundo** para o usuário desenhar o contorno dos ambientes por cima (o
//! programa não tenta reconhecer os ambientes sozinho). Então basta transformar o desenho em
//! segmentos de reta, em metros, cada um com a sua camada (layer):
//! - `LINE`, `LWPOLYLINE`, `POLYLINE`/`VERTEX` (com o arco dos *bulges*), `ARC` e `CIRCLE`
//!   (arcos viram trechos de reta de no máximo 10°);
//! - `INSERT` (blocos de portas, janelas, mobiliário) é expandido com posição, escala e rotação,
//!   até [`PROFUNDIDADE_BLOCOS`] níveis de bloco dentro de bloco;
//! - `TEXT` e `MTEXT` vêm à parte ([`TextoDxf`]): a planta de fundo não usa, os detalhes típicos
//!   importados usam;
//! - cotas e hachuras são ignoradas.
//!
//! A unidade vem do cabeçalho (`$INSUNITS`); sem ela, um desenho com mais de 2 km de extensão é
//! tratado como milímetro (o caso comum das plantas de arquitetura). Só DXF em texto (ASCII);
//! DWG precisa ser salvo como DXF no AutoCAD antes.

mod geometria;
mod leitor;

pub use leitor::ler;

/// Níveis máximos de bloco dentro de bloco.
pub const PROFUNDIDADE_BLOCOS: usize = 6;

/// Erros de leitura do DXF.
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum ErroDxf {
    /// O arquivo é DWG ou DXF binário.
    #[error("O arquivo não é um DXF em texto. No AutoCAD, use Salvar como → DXF (ASCII)")]
    NaoTexto,
    /// O arquivo terminou no meio de uma entidade ou tem código de grupo ilegível.
    #[error("DXF quebrado perto da linha {0}")]
    Quebrado(usize),
}

/// A planta lida.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlantaDxf {
    /// Segmentos `[x1, y1, x2, y2]` em metros.
    pub linhas: Vec<[f64; 4]>,
    /// A camada de cada segmento.
    pub camadas: Vec<String>,
    /// Textos (posição e altura em metros).
    pub textos: Vec<TextoDxf>,
    /// Fator usado para chegar ao metro (0,001 para milímetro).
    pub fator_para_metro: f64,
}

/// Um texto do desenho (TEXT ou MTEXT, sem a formatação).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TextoDxf {
    /// Posição (m).
    pub x: f64,
    /// Posição (m).
    pub y: f64,
    /// Altura da letra (m).
    pub altura: f64,
    /// Rotação (graus).
    pub rotacao: f64,
    /// Conteúdo (linhas separadas por `\n`).
    pub texto: String,
}

impl From<PlantaDxf> for hvac_model::Planta {
    fn from(p: PlantaDxf) -> Self {
        hvac_model::Planta {
            arquivo: String::new(),
            linhas: p.linhas,
            camadas: p.camadas,
            camadas_ocultas: Vec::new(),
            fator_para_metro: p.fator_para_metro,
        }
    }
}

#[cfg(test)]
mod testes;
