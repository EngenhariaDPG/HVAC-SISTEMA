//! O cálculo do projeto inteiro, na ordem em que um motor depende do outro:
//!
//! 1. geometria de cada ambiente (`hvac-geom`): áreas por direção, piso, volume;
//! 2. ar externo e exaustão pelas regras da categoria de uso (`hvac-air`);
//! 3. carga térmica hora a hora (`hvac-loads`), só nos ambientes climatizados;
//! 4. soma do projeto e pico simultâneo;
//! 5. seleção no cadastro, linha frigorígena e dreno, redes de dutos ([`instalacoes`]);
//! 6. alertas: os de cada motor e as verificações entre eles (insuflamento abaixo da vazão total
//!    mínima, categoria inexistente, regras que o responsável ainda não conferiu).
//!
//! É uma função pura: recebe o projeto e devolve um [`ResultadoProjeto`] novo. Com dezenas de
//! ambientes leva milissegundos, então a tela recalcula tudo a cada alteração.

use hvac_air::{vazoes, DadosAr, ResultadoAr};
use hvac_geom::{levantar, Levantamento};
use hvac_loads::{
    carga_carrier, carga_rts, pico_simultaneo, tabelas, Cobertura, EntradaCarga, FachadaCarga,
    ResultadoCarga, SuperficieDt,
};
use hvac_model::{Ambiente, Cadastro, CategoriaUso, MetodoCarga, Projeto, TipoCobertura, HORAS};
use hvac_units::KCAL_H_POR_TR;
use serde::Serialize;

mod instalacoes;
pub use instalacoes::{TerminalSelecionado, VentiladorSelecionado};
use ts_rs::TS;

/// Gravidade de um alerta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum Gravidade {
    /// Impede o memorial final (regra não atendida, dado que falta).
    Erro,
    /// Só chama a atenção.
    Aviso,
}

/// Um alerta do projeto.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
pub struct Alerta {
    /// Gravidade.
    pub gravidade: Gravidade,
    /// Ambiente a que se refere (`None` = projeto).
    pub ambiente: Option<u64>,
    /// Texto para o engenheiro.
    pub mensagem: String,
}

/// O resultado de um ambiente.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
pub struct ResultadoAmbiente {
    /// Id do ambiente.
    pub id: u64,
    /// Nome.
    pub nome: String,
    /// Geometria.
    pub levantamento: Levantamento,
    /// Vazões normativas.
    pub ar: ResultadoAr,
    /// Carga térmica (só nos climatizados).
    pub carga: Option<ResultadoCarga>,
    /// Área por TR (m²/TR), quando há carga.
    pub m2_por_tr: Option<f64>,
    /// Equipamento escolhido ou sugerido no cadastro (só nos climatizados).
    pub equipamento: Option<hvac_select::Selecao>,
    /// Linha frigorígena e dreno (quando há equipamento).
    pub instalacao: Option<hvac_refrig::ResultadoInstalacao>,
}

/// O pico simultâneo do projeto.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
pub struct Simultaneo {
    /// Hora do pico.
    pub hora: u8,
    /// Carga (kcal/h).
    pub kcal_h: f64,
    /// Em TR.
    pub tr: f64,
}

/// O resultado do projeto.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
pub struct ResultadoProjeto {
    /// Um por ambiente, na ordem do projeto.
    pub ambientes: Vec<ResultadoAmbiente>,
    /// Soma dos picos de cada ambiente (TR).
    pub soma_picos_tr: f64,
    /// Pico simultâneo.
    pub simultaneo: Simultaneo,
    /// Soma hora a hora dos ambientes (kcal/h).
    pub total_horario: Vec<f64>,
    /// Área climatizada (m²).
    pub area_climatizada_m2: f64,
    /// Ar externo total (m³/h).
    pub ar_externo_m3h: f64,
    /// Exaustão total (m³/h).
    pub exaustao_m3h: f64,
    /// Redes de dutos calculadas.
    pub redes: Vec<hvac_ducts::ResultadoRede>,
    /// Difusores, grelhas e venezianas selecionados.
    pub terminais: Vec<TerminalSelecionado>,
    /// Ventiladores, exaustores e venezianas de tomada das redes.
    pub ventiladores: Vec<VentiladorSelecionado>,
    /// Escadas pressurizadas (NBR 14880).
    pub escadas: Vec<hvac_air::ResultadoEscada>,
    /// Coifas de cozinha (NBR 14518).
    pub coifas: Vec<hvac_air::ResultadoCoifa>,
    /// Sistemas VRF.
    pub vrf: Vec<hvac_central::ResultadoVrf>,
    /// Sistemas de água gelada.
    pub agua_gelada: Vec<hvac_central::ResultadoAgua>,
    /// Alertas.
    pub alertas: Vec<Alerta>,
}

/// Categoria vazia usada quando o tipo de uso do ambiente não existe no projeto.
fn categoria_vazia(id: &str) -> CategoriaUso {
    CategoriaUso {
        id: id.into(),
        nome: id.into(),
        ..CategoriaUso::default()
    }
}

/// Monta a entrada do motor de carga a partir do ambiente medido.
pub fn entrada_carga(
    p: &Projeto,
    a: &Ambiente,
    lev: &Levantamento,
    ar: &ResultadoAr,
) -> EntradaCarga {
    let m = &p.materiais;
    let v = &a.vizinhos;
    let area = lev.area_piso_m2;
    let cob = |ativo: bool, u: f64| Cobertura {
        area_m2: if ativo { area } else { 0.0 },
        u,
        sol: a.cobertura.fracao_sol.clamp(0.0, 1.0),
        sombra: 1.0 - a.cobertura.fracao_sol.clamp(0.0, 1.0),
    };
    let tipo = a.cobertura.tipo;
    let pessoas = a.pessoas.quantidade.max(0.0);
    EntradaCarga {
        clima: p.clima.clone(),
        vidro: p.vidro.clone(),
        u_vidro: m.u_vidro,
        fachadas: lev
            .fachadas
            .iter()
            .map(|f| FachadaCarga {
                rumo: f.rumo,
                alvenaria_m2: f.alvenaria_m2,
                u_alvenaria: f.u_alvenaria,
                vidro_m2: f.vidro_m2,
            })
            .collect(),
        interna: SuperficieDt {
            area_m2: lev.interna_alvenaria_m2,
            u: lev.u_interna,
            dt: v.dt_parede_interna,
        },
        vidro_interno_m2: lev.interna_vidro_m2,
        piso: SuperficieDt {
            area_m2: if v.piso_troca_calor { area } else { 0.0 },
            u: m.u_piso,
            dt: v.dt_piso,
        },
        portas: SuperficieDt {
            area_m2: lev.portas_m2,
            u: m.u_porta,
            dt: v.dt_porta,
        },
        forro: SuperficieDt {
            area_m2: if tipo == TipoCobertura::ForroNaoCondicionado {
                area
            } else {
                0.0
            },
            u: m.u_teto,
            dt: v.dt_forro,
        },
        teto: cob(tipo == TipoCobertura::LajeExposta, m.u_teto),
        telhado: cob(tipo == TipoCobertura::Telhado, m.u_telhado),
        pessoas,
        calor_pessoa_kcal_h: a.pessoas.calor_total_kcal_h,
        perfil_pessoas: a.pessoas.perfil.clone(),
        iluminacao_w: a.iluminacao.w_m2 * area,
        fator_reator: a.iluminacao.fator_reator,
        perfil_iluminacao: a.iluminacao.perfil.clone(),
        equipamentos_w: a.potencia_equipamentos_w(),
        perfil_equipamentos: a.perfil_equipamentos.clone(),
        ar_externo_m3h: ar.adotado_m3h,
        fator_seguranca_pct: a.fator_seguranca_pct,
    }
}

/// As vazões normativas do ambiente medido.
fn ar_do_ambiente(
    p: &Projeto,
    a: &Ambiente,
    cat: &CategoriaUso,
    lev: &Levantamento,
) -> ResultadoAr {
    vazoes(
        cat,
        p.nivel_ar_externo,
        &DadosAr {
            nome: &a.nome,
            pessoas: a.pessoas.quantidade.max(0.0),
            area_m2: lev.area_piso_m2,
            volume_m3: lev.volume_m3,
            digitado_m3h_pessoa: a.ar_externo_m3h_pessoa,
            renovacao: a.classificacao.renovacao,
            exaustao: a.classificacao.exaustao,
            ez: a.distribuicao_ar.ez(),
        },
    )
}

/// Calcula um ambiente e junta os alertas dele em `alertas`.
fn calcular_ambiente(p: &Projeto, a: &Ambiente, alertas: &mut Vec<Alerta>) -> ResultadoAmbiente {
    let mut avisar = |g, m: String| {
        alertas.push(Alerta {
            gravidade: g,
            ambiente: Some(a.id),
            mensagem: m,
        })
    };
    let lev = levantar(a, &p.materiais, p.norte_graus);
    lev.alertas
        .iter()
        .for_each(|m| avisar(Gravidade::Aviso, m.clone()));
    let cat = p.categoria(&a.tipo_uso).cloned().unwrap_or_else(|| {
        avisar(
            Gravidade::Erro,
            format!(
                "{}: tipo de uso \"{}\" não existe nas regras do projeto",
                a.nome, a.tipo_uso
            ),
        );
        categoria_vazia(&a.tipo_uso)
    });
    let ar = ar_do_ambiente(p, a, &cat, &lev);
    ar.alertas
        .iter()
        .for_each(|m| avisar(Gravidade::Erro, m.clone()));
    if lev.area_piso_m2 <= 0.0 {
        avisar(
            Gravidade::Erro,
            format!("{}: sem área; desenhe o contorno ou digite a área", a.nome),
        );
    }
    let carga = if a.classificacao.climatizacao {
        let entrada = entrada_carga(p, a, &lev, &ar);
        match (p.metodo, tabelas(&p.clima.latitude)) {
            (MetodoCarga::Rts, _) => Some(carga_rts(&entrada, &p.rts)),
            (MetodoCarga::Carrier, Some(t)) => Some(carga_carrier(&entrada, t)),
            (MetodoCarga::Carrier, None) => {
                avisar(
                    Gravidade::Erro,
                    format!("Não há tabela Carrier para a latitude {}", p.clima.latitude),
                );
                None
            }
        }
    } else {
        None
    };
    if let Some(c) = &carga {
        if ar.ar_total_min_m3h > c.pico.insuflamento_max_m3h + 1e-6 {
            avisar(
                Gravidade::Erro,
                format!(
                "{}: insuflamento de {:.0} m³/h abaixo da vazão total mínima da norma ({:.0} m³/h)",
                a.nome, c.pico.insuflamento_max_m3h, ar.ar_total_min_m3h
            ),
            );
        }
    }
    let m2_por_tr = carga
        .as_ref()
        .filter(|c| c.pico.tr > 0.0)
        .map(|c| lev.area_piso_m2 / c.pico.tr);
    ResultadoAmbiente {
        id: a.id,
        nome: a.nome.clone(),
        levantamento: lev,
        ar,
        carga,
        m2_por_tr,
        equipamento: None,
        instalacao: None,
    }
}

/// Avisa das categorias usadas no projeto que o responsável ainda não conferiu.
fn regras_nao_conferidas(p: &Projeto) -> Option<Alerta> {
    let mut nomes: Vec<&str> = p
        .ambientes
        .iter()
        .filter_map(|a| p.categoria(&a.tipo_uso))
        .filter(|c| !c.conferido)
        .map(|c| c.nome.as_str())
        .collect();
    nomes.sort();
    nomes.dedup();
    (!nomes.is_empty()).then(|| Alerta {
        gravidade: Gravidade::Aviso,
        ambiente: None,
        mensagem: format!(
            "Regras ainda não conferidas com o texto da norma: {}. Confira em Projeto e normas e marque como conferidas.",
            nomes.join(", ")
        ),
    })
}

/// Calcula o projeto inteiro com o cadastro de equipamentos do usuário.
pub fn calcular(p: &Projeto, cadastro: &Cadastro) -> ResultadoProjeto {
    let mut alertas = Vec::new();
    let mut ambientes: Vec<ResultadoAmbiente> = p
        .ambientes
        .iter()
        .map(|a| calcular_ambiente(p, a, &mut alertas))
        .collect();
    instalacoes::selecionar(p, cadastro, &mut ambientes, &mut alertas);
    let (redes, terminais, ventiladores) =
        instalacoes::redes(p, cadastro, &ambientes, &mut alertas);
    let cargas: Vec<&ResultadoCarga> = ambientes.iter().filter_map(|r| r.carga.as_ref()).collect();
    let (i, kcal) = pico_simultaneo(cargas.iter().map(|c| c.total.as_slice()));
    let mut total_horario = vec![0.0; 24];
    for c in &cargas {
        total_horario
            .iter_mut()
            .zip(&c.total)
            .for_each(|(s, v)| *s += v);
    }
    let escadas: Vec<_> = p.escadas.iter().map(hvac_air::pressurizar).collect();
    let coifas: Vec<_> = p.coifas.iter().map(hvac_air::exaurir).collect();
    alertas.extend(especiais(p, &escadas, &coifas));
    let (vrf, agua_gelada) = centrais(p, cadastro, &ambientes, &mut alertas);
    alertas.extend(regras_nao_conferidas(p));
    alertas.extend(
        hvac_norms::conforto::aviso_verao(p.clima.tbs_int, p.clima.ur_int).map(|mensagem| Alerta {
            gravidade: Gravidade::Aviso,
            ambiente: None,
            mensagem,
        }),
    );
    if p.metodo == MetodoCarga::Rts && !p.rts.conferido {
        alertas.push(Alerta {
            gravidade: Gravidade::Aviso,
            ambiente: None,
            mensagem: "RTS: parâmetros marcados como não conferidos; confira a construção (parede, cobertura, carpete, vidro) e as séries".into(),
        });
    }
    ResultadoProjeto {
        escadas,
        coifas,
        vrf,
        agua_gelada,
        redes,
        terminais,
        ventiladores,
        soma_picos_tr: cargas.iter().map(|c| c.pico.tr).sum(),
        simultaneo: Simultaneo {
            hora: HORAS[i],
            kcal_h: kcal,
            tr: kcal / KCAL_H_POR_TR,
        },
        total_horario,
        area_climatizada_m2: ambientes
            .iter()
            .filter(|r| r.carga.is_some())
            .map(|r| r.levantamento.area_piso_m2)
            .sum(),
        ar_externo_m3h: ambientes.iter().map(|r| r.ar.adotado_m3h).sum(),
        exaustao_m3h: ambientes.iter().map(|r| r.ar.exaustao_m3h).sum(),
        ambientes,
        alertas,
    }
}

/// Os sistemas centrais (VRF e água gelada) com a carga hora a hora dos ambientes.
fn centrais(
    p: &Projeto,
    cadastro: &Cadastro,
    ambientes: &[ResultadoAmbiente],
    alertas: &mut Vec<Alerta>,
) -> (
    Vec<hvac_central::ResultadoVrf>,
    Vec<hvac_central::ResultadoAgua>,
) {
    let cargas: Vec<hvac_central::CargaAmbiente> = ambientes
        .iter()
        .filter_map(|r| {
            r.carga.as_ref().map(|c| hvac_central::CargaAmbiente {
                id: r.id,
                nome: &r.nome,
                horaria: &c.total,
            })
        })
        .collect();
    let vrf: Vec<_> = p
        .vrf
        .iter()
        .map(|s| hvac_central::calcular_vrf(s, cadastro, &cargas))
        .collect();
    let agua: Vec<_> = p
        .agua_gelada
        .iter()
        .map(|s| hvac_central::calcular_agua(s, cadastro, &cargas))
        .collect();
    let avisos = vrf
        .iter()
        .flat_map(|r| r.alertas.iter())
        .chain(agua.iter().flat_map(|r| r.alertas.iter()));
    alertas.extend(avisos.map(|m| Alerta {
        gravidade: Gravidade::Aviso,
        ambiente: None,
        mensagem: m.clone(),
    }));
    (vrf, agua)
}

/// Os avisos das escadas e das coifas (a coifa avisa no ambiente onde fica).
fn especiais(
    p: &Projeto,
    escadas: &[hvac_air::ResultadoEscada],
    coifas: &[hvac_air::ResultadoCoifa],
) -> Vec<Alerta> {
    let aviso = |ambiente: Option<u64>, mensagem: &String| Alerta {
        gravidade: Gravidade::Aviso,
        ambiente,
        mensagem: mensagem.clone(),
    };
    let mut v: Vec<Alerta> = escadas
        .iter()
        .flat_map(|e| e.alertas.iter().map(move |m| aviso(None, m)))
        .collect();
    for (c, r) in p.coifas.iter().zip(coifas) {
        v.extend(r.alertas.iter().map(|m| aviso(c.ambiente, m)));
    }
    v
}

#[cfg(test)]
mod testes;
