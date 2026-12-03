<!-- Gráfico das 24 horas: uma ou mais séries (kcal/h) em linhas, com a hora do pico marcada. -->
<script lang="ts">
  import { HORAS, br } from '../formato';

  let { series, altura = 220 }: { series: { nome: string; valores: number[]; cor: string }[]; altura?: number } = $props();

  const largura = 720;
  const margem = { e: 56, d: 12, c: 12, b: 28 };
  const maximo = $derived(Math.max(1, ...series.flatMap((s) => s.valores)));
  const x = (i: number) => margem.e + (i * (largura - margem.e - margem.d)) / 23;
  const y = (v: number) => altura - margem.b - (v / maximo) * (altura - margem.c - margem.b);
  const marcas = $derived([0, 0.25, 0.5, 0.75, 1].map((f) => f * maximo));
</script>

<svg viewBox="0 0 {largura} {altura}" class="w-full" role="img" aria-label="Carga nas 24 horas">
  {#each marcas as m}
    <line x1={margem.e} x2={largura - margem.d} y1={y(m)} y2={y(m)} stroke="var(--borda)" stroke-width="1" />
    <text x={margem.e - 6} y={y(m) + 4} text-anchor="end" fill="var(--texto-3)" font-size="11">{br(m)}</text>
  {/each}
  {#each HORAS as h, i}
    <text x={x(i)} y={altura - 10} text-anchor="middle" fill="var(--texto-3)" font-size="11">{h}</text>
  {/each}
  {#each series as s}
    <polyline fill="none" stroke={s.cor} stroke-width="2" points={s.valores.map((v, i) => `${x(i)},${y(v)}`).join(' ')} />
    {@const pico = s.valores.indexOf(Math.max(...s.valores))}
    {#if pico >= 0}
      <circle cx={x(pico)} cy={y(s.valores[pico])} r="4" fill={s.cor}><title>{s.nome}: {br(s.valores[pico])} kcal/h às {HORAS[pico]} h</title></circle>
    {/if}
  {/each}
</svg>
<div class="flex gap-4 t-legenda text-texto-2">
  {#each series as s}<span class="flex items-center gap-1"><span class="inline-block h-0.5 w-4" style="background:{s.cor}"></span>{s.nome}</span>{/each}
</div>
