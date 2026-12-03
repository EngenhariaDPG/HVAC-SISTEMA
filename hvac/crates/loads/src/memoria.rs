//! Memória de cálculo da carga térmica: cada componente na hora do pico, com a fórmula e os
//! valores substituídos, para o memorial mostrar a conta e não só o resultado.
//!
//! As linhas são refeitas com as **mesmas** tabelas e fórmulas do cálculo (não são texto à
//! parte): o teste `memoria_bate_com_o_calculo` confere que a soma das linhas, com o fator de
//! segurança, dá o total do pico. Os valores vêm sem o fator de segurança, que entra no
//! fechamento ([`fechamento`]).

use crate::{
    p, Cobertura, EntradaCarga, ResultadoCarga, SuperficieDt, TabelasCarrier,
    LATENTE_POR_PESSOA_KCAL_H,
};
use hvac_model::{Rumo, HORAS};
use hvac_psy::{estado_em, EstadoAr};
use hvac_units::{KCAL_H_POR_TR, KCAL_H_POR_W, KCAL_H_POR_W_EXATO};
use serde::Serialize;
use ts_rs::TS;

/// Uma linha da memória: o componente, a fórmula, a fórmula com os números e o resultado.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
pub struct LinhaMemoria {
    /// Componente ("NORTE (VIDROS)", "PESSOAS"…), o mesmo nome da tabela de componentes.
    pub componente: String,
    /// Fórmula ("Q = A × U × ΔTe").
    pub formula: String,
    /// A fórmula com os valores ("12,40 m² × 2,00 × 8,2 °C").
    pub valores: String,
    /// Resultado (kcal/h), sem o fator de segurança.
    pub kcal_h: f64,
}

/// Número com vírgula decimal e `casas` casas.
fn n(v: f64, casas: usize) -> String {
    format!("{v:.casas$}").replace('.', ",")
}

fn linha(
    componente: impl Into<String>,
    formula: &str,
    valores: String,
    kcal_h: f64,
) -> LinhaMemoria {
    LinhaMemoria {
        componente: componente.into(),
        formula: formula.into(),
        valores,
        kcal_h,
    }
}

/// Σ(A × U) das fachadas de um rumo, com o texto ("12,40 × 2,00 + 3,10 × 1,80").
fn soma_au(e: &EntradaCarga, rumo: Rumo) -> (f64, f64, String) {
    let fs: Vec<_> = e.fachadas.iter().filter(|f| f.rumo == rumo).collect();
    let ua = fs.iter().map(|f| f.alvenaria_m2 * f.u_alvenaria).sum();
    let vid = fs.iter().map(|f| f.vidro_m2).sum();
    let txt = fs
        .iter()
        .filter(|f| f.alvenaria_m2 > 0.0)
        .map(|f| format!("{} m² × {}", n(f.alvenaria_m2, 2), n(f.u_alvenaria, 2)))
        .collect::<Vec<_>>()
        .join(" + ");
    (ua, vid, txt)
}

fn superficie_dt(nome: &str, s: &SuperficieDt) -> Option<LinhaMemoria> {
    let q = s.area_m2 * s.u * s.dt;
    (q != 0.0).then(|| {
        linha(
            nome,
            "Q = A × U × ΔT",
            format!("{} m² × {} × {} °C", n(s.area_m2, 2), n(s.u, 2), n(s.dt, 1)),
            q,
        )
    })
}

fn cobertura_carrier(
    nome: &str,
    c: &Cobertura,
    t: &TabelasCarrier,
    h: usize,
) -> Option<LinhaMemoria> {
    let (ds, dm) = (t.dt_teto(true, h), t.dt_teto(false, h));
    let q = c.area_m2 * c.u * (c.sol * ds + c.sombra * dm);
    (c.area_m2 > 0.0).then(|| {
        linha(
            nome,
            "Q = A × U × (f sol × ΔTe sol + f sombra × ΔTe sombra)",
            format!(
                "{} m² × {} × ({} × {} + {} × {} °C)",
                n(c.area_m2, 2),
                n(c.u, 2),
                n(c.sol, 2),
                n(ds, 1),
                n(c.sombra, 2),
                n(dm, 1)
            ),
            q,
        )
    })
}

/// Pessoas, iluminação, equipamentos e ventilação (as contas são as mesmas nos dois métodos,
/// exceto que o RTS ainda passa a parte radiante pela série; ver [`rts`]).
fn internas(e: &EntradaCarga, h: usize, ext: &EstadoAr, int: &EstadoAr) -> Vec<LinhaMemoria> {
    let (fp, fi, fe) = (
        p(&e.perfil_pessoas, h),
        p(&e.perfil_iluminacao, h),
        p(&e.perfil_equipamentos, h),
    );
    let rho = (ext.densidade + int.densidade) / 2.0;
    let dh = ext.entalpia - int.entalpia;
    let mut v = Vec::new();
    if e.pessoas > 0.0 {
        v.push(linha(
            "PESSOAS",
            "Q = n × perfil × calor total por pessoa",
            format!(
                "{} × {} × {} kcal/h",
                n(e.pessoas, 0),
                n(fp, 2),
                n(e.calor_pessoa_kcal_h, 0)
            ),
            e.pessoas * fp * e.calor_pessoa_kcal_h,
        ));
    }
    if e.iluminacao_w > 0.0 {
        v.push(linha(
            "ILUMINAÇÃO",
            "Q = W × 0,86 × fator do reator × perfil",
            format!(
                "{} W × 0,86 × {} × {}",
                n(e.iluminacao_w, 0),
                n(e.fator_reator, 2),
                n(fi, 2)
            ),
            e.iluminacao_w * KCAL_H_POR_W * e.fator_reator * fi,
        ));
    }
    if e.equipamentos_w > 0.0 {
        v.push(linha(
            "EQUIPAMENTO",
            "Q = W × 0,86 × perfil",
            format!("{} W × 0,86 × {}", n(e.equipamentos_w, 0), n(fe, 2)),
            e.equipamentos_w * KCAL_H_POR_W_EXATO * fe,
        ));
    }
    if e.ar_externo_m3h > 0.0 {
        v.push(linha(
            "VENTILAÇÃO",
            "Q = V ar externo × perfil × (h ext − h int) × ρ média",
            format!(
                "{} m³/h × {} × ({} − {}) kcal/kg × {} kg/m³",
                n(e.ar_externo_m3h, 1),
                n(fp, 2),
                n(ext.entalpia, 2),
                n(int.entalpia, 2),
                n(rho, 3)
            ),
            e.ar_externo_m3h * fp * dh * rho,
        ));
    }
    v
}

fn estados(e: &EntradaCarga) -> (EstadoAr, EstadoAr, EstadoAr) {
    let c = &e.clima;
    (
        estado_em(c.tbs_ext, c.ur_ext, c.pressao_pa),
        estado_em(c.tbs_int, c.ur_int, c.pressao_pa),
        estado_em(c.tbs_insuflamento, c.ur_insuflamento, c.pressao_pa),
    )
}

/// A memória do método Carrier na hora de índice `h` (0 = 6 h).
pub fn carrier(e: &EntradaCarga, t: &TabelasCarrier, h: usize) -> Vec<LinhaMemoria> {
    let fk = e.vidro.persiana * e.vidro.marco * e.vidro.altitude;
    let mut v = Vec::new();
    for rumo in Rumo::TODOS {
        let (ua, vid, txt) = soma_au(e, rumo);
        let dte = t.dt_parede(rumo, h);
        if ua > 0.0 {
            let formula = "Q = Σ(A × U) × ΔTe (tabela Carrier, rumo e hora)";
            v.push(linha(
                format!("{} (ALVENARIA)", rumo.nome()),
                formula,
                format!("({txt}) × {} °C", n(dte, 1)),
                ua * dte,
            ));
        }
        if vid > 0.0 {
            let ins = t.insolacao(rumo, h);
            v.push(linha(
                format!("{} (VIDROS)", rumo.nome()),
                "Q = A × insolação × persiana × marco × altitude + A × U vidro × ΔTe",
                format!(
                    "{} m² × {} × {} × {} × {} + {} m² × {} × {} °C",
                    n(vid, 2),
                    n(ins, 0),
                    n(e.vidro.persiana, 2),
                    n(e.vidro.marco, 2),
                    n(e.vidro.altitude, 3),
                    n(vid, 2),
                    n(e.u_vidro, 2),
                    n(dte, 1)
                ),
                vid * ins * fk + vid * e.u_vidro * dte,
            ));
        }
    }
    v.extend(constantes(e));
    v.extend(cobertura_carrier("TETO", &e.teto, t, h));
    v.extend(superficie_dt("TETO (forro)", &e.forro));
    v.extend(cobertura_carrier("TELHADO", &e.telhado, t, h));
    let (ext, int, _) = estados(e);
    v.extend(internas(e, h, &ext, &int));
    v
}

/// Paredes internas, piso e portas (iguais nos dois métodos).
fn constantes(e: &EntradaCarga) -> Vec<LinhaMemoria> {
    let mut v = Vec::new();
    let qi = e.interna.area_m2 * e.interna.u * e.interna.dt
        + e.vidro_interno_m2 * e.u_vidro * e.interna.dt;
    if qi != 0.0 {
        v.push(linha(
            "P. INTERNAS",
            "Q = (A alvenaria × U + A vidro × U vidro) × ΔT",
            format!(
                "({} m² × {} + {} m² × {}) × {} °C",
                n(e.interna.area_m2, 2),
                n(e.interna.u, 2),
                n(e.vidro_interno_m2, 2),
                n(e.u_vidro, 2),
                n(e.interna.dt, 1)
            ),
            qi,
        ));
    }
    v.extend(superficie_dt("PISO", &e.piso));
    v.extend(superficie_dt("PORTAS", &e.portas));
    v
}

/// A memória do RTS na hora `h`: os componentes de envoltória e internos são convoluções (24 h
/// de ganho passadas pelas séries CTS e RTS), então a linha mostra os dados de entrada e o
/// resultado daquela hora; os constantes e a ventilação são as mesmas contas do Carrier.
pub fn rts(e: &EntradaCarga, r: &ResultadoCarga, fs: f64, h: usize) -> Vec<LinhaMemoria> {
    let valor = |nome: &str| {
        r.componentes
            .iter()
            .find(|c| c.nome == nome)
            .map_or(0.0, |c| c.kcal_h[h] / fs)
    };
    let mut v = Vec::new();
    for rumo in Rumo::TODOS {
        let (ua, vid, txt) = soma_au(e, rumo);
        let nome = format!("{} (ALVENARIA)", rumo.nome());
        if ua > 0.0 {
            let f = "Q = Σ(A × U) × (t sol-ar − t int), 24 h convoluídas pela CTS; parte radiante pela RTS";
            v.push(linha(
                nome,
                f,
                format!("Σ(A × U) = {txt} = {}", n(ua, 2)),
                valor(&format!("{} (ALVENARIA)", rumo.nome())),
            ));
        }
        if vid > 0.0 {
            v.push(linha(
                format!("{} (VIDROS)", rumo.nome()),
                "Q = A × U × (t ext − t int) + A × (Ed × SHGC × MA + Ed,dif × SHGC × 0,9), com RTS solar e não solar",
                format!("A = {} m²; U = {}", n(vid, 2), n(e.u_vidro, 2)),
                valor(&format!("{} (VIDROS)", rumo.nome())),
            ));
        }
    }
    v.extend(constantes(e));
    for nome in ["TETO", "TELHADO"] {
        let q = valor(nome);
        if q != 0.0 {
            v.push(linha(
                nome,
                "Q = A × U × (t sol-ar − t int), convoluída pela CTS; parte radiante pela RTS",
                String::new(),
                q,
            ));
        }
    }
    for nome in ["PESSOAS", "ILUMINAÇÃO", "EQUIPAMENTO"] {
        let q = valor(nome);
        if q != 0.0 {
            v.push(linha(
                nome,
                "ganho sensível com a parte radiante pela RTS não solar (+ latente das pessoas)",
                String::new(),
                q,
            ));
        }
    }
    let (ext, int, _) = estados(e);
    v.extend(
        internas(e, h, &ext, &int)
            .into_iter()
            .filter(|l| l.componente == "VENTILAÇÃO"),
    );
    v
}

/// O fechamento da carga na hora do pico: soma, fator de segurança, latente, sensível, vazão de
/// insuflamento e TR.
pub fn fechamento(
    e: &EntradaCarga,
    linhas: &[LinhaMemoria],
    r: &ResultadoCarga,
) -> Vec<LinhaMemoria> {
    let h = r.pico.indice;
    let (ext, int, ins) = estados(e);
    let soma: f64 = linhas.iter().map(|l| l.kcal_h).sum();
    let fs = 1.0 + e.fator_seguranca_pct / 100.0;
    let fp = p(&e.perfil_pessoas, h);
    let c = &e.clima;
    let rho = (int.densidade + ins.densidade) / 2.0;
    let divisor = (int.cp_ar * c.tbs_int - ins.cp_ar * c.tbs_insuflamento) * rho;
    vec![
        linha(
            "Soma dos componentes",
            "Σ Q",
            format!("às {} h", HORAS[h]),
            soma,
        ),
        linha(
            "Total com fator de segurança",
            "Q total = Σ Q × (1 + FS)",
            format!("{} × (1 + {} %)", n(soma, 0), n(e.fator_seguranca_pct, 0)),
            soma * fs,
        ),
        linha(
            "Latente",
            "Q lat = (V ar ext × 0,7 × 1000 × Δw + n × 70 kcal/h) × perfil × (1 + FS)",
            format!(
                "({} m³/h × 0,7 × 1000 × {} + {} × {}) × {} × {}",
                n(e.ar_externo_m3h, 1),
                n(ext.w - int.w, 5),
                n(e.pessoas, 0),
                n(LATENTE_POR_PESSOA_KCAL_H, 0),
                n(fp, 2),
                n(fs, 2)
            ),
            r.latente[h],
        ),
        linha(
            "Sensível",
            "Q sens = Q total − Q lat",
            format!("{} − {}", n(r.total[h], 0), n(r.latente[h], 0)),
            r.sensivel[h],
        ),
        linha(
            "Insuflamento (m³/h)",
            "V = Q sens / ((cp int × t int − cp ins × t ins) × ρ média)",
            format!(
                "{} / (({} × {} − {} × {}) × {})",
                n(r.sensivel[h], 0),
                n(int.cp_ar, 4),
                n(c.tbs_int, 1),
                n(ins.cp_ar, 4),
                n(c.tbs_insuflamento, 1),
                n(rho, 3)
            ),
            if divisor > 0.0 {
                r.sensivel[h] / divisor
            } else {
                0.0
            },
        ),
        linha(
            "Capacidade (TR)",
            "TR = Q total / 3 024",
            format!("{} / 3 024", n(r.total[h], 0)),
            r.total[h] / KCAL_H_POR_TR,
        ),
    ]
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::{carga_carrier, tabelas, FachadaCarga};
    use hvac_model::{Clima, FatoresVidro};

    fn entrada() -> EntradaCarga {
        EntradaCarga {
            clima: Clima::default(),
            vidro: FatoresVidro::default(),
            u_vidro: 5.0,
            fachadas: vec![
                FachadaCarga {
                    rumo: Rumo::Oeste,
                    alvenaria_m2: 12.0,
                    u_alvenaria: 2.0,
                    vidro_m2: 3.0,
                },
                FachadaCarga {
                    rumo: Rumo::Oeste,
                    alvenaria_m2: 4.0,
                    u_alvenaria: 1.5,
                    vidro_m2: 0.0,
                },
                FachadaCarga {
                    rumo: Rumo::Norte,
                    alvenaria_m2: 10.0,
                    u_alvenaria: 2.0,
                    vidro_m2: 0.0,
                },
            ],
            interna: SuperficieDt {
                area_m2: 15.0,
                u: 2.0,
                dt: 3.0,
            },
            vidro_interno_m2: 1.0,
            piso: SuperficieDt {
                area_m2: 30.0,
                u: 1.0,
                dt: 2.0,
            },
            portas: SuperficieDt::default(),
            forro: SuperficieDt::default(),
            teto: Cobertura {
                area_m2: 30.0,
                u: 2.5,
                sol: 1.0,
                sombra: 0.0,
            },
            telhado: Cobertura::default(),
            pessoas: 4.0,
            calor_pessoa_kcal_h: 113.0,
            perfil_pessoas: vec![1.0; 24],
            iluminacao_w: 300.0,
            fator_reator: 1.25,
            perfil_iluminacao: vec![1.0; 24],
            equipamentos_w: 500.0,
            perfil_equipamentos: vec![1.0; 24],
            ar_externo_m3h: 108.0,
            fator_seguranca_pct: 10.0,
        }
    }

    #[test]
    fn memoria_bate_com_o_calculo() {
        let e = entrada();
        let t = tabelas("20 S")
            .or_else(|| tabelas(crate::latitudes()[0]))
            .unwrap();
        let r = carga_carrier(&e, t);
        let h = r.pico.indice;
        let m = carrier(&e, t, h);
        let soma: f64 = m.iter().map(|l| l.kcal_h).sum();
        assert!(
            (soma * 1.1 - r.total[h]).abs() < 1e-6,
            "{soma} × 1,1 × {}",
            r.total[h]
        );
        // cada linha bate com o componente de mesmo nome
        for l in m.iter().filter(|l| {
            !l.componente.contains('(')
                || l.componente.contains("ALVENARIA")
                || l.componente.contains("VIDROS")
        }) {
            if let Some(c) = r.componentes.iter().find(|c| c.nome == l.componente) {
                assert!(
                    (c.kcal_h[h] / 1.1 - l.kcal_h).abs() < 1e-6,
                    "{}",
                    l.componente
                );
            }
        }
        let oeste = m
            .iter()
            .find(|l| l.componente == "OESTE (ALVENARIA)")
            .unwrap();
        assert!(
            oeste
                .valores
                .starts_with("(12,00 m² × 2,00 + 4,00 m² × 1,50) × "),
            "{}",
            oeste.valores
        );
        let f = fechamento(&e, &m, &r);
        assert!((f[1].kcal_h - r.total[h]).abs() < 1e-6);
        assert!((f[4].kcal_h - r.insuflamento[h]).abs() < 1e-6);
    }

    #[test]
    fn memoria_do_rts_bate_com_o_calculo() {
        let e = entrada();
        let r = crate::carga_rts(&e, &hvac_model::ParametrosRts::default());
        let h = r.pico.indice;
        let soma: f64 = r.memoria.iter().map(|l| l.kcal_h).sum();
        assert!(
            (soma * 1.1 - r.total[h]).abs() < 1e-6,
            "{soma} × 1,1 × {}",
            r.total[h]
        );
    }
}
