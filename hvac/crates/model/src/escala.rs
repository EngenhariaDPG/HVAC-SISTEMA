//! Correção da escala da planta e do que foi desenhado sobre ela.
//!
//! Um DXF lido na unidade errada (desenhado em centímetros e lido como milímetros, por exemplo)
//! fica 10 vezes menor. O usuário corrige de duas formas, as duas chegam aqui como um fator:
//! escolhendo a unidade certa (fator = unidade nova ÷ unidade lida) ou medindo uma distância
//! conhecida na planta (fator = distância real ÷ distância medida).
//!
//! Tudo é multiplicado pelo fator a partir da origem (0, 0) do desenho, então o que estava alinhado
//! continua alinhado. O que foi desenhado por cima (contornos, janelas e portas, dutos, linhas
//! frigorígenas, terminais) só muda se o usuário pedir: se ele desenhou sobre a planta errada, o
//! desenho também está errado; se desenhou à parte, com medidas certas, não está.

use crate::{Planta, Ponto, Projeto};

impl Planta {
    /// Multiplica as linhas pelo fator e guarda a unidade nova.
    pub fn escalar(&mut self, fator: f64) {
        for l in &mut self.linhas {
            for v in l.iter_mut() {
                *v *= fator;
            }
        }
        let antes = if self.fator_para_metro > 0.0 {
            self.fator_para_metro
        } else {
            1.0
        };
        self.fator_para_metro = antes * fator;
    }
}

/// Multiplica um ponto pelo fator.
fn ponto(p: &mut Ponto, fator: f64) {
    p.x *= fator;
    p.y *= fator;
}

impl Projeto {
    /// Escala a planta de fundo e, com `desenho`, tudo o que foi desenhado sobre ela.
    ///
    /// Nas janelas e portas mudam a posição e a largura (que estão sobre a parede, que mudou de
    /// tamanho); a altura e o peitoril são medidas digitadas e ficam como estão.
    pub fn escalar_planta(&mut self, fator: f64, desenho: bool) {
        if let Some(pl) = &mut self.planta {
            pl.escalar(fator);
        }
        if !desenho {
            return;
        }
        for a in &mut self.ambientes {
            a.contorno.iter_mut().for_each(|p| ponto(p, fator));
            for ab in &mut a.aberturas {
                ab.posicao_m *= fator;
                ab.largura_m *= fator;
            }
            a.frigorigena
                .percurso
                .iter_mut()
                .for_each(|p| ponto(p, fator));
        }
        for r in &mut self.redes {
            for t in &mut r.trechos {
                t.percurso.iter_mut().for_each(|p| ponto(p, fator));
                for term in &mut t.terminais {
                    if let Some(p) = &mut term.posicao {
                        ponto(p, fator);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::{Abertura, Ambiente};

    fn projeto() -> Projeto {
        let mut p = Projeto {
            planta: Some(Planta {
                linhas: vec![[0.0, 0.0, 0.4, 0.0]],
                fator_para_metro: 0.001,
                ..Planta::default()
            }),
            ..Projeto::default()
        };
        p.ambientes.push(Ambiente {
            contorno: vec![
                Ponto { x: 0.0, y: 0.0 },
                Ponto { x: 0.4, y: 0.0 },
                Ponto { x: 0.4, y: 0.3 },
            ],
            aberturas: vec![Abertura {
                posicao_m: 0.1,
                largura_m: 0.1,
                altura_m: 1.2,
                ..Abertura::default()
            }],
            ..Ambiente::default()
        });
        p
    }

    #[test]
    fn de_milimetro_para_centimetro() {
        // desenhado em cm e lido como mm: 4 m viraram 0,4 m; fator 10 corrige
        let mut p = projeto();
        p.escalar_planta(10.0, true);
        let pl = p.planta.as_ref().unwrap();
        assert!((pl.linhas[0][2] - 4.0).abs() < 1e-12);
        assert!((pl.fator_para_metro - 0.01).abs() < 1e-12);
        let a = &p.ambientes[0];
        assert!((a.contorno[2].y - 3.0).abs() < 1e-12);
        assert!((a.aberturas[0].largura_m - 1.0).abs() < 1e-12);
        // a altura da janela é digitada: não muda
        assert_eq!(a.aberturas[0].altura_m, 1.2);
    }

    #[test]
    fn so_a_planta_quando_o_desenho_esta_certo() {
        let mut p = projeto();
        p.escalar_planta(10.0, false);
        assert!((p.planta.as_ref().unwrap().linhas[0][2] - 4.0).abs() < 1e-12);
        assert_eq!(p.ambientes[0].contorno[2].y, 0.3);
    }
}
