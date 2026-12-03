//! A rede como árvore: confere os trechos (número repetido, pai que não existe, laço) e dá os
//! filhos de cada nó e o caminho de cada trecho até a raiz.
//!
//! O nó 0 é a raiz (condensadora ou chiller); o nó `n` é a ponta do trecho `n`. Assim, os
//! filhos do nó `n` são os trechos com `pai == n`.

use std::collections::BTreeMap;

/// A rede já conferida.
#[derive(Debug, Clone, Default)]
pub struct Arvore {
    /// Filhos de cada nó (0 = raiz), em ordem de número do trecho.
    pub filhos: BTreeMap<u32, Vec<u32>>,
    /// Pai de cada trecho.
    pub pai: BTreeMap<u32, u32>,
}

impl Arvore {
    /// Monta a árvore a partir dos pares (trecho, pai). Os problemas viram mensagens em
    /// `alertas` e os trechos com problema ficam fora (o resto da rede continua calculado).
    pub fn montar(pares: &[(u32, u32)], nome: &str, alertas: &mut Vec<String>) -> Arvore {
        let mut pai = BTreeMap::new();
        for &(id, p) in pares {
            if id == 0 {
                alertas.push(format!(
                    "{nome}: o trecho 0 é reservado para a saída do equipamento central; renumere"
                ));
            } else if pai.insert(id, p).is_some() {
                alertas.push(format!("{nome}: o trecho {id} aparece duas vezes"));
            }
        }
        // Pai inexistente.
        let sem_pai: Vec<u32> = pai
            .iter()
            .filter(|(_, p)| **p != 0 && !pai.contains_key(p))
            .map(|(id, _)| *id)
            .collect();
        for id in sem_pai {
            alertas.push(format!(
                "{nome}: o trecho {id} sai de um trecho que não existe ({})",
                pai[&id]
            ));
            pai.remove(&id);
        }
        // Laço: subindo pelos pais, um trecho que não chega à raiz em N passos está num ciclo.
        let n = pai.len();
        let em_laco: Vec<u32> = pai
            .keys()
            .copied()
            .filter(|&id| {
                let mut atual = id;
                for _ in 0..=n {
                    match pai.get(&atual) {
                        Some(0) => return false,
                        Some(p) => atual = *p,
                        None => return true,
                    }
                }
                true
            })
            .collect();
        if !em_laco.is_empty() {
            alertas.push(format!(
                "{nome}: os trechos {} formam um laço (a rede tem de ser uma árvore)",
                em_laco
                    .iter()
                    .map(u32::to_string)
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
            for id in &em_laco {
                pai.remove(id);
            }
        }
        let mut filhos: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
        for (&id, &p) in &pai {
            filhos.entry(p).or_default().push(id);
        }
        Arvore { filhos, pai }
    }

    /// Os filhos de um nó.
    pub fn filhos_de(&self, no: u32) -> &[u32] {
        self.filhos.get(&no).map(Vec::as_slice).unwrap_or(&[])
    }

    /// O trecho e todos os que estão a jusante dele.
    pub fn a_jusante(&self, trecho: u32) -> Vec<u32> {
        let mut v = vec![trecho];
        let mut i = 0;
        while i < v.len() {
            v.extend_from_slice(self.filhos_de(v[i]));
            i += 1;
        }
        v
    }

    /// Os trechos da raiz até `trecho`, inclusive (na ordem raiz → ponta).
    pub fn caminho(&self, trecho: u32) -> Vec<u32> {
        let mut v = vec![trecho];
        let mut atual = trecho;
        while let Some(&p) = self.pai.get(&atual) {
            if p == 0 {
                break;
            }
            v.push(p);
            atual = p;
        }
        v.reverse();
        v
    }

    /// Trechos que são pontas (não têm filhos).
    pub fn pontas(&self) -> Vec<u32> {
        self.pai
            .keys()
            .copied()
            .filter(|id| self.filhos_de(*id).is_empty())
            .collect()
    }

    /// A primeira derivação: descendo da raiz enquanto só há um caminho, o primeiro nó com
    /// dois filhos ou mais. Devolve o nó e os trechos percorridos até ele.
    pub fn primeira_derivacao(&self) -> Option<(u32, Vec<u32>)> {
        let mut no = 0;
        let mut antes = Vec::new();
        loop {
            match self.filhos_de(no) {
                [] => return None,
                [unico] => {
                    antes.push(*unico);
                    no = *unico;
                }
                _ => return Some((no, antes)),
            }
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn rede_simples_e_problemas() {
        // 1 sai da raiz; 2 e 3 saem de 1; 4 sai de 3.
        let mut al = Vec::new();
        let a = Arvore::montar(&[(1, 0), (2, 1), (3, 1), (4, 3)], "S", &mut al);
        assert!(al.is_empty());
        assert_eq!(a.a_jusante(3), vec![3, 4]);
        assert_eq!(a.caminho(4), vec![1, 3, 4]);
        assert_eq!(a.pontas(), vec![2, 4]);
        assert_eq!(a.primeira_derivacao(), Some((1, vec![1])));
        // Pai que não existe, repetido e laço.
        let mut al = Vec::new();
        let a = Arvore::montar(&[(1, 0), (2, 9), (1, 0), (5, 6), (6, 5)], "S", &mut al);
        assert_eq!(al.len(), 3, "{al:?}");
        assert_eq!(a.pai.len(), 1);
    }
}
