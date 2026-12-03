//! Carga térmica pelo método RTS (Radiant Time Series, ASHRAE).
//!
//! Para cada componente, hora a hora no dia de projeto (periódico: a hora anterior às 6 h é a das
//! 5 h do mesmo dia):
//! 1. **ganho de calor** — paredes e coberturas pela temperatura sol-ar
//!    `Te = T + α·E/h_o − ε·ΔR/h_o` passando pela série CTS (o atraso da massa); vidros pela
//!    condução `U·A·(T − Ti)` e pelo sol que atravessa (`A·E·SHGC`); cargas internas pelos perfis;
//! 2. **parte convectiva** vira carga na hora; **parte radiante** é espalhada nas horas seguintes
//!    pela série RTS (a solar para o sol direto que entra pelo vidro, a não solar para o resto);
//! 3. ventilação, pisos, portas e paredes internas como no Carrier (ganho instantâneo).
//!
//! A saída é o mesmo [`ResultadoCarga`] do Carrier, com os mesmos nomes de componente, para todo o
//! resto do programa (seleção, redes, memorial) não precisar saber qual método foi usado.

use crate::solar::{irradiancia, posicao_sol, temperatura_externa};
use crate::{
    finalizar, p, serie, Componente, EntradaCarga, ResultadoCarga, LATENTE_POR_PESSOA_KCAL_H,
};
use hvac_model::{ParametrosRts, Rumo, HORAS};
use hvac_psy::estado_em;
use hvac_units::{KCAL_H_POR_W, KCAL_H_POR_W_EXATO};

/// Coeficiente externo de troca de calor (W/m²·K).
const HO: f64 = 17.0;
/// Correção de radiação de onda longa para superfícies horizontais (°C).
const DELTA_ONDA_LONGA_HORIZONTAL: f64 = 3.9;

/// Convolução periódica: `saida[h] = Σ serie[n] · entrada[h − n]`.
fn convoluir(entrada: &[f64], serie: &[f64]) -> Vec<f64> {
    (0..24)
        .map(|h| {
            serie
                .iter()
                .enumerate()
                .map(|(n, c)| c * entrada[(h + 24 - n % 24) % 24])
                .sum()
        })
        .collect()
}

/// Carga de um ganho com fração radiante `fr` convertida pela série `rts`.
fn carga(ganho: &[f64], fr: f64, rts: &[f64]) -> Vec<f64> {
    let rad: Vec<f64> = ganho.iter().map(|g| g * fr).collect();
    let conv = convoluir(&rad, rts);
    (0..24).map(|h| ganho[h] * (1.0 - fr) + conv[h]).collect()
}

/// Modificador do fator solar com o ângulo de incidência (aproximação de vidro comum).
fn modificador_angular(cos_t: f64) -> f64 {
    let theta = cos_t.clamp(0.0, 1.0).acos().to_degrees();
    (1.0 - (theta / 90.0).powi(5)).max(0.0)
}

/// Contexto das contas de um ambiente.
struct Ctx<'a> {
    e: &'a EntradaCarga,
    p: &'a ParametrosRts,
    t_ext: Vec<f64>,
    ti: f64,
    shgc: f64,
    rts_ns: Vec<f64>,
    rts_sol: Vec<f64>,
}

impl Ctx<'_> {
    /// Irradiância hora a hora numa superfície de normal dada.
    fn sol(&self, normal: (f64, f64, f64)) -> Vec<crate::Irradiancia> {
        HORAS
            .iter()
            .map(|&h| {
                irradiancia(
                    posicao_sol(self.p.latitude_graus, self.p.mes, h as f64),
                    self.p.mes,
                    self.p.claridade,
                    self.p.refletancia_solo,
                    normal,
                )
            })
            .collect()
    }

    /// Paredes (alvenaria) e vidros de um rumo.
    fn fachada(&self, rumo: Rumo, ua: f64, area_vidro: f64) -> [Componente; 2] {
        let az = rumo.azimute().to_radians();
        let ir = self.sol((az.sin(), az.cos(), 0.0));
        let te: Vec<f64> = (0..24)
            .map(|h| self.t_ext[h] + self.p.absortancia_parede * ir[h].total() / HO)
            .collect();
        let ganho: Vec<f64> = convoluir(
            &te.iter().map(|t| ua * (t - self.ti)).collect::<Vec<_>>(),
            &self.p.cts_parede_efetiva(),
        );
        let alv = carga(&ganho, self.p.radiante_parede, &self.rts_ns);
        let u_vidro = self.e.u_vidro;
        let conducao: Vec<f64> = (0..24)
            .map(|h| area_vidro * u_vidro * (self.t_ext[h] - self.ti))
            .collect();
        let direta: Vec<f64> = ir
            .iter()
            .map(|i| {
                area_vidro
                    * i.direta
                    * self.shgc
                    * modificador_angular(i.cos_incidencia)
                    * KCAL_H_POR_W
            })
            .collect();
        let difusa: Vec<f64> = ir
            .iter()
            .map(|i| area_vidro * i.difusa * self.shgc * 0.9 * KCAL_H_POR_W)
            .collect();
        let (c1, c2, c3) = (
            carga(&conducao, self.p.radiante_vidro, &self.rts_ns),
            convoluir(&direta, &self.rts_sol),
            convoluir(&difusa, &self.rts_ns),
        );
        [
            Componente {
                nome: format!("{} (ALVENARIA)", rumo.nome()),
                kcal_h: alv,
            },
            Componente {
                nome: format!("{} (VIDROS)", rumo.nome()),
                kcal_h: (0..24).map(|h| c1[h] + c2[h] + c3[h]).collect(),
            },
        ]
    }

    /// Cobertura horizontal (laje exposta ou telhado): parte ao sol e parte à sombra.
    fn cobertura(&self, c: &crate::Cobertura) -> Vec<f64> {
        if c.area_m2 <= 0.0 {
            return vec![0.0; 24];
        }
        let ir = self.sol((0.0, 0.0, 1.0));
        let q: Vec<f64> = (0..24)
            .map(|h| {
                let sombra = self.t_ext[h] - DELTA_ONDA_LONGA_HORIZONTAL;
                let sol = sombra + self.p.absortancia_cobertura * ir[h].total() / HO;
                c.area_m2 * c.u * (c.sol * (sol - self.ti) + c.sombra * (sombra - self.ti))
            })
            .collect();
        carga(
            &convoluir(&q, &self.p.cts_cobertura_efetiva()),
            self.p.radiante_cobertura,
            &self.rts_ns,
        )
    }

    /// Pessoas, iluminação e equipamentos.
    fn internas(&self) -> Vec<Componente> {
        let e = self.e;
        let sensivel_pessoa = (e.calor_pessoa_kcal_h - LATENTE_POR_PESSOA_KCAL_H).max(0.0);
        let n = serie(|h| e.pessoas * p(&e.perfil_pessoas, h));
        let pessoas = carga(
            &n.iter().map(|x| x * sensivel_pessoa).collect::<Vec<_>>(),
            self.p.radiante_pessoas,
            &self.rts_ns,
        );
        let ilum =
            serie(|h| e.iluminacao_w * KCAL_H_POR_W * e.fator_reator * p(&e.perfil_iluminacao, h));
        let equip = serie(|h| e.equipamentos_w * KCAL_H_POR_W_EXATO * p(&e.perfil_equipamentos, h));
        vec![
            Componente {
                nome: "PESSOAS".into(),
                kcal_h: (0..24)
                    .map(|h| {
                        pessoas[h] + n[h] * e.calor_pessoa_kcal_h.min(LATENTE_POR_PESSOA_KCAL_H)
                    })
                    .collect(),
            },
            Componente {
                nome: "ILUMINAÇÃO".into(),
                kcal_h: carga(&ilum, self.p.radiante_iluminacao, &self.rts_ns),
            },
            Componente {
                nome: "EQUIPAMENTO".into(),
                kcal_h: carga(&equip, self.p.radiante_equipamentos, &self.rts_ns),
            },
        ]
    }

    /// Superfícies com diferença de temperatura constante e a ventilação (como no Carrier).
    fn constantes(&self) -> Vec<Componente> {
        let e = self.e;
        let sd = |s: &crate::SuperficieDt| s.area_m2 * s.u * s.dt;
        let c = &e.clima;
        let (ext, int) = (
            estado_em(c.tbs_ext, c.ur_ext, c.pressao_pa),
            estado_em(c.tbs_int, c.ur_int, c.pressao_pa),
        );
        let vent = (ext.entalpia - int.entalpia) * (ext.densidade + int.densidade) / 2.0;
        let k = |nome: &str, v: f64| Componente {
            nome: nome.into(),
            kcal_h: vec![v; 24],
        };
        let mut teto = self.cobertura(&e.teto);
        teto.iter_mut().for_each(|v| *v += sd(&e.forro));
        vec![
            k(
                "P. INTERNAS",
                sd(&e.interna) + e.vidro_interno_m2 * e.u_vidro * e.interna.dt,
            ),
            k("PISO", sd(&e.piso)),
            k("PORTAS", sd(&e.portas)),
            Componente {
                nome: "TETO".into(),
                kcal_h: teto,
            },
            Componente {
                nome: "TELHADO".into(),
                kcal_h: self.cobertura(&e.telhado),
            },
            Componente {
                nome: "VENTILAÇÃO".into(),
                kcal_h: serie(|h| e.ar_externo_m3h * p(&e.perfil_pessoas, h) * vent),
            },
        ]
    }
}

/// A carga térmica do ambiente pelo RTS.
pub fn carga_rts(e: &EntradaCarga, par: &ParametrosRts) -> ResultadoCarga {
    let ctx = Ctx {
        e,
        p: par,
        t_ext: temperatura_externa(e.clima.tbs_ext, par.amplitude_c),
        ti: e.clima.tbs_int,
        shgc: par.shgc.unwrap_or(0.87 * e.vidro.persiana),
        rts_ns: par.rts_nao_solar_efetiva(),
        rts_sol: par.rts_solar_efetiva(),
    };
    let mut comps = Vec::with_capacity(25);
    for rumo in Rumo::TODOS {
        let (mut ua, mut vid) = (0.0, 0.0);
        for f in e.fachadas.iter().filter(|f| f.rumo == rumo) {
            ua += f.alvenaria_m2 * f.u_alvenaria;
            vid += f.vidro_m2;
        }
        comps.extend(ctx.fachada(rumo, ua, vid));
    }
    let mut resto = ctx.constantes();
    let vent = resto
        .pop()
        .expect("a ventilação é o último componente constante");
    comps.extend(resto);
    comps.extend(ctx.internas());
    comps.push(vent);
    let mut r = finalizar(e, comps);
    let fs = 1.0 + e.fator_seguranca_pct / 100.0;
    r.memoria = crate::memoria::rts(e, &r, fs, r.pico.indice);
    r.fechamento = crate::memoria::fechamento(e, &r.memoria, &r);
    r
}

#[cfg(test)]
mod testes;
