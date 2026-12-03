//! O arquivo de projeto `.enghvac`: um banco SQLite com três tabelas.
//!
//! | Tabela | Conteúdo |
//! | --- | --- |
//! | `meta` | chave/valor: versão do formato, programa que gravou, data |
//! | `projeto` | uma linha: o [`Projeto`] inteiro em JSON |
//! | `historico` | os estados anteriores (desfazer), do mais antigo ao mais novo, com a descrição |
//!
//! Guardar o projeto em JSON dentro do SQLite dá o melhor dos dois: o formato muda junto com os
//! tipos do `hvac-model` (sem migração de colunas a cada campo novo) e a gravação é uma transação,
//! que não deixa arquivo pela metade se o programa fechar no meio. A versão do formato fica em
//! `meta`; um arquivo de versão mais nova que este programa é recusado com uma mensagem clara.

use hvac_model::{Projeto, VERSAO_FORMATO};
use rusqlite::{params, Connection, OpenFlags};
use std::path::Path;

/// Extensão do arquivo de projeto.
pub const EXTENSAO: &str = "enghvac";
/// Quantos estados anteriores o arquivo guarda.
pub const LIMITE_HISTORICO: usize = 50;

/// Erros de leitura e gravação.
#[derive(Debug, thiserror::Error)]
pub enum ErroArquivo {
    /// Erro do SQLite (arquivo corrompido, disco cheio, sem permissão).
    #[error("Não consegui ler ou gravar o arquivo: {0}")]
    Banco(#[from] rusqlite::Error),
    /// O JSON do projeto não lê (arquivo de outro programa ou corrompido).
    #[error("O arquivo não é um projeto do Eng HVAC válido: {0}")]
    Formato(String),
    /// O arquivo foi gravado por uma versão mais nova do Eng HVAC.
    #[error("Este projeto foi gravado por uma versão mais nova do Eng HVAC (formato {0}); atualize o programa para abrir")]
    VersaoNova(u32),
}

/// Um estado anterior do projeto (para desfazer).
#[derive(Debug, Clone, PartialEq)]
pub struct Estado {
    /// O que a alteração fez ("Desenhar contorno de Sala 1").
    pub descricao: String,
    /// O projeto antes da alteração.
    pub projeto: Projeto,
}

/// O que se lê de um arquivo.
#[derive(Debug, Clone, PartialEq)]
pub struct Arquivo {
    /// O projeto.
    pub projeto: Projeto,
    /// Os estados anteriores, do mais antigo ao mais novo.
    pub historico: Vec<Estado>,
}

const ESQUEMA: &str = "
    CREATE TABLE IF NOT EXISTS meta (chave TEXT PRIMARY KEY, valor TEXT NOT NULL);
    CREATE TABLE IF NOT EXISTS projeto (id INTEGER PRIMARY KEY CHECK (id = 1), json TEXT NOT NULL);
    CREATE TABLE IF NOT EXISTS historico (seq INTEGER PRIMARY KEY, descricao TEXT NOT NULL, json TEXT NOT NULL);
";

fn json(p: &Projeto) -> Result<String, ErroArquivo> {
    serde_json::to_string(p).map_err(|e| ErroArquivo::Formato(e.to_string()))
}

fn ler_json(s: &str) -> Result<Projeto, ErroArquivo> {
    serde_json::from_str(s).map_err(|e| ErroArquivo::Formato(e.to_string()))
}

/// Grava o projeto e os últimos [`LIMITE_HISTORICO`] estados do histórico.
pub fn salvar(caminho: &Path, projeto: &Projeto, historico: &[Estado]) -> Result<(), ErroArquivo> {
    let mut c = Connection::open(caminho)?;
    c.execute_batch(ESQUEMA)?;
    let t = c.transaction()?;
    let meta = [
        ("versao_formato", VERSAO_FORMATO.to_string()),
        (
            "programa",
            format!("Eng HVAC {}", env!("CARGO_PKG_VERSION")),
        ),
        ("salvo_em", chrono::Local::now().to_rfc3339()),
    ];
    for (k, v) in meta {
        t.execute(
            "INSERT OR REPLACE INTO meta (chave, valor) VALUES (?1, ?2)",
            params![k, v],
        )?;
    }
    t.execute(
        "INSERT OR REPLACE INTO projeto (id, json) VALUES (1, ?1)",
        params![json(projeto)?],
    )?;
    t.execute("DELETE FROM historico", [])?;
    let inicio = historico.len().saturating_sub(LIMITE_HISTORICO);
    for (i, e) in historico[inicio..].iter().enumerate() {
        t.execute(
            "INSERT INTO historico (seq, descricao, json) VALUES (?1, ?2, ?3)",
            params![i as i64, e.descricao, json(&e.projeto)?],
        )?;
    }
    t.commit()?;
    Ok(())
}

/// Abre um projeto gravado.
pub fn abrir(caminho: &Path) -> Result<Arquivo, ErroArquivo> {
    let c = Connection::open_with_flags(caminho, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let versao: u32 = c
        .query_row(
            "SELECT valor FROM meta WHERE chave = 'versao_formato'",
            [],
            |r| r.get::<_, String>(0),
        )
        .map_err(|_| ErroArquivo::Formato("sem a tabela meta".into()))?
        .parse()
        .map_err(|_| ErroArquivo::Formato("versão do formato ilegível".into()))?;
    if versao > VERSAO_FORMATO {
        return Err(ErroArquivo::VersaoNova(versao));
    }
    let texto: String = c.query_row("SELECT json FROM projeto WHERE id = 1", [], |r| r.get(0))?;
    let mut projeto = ler_json(&texto)?;
    // formatos antigos: aqui entram as migrações quando VERSAO_FORMATO subir
    projeto.versao_formato = VERSAO_FORMATO;
    let mut st = c.prepare("SELECT descricao, json FROM historico ORDER BY seq")?;
    let linhas = st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
    let mut historico = Vec::new();
    for l in linhas {
        let (descricao, j) = l?;
        historico.push(Estado {
            descricao,
            projeto: ler_json(&j)?,
        });
    }
    Ok(Arquivo { projeto, historico })
}

#[cfg(test)]
mod testes {
    use super::*;
    use hvac_model::Ambiente;

    fn temporario(nome: &str) -> std::path::PathBuf {
        let p = std::env::temp_dir().join(format!(
            "hvac-store-{}-{nome}.{EXTENSAO}",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&p);
        p
    }

    #[test]
    fn grava_e_le_igual() {
        let caminho = temporario("ida-e-volta");
        let mut p = Projeto::default();
        p.obra.obra = "Laboratório".into();
        let id = p.novo_id();
        p.ambientes.push(Ambiente {
            id,
            nome: "Sala 1".into(),
            ..Ambiente::default()
        });
        let hist = vec![Estado {
            descricao: "Criar ambiente".into(),
            projeto: Projeto::default(),
        }];
        salvar(&caminho, &p, &hist).unwrap();
        // gravar de novo por cima substitui, não duplica
        salvar(&caminho, &p, &hist).unwrap();
        let a = abrir(&caminho).unwrap();
        assert_eq!(a.projeto, p);
        assert_eq!(a.historico, hist);
        let _ = std::fs::remove_file(&caminho);
    }

    #[test]
    fn historico_guarda_so_os_ultimos() {
        let caminho = temporario("limite");
        let hist: Vec<Estado> = (0..LIMITE_HISTORICO + 10)
            .map(|i| Estado {
                descricao: format!("passo {i}"),
                projeto: Projeto::default(),
            })
            .collect();
        salvar(&caminho, &Projeto::default(), &hist).unwrap();
        let a = abrir(&caminho).unwrap();
        assert_eq!(a.historico.len(), LIMITE_HISTORICO);
        assert_eq!(
            a.historico.last().unwrap().descricao,
            format!("passo {}", LIMITE_HISTORICO + 9)
        );
        let _ = std::fs::remove_file(&caminho);
    }

    #[test]
    fn versao_mais_nova_e_recusada() {
        let caminho = temporario("nova");
        salvar(&caminho, &Projeto::default(), &[]).unwrap();
        let c = Connection::open(&caminho).unwrap();
        c.execute(
            "UPDATE meta SET valor = '999' WHERE chave = 'versao_formato'",
            [],
        )
        .unwrap();
        drop(c);
        assert!(matches!(abrir(&caminho), Err(ErroArquivo::VersaoNova(999))));
        let _ = std::fs::remove_file(&caminho);
    }

    #[test]
    fn arquivo_que_nao_e_projeto() {
        let caminho = temporario("lixo");
        std::fs::write(&caminho, b"isto nao e sqlite").unwrap();
        assert!(abrir(&caminho).is_err());
        let _ = std::fs::remove_file(&caminho);
    }
}
