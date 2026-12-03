//! Validação do projeto antes de aceitar uma alteração (nível "bloqueio" da documentação técnica).
//!
//! Só recusa o que deixaria o cálculo sem sentido (número que não é número, contorno com menos de
//! três cantos, janela mais alta que o pé-direito). Coisas que dá para calcular mas parecem erradas
//! viram alerta no resultado, não bloqueio.

use eng_plataforma::erro::{Erro, Resultado};
use hvac_model::{Ambiente, Perfil, Projeto, Rede};

/// Erro de validação de um campo.
pub fn invalido(campo: &str, mensagem: impl Into<String>) -> Erro {
    Erro::Validacao {
        campo: campo.into(),
        mensagem: mensagem.into(),
    }
}

fn numero(campo: &str, v: f64, min: f64, max: f64) -> Resultado<()> {
    if v.is_finite() && v >= min && v <= max {
        Ok(())
    } else {
        Err(invalido(
            campo,
            format!("{campo}: valor fora da faixa ({min} a {max})"),
        ))
    }
}

fn perfil(campo: &str, p: &Perfil) -> Resultado<()> {
    if p.len() != 24 {
        return Err(invalido(
            campo,
            format!("{campo}: o perfil precisa de 24 valores"),
        ));
    }
    if p.iter().any(|v| !v.is_finite() || *v < 0.0 || *v > 2.0) {
        return Err(invalido(
            campo,
            format!("{campo}: cada hora vai de 0 a 2 (1 = 100 %)"),
        ));
    }
    Ok(())
}

/// Valida o projeto inteiro.
pub fn projeto(p: &Projeto) -> Resultado<()> {
    if !(1..=3).contains(&p.nivel_ar_externo) {
        return Err(invalido(
            "nivel_ar_externo",
            "O nível de ar externo é 1, 2 ou 3",
        ));
    }
    let c = &p.clima;
    numero("tbs_ext", c.tbs_ext, -30.0, 60.0)?;
    numero("tbs_int", c.tbs_int, 0.0, 40.0)?;
    numero("tbs_insuflamento", c.tbs_insuflamento, 0.0, 40.0)?;
    for (k, v) in [
        ("ur_ext", c.ur_ext),
        ("ur_int", c.ur_int),
        ("ur_insuflamento", c.ur_insuflamento),
    ] {
        numero(k, v, 0.0, 100.0)?;
    }
    if c.tbs_insuflamento >= c.tbs_int {
        return Err(invalido(
            "tbs_insuflamento",
            "O ar insuflado precisa estar mais frio que o ambiente",
        ));
    }
    let m = &p.materiais;
    for (k, v) in [
        ("u_parede_externa", m.u_parede_externa),
        ("u_parede_interna", m.u_parede_interna),
        ("u_vidro", m.u_vidro),
        ("u_piso", m.u_piso),
        ("u_teto", m.u_teto),
        ("u_telhado", m.u_telhado),
        ("u_porta", m.u_porta),
    ] {
        numero(k, v, 0.0, 20.0)?;
    }
    for (k, v) in [
        ("persiana", p.vidro.persiana),
        ("marco", p.vidro.marco),
        ("altitude", p.vidro.altitude),
    ] {
        numero(k, v, 0.0, 3.0)?;
    }
    numero("norte_graus", p.norte_graus, -360.0, 360.0)?;
    rts(&p.rts)?;
    folhas(&p.folhas)?;
    especiais(p)?;
    let mut ids: Vec<&str> = p.categorias.iter().map(|c| c.id.as_str()).collect();
    if ids.iter().any(|i| i.trim().is_empty()) {
        return Err(invalido(
            "categoria",
            "Toda regra precisa de um identificador",
        ));
    }
    ids.sort();
    if ids.windows(2).any(|w| w[0] == w[1]) {
        return Err(invalido(
            "categoria",
            "Há duas regras com o mesmo identificador",
        ));
    }
    let mut ids_amb: Vec<u64> = p.ambientes.iter().map(|a| a.id).collect();
    ids_amb.sort();
    if ids_amb.windows(2).any(|w| w[0] == w[1]) {
        return Err(invalido("ambiente", "Dois ambientes com o mesmo id"));
    }
    p.ambientes.iter().try_for_each(ambiente)?;
    for r in &p.redes {
        rede(p, r)?;
    }
    Ok(())
}

/// Valida um ambiente.
pub fn ambiente(a: &Ambiente) -> Resultado<()> {
    if a.nome.trim().is_empty() {
        return Err(invalido("nome", "Dê um nome ao ambiente"));
    }
    let n = &a.nome;
    numero("pe_direito_m", a.pe_direito_m, 0.5, 30.0)
        .map_err(|_| invalido("pe_direito_m", format!("{n}: pé-direito entre 0,5 e 30 m")))?;
    if !a.contorno.is_empty() && a.contorno.len() < 3 {
        return Err(invalido(
            "contorno",
            format!("{n}: o contorno precisa de pelo menos 3 cantos"),
        ));
    }
    if a.contorno
        .iter()
        .any(|p| !p.x.is_finite() || !p.y.is_finite())
    {
        return Err(invalido(
            "contorno",
            format!("{n}: canto com coordenada inválida"),
        ));
    }
    if a.tem_contorno() && a.paredes.len() != a.contorno.len() {
        return Err(invalido(
            "paredes",
            format!("{n}: o número de paredes não bate com o contorno"),
        ));
    }
    for ab in &a.aberturas {
        if ab.parede as usize >= a.paredes.len() {
            return Err(invalido(
                "abertura",
                format!("{n}: abertura numa parede que não existe"),
            ));
        }
        if !(ab.largura_m > 0.0
            && ab.altura_m > 0.0
            && ab.largura_m.is_finite()
            && ab.altura_m.is_finite())
        {
            return Err(invalido(
                "abertura",
                format!("{n}: largura e altura da abertura precisam ser maiores que zero"),
            ));
        }
        if ab.altura_m > a.pe_direito_m + 1e-9 {
            return Err(invalido(
                "altura_m",
                format!(
                    "{n}: a abertura é mais alta que o pé-direito ({} m)",
                    a.pe_direito_m
                ),
            ));
        }
    }
    numero("pessoas", a.pessoas.quantidade, 0.0, 10_000.0)?;
    numero(
        "calor_total_kcal_h",
        a.pessoas.calor_total_kcal_h,
        0.0,
        1_000.0,
    )?;
    numero("w_m2", a.iluminacao.w_m2, 0.0, 500.0)?;
    numero("fator_reator", a.iluminacao.fator_reator, 0.0, 3.0)?;
    numero("fator_seguranca_pct", a.fator_seguranca_pct, 0.0, 100.0)?;
    numero("fracao_sol", a.cobertura.fracao_sol, 0.0, 1.0)?;
    if let Some(v) = a.ar_externo_m3h_pessoa {
        numero("ar_externo_m3h_pessoa", v, 0.0, 10_000.0)?;
    }
    for e in &a.equipamentos {
        numero("potencia_w", e.potencia_w, 0.0, 1e7)?;
        numero("quantidade", e.quantidade, 0.0, 1e5)?;
    }
    perfil("perfil_pessoas", &a.pessoas.perfil)?;
    perfil("perfil_iluminacao", &a.iluminacao.perfil)?;
    perfil("perfil_equipamentos", &a.perfil_equipamentos)
}

/// Valida uma rede de dutos: parâmetros, ligação dos trechos (sem pai inexistente nem ciclo),
/// medidas e terminais.
pub fn rede(p: &Projeto, r: &Rede) -> Resultado<()> {
    let n = &r.nome;
    if n.trim().is_empty() {
        return Err(invalido("nome", "Dê um nome à rede"));
    }
    numero("perda_mmca_m", r.perda_mmca_m, 0.001, 5.0)?;
    numero("velocidade_max_m_s", r.velocidade_max_m_s, 0.5, 40.0)?;
    numero("margem_pct", r.margem_pct, 0.0, 100.0)?;
    for t in &r.trechos {
        if let Some(pai) = t.pai {
            if !r.trechos.iter().any(|x| x.id == pai) || pai == t.id {
                return Err(invalido(
                    "pai",
                    format!("{n}: o trecho {} sai de um trecho que não existe", t.nome),
                ));
            }
        }
        // sobe pelos pais: se voltar ao próprio trecho, há ciclo
        let mut atual = t.pai;
        let mut passos = 0;
        while let Some(id) = atual {
            if id == t.id || passos > r.trechos.len() {
                return Err(invalido(
                    "pai",
                    format!(
                        "{n}: os trechos formam um círculo (o {} volta nele mesmo)",
                        t.nome
                    ),
                ));
            }
            atual = r.trechos.iter().find(|x| x.id == id).and_then(|x| x.pai);
            passos += 1;
        }
        numero("altura_cm", t.altura_cm, 0.0, 500.0)?;
        numero("comprimento_m", t.comprimento_m, 0.0, 10_000.0)?;
        if let Some(l) = t.largura_cm {
            numero("largura_cm", l, 1.0, 500.0)?;
        }
        if let Some(v) = t.vazao_m3h {
            numero("vazao_m3h", v, 0.0, 1e7)?;
        }
        for term in &t.terminais {
            numero("vazao_m3h", term.vazao_m3h, 0.0, 1e7)?;
            if let Some(a) = term.ambiente {
                if p.ambiente(a).is_none() {
                    return Err(invalido(
                        "ambiente",
                        format!("{n}: terminal ligado a um ambiente que não existe"),
                    ));
                }
            }
        }
        for sg in &t.singularidades {
            numero("coeficiente", sg.coeficiente, 0.0, 100.0)?;
            numero("quantidade", sg.quantidade, 0.0, 1000.0)?;
        }
    }
    Ok(())
}

/// Valida os parâmetros do RTS.
pub fn rts(r: &hvac_model::ParametrosRts) -> Resultado<()> {
    numero("latitude_graus", r.latitude_graus, -90.0, 90.0)?;
    if !(1..=12).contains(&r.mes) {
        return Err(invalido("mes", "O mês vai de 1 a 12"));
    }
    numero("amplitude_c", r.amplitude_c, 0.0, 30.0)?;
    numero("claridade", r.claridade, 0.5, 1.5)?;
    if r.parede_ashrae > 35 || r.cobertura_ashrae > 19 {
        return Err(invalido(
            "parede_ashrae",
            "Parede de 1 a 35 e cobertura de 1 a 19 (tabelas do ASHRAE)",
        ));
    }
    for (k, v) in [
        ("refletancia_solo", r.refletancia_solo),
        ("absortancia_parede", r.absortancia_parede),
        ("absortancia_cobertura", r.absortancia_cobertura),
        ("radiante_pessoas", r.radiante_pessoas),
        ("radiante_iluminacao", r.radiante_iluminacao),
        ("radiante_equipamentos", r.radiante_equipamentos),
        ("radiante_parede", r.radiante_parede),
        ("radiante_cobertura", r.radiante_cobertura),
        ("radiante_vidro", r.radiante_vidro),
    ] {
        numero(k, v, 0.0, 1.0)?;
    }
    if let Some(s) = r.shgc {
        numero("shgc", s, 0.0, 1.0)?;
    }
    for (k, s) in [
        ("rts_nao_solar", &r.rts_nao_solar),
        ("rts_solar", &r.rts_solar),
        ("cts_parede", &r.cts_parede),
        ("cts_cobertura", &r.cts_cobertura),
    ] {
        if !(s.is_empty() || s.len() == 24)
            || s.iter().any(|v| !v.is_finite() || *v < 0.0)
            || (!s.is_empty() && s.iter().sum::<f64>() <= 0.0)
        {
            return Err(invalido(
                k,
                format!(
                    "{k}: a série tem 24 valores não negativos (ou fica vazia para a de fábrica)"
                ),
            ));
        }
    }
    Ok(())
}

/// Valida a configuração das folhas.
pub fn folhas(f: &hvac_model::ConfigFolhas) -> Resultado<()> {
    numero("escala", f.escala, 0.0, 10_000.0)?;
    if f.camadas
        .iter()
        .any(|c| c.nome.trim().is_empty() || c.cor == 0)
    {
        return Err(invalido(
            "camadas",
            "Toda camada precisa de nome e de cor (1 a 255)",
        ));
    }
    Ok(())
}

/// Escadas pressurizadas e coifas: medidas positivas e faixas que fazem sentido.
pub fn especiais(p: &Projeto) -> Resultado<()> {
    for e in &p.escadas {
        if e.pavimentos == 0 {
            return Err(invalido(
                "pavimentos",
                format!("{}: a escada precisa de ao menos um pavimento", e.nome),
            ));
        }
        numero("porta_largura_m", e.porta_largura_m, 0.5, 3.0)?;
        numero("porta_altura_m", e.porta_altura_m, 1.5, 4.0)?;
        numero("fresta_porta_m2", e.fresta_porta_m2, 0.0, 0.5)?;
        numero("outras_frestas_m2", e.outras_frestas_m2, 0.0, 10.0)?;
        numero("dp_fechadas_pa", e.dp_fechadas_pa, 10.0, 150.0)?;
        numero("dp_com_aberta_pa", e.dp_com_aberta_pa, 0.0, 150.0)?;
        numero("velocidade_porta_ms", e.velocidade_porta_ms, 0.1, 5.0)?;
        numero("fator_seguranca", e.fator_seguranca, 1.0, 3.0)?;
        numero("forca_mola_n", e.forca_mola_n, 0.0, 200.0)?;
        numero("forca_max_n", e.forca_max_n, 10.0, 300.0)?;
        numero("perdas_pa", e.perdas_pa, 0.0, 2000.0)?;
    }
    for c in &p.coifas {
        numero("comprimento_m", c.comprimento_m, 0.1, 50.0)?;
        numero("profundidade_m", c.profundidade_m, 0.1, 10.0)?;
        numero("reposicao_pct", c.reposicao_pct, 0.0, 100.0)?;
        numero("velocidade_duto_ms", c.velocidade_duto_ms, 1.0, 25.0)?;
        if let Some(q) = c.vazao_m3h_por_m {
            numero("vazao_m3h_por_m", q, 1.0, 20000.0)?;
        }
        if c.ambiente.is_some_and(|id| p.ambiente(id).is_none()) {
            return Err(invalido(
                "ambiente",
                format!("{}: o ambiente da coifa não existe", c.nome),
            ));
        }
    }
    Ok(())
}
