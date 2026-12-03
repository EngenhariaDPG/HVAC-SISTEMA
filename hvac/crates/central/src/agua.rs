//! Cálculo de um sistema de água gelada.
//!
//! 1. **Vazão de cada fancoil**: a do catálogo (m³/h × quantidade); sem ela, a da capacidade:
//!    `V = Q / (ρ·c·ΔT)` = kcal/h ÷ (1000 × ΔT) m³/h (água: 1 kcal/kg·°C, 1000 kg/m³).
//! 2. **Vazão do trecho** = soma dos fancoils a jusante.
//! 3. **Diâmetro**: o menor tubo do material do sistema (aço Schedule 40 ou PVC soldável da
//!    NBR 5648) em que a velocidade e a perda por metro ficam dentro dos limites. Perda de
//!    Darcy-Weisbach, `f` de Swamee-Jain (rugosidade 0,045 mm no aço e 0,0015 mm no PVC; água a
//!    10 °C: ν = 1,31 × 10⁻⁶ m²/s).
//! 4. **Bomba**: o caminho mais desfavorável — Σ trechos (ida e volta, com os acessórios em % do
//!    comprimento) + fancoil da ponta + chiller — com a margem do sistema.
//! 5. **Chiller** contra o pico simultâneo dos ambientes e **torre** com o calor rejeitado
//!    estimado em 1,25 × a capacidade do chiller (compressor incluso).

use crate::arvore::Arvore;
use crate::{br, item, nome_item, simultaneo, CargaAmbiente};
use hvac_model::{Cadastro, MaterialTubo, SistemaAguaGelada, TipoItem, TrechoAgua};
use serde::Serialize;
use std::collections::BTreeMap;
use ts_rs::TS;

/// Tubos de aço carbono Schedule 40: (DN, diâmetro interno em mm).
pub const TUBOS_ACO: [(u32, f64); 14] = [
    (15, 15.8),
    (20, 20.9),
    (25, 26.6),
    (32, 35.1),
    (40, 40.9),
    (50, 52.5),
    (65, 62.7),
    (80, 77.9),
    (100, 102.3),
    (125, 128.2),
    (150, 154.1),
    (200, 202.7),
    (250, 254.5),
    (300, 303.2),
];

/// Tubos de PVC rígido soldável para água fria, NBR 5648 (PN 750 kPa): (diâmetro externo em mm,
/// diâmetro interno em mm). Vão até DE 110; acima disso, aço.
pub const TUBOS_PVC: [(u32, f64); 9] = [
    (20, 17.0),
    (25, 21.6),
    (32, 27.8),
    (40, 35.2),
    (50, 44.0),
    (60, 53.4),
    (75, 66.6),
    (85, 75.6),
    (110, 97.8),
];

/// Pressão nominal do PVC soldável da NBR 5648 (mca): 750 kPa.
pub const PN_PVC_MCA: f64 = 75.0;

/// O que o cálculo precisa de um material: tabela (nominal, interno mm), rugosidade (m) e como
/// o diâmetro é escrito.
pub type DadosMaterial = (&'static [(u32, f64)], f64, fn(u32) -> String);

/// Os dados de cada material.
pub fn material(m: MaterialTubo) -> DadosMaterial {
    match m {
        MaterialTubo::AcoSch40 => (&TUBOS_ACO, 0.045e-3, |d| format!("DN {d}")),
        MaterialTubo::PvcSoldavel => (&TUBOS_PVC, 0.0015e-3, |d| format!("PVC DE {d}")),
    }
}
/// Viscosidade cinemática da água a 10 °C (m²/s).
const NU_M2_S: f64 = 1.31e-6;
/// Massa específica da água (kg/m³).
const RHO: f64 = 1000.0;
/// Calor rejeitado na torre por unidade de capacidade do chiller.
pub const FATOR_TORRE: f64 = 1.25;
/// kPa por metro de coluna d'água.
const KPA_POR_MCA: f64 = 9.80665;

/// Velocidade (m/s) e perda por metro (Pa/m) de uma vazão num tubo de rugosidade `eps` (m).
pub fn escoamento(vazao_m3h: f64, d_interno_mm: f64, eps: f64) -> (f64, f64) {
    let d = d_interno_mm / 1000.0;
    let v = vazao_m3h / 3600.0 / (std::f64::consts::PI * d * d / 4.0);
    if v <= 0.0 {
        return (0.0, 0.0);
    }
    let re = v * d / NU_M2_S;
    let f = if re < 2000.0 {
        64.0 / re
    } else {
        0.25 / (eps / (3.7 * d) + 5.74 / re.powf(0.9)).log10().powi(2)
    };
    (v, f / d * RHO * v * v / 2.0)
}

/// Um trecho calculado.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
pub struct TrechoAguaCalc {
    /// Número do trecho.
    pub id: u32,
    /// Trecho de onde sai (0 = chiller).
    pub pai: u32,
    /// Comprimento (m, só a ida).
    pub comprimento_m: f64,
    /// Vazão (m³/h).
    pub vazao_m3h: f64,
    /// Diâmetro nominal: DN no aço, diâmetro externo (mm) no PVC.
    pub dn: u32,
    /// O diâmetro escrito como se compra ("DN 50", "PVC DE 60").
    pub diametro: String,
    /// Velocidade (m/s).
    pub velocidade_m_s: f64,
    /// Perda por metro (Pa/m).
    pub perda_pa_m: f64,
    /// Perda do trecho, ida e volta, com acessórios (kPa).
    pub perda_kpa: f64,
    /// Ambiente na ponta.
    pub ambiente: Option<String>,
    /// Fancoils na ponta ("2 × Marca Modelo").
    pub fancoil: Option<String>,
}

/// O resultado de um sistema de água gelada.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
pub struct ResultadoAgua {
    /// Nome do sistema.
    pub nome: String,
    /// Chiller ("Marca Modelo").
    pub chiller: String,
    /// Capacidade do chiller (kcal/h).
    pub capacidade_kcal_h: f64,
    /// Pico simultâneo dos ambientes (kcal/h).
    pub simultanea_kcal_h: f64,
    /// Hora do pico simultâneo (índice 0 a 23).
    pub hora_indice: usize,
    /// Vazão total de água (m³/h).
    pub vazao_m3h: f64,
    /// Os trechos.
    pub trechos: Vec<TrechoAguaCalc>,
    /// Perda do caminho mais desfavorável, sem margem (kPa).
    pub perda_caminho_kpa: f64,
    /// Trecho da ponta do caminho mais desfavorável.
    pub ponta_critica: u32,
    /// Altura manométrica exigida da bomba, com margem (mca).
    pub altura_mca: f64,
    /// Bomba ("Marca Modelo").
    pub bomba: String,
    /// Calor a rejeitar na torre (kcal/h); zero sem condensação a água.
    pub rejeicao_kcal_h: f64,
    /// Torre ("Marca Modelo").
    pub torre: String,
    /// Avisos.
    pub alertas: Vec<String>,
}

/// O menor DN dentro dos limites; sem nenhum, o maior, com alerta.
fn escolher_dn(
    s: &SistemaAguaGelada,
    vazao: f64,
    id: u32,
    al: &mut Vec<String>,
) -> (u32, f64, f64) {
    let (tubos, eps, _) = material(s.material);
    let ok = tubos.iter().find_map(|&(dn, di)| {
        let (v, j) = escoamento(vazao, di, eps);
        (v <= s.velocidade_max_m_s && j <= s.perda_max_pa_m).then_some((dn, v, j))
    });
    ok.unwrap_or_else(|| {
        let (dn, di) = tubos[tubos.len() - 1];
        al.push(format!(
            "{}: o trecho {id} ({} m³/h) passa dos limites até no maior tubo ({}); use aço ou divida a rede",
            s.nome,
            br(vazao, 1),
            (material(s.material).2)(dn)
        ));
        let (v, j) = escoamento(vazao, di, eps);
        (dn, v, j)
    })
}

/// Vazão de água e perda do fancoil na ponta de cada trecho.
fn na_ponta(
    s: &SistemaAguaGelada,
    cad: &Cadastro,
    cargas: &[CargaAmbiente],
    al: &mut Vec<String>,
) -> BTreeMap<u32, (f64, f64)> {
    let dt = if s.dt_agua_c > 0.0 { s.dt_agua_c } else { 5.0 };
    let mut m = BTreeMap::new();
    for t in &s.trechos {
        let n = f64::from(t.quantidade.max(1));
        let fc = item(cad, t.fancoil);
        if let Some(f) = fc {
            if f.tipo != TipoItem::Fancoil {
                al.push(format!(
                    "{}: no trecho {} o item não é fancoil",
                    s.nome, t.id
                ));
            }
            let vazao = if f.vazao_agua_m3h > 0.0 {
                f.vazao_agua_m3h * n
            } else {
                f.capacidade_kcal_h * n / (1000.0 * dt)
            };
            m.insert(t.id, (vazao, f.perda_agua_kpa));
        } else if let Some(c) = t.ambiente.and_then(|a| cargas.iter().find(|c| c.id == a)) {
            al.push(format!(
                "{}: o trecho {} atende {} sem fancoil; vazão estimada pela carga do ambiente",
                s.nome, t.id, c.nome
            ));
            m.insert(t.id, (c.pico() / (1000.0 * dt), 0.0));
        }
    }
    m
}

/// Calcula o sistema de água gelada.
pub fn calcular_agua(
    s: &SistemaAguaGelada,
    cad: &Cadastro,
    cargas: &[CargaAmbiente],
) -> ResultadoAgua {
    let mut al = Vec::new();
    let pares: Vec<(u32, u32)> = s.trechos.iter().map(|t| (t.id, t.pai)).collect();
    let arv = Arvore::montar(&pares, &s.nome, &mut al);
    let ponta = na_ponta(s, cad, cargas, &mut al);
    let trechos: Vec<TrechoAguaCalc> = s
        .trechos
        .iter()
        .filter(|t| arv.pai.contains_key(&t.id))
        .map(|t| trecho(s, t, &arv, &ponta, cad, cargas, &mut al))
        .collect();
    let perda: BTreeMap<u32, f64> = trechos.iter().map(|t| (t.id, t.perda_kpa)).collect();
    // Caminho mais desfavorável: tubos até a ponta + fancoil da ponta.
    let (ponta_critica, caminho) = arv
        .pontas()
        .iter()
        .map(|&p| {
            let tubos: f64 = arv.caminho(p).iter().filter_map(|t| perda.get(t)).sum();
            (p, tubos + ponta.get(&p).map_or(0.0, |x| x.1))
        })
        .fold((0, 0.0), |m, x| if x.1 > m.1 { x } else { m });
    let chiller = item(cad, s.chiller);
    let caminho = caminho + chiller.map_or(0.0, |c| c.perda_agua_kpa);
    let altura = caminho * (1.0 + s.margem_bomba_pct.max(0.0) / 100.0) / KPA_POR_MCA;
    let ids: Vec<u64> = s.trechos.iter().filter_map(|t| t.ambiente).collect();
    let (hora, kcal) = simultaneo(cargas, &ids);
    let mut r = ResultadoAgua {
        nome: s.nome.clone(),
        chiller: chiller.map(nome_item).unwrap_or_default(),
        capacidade_kcal_h: chiller.map_or(0.0, |c| c.capacidade_kcal_h),
        simultanea_kcal_h: kcal,
        hora_indice: hora,
        vazao_m3h: ponta.values().map(|x| x.0).sum(),
        trechos,
        perda_caminho_kpa: caminho,
        ponta_critica,
        altura_mca: altura,
        bomba: item(cad, s.bomba).map(nome_item).unwrap_or_default(),
        rejeicao_kcal_h: 0.0,
        torre: item(cad, s.torre).map(nome_item).unwrap_or_default(),
        alertas: Vec::new(),
    };
    conferir_equipamentos(&mut r, s, cad, &mut al);
    r.alertas = al;
    r
}

/// Um trecho: vazão a jusante, DN e perda.
fn trecho(
    s: &SistemaAguaGelada,
    t: &TrechoAgua,
    arv: &Arvore,
    ponta: &BTreeMap<u32, (f64, f64)>,
    cad: &Cadastro,
    cargas: &[CargaAmbiente],
    al: &mut Vec<String>,
) -> TrechoAguaCalc {
    let vazao: f64 = arv
        .a_jusante(t.id)
        .iter()
        .filter_map(|x| ponta.get(x))
        .map(|x| x.0)
        .sum();
    let (dn, v, j) = escolher_dn(s, vazao, t.id, al);
    let l = t.comprimento_m.max(0.0) * (1.0 + t.acessorios_pct.max(0.0) / 100.0);
    TrechoAguaCalc {
        id: t.id,
        pai: t.pai,
        comprimento_m: t.comprimento_m.max(0.0),
        vazao_m3h: vazao,
        dn,
        diametro: (material(s.material).2)(dn),
        velocidade_m_s: v,
        perda_pa_m: j,
        // Ida e volta pelo mesmo percurso.
        perda_kpa: 2.0 * j * l / 1000.0,
        ambiente: t
            .ambiente
            .and_then(|a| cargas.iter().find(|c| c.id == a))
            .map(|c| c.nome.to_string()),
        fancoil: item(cad, t.fancoil)
            .map(|f| format!("{} × {}", t.quantidade.max(1), nome_item(f))),
    }
}

/// Chiller, bomba e torre contra o que o sistema pede.
fn conferir_equipamentos(
    r: &mut ResultadoAgua,
    s: &SistemaAguaGelada,
    cad: &Cadastro,
    al: &mut Vec<String>,
) {
    let n = &s.nome;
    // O PVC soldável aguenta 75 mca; a bomba mais a coluna estática não podem passar disso.
    if s.material == MaterialTubo::PvcSoldavel && r.altura_mca > PN_PVC_MCA {
        al.push(format!(
            "{n}: a bomba ({} mca) passa da pressão nominal do PVC soldável ({} mca); use aço",
            br(r.altura_mca, 1),
            br(PN_PVC_MCA, 0)
        ));
    } else if s.material == MaterialTubo::PvcSoldavel {
        al.push(format!(
            "{n}: PVC soldável (PN {} mca): some a coluna estática do prédio à altura da bomba ({} mca) e confira",
            br(PN_PVC_MCA, 0),
            br(r.altura_mca, 1)
        ));
    }
    match item(cad, s.chiller) {
        None => al.push(format!("{n}: escolha o chiller no cadastro")),
        Some(c) if c.capacidade_kcal_h * 1.001 < r.simultanea_kcal_h => al.push(format!(
            "{n}: o chiller ({} kcal/h) não cobre o pico simultâneo ({} kcal/h)",
            br(c.capacidade_kcal_h, 0),
            br(r.simultanea_kcal_h, 0)
        )),
        Some(c) if c.vazao_agua_m3h > 0.0 && (c.vazao_agua_m3h - r.vazao_m3h).abs() > 0.1 * c.vazao_agua_m3h => {
            al.push(format!(
                "{n}: a vazão dos fancoils ({} m³/h) difere mais de 10 % da nominal do chiller ({} m³/h)",
                br(r.vazao_m3h, 1),
                br(c.vazao_agua_m3h, 1)
            ))
        }
        _ => {}
    }
    match item(cad, s.bomba) {
        None => al.push(format!("{n}: escolha a bomba no cadastro")),
        Some(b)
            if b.vazao_agua_m3h * 1.001 < r.vazao_m3h || b.altura_mca * 1.001 < r.altura_mca =>
        {
            al.push(format!(
                "{n}: a bomba ({} m³/h, {} mca) não atende {} m³/h a {} mca",
                br(b.vazao_agua_m3h, 1),
                br(b.altura_mca, 1),
                br(r.vazao_m3h, 1),
                br(r.altura_mca, 1)
            ))
        }
        _ => {}
    }
    if s.condensacao_agua {
        let base = if r.capacidade_kcal_h > 0.0 {
            r.capacidade_kcal_h
        } else {
            r.simultanea_kcal_h
        };
        r.rejeicao_kcal_h = base * FATOR_TORRE;
        match item(cad, s.torre) {
            None => al.push(format!(
                "{n}: chiller com condensação a água sem torre escolhida"
            )),
            Some(t) if t.capacidade_kcal_h * 1.001 < r.rejeicao_kcal_h => al.push(format!(
                "{n}: a torre ({} kcal/h) não rejeita os {} kcal/h estimados",
                br(t.capacidade_kcal_h, 0),
                br(r.rejeicao_kcal_h, 0)
            )),
            _ => {}
        }
    }
}

#[cfg(test)]
mod testes;
