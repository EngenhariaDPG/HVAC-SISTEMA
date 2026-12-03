<!-- Escolha do método de carga (Carrier ou RTS) e os parâmetros do RTS, com as séries em uso. -->
<script lang="ts">
  import type { MetodoCarga, ParametrosRts, PesoConstrucao, SeriesRts } from '../gerado/api';
  import { chamar } from '../api';
  import { estado, alterar, copia } from '../estado.svelte';
  import { br } from '../formato';
  import CampoNumero from './CampoNumero.svelte';

  const p = $derived(estado.painel!.projeto);
  const r = $derived(p.rts);

  function mudar(metodo: MetodoCarga, f?: (r: ParametrosRts) => void) {
    const c = copia(r);
    f?.(c);
    alterar('hvac_definir_metodo', { metodo, rts: c });
  }

  // as séries em uso e as construções das tabelas do ASHRAE vêm do núcleo (uma fonte só)
  let series = $state<SeriesRts | null>(null);
  $effect(() => {
    void r;
    chamar('hvac_series_rts').then((x) => (series = x)).catch(() => (series = null));
  });
  const graficos = $derived<[string, number[]][]>(
    series ? [['RTS não solar (24 h)', series.rts_nao_solar], ['RTS solar (24 h)', series.rts_solar], ['CTS da parede (24 h)', series.cts_parede], ['CTS da cobertura (24 h)', series.cts_cobertura]] : [],
  );
  const MESES = ['jan', 'fev', 'mar', 'abr', 'mai', 'jun', 'jul', 'ago', 'set', 'out', 'nov', 'dez'];
</script>

<section class="card col-span-2">
  <div class="card-titulo">
    <span>Método de carga térmica</span>
    <select class="input h-7 w-64" value={p.metodo} onchange={(e) => mudar(e.currentTarget.value as MetodoCarga)}>
      <option value="carrier">Carrier (tabelas, como a planilha)</option>
      <option value="rts">RTS (ASHRAE, sol calculado)</option>
    </select>
  </div>
  {#if p.metodo === 'rts'}
    <div class="grid grid-cols-6 gap-3 p-4">
      <label><span class="rotulo">Latitude (°, sul negativo)</span><CampoNumero valor={r.latitude_graus} casas={2} min={-90} max={90} aoMudar={(v) => v !== null && mudar('rts', (c) => (c.latitude_graus = v))} /></label>
      <label><span class="rotulo">Mês do dia de projeto</span>
        <select class="input" value={r.mes} onchange={(e) => mudar('rts', (c) => (c.mes = Number(e.currentTarget.value)))}>{#each MESES as m, i}<option value={i + 1}>{m}</option>{/each}</select>
      </label>
      <label><span class="rotulo">Amplitude diária (°C)</span><CampoNumero valor={r.amplitude_c} casas={1} min={0} max={30} aoMudar={(v) => v !== null && mudar('rts', (c) => (c.amplitude_c = v))} /></label>
      <label><span class="rotulo">Construção</span>
        <select class="input" value={r.peso} onchange={(e) => mudar('rts', (c) => (c.peso = e.currentTarget.value as PesoConstrucao))}><option value="leve">leve</option><option value="media">média</option><option value="pesada">pesada</option></select>
      </label>
      <label><span class="rotulo">Fator solar do vidro (vazio = 0,87 × proteção)</span><CampoNumero valor={r.shgc} vazio min={0} max={1} aoMudar={(v) => mudar('rts', (c) => (c.shgc = v))} /></label>
      <label><span class="rotulo">Claridade do céu</span><CampoNumero valor={r.claridade} min={0.5} max={1.5} aoMudar={(v) => v !== null && mudar('rts', (c) => (c.claridade = v))} /></label>
      <label><span class="rotulo">Absortância das paredes</span><CampoNumero valor={r.absortancia_parede} min={0} max={1} aoMudar={(v) => v !== null && mudar('rts', (c) => (c.absortancia_parede = v))} /></label>
      <label><span class="rotulo">Absortância das coberturas</span><CampoNumero valor={r.absortancia_cobertura} min={0} max={1} aoMudar={(v) => v !== null && mudar('rts', (c) => (c.absortancia_cobertura = v))} /></label>
      <label><span class="rotulo">Radiante: pessoas</span><CampoNumero valor={r.radiante_pessoas} min={0} max={1} aoMudar={(v) => v !== null && mudar('rts', (c) => (c.radiante_pessoas = v))} /></label>
      <label><span class="rotulo">Radiante: iluminação</span><CampoNumero valor={r.radiante_iluminacao} min={0} max={1} aoMudar={(v) => v !== null && mudar('rts', (c) => (c.radiante_iluminacao = v))} /></label>
      <label><span class="rotulo">Radiante: equipamentos</span><CampoNumero valor={r.radiante_equipamentos} min={0} max={1} aoMudar={(v) => v !== null && mudar('rts', (c) => (c.radiante_equipamentos = v))} /></label>
      <label class="flex items-end gap-2 pb-2 t-texto"><input type="checkbox" checked={r.carpete} onchange={(e) => mudar('rts', (c) => (c.carpete = e.currentTarget.checked))} /> Piso com carpete</label>
      <label><span class="rotulo">Vidro nas fachadas</span>
        <select class="input" value={r.vidro_pct} onchange={(e) => mudar('rts', (c) => (c.vidro_pct = Number(e.currentTarget.value)))}>{#each [10, 50, 90] as v}<option value={v}>{v} %</option>{/each}</select>
      </label>
      {#if series}
        <label class="col-span-3"><span class="rotulo">Parede (ASHRAE 2001, Tabela 20)</span>
          <select class="input" value={r.parede_ashrae} onchange={(e) => mudar('rts', (c) => (c.parede_ashrae = Number(e.currentTarget.value)))}>
            <option value={0}>a da construção escolhida ({series.parede})</option>
            {#each series.paredes as c}<option value={c.numero}>{c.numero}. {c.descricao} · U {br(c.u_w_m2k, 2)} · {br(c.massa_kg_m2, 0)} kg/m²</option>{/each}
          </select>
        </label>
        <label class="col-span-3"><span class="rotulo">Cobertura (ASHRAE 2001, Tabela 21)</span>
          <select class="input" value={r.cobertura_ashrae} onchange={(e) => mudar('rts', (c) => (c.cobertura_ashrae = Number(e.currentTarget.value)))}>
            <option value={0}>a da construção escolhida ({series.cobertura})</option>
            {#each series.coberturas as c}<option value={c.numero}>{c.numero}. {c.descricao} · U {br(c.u_w_m2k, 2)} · {br(c.massa_kg_m2, 0)} kg/m²</option>{/each}
          </select>
        </label>
      {/if}
    </div>
    <div class="grid grid-cols-4 gap-4 px-4 pb-4">
      {#each graficos as [nome, serie]}
        <div>
          <span class="rotulo">{nome}</span>
          <div class="flex h-16 items-end gap-0.5">
            {#each serie as v, i}<span class="flex-1 bg-acento" style="height:{(v / Math.max(...serie)) * 100}%" title="hora {i}: {br(v * 100, 1)} %"></span>{/each}
          </div>
        </div>
      {/each}
    </div>
    <p class="px-4 pb-4 t-legenda text-texto-3">Séries das tabelas do ASHRAE Handbook — Fundamentals 2001, cap. 29. A parede e a cobertura escolhem só o atraso da condução (CTS); o U continua o dos materiais do projeto.</p>
  {/if}
</section>
