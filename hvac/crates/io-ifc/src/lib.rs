//! Leitura de IFC (BIM: Revit, ArchiCAD…) para o Eng HVAC.
//!
//! O que entra:
//! - cada **IfcSpace** vira um ambiente: nome (o "LongName" quando houver, como o Revit grava o nome
//!   do ambiente), contorno da base em metros, altura (pé-direito) e o pavimento a que pertence;
//! - as **paredes** (IfcWall, IfcWallStandardCase) viram linhas da planta de fundo.
//!
//! A geometria lida é a extrusão de perfil (o caso comum dos espaços e paredes exportados) e o brep
//! facetado (o contorno sai das arestas do piso). Espaço com outra geometria vira um alerta. Portas e
//! janelas continuam desenhadas à mão (com a altura digitada), como no DXF.

mod geometria;
pub mod step;

use geometria::{Matriz, Modelo};
use hvac_model::Ponto;
use std::collections::HashMap;
use step::Valor;

/// Erros da leitura.
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum ErroIfc {
    /// Não é um arquivo IFC em texto (STEP).
    #[error("O arquivo não é um IFC em texto (ISO 10303-21). Exporte do Revit como IFC (não IFCZIP nem IFCXML)")]
    NaoIfc,
}

/// Um espaço lido.
#[derive(Debug, Clone, PartialEq)]
pub struct EspacoIfc {
    /// Nome do ambiente.
    pub nome: String,
    /// Número ou código do espaço (o "Name" do IFC).
    pub numero: String,
    /// Pavimento.
    pub pavimento: String,
    /// Contorno da base (m).
    pub contorno: Vec<Ponto>,
    /// Altura (m).
    pub altura_m: f64,
}

/// O que se lê de um IFC.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ModeloIfc {
    /// Espaços.
    pub espacos: Vec<EspacoIfc>,
    /// Pavimentos, na ordem da elevação.
    pub pavimentos: Vec<String>,
    /// Linhas das paredes por pavimento: `[x1, y1, x2, y2]` (m) e o pavimento.
    pub paredes: Vec<([f64; 4], String)>,
    /// Avisos.
    pub alertas: Vec<String>,
}

/// Fator da unidade de comprimento do arquivo para metro.
fn fator_metro(e: &HashMap<u64, step::Entidade>) -> f64 {
    for x in e.values() {
        let tipo = |i: usize| x.args.get(i);
        if x.tipo == "IFCSIUNIT" && tipo(1) == Some(&Valor::Enum("LENGTHUNIT".into())) {
            return match tipo(2) {
                Some(Valor::Enum(p)) if p == "MILLI" => 0.001,
                Some(Valor::Enum(p)) if p == "CENTI" => 0.01,
                _ => 1.0,
            };
        }
        if x.tipo == "IFCCONVERSIONBASEDUNIT" && tipo(1) == Some(&Valor::Enum("LENGTHUNIT".into()))
        {
            if let Some(n) = tipo(2).and_then(Valor::t) {
                if n.to_uppercase().contains("FOOT") {
                    return 0.3048;
                }
                if n.to_uppercase().contains("INCH") {
                    return 0.0254;
                }
            }
        }
    }
    1.0
}

/// Pavimento de cada objeto (pelas relações de agregação e de contenção) e a elevação dos pavimentos.
fn pavimentos(e: &HashMap<u64, step::Entidade>) -> (HashMap<u64, String>, Vec<(String, f64)>) {
    let mut de = HashMap::new();
    let mut lista = Vec::new();
    for x in e.values() {
        let (pai, filhos) = match x.tipo.as_str() {
            "IFCRELAGGREGATES" => (x.args.get(4), x.args.get(5)),
            "IFCRELCONTAINEDINSPATIALSTRUCTURE" => (x.args.get(5), x.args.get(4)),
            _ => continue,
        };
        let Some(p) = pai
            .and_then(Valor::r)
            .and_then(|r| e.get(&r))
            .filter(|p| p.tipo == "IFCBUILDINGSTOREY")
        else {
            continue;
        };
        let nome = p
            .args
            .get(2)
            .and_then(Valor::t)
            .unwrap_or("Pavimento")
            .to_string();
        for f in filhos.map_or(&[][..], |l| l.lista()) {
            if let Some(r) = f.r() {
                de.insert(r, nome.clone());
            }
        }
    }
    for x in e.values().filter(|x| x.tipo == "IFCBUILDINGSTOREY") {
        let nome = x
            .args
            .get(2)
            .and_then(Valor::t)
            .unwrap_or("Pavimento")
            .to_string();
        lista.push((nome, x.args.get(9).and_then(Valor::n).unwrap_or(0.0)));
    }
    lista.sort_by(|a, b| a.1.total_cmp(&b.1));
    (de, lista)
}

/// Contorno e altura de um produto (espaço ou parede), em metros.
fn forma(m: &Modelo, x: &step::Entidade, k: f64) -> Option<(Vec<Ponto>, f64)> {
    let pos: Matriz = x.args.get(5).map_or(Matriz::ID, |p| m.posicao(p, 0));
    let rep = m.get(x.args.get(6)?)?;
    for r in rep.args.get(2)?.lista() {
        let Some(sr) = m.get(r) else { continue };
        for item in sr.args.get(3).map_or(&[][..], |l| l.lista()) {
            if let Some((pts, h)) = m.solido(item) {
                let c = pts
                    .into_iter()
                    .map(|p| pos.p(p))
                    .map(|p| Ponto {
                        x: p[0] * k,
                        y: p[1] * k,
                    })
                    .collect();
                return Some((c, h * k));
            }
        }
    }
    None
}

/// Sugere quais lados de cada espaço são paredes externas: o lado sem outro espaço do mesmo
/// pavimento encostado (lado paralelo a até `espessura` metros e que se sobrepõe) dá para fora.
/// É sugestão: o usuário confere e troca na planta.
pub fn sugerir_externas(espacos: &[EspacoIfc], espessura: f64) -> Vec<Vec<bool>> {
    let lados = |c: &[Ponto]| {
        (0..c.len())
            .map(|i| (c[i], c[(i + 1) % c.len()]))
            .collect::<Vec<_>>()
    };
    espacos
        .iter()
        .enumerate()
        .map(|(i, e)| {
            lados(&e.contorno)
                .into_iter()
                .map(|(a, b)| {
                    !espacos.iter().enumerate().any(|(j, o)| {
                        j != i
                            && o.pavimento == e.pavimento
                            && lados(&o.contorno)
                                .into_iter()
                                .any(|(c, d)| encostados((a, b), (c, d), espessura))
                    })
                })
                .collect()
        })
        .collect()
}

/// Dois lados são paralelos, a menos de `dist` um do outro e se sobrepõem ao longo do comprimento?
fn encostados((a, b): (Ponto, Ponto), (c, d): (Ponto, Ponto), dist: f64) -> bool {
    let (ux, uy) = (b.x - a.x, b.y - a.y);
    let l = (ux * ux + uy * uy).sqrt();
    if l < 1e-9 {
        return false;
    }
    let (ux, uy) = (ux / l, uy / l);
    let (vx, vy) = (d.x - c.x, d.y - c.y);
    let lv = (vx * vx + vy * vy).sqrt().max(1e-9);
    if (ux * vy - uy * vx).abs() / lv > 0.02 {
        return false; // não paralelos
    }
    let perp = |p: Ponto| ((p.x - a.x) * -uy + (p.y - a.y) * ux).abs();
    if perp(c) > dist || perp(d) > dist {
        return false;
    }
    let t = |p: Ponto| (p.x - a.x) * ux + (p.y - a.y) * uy;
    let (t0, t1) = (t(c).min(t(d)), t(c).max(t(d)));
    t1.min(l) - t0.max(0.0) > 0.1
}

/// Lê o conteúdo de um arquivo IFC.
pub fn ler(conteudo: &str) -> Result<ModeloIfc, ErroIfc> {
    if !conteudo.trim_start().starts_with("ISO-10303-21") {
        return Err(ErroIfc::NaoIfc);
    }
    let e = step::ler(conteudo);
    let k = fator_metro(&e);
    let m = Modelo { e: &e };
    let (de, lista) = pavimentos(&e);
    let mut r = ModeloIfc {
        pavimentos: lista.into_iter().map(|(n, _)| n).collect(),
        ..ModeloIfc::default()
    };
    let mut ids: Vec<&u64> = e.keys().collect();
    ids.sort();
    for id in ids {
        let x = &e[id];
        let pav = de.get(id).cloned().unwrap_or_default();
        match x.tipo.as_str() {
            "IFCSPACE" => {
                let numero = x.args.get(2).and_then(Valor::t).unwrap_or("").to_string();
                let nome = x
                    .args
                    .get(7)
                    .and_then(Valor::t)
                    .filter(|s| !s.is_empty())
                    .map_or(numero.clone(), str::to_string);
                match forma(&m, x, k) {
                    Some((contorno, altura_m)) => r.espacos.push(EspacoIfc { nome, numero, pavimento: pav, contorno, altura_m }),
                    None => r.alertas.push(format!("Espaço \"{nome}\" sem geometria de extrusão ou brep: desenhe o contorno à mão")),
                }
            }
            "IFCWALL" | "IFCWALLSTANDARDCASE" => {
                if let Some((c, _)) = forma(&m, x, k) {
                    for i in 0..c.len() {
                        let (a, b) = (c[i], c[(i + 1) % c.len()]);
                        r.paredes.push(([a.x, a.y, b.x, b.y], pav.clone()));
                    }
                }
            }
            _ => {}
        }
    }
    if r.espacos.is_empty() {
        r.alertas.push("Nenhum espaço (IfcSpace) no arquivo: no Revit, exporte com os ambientes (Rooms/Spaces)".into());
    }
    Ok(r)
}

#[cfg(test)]
mod testes;
