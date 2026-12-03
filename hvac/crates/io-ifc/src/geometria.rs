//! Geometria do IFC: posicionamentos (IfcLocalPlacement em cadeia), perfis 2D e sólidos (extrusão
//! e brep facetado), levados para coordenadas do mundo.

use crate::step::{Entidade, Valor};
use std::collections::HashMap;

/// Vetor 3D.
pub type V = [f64; 3];

/// Transformação afim: eixos x, y, z e origem.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Matriz {
    x: V,
    y: V,
    z: V,
    o: V,
}

impl Matriz {
    /// Identidade.
    pub const ID: Matriz = Matriz {
        x: [1.0, 0.0, 0.0],
        y: [0.0, 1.0, 0.0],
        z: [0.0, 0.0, 1.0],
        o: [0.0; 3],
    };

    /// Aplica num ponto.
    pub fn p(&self, v: V) -> V {
        let d = self.d(v);
        [self.o[0] + d[0], self.o[1] + d[1], self.o[2] + d[2]]
    }

    /// Aplica numa direção (sem a origem).
    fn d(&self, v: V) -> V {
        std::array::from_fn(|k| self.x[k] * v[0] + self.y[k] * v[1] + self.z[k] * v[2])
    }

    /// `self` depois de `dentro` (dentro é o filho).
    pub fn compor(&self, dentro: &Matriz) -> Matriz {
        Matriz {
            x: self.d(dentro.x),
            y: self.d(dentro.y),
            z: self.d(dentro.z),
            o: self.p(dentro.o),
        }
    }
}

fn norm(v: V) -> V {
    let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-12);
    [v[0] / n, v[1] / n, v[2] / n]
}

fn cruz(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// O modelo lido, com acesso às entidades.
pub struct Modelo<'a> {
    /// Todas as entidades.
    pub e: &'a HashMap<u64, Entidade>,
}

impl Modelo<'_> {
    /// A entidade de uma referência.
    pub fn get(&self, v: &Valor) -> Option<&Entidade> {
        v.r().and_then(|r| self.e.get(&r))
    }

    /// Coordenadas de um IfcCartesianPoint / IfcDirection (2D vira z = 0).
    fn vetor(&self, v: &Valor) -> Option<V> {
        let e = self.get(v)?;
        let c: Vec<f64> = e
            .args
            .first()?
            .lista()
            .iter()
            .filter_map(Valor::n)
            .collect();
        Some([
            c.first().copied().unwrap_or(0.0),
            c.get(1).copied().unwrap_or(0.0),
            c.get(2).copied().unwrap_or(0.0),
        ])
    }

    /// IfcAxis2Placement3D ou 2D → matriz.
    pub fn eixos(&self, v: &Valor) -> Matriz {
        let Some(e) = self.get(v) else {
            return Matriz::ID;
        };
        let o = e
            .args
            .first()
            .and_then(|a| self.vetor(a))
            .unwrap_or([0.0; 3]);
        let (z, x) = if e.tipo == "IFCAXIS2PLACEMENT2D" {
            (
                [0.0, 0.0, 1.0],
                e.args
                    .get(1)
                    .and_then(|a| self.vetor(a))
                    .unwrap_or([1.0, 0.0, 0.0]),
            )
        } else {
            (
                e.args
                    .get(1)
                    .and_then(|a| self.vetor(a))
                    .unwrap_or([0.0, 0.0, 1.0]),
                e.args
                    .get(2)
                    .and_then(|a| self.vetor(a))
                    .unwrap_or([1.0, 0.0, 0.0]),
            )
        };
        let z = norm(z);
        // x ortogonalizado contra z
        let d = x[0] * z[0] + x[1] * z[1] + x[2] * z[2];
        let x = norm([x[0] - d * z[0], x[1] - d * z[1], x[2] - d * z[2]]);
        Matriz {
            x,
            y: cruz(z, x),
            z,
            o,
        }
    }

    /// IfcLocalPlacement em cadeia até a raiz.
    pub fn posicao(&self, v: &Valor, profundidade: u32) -> Matriz {
        let Some(e) = self.get(v) else {
            return Matriz::ID;
        };
        if e.tipo != "IFCLOCALPLACEMENT" || profundidade > 32 {
            return Matriz::ID;
        }
        let pai = e
            .args
            .first()
            .map_or(Matriz::ID, |p| self.posicao(p, profundidade + 1));
        let local = e.args.get(1).map_or(Matriz::ID, |a| self.eixos(a));
        pai.compor(&local)
    }

    /// Pontos de uma curva fechada (IfcPolyline ou IfcIndexedPolyCurve), em 2D.
    fn curva(&self, v: &Valor) -> Vec<V> {
        let Some(e) = self.get(v) else {
            return Vec::new();
        };
        match e.tipo.as_str() {
            "IFCPOLYLINE" => e.args.first().map_or(Vec::new(), |l| {
                l.lista().iter().filter_map(|p| self.vetor(p)).collect()
            }),
            "IFCINDEXEDPOLYCURVE" => {
                let Some(lista) = e.args.first().and_then(|a| self.get(a)) else {
                    return Vec::new();
                };
                lista.args.first().map_or(Vec::new(), |l| {
                    l.lista()
                        .iter()
                        .map(|p| {
                            let c: Vec<f64> = p.lista().iter().filter_map(Valor::n).collect();
                            [
                                c.first().copied().unwrap_or(0.0),
                                c.get(1).copied().unwrap_or(0.0),
                                0.0,
                            ]
                        })
                        .collect()
                })
            }
            _ => Vec::new(),
        }
    }

    /// Contorno 2D de um perfil (arbitrário ou retangular), no sistema do perfil.
    pub fn perfil(&self, v: &Valor) -> Vec<V> {
        let Some(e) = self.get(v) else {
            return Vec::new();
        };
        match e.tipo.as_str() {
            "IFCARBITRARYCLOSEDPROFILEDEF" | "IFCARBITRARYPROFILEDEFWITHVOIDS" => {
                e.args.get(2).map_or(Vec::new(), |c| self.curva(c))
            }
            "IFCRECTANGLEPROFILEDEF" => {
                let m = e.args.get(2).map_or(Matriz::ID, |a| self.eixos(a));
                let (w, h) = (
                    e.args.get(3).and_then(Valor::n).unwrap_or(0.0) / 2.0,
                    e.args.get(4).and_then(Valor::n).unwrap_or(0.0) / 2.0,
                );
                [[-w, -h, 0.0], [w, -h, 0.0], [w, h, 0.0], [-w, h, 0.0]]
                    .into_iter()
                    .map(|p| m.p(p))
                    .collect()
            }
            _ => Vec::new(),
        }
    }

    /// Um sólido (extrusão ou brep facetado) → contorno da base (mundo do objeto) e altura.
    pub fn solido(&self, v: &Valor) -> Option<(Vec<V>, f64)> {
        let e = self.get(v)?;
        match e.tipo.as_str() {
            "IFCEXTRUDEDAREASOLID" => {
                let pos = e.args.get(1).map_or(Matriz::ID, |a| self.eixos(a));
                let dir = e
                    .args
                    .get(2)
                    .and_then(|a| self.vetor(a))
                    .unwrap_or([0.0, 0.0, 1.0]);
                let prof = e.args.get(3).and_then(Valor::n).unwrap_or(0.0);
                let pts: Vec<V> = self
                    .perfil(&e.args[0])
                    .into_iter()
                    .map(|p| pos.p(p))
                    .collect();
                let altura = prof * pos.d(norm(dir))[2].abs();
                (pts.len() >= 3).then_some((pts, altura))
            }
            "IFCFACETEDBREP" => self.brep(e.args.first()?),
            _ => None,
        }
    }

    /// Brep facetado: as arestas das faces do piso que não são compartilhadas formam o contorno.
    fn brep(&self, casca: &Valor) -> Option<(Vec<V>, f64)> {
        let faces = self.get(casca)?.args.first()?.lista();
        let mut poligonos: Vec<Vec<V>> = Vec::new();
        for f in faces {
            for b in self
                .get(f)
                .and_then(|x| x.args.first())
                .map_or(&[][..], |l| l.lista())
            {
                let Some(laco) = self
                    .get(b)
                    .and_then(|x| x.args.first())
                    .and_then(|l| self.get(l))
                else {
                    continue;
                };
                poligonos.push(laco.args.first().map_or(Vec::new(), |l| {
                    l.lista().iter().filter_map(|p| self.vetor(p)).collect()
                }));
            }
        }
        let zs = poligonos.iter().flatten().map(|p| p[2]);
        let (zmin, zmax) = zs.fold((f64::MAX, f64::MIN), |(a, b), z| (a.min(z), b.max(z)));
        let tol = 1e-6 * (zmax - zmin).abs().max(1.0);
        // arestas das faces do piso; a aresta interna aparece duas vezes e sai
        let mut arestas: Vec<(V, V)> = Vec::new();
        for pg in poligonos
            .iter()
            .filter(|pg| pg.iter().all(|p| (p[2] - zmin).abs() <= tol))
        {
            for i in 0..pg.len() {
                let (a, b) = (pg[i], pg[(i + 1) % pg.len()]);
                let igual = |p: V, q: V| (p[0] - q[0]).abs() < 1e-6 && (p[1] - q[1]).abs() < 1e-6;
                if let Some(k) = arestas
                    .iter()
                    .position(|(c, d)| igual(*c, b) && igual(*d, a))
                {
                    arestas.swap_remove(k);
                } else {
                    arestas.push((a, b));
                }
            }
        }
        encadear(arestas).map(|c| (c, zmax - zmin))
    }
}

/// Liga as arestas soltas num laço (começando pela primeira).
fn encadear(mut arestas: Vec<(V, V)>) -> Option<Vec<V>> {
    let (inicio, mut atual) = arestas.pop()?;
    let mut laco = vec![inicio];
    while let Some(k) = arestas
        .iter()
        .position(|(a, _)| (a[0] - atual[0]).abs() < 1e-6 && (a[1] - atual[1]).abs() < 1e-6)
    {
        laco.push(atual);
        atual = arestas.swap_remove(k).1;
    }
    (laco.len() >= 3).then_some(laco)
}
