//! Comandos: a porta de entrada de toda operação do Eng (ADR 0001, tipada na ADR 0022).
//!
//! Cada comando é **um tipo**: os campos são a entrada (o que a tela manda) e o tipo associado
//! [`Comando::Saida`] é o que volta. O módulo dono registra os seus comandos num [`Registro`]
//! (trait [`Modulo`]); o Eng Servidor despacha pelo nome. Os tipos das telas (TypeScript) são
//! gerados destes mesmos tipos ([`Registro::gerar_typescript`]): um campo errado vira erro de
//! compilação nas telas, não erro na frente do cliente.
//!
//! ```
//! use eng_plataforma::comando::{Comando, Modulo, Registro};
//! use eng_plataforma::Resultado;
//! use serde::{Deserialize, Serialize};
//! use ts_rs::TS;
//!
//! /// O "contexto" é o que os comandos recebem do servidor (no Eng, o `App`).
//! struct Ctx;
//!
//! /// Soma dois números.
//! #[derive(Deserialize, TS)]
//! struct Somar { a: i32, b: i32 }
//!
//! impl Comando<Ctx> for Somar {
//!     const NOME: &'static str = "conta_somar";
//!     type Saida = i32;
//!     async fn executar(self, _ctx: &Ctx) -> Resultado<i32> {
//!         Ok(self.a + self.b)
//!     }
//! }
//!
//! struct Conta;
//! impl Modulo<Ctx> for Conta {
//!     const NOME: &'static str = "conta";
//!     fn comandos(r: &mut Registro<Ctx>) {
//!         r.registrar::<Somar>(Self::NOME);
//!     }
//! }
//!
//! let mut r = Registro::novo();
//! r.modulo::<Conta>();
//! let futuro = r.chamar(&Ctx, "conta_somar", serde_json::json!({"a": 2, "b": 3})).unwrap();
//! assert_eq!(futures_executor(futuro).unwrap(), serde_json::json!(5));
//! assert!(r.chamar(&Ctx, "conta_dividir", serde_json::json!({})).is_none());
//! let ts = r.gerar_typescript();
//! assert!(ts.contains("export type Somar = { a: number, b: number, };"));
//! assert!(ts.contains("conta_somar: { entrada: Somar; saida: number };"));
//! # fn futures_executor<F: std::future::Future>(f: F) -> F::Output {
//! #     tokio::runtime::Builder::new_current_thread().build().unwrap().block_on(f)
//! # }
//! ```

use crate::erro::{Erro, Resultado};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;
use std::any::TypeId;
use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;
use std::pin::Pin;
use ts_rs::{Config, TypeVisitor, TS};

/// Uma operação do Eng. O tipo que implementa é a própria entrada do comando.
///
/// `C` é o contexto que o servidor entrega (no Eng, o `App`: banco, configuração, IA…).
pub trait Comando<C: Sync>: DeserializeOwned + TS + Send + 'static {
    /// Nome pelo qual as telas chamam (`modulo_verbo`, ex.: `radar_listar`).
    const NOME: &'static str;
    /// O que o comando devolve.
    type Saida: Serialize + TS + 'static;
    /// Executa o comando. Regras ficam no módulo (serviço e modelo); aqui só a orquestração.
    fn executar(self, ctx: &C) -> impl Future<Output = Resultado<Self::Saida>> + Send;
}

/// Um módulo de domínio: dono de tabelas, regras e comandos.
pub trait Modulo<C: Sync> {
    /// Identificador do módulo (o mesmo do registro de módulos e do schema no banco).
    const NOME: &'static str;
    /// Registra os comandos do módulo.
    fn comandos(r: &mut Registro<C>);
}

/// Futuro de um comando já sem tipo (entrada e saída em JSON), em caixa: cada comando roda no seu
/// próprio quadro, então o despacho não cresce com o número de comandos.
pub type FuturoComando<'a> = Pin<Box<dyn Future<Output = Resultado<Value>> + Send + 'a>>;

type Executor<C> = for<'a> fn(&'a C, Value) -> FuturoComando<'a>;
type Tipos = fn(&Config, &mut Coletor) -> (String, String);

struct Registrado<C> {
    modulo: &'static str,
    executar: Executor<C>,
    tipos: Tipos,
}

/// Comandos de todos os módulos, por nome.
pub struct Registro<C> {
    comandos: BTreeMap<&'static str, Registrado<C>>,
}

impl<C: Sync + 'static> Default for Registro<C> {
    fn default() -> Self {
        Self::novo()
    }
}

impl<C: Sync + 'static> Registro<C> {
    /// Registro vazio.
    pub fn novo() -> Self {
        Registro {
            comandos: BTreeMap::new(),
        }
    }

    /// Registra os comandos de um módulo.
    pub fn modulo<M: Modulo<C>>(&mut self) -> &mut Self {
        M::comandos(self);
        self
    }

    /// Registra um comando como do `modulo`. Nome repetido é erro de programação (pânico na
    /// partida, pego pelos testes).
    pub fn registrar<K: Comando<C>>(&mut self, modulo: &'static str) -> &mut Self {
        let anterior = self.comandos.insert(
            K::NOME,
            Registrado {
                modulo,
                executar: executar::<C, K>,
                tipos: tipos::<C, K>,
            },
        );
        assert!(
            anterior.is_none(),
            "comando registrado duas vezes: {}",
            K::NOME
        );
        self
    }

    /// O comando existe neste registro?
    pub fn tem(&self, nome: &str) -> bool {
        self.comandos.contains_key(nome)
    }

    /// Nomes dos comandos registrados, em ordem.
    pub fn nomes(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.comandos.keys().copied()
    }

    /// Módulo dono do comando.
    pub fn dono(&self, nome: &str) -> Option<&'static str> {
        self.comandos.get(nome).map(|r| r.modulo)
    }

    /// Executa o comando pelo nome, com a entrada em JSON. `None` = nome não registrado (o
    /// servidor tenta o despacho antigo, enquanto a migração da etapa 2 não termina).
    pub fn chamar<'a>(&self, ctx: &'a C, nome: &str, args: Value) -> Option<FuturoComando<'a>> {
        self.comandos.get(nome).map(|r| (r.executar)(ctx, args))
    }

    /// Gera o arquivo TypeScript das telas: os tipos de entrada e saída de cada comando e o mapa
    /// `Comandos` (nome → entrada e saída) usado pelo `chamar` tipado.
    pub fn gerar_typescript(&self) -> String {
        let cfg = Config::new().with_large_int("number");
        let mut col = Coletor {
            cfg: &cfg,
            vistos: BTreeSet::new(),
            decls: BTreeMap::new(),
            donos: BTreeMap::new(),
        };
        let mut mapa = String::new();
        for (nome, r) in &self.comandos {
            let (e, s) = (r.tipos)(&cfg, &mut col);
            mapa.push_str(&format!("  {nome}: {{ entrada: {e}; saida: {s} }};\n"));
        }
        let mut out = String::from(
            "// Gerado de `eng-core` (comandos tipados, ADR 0022). NÃO EDITE À MÃO:\n\
             // ENG_GERAR_TIPOS=1 cargo test -p eng-core tipos_das_telas_em_dia\n\n",
        );
        for d in col.decls.values() {
            out.push_str("export ");
            out.push_str(d);
            out.push_str("\n\n");
        }
        out.push_str("/** Cada comando tipado: o que a tela manda e o que volta. */\nexport interface Comandos {\n");
        out.push_str(&mapa);
        out.push_str("}\n");
        out
    }
}

fn executar<'a, C: Sync, K: Comando<C>>(ctx: &'a C, args: Value) -> FuturoComando<'a> {
    Box::pin(async move {
        let entrada: K = serde_json::from_value(args)
            .map_err(|e| Erro::Parametros(format!("{}: {e}", K::NOME)))?;
        let saida = entrada.executar(ctx).await?;
        serde_json::to_value(saida).map_err(|e| Erro::Parametros(e.to_string()))
    })
}

fn tipos<C: Sync, K: Comando<C>>(cfg: &Config, col: &mut Coletor) -> (String, String) {
    col.visit::<K>();
    col.visit::<K::Saida>();
    (K::name(cfg), <K::Saida as TS>::name(cfg))
}

/// Número decimal (`rust_decimal::Decimal`) na **entrada** de um comando: a tela pode mandar texto
/// ou número. Use em campos `Decimal` de tipos de entrada: `#[ts(as = "Numero")]` (na saída o
/// `Decimal` vai sempre como texto, `#[ts(type = "string")]`).
pub struct Numero;

impl TS for Numero {
    type WithoutGenerics = Self;
    type OptionInnerType = Self;
    fn name(_: &Config) -> String {
        "string | number".into()
    }
    fn inline(cfg: &Config) -> String {
        Self::name(cfg)
    }
}

/// Junta as declarações TypeScript de um tipo e de tudo de que ele depende.
pub struct Coletor<'c> {
    cfg: &'c Config,
    vistos: BTreeSet<TypeId>,
    decls: BTreeMap<String, String>,
    donos: BTreeMap<String, &'static str>,
}

impl TypeVisitor for Coletor<'_> {
    fn visit<T: TS + 'static + ?Sized>(&mut self) {
        if !self.vistos.insert(TypeId::of::<T>()) {
            return;
        }
        // só tipos com nome próprio viram declaração (structs e enums do Eng); Vec, Option… não
        if T::output_path().is_some() {
            let nome = T::ident(self.cfg);
            // dois tipos Rust com o mesmo nome no TypeScript: o segundo apagaria o primeiro
            // (a não ser que a declaração seja a mesma: `serde_json::Value` e o espelho do ts-rs)
            let rust = std::any::type_name::<T>();
            let decl = T::decl(self.cfg);
            if let Some(outro) = self.donos.insert(nome.clone(), rust) {
                assert!(
                    outro == rust || self.decls.get(&nome) == Some(&decl),
                    "nome repetido no TypeScript: {nome} ({outro} e {rust}); use #[ts(rename = \"…\")]"
                );
            }
            self.decls.insert(nome, decl);
        }
        T::visit_dependencies(self);
        T::visit_generics(self);
    }
}

// ===================================================================== tipos comuns

/// Saída de comandos que geram um documento para imprimir.
#[derive(Debug, Serialize, TS)]
pub struct Html {
    /// a página completa
    pub html: String,
}

/// Saída de comandos que abrem ou criam um arquivo.
#[derive(Debug, Serialize, TS)]
pub struct ArquivoAberto {
    /// caminho completo do arquivo no computador
    pub arquivo: String,
}

/// Saída de comandos que abrem uma pasta.
#[derive(Debug, Serialize, TS)]
pub struct PastaAberta {
    /// caminho completo da pasta no computador
    pub pasta: String,
}

/// Campo que um modelo de texto aceita (`{primeiro_nome}`, `{empresa}`…).
#[derive(Debug, Serialize, TS)]
pub struct CampoDeTexto {
    /// o marcador, com as chaves
    pub campo: &'static str,
    /// o que ele vira no texto
    pub descricao: &'static str,
}

/// Saída de comandos que só confirmam que deu certo.
#[derive(Debug, Serialize, TS)]
pub struct Feito {
    /// sempre `true` (erro vem como erro)
    pub ok: bool,
}

/// Saída de comandos que devolvem o caminho de um arquivo para a tela abrir.
#[derive(Debug, Serialize, TS)]
pub struct Caminho {
    /// caminho completo no computador
    pub caminho: String,
}

/// Entrada de comandos que só pedem o id do registro.
#[derive(Debug, serde::Deserialize, TS)]
pub struct PorId {
    /// id do registro
    pub id: i64,
}
