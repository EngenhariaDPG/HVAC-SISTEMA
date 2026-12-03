//! Folhas de desenho do Eng HVAC.
//!
//! O desenho é montado uma vez, em milímetros de papel, como uma lista de [`Entidade`]s (linha,
//! polilinha, círculo, texto), cada uma numa camada do projeto. Depois vira:
//! - **DXF** (R12, abre em qualquer AutoCAD) com as camadas, cores e tipo de linha ([`dxf`]);
//! - **SVG** para a prévia na tela e para imprimir em PDF pela impressão do Windows ([`svg`]).
//!
//! Folhas ([`folha`]):
//! 1. planta de climatização: arquitetura de fundo, ambientes com nome, área e carga, dutos em linha
//!    dupla com a seção e a vazão, terminais, linhas frigorígenas, quadro de cargas, notas, norte;
//! 2. detalhes típicos: suporte de duto, dreno com sifão, instalação de split.
//!
//! O carimbo (campos, empresa), as camadas (nomes e cores) e as notas vêm de
//! [`hvac_model::ConfigFolhas`], editável na tela Folhas.

mod detalhes;
mod dxf_svg;
mod folha;
mod planta;

pub use dxf_svg::{dxf, svg};
pub use folha::{folha, quantidade_de_folhas, titulo_da_folha};

/// Ponto no papel (mm), origem no canto de baixo à esquerda.
pub type P = (f64, f64);

/// Alinhamento horizontal do texto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Alinhamento {
    /// Pelo começo.
    Esquerda,
    /// Pelo meio.
    Centro,
    /// Pelo fim.
    Direita,
}

/// Uma forma do desenho.
#[derive(Debug, Clone, PartialEq)]
pub enum Forma {
    /// Segmento.
    Linha(P, P),
    /// Polilinha; `fechada` liga o último ponto ao primeiro; `tracejada` usa linha tracejada.
    Polilinha {
        /// Pontos.
        pontos: Vec<P>,
        /// Fecha?
        fechada: bool,
        /// Tracejada?
        tracejada: bool,
    },
    /// Círculo.
    Circulo(P, f64),
    /// Texto: posição da linha de base, altura (mm), rotação (graus) e alinhamento.
    Texto {
        /// Posição.
        p: P,
        /// Altura da letra (mm).
        altura: f64,
        /// Texto.
        texto: String,
        /// Rotação (graus, anti-horário).
        rotacao: f64,
        /// Alinhamento.
        alinhamento: Alinhamento,
    },
}

/// Uma forma numa camada (o id da camada em [`hvac_model::ConfigFolhas`]).
#[derive(Debug, Clone, PartialEq)]
pub struct Entidade {
    /// Id da camada ("duto", "texto"…).
    pub camada: &'static str,
    /// A forma.
    pub forma: Forma,
}

impl Entidade {
    /// A entidade ampliada `s` vezes e deslocada para `o` (para encaixar um detalhe na folha).
    pub fn transformada(self, s: f64, o: P) -> Entidade {
        let t = |p: P| (o.0 + p.0 * s, o.1 + p.1 * s);
        let forma = match self.forma {
            Forma::Linha(a, b) => Forma::Linha(t(a), t(b)),
            Forma::Circulo(c, r) => Forma::Circulo(t(c), r * s),
            Forma::Polilinha {
                pontos,
                fechada,
                tracejada,
            } => Forma::Polilinha {
                pontos: pontos.into_iter().map(t).collect(),
                fechada,
                tracejada,
            },
            Forma::Texto {
                p,
                altura,
                texto,
                rotacao,
                alinhamento,
            } => Forma::Texto {
                p: t(p),
                altura: altura * s,
                texto,
                rotacao,
                alinhamento,
            },
        };
        Entidade {
            camada: self.camada,
            forma,
        }
    }
}

/// Uma folha pronta para virar DXF ou SVG.
#[derive(Debug, Clone, PartialEq)]
pub struct Desenho {
    /// Largura do papel (mm).
    pub largura: f64,
    /// Altura do papel (mm).
    pub altura: f64,
    /// Entidades.
    pub entidades: Vec<Entidade>,
    /// Avisos (planta que não cabe, folha vazia).
    pub alertas: Vec<String>,
}

impl Desenho {
    fn novo(largura: f64, altura: f64) -> Self {
        Desenho {
            largura,
            altura,
            entidades: Vec::new(),
            alertas: Vec::new(),
        }
    }

    /// Segmento.
    pub fn linha(&mut self, camada: &'static str, a: P, b: P) {
        self.entidades.push(Entidade {
            camada,
            forma: Forma::Linha(a, b),
        });
    }

    /// Polilinha.
    pub fn poli(&mut self, camada: &'static str, pontos: Vec<P>, fechada: bool, tracejada: bool) {
        self.entidades.push(Entidade {
            camada,
            forma: Forma::Polilinha {
                pontos,
                fechada,
                tracejada,
            },
        });
    }

    /// Retângulo de `a` (canto de baixo à esquerda) a `b`.
    pub fn retangulo(&mut self, camada: &'static str, a: P, b: P) {
        self.poli(camada, vec![a, (b.0, a.1), b, (a.0, b.1)], true, false);
    }

    /// Círculo.
    pub fn circulo(&mut self, camada: &'static str, c: P, r: f64) {
        self.entidades.push(Entidade {
            camada,
            forma: Forma::Circulo(c, r),
        });
    }

    /// Texto à esquerda com rotação (graus).
    pub fn texto_girado(
        &mut self,
        camada: &'static str,
        p: P,
        altura: f64,
        texto: String,
        rotacao: f64,
    ) {
        self.entidades.push(Entidade {
            camada,
            forma: Forma::Texto {
                p,
                altura,
                texto,
                rotacao,
                alinhamento: Alinhamento::Esquerda,
            },
        });
    }

    /// Texto.
    pub fn texto(
        &mut self,
        camada: &'static str,
        p: P,
        altura: f64,
        texto: impl Into<String>,
        alinhamento: Alinhamento,
    ) {
        self.entidades.push(Entidade {
            camada,
            forma: Forma::Texto {
                p,
                altura,
                texto: texto.into(),
                rotacao: 0.0,
                alinhamento,
            },
        });
    }
}

#[cfg(test)]
mod testes;
