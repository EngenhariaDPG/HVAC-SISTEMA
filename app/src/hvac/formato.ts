// Números no formato brasileiro e conversões que as telas mostram.

/** Número com vírgula decimal e ponto de milhar. */
export function br(v: number | null | undefined, casas = 0): string {
  if (v === null || v === undefined || !Number.isFinite(v)) return '—';
  // um "-0,00" (resto de conta perto de zero) aparece como "0,00"
  if (Math.abs(v) < 0.5 * 10 ** -casas) v = 0;
  return v.toLocaleString('pt-BR', { minimumFractionDigits: casas, maximumFractionDigits: casas });
}

/** Lê um número digitado com vírgula ou ponto ("12,5" → 12.5). Vazio ou inválido → `null`. */
export function lerNumero(texto: string): number | null {
  const t = texto.trim().replace(/\s/g, '');
  if (!t) return null;
  // "1.234,5" → milhar com ponto e decimal com vírgula; "1234.5" → decimal com ponto
  const normal = t.includes(',') ? t.replace(/\./g, '').replace(',', '.') : t;
  const n = Number(normal);
  return Number.isFinite(n) ? n : null;
}

/** kcal/h por TR (o mesmo fator do motor, `hvac-units`). */
export const KCAL_H_POR_TR = 3024;

/** kcal/h → BTU/h (o mesmo fator exato do motor). */
export function btuH(kcalH: number): number {
  return (kcalH / (0.23885 * 3.6)) * 3.4121416;
}

/** As 24 horas na ordem dos perfis e resultados (começa às 6 h). */
export const HORAS = [6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 1, 2, 3, 4, 5];
