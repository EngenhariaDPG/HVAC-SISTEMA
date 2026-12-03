//! Importação da planilha de carga térmica antiga (método Carrier) como projeto do Eng HVAC.
//!
//! A planilha tem uma aba `PROJETO` (nomes dos ambientes a partir da linha 6, coluna B) e uma aba
//! por ambiente (`C1`, `C2`…). As abas têm layouts diferentes, então cada linha é achada pelo
//! **rótulo da coluna A** ("PAREDES EXTERNAS", "PISO", "NO PESSOAS"…), como o extrator do teste de
//! referência (`hvac/ferramentas/extrair_referencia.py`). Cada aba vira um ambiente com **áreas
//! digitadas** (a planilha não tem a planta), com as cargas internas, os perfis e o ar externo dela.
//!
//! Só valores (não fórmulas): o `.xls` guarda o último valor calculado de cada célula. Os erros de
//! fórmula da planilha não vêm junto — o Eng HVAC recalcula pelo método.

mod leitura;

pub use leitura::{importar_grade, Grade};

use hvac_model::Projeto;
use std::path::Path;

/// Erros da importação.
#[derive(Debug, thiserror::Error)]
pub enum ErroPlanilha {
    /// O arquivo não abre como planilha.
    #[error("Não consegui abrir a planilha: {0}")]
    Arquivo(String),
    /// A planilha não tem o formato esperado.
    #[error("A planilha não tem o formato da planilha de carga térmica: {0}")]
    Formato(String),
}

/// Uma grade de células lida pelo calamine (índices a partir de 1, como no Excel).
struct GradeCalamine(calamine::Range<calamine::Data>);

impl Grade for GradeCalamine {
    fn numero(&self, linha: u32, coluna: u32) -> f64 {
        use calamine::{Data, DataType};
        match self
            .0
            .get_value((linha.saturating_sub(1), coluna.saturating_sub(1)))
        {
            Some(Data::Float(f)) => *f,
            Some(Data::Int(i)) => *i as f64,
            Some(d) => d.as_f64().unwrap_or(0.0),
            None => 0.0,
        }
    }

    fn texto(&self, linha: u32, coluna: u32) -> String {
        self.0
            .get_value((linha.saturating_sub(1), coluna.saturating_sub(1)))
            .map(|d| d.to_string().trim().to_string())
            .unwrap_or_default()
    }

    fn linhas(&self) -> u32 {
        self.0.end().map_or(0, |(r, _)| r + 1)
    }
}

/// Importa o arquivo `.xls` ou `.xlsx` da planilha.
pub fn importar(caminho: &Path) -> Result<Projeto, ErroPlanilha> {
    use calamine::{open_workbook_auto, Reader};
    let mut livro =
        open_workbook_auto(caminho).map_err(|e| ErroPlanilha::Arquivo(e.to_string()))?;
    let abas = livro.sheet_names().to_vec();
    let mut grade = |nome: &str| -> Result<Box<dyn Grade>, ErroPlanilha> {
        let r = livro
            .worksheet_range(nome)
            .map_err(|e| ErroPlanilha::Arquivo(format!("{nome}: {e}")))?;
        Ok(Box::new(GradeCalamine(r)))
    };
    let projeto = if abas.iter().any(|a| a == "PROJETO") {
        Some(grade("PROJETO")?)
    } else {
        None
    };
    let mut ambientes = Vec::new();
    let mut i = 1;
    while abas.iter().any(|a| *a == format!("C{i}")) {
        ambientes.push(grade(&format!("C{i}"))?);
        i += 1;
    }
    if ambientes.is_empty() {
        return Err(ErroPlanilha::Formato("não há abas C1, C2…".into()));
    }
    let nome = caminho
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    importar_grade(
        &nome,
        projeto.as_deref(),
        &ambientes.iter().map(|g| g.as_ref()).collect::<Vec<_>>(),
    )
}
