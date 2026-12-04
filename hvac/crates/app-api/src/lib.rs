//! A porta única entre as telas e os motores do Eng HVAC.
//!
//! As telas nunca mexem no projeto direto: mandam um **comando** pelo nome (`hvac_criar_ambiente`,
//! `hvac_desfazer`…) com os argumentos em JSON, e recebem de volta o [`Painel`] — o projeto, o
//! resultado do cálculo já refeito e o estado do desfazer. Uma volta só por alteração, e a tela
//! nunca mostra número velho.
//!
//! Toda alteração passa por [`Hvac::alterar`]:
//! 1. copia o projeto e aplica a mudança na cópia;
//! 2. valida a cópia ([`validacao`]); se não passar, nada muda e o erro volta com o campo;
//! 3. guarda o estado anterior na pilha de desfazer e limpa a de refazer;
//! 4. grava o arquivo (o do projeto, ou o de recuperação se ainda não foi salvo).
//!
//! Os comandos ficam em [`comandos`]; os tipos das telas saem deles
//! (`app/src/hvac/gerado/api.ts`, teste `tipos_das_telas_em_dia`).

/// Declara um comando: a struct de entrada e o corpo (síncrono, recebe `s` e `h`).
#[macro_export]
macro_rules! comando {
    ($(#[$m:meta])* $nome:ident, $cmd:literal, $saida:ty, { $($(#[$fm:meta])* $campo:ident: $tipo:ty),* $(,)? }, |$s:ident, $h:ident| $corpo:expr) => {
        $(#[$m])*
        #[derive(Debug, ::serde::Deserialize, ::ts_rs::TS)]
        pub struct $nome {
            $($(#[$fm])* pub $campo: $tipo,)*
        }

        impl ::eng_plataforma::comando::Comando<$crate::Hvac> for $nome {
            const NOME: &'static str = $cmd;
            type Saida = $saida;
            async fn executar(self, app: &$crate::Hvac) -> ::eng_plataforma::erro::Resultado<Self::Saida> {
                #[allow(unused_variables)]
                let $s = self;
                #[allow(unused_variables)]
                let $h = app;
                $corpo
            }
        }
    };
}

pub mod comandos;
mod comandos_catalogo;
mod comandos_centrais;
mod comandos_detalhes;
mod comandos_especiais;
mod comandos_local;
mod comandos_redes;
mod comandos_sim;
pub mod validacao;

use eng_plataforma::erro::{Erro, Resultado};
use hvac_calc::ResultadoProjeto;
use hvac_model::{Cadastro, Projeto};
use hvac_store::Estado;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use ts_rs::TS;

/// Versão do Eng HVAC.
pub const VERSAO: &str = env!("CARGO_PKG_VERSION");
/// Nome do arquivo de recuperação (projeto ainda sem nome), na pasta de configuração.
pub const ARQUIVO_RECUPERACAO: &str = "recuperacao.enghvac";
/// Nome do arquivo do cadastro do usuário, na pasta de configuração.
pub const ARQUIVO_CADASTRO: &str = "cadastro.json";
/// Quantos passos o desfazer guarda na memória.
pub const LIMITE_DESFAZER: usize = 200;

/// O estado do programa aberto.
#[derive(Debug, Default)]
struct Sessao {
    projeto: Projeto,
    caminho: Option<PathBuf>,
    desfazer: Vec<Estado>,
    refazer: Vec<Estado>,
    /// Há alteração desde a última vez que o usuário salvou com nome?
    alterado: bool,
}

/// O que a tela recebe depois de cada comando.
#[derive(Debug, Clone, Serialize, TS)]
pub struct Painel {
    /// O projeto (a planta vai sem as linhas; elas vêm de `hvac_planta`).
    pub projeto: Projeto,
    /// O cálculo do projeto.
    pub resultado: ResultadoProjeto,
    /// Onde o projeto está gravado (`None` = ainda sem nome).
    pub caminho: Option<String>,
    /// Alterado desde o último "Salvar".
    pub alterado: bool,
    /// O que o "Desfazer" vai desfazer.
    pub desfazer: Option<String>,
    /// O que o "Refazer" vai refazer.
    pub refazer: Option<String>,
    /// Quantos segmentos a planta de fundo tem.
    pub linhas_planta: u32,
}

/// O núcleo do Eng HVAC (um por janela).
pub struct Hvac {
    sessao: Mutex<Sessao>,
    cadastro: Mutex<Cadastro>,
    pasta_config: PathBuf,
}

/// Projeto novo com as regras normativas de fábrica.
pub fn projeto_novo() -> Projeto {
    Projeto {
        categorias: hvac_norms::categorias_padrao(),
        ..Projeto::default()
    }
}

fn erro_io(e: impl std::fmt::Display) -> Erro {
    Erro::Io(e.to_string())
}

impl Hvac {
    /// Núcleo com a pasta de configuração (`%APPDATA%\eng-hvac`): lá ficam o cadastro e o
    /// arquivo de recuperação.
    pub fn novo(pasta_config: PathBuf) -> Self {
        let cadastro = std::fs::read_to_string(pasta_config.join(ARQUIVO_CADASTRO))
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        Hvac {
            sessao: Mutex::new(Sessao {
                projeto: projeto_novo(),
                ..Sessao::default()
            }),
            cadastro: Mutex::new(cadastro),
            pasta_config,
        }
    }

    /// A pasta de configuração (cadastro, recuperação, caminho do EnergyPlus).
    pub fn pasta_config(&self) -> &Path {
        &self.pasta_config
    }

    fn sessao(&self) -> std::sync::MutexGuard<'_, Sessao> {
        // um pânico no meio de um comando não pode travar o programa inteiro
        self.sessao.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// O painel do estado atual.
    pub fn painel(&self) -> Painel {
        let s = self.sessao();
        montar_painel(&s, &self.cadastro())
    }

    /// Aplica uma alteração ao projeto (com validação, desfazer e gravação automática).
    pub fn alterar(
        &self,
        descricao: &str,
        f: impl FnOnce(&mut Projeto) -> Resultado<()>,
    ) -> Resultado<Painel> {
        let mut s = self.sessao();
        let mut novo = s.projeto.clone();
        f(&mut novo)?;
        validacao::projeto(&novo)?;
        if novo == s.projeto {
            return Ok(montar_painel(&s, &self.cadastro()));
        }
        let anterior = std::mem::replace(&mut s.projeto, novo);
        s.desfazer.push(Estado {
            descricao: descricao.into(),
            projeto: anterior,
        });
        if s.desfazer.len() > LIMITE_DESFAZER {
            s.desfazer.remove(0);
        }
        s.refazer.clear();
        s.alterado = true;
        self.gravar_automatico(&s);
        Ok(montar_painel(&s, &self.cadastro()))
    }

    /// Desfaz a última alteração.
    pub fn desfazer(&self) -> Resultado<Painel> {
        let mut s = self.sessao();
        let Some(e) = s.desfazer.pop() else {
            return Err(Erro::Regra("Não há o que desfazer".into()));
        };
        let atual = std::mem::replace(&mut s.projeto, e.projeto);
        s.refazer.push(Estado {
            descricao: e.descricao,
            projeto: atual,
        });
        s.alterado = true;
        self.gravar_automatico(&s);
        Ok(montar_painel(&s, &self.cadastro()))
    }

    /// Refaz o que foi desfeito.
    pub fn refazer(&self) -> Resultado<Painel> {
        let mut s = self.sessao();
        let Some(e) = s.refazer.pop() else {
            return Err(Erro::Regra("Não há o que refazer".into()));
        };
        let atual = std::mem::replace(&mut s.projeto, e.projeto);
        s.desfazer.push(Estado {
            descricao: e.descricao,
            projeto: atual,
        });
        s.alterado = true;
        self.gravar_automatico(&s);
        Ok(montar_painel(&s, &self.cadastro()))
    }

    /// Começa um projeto novo (o atual já está gravado: a gravação é automática).
    pub fn novo_projeto(&self) -> Painel {
        let mut s = self.sessao();
        *s = Sessao {
            projeto: projeto_novo(),
            ..Sessao::default()
        };
        montar_painel(&s, &self.cadastro())
    }

    /// Abre um arquivo `.enghvac`.
    pub fn abrir(&self, caminho: &Path) -> Resultado<Painel> {
        let a = hvac_store::abrir(caminho).map_err(erro_io)?;
        let mut s = self.sessao();
        *s = Sessao {
            projeto: a.projeto,
            caminho: Some(caminho.to_path_buf()),
            desfazer: a.historico,
            refazer: Vec::new(),
            alterado: false,
        };
        Ok(montar_painel(&s, &self.cadastro()))
    }

    /// Importa a planilha de carga térmica antiga como um projeto novo, ainda sem nome.
    pub fn importar_planilha(&self, caminho: &Path) -> Resultado<Painel> {
        let projeto = hvac_io_sheet::importar(caminho).map_err(|e| Erro::Regra(e.to_string()))?;
        let mut s = self.sessao();
        *s = Sessao {
            projeto,
            alterado: true,
            ..Sessao::default()
        };
        self.gravar_automatico(&s);
        Ok(montar_painel(&s, &self.cadastro()))
    }

    /// Salva no caminho dado (ou no atual).
    pub fn salvar(&self, caminho: Option<&Path>) -> Resultado<Painel> {
        let mut s = self.sessao();
        let destino = match (caminho, &s.caminho) {
            (Some(c), _) => com_extensao(c),
            (None, Some(c)) => c.clone(),
            (None, None) => {
                return Err(Erro::Validacao {
                    campo: "caminho".into(),
                    mensagem: "Escolha onde salvar o projeto".into(),
                })
            }
        };
        hvac_store::salvar(&destino, &s.projeto, &s.desfazer).map_err(erro_io)?;
        s.caminho = Some(destino);
        s.alterado = false;
        Ok(montar_painel(&s, &self.cadastro()))
    }

    /// Grava sozinho depois de cada alteração. Falha aqui só vai para o log: o usuário ainda
    /// tem o projeto na tela e pode salvar em outro lugar.
    fn gravar_automatico(&self, s: &Sessao) {
        let destino = match &s.caminho {
            Some(c) => c.clone(),
            None => {
                let _ = std::fs::create_dir_all(&self.pasta_config);
                self.pasta_config.join(ARQUIVO_RECUPERACAO)
            }
        };
        if let Err(e) = hvac_store::salvar(&destino, &s.projeto, &s.desfazer) {
            tracing::warn!("gravação automática falhou em {}: {e}", destino.display());
        }
    }

    /// As linhas da planta de fundo.
    pub fn planta(&self) -> Option<hvac_model::Planta> {
        self.sessao().projeto.planta.clone()
    }

    /// Uma cópia do projeto atual.
    pub fn projeto(&self) -> Projeto {
        self.sessao().projeto.clone()
    }

    /// O cadastro do usuário.
    pub fn cadastro(&self) -> Cadastro {
        self.cadastro
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    /// Altera o cadastro e grava em `cadastro.json`.
    pub fn alterar_cadastro(
        &self,
        f: impl FnOnce(&mut Cadastro) -> Resultado<()>,
    ) -> Resultado<Cadastro> {
        let mut c = self.cadastro.lock().unwrap_or_else(|e| e.into_inner());
        let mut novo = c.clone();
        f(&mut novo)?;
        std::fs::create_dir_all(&self.pasta_config).map_err(erro_io)?;
        let texto = serde_json::to_string_pretty(&novo).map_err(erro_io)?;
        std::fs::write(self.pasta_config.join(ARQUIVO_CADASTRO), texto).map_err(erro_io)?;
        *c = novo;
        Ok(c.clone())
    }
}

/// Acrescenta `.enghvac` quando o usuário não digitou.
fn com_extensao(c: &Path) -> PathBuf {
    if c.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(hvac_store::EXTENSAO))
    {
        c.to_path_buf()
    } else {
        let mut s = c.as_os_str().to_owned();
        s.push(".");
        s.push(hvac_store::EXTENSAO);
        PathBuf::from(s)
    }
}

fn montar_painel(s: &Sessao, cadastro: &Cadastro) -> Painel {
    let resultado = hvac_calc::calcular(&s.projeto, cadastro);
    let mut projeto = s.projeto.clone();
    let mut linhas = 0;
    if let Some(pl) = &mut projeto.planta {
        linhas = pl.linhas.len() as u32;
        pl.linhas.clear();
        pl.camadas.clear();
    }
    Painel {
        projeto,
        resultado,
        caminho: s.caminho.as_ref().map(|c| c.display().to_string()),
        alterado: s.alterado,
        desfazer: s.desfazer.last().map(|e| e.descricao.clone()),
        refazer: s.refazer.last().map(|e| e.descricao.clone()),
        linhas_planta: linhas,
    }
}

#[cfg(test)]
mod testes;
