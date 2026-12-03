//! A leitura das abas, separada do calamine para ser testada com grades montadas à mão.

use crate::ErroPlanilha;
use hvac_model::{
    Ambiente, AreasManuais, Classificacao, Cobertura, EquipamentoInterno, FachadaManual,
    Iluminacao, Pessoas, Projeto, Rumo, TipoCobertura, Vizinhos,
};

/// O que o importador precisa de uma aba: números e textos por linha e coluna (a partir de 1).
pub trait Grade {
    /// O número da célula (vazio ou texto = 0).
    fn numero(&self, linha: u32, coluna: u32) -> f64;
    /// O texto da célula (vazio = "").
    fn texto(&self, linha: u32, coluna: u32) -> String;
    /// Quantas linhas a aba tem.
    fn linhas(&self) -> u32;
}

/// Uma aba de ambiente com a busca por rótulo.
struct Aba<'a> {
    g: &'a dyn Grade,
    nome: String,
}

impl Aba<'_> {
    /// Primeira linha depois de `depois` cujo rótulo (coluna A) começa com `prefixo`.
    fn linha(&self, prefixo: &str, depois: u32) -> Result<u32, ErroPlanilha> {
        let p = prefixo.to_uppercase();
        (depois + 1..=self.g.linhas())
            .find(|&r| self.g.texto(r, 1).to_uppercase().starts_with(&p))
            .ok_or_else(|| {
                ErroPlanilha::Formato(format!("{}: não achei a linha \"{prefixo}\"", self.nome))
            })
    }

    fn v(&self, r: u32, c: u32) -> f64 {
        self.g.numero(r, c)
    }

    /// Os 24 valores das colunas B a Y (6 h a 5 h).
    fn horas(&self, r: u32) -> Vec<f64> {
        (2..=25).map(|c| self.v(r, c)).collect()
    }
}

/// O rumo escrito no bloco de uma fachada.
fn rumo_do_texto(t: &str) -> Option<Rumo> {
    Rumo::TODOS
        .into_iter()
        .find(|r| r.nome() == t.trim().to_uppercase())
}

/// Fachadas externas: um bloco "PAREDES EXTERNAS" por orientação, com a linha "ÁREA" embaixo.
fn fachadas(a: &Aba) -> Vec<FachadaManual> {
    let mut v = Vec::new();
    let mut r = 0;
    while let Ok(bloco) = a.linha("PAREDES EXTERNAS", r) {
        r = bloco;
        let Some(rumo) = (2..10).find_map(|c| rumo_do_texto(&a.g.texto(bloco, c))) else {
            continue;
        };
        if let Ok(area) = a.linha("ÁREA", bloco) {
            let (alv, vid) = (a.v(area, 4), a.v(area, 5));
            if alv + vid > 0.0 {
                v.push(FachadaManual {
                    rumo,
                    alvenaria_m2: alv,
                    vidro_m2: vid,
                });
            }
        }
    }
    v
}

/// Teto e telhado da planilha → a cobertura do ambiente.
fn cobertura(a: &Aba, depois: u32) -> Result<(Cobertura, f64), ErroPlanilha> {
    let te = a.linha("TETO", depois)?;
    let (lt, ct, at) = (
        a.linha("LARGURA", te)?,
        a.linha("COMPRIMENTO", te)?,
        a.linha("ÁREA", te)?,
    );
    let th = a.linha("TELHADOS", te)?;
    let (lh, ch, ah) = (
        a.linha("LARGURA", th)?,
        a.linha("COMPRIMENTO", th)?,
        a.linha("ÁREA", th)?,
    );
    let fracao = |sol: f64, sombra: f64| {
        if sol + sombra > 0.0 {
            sol / (sol + sombra)
        } else {
            1.0
        }
    };
    let c = if a.v(ah, 3) > 0.0 {
        Cobertura {
            tipo: TipoCobertura::Telhado,
            fracao_sol: fracao(a.v(lh, 7), a.v(ch, 7)),
        }
    } else if a.v(at, 3) > 0.0 && a.v(lt, 7) + a.v(ct, 7) > 0.0 {
        Cobertura {
            tipo: TipoCobertura::LajeExposta,
            fracao_sol: fracao(a.v(lt, 7), a.v(ct, 7)),
        }
    } else if a.v(at, 3) > 0.0 && a.v(at, 7) > 0.0 {
        Cobertura {
            tipo: TipoCobertura::ForroNaoCondicionado,
            fracao_sol: 1.0,
        }
    } else {
        Cobertura::default()
    };
    Ok((c, a.v(at, 9)))
}

/// Pessoas, iluminação e equipamentos (a partir do bloco do telhado).
fn internas(a: &Aba, depois: u32) -> Result<(Pessoas, Iluminacao, f64, Vec<f64>), ErroPlanilha> {
    let ps = a.linha("PESSOAS", depois)?;
    let npes = a.linha("NO PESSOAS", ps)?;
    let h = a.horas(npes);
    let max = h.iter().copied().fold(0.0, f64::max);
    let pessoas = Pessoas {
        quantidade: max,
        calor_total_kcal_h: a.v(a.linha("CALOR", ps)?, 3),
        perfil: h
            .iter()
            .map(|x| if max > 0.0 { x / max } else { 0.0 })
            .collect(),
    };
    let il = a.linha("ILUMINAÇÃO", npes)?;
    let cil = a.linha("CALOR", il)?;
    let ilum = Iluminacao {
        w_m2: a.v(cil, 2),
        fator_reator: a.v(cil, 5),
        perfil: a.horas(a.linha("Perfil de Uso", cil)?),
    };
    let eq = a.linha("EQUIPAMENTO", cil)?;
    Ok((
        pessoas,
        ilum,
        a.v(a.linha("Potencia", eq)?, 2),
        a.horas(a.linha("Perfil de Demanda", eq)?),
    ))
}

/// Um ambiente a partir da aba dele.
fn ambiente(id: u64, nome: &str, g: &dyn Grade) -> Result<Ambiente, ErroPlanilha> {
    let a = Aba {
        g,
        nome: nome.to_string(),
    };
    let pi = a.linha("PAREDES INTERNAS", 0)?;
    let ar_pi = a.linha("ÁREA", pi)?;
    let pz = a.linha("PISO", pi)?;
    let pt = a.linha("PORTAS", pz)?;
    let (cobertura, dt_forro) = cobertura(&a, pt)?;
    let (pessoas, iluminacao, potencia, perfil_eq) = internas(&a, a.linha("TELHADOS", pt)?)?;
    Ok(Ambiente {
        id,
        nome: nome.to_string(),
        tipo_uso: hvac_norms::tipo_pelo_nome(nome).into(),
        classificacao: Classificacao {
            observacao:
                "Importado da planilha de carga térmica; tipo de uso sugerido pelo nome, confira"
                    .into(),
            ..Classificacao::default()
        },
        areas_manuais: AreasManuais {
            area_piso_m2: a.v(a.linha("ÁREA", pz)?, 3),
            fachadas: fachadas(&a),
            parede_interna_m2: a.v(ar_pi, 4),
            vidro_interno_m2: a.v(ar_pi, 5),
            portas_m2: a.v(a.linha("ÁREA", pt)?, 3),
        },
        vizinhos: Vizinhos {
            dt_parede_interna: a.v(a.linha("DIFERENCIAL DE PAREDE", pi)?, 4),
            dt_piso: a.v(a.linha("DIFERENCIAL INTERNA", pz)?, 2),
            dt_porta: a.v(a.linha("DIFERENCIAL DE PAREDE", pt)?, 4),
            dt_forro,
            piso_troca_calor: true,
        },
        cobertura,
        pessoas,
        iluminacao,
        equipamentos: if potencia > 0.0 {
            vec![EquipamentoInterno {
                nome: "Equipamentos (planilha)".into(),
                potencia_w: potencia,
                quantidade: 1.0,
            }]
        } else {
            Vec::new()
        },
        perfil_equipamentos: perfil_eq,
        ar_externo_m3h_pessoa: Some(a.v(a.linha("AR DE RENOVA", 0)?, 3)),
        fator_seguranca_pct: a.v(a.linha("Carga térmica Final", 0)?, 5),
        ..Ambiente::default()
    })
}

/// Condições, fatores e transmitâncias do projeto, da primeira aba.
fn condicoes(p: &mut Projeto, g: &dyn Grade) -> Result<(), ErroPlanilha> {
    let a = Aba {
        g,
        nome: "C1".into(),
    };
    let (ext, int, sup) = (
        a.linha("EXTERNA", 0)?,
        a.linha("INTERNA", 0)?,
        a.linha("INSUFLAMENTO", 0)?,
    );
    p.clima.tbs_ext = a.v(ext, 2);
    p.clima.ur_ext = a.v(ext, 5);
    p.clima.tbs_int = a.v(int, 2);
    p.clima.ur_int = a.v(int, 5);
    p.clima.tbs_insuflamento = a.v(sup, 2);
    p.vidro.persiana = a.v(a.linha("Fator para  p", 0)?, 3);
    p.vidro.marco = a.v(a.linha("Fator para marco", 0)?, 3);
    p.vidro.altitude = a.v(a.linha("Fator insola", 0)?, 3);
    let m = &mut p.materiais;
    m.u_parede_externa = a.v(a.linha("Concreto", 0)?, 3);
    m.u_parede_interna = a.v(a.linha("Tijolo", 0)?, 3);
    m.u_piso = m.u_parede_interna;
    m.u_vidro = a.v(a.linha("COEFICIENTE", a.linha("VIDROS", 0)?)?, 5);
    m.u_teto = a.v(a.linha("COEFICIENTE", a.linha("TETOS", 0)?)?, 5);
    m.u_telhado = a.v(a.linha("COEFICIENTE", a.linha("TELHADOS", 0)?)?, 5);
    m.u_porta = a.v(a.linha("COEFICIENTE", a.linha("PORTAS", 0)?)?, 5);
    Ok(())
}

/// Monta o projeto: `projeto` é a aba PROJETO (nomes dos ambientes), `abas` são C1, C2…
pub fn importar_grade(
    nome: &str,
    projeto: Option<&dyn Grade>,
    abas: &[&dyn Grade],
) -> Result<Projeto, ErroPlanilha> {
    let mut p = Projeto {
        categorias: hvac_norms::categorias_padrao(),
        ..Projeto::default()
    };
    p.obra.obra = nome.to_string();
    let primeira = abas
        .first()
        .ok_or_else(|| ErroPlanilha::Formato("sem abas de ambiente".into()))?;
    condicoes(&mut p, *primeira)?;
    for (i, g) in abas.iter().enumerate() {
        let nome = projeto
            .map(|pr| pr.texto(6 + i as u32, 2))
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| format!("Ambiente {}", i + 1));
        let id = p.novo_id();
        p.ambientes.push(ambiente(id, &nome, *g)?);
    }
    Ok(p)
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::collections::HashMap;

    /// Grade montada à mão: (linha, coluna) → texto ou número.
    #[derive(Default)]
    struct Mao(HashMap<(u32, u32), String>, u32);

    impl Mao {
        fn p(&mut self, r: u32, c: u32, v: &str) -> &mut Self {
            self.0.insert((r, c), v.into());
            self.1 = self.1.max(r);
            self
        }
    }

    impl Grade for Mao {
        fn numero(&self, r: u32, c: u32) -> f64 {
            self.0
                .get(&(r, c))
                .and_then(|v| v.parse().ok())
                .unwrap_or(0.0)
        }
        fn texto(&self, r: u32, c: u32) -> String {
            self.0.get(&(r, c)).cloned().unwrap_or_default()
        }
        fn linhas(&self) -> u32 {
            self.1
        }
    }

    /// Uma aba mínima no layout da planilha (só as linhas que o importador procura).
    fn aba() -> Mao {
        let mut m = Mao::default();
        m.p(2, 1, "EXTERNA").p(2, 2, "35").p(2, 5, "35");
        m.p(3, 1, "INTERNA").p(3, 2, "22").p(3, 5, "50");
        m.p(4, 1, "INSUFLAMENTO").p(4, 2, "11");
        m.p(5, 1, "Fator para  persiana")
            .p(5, 3, "0.28")
            .p(6, 1, "Fator para marco")
            .p(6, 3, "1.17")
            .p(7, 1, "Fator insolação")
            .p(7, 3, "1.021");
        m.p(8, 1, "Concreto")
            .p(8, 3, "1.51")
            .p(9, 1, "Tijolo")
            .p(9, 3, "1.81");
        for (r, nome, u) in [
            (10, "VIDROS", "4.5"),
            (12, "TETOS", "1.37"),
            (14, "TELHADOS (tabela)", "2.5"),
            (16, "PORTAS (tabela)", "2.9"),
        ] {
            m.p(r, 1, nome).p(r + 1, 1, "COEFICIENTE").p(r + 1, 5, u);
        }
        m.p(20, 1, "PAREDES EXTERNAS")
            .p(20, 3, "NORTE")
            .p(21, 1, "ÁREA")
            .p(21, 4, "10")
            .p(21, 5, "3");
        m.p(25, 1, "PAREDES INTERNAS")
            .p(26, 1, "ÁREA")
            .p(26, 4, "20")
            .p(27, 1, "DIFERENCIAL DE PAREDE")
            .p(27, 4, "8");
        m.p(30, 1, "PISO")
            .p(31, 1, "ÁREA")
            .p(31, 3, "25")
            .p(32, 1, "DIFERENCIAL INTERNA")
            .p(32, 2, "5");
        m.p(33, 1, "PORTAS")
            .p(34, 1, "ÁREA")
            .p(34, 3, "1.89")
            .p(35, 1, "DIFERENCIAL DE PAREDE")
            .p(35, 4, "5");
        m.p(36, 1, "TETO")
            .p(37, 1, "LARGURA")
            .p(38, 1, "COMPRIMENTO")
            .p(39, 1, "ÁREA");
        m.p(40, 1, "TELHADOS")
            .p(41, 1, "LARGURA")
            .p(41, 7, "1")
            .p(42, 1, "COMPRIMENTO")
            .p(43, 1, "ÁREA")
            .p(43, 3, "25");
        m.p(44, 1, "PESSOAS")
            .p(45, 1, "CALOR")
            .p(45, 3, "120")
            .p(46, 1, "NO PESSOAS");
        for c in 2..=25 {
            m.p(46, c, if (4..=15).contains(&c) { "4" } else { "0.4" });
            m.p(49, c, "1");
            m.p(52, c, "1");
        }
        m.p(47, 1, "ILUMINAÇÃO")
            .p(48, 1, "CALOR")
            .p(48, 2, "16")
            .p(48, 5, "1.25")
            .p(49, 1, "Perfil de Uso");
        m.p(50, 1, "EQUIPAMENTO")
            .p(51, 1, "Potencia")
            .p(51, 2, "500")
            .p(52, 1, "Perfil de Demanda");
        m.p(60, 1, "AR DE RENOVAÇÃO")
            .p(60, 3, "27")
            .p(61, 1, "Carga térmica Final")
            .p(61, 5, "10");
        m
    }

    #[test]
    fn aba_vira_ambiente_com_areas_e_cargas() {
        let mut pr = Mao::default();
        pr.p(6, 2, "Sala de testes");
        let a = aba();
        let p = importar_grade("Obra", Some(&pr), &[&a]).unwrap();
        assert_eq!(p.clima.tbs_ext, 35.0);
        assert_eq!(p.materiais.u_porta, 2.9);
        let amb = &p.ambientes[0];
        assert_eq!(amb.nome, "Sala de testes");
        assert_eq!(
            amb.areas_manuais.fachadas,
            vec![FachadaManual {
                rumo: Rumo::Norte,
                alvenaria_m2: 10.0,
                vidro_m2: 3.0
            }]
        );
        assert_eq!(amb.areas_manuais.area_piso_m2, 25.0);
        assert_eq!(amb.cobertura.tipo, TipoCobertura::Telhado);
        assert_eq!(amb.pessoas.quantidade, 4.0);
        assert!((amb.pessoas.perfil[0] - 0.1).abs() < 1e-12);
        assert_eq!(amb.equipamentos[0].potencia_w, 500.0);
        assert_eq!(amb.ar_externo_m3h_pessoa, Some(27.0));
        assert_eq!(amb.fator_seguranca_pct, 10.0);
    }

    #[test]
    fn aba_sem_o_formato_avisa_o_que_falta() {
        let vazia = Mao::default();
        let e = importar_grade("Obra", None, &[&vazia]).unwrap_err();
        assert!(e.to_string().contains("EXTERNA"), "{e}");
    }
}
