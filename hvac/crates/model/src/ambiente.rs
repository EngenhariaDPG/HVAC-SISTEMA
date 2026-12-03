//! Um ambiente: o contorno desenhado à mão, as paredes, as aberturas e as cargas internas.
//!
//! Há dois jeitos de dar a geometria:
//! - **pelo desenho**: o usuário clica os cantos do contorno sobre a planta; cada lado vira uma
//!   [`Parede`] (externa, interna ou sem troca de calor) e o programa acha a orientação e as áreas
//!   sozinho (`hvac-geom`); janelas e portas são desenhadas sobre a parede com a altura digitada;
//! - **pelas áreas**: sem contorno, o usuário digita as áreas por direção em [`AreasManuais`]
//!   (útil para conferir uma planilha antiga ou quando não há planta).

use crate::{
    perfil_constante, perfil_iluminacao_padrao, perfil_pessoas_padrao, DistribuicaoAr, Perfil,
    Ponto, Rumo,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Um ambiente do projeto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct Ambiente {
    /// Identificador (único no projeto, dado pelo programa).
    pub id: u64,
    /// Nome ("Sala de cirurgia 1").
    pub nome: String,
    /// Tipo de uso: id da categoria em `hvac-norms` ("escritorio", "laboratorio"…).
    pub tipo_uso: String,
    /// O que o ambiente precisa (climatização, renovação, exaustão).
    pub classificacao: Classificacao,
    /// Contorno em metros, na ordem dos cliques (o último liga no primeiro). Vazio = áreas manuais.
    pub contorno: Vec<Ponto>,
    /// Uma parede por lado do contorno: a parede `i` vai do ponto `i` ao ponto `i + 1`.
    pub paredes: Vec<Parede>,
    /// Janelas e portas desenhadas sobre as paredes.
    pub aberturas: Vec<Abertura>,
    /// Áreas digitadas quando não há contorno.
    pub areas_manuais: AreasManuais,
    /// Pé-direito (m).
    pub pe_direito_m: f64,
    /// Diferenças de temperatura com os vizinhos não condicionados.
    pub vizinhos: Vizinhos,
    /// O que há em cima do ambiente.
    pub cobertura: Cobertura,
    /// Ocupação.
    pub pessoas: Pessoas,
    /// Iluminação.
    pub iluminacao: Iluminacao,
    /// Equipamentos que dissipam calor no ambiente.
    pub equipamentos: Vec<EquipamentoInterno>,
    /// Perfil de uso dos equipamentos.
    pub perfil_equipamentos: Perfil,
    /// Ar externo por pessoa (m³/h) digitado pelo usuário. `None` = o da norma (`hvac-air`).
    pub ar_externo_m3h_pessoa: Option<f64>,
    /// Como o ar é insuflado e retirado: dá o `Ez` da NBR 16401-3 (Tabela 2).
    pub distribuicao_ar: DistribuicaoAr,
    /// Fator de segurança sobre a carga (%).
    pub fator_seguranca_pct: f64,
    /// Equipamento escolhido pelo usuário (`None` = o programa sugere pelo cadastro).
    pub equipamento: Option<Escolha>,
    /// Linha frigorígena e dreno do equipamento do ambiente.
    pub frigorigena: LinhaFrigorigena,
}

/// Um modelo do cadastro escolhido e a quantidade.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
pub struct Escolha {
    /// Id do item no cadastro.
    pub item: u64,
    /// Quantidade de unidades.
    pub quantidade: u32,
}

/// O que a linha frigorígena e o dreno precisam (o desenho da planta preenche o comprimento).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct LinhaFrigorigena {
    /// Comprimento equivalente da linha (m), da evaporadora à condensadora.
    pub comprimento_m: f64,
    /// Desnível entre as unidades (m), positivo com a condensadora acima.
    pub desnivel_m: f64,
    /// Comprimento do dreno até o ponto de descarga (m).
    pub comprimento_dreno_m: f64,
    /// Percurso da linha desenhado na planta (m). Com ele, o comprimento sai do desenho.
    pub percurso: Vec<Ponto>,
}

impl LinhaFrigorigena {
    /// Comprimento: o do percurso, se houver; senão, o digitado.
    pub fn comprimento(&self) -> f64 {
        if self.percurso.len() >= 2 {
            self.percurso
                .windows(2)
                .map(|w| ((w[1].x - w[0].x).powi(2) + (w[1].y - w[0].y).powi(2)).sqrt())
                .sum()
        } else {
            self.comprimento_m.max(0.0)
        }
    }
}

impl Default for Ambiente {
    fn default() -> Self {
        Ambiente {
            id: 0,
            nome: String::new(),
            tipo_uso: "escritorio".into(),
            classificacao: Classificacao::default(),
            contorno: Vec::new(),
            paredes: Vec::new(),
            aberturas: Vec::new(),
            areas_manuais: AreasManuais::default(),
            pe_direito_m: 2.8,
            vizinhos: Vizinhos::default(),
            cobertura: Cobertura::default(),
            pessoas: Pessoas::default(),
            iluminacao: Iluminacao::default(),
            equipamentos: Vec::new(),
            perfil_equipamentos: perfil_constante(1.0),
            ar_externo_m3h_pessoa: None,
            distribuicao_ar: DistribuicaoAr::default(),
            fator_seguranca_pct: 0.0,
            equipamento: None,
            frigorigena: LinhaFrigorigena::default(),
        }
    }
}

impl Ambiente {
    /// Tem contorno desenhado (e portanto paredes calculadas pela geometria)?
    pub fn tem_contorno(&self) -> bool {
        self.contorno.len() >= 3
    }

    /// Acerta a lista de paredes ao número de lados do contorno: lados novos entram como parede
    /// interna, lados que sumiram levam junto as aberturas deles.
    pub fn ajustar_paredes(&mut self) {
        let n = if self.tem_contorno() {
            self.contorno.len()
        } else {
            0
        };
        self.paredes.resize(n, Parede::default());
        self.aberturas.retain(|a| (a.parede as usize) < n);
    }

    /// Potência total dos equipamentos (W).
    pub fn potencia_equipamentos_w(&self) -> f64 {
        self.equipamentos
            .iter()
            .map(|e| e.potencia_w * e.quantidade)
            .sum()
    }
}

/// Classificação do ambiente (a planilha "Classificação dos ambientes").
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct Classificacao {
    /// Precisa de climatização (carga térmica e equipamento).
    pub climatizacao: bool,
    /// Precisa de renovação de ar (ar externo).
    pub renovacao: bool,
    /// Precisa de exaustão.
    pub exaustao: bool,
    /// Observação livre ("considerar a exaustão da capela na renovação").
    pub observacao: String,
}

impl Default for Classificacao {
    fn default() -> Self {
        Classificacao {
            climatizacao: true,
            renovacao: true,
            exaustao: false,
            observacao: String::new(),
        }
    }
}

/// O que fica do outro lado de uma parede.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum TipoParede {
    /// Fachada: sol e ar externo (orientação calculada).
    Externa,
    /// Divisa com ambiente não condicionado (diferença de temperatura de [`Vizinhos`]).
    #[default]
    Interna,
    /// Divisa com ambiente condicionado: não entra na carga.
    Adiabatica,
}

/// Uma parede (um lado do contorno).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct Parede {
    /// Externa, interna ou sem troca de calor.
    pub tipo: TipoParede,
    /// U próprio desta parede (kcal/h·m²·°C). `None` = o padrão do projeto.
    pub u: Option<f64>,
}

/// Janela ou porta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum TipoAbertura {
    /// Janela (vidro).
    #[default]
    Janela,
    /// Porta.
    Porta,
}

/// Uma abertura desenhada sobre uma parede.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct Abertura {
    /// Identificador (único no projeto).
    pub id: u64,
    /// Índice da parede no ambiente.
    pub parede: u32,
    /// Janela ou porta.
    pub tipo: TipoAbertura,
    /// Distância do início da parede até o começo da abertura (m).
    pub posicao_m: f64,
    /// Largura (m).
    pub largura_m: f64,
    /// Altura digitada pelo usuário (m).
    pub altura_m: f64,
    /// Peitoril (m). Só para conferir se a abertura cabe no pé-direito.
    pub peitoril_m: f64,
}

impl Abertura {
    /// Área da abertura (m²).
    pub fn area_m2(&self) -> f64 {
        self.largura_m.max(0.0) * self.altura_m.max(0.0)
    }
}

/// Áreas digitadas quando o ambiente não tem contorno.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct AreasManuais {
    /// Área de piso (m²).
    pub area_piso_m2: f64,
    /// Fachadas: alvenaria e vidro por rumo.
    pub fachadas: Vec<FachadaManual>,
    /// Alvenaria de paredes internas com vizinho não condicionado (m²).
    pub parede_interna_m2: f64,
    /// Vidro em paredes internas (m²).
    pub vidro_interno_m2: f64,
    /// Portas (m²).
    pub portas_m2: f64,
}

/// Uma fachada digitada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
pub struct FachadaManual {
    /// Para onde a fachada olha.
    pub rumo: Rumo,
    /// Alvenaria (m², já sem o vidro).
    pub alvenaria_m2: f64,
    /// Vidro (m²).
    pub vidro_m2: f64,
}

/// Diferenças de temperatura com o que não é condicionado (°C).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct Vizinhos {
    /// Paredes internas e vidros internos.
    pub dt_parede_interna: f64,
    /// Piso.
    pub dt_piso: f64,
    /// Portas.
    pub dt_porta: f64,
    /// Forro sob ambiente não condicionado.
    pub dt_forro: f64,
    /// O piso troca calor (está sobre ambiente não condicionado ou sobre o solo)?
    pub piso_troca_calor: bool,
}

impl Default for Vizinhos {
    /// Os valores da planilha de referência.
    fn default() -> Self {
        Vizinhos {
            dt_parede_interna: 8.0,
            dt_piso: 5.0,
            dt_porta: 5.0,
            dt_forro: 5.0,
            piso_troca_calor: true,
        }
    }
}

/// O que há em cima do ambiente.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum TipoCobertura {
    /// Outro ambiente condicionado: não entra na carga.
    #[default]
    Condicionado,
    /// Laje exposta ao tempo (tabela "teto" do Carrier).
    LajeExposta,
    /// Telhado.
    Telhado,
    /// Forro sob ambiente não condicionado (diferença de temperatura de [`Vizinhos`]).
    ForroNaoCondicionado,
}

/// Cobertura do ambiente (a área é a do piso).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct Cobertura {
    /// Tipo.
    pub tipo: TipoCobertura,
    /// Fração da cobertura ao sol (0 a 1); o resto está na sombra.
    pub fracao_sol: f64,
}

impl Default for Cobertura {
    fn default() -> Self {
        Cobertura {
            tipo: TipoCobertura::Condicionado,
            fracao_sol: 1.0,
        }
    }
}

/// Ocupação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct Pessoas {
    /// Número de pessoas no pico.
    pub quantidade: f64,
    /// Calor total por pessoa (kcal/h): 120 na planilha (atividade leve sentada).
    pub calor_total_kcal_h: f64,
    /// Perfil de ocupação.
    pub perfil: Perfil,
}

impl Default for Pessoas {
    fn default() -> Self {
        Pessoas {
            quantidade: 0.0,
            calor_total_kcal_h: 120.0,
            perfil: perfil_pessoas_padrao(),
        }
    }
}

/// Iluminação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct Iluminacao {
    /// Densidade (W/m²).
    pub w_m2: f64,
    /// Fator do reator (1,25 para fluorescente; 1,0 para LED com driver incluso).
    pub fator_reator: f64,
    /// Perfil de uso.
    pub perfil: Perfil,
}

impl Default for Iluminacao {
    fn default() -> Self {
        Iluminacao {
            w_m2: 16.0,
            fator_reator: 1.25,
            perfil: perfil_iluminacao_padrao(),
        }
    }
}

/// Um equipamento que dissipa calor no ambiente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct EquipamentoInterno {
    /// Nome ("Computador", "Centrífuga").
    pub nome: String,
    /// Potência dissipada por unidade (W).
    pub potencia_w: f64,
    /// Quantidade.
    pub quantidade: f64,
}

impl Default for EquipamentoInterno {
    fn default() -> Self {
        EquipamentoInterno {
            nome: String::new(),
            potencia_w: 0.0,
            quantidade: 1.0,
        }
    }
}
