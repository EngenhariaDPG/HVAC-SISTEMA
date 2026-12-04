import { describe, expect, it } from 'vitest';
import { br, btuH, lerNumero, HORAS } from './formato';

describe('formato do Eng HVAC', () => {
  it('lê números com vírgula, ponto e milhar', () => {
    expect(lerNumero('12,5')).toBe(12.5);
    expect(lerNumero('1.234,5')).toBe(1234.5);
    expect(lerNumero('1234.5')).toBe(1234.5);
    expect(lerNumero(' ')).toBeNull();
    expect(lerNumero('abc')).toBeNull();
  });
  it('escreve no formato brasileiro', () => {
    expect(br(1234.5, 1)).toBe('1.234,5');
    expect(br(null)).toBe('—');
  });
  it('1 TR dá perto de 12 mil BTU/h', () => {
    expect(Math.abs(btuH(3024) - 12000)).toBeLessThan(50);
  });
  it('24 horas começando às 6 h', () => {
    expect(HORAS).toHaveLength(24);
    expect(HORAS[0]).toBe(6);
    expect(new Set(HORAS).size).toBe(24);
  });
});

describe('br sem zero negativo', () => {
  it('-0,001 com duas casas vira 0,00', () => {
    expect(br(-0.001, 2)).toBe('0,00');
    expect(br(-1.5, 1)).toBe('-1,5');
  });
});
