// Contas da tela de planta, sem nada de tela: vista (zoom e deslocamento), atração do cursor aos
// cantos, parede mais próxima de um clique, ponto dentro do contorno. Ficam aqui para serem
// testadas (`desenho.test.ts`) e para o componente só desenhar.

export interface Pt {
  x: number;
  y: number;
}

/** A vista: `escala` pixels por metro e o deslocamento da origem na tela. O y do mundo sobe. */
export interface Vista {
  escala: number;
  dx: number;
  dy: number;
}

export function paraTela(v: Vista, p: Pt): Pt {
  return { x: p.x * v.escala + v.dx, y: -p.y * v.escala + v.dy };
}

export function paraMundo(v: Vista, p: Pt): Pt {
  return { x: (p.x - v.dx) / v.escala, y: -(p.y - v.dy) / v.escala };
}

/** Zoom em torno de um ponto da tela (o ponto sob o cursor fica parado). */
export function zoom(v: Vista, centro: Pt, fator: number): Vista {
  const escala = Math.min(5000, Math.max(0.5, v.escala * fator));
  const k = escala / v.escala;
  return { escala, dx: centro.x - (centro.x - v.dx) * k, dy: centro.y - (centro.y - v.dy) * k };
}

/** A vista que mostra a caixa inteira numa tela de `largura` × `altura` px, com margem. */
export function enquadrar(pontos: Pt[], largura: number, altura: number): Vista {
  if (pontos.length === 0) return { escala: 40, dx: largura / 2, dy: altura / 2 };
  let [x0, y0, x1, y1] = [Infinity, Infinity, -Infinity, -Infinity];
  for (const p of pontos) {
    x0 = Math.min(x0, p.x);
    y0 = Math.min(y0, p.y);
    x1 = Math.max(x1, p.x);
    y1 = Math.max(y1, p.y);
  }
  const w = Math.max(x1 - x0, 1);
  const h = Math.max(y1 - y0, 1);
  const escala = Math.min((largura * 0.9) / w, (altura * 0.9) / h);
  return { escala, dx: largura / 2 - ((x0 + x1) / 2) * escala, dy: altura / 2 + ((y0 + y1) / 2) * escala };
}

export function distancia(a: Pt, b: Pt): number {
  return Math.hypot(a.x - b.x, a.y - b.y);
}

/**
 * Índice dos pontos de atração (pontas das linhas do DXF e cantos dos ambientes) numa grade, para
 * achar o mais próximo sem percorrer dezenas de milhares de pontos a cada movimento do mouse.
 */
export class IndicePontos {
  private grade = new Map<string, Pt[]>();
  constructor(
    pontos: Pt[],
    private celula = 1,
  ) {
    for (const p of pontos) {
      const k = this.chave(p.x, p.y);
      const lista = this.grade.get(k);
      if (lista) lista.push(p);
      else this.grade.set(k, [p]);
    }
  }

  private chave(x: number, y: number) {
    return `${Math.floor(x / this.celula)}:${Math.floor(y / this.celula)}`;
  }

  /** O ponto mais próximo a até `raio` metros, ou `null`. */
  maisProximo(p: Pt, raio: number): Pt | null {
    const n = Math.ceil(raio / this.celula);
    const cx = Math.floor(p.x / this.celula);
    const cy = Math.floor(p.y / this.celula);
    let melhor: Pt | null = null;
    let d = raio;
    for (let i = cx - n; i <= cx + n; i++) {
      for (let j = cy - n; j <= cy + n; j++) {
        for (const q of this.grade.get(`${i}:${j}`) ?? []) {
          const dq = distancia(p, q);
          if (dq <= d) {
            d = dq;
            melhor = q;
          }
        }
      }
    }
    return melhor;
  }
}

/** Trava o ponto na horizontal ou na vertical do anterior (Shift, ou modo ortogonal). */
export function ortogonal(p: Pt, anterior: Pt): Pt {
  return Math.abs(p.x - anterior.x) >= Math.abs(p.y - anterior.y) ? { x: p.x, y: anterior.y } : { x: anterior.x, y: p.y };
}

/** Projeção de `p` no segmento `a`–`b`: distância ao longo do segmento (m), distância perpendicular. */
export function projetar(a: Pt, b: Pt, p: Pt): { t: number; dist: number; comprimento: number } {
  const comprimento = distancia(a, b);
  if (comprimento < 1e-9) return { t: 0, dist: distancia(a, p), comprimento };
  const ux = (b.x - a.x) / comprimento;
  const uy = (b.y - a.y) / comprimento;
  const t = Math.min(comprimento, Math.max(0, (p.x - a.x) * ux + (p.y - a.y) * uy));
  const q = { x: a.x + ux * t, y: a.y + uy * t };
  return { t, dist: distancia(q, p), comprimento };
}

/** A parede (lado) do contorno mais perto do ponto. */
export function paredeMaisProxima(contorno: Pt[], p: Pt): { indice: number; t: number; dist: number } | null {
  let melhor: { indice: number; t: number; dist: number } | null = null;
  for (let i = 0; i < contorno.length; i++) {
    const r = projetar(contorno[i], contorno[(i + 1) % contorno.length], p);
    if (!melhor || r.dist < melhor.dist) melhor = { indice: i, t: r.t, dist: r.dist };
  }
  return melhor;
}

/** O ponto a `t` metros do início da parede `i`. */
export function pontoNaParede(contorno: Pt[], i: number, t: number): Pt {
  const a = contorno[i];
  const b = contorno[(i + 1) % contorno.length];
  const c = distancia(a, b) || 1;
  return { x: a.x + ((b.x - a.x) * t) / c, y: a.y + ((b.y - a.y) * t) / c };
}

/** O ponto está dentro do contorno (regra do raio)? */
export function dentro(contorno: Pt[], p: Pt): boolean {
  let d = false;
  for (let i = 0, j = contorno.length - 1; i < contorno.length; j = i++) {
    const a = contorno[i];
    const b = contorno[j];
    if (a.y > p.y !== b.y > p.y && p.x < ((b.x - a.x) * (p.y - a.y)) / (b.y - a.y) + a.x) d = !d;
  }
  return d;
}

/** Centro de área do contorno (onde vai o nome do ambiente). */
export function centroide(c: Pt[]): Pt {
  let a = 0;
  let cx = 0;
  let cy = 0;
  for (let i = 0; i < c.length; i++) {
    const p = c[i];
    const q = c[(i + 1) % c.length];
    const f = p.x * q.y - q.x * p.y;
    a += f;
    cx += (p.x + q.x) * f;
    cy += (p.y + q.y) * f;
  }
  if (Math.abs(a) < 1e-12) {
    const n = c.length || 1;
    return { x: c.reduce((s, p) => s + p.x, 0) / n, y: c.reduce((s, p) => s + p.y, 0) / n };
  }
  return { x: cx / (3 * a), y: cy / (3 * a) };
}

/** Arredonda as coordenadas ao milímetro (o que a tela manda ao núcleo). */
export function aoMilimetro(p: Pt): Pt {
  return { x: Math.round(p.x * 1000) / 1000, y: Math.round(p.y * 1000) / 1000 };
}
