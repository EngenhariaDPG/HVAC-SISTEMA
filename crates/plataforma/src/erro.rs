//! Erro padrão do Eng HVAC. Toda função pública dos módulos devolve [`Resultado<T>`].
//!
//! As telas recebem sempre `{ tipo, mensagem, campo? }` ([`ErroApi`], contrato em `eng-protocolo`).
//! As mensagens são escritas para o engenheiro ler: dizem o que houve e o que fazer.

/// Resultado padrão de toda operação do Eng.
pub type Resultado<T> = Result<T, Erro>;

/// Os erros que uma operação do Eng pode devolver.
#[derive(Debug, thiserror::Error)]
pub enum Erro {
    /// Registro procurado não existe (ou está arquivado). O texto é o nome da entidade. A mensagem
    /// não depende do gênero do nome ("Ordem de serviço não encontrado(a)" ficava estranho; 0.9).
    #[error("Não achei este registro ({0}); ele pode ter sido arquivado")]
    NaoEncontrado(String),
    /// Um campo do formulário está errado; `campo` diz qual (a tela destaca ele).
    #[error("{mensagem}")]
    Validacao {
        /// Nome do campo como a tela conhece (vazio quando não é um campo só).
        campo: String,
        /// Mensagem para o engenheiro.
        mensagem: String,
    },
    /// Regra de cálculo ou de projeto que impede a operação, com a explicação.
    #[error("{0}")]
    Regra(String),
    /// Nome de comando que nenhum módulo registrou.
    #[error("Comando desconhecido: {0}")]
    ComandoDesconhecido(String),
    /// Argumentos de um comando com tipo ou formato errado.
    #[error("Parâmetros inválidos: {0}")]
    Parametros(String),
    /// Falha ao ler ou gravar arquivo.
    #[error("Erro de arquivo: {0}")]
    Io(String),
}

impl From<std::io::Error> for Erro {
    fn from(e: std::io::Error) -> Self {
        Erro::Io(e.to_string())
    }
}

impl Erro {
    /// Atalho para [`Erro::Validacao`].
    pub fn validacao(campo: &str, mensagem: impl Into<String>) -> Self {
        Erro::Validacao {
            campo: campo.into(),
            mensagem: mensagem.into(),
        }
    }

    /// Código estável do tipo de erro, usado pelas telas para decidir o que mostrar.
    pub fn tipo(&self) -> &'static str {
        match self {
            Erro::NaoEncontrado(_) => "nao_encontrado",
            Erro::Validacao { .. } => "validacao",
            Erro::Regra(_) => "regra",
            Erro::ComandoDesconhecido(_) => "comando_desconhecido",
            Erro::Parametros(_) => "parametros",
            Erro::Io(_) => "arquivo",
        }
    }
}

/// Erro como chega às telas: `{ tipo, mensagem, campo? }`.
#[derive(Debug, serde::Serialize, serde::Deserialize, Clone, PartialEq)]
pub struct ErroApi {
    /// Tipo do erro (`validacao`, `nao_encontrado`, `regra`, `arquivo`…).
    pub tipo: String,
    /// Mensagem para o usuário.
    pub mensagem: String,
    /// Campo recusado, quando o erro é de validação.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub campo: Option<String>,
}

impl ErroApi {
    /// Erro com tipo e mensagem, sem campo.
    pub fn novo(tipo: &str, mensagem: impl Into<String>) -> Self {
        ErroApi {
            tipo: tipo.into(),
            mensagem: mensagem.into(),
            campo: None,
        }
    }
}

impl std::fmt::Display for ErroApi {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.mensagem)
    }
}

impl From<&Erro> for ErroApi {
    fn from(e: &Erro) -> Self {
        ErroApi {
            tipo: e.tipo().into(),
            mensagem: e.to_string(),
            campo: match e {
                Erro::Validacao { campo, .. } if !campo.is_empty() => Some(campo.clone()),
                _ => None,
            },
        }
    }
}

impl From<Erro> for ErroApi {
    fn from(e: Erro) -> Self {
        ErroApi::from(&e)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn erro_para_a_tela() {
        let api = ErroApi::from(Erro::validacao("cnpj", "CNPJ inválido"));
        assert_eq!(api.tipo, "validacao");
        assert_eq!(api.campo.as_deref(), Some("cnpj"));
        let api = ErroApi::from(Erro::Regra("não pode".into()));
        assert_eq!(api.campo, None);
    }
}
