//! Vista 3D (isométrica) do modelo mandado ao EnergyPlus, para conferir a geometria: paredes,
//! pisos, coberturas e janelas lidos do próprio IDF gerado.
//!
//! O desenho é um SVG com as faces projetadas em isometria e pintadas da mais funda para a mais
//! perto (algoritmo do pintor), o bastante para ver se cada ambiente saiu no lugar e com as
//! janelas nas paredes certas.

/// Uma face do modelo.
#[derive(Debug, Clone, PartialEq)]
pub struct Face {
    /// "Wall", "Floor", "Roof", "Ceiling" ou "Window".
    pub tipo: String,
    /// Vértices (m).
    pub pontos: Vec<(f64, f64, f64)>,
}

/// As faces do IDF: objetos `BuildingSurface:Detailed` e `FenestrationSurface:Detailed`. Os
/// vértices são os últimos campos (n, depois x, y, z de cada um).
pub fn faces(idf: &str) -> Vec<Face> {
    idf.split(";\n")
        .filter_map(|objeto| {
            let campos: Vec<&str> = objeto.split(',').map(str::trim).collect();
            let classe = *campos.first()?;
            let tipo = match classe {
                "BuildingSurface:Detailed" => campos.get(2)?.to_string(),
                "FenestrationSurface:Detailed" => "Window".to_string(),
                _ => return None,
            };
            // acha, de trás para a frente, o campo n com 3n números depois dele
            let total = campos.len();
            let i = (1..total).rev().find(|&i| {
                campos[i]
                    .parse::<usize>()
                    .is_ok_and(|n| n >= 3 && total - i - 1 == 3 * n)
            })?;
            let nums: Vec<f64> = campos[i + 1..]
                .iter()
                .filter_map(|c| c.parse().ok())
                .collect();
            let pontos = nums.chunks(3).map(|c| (c[0], c[1], c[2])).collect();
            Some(Face { tipo, pontos })
        })
        .collect()
}

/// Projeção isométrica (x para a direita-baixo, y para a direita-cima, z para cima).
fn iso((x, y, z): (f64, f64, f64)) -> (f64, f64) {
    let (c, s) = (30f64.to_radians().cos(), 30f64.to_radians().sin());
    ((x - y) * c, -(x + y) * s - z)
}

/// Profundidade para a ordem de pintura (mais longe do observador primeiro).
fn profundidade(f: &Face) -> f64 {
    let n = f.pontos.len().max(1) as f64;
    let (sx, sy, sz) = f
        .pontos
        .iter()
        .fold((0.0, 0.0, 0.0), |a, p| (a.0 + p.0, a.1 + p.1, a.2 + p.2));
    // o observador olha de x e y negativos, de cima: quem tem x + y maior está mais longe
    (sx + sy) / n - 0.5 * sz / n
}

/// A vista em SVG (vazio quando o IDF não tem superfícies).
pub fn svg(idf: &str) -> String {
    let mut fs = faces(idf);
    if fs.is_empty() {
        return String::new();
    }
    fs.sort_by(|a, b| profundidade(b).total_cmp(&profundidade(a)));
    let todos: Vec<(f64, f64)> = fs
        .iter()
        .flat_map(|f| f.pontos.iter().map(|p| iso(*p)))
        .collect();
    let (x0, x1) = todos
        .iter()
        .fold((f64::MAX, f64::MIN), |a, p| (a.0.min(p.0), a.1.max(p.0)));
    let (y0, y1) = todos
        .iter()
        .fold((f64::MAX, f64::MIN), |a, p| (a.0.min(p.1), a.1.max(p.1)));
    let (larg, alt) = ((x1 - x0).max(1.0), (y1 - y0).max(1.0));
    let m = 0.05 * larg.max(alt);
    let mut s = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{:.2} {:.2} {:.2} {:.2}\" stroke-linejoin=\"round\">",
        x0 - m,
        y0 - m,
        larg + 2.0 * m,
        alt + 2.0 * m
    );
    let traco = larg.max(alt) / 600.0;
    for f in &fs {
        let (cor, opac) = match f.tipo.as_str() {
            "Window" => ("#5dade2", 0.85),
            "Roof" => ("#c0392b", 0.35),
            "Ceiling" => ("#bdc3c7", 0.25),
            "Floor" => ("#7f8c8d", 0.5),
            _ => ("#ecf0f1", 0.9),
        };
        let pts: Vec<String> = f
            .pontos
            .iter()
            .map(|p| iso(*p))
            .map(|(x, y)| format!("{x:.3},{y:.3}"))
            .collect();
        s.push_str(&format!(
            "<polygon points=\"{}\" fill=\"{cor}\" fill-opacity=\"{opac}\" stroke=\"#2c3e50\" stroke-width=\"{traco:.3}\"/>",
            pts.join(" ")
        ));
    }
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_paredes_e_janelas() {
        let idf = "Version,\n  24.1;\n\nBuildingSurface:Detailed,\n  Z1 Parede 1,\n  Wall,\n  C,\n  Z1,\n  ,\n  Outdoors,\n  ,\n  SunExposed,\n  WindExposed,\n  ,\n  4,\n  0.0,\n  0.0,\n  3.0,\n  0.0,\n  0.0,\n  0.0,\n  5.0,\n  0.0,\n  0.0,\n  5.0,\n  0.0,\n  3.0;\n\nFenestrationSurface:Detailed,\n  J,\n  Window,\n  V,\n  Z1 Parede 1,\n  ,\n  ,\n  ,\n  1,\n  4,\n  1,0,2,\n  1,0,1,\n  2,0,1,\n  2,0,2;\n";
        let f = faces(idf);
        assert_eq!(f.len(), 2);
        assert_eq!(f[0].tipo, "Wall");
        assert_eq!(f[0].pontos[2], (5.0, 0.0, 0.0));
        assert_eq!(f[1].tipo, "Window");
        assert!(svg(idf).contains("<polygon"));
    }
}
