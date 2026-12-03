//! O modelo das folhas de desenho: formato, escala, carimbo e camadas. Fica no projeto e é todo
//! editável (o "template nosso" que o Denys pediu): os campos do carimbo, os nomes e as cores das
//! camadas e o que cada folha mostra.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Formatos ABNT (NBR 10068), em milímetros, deitados.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum FormatoFolha {
    /// 1189 × 841.
    A0,
    /// 841 × 594.
    #[default]
    A1,
    /// 594 × 420.
    A2,
    /// 420 × 297.
    A3,
}

impl FormatoFolha {
    /// Largura e altura (mm), deitada.
    pub fn tamanho_mm(self) -> (f64, f64) {
        match self {
            FormatoFolha::A0 => (1189.0, 841.0),
            FormatoFolha::A1 => (841.0, 594.0),
            FormatoFolha::A2 => (594.0, 420.0),
            FormatoFolha::A3 => (420.0, 297.0),
        }
    }

    /// Nome ("A1").
    pub fn nome(self) -> &'static str {
        match self {
            FormatoFolha::A0 => "A0",
            FormatoFolha::A1 => "A1",
            FormatoFolha::A2 => "A2",
            FormatoFolha::A3 => "A3",
        }
    }
}

/// Uma linha do carimbo: rótulo e valor. Valor vazio com `chave` puxa o dado do projeto.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct CampoCarimbo {
    /// Rótulo ("Obra", "Responsável técnico").
    pub rotulo: String,
    /// Texto fixo. Vazio = o dado do projeto indicado em `chave`.
    pub valor: String,
    /// De onde vem o dado quando `valor` está vazio: `obra`, `cliente`, `endereco`, `responsavel`,
    /// `crea`, `art`, `revisao`, `data`, `escala`, `folha`, `titulo`.
    pub chave: String,
}

/// Uma camada (layer) do desenho.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct Camada {
    /// Identificador interno (fixo: o programa sabe o que vai em cada uma).
    pub id: String,
    /// Nome da camada no DXF (editável).
    pub nome: String,
    /// Cor do AutoCAD (índice ACI, 1 a 255).
    pub cor: u8,
    /// Aparece na folha?
    pub visivel: bool,
}

impl Default for Camada {
    fn default() -> Self {
        Camada {
            id: String::new(),
            nome: String::new(),
            cor: 7,
            visivel: true,
        }
    }
}

/// A configuração das folhas do projeto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct ConfigFolhas {
    /// Formato.
    pub formato: FormatoFolha,
    /// Escala da planta (1:N). Zero = a menor escala usual que cabe.
    pub escala: f64,
    /// Nome da empresa ou do escritório (cabeça do carimbo).
    pub empresa: String,
    /// Campos do carimbo, de cima para baixo.
    pub carimbo: Vec<CampoCarimbo>,
    /// Camadas.
    pub camadas: Vec<Camada>,
    /// Notas gerais (uma por linha) na folha da planta.
    pub notas: Vec<String>,
    /// Mostrar o quadro de cargas na folha da planta.
    pub quadro_de_cargas: bool,
    /// Os detalhes típicos das folhas de detalhes, na ordem (seis por folha).
    pub detalhes: Vec<DetalheEscolhido>,
}

/// O visual do memorial de cálculo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum TemaMemorial {
    /// Faixa colorida na capa, títulos na cor de destaque, tabelas com cabeçalho colorido.
    #[default]
    Moderno,
    /// Serifado, preto e cinza, sóbrio (o de relatório técnico tradicional).
    Classico,
    /// Capa inteira na cor de destaque, cabeçalhos escuros, faixas alternadas nas tabelas.
    Corporativo,
}

/// Configuração do memorial: tema e cor de destaque (a da empresa).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct ConfigMemorial {
    /// Tema.
    pub tema: TemaMemorial,
    /// Cor de destaque, em hexadecimal (#0f6e6e).
    pub cor: String,
}

impl Default for ConfigMemorial {
    fn default() -> Self {
        ConfigMemorial {
            tema: TemaMemorial::Moderno,
            cor: "#0f6e6e".into(),
        }
    }
}

/// Um texto de detalhe típico.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct TextoDetalhe {
    /// Posição (mm).
    pub x: f64,
    /// Posição (mm).
    pub y: f64,
    /// Altura da letra (mm).
    pub altura: f64,
    /// Rotação (graus).
    pub rotacao: f64,
    /// Conteúdo.
    pub texto: String,
}

/// Um detalhe típico do usuário, importado de um DXF (sem escala: o programa amplia ou reduz
/// para caber no quadro da folha).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct DetalheTipico {
    /// Identificador no cadastro.
    pub id: u64,
    /// Título ("SUPORTE DE DUTO").
    pub titulo: String,
    /// Nota embaixo do título.
    pub nota: String,
    /// Escala escrita ("SEM ESCALA", "1:10").
    pub escala: String,
    /// Segmentos `[x1, y1, x2, y2]` (mm, com a origem no canto de baixo à esquerda).
    pub linhas: Vec<[f64; 4]>,
    /// Textos.
    pub textos: Vec<TextoDetalhe>,
}

/// Um detalhe escolhido para o projeto: um dos três que vêm com o programa ou uma cópia de um do
/// cadastro (a cópia vai dentro do projeto, para o arquivo abrir igual em outra máquina).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "tipo", content = "detalhe", rename_all = "snake_case")]
pub enum DetalheEscolhido {
    /// Do programa: "suporte", "dreno" ou "split".
    Padrao(String),
    /// Do usuário.
    Proprio(DetalheTipico),
}

/// Os detalhes que vêm com o programa: chave e título.
pub const DETALHES_PADRAO: [(&str, &str); 3] = [
    ("suporte", "Suporte de duto"),
    ("dreno", "Dreno com sifão"),
    ("split", "Instalação de split"),
];

impl Default for ConfigFolhas {
    fn default() -> Self {
        let campo = |rotulo: &str, chave: &str| CampoCarimbo {
            rotulo: rotulo.into(),
            valor: String::new(),
            chave: chave.into(),
        };
        let camada = |id: &str, nome: &str, cor: u8| Camada {
            id: id.into(),
            nome: nome.into(),
            cor,
            visivel: true,
        };
        ConfigFolhas {
            formato: FormatoFolha::A1,
            escala: 0.0,
            empresa: String::new(),
            carimbo: vec![
                campo("Obra", "obra"),
                campo("Cliente", "cliente"),
                campo("Endereço", "endereco"),
                campo("Conteúdo", "titulo"),
                campo("Responsável técnico", "responsavel"),
                campo("CREA", "crea"),
                campo("ART", "art"),
                campo("Escala", "escala"),
                campo("Data", "data"),
                campo("Revisão", "revisao"),
                campo("Folha", "folha"),
            ],
            detalhes: DETALHES_PADRAO.iter().map(|(k, _)| DetalheEscolhido::Padrao((*k).into())).collect(),
            camadas: vec![
                camada("fundo", "HVAC-ARQUITETURA", 8),
                camada("ambiente", "HVAC-AMBIENTE", 4),
                camada("texto", "HVAC-TEXTO", 7),
                camada("duto", "HVAC-DUTO", 5),
                camada("terminal", "HVAC-TERMINAL", 1),
                camada("frigorigena", "HVAC-FRIGORIGENA", 6),
                camada("detalhe", "HVAC-DETALHE", 3),
                camada("folha", "HVAC-FOLHA", 7),
            ],
            notas: vec![
                "Cotas em centímetros e níveis em metros, salvo indicação.".into(),
                "Dutos em chapa de aço galvanizado conforme a ABNT NBR 16401-1 e a tabela de bitolas do memorial.".into(),
                "Conferir as medidas no local antes da fabricação dos dutos.".into(),
            ],
            quadro_de_cargas: true,
        }
    }
}

impl ConfigFolhas {
    /// A camada com o id (ou uma padrão com o próprio id como nome).
    pub fn camada(&self, id: &str) -> Camada {
        self.camadas
            .iter()
            .find(|c| c.id == id)
            .cloned()
            .unwrap_or(Camada {
                id: id.into(),
                nome: id.to_uppercase(),
                cor: 7,
                visivel: true,
            })
    }
}
