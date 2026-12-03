//! Cálculo de um sistema VRF.
//!
//! 1. **Capacidade a jusante** de cada trecho = soma das evaporadoras (nominal × quantidade)
//!    que ficam depois dele. A linha principal (o único trecho que sai da condensadora) usa a
//!    capacidade da condensadora, como pedem os manuais.
//! 2. **Diâmetros e derivação**: a primeira faixa da tabela do fabricante cuja capacidade
//!    `ate_kcal_h` cobre a do trecho. Cada nó com `k` saídas leva `k − 1` juntas Y do modelo da
//!    faixa da capacidade a jusante do nó.
//! 3. **Taxa de combinação** = Σ evaporadoras / condensadora, dentro da faixa do fabricante.
//! 4. **Condensadora** contra o pico simultâneo dos ambientes atendidos (soma hora a hora) e cada
//!    ambiente contra as suas evaporadoras.
//! 5. **Comprimentos**: total (soma dos trechos), maior real (condensadora → evaporadora mais
//!    distante), da primeira derivação à mais distante; e os desníveis.
//! 6. **Carga adicional de fluido** = Σ comprimento × g/m da faixa do tubo de líquido.

use crate::arvore::Arvore;
use crate::{br, item, nome_item, simultaneo, CargaAmbiente};
use hvac_model::{Cadastro, DadosVrf, FaixaVrf, SistemaVrf, TipoItem};
use serde::Serialize;
use std::collections::BTreeMap;
use ts_rs::TS;

/// Um trecho da rede, calculado.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
pub struct TrechoVrf {
    /// Número do trecho.
    pub id: u32,
    /// Trecho de onde sai (0 = condensadora).
    pub pai: u32,
    /// Comprimento (m).
    pub comprimento_m: f64,
    /// Capacidade a jusante (kcal/h).
    pub capacidade_kcal_h: f64,
    /// Tubo de líquido.
    pub liquido: String,
    /// Tubo de gás.
    pub gas: String,
    /// Carga adicional deste trecho (kg).
    pub carga_kg: f64,
    /// Ambiente na ponta.
    pub ambiente: Option<String>,
    /// Evaporadoras na ponta ("2 × Marca Modelo").
    pub evaporadora: Option<String>,
}

/// As juntas de um nó da rede.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
pub struct DerivacaoVrf {
    /// Depois de qual trecho (0 = na saída da condensadora).
    pub apos_trecho: u32,
    /// Quantas saídas o nó tem.
    pub saidas: u32,
    /// Quantas juntas Y (saídas − 1).
    pub juntas: u32,
    /// Modelo da junta, da tabela do fabricante.
    pub modelo: String,
    /// Capacidade a jusante do nó (kcal/h).
    pub capacidade_kcal_h: f64,
}

/// O resultado de um sistema VRF.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
pub struct ResultadoVrf {
    /// Nome do sistema.
    pub nome: String,
    /// Condensadora ("Marca Modelo"); vazio sem condensadora.
    pub condensadora: String,
    /// Capacidade nominal da condensadora (kcal/h).
    pub capacidade_kcal_h: f64,
    /// Soma das evaporadoras (kcal/h).
    pub soma_evaporadoras_kcal_h: f64,
    /// Taxa de combinação (%).
    pub taxa_pct: f64,
    /// Pico simultâneo dos ambientes atendidos (kcal/h).
    pub simultanea_kcal_h: f64,
    /// Hora do pico simultâneo (índice 0 a 23).
    pub hora_indice: usize,
    /// Os trechos.
    pub trechos: Vec<TrechoVrf>,
    /// As derivações.
    pub derivacoes: Vec<DerivacaoVrf>,
    /// Comprimento total (m).
    pub total_m: f64,
    /// Maior comprimento real (m).
    pub maior_m: f64,
    /// Da primeira derivação à evaporadora mais distante (m).
    pub apos_primeira_m: f64,
    /// Carga adicional de fluido (kg).
    pub carga_adicional_kg: f64,
    /// Avisos.
    pub alertas: Vec<String>,
}

/// A faixa da tabela para a capacidade; sem faixa que cubra, a maior, com alerta.
fn faixa<'a>(d: &'a DadosVrf, cap: f64, onde: &str, al: &mut Vec<String>) -> Option<&'a FaixaVrf> {
    let f = d.faixas.iter().find(|f| f.ate_kcal_h + 1e-6 >= cap);
    if f.is_none() && !d.faixas.is_empty() {
        al.push(format!(
            "{onde}: {} kcal/h passa da maior faixa da tabela do fabricante; usado o maior diâmetro",
            br(cap, 0)
        ));
    }
    f.or(d.faixas.last())
}

/// Capacidade nominal das evaporadoras na ponta de cada trecho (kcal/h).
fn na_ponta(s: &SistemaVrf, cad: &Cadastro, al: &mut Vec<String>) -> BTreeMap<u32, f64> {
    let mut m = BTreeMap::new();
    for r in &s.ramos {
        match item(cad, r.evaporadora) {
            Some(e) => {
                if e.tipo != TipoItem::Evaporadora {
                    al.push(format!(
                        "{}: no trecho {} o item não é evaporadora",
                        s.nome, r.id
                    ));
                }
                m.insert(r.id, e.capacidade_kcal_h * f64::from(r.quantidade.max(1)));
            }
            None if r.ambiente.is_some() => {
                al.push(format!(
                    "{}: o trecho {} atende um ambiente mas não tem evaporadora",
                    s.nome, r.id
                ));
            }
            None => {}
        }
    }
    m
}

/// Calcula o sistema VRF.
pub fn calcular_vrf(s: &SistemaVrf, cad: &Cadastro, cargas: &[CargaAmbiente]) -> ResultadoVrf {
    let mut al = Vec::new();
    let pares: Vec<(u32, u32)> = s.ramos.iter().map(|r| (r.id, r.pai)).collect();
    let arv = Arvore::montar(&pares, &s.nome, &mut al);
    let cond = item(cad, s.condensadora);
    if cond.is_none() {
        al.push(format!(
            "{}: escolha a condensadora VRF no cadastro",
            s.nome
        ));
    }
    if cond.is_some_and(|c| c.tipo != TipoItem::CondensadoraVrf) {
        al.push(format!(
            "{}: o item escolhido não é condensadora VRF",
            s.nome
        ));
    }
    let mut dados = cond.map(|c| c.vrf.clone()).unwrap_or_default();
    // A busca de faixa pega a primeira que cobre: a tabela tem de estar em ordem crescente.
    dados
        .faixas
        .sort_by(|a, b| a.ate_kcal_h.total_cmp(&b.ate_kcal_h));
    if cond.is_some() && dados.faixas.is_empty() {
        al.push(format!(
            "{}: cadastre a tabela de diâmetros e derivações da condensadora (manual do fabricante)",
            s.nome
        ));
    }
    let cap_cond = cond.map_or(0.0, |c| c.capacidade_kcal_h);
    let ponta = na_ponta(s, cad, &mut al);
    // Capacidade a jusante de cada trecho.
    let jusante = |t: u32| -> f64 { arv.a_jusante(t).iter().filter_map(|x| ponta.get(x)).sum() };
    let soma_evap: f64 = ponta.values().sum();
    let taxa = if cap_cond > 0.0 {
        soma_evap / cap_cond * 100.0
    } else {
        0.0
    };
    let trechos = trechos(s, cad, &arv, &dados, cap_cond, &jusante, cargas, &mut al);
    let derivacoes = derivacoes(&arv, &dados, &jusante, &s.nome, &mut al);
    let mut r = ResultadoVrf {
        nome: s.nome.clone(),
        condensadora: cond.map(nome_item).unwrap_or_default(),
        capacidade_kcal_h: cap_cond,
        soma_evaporadoras_kcal_h: soma_evap,
        taxa_pct: taxa,
        simultanea_kcal_h: 0.0,
        hora_indice: 0,
        carga_adicional_kg: trechos.iter().map(|t| t.carga_kg).sum(),
        total_m: trechos.iter().map(|t| t.comprimento_m).sum(),
        maior_m: 0.0,
        apos_primeira_m: 0.0,
        trechos,
        derivacoes,
        alertas: Vec::new(),
    };
    comprimentos(&mut r, &arv);
    capacidades(&mut r, s, cad, cargas, &mut al);
    limites(&r, s, &dados, &mut al);
    r.alertas = al;
    r
}

/// Os trechos com capacidade, diâmetros e carga.
#[allow(clippy::too_many_arguments)]
fn trechos(
    s: &SistemaVrf,
    cad: &Cadastro,
    arv: &Arvore,
    d: &DadosVrf,
    cap_cond: f64,
    jusante: &dyn Fn(u32) -> f64,
    cargas: &[CargaAmbiente],
    al: &mut Vec<String>,
) -> Vec<TrechoVrf> {
    s.ramos
        .iter()
        .filter(|r| arv.pai.contains_key(&r.id))
        .map(|r| {
            // A linha principal (único trecho saindo da condensadora) segue a capacidade dela.
            let principal = r.pai == 0 && arv.filhos_de(0).len() == 1 && cap_cond > 0.0;
            let cap = if principal { cap_cond } else { jusante(r.id) };
            let f = faixa(d, cap, &format!("{}, trecho {}", s.nome, r.id), al);
            let ambiente = r
                .ambiente
                .and_then(|id| cargas.iter().find(|c| c.id == id))
                .map(|c| c.nome.to_string());
            TrechoVrf {
                id: r.id,
                pai: r.pai,
                comprimento_m: r.comprimento_m.max(0.0),
                capacidade_kcal_h: cap,
                liquido: f.map(|f| f.liquido.clone()).unwrap_or_default(),
                gas: f.map(|f| f.gas.clone()).unwrap_or_default(),
                carga_kg: f.map_or(0.0, |f| f.carga_g_m * r.comprimento_m.max(0.0) / 1000.0),
                ambiente,
                evaporadora: item(cad, r.evaporadora)
                    .map(|e| format!("{} × {}", r.quantidade.max(1), nome_item(e))),
            }
        })
        .collect()
}

/// As juntas de cada nó com duas saídas ou mais.
fn derivacoes(
    arv: &Arvore,
    d: &DadosVrf,
    jusante: &dyn Fn(u32) -> f64,
    nome: &str,
    al: &mut Vec<String>,
) -> Vec<DerivacaoVrf> {
    arv.filhos
        .iter()
        .filter(|(_, f)| f.len() >= 2)
        .map(|(&no, f)| {
            let cap: f64 = f.iter().map(|t| jusante(*t)).sum();
            let modelo = faixa(d, cap, &format!("{nome}, derivação após o trecho {no}"), al)
                .map(|x| x.derivacao.clone())
                .unwrap_or_default();
            DerivacaoVrf {
                apos_trecho: no,
                saidas: f.len() as u32,
                juntas: f.len() as u32 - 1,
                modelo,
                capacidade_kcal_h: cap,
            }
        })
        .collect()
}

/// Maior comprimento real e o comprimento depois da primeira derivação.
fn comprimentos(r: &mut ResultadoVrf, arv: &Arvore) {
    let comp: BTreeMap<u32, f64> = r.trechos.iter().map(|t| (t.id, t.comprimento_m)).collect();
    let soma = |v: &[u32]| -> f64 { v.iter().filter_map(|t| comp.get(t)).sum() };
    r.maior_m = arv
        .pontas()
        .iter()
        .map(|p| soma(&arv.caminho(*p)))
        .fold(0.0, f64::max);
    if let Some((_, antes)) = arv.primeira_derivacao() {
        r.apos_primeira_m = (r.maior_m - soma(&antes)).max(0.0);
    }
}

/// Condensadora contra o pico simultâneo e cada ambiente contra as suas evaporadoras.
fn capacidades(
    r: &mut ResultadoVrf,
    s: &SistemaVrf,
    cad: &Cadastro,
    cargas: &[CargaAmbiente],
    al: &mut Vec<String>,
) {
    let ids: Vec<u64> = s.ramos.iter().filter_map(|x| x.ambiente).collect();
    let (h, kcal) = simultaneo(cargas, &ids);
    (r.hora_indice, r.simultanea_kcal_h) = (h, kcal);
    if r.capacidade_kcal_h > 0.0 && kcal > r.capacidade_kcal_h * 1.001 {
        al.push(format!(
            "{}: a condensadora ({} kcal/h) não cobre o pico simultâneo dos ambientes ({} kcal/h)",
            s.nome,
            br(r.capacidade_kcal_h, 0),
            br(kcal, 0)
        ));
    }
    let mut por_ambiente: BTreeMap<u64, f64> = BTreeMap::new();
    for x in &s.ramos {
        if let (Some(a), Some(e)) = (x.ambiente, item(cad, x.evaporadora)) {
            *por_ambiente.entry(a).or_default() +=
                e.capacidade_kcal_h * f64::from(x.quantidade.max(1));
        }
    }
    for (a, cap) in por_ambiente {
        if let Some(c) = cargas.iter().find(|c| c.id == a) {
            if c.pico() > cap * 1.001 {
                al.push(format!(
                    "{}: as evaporadoras de {} ({} kcal/h) não cobrem o pico do ambiente ({} kcal/h)",
                    s.nome,
                    c.nome,
                    br(cap, 0),
                    br(c.pico(), 0)
                ));
            }
        }
    }
}

/// Taxa de combinação, comprimentos e desníveis contra os limites do fabricante.
fn limites(r: &ResultadoVrf, s: &SistemaVrf, d: &DadosVrf, al: &mut Vec<String>) {
    if r.capacidade_kcal_h > 0.0 && (r.taxa_pct < d.taxa_min_pct || r.taxa_pct > d.taxa_max_pct) {
        al.push(format!(
            "{}: taxa de combinação de {} % fora da faixa do fabricante ({} a {} %)",
            s.nome,
            br(r.taxa_pct, 0),
            br(d.taxa_min_pct, 0),
            br(d.taxa_max_pct, 0)
        ));
    }
    let checar = |valor: f64, limite: f64, o_que: &str, al: &mut Vec<String>| {
        if limite > 0.0 && valor > limite {
            al.push(format!(
                "{}: {o_que} de {} m passa do limite do fabricante ({} m)",
                s.nome,
                br(valor, 1),
                br(limite, 1)
            ));
        }
    };
    checar(r.total_m, d.total_max_m, "comprimento total", al);
    checar(r.maior_m, d.maior_max_m, "maior comprimento real", al);
    checar(
        r.apos_primeira_m,
        d.apos_primeira_max_m,
        "comprimento após a primeira derivação",
        al,
    );
    checar(
        s.desnivel_m.abs(),
        d.desnivel_max_m,
        "desnível entre condensadora e evaporadoras",
        al,
    );
    checar(
        s.desnivel_internas_m.abs(),
        d.desnivel_internas_max_m,
        "desnível entre evaporadoras",
        al,
    );
}

#[cfg(test)]
mod testes;
