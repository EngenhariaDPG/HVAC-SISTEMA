//! Contas de geometria do leitor: transformação de blocos e arcos em segmentos.

/// Ponto 2D.
pub type P = (f64, f64);

/// Transformação de um bloco inserido: escala, rotação (graus) e posição.
#[derive(Debug, Clone, Copy)]
pub struct Transformacao {
    /// Escala em x.
    pub sx: f64,
    /// Escala em y.
    pub sy: f64,
    /// Rotação em graus (anti-horária).
    pub rotacao: f64,
    /// Posição de inserção.
    pub origem: P,
    /// Ponto base do bloco (subtraído antes de escalar).
    pub base: P,
}

impl Transformacao {
    /// Aplica num ponto.
    pub fn aplicar(&self, p: P) -> P {
        let (x, y) = ((p.0 - self.base.0) * self.sx, (p.1 - self.base.1) * self.sy);
        let (s, c) = self.rotacao.to_radians().sin_cos();
        (x * c - y * s + self.origem.0, x * s + y * c + self.origem.1)
    }
}

/// Pontos de um arco de círculo (ângulos em graus, sentido anti-horário de `a0` a `a1`).
pub fn arco(centro: P, raio: f64, a0: f64, a1: f64) -> Vec<P> {
    let mut varredura = (a1 - a0).rem_euclid(360.0);
    if varredura.abs() < 1e-9 {
        varredura = 360.0;
    }
    let n = ((varredura / 10.0).ceil() as usize).max(1);
    (0..=n)
        .map(|i| {
            let a = (a0 + varredura * i as f64 / n as f64).to_radians();
            (centro.0 + raio * a.cos(), centro.1 + raio * a.sin())
        })
        .collect()
}

/// Pontos do trecho de polilinha de `p0` a `p1` com *bulge* `b` (tangente de 1/4 do ângulo do
/// arco; 0 = reta). Inclui `p0`, não inclui `p1`.
pub fn trecho_bulge(p0: P, p1: P, b: f64) -> Vec<P> {
    if b.abs() < 1e-9 {
        return vec![p0];
    }
    let theta = 4.0 * b.atan(); // ângulo do arco, com sinal
    let corda = ((p1.0 - p0.0).powi(2) + (p1.1 - p0.1).powi(2)).sqrt();
    if corda < 1e-12 {
        return vec![p0];
    }
    let raio = corda / (2.0 * (theta / 2.0).sin()).abs();
    // centro: no meio da corda, deslocado pela perpendicular
    let (mx, my) = ((p0.0 + p1.0) / 2.0, (p0.1 + p1.1) / 2.0);
    let d = (raio * raio - corda * corda / 4.0).max(0.0).sqrt();
    let (ux, uy) = ((p1.0 - p0.0) / corda, (p1.1 - p0.1) / corda);
    let lado = if (b > 0.0) == (theta.abs() < std::f64::consts::PI) {
        1.0
    } else {
        -1.0
    };
    let centro = (mx - uy * d * lado, my + ux * d * lado);
    let a0 = (p0.1 - centro.1).atan2(p0.0 - centro.0).to_degrees();
    let n = ((theta.abs().to_degrees() / 10.0).ceil() as usize).max(1);
    (0..n)
        .map(|i| {
            let a = (a0 + theta.to_degrees() * i as f64 / n as f64).to_radians();
            (centro.0 + raio * a.cos(), centro.1 + raio * a.sin())
        })
        .collect()
}
