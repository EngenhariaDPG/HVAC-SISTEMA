//! Geometria dos ambientes: do contorno desenhado à mão às áreas que a carga térmica usa.
//!
//! O usuário desenha o contorno (o programa não tenta reconhecer polilinhas da planta, porque isso
//! erra muito) e diz, parede a parede, se ela é externa, interna ou sem troca de calor. Daqui
//! para frente tudo é automático:
//! - a área do piso sai do contorno (fórmula do laço, *shoelace*);
//! - cada parede externa ganha a orientação da normal que aponta para fora, girada pelo norte do
//!   projeto, e cai num dos oito rumos;
//! - janelas e portas (largura sobre a parede, altura digitada) saem da área da parede;
//! - as áreas e os U de cada direção são somados para o motor de carga.
//!
//! Tudo o que parece errado (abertura fora da parede, janela mais alta que o pé-direito, contorno
//! que se cruza) vira um alerta no [`Levantamento`] em vez de parar a conta.

use hvac_model::{Ambiente, Materiais, Ponto, Rumo, TipoAbertura, TipoParede};
use serde::Serialize;
use ts_rs::TS;

/// Tolerância de comprimento (m): abaixo disso, dois pontos são o mesmo.
const TOL: f64 = 1e-6;

/// Área de um polígono (m²), sempre positiva. Menos de três pontos = 0.
pub fn area(contorno: &[Ponto]) -> f64 {
    area_com_sinal(contorno).abs()
}

/// Área com sinal: positiva quando o contorno vai no sentido anti-horário.
fn area_com_sinal(c: &[Ponto]) -> f64 {
    if c.len() < 3 {
        return 0.0;
    }
    let mut s = 0.0;
    for i in 0..c.len() {
        let (a, b) = (c[i], c[(i + 1) % c.len()]);
        s += a.x * b.y - b.x * a.y;
    }
    s / 2.0
}

/// Comprimento do lado `i` do contorno (do ponto `i` ao `i + 1`).
pub fn comprimento(contorno: &[Ponto], i: usize) -> f64 {
    let (a, b) = (contorno[i], contorno[(i + 1) % contorno.len()]);
    ((b.x - a.x).powi(2) + (b.y - a.y).powi(2)).sqrt()
}

/// Azimute (graus a partir do norte, sentido horário) da normal **para fora** do lado `i`.
///
/// `norte_graus` é o ângulo do norte na planta, medido do eixo +Y no sentido horário. A conta:
/// acha a normal externa pelo sentido do contorno, mede o ângulo dela a partir do +Y da planta e
/// desconta o ângulo do norte.
pub fn azimute_da_parede(contorno: &[Ponto], i: usize, norte_graus: f64) -> f64 {
    let (a, b) = (contorno[i], contorno[(i + 1) % contorno.len()]);
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    // anti-horário: a parte de fora fica à direita de quem anda pelo lado
    let (nx, ny) = if area_com_sinal(contorno) >= 0.0 {
        (dy, -dx)
    } else {
        (-dy, dx)
    };
    let na_planta = nx.atan2(ny).to_degrees(); // a partir do +Y, sentido horário
    (na_planta - norte_graus).rem_euclid(360.0)
}

/// Rumo do lado `i` (o setor de 45° em que a normal externa cai).
pub fn rumo_da_parede(contorno: &[Ponto], i: usize, norte_graus: f64) -> Rumo {
    Rumo::do_azimute(azimute_da_parede(contorno, i, norte_graus))
}

/// O contorno se cruza (dois lados não vizinhos se tocam)?
pub fn contorno_se_cruza(c: &[Ponto]) -> bool {
    let n = c.len();
    if n < 4 {
        return false;
    }
    for i in 0..n {
        for j in (i + 1)..n {
            // lados vizinhos dividem um ponto: não contam
            if j == i + 1 || (i == 0 && j == n - 1) {
                continue;
            }
            if segmentos_cruzam(c[i], c[(i + 1) % n], c[j], c[(j + 1) % n]) {
                return true;
            }
        }
    }
    false
}

fn segmentos_cruzam(p1: Ponto, p2: Ponto, p3: Ponto, p4: Ponto) -> bool {
    let d = |a: Ponto, b: Ponto, c: Ponto| (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
    let (d1, d2) = (d(p3, p4, p1), d(p3, p4, p2));
    let (d3, d4) = (d(p1, p2, p3), d(p1, p2, p4));
    ((d1 > TOL && d2 < -TOL) || (d1 < -TOL && d2 > TOL))
        && ((d3 > TOL && d4 < -TOL) || (d3 < -TOL && d4 > TOL))
}

/// Uma parede já medida.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
pub struct ParedeLevantada {
    /// Índice da parede no ambiente.
    pub indice: u32,
    /// Externa, interna ou sem troca de calor.
    pub tipo: TipoParede,
    /// Comprimento (m).
    pub comprimento_m: f64,
    /// Rumo da fachada (só para externas).
    pub rumo: Option<Rumo>,
    /// Azimute da normal externa (graus a partir do norte).
    pub azimute: f64,
    /// Área bruta: comprimento × pé-direito (m²).
    pub area_bruta_m2: f64,
    /// Janelas (m²).
    pub area_vidro_m2: f64,
    /// Portas (m²).
    pub area_porta_m2: f64,
    /// Alvenaria que sobra (m²).
    pub area_alvenaria_m2: f64,
    /// U usado na alvenaria.
    pub u: f64,
}

/// Uma direção de fachada somada.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
pub struct Fachada {
    /// Rumo.
    pub rumo: Rumo,
    /// Alvenaria (m²).
    pub alvenaria_m2: f64,
    /// U médio da alvenaria, ponderado pela área.
    pub u_alvenaria: f64,
    /// Vidro (m²).
    pub vidro_m2: f64,
}

/// O que a geometria entrega para a carga térmica.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
pub struct Levantamento {
    /// Área de piso (m²).
    pub area_piso_m2: f64,
    /// Perímetro (m).
    pub perimetro_m: f64,
    /// Volume (m³).
    pub volume_m3: f64,
    /// As paredes, uma a uma (vazio quando o ambiente usa áreas manuais).
    pub paredes: Vec<ParedeLevantada>,
    /// As oito fachadas, na ordem das tabelas (as sem área também aparecem, com zero).
    pub fachadas: Vec<Fachada>,
    /// Alvenaria das paredes internas com troca de calor (m²).
    pub interna_alvenaria_m2: f64,
    /// U médio dessas paredes.
    pub u_interna: f64,
    /// Vidro em paredes internas (m²).
    pub interna_vidro_m2: f64,
    /// Portas (m²), externas e internas.
    pub portas_m2: f64,
    /// Avisos do levantamento (o cálculo continua).
    pub alertas: Vec<String>,
}

/// Mede o ambiente: pelo contorno, se houver; senão, pelas áreas digitadas.
pub fn levantar(amb: &Ambiente, materiais: &Materiais, norte_graus: f64) -> Levantamento {
    if amb.tem_contorno() {
        levantar_contorno(amb, materiais, norte_graus)
    } else {
        levantar_manual(amb, materiais)
    }
}

fn fachadas_vazias(u: f64) -> Vec<Fachada> {
    Rumo::TODOS
        .iter()
        .map(|&rumo| Fachada {
            rumo,
            alvenaria_m2: 0.0,
            u_alvenaria: u,
            vidro_m2: 0.0,
        })
        .collect()
}

fn levantar_manual(amb: &Ambiente, m: &Materiais) -> Levantamento {
    let a = &amb.areas_manuais;
    let mut fachadas = fachadas_vazias(m.u_parede_externa);
    for f in &a.fachadas {
        if let Some(d) = fachadas.iter_mut().find(|d| d.rumo == f.rumo) {
            d.alvenaria_m2 += f.alvenaria_m2.max(0.0);
            d.vidro_m2 += f.vidro_m2.max(0.0);
        }
    }
    Levantamento {
        area_piso_m2: a.area_piso_m2.max(0.0),
        perimetro_m: 0.0,
        volume_m3: a.area_piso_m2.max(0.0) * amb.pe_direito_m,
        paredes: Vec::new(),
        fachadas,
        interna_alvenaria_m2: a.parede_interna_m2.max(0.0),
        u_interna: m.u_parede_interna,
        interna_vidro_m2: a.vidro_interno_m2.max(0.0),
        portas_m2: a.portas_m2.max(0.0),
        alertas: Vec::new(),
    }
}

/// Mede uma parede do contorno: área bruta, aberturas e o que sobra de alvenaria.
fn medir_parede(
    amb: &Ambiente,
    m: &Materiais,
    i: usize,
    norte: f64,
    alertas: &mut Vec<String>,
) -> ParedeLevantada {
    let parede = amb.paredes.get(i).cloned().unwrap_or_default();
    let comp = comprimento(&amb.contorno, i);
    let azimute = azimute_da_parede(&amb.contorno, i, norte);
    let bruta = comp * amb.pe_direito_m;
    let (mut vidro, mut porta) = (0.0, 0.0);
    for ab in amb.aberturas.iter().filter(|a| a.parede as usize == i) {
        if ab.posicao_m < -TOL || ab.posicao_m + ab.largura_m > comp + 1e-3 {
            alertas.push(format!(
                "{}: a abertura {} passa do fim da parede {} ({:.2} m)",
                amb.nome,
                ab.id,
                i + 1,
                comp
            ));
        }
        if ab.altura_m + ab.peitoril_m > amb.pe_direito_m + 1e-3 {
            alertas.push(format!(
                "{}: a abertura {} é mais alta que o pé-direito ({:.2} m)",
                amb.nome, ab.id, amb.pe_direito_m
            ));
        }
        match ab.tipo {
            TipoAbertura::Janela => vidro += ab.area_m2(),
            TipoAbertura::Porta => porta += ab.area_m2(),
        }
    }
    if vidro + porta > bruta + 1e-6 {
        alertas.push(format!(
            "{}: as aberturas da parede {} passam da área dela",
            amb.nome,
            i + 1
        ));
    }
    let padrao = match parede.tipo {
        TipoParede::Externa => m.u_parede_externa,
        _ => m.u_parede_interna,
    };
    ParedeLevantada {
        indice: i as u32,
        tipo: parede.tipo,
        comprimento_m: comp,
        rumo: (parede.tipo == TipoParede::Externa).then(|| Rumo::do_azimute(azimute)),
        azimute,
        area_bruta_m2: bruta,
        area_vidro_m2: vidro,
        area_porta_m2: porta,
        area_alvenaria_m2: (bruta - vidro - porta).max(0.0),
        u: parede.u.unwrap_or(padrao),
    }
}

fn levantar_contorno(amb: &Ambiente, m: &Materiais, norte: f64) -> Levantamento {
    let c = &amb.contorno;
    let mut alertas = Vec::new();
    if contorno_se_cruza(c) {
        alertas.push(format!(
            "{}: o contorno se cruza; confira os cantos",
            amb.nome
        ));
    }
    let paredes: Vec<ParedeLevantada> = (0..c.len())
        .map(|i| medir_parede(amb, m, i, norte, &mut alertas))
        .collect();
    let mut fachadas = fachadas_vazias(m.u_parede_externa);
    let (mut ua_ext, mut ua_int) = (vec![0.0; 8], 0.0);
    let (mut int_alv, mut int_vid, mut portas) = (0.0, 0.0, 0.0);
    for p in &paredes {
        match (p.tipo, p.rumo) {
            (TipoParede::Externa, Some(r)) => {
                let k = Rumo::TODOS.iter().position(|&x| x == r).unwrap_or(0);
                fachadas[k].alvenaria_m2 += p.area_alvenaria_m2;
                fachadas[k].vidro_m2 += p.area_vidro_m2;
                ua_ext[k] += p.area_alvenaria_m2 * p.u;
                portas += p.area_porta_m2;
            }
            (TipoParede::Interna, _) => {
                int_alv += p.area_alvenaria_m2;
                int_vid += p.area_vidro_m2;
                ua_int += p.area_alvenaria_m2 * p.u;
                portas += p.area_porta_m2;
            }
            _ => {}
        }
    }
    for (k, f) in fachadas.iter_mut().enumerate() {
        if f.alvenaria_m2 > TOL {
            f.u_alvenaria = ua_ext[k] / f.alvenaria_m2;
        }
    }
    let area_piso = area(c);
    Levantamento {
        area_piso_m2: area_piso,
        perimetro_m: paredes.iter().map(|p| p.comprimento_m).sum(),
        volume_m3: area_piso * amb.pe_direito_m,
        paredes,
        fachadas,
        interna_alvenaria_m2: int_alv,
        u_interna: if int_alv > TOL {
            ua_int / int_alv
        } else {
            m.u_parede_interna
        },
        interna_vidro_m2: int_vid,
        portas_m2: portas,
        alertas,
    }
}

#[cfg(test)]
mod testes;
