//! # eng-plataforma
//!
//! A base dos comandos do Eng HVAC: tudo o que as telas chamam passa por aqui.
//!
//! | Módulo | O que tem |
//! | --- | --- |
//! | [`comando`] | comandos tipados ([`comando::Comando`]), módulos e o registro que despacha e gera os tipos das telas |
//! | [`erro`] | o erro padrão ([`Erro`]) e a forma entregue às telas ([`erro::ErroApi`]) |

#![deny(missing_docs)]

pub mod comando;
pub mod erro;

pub use erro::{Erro, Resultado};
