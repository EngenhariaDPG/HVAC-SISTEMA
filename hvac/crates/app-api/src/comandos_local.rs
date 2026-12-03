//! Comandos do local da obra e do clima externo de projeto (NBR 16401-1:2024, Anexo A).
//!
//! Escolher o município da obra (lista do IBGE) põe as coordenadas, a altitude e o fuso no
//! projeto, sugere a cidade da norma de clima mais parecido e aplica as condições dela. O
//! engenheiro pode trocar a cidade de referência e a frequência (0,4, 1 ou 2 %).

use crate::{Hvac, Painel};
use eng_plataforma::comando::Registro;
use eng_plataforma::erro::Erro;
use hvac_model::Projeto;
use hvac_norms::clima;
use serde::Serialize;
use ts_rs::TS;

/// Registra os comandos deste arquivo no módulo `hvac`.
pub fn registrar(r: &mut Registro<Hvac>, modulo: &'static str) {
    r.registrar::<HvacMunicipios>(modulo)
        .registrar::<HvacDefinirLocal>(modulo)
        .registrar::<HvacCidadesClima>(modulo)
        .registrar::<HvacAplicarCidade>(modulo)
        .registrar::<HvacDistribuicoesAr>(modulo);
}

/// Uma linha da Tabela 2 da NBR 16401-3 (eficiência de distribuição do ar), para a tela.
#[derive(Debug, Clone, Serialize, TS)]
pub struct OpcaoDistribuicao {
    /// Valor gravado no ambiente.
    pub valor: hvac_model::DistribuicaoAr,
    /// Texto da opção.
    pub descricao: String,
    /// Eficiência `Ez`.
    pub ez: f64,
}

/// Uma cidade da norma, vista da obra.
#[derive(Debug, Clone, Serialize, TS)]
pub struct OpcaoCidade {
    /// Nome (chave para [`HvacAplicarCidade`]).
    pub nome: String,
    /// Estado.
    pub uf: String,
    /// Distância até a obra (km).
    pub distancia_km: f64,
    /// Altitude da cidade menos a da obra (m).
    pub diferenca_altitude_m: f64,
    /// A sugerida pelo programa.
    pub sugerida: bool,
    /// Bulbo seco máximo e úmido coincidente nas frequências 0,4, 1 e 2 % (°C).
    pub tbs_tbuc: [[f64; 2]; 3],
    /// Pressão atmosférica (kPa).
    pub pressao_kpa: f64,
    /// Observação sobre o dado.
    pub nota: String,
}

/// Aplica a cidade da norma ao projeto: clima externo e, para o RTS, o mês mais quente e a
/// amplitude diária.
fn aplicar(p: &mut Projeto, c: &clima::Cidade, frequencia_pct: f64) {
    clima::aplicar(c, frequencia_pct, &mut p.clima);
    p.rts.mes = c.mes_quente as u8;
    p.rts.amplitude_c = c.amplitude_c;
}

comando!(
    /// As configurações de insuflamento/retorno e o `Ez` de cada uma (a tabela fica só no núcleo).
    HvacDistribuicoesAr, "hvac_distribuicoes_ar", Vec<OpcaoDistribuicao>, {}, |s, _h| {
        Ok(hvac_model::DistribuicaoAr::TODAS
            .iter()
            .map(|d| OpcaoDistribuicao { valor: *d, descricao: d.descricao().into(), ez: d.ez() })
            .collect())
    }
);
comando!(
    /// Os municípios do IBGE, como "Nome - UF", para a busca.
    HvacMunicipios, "hvac_municipios", Vec<String>, {}, |s, _h| {
        Ok(clima::municipios().iter().map(|m| format!("{} - {}", m.0, m.1)).collect())
    }
);
comando!(
    /// Define o município da obra e aplica a cidade da norma sugerida.
    HvacDefinirLocal, "hvac_definir_local", Painel, {
        /// Município.
        municipio: String,
        /// Estado.
        uf: String,
        /// Altitude digitada (m), para corrigir a da base.
        altitude_m: Option<f64>,
    }, |s, h| {
        let mut local = clima::local_do_municipio(&s.municipio, &s.uf)
            .ok_or_else(|| Erro::Regra(format!("Não achei o município {} - {}", s.municipio, s.uf)))?;
        if let Some(z) = s.altitude_m.filter(|z| (-100.0..=6000.0).contains(z)) {
            local.altitude_m = z;
        }
        let c = &clima::dados().cidades[clima::cidade_sugerida(&local)];
        h.alterar(&format!("Obra em {}/{}", local.municipio, local.uf), |p| {
            p.obra.cidade = local.municipio.clone();
            p.obra.uf = local.uf.clone();
            p.rts.latitude_graus = local.latitude;
            p.local = local;
            let f = p.clima.frequencia_pct;
            aplicar(p, c, f);
            Ok(())
        })
    }
);
comando!(
    /// As cidades da norma, da mais perto da obra para a mais longe.
    HvacCidadesClima, "hvac_cidades_clima", Vec<OpcaoCidade>, {}, |s, h| {
        let local = h.projeto().local;
        let sugerida = clima::cidade_sugerida(&local);
        let d = clima::dados();
        Ok(clima::mais_proximas(local.latitude, local.longitude, local.altitude_m, d.cidades.len())
            .into_iter()
            .map(|x| {
                let c = &d.cidades[x.indice];
                OpcaoCidade {
                    nome: c.nome.clone(),
                    uf: c.uf.clone(),
                    distancia_km: x.distancia_km,
                    diferenca_altitude_m: x.diferenca_altitude_m,
                    sugerida: x.indice == sugerida,
                    tbs_tbuc: c.tbs_tbuc,
                    pressao_kpa: c.pressao_kpa,
                    nota: c.nota.clone(),
                }
            })
            .collect())
    }
);
comando!(
    /// Troca a cidade de referência ou a frequência (0,4, 1 ou 2 %).
    HvacAplicarCidade, "hvac_aplicar_cidade", Painel, {
        /// Nome da cidade da norma.
        cidade: String,
        /// Frequência anual (%).
        frequencia_pct: f64,
    }, |s, h| {
        let c = clima::dados().cidades.iter().find(|c| c.nome == s.cidade)
            .ok_or_else(|| Erro::Regra(format!("A cidade {} não está na NBR 16401-1", s.cidade)))?;
        h.alterar(&format!("Clima de {} a {} %", c.nome, s.frequencia_pct), |p| {
            aplicar(p, c, s.frequencia_pct);
            Ok(())
        })
    }
);
