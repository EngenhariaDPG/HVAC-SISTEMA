//! Carga térmica hora a hora pelo método Carrier, como na planilha de referência.
//!
//! A entrada ([`EntradaCarga`]) já vem com as áreas por direção (de `hvac-geom` ou digitadas) e
//! as cargas internas; a saída ([`ResultadoCarga`]) traz cada componente nas 24 horas, o total, o
//! sensível, o latente, a vazão de insuflamento e o pico. As contas, componente a componente:
//!
//! | Componente | Conta (por hora `h`) |
//! | --- | --- |
//! | Alvenaria da fachada | área × U × ΔT equivalente da parede[rumo][h] |
//! | Vidro da fachada | área × insolação[rumo][h] × persiana × marco × altitude + área × U vidro × ΔT equivalente[rumo][h] |
//! | Paredes internas | (alvenaria × U + vidro × U vidro) × ΔT com o vizinho |
//! | Piso, portas | área × U × ΔT com o vizinho |
//! | Teto e telhado | área × U × (fração ao sol × ΔT sol[h] + fração à sombra × ΔT sombra[h]); forro: área × U × ΔT |
//! | Pessoas | pessoas × perfil[h] × calor total por pessoa |
//! | Iluminação | W × 0,86 × fator do reator × perfil[h] |
//! | Equipamentos | W × 0,23885 × 3,6 × perfil[h] |
//! | Ventilação | ar externo[h] × Δentalpia × densidade média |
//!
//! O latente é `ar externo[h] × 0,7 × 1000 × Δw + pessoas[h] × latente por pessoa` e o sensível é o
//! total menos o latente. A vazão de insuflamento é
//! `sensível / (cp_int·T_int − cp_ins·T_ins) / ρ_média`. O fator de segurança multiplica tudo.
//!
//! O método RTS (ASHRAE) está em [`carga_rts`]: mesma entrada, mesmo resultado, outras contas.
//!
//! O teste `tests/referencia.rs` confere estas contas contra os 26 ambientes do Laboratório
//! Veterinário, componente a componente.

pub mod memoria;
mod rts;
mod solar;
mod tabelas;

pub use memoria::LinhaMemoria;
pub use rts::carga_rts;
pub use solar::{irradiancia, posicao_sol, temperatura_externa, Irradiancia, Sol};

pub use tabelas::{latitudes, tabelas, TabelasCarrier};

use hvac_model::{Clima, FatoresVidro, Perfil, Rumo, HORAS};
use hvac_psy::{estado_em, EstadoAr};
use hvac_units::{KCAL_H_POR_TR, KCAL_H_POR_W, KCAL_H_POR_W_EXATO};
use serde::Serialize;
use ts_rs::TS;

/// Calor latente por pessoa (kcal/h) usado pela planilha de referência.
pub const LATENTE_POR_PESSOA_KCAL_H: f64 = 70.0;

/// Uma fachada para a carga.
#[derive(Debug, Clone, PartialEq)]
pub struct FachadaCarga {
    /// Rumo.
    pub rumo: Rumo,
    /// Alvenaria (m²).
    pub alvenaria_m2: f64,
    /// U da alvenaria.
    pub u_alvenaria: f64,
    /// Vidro (m²).
    pub vidro_m2: f64,
}

/// Uma superfície com diferença de temperatura constante (parede interna, piso, porta, forro).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SuperficieDt {
    /// Área (m²).
    pub area_m2: f64,
    /// U.
    pub u: f64,
    /// Diferença de temperatura (°C).
    pub dt: f64,
}

/// Teto exposto ou telhado.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Cobertura {
    /// Área (m²).
    pub area_m2: f64,
    /// U.
    pub u: f64,
    /// Fração ao sol.
    pub sol: f64,
    /// Fração à sombra.
    pub sombra: f64,
}

/// Tudo o que a carga de um ambiente precisa.
#[derive(Debug, Clone, PartialEq)]
pub struct EntradaCarga {
    /// Condições de projeto.
    pub clima: Clima,
    /// Fatores do vidro.
    pub vidro: FatoresVidro,
    /// U do vidro.
    pub u_vidro: f64,
    /// Fachadas.
    pub fachadas: Vec<FachadaCarga>,
    /// Alvenaria interna com vizinho não condicionado.
    pub interna: SuperficieDt,
    /// Vidro interno (usa a mesma diferença de temperatura da parede interna).
    pub vidro_interno_m2: f64,
    /// Piso.
    pub piso: SuperficieDt,
    /// Portas.
    pub portas: SuperficieDt,
    /// Forro sob ambiente não condicionado.
    pub forro: SuperficieDt,
    /// Laje exposta (tabela de teto).
    pub teto: Cobertura,
    /// Telhado (mesma tabela, outro U).
    pub telhado: Cobertura,
    /// Pessoas no pico.
    pub pessoas: f64,
    /// Calor total por pessoa (kcal/h).
    pub calor_pessoa_kcal_h: f64,
    /// Perfil de ocupação.
    pub perfil_pessoas: Perfil,
    /// Potência de iluminação (W).
    pub iluminacao_w: f64,
    /// Fator do reator.
    pub fator_reator: f64,
    /// Perfil de iluminação.
    pub perfil_iluminacao: Perfil,
    /// Potência de equipamentos (W).
    pub equipamentos_w: f64,
    /// Perfil dos equipamentos.
    pub perfil_equipamentos: Perfil,
    /// Ar externo na ocupação total (m³/h); segue o perfil de ocupação.
    pub ar_externo_m3h: f64,
    /// Fator de segurança (%).
    pub fator_seguranca_pct: f64,
}

/// Um componente da carga nas 24 horas.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
pub struct Componente {
    /// Nome ("NORTE (VIDROS)", "PESSOAS"…), o mesmo da planilha.
    pub nome: String,
    /// Carga em cada hora (kcal/h), na ordem de [`HORAS`].
    pub kcal_h: Vec<f64>,
}

impl Componente {
    /// O maior valor do dia.
    pub fn maximo(&self) -> f64 {
        self.kcal_h.iter().copied().fold(0.0, f64::max)
    }
}

/// O pico de um ambiente.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
pub struct Pico {
    /// Índice da hora do pico (0 = 6 h).
    pub indice: usize,
    /// Hora do pico (6 a 24, 1 a 5).
    pub hora: u8,
    /// Carga total no pico (kcal/h).
    pub total_kcal_h: f64,
    /// Em TR.
    pub tr: f64,
    /// Maior sensível do dia (kcal/h).
    pub sensivel_max_kcal_h: f64,
    /// Maior latente do dia (kcal/h).
    pub latente_max_kcal_h: f64,
    /// Fator de calor sensível: sensível máximo / (sensível máximo + latente máximo).
    pub fcs: f64,
    /// Maior vazão de insuflamento do dia (m³/h).
    pub insuflamento_max_m3h: f64,
    /// Maior vazão de ar externo do dia (m³/h).
    pub ar_externo_max_m3h: f64,
}

/// O resultado da carga de um ambiente.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
pub struct ResultadoCarga {
    /// Componentes (já com o fator de segurança).
    pub componentes: Vec<Componente>,
    /// Total por hora (kcal/h).
    pub total: Vec<f64>,
    /// Sensível por hora (kcal/h).
    pub sensivel: Vec<f64>,
    /// Latente por hora (kcal/h).
    pub latente: Vec<f64>,
    /// Insuflamento por hora (m³/h).
    pub insuflamento: Vec<f64>,
    /// Ar externo por hora (m³/h).
    pub ar_externo: Vec<f64>,
    /// O pico.
    pub pico: Pico,
    /// Memória de cálculo de cada componente na hora do pico (sem o fator de segurança).
    pub memoria: Vec<LinhaMemoria>,
    /// Fechamento no pico: soma, fator de segurança, latente, sensível, insuflamento e TR.
    pub fechamento: Vec<LinhaMemoria>,
}

/// Uma série de 24 horas a partir de uma função da hora.
pub(crate) fn serie(f: impl Fn(usize) -> f64) -> Vec<f64> {
    (0..24).map(f).collect()
}

/// Valor do perfil na hora `h` (perfil curto ou vazio conta como 1).
pub(crate) fn p(perfil: &[f64], h: usize) -> f64 {
    perfil.get(h).copied().unwrap_or(1.0)
}

/// Fachadas, uma linha de alvenaria e uma de vidro por rumo (as sem área também, com zero).
fn envoltoria(e: &EntradaCarga, t: &TabelasCarrier) -> Vec<Componente> {
    let fk = e.vidro.persiana * e.vidro.marco * e.vidro.altitude;
    let mut out = Vec::with_capacity(16);
    for rumo in Rumo::TODOS {
        // a alvenaria entra como Σ(área × U), para cada parede poder ter o seu U
        let (mut ua, mut vid) = (0.0, 0.0);
        for f in e.fachadas.iter().filter(|f| f.rumo == rumo) {
            ua += f.alvenaria_m2 * f.u_alvenaria;
            vid += f.vidro_m2;
        }
        out.push(Componente {
            nome: format!("{} (ALVENARIA)", rumo.nome()),
            kcal_h: serie(|h| ua * t.dt_parede(rumo, h)),
        });
        out.push(Componente {
            nome: format!("{} (VIDROS)", rumo.nome()),
            kcal_h: serie(|h| {
                vid * t.insolacao(rumo, h) * fk + vid * e.u_vidro * t.dt_parede(rumo, h)
            }),
        });
    }
    out
}

/// Paredes internas, piso, portas, teto e telhado.
fn superficies(e: &EntradaCarga, t: &TabelasCarrier) -> Vec<Componente> {
    let constante = |nome: &str, v: f64| Componente {
        nome: nome.into(),
        kcal_h: vec![v; 24],
    };
    let sd = |s: &SuperficieDt| s.area_m2 * s.u * s.dt;
    let cob = |c: &Cobertura, h: usize| {
        c.area_m2 * c.u * (c.sol * t.dt_teto(true, h) + c.sombra * t.dt_teto(false, h))
    };
    let forro = sd(&e.forro);
    vec![
        constante(
            "P. INTERNAS",
            sd(&e.interna) + e.vidro_interno_m2 * e.u_vidro * e.interna.dt,
        ),
        constante("PISO", sd(&e.piso)),
        constante("PORTAS", sd(&e.portas)),
        Componente {
            nome: "TETO".into(),
            kcal_h: serie(|h| cob(&e.teto, h) + forro),
        },
        Componente {
            nome: "TELHADO".into(),
            kcal_h: serie(|h| cob(&e.telhado, h)),
        },
    ]
}

/// Pessoas, iluminação, equipamentos e ventilação.
fn internas(e: &EntradaCarga, ext: &EstadoAr, int: &EstadoAr) -> Vec<Componente> {
    let ilum = e.iluminacao_w * KCAL_H_POR_W * e.fator_reator;
    let equip = e.equipamentos_w * KCAL_H_POR_W_EXATO;
    let rho = (ext.densidade + int.densidade) / 2.0;
    let dh = ext.entalpia - int.entalpia;
    vec![
        Componente {
            nome: "PESSOAS".into(),
            kcal_h: serie(|h| e.pessoas * p(&e.perfil_pessoas, h) * e.calor_pessoa_kcal_h),
        },
        Componente {
            nome: "ILUMINAÇÃO".into(),
            kcal_h: serie(|h| ilum * p(&e.perfil_iluminacao, h)),
        },
        Componente {
            nome: "EQUIPAMENTO".into(),
            kcal_h: serie(|h| equip * p(&e.perfil_equipamentos, h)),
        },
        Componente {
            nome: "VENTILAÇÃO".into(),
            kcal_h: serie(|h| e.ar_externo_m3h * p(&e.perfil_pessoas, h) * dh * rho),
        },
    ]
}

/// A carga térmica do ambiente pelo método Carrier.
pub fn carga_carrier(e: &EntradaCarga, t: &TabelasCarrier) -> ResultadoCarga {
    let c = &e.clima;
    let (ext, int) = (
        estado_em(c.tbs_ext, c.ur_ext, c.pressao_pa),
        estado_em(c.tbs_int, c.ur_int, c.pressao_pa),
    );
    let mut componentes = envoltoria(e, t);
    componentes.extend(superficies(e, t));
    componentes.extend(internas(e, &ext, &int));
    let mut r = finalizar(e, componentes);
    r.memoria = memoria::carrier(e, t, r.pico.indice);
    r.fechamento = memoria::fechamento(e, &r.memoria, &r);
    r
}

/// Do conjunto de componentes (sem fator de segurança) ao resultado: fator de segurança, total,
/// latente, sensível, insuflamento e pico. Comum ao Carrier e ao RTS.
pub(crate) fn finalizar(e: &EntradaCarga, mut componentes: Vec<Componente>) -> ResultadoCarga {
    let c = &e.clima;
    let (ext, int) = (
        estado_em(c.tbs_ext, c.ur_ext, c.pressao_pa),
        estado_em(c.tbs_int, c.ur_int, c.pressao_pa),
    );
    let ins = estado_em(c.tbs_insuflamento, c.ur_insuflamento, c.pressao_pa);
    let fs = 1.0 + e.fator_seguranca_pct / 100.0;
    for comp in &mut componentes {
        comp.kcal_h.iter_mut().for_each(|v| *v *= fs);
    }
    let total = serie(|h| componentes.iter().map(|c| c.kcal_h[h]).sum());
    let ar_externo = serie(|h| e.ar_externo_m3h * p(&e.perfil_pessoas, h) * fs);
    let dw = ext.w - int.w;
    let latente = serie(|h| {
        let ar = e.ar_externo_m3h * p(&e.perfil_pessoas, h);
        (ar * 0.7 * 1000.0 * dw + e.pessoas * p(&e.perfil_pessoas, h) * LATENTE_POR_PESSOA_KCAL_H)
            * fs
    });
    let sensivel = serie(|h| total[h] - latente[h]);
    let divisor = (int.cp_ar * c.tbs_int - ins.cp_ar * c.tbs_insuflamento)
        * ((int.densidade + ins.densidade) / 2.0);
    let insuflamento = serie(|h| {
        if divisor > 0.0 {
            sensivel[h] / divisor
        } else {
            0.0
        }
    });
    let pico = pico(&total, &sensivel, &latente, &insuflamento, &ar_externo);
    ResultadoCarga {
        componentes,
        total,
        sensivel,
        latente,
        insuflamento,
        ar_externo,
        pico,
        memoria: Vec::new(),
        fechamento: Vec::new(),
    }
}

/// O maior valor de uma série.
fn maximo(v: &[f64]) -> f64 {
    v.iter().copied().fold(0.0, f64::max)
}

/// O pico de um ambiente a partir das séries.
fn pico(total: &[f64], sens: &[f64], lat: &[f64], insu: &[f64], ar: &[f64]) -> Pico {
    let (indice, total_kcal_h) = hora_do_maximo(total);
    let (s, l) = (maximo(sens), maximo(lat));
    Pico {
        indice,
        hora: HORAS[indice],
        total_kcal_h,
        tr: total_kcal_h / KCAL_H_POR_TR,
        sensivel_max_kcal_h: s,
        latente_max_kcal_h: l,
        fcs: if s + l > 0.0 { s / (s + l) } else { 1.0 },
        insuflamento_max_m3h: maximo(insu),
        ar_externo_max_m3h: maximo(ar),
    }
}

/// Índice e valor do maior elemento (o primeiro, se houver empate).
fn hora_do_maximo(v: &[f64]) -> (usize, f64) {
    v.iter().copied().enumerate().fold(
        (0, f64::MIN),
        |(i, m), (j, x)| if x > m { (j, x) } else { (i, m) },
    )
}

/// Pico simultâneo de vários ambientes: a hora em que a **soma** dos totais é maior.
/// Devolve o índice da hora e a soma (kcal/h). Sem ambientes: hora 0 e zero.
pub fn pico_simultaneo<'a>(totais: impl IntoIterator<Item = &'a [f64]>) -> (usize, f64) {
    let mut soma = vec![0.0; 24];
    for t in totais {
        for (s, v) in soma.iter_mut().zip(t) {
            *s += v;
        }
    }
    let (i, v) = hora_do_maximo(&soma);
    (i, v.max(0.0))
}
