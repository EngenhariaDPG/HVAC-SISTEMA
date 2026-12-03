import { describe, expect, it } from 'vitest';
import { IndicePontos, centroide, dentro, enquadrar, ortogonal, paraMundo, paraTela, paredeMaisProxima, pontoNaParede, zoom } from './desenho';

const quadrado = [
  { x: 0, y: 0 },
  { x: 4, y: 0 },
  { x: 4, y: 4 },
  { x: 0, y: 4 },
];

describe('contas da planta', () => {
  it('mundo e tela vão e voltam, com o y para cima', () => {
    const v = { escala: 50, dx: 100, dy: 400 };
    const t = paraTela(v, { x: 2, y: 3 });
    expect(t).toEqual({ x: 200, y: 250 });
    expect(paraMundo(v, t)).toEqual({ x: 2, y: 3 });
  });

  it('zoom mantém o ponto do cursor no lugar', () => {
    const v = { escala: 50, dx: 100, dy: 400 };
    const c = { x: 300, y: 200 };
    const antes = paraMundo(v, c);
    const depois = paraMundo(zoom(v, c, 2), c);
    expect(depois.x).toBeCloseTo(antes.x);
    expect(depois.y).toBeCloseTo(antes.y);
  });

  it('enquadrar cabe tudo na tela', () => {
    const v = enquadrar(quadrado, 800, 600);
    for (const p of quadrado) {
      const t = paraTela(v, p);
      expect(t.x).toBeGreaterThanOrEqual(0);
      expect(t.x).toBeLessThanOrEqual(800);
      expect(t.y).toBeGreaterThanOrEqual(0);
      expect(t.y).toBeLessThanOrEqual(600);
    }
  });

  it('atração acha o canto mais próximo dentro do raio', () => {
    const i = new IndicePontos(quadrado, 1);
    expect(i.maisProximo({ x: 3.9, y: 0.2 }, 0.5)).toEqual({ x: 4, y: 0 });
    expect(i.maisProximo({ x: 2, y: 2 }, 0.5)).toBeNull();
  });

  it('ortogonal trava no eixo maior', () => {
    expect(ortogonal({ x: 5, y: 0.3 }, { x: 0, y: 0 })).toEqual({ x: 5, y: 0 });
    expect(ortogonal({ x: 0.2, y: -3 }, { x: 0, y: 0 })).toEqual({ x: 0, y: -3 });
  });

  it('parede mais próxima e ponto na parede', () => {
    const r = paredeMaisProxima(quadrado, { x: 4.1, y: 1.5 })!;
    expect(r.indice).toBe(1);
    expect(r.t).toBeCloseTo(1.5);
    expect(pontoNaParede(quadrado, 1, 1.5)).toEqual({ x: 4, y: 1.5 });
  });

  it('dentro e centroide', () => {
    expect(dentro(quadrado, { x: 1, y: 1 })).toBe(true);
    expect(dentro(quadrado, { x: 5, y: 1 })).toBe(false);
    expect(centroide(quadrado)).toEqual({ x: 2, y: 2 });
  });
});
