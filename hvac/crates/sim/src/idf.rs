//! O arquivo de entrada do EnergyPlus (IDF) a partir do projeto.
//!
//! Cada ambiente com contorno vira uma zona térmica com piso, cobertura, paredes (uma por lado do
//! contorno) e janelas na posição desenhada. As construções saem dos U do projeto (camada sem massa,
//! `Material:NoMass`, com a resistência que dá o U); os vidros, do U e do fator solar
//! (`WindowMaterial:SimpleGlazingSystem`). Ocupação, iluminação e equipamentos com os perfis
//! horários do ambiente; ar externo e termostato por zona com o sistema ideal
//! (`HVACTemplate:Zone:IdealLoadsAirSystem`).
//!
//! Paredes internas, piso e forro sob não condicionado trocam calor com um "vizinho" à temperatura
//! interna mais o ΔT do ambiente (`SurfaceProperty:OtherSideCoefficients`), como no cálculo.
//!
//! Simplificações (vão para os avisos): todas as zonas no mesmo nível (z = 0); portas como parede;
//! superfícies sem massa térmica; ar externo constante.

use hvac_model::{
    Abertura, Ambiente, MetodoCarga, Parede, Projeto, TipoAbertura, TipoCobertura, TipoParede,
    HORAS,
};
use std::collections::HashMap;
use std::fmt::Write;

/// kcal/h·m²·°C → W/m²·K.
const W_POR_KCAL_H: f64 = 1.163;

/// O IDF gerado.
#[derive(Debug, Clone, PartialEq)]
pub struct Idf {
    /// O texto do arquivo.
    pub texto: String,
    /// Zonas: id do ambiente e nome da zona no IDF.
    pub zonas: Vec<(u64, String)>,
    /// Simplificações e ambientes que ficaram de fora.
    pub avisos: Vec<String>,
}

/// Escreve um objeto: `Tipo,\n  campo,\n  campo;`.
fn obj(o: &mut String, tipo: &str, campos: &[String]) {
    let _ = write!(o, "{tipo},");
    for (i, c) in campos.iter().enumerate() {
        let fim = if i + 1 == campos.len() { ';' } else { ',' };
        let _ = write!(o, "\n  {c}{fim}");
    }
    o.push_str("\n\n");
}

/// Macro local: lista de campos a partir de expressões que viram texto.
macro_rules! campos {
    ($($c:expr),* $(,)?) => {{ #[allow(clippy::useless_vec)] let v = vec![$(format!("{}", $c)),*]; v }};
}

/// Nome seguro para o EnergyPlus (sem vírgula, ponto e vírgula nem ponto de exclamação).
fn nome_seguro(s: &str) -> String {
    s.chars()
        .map(|c| {
            if matches!(c, ',' | ';' | '!' | '\n') {
                ' '
            } else {
                c
            }
        })
        .collect::<String>()
        .trim()
        .chars()
        .take(80)
        .collect()
}

/// Construções: uma por U (camada sem massa com a resistência certa). Devolve o nome.
struct Construcoes {
    texto: String,
    feitas: HashMap<String, String>,
}

impl Construcoes {
    /// O "vizinho não condicionado" a `t` °C: o outro lado das paredes internas, do piso e do forro,
    /// como no cálculo do programa (temperatura interna + ΔT do ambiente).
    fn vizinho(&mut self, t: f64) -> String {
        let nome = format!("Vizinho a {t:.1} C");
        if !self.feitas.contains_key(&nome) {
            // coeficiente > 0: o EnergyPlus usa o valor como película externa e N2·N3 como o ar do outro lado
            obj(
                &mut self.texto,
                "SurfaceProperty:OtherSideCoefficients",
                &campos![nome.clone(), 7.7, format!("{t:.2}"), 1],
            );
            self.feitas.insert(nome.clone(), nome.clone());
        }
        nome
    }

    fn opaca(&mut self, u_kcal: f64, superficie: &str, rsi: f64, rse: f64) -> String {
        let u = (u_kcal * W_POR_KCAL_H).max(0.05);
        let nome = format!("{superficie} U{u:.3}");
        if !self.feitas.contains_key(&nome) {
            let r = (1.0 / u - rsi - rse).max(0.001);
            obj(
                &mut self.texto,
                "Material:NoMass",
                &campos![
                    format!("M {nome}"),
                    "MediumRough",
                    format!("{r:.4}"),
                    0.9,
                    0.7,
                    0.7
                ],
            );
            obj(
                &mut self.texto,
                "Construction",
                &campos![nome.clone(), format!("M {nome}")],
            );
            self.feitas.insert(nome.clone(), nome.clone());
        }
        nome
    }

    fn vidro(&mut self, u_kcal: f64, shgc: f64) -> String {
        let u = u_kcal * W_POR_KCAL_H;
        let nome = format!("Vidro U{u:.2} SHGC{shgc:.2}");
        if !self.feitas.contains_key(&nome) {
            obj(
                &mut self.texto,
                "WindowMaterial:SimpleGlazingSystem",
                &campos![
                    format!("M {nome}"),
                    format!("{u:.3}"),
                    format!("{shgc:.3}"),
                    0.6
                ],
            );
            obj(
                &mut self.texto,
                "Construction",
                &campos![nome.clone(), format!("M {nome}")],
            );
            self.feitas.insert(nome.clone(), nome.clone());
        }
        nome
    }
}

/// Vértices `x,y,z` de uma superfície (no máximo 120 por objeto, como o IDD).
fn vertices(pts: &[(f64, f64, f64)]) -> Vec<String> {
    let mut v = vec![pts.len().to_string()];
    for p in pts {
        v.extend([
            format!("{:.4}", p.0),
            format!("{:.4}", p.1),
            format!("{:.4}", p.2),
        ]);
    }
    v
}

/// Um perfil de 24 valores (ordem de [`HORAS`]) como `Schedule:Compact`.
fn agenda(o: &mut String, nome: &str, perfil: &[f64], limite: &str) {
    let mut c = campos![nome, limite, "Through: 12/31", "For: AllDays"];
    for k in 1..=24u8 {
        let i = HORAS.iter().position(|&h| h == k).unwrap_or(0);
        c.push(format!("Until: {k:02}:00"));
        c.push(format!("{:.3}", perfil.get(i).copied().unwrap_or(1.0)));
    }
    obj(o, "Schedule:Compact", &c);
}

/// Versão, controle da simulação, prédio e local.
fn controle(o: &mut String, p: &Projeto, anual: bool) {
    obj(o, "Version", &campos!["24.1"]);
    let periodo = if anual { "Yes" } else { "No" };
    obj(
        o,
        "SimulationControl",
        &campos!["No", "No", "No", "Yes", periodo, "No", 1],
    );
    // o EnergyPlus gira o prédio pelo "North Axis": o contrário do norte da planta
    let norte = (-p.norte_graus).rem_euclid(360.0);
    let nome = if p.obra.obra.is_empty() {
        "Projeto"
    } else {
        &p.obra.obra
    };
    obj(
        o,
        "Building",
        &campos![
            nome_seguro(nome),
            format!("{norte:.2}"),
            "City",
            0.04,
            0.4,
            "FullExterior",
            25,
            6
        ],
    );
    obj(o, "Timestep", &campos![4]);
    let (lat, lon) = (
        format!("{:.4}", p.rts.latitude_graus),
        format!("{:.4}", p.local.longitude),
    );
    obj(
        o,
        "Site:Location",
        &campos![
            "Local do projeto",
            lat,
            lon,
            format!("{:.1}", p.local.fuso_h),
            format!("{:.1}", p.local.altitude_m)
        ],
    );
}

/// O dia de projeto (temperatura externa, amplitude, umidade, céu claro) e, com o ano, o período.
fn dia_de_projeto(o: &mut String, p: &Projeto, anual: bool) {
    let c = &p.clima;
    let w = hvac_psy::estado_em(c.tbs_ext, c.ur_ext, c.pressao_pa).w;
    let (tbs, amplitude) = (
        format!("{:.2}", c.tbs_ext),
        format!("{:.2}", p.rts.amplitude_c),
    );
    let mut d = campos![
        "Dia de projeto (resfriamento)",
        p.rts.mes,
        21,
        "SummerDesignDay",
        tbs,
        amplitude
    ];
    d.extend(campos![
        "DefaultMultipliers",
        "",
        "HumidityRatio",
        "",
        "",
        format!("{w:.6}"),
        "",
        "",
        101325,
        2.0,
        0
    ]);
    d.extend(campos![
        "No",
        "No",
        "No",
        "ASHRAEClearSky",
        "",
        "",
        "",
        "",
        format!("{:.2}", p.rts.claridade)
    ]);
    obj(o, "SizingPeriod:DesignDay", &d);
    if anual {
        obj(
            o,
            "RunPeriod",
            &campos!["Ano", 1, 1, "", 12, 31, "", "", "Yes", "Yes", "Yes", "Yes", "Yes"],
        );
    }
}

/// Regras de geometria, tipos de agenda, termostato e as saídas lidas depois.
fn regras_e_saidas(o: &mut String, p: &Projeto) {
    obj(
        o,
        "GlobalGeometryRules",
        &campos!["UpperLeftCorner", "Counterclockwise", "World"],
    );
    obj(
        o,
        "ScheduleTypeLimits",
        &campos!["Fracao", 0, 2, "Continuous"],
    );
    obj(
        o,
        "ScheduleTypeLimits",
        &campos!["Qualquer", "", "", "Continuous"],
    );
    obj(
        o,
        "HVACTemplate:Thermostat",
        &campos!["Termostato", "", 5, "", format!("{:.1}", p.clima.tbs_int)],
    );
    for var in [
        "Zone Ideal Loads Supply Air Total Cooling Rate",
        "Zone Ideal Loads Supply Air Total Cooling Energy",
    ] {
        obj(o, "Output:Variable", &campos!["*", var, "Hourly"]);
    }
    obj(
        o,
        "OutputControl:Table:Style",
        &campos!["CommaAndHTML", "None"],
    );
    obj(o, "Output:Table:SummaryReports", &campos!["AllSummary"]);
}

/// Contorno, paredes e aberturas no sentido anti-horário (o que o EnergyPlus pede, visto de fora).
/// Num contorno horário, inverte e reindexa: o lado i passa a ser n − 1 − i, e a posição da
/// abertura passa a contar da outra ponta.
fn anti_horario(a: &Ambiente) -> (Vec<(f64, f64)>, Vec<Parede>, Vec<Abertura>) {
    let mut c: Vec<(f64, f64)> = a.contorno.iter().map(|q| (q.x, q.y)).collect();
    let mut paredes = a.paredes.clone();
    let mut aberturas = a.aberturas.clone();
    let n = c.len();
    let dobro_area: f64 = (0..n)
        .map(|i| c[i].0 * c[(i + 1) % n].1 - c[(i + 1) % n].0 * c[i].1)
        .sum();
    if dobro_area < 0.0 {
        c.reverse();
        paredes.reverse();
        for ab in &mut aberturas {
            let i = ab.parede as usize;
            let (p0, p1) = (&a.contorno[i], &a.contorno[(i + 1) % n]);
            let comp = ((p1.x - p0.x).powi(2) + (p1.y - p0.y).powi(2)).sqrt();
            ab.parede = (n - 1 - i) as u32;
            ab.posicao_m = (comp - ab.posicao_m - ab.largura_m).max(0.0);
        }
    }
    (c, paredes, aberturas)
}

/// (condição, objeto) do outro lado de uma superfície que não dá para o tempo: o vizinho não
/// condicionado a `t` °C, ou adiabática quando não troca calor.
fn lado(k: &mut Construcoes, troca: bool, t: f64) -> (&'static str, String) {
    if troca {
        ("OtherSideCoefficients", k.vizinho(t))
    } else {
        ("Adiabatic", String::new())
    }
}

/// Uma superfície (piso, cobertura ou parede) com seus vértices.
struct Superficie<'a> {
    nome: String,
    tipo: &'a str,
    construcao: String,
    condicao: &'a str,
    outro_lado: String,
    ao_tempo: bool,
}

fn superficie(o: &mut String, zona: &str, s: Superficie, v: &[(f64, f64, f64)]) {
    let (sol, vento) = if s.ao_tempo {
        ("SunExposed", "WindExposed")
    } else {
        ("NoSun", "NoWind")
    };
    let mut c = campos![
        s.nome,
        s.tipo,
        s.construcao,
        zona,
        "",
        s.condicao,
        s.outro_lado,
        sol,
        vento,
        ""
    ];
    c.extend(vertices(v));
    obj(o, "BuildingSurface:Detailed", &c);
}

/// Piso e cobertura (telhado ou laje ao tempo; forro sobre vizinho ou adiabático).
fn piso_e_cobertura(
    o: &mut String,
    k: &mut Construcoes,
    p: &Projeto,
    a: &Ambiente,
    zona: &str,
    c: &[(f64, f64)],
) {
    let (m, v, ti) = (&p.materiais, &a.vizinhos, p.clima.tbs_int);
    let (condicao, outro_lado) = lado(k, v.piso_troca_calor, ti + v.dt_piso);
    let construcao = k.opaca(m.u_piso, "Piso", 0.17, 0.04);
    let piso: Vec<_> = c.iter().rev().map(|&(x, y)| (x, y, 0.0)).collect();
    superficie(
        o,
        zona,
        Superficie {
            nome: format!("{zona} Piso"),
            tipo: "Floor",
            construcao,
            condicao,
            outro_lado,
            ao_tempo: false,
        },
        &piso,
    );
    let forro = lado(
        k,
        a.cobertura.tipo == TipoCobertura::ForroNaoCondicionado,
        ti + v.dt_forro,
    );
    let (tipo, (condicao, outro_lado), u) = match a.cobertura.tipo {
        TipoCobertura::LajeExposta => ("Roof", ("Outdoors", String::new()), m.u_teto),
        TipoCobertura::Telhado => ("Roof", ("Outdoors", String::new()), m.u_telhado),
        _ => ("Ceiling", forro, m.u_teto),
    };
    let construcao = k.opaca(u, "Cobertura", 0.10, 0.04);
    let teto: Vec<_> = c.iter().map(|&(x, y)| (x, y, a.pe_direito_m)).collect();
    superficie(
        o,
        zona,
        Superficie {
            nome: format!("{zona} Teto"),
            tipo,
            construcao,
            condicao,
            outro_lado,
            ao_tempo: tipo == "Roof",
        },
        &teto,
    );
}

/// As janelas de uma parede externa, de `a0` a `b0`, com folga das bordas (o EnergyPlus recusa a
/// janela que encosta na borda da parede).
fn janelas(
    o: &mut String,
    vidro: &str,
    parede: &str,
    (a0, b0): ((f64, f64), (f64, f64)),
    h: f64,
    lista: &[&Abertura],
) {
    let comp = ((b0.0 - a0.0).powi(2) + (b0.1 - a0.1).powi(2)).sqrt();
    let ponto = |t: f64, z: f64| {
        (
            a0.0 + (b0.0 - a0.0) * t / comp,
            a0.1 + (b0.1 - a0.1) * t / comp,
            z,
        )
    };
    for (j, ab) in lista.iter().enumerate() {
        let x0 = ab.posicao_m.clamp(0.01, (comp - 0.02).max(0.01));
        let x1 = (ab.posicao_m + ab.largura_m).clamp(x0 + 0.01, comp - 0.01);
        let z0 = ab.peitoril_m.clamp(0.01, h - 0.02);
        let z1 = (ab.peitoril_m + ab.altura_m).clamp(z0 + 0.01, h - 0.01);
        let mut cj = campos![
            format!("{parede} Janela {}", j + 1),
            "Window",
            vidro,
            parede,
            "",
            "",
            "",
            1
        ];
        cj.extend(vertices(&[
            ponto(x0, z1),
            ponto(x0, z0),
            ponto(x1, z0),
            ponto(x1, z1),
        ]));
        obj(o, "FenestrationSurface:Detailed", &cj);
    }
}

/// Superfícies de uma zona: piso, cobertura, paredes (uma por lado do contorno) e janelas.
fn superficies(
    o: &mut String,
    k: &mut Construcoes,
    p: &Projeto,
    a: &Ambiente,
    zona: &str,
    shgc: f64,
) {
    let (c, paredes, aberturas) = anti_horario(a);
    piso_e_cobertura(o, k, p, a, zona, &c);
    let (h, m) = (a.pe_direito_m, &p.materiais);
    let vidro = k.vidro(m.u_vidro, shgc);
    for i in 0..c.len() {
        let (a0, b0) = (c[i], c[(i + 1) % c.len()]);
        let w = paredes.get(i).cloned().unwrap_or_default();
        let externa = w.tipo == TipoParede::Externa;
        let (condicao, outro_lado) = match w.tipo {
            TipoParede::Externa => ("Outdoors", String::new()),
            TipoParede::Interna => lado(k, true, p.clima.tbs_int + a.vizinhos.dt_parede_interna),
            _ => ("Adiabatic", String::new()),
        };
        let u = w.u.unwrap_or(if externa {
            m.u_parede_externa
        } else {
            m.u_parede_interna
        });
        let nome = format!("{zona} Parede {}", i + 1);
        let construcao = k.opaca(u, "Parede", 0.13, 0.04);
        let v = [
            (a0.0, a0.1, h),
            (a0.0, a0.1, 0.0),
            (b0.0, b0.1, 0.0),
            (b0.0, b0.1, h),
        ];
        superficie(
            o,
            zona,
            Superficie {
                nome: nome.clone(),
                tipo: "Wall",
                construcao,
                condicao,
                outro_lado,
                ao_tempo: externa,
            },
            &v,
        );
        if externa {
            let lista: Vec<&Abertura> = aberturas
                .iter()
                .filter(|x| x.parede as usize == i && x.tipo == TipoAbertura::Janela)
                .collect();
            janelas(o, &vidro, &nome, (a0, b0), h, &lista);
        }
    }
}

/// As agendas horárias da zona (ocupação, iluminação, equipamentos e atividade das pessoas).
fn agendas(o: &mut String, a: &Ambiente, zona: &str) {
    agenda(o, &format!("{zona} Ocupacao"), &a.pessoas.perfil, "Fracao");
    agenda(
        o,
        &format!("{zona} Iluminacao"),
        &a.iluminacao.perfil,
        "Fracao",
    );
    agenda(
        o,
        &format!("{zona} Equipamentos"),
        &a.perfil_equipamentos,
        "Fracao",
    );
    // a atividade é o calor total por pessoa; o EnergyPlus separa sensível e latente sozinho
    let atividade = a.pessoas.calor_total_kcal_h * W_POR_KCAL_H;
    agenda(
        o,
        &format!("{zona} Atividade"),
        &[atividade; 24],
        "Qualquer",
    );
}

/// Cargas internas (pessoas, iluminação, equipamentos) de uma zona.
fn cargas(o: &mut String, a: &Ambiente, zona: &str, area: f64) {
    agendas(o, a, zona);
    if a.pessoas.quantidade > 0.0 {
        let n = format!("{:.2}", a.pessoas.quantidade);
        obj(
            o,
            "People",
            &campos![
                format!("{zona} Pessoas"),
                zona,
                format!("{zona} Ocupacao"),
                "People",
                n,
                "",
                "",
                0.3,
                "autocalculate",
                format!("{zona} Atividade")
            ],
        );
    }
    let luz = a.iluminacao.w_m2 * area * a.iluminacao.fator_reator;
    if luz > 0.0 {
        let w = format!("{luz:.1}");
        obj(
            o,
            "Lights",
            &campos![
                format!("{zona} Luz"),
                zona,
                format!("{zona} Iluminacao"),
                "LightingLevel",
                w,
                "",
                "",
                0.0,
                0.37,
                0.18,
                1.0
            ],
        );
    }
    let equip = a.potencia_equipamentos_w();
    if equip > 0.0 {
        let w = format!("{equip:.1}");
        obj(
            o,
            "ElectricEquipment",
            &campos![
                format!("{zona} Equip"),
                zona,
                format!("{zona} Equipamentos"),
                "EquipmentLevel",
                w,
                "",
                "",
                0.0,
                0.3,
                0.0
            ],
        );
    }
}

/// Ar externo constante e o sistema ideal da zona (insuflamento na temperatura do projeto).
fn sistema(o: &mut String, zona: &str, ar_m3h: f64, insuflamento: f64) {
    obj(
        o,
        "DesignSpecification:OutdoorAir",
        &campos![
            format!("{zona} Ar externo"),
            "Flow/Zone",
            "",
            "",
            format!("{:.6}", ar_m3h / 3600.0)
        ],
    );
    let mut c = campos![
        zona,
        "Termostato",
        "",
        50,
        format!("{insuflamento:.1}"),
        0.0156,
        0.0077,
        "NoLimit",
        "",
        "",
        "NoLimit"
    ];
    c.extend(campos![
        "",
        "",
        "",
        "",
        "None",
        0.7,
        60,
        "None",
        30,
        "DetailedSpecification",
        "",
        "",
        "",
        format!("{zona} Ar externo")
    ]);
    obj(o, "HVACTemplate:Zone:IdealLoadsAirSystem", &c);
}

/// Gera o IDF. `ar_externo` é o ar externo adotado de cada ambiente (m³/h, do cálculo).
pub fn gerar(p: &Projeto, ar_externo: &HashMap<u64, f64>, anual: bool) -> Idf {
    let mut o =
        String::from("! Gerado pelo Eng HVAC. Edite o projeto no Eng HVAC, não este arquivo.\n\n");
    controle(&mut o, p, anual);
    dia_de_projeto(&mut o, p, anual);
    regras_e_saidas(&mut o, p);
    let mut k = Construcoes {
        texto: String::new(),
        feitas: HashMap::new(),
    };
    let shgc = p
        .rts
        .shgc
        .unwrap_or(0.87 * p.vidro.persiana)
        .clamp(0.05, 0.95);
    let mut zonas = Vec::new();
    let mut avisos = vec![
        "Todas as zonas no mesmo nível (z = 0): a troca de calor entre pavimentos não entra."
            .to_string(),
        "Paredes internas, piso e forro sob não condicionado trocam calor com um vizinho à temperatura interna + ΔT do ambiente; portas como parede; paredes sem massa térmica (só o U)."
            .to_string(),
    ];
    if p.metodo == MetodoCarga::Carrier {
        avisos.push("O EnergyPlus calcula o sol do dia de projeto como o RTS (latitude, mês e céu claro da tela Projeto e normas).".into());
    }
    for a in p.ambientes.iter().filter(|a| a.classificacao.climatizacao) {
        if !a.tem_contorno() {
            avisos.push(format!(
                "{}: sem contorno desenhado, fica fora da simulação",
                a.nome
            ));
            continue;
        }
        let zona = nome_seguro(&format!("Z{} {}", a.id, a.nome));
        obj(
            &mut o,
            "Zone",
            &campos![
                zona.clone(),
                0,
                0,
                0,
                0,
                1,
                1,
                format!("{:.3}", a.pe_direito_m)
            ],
        );
        superficies(&mut o, &mut k, p, a, &zona, shgc);
        let area = (0..a.contorno.len())
            .map(|i| {
                a.contorno[i].x * a.contorno[(i + 1) % a.contorno.len()].y
                    - a.contorno[(i + 1) % a.contorno.len()].x * a.contorno[i].y
            })
            .sum::<f64>()
            .abs()
            / 2.0;
        cargas(&mut o, a, &zona, area);
        sistema(
            &mut o,
            &zona,
            ar_externo.get(&a.id).copied().unwrap_or(0.0),
            p.clima.tbs_insuflamento,
        );
        zonas.push((a.id, zona));
    }
    o.push_str(&k.texto);
    Idf {
        texto: o,
        zonas,
        avisos,
    }
}
