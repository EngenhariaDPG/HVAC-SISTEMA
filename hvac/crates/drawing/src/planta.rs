//! A planta de climatização: tudo o que está em metros no projeto, levado para o papel na escala.

use crate::folha::Area;
use crate::{Alinhamento, Desenho, P};
use hvac_calc::ResultadoProjeto;
use hvac_model::{FormaDuto, Ponto, Projeto};

/// Escalas usuais (1:N), da maior para a menor.
const ESCALAS: [f64; 11] = [
    20.0, 25.0, 50.0, 75.0, 100.0, 125.0, 150.0, 200.0, 250.0, 500.0, 1000.0,
];

/// Do mundo (m) ao papel (mm).
struct Escala {
    k: f64,
    origem_mundo: (f64, f64),
    origem_papel: P,
}

impl Escala {
    fn p(&self, x: f64, y: f64) -> P {
        (
            self.origem_papel.0 + (x - self.origem_mundo.0) * self.k,
            self.origem_papel.1 + (y - self.origem_mundo.1) * self.k,
        )
    }

    fn pt(&self, q: &Ponto) -> P {
        self.p(q.x, q.y)
    }
}

/// Todos os pontos que a planta mostra (para enquadrar).
fn pontos(p: &Projeto) -> Vec<(f64, f64)> {
    let mut v: Vec<(f64, f64)> = Vec::new();
    for a in &p.ambientes {
        v.extend(a.contorno.iter().map(|q| (q.x, q.y)));
        v.extend(a.frigorigena.percurso.iter().map(|q| (q.x, q.y)));
    }
    for r in &p.redes {
        for t in &r.trechos {
            v.extend(t.percurso.iter().map(|q| (q.x, q.y)));
        }
    }
    if v.is_empty() {
        // sem ambientes desenhados, a planta de fundo dá o enquadramento
        if let Some(pl) = &p.planta {
            v.extend(pl.linhas.iter().flat_map(|l| [(l[0], l[1]), (l[2], l[3])]));
        }
    }
    v
}

/// Centro de área de um contorno.
fn centroide(c: &[Ponto]) -> (f64, f64) {
    let (mut a, mut cx, mut cy) = (0.0, 0.0, 0.0);
    for i in 0..c.len() {
        let (p, q) = (c[i], c[(i + 1) % c.len()]);
        let f = p.x * q.y - q.x * p.y;
        a += f;
        cx += (p.x + q.x) * f;
        cy += (p.y + q.y) * f;
    }
    if a.abs() < 1e-12 {
        let n = c.len().max(1) as f64;
        return (
            c.iter().map(|p| p.x).sum::<f64>() / n,
            c.iter().map(|p| p.y).sum::<f64>() / n,
        );
    }
    (cx / (3.0 * a), cy / (3.0 * a))
}

/// Escolhe a escala e monta a transformação. Devolve `None` sem nada para desenhar.
fn enquadrar(d: &mut Desenho, p: &Projeto, area: Area) -> Option<(Escala, f64)> {
    let v = pontos(p);
    if v.is_empty() {
        d.alertas
            .push("Nada para desenhar: desenhe os ambientes na planta".into());
        return None;
    }
    let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for (x, y) in &v {
        (x0, y0, x1, y1) = (x0.min(*x), y0.min(*y), x1.max(*x), y1.max(*y));
    }
    let (lw, lh) = (area.2 - area.0, area.3 - area.1);
    let cabe = |e: f64| (x1 - x0) * 1000.0 / e <= lw && (y1 - y0) * 1000.0 / e <= lh;
    let esc = if p.folhas.escala > 0.0 {
        if !cabe(p.folhas.escala) {
            d.alertas.push(format!(
                "A planta não cabe na folha {} em 1:{}",
                p.folhas.formato.nome(),
                p.folhas.escala
            ));
        }
        p.folhas.escala
    } else {
        *ESCALAS.iter().find(|e| cabe(**e)).unwrap_or(&1000.0)
    };
    let k = 1000.0 / esc;
    // centraliza o desenho na área livre
    let origem_papel = (
        area.0 + (lw - (x1 - x0) * k) / 2.0,
        area.1 + (lh - (y1 - y0) * k) / 2.0,
    );
    Some((
        Escala {
            k,
            origem_mundo: (x0, y0),
            origem_papel,
        },
        esc,
    ))
}

/// Desenha a planta na área e devolve a escala usada (0 = nada desenhado).
pub fn desenhar(d: &mut Desenho, p: &Projeto, r: &ResultadoProjeto, area: Area) -> f64 {
    let Some((e, esc)) = enquadrar(d, p, area) else {
        return 0.0;
    };
    fundo(d, p, &e);
    ambientes(d, p, r, &e);
    dutos(d, p, r, &e);
    for a in &p.ambientes {
        if a.frigorigena.percurso.len() >= 2 {
            d.poli(
                "frigorigena",
                a.frigorigena.percurso.iter().map(|q| e.pt(q)).collect(),
                false,
                true,
            );
        }
    }
    norte(d, p.norte_graus, (area.2 - 15.0, area.3 - 18.0));
    esc
}

/// A arquitetura de fundo (só as camadas visíveis e o que cai dentro da folha).
fn fundo(d: &mut Desenho, p: &Projeto, e: &Escala) {
    let Some(pl) = &p.planta else { return };
    for (i, l) in pl.linhas.iter().enumerate() {
        if pl
            .camadas
            .get(i)
            .is_some_and(|c| pl.camadas_ocultas.contains(c))
        {
            continue;
        }
        let (a, b) = (e.p(l[0], l[1]), e.p(l[2], l[3]));
        if [a.0, a.1, b.0, b.1]
            .iter()
            .all(|v| (0.0..=d.largura.max(d.altura)).contains(v))
        {
            d.linha("fundo", a, b);
        }
    }
}

/// Contornos, nomes, área e carga de cada ambiente.
fn ambientes(d: &mut Desenho, p: &Projeto, r: &ResultadoProjeto, e: &Escala) {
    for (a, ra) in p.ambientes.iter().zip(&r.ambientes) {
        if a.contorno.len() < 3 {
            continue;
        }
        d.poli(
            "ambiente",
            a.contorno.iter().map(|q| e.pt(q)).collect(),
            true,
            false,
        );
        let c = centroide(&a.contorno);
        let m = e.p(c.0, c.1);
        d.texto(
            "texto",
            (m.0, m.1 + 1.5),
            2.5,
            a.nome.to_uppercase(),
            Alinhamento::Centro,
        );
        let carga = ra.carga.as_ref().map_or(String::new(), |c| {
            format!(" · {:.2} TR", c.pico.tr).replace('.', ",")
        });
        let area = format!("{:.2} m²{carga}", ra.levantamento.area_piso_m2).replace('.', ",");
        d.texto("texto", (m.0, m.1 - 2.5), 2.0, area, Alinhamento::Centro);
    }
}

/// Desloca um segmento para o lado (perpendicular) em `o` metros.
fn deslocar(a: &Ponto, b: &Ponto, o: f64) -> (Ponto, Ponto) {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let l = (dx * dx + dy * dy).sqrt().max(1e-9);
    let (nx, ny) = (-dy / l * o, dx / l * o);
    (
        Ponto {
            x: a.x + nx,
            y: a.y + ny,
        },
        Ponto {
            x: b.x + nx,
            y: b.y + ny,
        },
    )
}

/// Dutos em linha dupla na largura real, com a seção e a vazão escritas; terminais.
fn dutos(d: &mut Desenho, p: &Projeto, r: &ResultadoProjeto, e: &Escala) {
    for (rede, rr) in p.redes.iter().zip(&r.redes) {
        for (t, rt) in rede.trechos.iter().zip(&rr.trechos) {
            if t.percurso.len() < 2 {
                continue;
            }
            let meia = rt.largura_cm / 200.0;
            for w in t.percurso.windows(2) {
                for lado in [-meia, meia] {
                    let (a, b) = deslocar(&w[0], &w[1], lado);
                    d.linha("duto", e.pt(&a), e.pt(&b));
                }
            }
            let i = (t.percurso.len() - 1) / 2;
            let m = e.p(
                (t.percurso[i].x + t.percurso[i + 1].x) / 2.0,
                (t.percurso[i].y + t.percurso[i + 1].y) / 2.0,
            );
            let secao = match t.forma {
                FormaDuto::Circular => format!("Ø{:.0}", rt.largura_cm),
                FormaDuto::Retangular => format!("{:.0}x{:.0}", rt.largura_cm, rt.altura_cm),
            };
            d.texto(
                "texto",
                (m.0, m.1 + meia * e.k + 1.5),
                2.0,
                format!("{secao} · {:.0} m³/h", rt.vazao_m3h),
                Alinhamento::Centro,
            );
            let fim = t.percurso[t.percurso.len() - 1];
            for term in &t.terminais {
                let c = e.pt(term.posicao.as_ref().unwrap_or(&fim));
                let s = 0.25 * e.k;
                d.retangulo("terminal", (c.0 - s, c.1 - s), (c.0 + s, c.1 + s));
                d.linha("terminal", (c.0 - s, c.1 - s), (c.0 + s, c.1 + s));
                d.linha("terminal", (c.0 - s, c.1 + s), (c.0 + s, c.1 - s));
            }
        }
    }
}

/// A seta do norte, girada pelo ângulo do projeto.
fn norte(d: &mut Desenho, graus: f64, c: P) {
    let a = -graus.to_radians();
    let gira = |x: f64, y: f64| {
        (
            c.0 + x * a.cos() - y * a.sin(),
            c.1 + x * a.sin() + y * a.cos(),
        )
    };
    d.circulo("folha", c, 9.0);
    d.poli(
        "folha",
        vec![
            gira(0.0, 8.0),
            gira(3.0, -5.0),
            gira(0.0, -2.0),
            gira(-3.0, -5.0),
        ],
        true,
        false,
    );
    let n = gira(0.0, 12.5);
    d.texto("folha", (n.0, n.1 - 1.2), 3.0, "N", Alinhamento::Centro);
}

/// Quadro de cargas e notas gerais, de cima para baixo na área dada.
pub fn quadro_e_notas(d: &mut Desenho, p: &Projeto, r: &ResultadoProjeto, area: Area) {
    let (x0, y_min, x1, mut y) = area;
    let linha = 4.5;
    if p.folhas.quadro_de_cargas && !r.ambientes.is_empty() {
        d.texto(
            "texto",
            (x0, y - 4.0),
            3.0,
            "QUADRO DE CARGAS",
            Alinhamento::Esquerda,
        );
        y -= 7.0;
        let cols = [x0, x0 + 80.0, x0 + 100.0, x0 + 120.0, x0 + 150.0, x1];
        let cab = ["Ambiente", "m²", "TR", "Insufl. m³/h", "Ar ext. m³/h"];
        let escrever = |d: &mut Desenho, y: f64, vals: [String; 5]| {
            for (i, v) in vals.into_iter().enumerate() {
                let (al, x) = if i == 0 {
                    (Alinhamento::Esquerda, cols[0] + 1.0)
                } else {
                    (Alinhamento::Direita, cols[i + 1] - 1.0)
                };
                d.texto("texto", (x, y + 1.3), 2.0, v, al);
            }
            d.linha("folha", (x0, y), (x1, y));
        };
        escrever(d, y - linha, cab.map(String::from));
        y -= linha;
        let n_max = (((y - y_min) / linha) as usize).saturating_sub(6);
        for ra in r.ambientes.iter().take(n_max) {
            y -= linha;
            let c = ra.carga.as_ref();
            let br = |v: f64, k: usize| format!("{v:.k$}").replace('.', ",");
            let nome: String = if ra.nome.chars().count() > 38 {
                ra.nome.chars().take(37).chain(['…']).collect()
            } else {
                ra.nome.clone()
            };
            escrever(
                d,
                y,
                [
                    nome,
                    br(ra.levantamento.area_piso_m2, 2),
                    c.map_or("—".into(), |c| br(c.pico.tr, 2)),
                    c.map_or("—".into(), |c| br(c.pico.insuflamento_max_m3h, 0)),
                    br(ra.ar.adotado_m3h, 0),
                ],
            );
        }
        if r.ambientes.len() > n_max {
            d.alertas.push(format!(
                "O quadro de cargas mostra {n_max} de {} ambientes (falta espaço na folha)",
                r.ambientes.len()
            ));
        }
        y -= linha;
        let total = format!(
            "Simultâneo: {:.2} TR às {} h",
            r.simultaneo.tr, r.simultaneo.hora
        )
        .replace('.', ",");
        d.texto(
            "texto",
            (x0 + 1.0, y + 1.3),
            2.2,
            total,
            Alinhamento::Esquerda,
        );
        y -= 8.0;
    }
    notas(d, p, x0, y, y_min);
}

/// As notas gerais, de `y` para baixo até `y_min`.
fn notas(d: &mut Desenho, p: &Projeto, x0: f64, mut y: f64, y_min: f64) {
    if !p.folhas.notas.is_empty() && y - y_min > 12.0 {
        d.texto("texto", (x0, y), 3.0, "NOTAS", Alinhamento::Esquerda);
        for (i, n) in p.folhas.notas.iter().enumerate() {
            y -= 5.0;
            if y < y_min {
                break;
            }
            d.texto(
                "texto",
                (x0, y),
                2.0,
                format!("{}. {n}", i + 1),
                Alinhamento::Esquerda,
            );
        }
    }
}
