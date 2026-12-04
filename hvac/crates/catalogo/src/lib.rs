//! Catálogo de fabricantes: equipamentos de marcas reais, com os números tirados de documentos
//! públicos (tabela do PBE/Inmetro, manuais de projeto e catálogos técnicos).
//!
//! O catálogo **não** é o cadastro: ele vem com o programa, é só de leitura e cada número diz de
//! onde veio. O usuário procura aqui e copia para o cadastro dele os modelos que usa; a cópia
//! passa a ser dele (pode corrigir, completar o dreno, os diâmetros etc.). Assim continua valendo
//! a regra de que a seleção automática só usa o que está no cadastro do usuário.
//!
//! Os dados ficam em `hvac/dados/catalogo/*.json`, um arquivo por documento de origem, gerados por
//! `hvac/ferramentas/catalogo/gerar.py`. Os PDFs dos fabricantes não entram no repositório.

use hvac_model::{DadosVrf, ItemCadastro, TipoItem};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;
use ts_rs::TS;

#[cfg(test)]
mod testes;

/// Os arquivos do catálogo, embutidos no executável. Arquivo novo em `hvac/dados/catalogo/`
/// entra aqui também (o teste `todos_os_arquivos_embutidos` lembra).
const ARQUIVOS: &[(&str, &str)] = &[
    (
        "inmetro-pbe.json",
        include_str!("../../../dados/catalogo/inmetro-pbe.json"),
    ),
    (
        "midea-v8.json",
        include_str!("../../../dados/catalogo/midea-v8.json"),
    ),
    (
        "midea-vcmax.json",
        include_str!("../../../dados/catalogo/midea-vcmax.json"),
    ),
    (
        "midea-compactos.json",
        include_str!("../../../dados/catalogo/midea-compactos.json"),
    ),
    (
        "lg-multi-v5.json",
        include_str!("../../../dados/catalogo/lg-multi-v5.json"),
    ),
    (
        "carrier-chillers.json",
        include_str!("../../../dados/catalogo/carrier-chillers.json"),
    ),
    (
        "carrier-fancoils.json",
        include_str!("../../../dados/catalogo/carrier-fancoils.json"),
    ),
    (
        "midea-unidades-internas.json",
        include_str!("../../../dados/catalogo/midea-unidades-internas.json"),
    ),
    (
        "samsung-dvm-s2.json",
        include_str!("../../../dados/catalogo/samsung-dvm-s2.json"),
    ),
    (
        "daikin-vrv.json",
        include_str!("../../../dados/catalogo/daikin-vrv.json"),
    ),
    (
        "mitsubishi-city-multi.json",
        include_str!("../../../dados/catalogo/mitsubishi-city-multi.json"),
    ),
    (
        "fujitsu-airstage.json",
        include_str!("../../../dados/catalogo/fujitsu-airstage.json"),
    ),
];

/// kcal/h por kW, o mesmo fator do resto do programa.
const KCAL_H_POR_KW: f64 = hvac_units::KCAL_H_POR_W * 1000.0;

/// De onde vieram os números de um arquivo do catálogo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
pub struct FonteCatalogo {
    /// Identificador (o nome do arquivo sem `.json`).
    pub id: String,
    /// Fabricante ("Vários" na tabela do Inmetro).
    pub fabricante: String,
    /// Nome do documento.
    pub documento: String,
    /// Endereço público do documento.
    pub url: String,
    /// Data em que o documento foi lido (AAAA-MM-DD).
    pub consultado_em: String,
}

/// Um modelo dentro de uma família, como está no arquivo (unidades do catálogo: kW).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
struct ModeloArquivo {
    modelo: String,
    capacidade_kw: f64,
    potencia_kw: f64,
    tubo_liquido: String,
    tubo_succao: String,
    /// Comprimento máximo da linha (split), quando o manual dá.
    comprimento_max_m: f64,
    /// Desnível máximo da linha (split), quando o manual dá.
    desnivel_max_m: f64,
    vazao_agua_m3h: f64,
    perda_agua_kpa: f64,
    observacao: String,
    /// Limites próprios deste modelo (quando mudam com o tamanho, como no Mini VRF).
    vrf: Option<DadosVrf>,
}

/// Uma família (linha de produto) de um arquivo.
#[derive(Debug, Clone, Deserialize)]
struct FamiliaArquivo {
    fabricante: String,
    linha: String,
    categoria: String,
    tipo: TipoItem,
    #[serde(default)]
    observacao: String,
    #[serde(default)]
    vrf: Option<DadosVrf>,
    modelos: Vec<ModeloArquivo>,
}

/// Um arquivo do catálogo.
#[derive(Debug, Clone, Deserialize)]
struct Arquivo {
    fonte: FonteCatalogo,
    familias: Vec<FamiliaArquivo>,
}

/// Um modelo do catálogo, pronto para a tela e para virar item do cadastro.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
pub struct ItemCatalogo {
    /// Chave estável: `fonte/linha/modelo` (é o que a tela manda para importar).
    pub chave: String,
    /// Id da fonte (ver [`FonteCatalogo`]).
    pub fonte: String,
    /// Categoria ("Split hi-wall", "VRF", "Chiller a ar"…).
    pub categoria: String,
    /// Linha de produto ("VRF V8 380 V").
    pub linha: String,
    /// O item no formato do cadastro (id 0: ganha id ao entrar no cadastro).
    pub item: ItemCadastro,
}

/// O catálogo inteiro, lido uma vez.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
pub struct Catalogo {
    /// Os documentos de origem.
    pub fontes: Vec<FonteCatalogo>,
    /// Todos os modelos, em ordem de fabricante, categoria e capacidade.
    pub itens: Vec<ItemCatalogo>,
}

/// O catálogo embutido.
///
/// # Panics
/// Se um JSON embutido estiver quebrado: é erro de quem gerou o arquivo, e o teste
/// `catalogo_le` pega antes de chegar ao usuário.
pub fn catalogo() -> &'static Catalogo {
    static C: OnceLock<Catalogo> = OnceLock::new();
    C.get_or_init(|| {
        let arquivos = ARQUIVOS
            .iter()
            .map(|(nome, texto)| {
                serde_json::from_str::<Arquivo>(texto)
                    .unwrap_or_else(|e| panic!("hvac/dados/catalogo/{nome} inválido: {e}"))
            })
            .collect::<Vec<_>>();
        montar(arquivos)
    })
}

/// Junta os arquivos num catálogo só, convertendo para as unidades do cadastro (kcal/h, W).
fn montar(arquivos: Vec<Arquivo>) -> Catalogo {
    let mut fontes = Vec::new();
    let mut itens = Vec::new();
    for a in arquivos {
        for f in &a.familias {
            for m in &f.modelos {
                itens.push(ItemCatalogo {
                    chave: format!("{}/{}/{}", a.fonte.id, f.linha, m.modelo),
                    fonte: a.fonte.id.clone(),
                    categoria: f.categoria.clone(),
                    linha: f.linha.clone(),
                    item: item_do_modelo(&a.fonte, f, m),
                });
            }
        }
        fontes.push(a.fonte);
    }
    itens.sort_by(|a, b| {
        (a.item.fabricante.to_lowercase(), &a.categoria, &a.linha)
            .cmp(&(b.item.fabricante.to_lowercase(), &b.categoria, &b.linha))
            .then(
                a.item
                    .capacidade_kcal_h
                    .total_cmp(&b.item.capacidade_kcal_h),
            )
    });
    Catalogo { fontes, itens }
}

/// O item do cadastro equivalente a um modelo do arquivo.
fn item_do_modelo(fonte: &FonteCatalogo, f: &FamiliaArquivo, m: &ModeloArquivo) -> ItemCadastro {
    // Observação: a do modelo (tensão, gás, classe…) e, depois, a da família (limites, notas).
    let observacao = [m.observacao.as_str(), f.observacao.as_str()]
        .iter()
        .filter(|s| !s.trim().is_empty())
        .cloned()
        .collect::<Vec<_>>()
        .join(" — ");
    ItemCadastro {
        tipo: f.tipo,
        fabricante: f.fabricante.clone(),
        modelo: m.modelo.clone(),
        capacidade_kcal_h: (m.capacidade_kw * KCAL_H_POR_KW).round(),
        potencia_w: (m.potencia_kw * 1000.0).round(),
        observacao,
        tubo_liquido: m.tubo_liquido.clone(),
        tubo_succao: m.tubo_succao.clone(),
        comprimento_max_m: m.comprimento_max_m,
        desnivel_max_m: m.desnivel_max_m,
        vazao_agua_m3h: m.vazao_agua_m3h,
        perda_agua_kpa: m.perda_agua_kpa,
        vrf: m.vrf.clone().or_else(|| f.vrf.clone()).unwrap_or_default(),
        origem: format!(
            "Catálogo Eng HVAC: {} ({}, consultado em {})",
            fonte.documento, f.linha, fonte.consultado_em
        ),
        ..ItemCadastro::default()
    }
}

/// O que a tela pede ao procurar no catálogo.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct FiltroCatalogo {
    /// Texto livre: procura no fabricante, na linha e no modelo (sem diferenciar maiúsculas).
    pub texto: String,
    /// Só deste fabricante (vazio = todos).
    pub fabricante: String,
    /// Só desta categoria (vazio = todas).
    pub categoria: String,
    /// Capacidade mínima (kcal/h); zero = sem mínimo.
    pub capacidade_min: f64,
    /// Capacidade máxima (kcal/h); zero = sem máximo.
    pub capacidade_max: f64,
    /// Quantos itens devolver no máximo (zero = 200).
    pub limite: u32,
}

/// A resposta de uma busca no catálogo.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
pub struct ResultadoCatalogo {
    /// Quantos itens passam no filtro (pode ser mais que os devolvidos).
    pub total: u32,
    /// Os primeiros itens que passam no filtro.
    pub itens: Vec<ItemCatalogo>,
    /// Fabricantes do catálogo inteiro (para a lista da tela), em ordem alfabética.
    pub fabricantes: Vec<String>,
    /// Categorias do catálogo inteiro, em ordem alfabética.
    pub categorias: Vec<String>,
    /// Os documentos de origem.
    pub fontes: Vec<FonteCatalogo>,
}

/// Procura no catálogo.
pub fn buscar(f: &FiltroCatalogo) -> ResultadoCatalogo {
    let c = catalogo();
    let texto = f.texto.trim().to_lowercase();
    let termos: Vec<&str> = texto.split_whitespace().collect();
    let passa = |i: &&ItemCatalogo| {
        let alvo = format!(
            "{} {} {} {}",
            i.item.fabricante, i.linha, i.item.modelo, i.categoria
        )
        .to_lowercase();
        termos.iter().all(|t| alvo.contains(t))
            && (f.fabricante.is_empty() || i.item.fabricante == f.fabricante)
            && (f.categoria.is_empty() || i.categoria == f.categoria)
            && (f.capacidade_min <= 0.0 || i.item.capacidade_kcal_h >= f.capacidade_min)
            && (f.capacidade_max <= 0.0 || i.item.capacidade_kcal_h <= f.capacidade_max)
    };
    let achados: Vec<&ItemCatalogo> = c.itens.iter().filter(passa).collect();
    let limite = if f.limite == 0 {
        200
    } else {
        f.limite as usize
    };
    ResultadoCatalogo {
        total: achados.len() as u32,
        itens: achados.into_iter().take(limite).cloned().collect(),
        fabricantes: unicos(c.itens.iter().map(|i| i.item.fabricante.clone())),
        categorias: unicos(c.itens.iter().map(|i| i.categoria.clone())),
        fontes: c.fontes.clone(),
    }
}

/// Os itens com estas chaves, na ordem pedida (chaves desconhecidas são ignoradas).
pub fn por_chaves(chaves: &[String]) -> Vec<&'static ItemCatalogo> {
    let c = catalogo();
    chaves
        .iter()
        .filter_map(|k| c.itens.iter().find(|i| &i.chave == k))
        .collect()
}

/// Valores distintos, em ordem alfabética sem diferenciar maiúsculas.
fn unicos(v: impl Iterator<Item = String>) -> Vec<String> {
    let mut out: Vec<String> = v.collect();
    out.sort_by_key(|s| s.to_lowercase());
    out.dedup();
    out
}
