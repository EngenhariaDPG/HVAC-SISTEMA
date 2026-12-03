// Desenho da planta num <canvas>: fundo DXF, ambientes, paredes por tipo, aberturas, rascunho do
// contorno em andamento e a rosa dos ventos. Só desenha: quem decide o que mostrar é a tela.

import type { Ambiente, Planta, Rede, ResultadoAmbiente, ResultadoRede } from '../gerado/api';
import { centroide, paraTela, pontoNaParede, type Pt, type Vista } from './desenho';

/** O que um quadro precisa para ser desenhado. */
export interface Cena {
  vista: Vista;
  largura: number;
  altura: number;
  planta: Planta | null;
  ambientes: Ambiente[];
  resultados: ResultadoAmbiente[];
  selecionado: number | null;
  /** Cantos do contorno em desenho (mundo). */
  rascunho: Pt[];
  /** Posição do cursor (mundo), já com atração. */
  cursor: Pt | null;
  /** O cursor está preso a um ponto de atração? */
  atraido: boolean;
  /** Abertura em desenho: parede e pontos inicial e atual ao longo dela. */
  abertura: { ambiente: Ambiente; parede: number; t0: number; t1: number; tipo: 'janela' | 'porta' } | null;
  norteGraus: number;
  /** Redes de dutos e os resultados delas. */
  redes: Rede[];
  resultadosRedes: ResultadoRede[];
  /** Rede e trecho selecionados (destacados). */
  rede: number | null;
  trecho: number | null;
}

/** Cor de cada tipo de rede (o mesmo em toda tela). */
const COR_REDE: Record<string, string> = { insuflamento: '--azul', retorno: '--texto-2', ar_externo: '--ok', exaustao: '--alerta' };

/** As cores do tema atual (variáveis CSS). */
function cores() {
  const s = getComputedStyle(document.documentElement);
  const v = (n: string) => s.getPropertyValue(n).trim() || '#888';
  return { fundo: v('--fundo'), texto: v('--texto'), texto3: v('--texto-3'), borda: v('--borda-forte'), acento: v('--acento'), alerta: v('--alerta'), azul: v('--azul'), perigo: v('--perigo') };
}

function caminho(ctx: CanvasRenderingContext2D, v: Vista, pts: Pt[], fechar: boolean) {
  ctx.beginPath();
  pts.forEach((p, i) => {
    const t = paraTela(v, p);
    if (i === 0) ctx.moveTo(t.x, t.y);
    else ctx.lineTo(t.x, t.y);
  });
  if (fechar) ctx.closePath();
}

function fundoDxf(ctx: CanvasRenderingContext2D, c: Cena, cor: string) {
  const pl = c.planta;
  if (!pl) return;
  const ocultas = new Set(pl.camadas_ocultas);
  ctx.strokeStyle = cor;
  ctx.lineWidth = 1;
  ctx.globalAlpha = 0.7;
  ctx.beginPath();
  for (let i = 0; i < pl.linhas.length; i++) {
    if (ocultas.size && ocultas.has(pl.camadas[i])) continue;
    const [x1, y1, x2, y2] = pl.linhas[i];
    const a = paraTela(c.vista, { x: x1, y: y1 });
    const b = paraTela(c.vista, { x: x2, y: y2 });
    // fora da tela: não desenha
    if ((a.x < 0 && b.x < 0) || (a.y < 0 && b.y < 0) || (a.x > c.largura && b.x > c.largura) || (a.y > c.altura && b.y > c.altura)) continue;
    ctx.moveTo(a.x, a.y);
    ctx.lineTo(b.x, b.y);
  }
  ctx.stroke();
  ctx.globalAlpha = 1;
}

function ambiente(ctx: CanvasRenderingContext2D, c: Cena, a: Ambiente, r: ResultadoAmbiente | undefined, k: ReturnType<typeof cores>) {
  const sel = a.id === c.selecionado;
  caminho(ctx, c.vista, a.contorno, true);
  ctx.fillStyle = k.acento;
  ctx.globalAlpha = sel ? 0.22 : 0.08;
  ctx.fill();
  ctx.globalAlpha = 1;
  // paredes: externa grossa em acento, interna fina, sem troca de calor tracejada
  a.contorno.forEach((p, i) => {
    const q = a.contorno[(i + 1) % a.contorno.length];
    const tipo = a.paredes[i]?.tipo ?? 'interna';
    ctx.setLineDash(tipo === 'adiabatica' ? [6, 4] : []);
    ctx.strokeStyle = tipo === 'externa' ? k.acento : k.texto3;
    ctx.lineWidth = tipo === 'externa' ? (sel ? 4 : 3) : sel ? 2 : 1.2;
    caminho(ctx, c.vista, [p, q], false);
    ctx.stroke();
    const rumo = r?.levantamento.paredes[i]?.rumo;
    if (tipo === 'externa' && rumo && c.vista.escala > 8) {
      const m = paraTela(c.vista, { x: (p.x + q.x) / 2, y: (p.y + q.y) / 2 });
      ctx.fillStyle = k.acento;
      ctx.font = '600 11px "IBM Plex Sans", sans-serif';
      ctx.textAlign = 'center';
      ctx.fillText(sigla(rumo), m.x, m.y - 6);
    }
  });
  ctx.setLineDash([]);
  for (const ab of a.aberturas) {
    const p0 = pontoNaParede(a.contorno, ab.parede, ab.posicao_m);
    const p1 = pontoNaParede(a.contorno, ab.parede, ab.posicao_m + ab.largura_m);
    ctx.strokeStyle = ab.tipo === 'janela' ? k.azul : k.alerta;
    ctx.lineWidth = 6;
    caminho(ctx, c.vista, [p0, p1], false);
    ctx.stroke();
  }
  if (c.vista.escala > 6 && a.contorno.length >= 3) {
    const m = paraTela(c.vista, centroide(a.contorno));
    ctx.textAlign = 'center';
    ctx.fillStyle = k.texto;
    ctx.font = `${sel ? 600 : 500} 12px "IBM Plex Sans", sans-serif`;
    ctx.fillText(a.nome, m.x, m.y);
    if (r) {
      ctx.fillStyle = k.texto3;
      ctx.font = '11px "IBM Plex Sans", sans-serif';
      const tr = r.carga ? ` · ${r.carga.pico.tr.toLocaleString('pt-BR', { maximumFractionDigits: 2 })} TR` : '';
      ctx.fillText(`${r.levantamento.area_piso_m2.toLocaleString('pt-BR', { maximumFractionDigits: 2 })} m²${tr}`, m.x, m.y + 15);
    }
  }
  if (sel) {
    ctx.fillStyle = k.acento;
    for (const p of a.contorno) {
      const t = paraTela(c.vista, p);
      ctx.fillRect(t.x - 3.5, t.y - 3.5, 7, 7);
    }
  }
}

const SIGLAS: Record<string, string> = { SUL: 'S', SUDESTE: 'SE', LESTE: 'L', NORDESTE: 'NE', NORTE: 'N', NOROESTE: 'NO', OESTE: 'O', SUDOESTE: 'SO' };
function sigla(r: string) {
  return SIGLAS[r] ?? r;
}

function rascunho(ctx: CanvasRenderingContext2D, c: Cena, k: ReturnType<typeof cores>) {
  if (c.rascunho.length) {
    const pts = c.cursor ? [...c.rascunho, c.cursor] : c.rascunho;
    ctx.strokeStyle = k.acento;
    ctx.lineWidth = 2;
    ctx.setLineDash([5, 4]);
    caminho(ctx, c.vista, pts, false);
    ctx.stroke();
    ctx.setLineDash([]);
    for (const p of c.rascunho) {
      const t = paraTela(c.vista, p);
      ctx.strokeRect(t.x - 4, t.y - 4, 8, 8);
    }
  }
  if (c.abertura) {
    const { ambiente: a, parede, t0, t1, tipo } = c.abertura;
    const p0 = pontoNaParede(a.contorno, parede, Math.min(t0, t1));
    const p1 = pontoNaParede(a.contorno, parede, Math.max(t0, t1));
    ctx.strokeStyle = tipo === 'janela' ? k.azul : k.alerta;
    ctx.lineWidth = 7;
    ctx.globalAlpha = 0.7;
    caminho(ctx, c.vista, [p0, p1], false);
    ctx.stroke();
    ctx.globalAlpha = 1;
  }
  if (c.cursor) {
    const t = paraTela(c.vista, c.cursor);
    ctx.strokeStyle = c.atraido ? k.alerta : k.texto3;
    ctx.lineWidth = 1.5;
    ctx.beginPath();
    ctx.arc(t.x, t.y, c.atraido ? 6 : 3, 0, Math.PI * 2);
    ctx.stroke();
  }
}

/** A rosa dos ventos no canto de cima à direita, girada pelo norte do projeto. */
function norte(ctx: CanvasRenderingContext2D, c: Cena, k: ReturnType<typeof cores>) {
  const cx = c.largura - 48;
  const cy = 52;
  const a = (c.norteGraus * Math.PI) / 180;
  ctx.save();
  ctx.translate(cx, cy);
  ctx.rotate(a);
  ctx.strokeStyle = k.texto3;
  ctx.lineWidth = 1;
  ctx.beginPath();
  ctx.arc(0, 0, 24, 0, Math.PI * 2);
  ctx.stroke();
  ctx.fillStyle = k.acento;
  ctx.beginPath();
  ctx.moveTo(0, -22);
  ctx.lineTo(7, 6);
  ctx.lineTo(0, 1);
  ctx.lineTo(-7, 6);
  ctx.closePath();
  ctx.fill();
  ctx.fillStyle = k.texto;
  ctx.font = '600 12px "IBM Plex Sans", sans-serif';
  ctx.textAlign = 'center';
  ctx.fillText('N', 0, -28);
  ctx.restore();
}

/** Escala gráfica no canto de baixo à esquerda. */
function escalaGrafica(ctx: CanvasRenderingContext2D, c: Cena, k: ReturnType<typeof cores>) {
  const opcoes = [0.5, 1, 2, 5, 10, 20, 50, 100];
  const m = opcoes.find((o) => o * c.vista.escala >= 60) ?? 100;
  const px = m * c.vista.escala;
  ctx.strokeStyle = k.texto3;
  ctx.fillStyle = k.texto3;
  ctx.lineWidth = 2;
  ctx.beginPath();
  ctx.moveTo(16, c.altura - 18);
  ctx.lineTo(16 + px, c.altura - 18);
  ctx.stroke();
  ctx.font = '11px "IBM Plex Sans", sans-serif';
  ctx.textAlign = 'left';
  ctx.fillText(`${m.toLocaleString('pt-BR')} m`, 16, c.altura - 24);
}

/** Trechos de duto com a seção escrita no meio, terminais e as linhas frigorígenas. */
function redes(ctx: CanvasRenderingContext2D, c: Cena, k: ReturnType<typeof cores>) {
  const s = getComputedStyle(document.documentElement);
  for (const r of c.redes) {
    const res = c.resultadosRedes.find((x) => x.id === r.id);
    const cor = s.getPropertyValue(COR_REDE[r.tipo] ?? '--azul').trim() || k.azul;
    r.trechos.forEach((t, i) => {
      if (t.percurso.length < 2) return;
      const sel = t.id === c.trecho;
      const rt = res?.trechos[i];
      ctx.strokeStyle = cor;
      ctx.globalAlpha = r.id === c.rede || c.rede === null ? 1 : 0.45;
      ctx.lineWidth = sel ? 7 : 4.5;
      ctx.lineCap = 'round';
      caminho(ctx, c.vista, t.percurso, false);
      ctx.stroke();
      ctx.globalAlpha = 1;
      if (rt && c.vista.escala > 10) {
        const meio = t.percurso[Math.floor((t.percurso.length - 1) / 2)];
        const prox = t.percurso[Math.floor((t.percurso.length - 1) / 2) + 1];
        const m = paraTela(c.vista, { x: (meio.x + prox.x) / 2, y: (meio.y + prox.y) / 2 });
        ctx.fillStyle = k.texto;
        ctx.font = '500 11px "IBM Plex Sans", sans-serif';
        ctx.textAlign = 'center';
        ctx.fillText(`${t.nome}: ${Math.round(rt.largura_cm)}×${Math.round(rt.altura_cm)} · ${Math.round(rt.vazao_m3h)} m³/h`, m.x, m.y - 8);
      }
      const fim = paraTela(c.vista, t.percurso[t.percurso.length - 1]);
      for (const term of t.terminais) {
        const p = term.posicao ? paraTela(c.vista, term.posicao) : fim;
        ctx.fillStyle = cor;
        ctx.fillRect(p.x - 5, p.y - 5, 10, 10);
      }
    });
    ctx.lineCap = 'butt';
  }
  ctx.setLineDash([2, 4]);
  for (const a of c.ambientes) {
    if (a.frigorigena.percurso.length < 2) continue;
    ctx.strokeStyle = k.perigo;
    ctx.lineWidth = 2;
    caminho(ctx, c.vista, a.frigorigena.percurso, false);
    ctx.stroke();
  }
  ctx.setLineDash([]);
}

/** Desenha o quadro inteiro. */
export function desenhar(ctx: CanvasRenderingContext2D, c: Cena) {
  const k = cores();
  ctx.clearRect(0, 0, c.largura, c.altura);
  // a planta do arquiteto em cinza médio: visível para desenhar por cima, sem competir com os ambientes
  fundoDxf(ctx, c, k.texto3);
  const porId = new Map(c.resultados.map((r) => [r.id, r]));
  // o selecionado por último, por cima dos outros
  const ordem = [...c.ambientes.filter((a) => a.id !== c.selecionado), ...c.ambientes.filter((a) => a.id === c.selecionado)];
  for (const a of ordem) if (a.contorno.length >= 3) ambiente(ctx, c, a, porId.get(a.id), k);
  redes(ctx, c, k);
  rascunho(ctx, c, k);
  norte(ctx, c, k);
  escalaGrafica(ctx, c, k);
}
