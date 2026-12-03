//! Cálculo de uma rede inteira: vazões pela árvore, seção e perdas de cada trecho, caminho crítico,
//! pressão do ventilador e lista de material.

use crate::{
    bitola, diametro_circular, diametro_equivalente, largura_cm, perda_unitaria, peso_chapa,
    pressao_dinamica, velocidade_circular,
};
use hvac_model::{FormaDuto, Rede, Trecho};
use serde::Serialize;
use std::collections::HashMap;
use ts_rs::TS;

/// mmca → Pa.
const PA_POR_MMCA: f64 = 9.806_65;
/// Altura máxima sugerida quando o usuário não fixa a altura (cm).
const ALTURA_MAX_AUTO: f64 = 40.0;

/// O resultado de um trecho.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
pub struct ResultadoTrecho {
    /// Id do trecho.
    pub id: u64,
    /// Nome.
    pub nome: String,
    /// Vazão (m³/h).
    pub vazao_m3h: f64,
    /// Largura adotada (cm); no circular, o diâmetro.
    pub largura_cm: f64,
    /// Altura adotada (cm); no circular, o diâmetro.
    pub altura_cm: f64,
    /// Largura que o cálculo pediu antes de arredondar (cm).
    pub largura_calculada_cm: f64,
    /// Diâmetro equivalente (cm).
    pub diametro_eq_cm: f64,
    /// Velocidade real na seção (m/s).
    pub velocidade_m_s: f64,
    /// Comprimento (m).
    pub comprimento_m: f64,
    /// Perda unitária (mmca/m).
    pub perda_unitaria_mmca_m: f64,
    /// Perda distribuída (mmca).
    pub perda_distribuida_mmca: f64,
    /// Perdas localizadas (mmca).
    pub perda_localizada_mmca: f64,
    /// Perda do trecho (mmca).
    pub perda_mmca: f64,
    /// Perda acumulada do equipamento até o fim do trecho (mmca).
    pub acumulada_mmca: f64,
    /// Bitola da chapa (`None` = fora da tabela).
    pub bitola: Option<f64>,
    /// Área de chapa (m²).
    pub area_chapa_m2: f64,
    /// Vazão de cada terminal (m³/h), na ordem dos terminais.
    pub vazao_terminais_m3h: Vec<f64>,
    /// Está no caminho crítico?
    pub critico: bool,
}

/// Uma linha da lista de material.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
pub struct Material {
    /// O que é ("Chapa galvanizada #24").
    pub nome: String,
    /// Quantidade.
    pub quantidade: f64,
    /// Unidade ("kg", "m²").
    pub unidade: String,
}

/// O resultado da rede.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
pub struct ResultadoRede {
    /// Id da rede.
    pub id: u64,
    /// Nome.
    pub nome: String,
    /// Trechos, na ordem da rede.
    pub trechos: Vec<ResultadoTrecho>,
    /// Vazão total na saída do equipamento (m³/h).
    pub vazao_total_m3h: f64,
    /// Perda do caminho crítico (mmca).
    pub perda_critica_mmca: f64,
    /// Pressão do ventilador com a margem (mmca).
    pub pressao_mmca: f64,
    /// A mesma em Pa.
    pub pressao_pa: f64,
    /// Ids do caminho crítico, do equipamento à ponta.
    pub caminho_critico: Vec<u64>,
    /// Lista de material.
    pub materiais: Vec<Material>,
    /// Avisos.
    pub alertas: Vec<String>,
}

/// Árvore da rede: filhos de cada trecho e as raízes (com pai inexistente tratado como raiz).
struct Arvore<'a> {
    por_id: HashMap<u64, &'a Trecho>,
    filhos: HashMap<u64, Vec<u64>>,
}

impl<'a> Arvore<'a> {
    fn nova(rede: &'a Rede, alertas: &mut Vec<String>) -> Self {
        let por_id: HashMap<u64, &Trecho> = rede.trechos.iter().map(|t| (t.id, t)).collect();
        let mut filhos: HashMap<u64, Vec<u64>> = HashMap::new();
        for t in &rede.trechos {
            if let Some(p) = t.pai {
                if por_id.contains_key(&p) && p != t.id {
                    filhos.entry(p).or_default().push(t.id);
                } else {
                    alertas.push(format!(
                        "{}: o trecho {} aponta para um trecho que não existe",
                        rede.nome, t.nome
                    ));
                }
            }
        }
        Arvore { por_id, filhos }
    }

    fn pai(&self, t: &Trecho) -> Option<u64> {
        t.pai.filter(|p| self.por_id.contains_key(p) && *p != t.id)
    }
}

/// Vazões de todos os trechos (com proteção contra ciclo: um trecho visitado duas vezes vale zero).
fn vazoes(arv: &Arvore, terminais: &HashMap<u64, Vec<f64>>) -> HashMap<u64, f64> {
    fn de(
        id: u64,
        arv: &Arvore,
        term: &HashMap<u64, Vec<f64>>,
        memo: &mut HashMap<u64, f64>,
        caminho: &mut Vec<u64>,
    ) -> f64 {
        if let Some(v) = memo.get(&id) {
            return *v;
        }
        if caminho.contains(&id) {
            return 0.0;
        }
        caminho.push(id);
        let t = arv.por_id[&id];
        let v = match t.vazao_m3h {
            Some(v) => v.max(0.0),
            None => {
                let filhos: f64 = arv.filhos.get(&id).map_or(0.0, |f| {
                    f.iter().map(|c| de(*c, arv, term, memo, caminho)).sum()
                });
                filhos + term.get(&id).map_or(0.0, |v| v.iter().sum())
            }
        };
        caminho.pop();
        memo.insert(id, v);
        v
    }
    let mut memo = HashMap::new();
    for id in arv.por_id.keys() {
        de(*id, arv, terminais, &mut memo, &mut Vec::new());
    }
    memo
}

/// Seção, velocidade e perdas de um trecho com a vazão já conhecida.
fn secao(rede: &Rede, t: &Trecho, q: f64) -> ResultadoTrecho {
    let (largura_calc, largura, altura, de) = match t.forma {
        FormaDuto::Circular => {
            let calc = diametro_circular(q, rede.perda_mmca_m);
            let d = if t.altura_cm > 0.0 {
                t.altura_cm
            } else {
                calc.ceil()
            };
            (calc, d, d, d)
        }
        FormaDuto::Retangular => {
            let altura = if t.altura_cm > 0.0 {
                t.altura_cm
            } else {
                (diametro_circular(q, rede.perda_mmca_m) * 0.9)
                    .round()
                    .clamp(10.0, ALTURA_MAX_AUTO)
            };
            let calc = largura_cm(q, altura, rede.perda_mmca_m);
            let largura = t.largura_cm.unwrap_or_else(|| calc.ceil().max(10.0));
            (calc, largura, altura, diametro_equivalente(largura, altura))
        }
    };
    let v_eq = velocidade_circular(q, de);
    let area_secao_m2 = match t.forma {
        FormaDuto::Circular => std::f64::consts::PI * (de / 100.0).powi(2) / 4.0,
        FormaDuto::Retangular => largura * altura / 1e4,
    };
    let perimetro_m = match t.forma {
        FormaDuto::Circular => std::f64::consts::PI * de / 100.0,
        FormaDuto::Retangular => 2.0 * (largura + altura) / 100.0,
    };
    let l = t.comprimento();
    let unit = perda_unitaria(de, v_eq);
    let pd = pressao_dinamica(v_eq);
    let localizada: f64 = t
        .singularidades
        .iter()
        .map(|s| s.coeficiente * s.quantidade * pd)
        .sum();
    ResultadoTrecho {
        id: t.id,
        nome: t.nome.clone(),
        vazao_m3h: q,
        largura_cm: largura,
        altura_cm: altura,
        largura_calculada_cm: largura_calc,
        diametro_eq_cm: de,
        velocidade_m_s: if area_secao_m2 > 0.0 {
            q / 3600.0 / area_secao_m2
        } else {
            0.0
        },
        comprimento_m: l,
        perda_unitaria_mmca_m: unit,
        perda_distribuida_mmca: unit * l,
        perda_localizada_mmca: localizada,
        perda_mmca: unit * l + localizada,
        acumulada_mmca: 0.0,
        bitola: bitola(rede.norma_chapa, largura.max(altura)),
        area_chapa_m2: perimetro_m * l,
        vazao_terminais_m3h: Vec::new(),
        critico: false,
    }
}

/// Acumula as perdas do equipamento até cada trecho e marca o caminho crítico.
fn caminho_critico(arv: &Arvore, res: &mut [ResultadoTrecho]) -> (f64, Vec<u64>) {
    let idx: HashMap<u64, usize> = res.iter().enumerate().map(|(i, r)| (r.id, i)).collect();
    for i in 0..res.len() {
        let mut soma = 0.0;
        let mut atual = Some(res[i].id);
        let mut vistos = Vec::new();
        while let Some(id) = atual {
            if vistos.contains(&id) {
                break; // ciclo: para aqui
            }
            vistos.push(id);
            soma += res[idx[&id]].perda_mmca;
            atual = arv.pai(arv.por_id[&id]);
        }
        res[i].acumulada_mmca = soma;
    }
    let Some(ponta) = res
        .iter()
        .max_by(|a, b| a.acumulada_mmca.total_cmp(&b.acumulada_mmca))
    else {
        return (0.0, Vec::new());
    };
    let maior = ponta.acumulada_mmca;
    let mut caminho = Vec::new();
    let mut atual = Some(ponta.id);
    while let Some(id) = atual {
        if caminho.contains(&id) {
            break;
        }
        caminho.push(id);
        atual = arv.pai(arv.por_id[&id]);
    }
    caminho.reverse();
    for id in &caminho {
        res[idx[id]].critico = true;
    }
    (maior, caminho)
}

/// Lista de material: chapa por bitola (30 % de perdas, como a planilha) e isolamento (20 %).
fn materiais(rede: &Rede, res: &[ResultadoTrecho]) -> Vec<Material> {
    let mut por_bitola: Vec<(u32, f64)> = Vec::new();
    let (mut termico, mut acustico, mut area) = (0.0, 0.0, 0.0);
    for (t, r) in rede.trechos.iter().zip(res) {
        area += r.area_chapa_m2;
        if let Some(b) = r.bitola {
            let k = b.trunc() as u32;
            match por_bitola.iter_mut().find(|(x, _)| *x == k) {
                Some(e) => e.1 += r.area_chapa_m2,
                None => por_bitola.push((k, r.area_chapa_m2)),
            }
        }
        if t.isolamento_termico {
            termico += r.area_chapa_m2 * 1.2;
        }
        if t.isolamento_acustico {
            acustico += r.area_chapa_m2 * 1.2;
        }
    }
    por_bitola.sort_by_key(|b| std::cmp::Reverse(b.0));
    let mut m: Vec<Material> = por_bitola
        .into_iter()
        .map(|(b, a)| Material {
            nome: format!("Chapa galvanizada #{b}"),
            quantidade: a * peso_chapa(b as f64) * 1.3,
            unidade: "kg".into(),
        })
        .collect();
    m.push(Material {
        nome: "Área de duto".into(),
        quantidade: area,
        unidade: "m²".into(),
    });
    if termico > 0.0 {
        m.push(Material {
            nome: "Isolamento térmico".into(),
            quantidade: termico,
            unidade: "m²".into(),
        });
    }
    if acustico > 0.0 {
        m.push(Material {
            nome: "Isolamento acústico".into(),
            quantidade: acustico,
            unidade: "m²".into(),
        });
    }
    m
}

/// Calcula a rede. `alvo(ambiente)` é a vazão que a rede leva ao ambiente (insuflamento, ar
/// externo ou exaustão, conforme o tipo), repartida entre os terminais do ambiente nesta rede.
pub fn calcular(rede: &Rede, alvo: &dyn Fn(u64) -> f64) -> ResultadoRede {
    let mut alertas = Vec::new();
    let arv = Arvore::nova(rede, &mut alertas);
    // terminais por ambiente, para repartir a vazão do ambiente
    let mut por_ambiente: HashMap<u64, f64> = HashMap::new();
    for t in &rede.trechos {
        for term in t.terminais.iter().filter(|x| x.vazao_m3h <= 0.0) {
            if let Some(a) = term.ambiente {
                *por_ambiente.entry(a).or_default() += 1.0;
            }
        }
    }
    let terminais: HashMap<u64, Vec<f64>> = rede
        .trechos
        .iter()
        .map(|t| {
            let v = t.terminais.iter().map(|x| match x.ambiente {
                Some(a) if x.vazao_m3h <= 0.0 => alvo(a) / por_ambiente[&a],
                _ => x.vazao_m3h.max(0.0),
            });
            (t.id, v.collect())
        })
        .collect();
    let q = vazoes(&arv, &terminais);
    let mut res: Vec<ResultadoTrecho> = rede
        .trechos
        .iter()
        .map(|t| {
            let mut r = secao(rede, t, q[&t.id]);
            r.vazao_terminais_m3h = terminais[&t.id].clone();
            if r.velocidade_m_s > rede.velocidade_max_m_s {
                alertas.push(format!(
                    "{}: trecho {} a {:.1} m/s (máximo {:.1})",
                    rede.nome, t.nome, r.velocidade_m_s, rede.velocidade_max_m_s
                ));
            }
            if r.bitola.is_none() && r.vazao_m3h > 0.0 {
                alertas.push(format!(
                    "{}: trecho {} maior que a tabela de bitolas",
                    rede.nome, t.nome
                ));
            }
            if r.vazao_m3h > 0.0 && r.comprimento_m <= 0.0 {
                alertas.push(format!(
                    "{}: trecho {} sem comprimento (desenhe ou digite)",
                    rede.nome, t.nome
                ));
            }
            r
        })
        .collect();
    let (critica, caminho) = caminho_critico(&arv, &mut res);
    let pressao = critica * (1.0 + rede.margem_pct / 100.0);
    let total = rede
        .trechos
        .iter()
        .filter(|t| arv.pai(t).is_none())
        .map(|t| q[&t.id])
        .sum();
    ResultadoRede {
        id: rede.id,
        nome: rede.nome.clone(),
        materiais: materiais(rede, &res),
        trechos: res,
        vazao_total_m3h: total,
        perda_critica_mmca: critica,
        pressao_mmca: pressao,
        pressao_pa: pressao * PA_POR_MMCA,
        caminho_critico: caminho,
        alertas,
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use hvac_model::{Singularidade, Terminal};

    /// Tronco 1 → (2, 3); 2 leva dois terminais do ambiente 10; 3 leva 300 m³/h digitados.
    fn rede() -> Rede {
        let tr = |id, pai, comp| Trecho {
            id,
            nome: id.to_string(),
            pai,
            altura_cm: 20.0,
            comprimento_m: comp,
            ..Trecho::default()
        };
        let mut t2 = tr(2, Some(1), 8.0);
        t2.terminais = vec![
            Terminal {
                id: 20,
                ambiente: Some(10),
                ..Terminal::default()
            },
            Terminal {
                id: 21,
                ambiente: Some(10),
                ..Terminal::default()
            },
        ];
        let mut t3 = tr(3, Some(1), 3.0);
        t3.terminais = vec![Terminal {
            id: 30,
            vazao_m3h: 300.0,
            ..Terminal::default()
        }];
        let mut t1 = tr(1, None, 5.0);
        t1.singularidades.push(Singularidade {
            nome: "Curva".into(),
            coeficiente: 0.3,
            quantidade: 2.0,
        });
        Rede {
            id: 1,
            nome: "Teste".into(),
            trechos: vec![t1, t2, t3],
            ..Rede::default()
        }
    }

    #[test]
    fn vazoes_pela_arvore() {
        let r = calcular(&rede(), &|a| if a == 10 { 800.0 } else { 0.0 });
        assert_eq!(r.trechos[1].vazao_terminais_m3h, vec![400.0, 400.0]);
        assert_eq!(r.trechos[1].vazao_m3h, 800.0);
        assert_eq!(r.trechos[0].vazao_m3h, 1100.0);
        assert_eq!(r.vazao_total_m3h, 1100.0);
    }

    #[test]
    fn caminho_critico_e_pressao() {
        let r = calcular(&rede(), &|_| 800.0);
        // o ramo de 8 m com 800 m³/h perde mais que o de 3 m com 300 m³/h
        assert_eq!(r.caminho_critico, vec![1, 2]);
        let esperado = r.trechos[0].perda_mmca + r.trechos[1].perda_mmca;
        assert!((r.perda_critica_mmca - esperado).abs() < 1e-12);
        assert!((r.pressao_mmca - esperado / 0.9).abs() < 1e-9);
        assert!(r.trechos[0].perda_localizada_mmca > 0.0);
        // a perda unitária fica perto da de projeto (a largura é arredondada para cima)
        assert!(r.trechos[0].perda_unitaria_mmca_m <= 0.09 + 1e-9);
        assert!(r.materiais.iter().any(|m| m.nome.starts_with("Chapa")));
    }

    #[test]
    fn ciclo_nao_trava() {
        let mut r = rede();
        r.trechos[0].pai = Some(2); // 1 → 2 → 1
        let res = calcular(&r, &|_| 800.0);
        assert_eq!(res.trechos.len(), 3);
    }
}
