<!-- Tela Resultados: carga por ambiente, pico simultâneo, as 24 horas, os componentes e a memória
     de cálculo do ambiente selecionado e a carta psicrométrica. Tudo vem do Painel (o núcleo
     recalcula a cada alteração); a carta é pedida de novo quando o resultado muda. -->
<script lang="ts">
  import { estado, selecionarAmbiente } from '../estado.svelte';
  import { br, btuH, HORAS } from '../formato';
  import Grafico24h from '../ui/Grafico24h.svelte';
  import { chamar } from '../api';

  const r = $derived(estado.painel!.resultado);
  const sel = $derived(r.ambientes.find((a) => a.id === estado.selecionado));
  const series = $derived([
    { nome: 'Projeto (soma hora a hora)', valores: r.total_horario, cor: 'var(--acento)' },
    ...(sel?.carga ? [{ nome: sel.nome, valores: sel.carga.total, cor: 'var(--alerta)' }] : []),
  ]);
  const componentes = $derived(
    sel?.carga ? sel.carga.componentes.filter((c) => Math.max(...c.kcal_h) > 0).map((c) => ({ nome: c.nome, pico: c.kcal_h[sel.carga!.pico.indice] })).sort((a, b) => b.pico - a.pico) : [],
  );
  // a carta (SVG gerado no núcleo) acompanha o resultado
  let carta = $state('');
  $effect(() => {
    void r.simultaneo.kcal_h;
    void estado.painel!.projeto.clima;
    chamar('hvac_carta').then((s) => (carta = s)).catch(() => (carta = ''));
  });
  const maiorComponente = $derived(Math.max(1, ...componentes.map((c) => c.pico)));
</script>

<div class="h-full overflow-y-auto p-5">
  <div class="mb-4 grid grid-cols-5 gap-3">
    {#each [
      ['Pico simultâneo', `${br(r.simultaneo.tr, 2)} TR`, `${br(r.simultaneo.kcal_h)} kcal/h às ${r.simultaneo.hora} h`],
      ['Soma dos picos', `${br(r.soma_picos_tr, 2)} TR`, `${br(btuH(r.soma_picos_tr * 3024))} BTU/h`],
      ['Área climatizada', `${br(r.area_climatizada_m2, 1)} m²`, r.simultaneo.tr > 0 ? `${br(r.area_climatizada_m2 / r.simultaneo.tr, 1)} m²/TR` : ''],
      ['Ar externo', `${br(r.ar_externo_m3h)} m³/h`, 'soma dos ambientes'],
      ['Exaustão', `${br(r.exaustao_m3h)} m³/h`, 'soma dos ambientes'],
    ] as [nome, valor, sub]}
      <div class="card p-3"><div class="rotulo">{nome}</div><div class="t-pagina font-semibold">{valor}</div><div class="t-legenda text-texto-3">{sub}</div></div>
    {/each}
  </div>

  <div class="grid grid-cols-5 gap-4">
    <section class="card col-span-3">
      <div class="card-titulo">Por ambiente</div>
      <div class="max-h-[60vh] overflow-y-auto">
        <table class="tabela">
          <thead><tr><th>Ambiente</th><th class="num">m²</th><th class="num">kcal/h</th><th class="num">TR</th><th class="num">BTU/h</th><th class="num">m²/TR</th><th class="num">Pico</th><th class="num">FCS</th><th class="num">Insufl. m³/h</th><th class="num">Ar ext. m³/h</th></tr></thead>
          <tbody>
            {#each r.ambientes as a (a.id)}
              <tr class="clicavel {a.id === estado.selecionado ? 'selecionada' : ''}" onclick={() => selecionarAmbiente(a.id)}>
                <td>{a.nome}</td>
                <td class="num">{br(a.levantamento.area_piso_m2, 2)}</td>
                {#if a.carga}
                  <td class="num">{br(a.carga.pico.total_kcal_h)}</td><td class="num font-medium">{br(a.carga.pico.tr, 2)}</td>
                  <td class="num">{br(btuH(a.carga.pico.total_kcal_h))}</td><td class="num">{br(a.m2_por_tr, 1)}</td>
                  <td class="num">{a.carga.pico.hora} h</td><td class="num">{br(a.carga.pico.fcs, 2)}</td>
                  <td class="num">{br(a.carga.pico.insuflamento_max_m3h)}</td>
                {:else}
                  <td colspan="7" class="text-texto-3">não climatizado</td>
                {/if}
                <td class="num">{br(a.ar.adotado_m3h)}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    </section>

    <section class="card col-span-2">
      <div class="card-titulo">{sel ? `${sel.nome} — no pico (${sel.carga?.pico.hora ?? '—'} h)` : 'Componentes (selecione um ambiente)'}</div>
      <div class="flex flex-col gap-1 p-3">
        {#each componentes as c}
          <div class="flex items-center gap-2 t-legenda">
            <span class="w-40 shrink-0 truncate text-texto-2" title={c.nome}>{c.nome}</span>
            <span class="h-2.5 rounded-[1px] bg-acento" style="width:{(c.pico / maiorComponente) * 100}%"></span>
            <span class="num ml-auto">{br(c.pico)}</span>
          </div>
        {:else}
          <p class="t-texto text-texto-3">Clique num ambiente climatizado na tabela.</p>
        {/each}
      </div>
    </section>

    <section class="card col-span-5">
      <div class="card-titulo">As 24 horas (kcal/h)</div>
      <div class="p-3"><Grafico24h {series} /></div>
      {#if sel?.carga}
        <div class="overflow-x-auto px-3 pb-3">
          <table class="tabela">
            <thead><tr><th>h</th>{#each HORAS as h}<th class="num">{h}</th>{/each}</tr></thead>
            <tbody>
              <tr><td>Total</td>{#each sel.carga.total as v}<td class="num">{br(v)}</td>{/each}</tr>
              <tr><td>Sensível</td>{#each sel.carga.sensivel as v}<td class="num">{br(v)}</td>{/each}</tr>
              <tr><td>Latente</td>{#each sel.carga.latente as v}<td class="num">{br(v)}</td>{/each}</tr>
            </tbody>
          </table>
        </div>
      {/if}
    </section>

    {#if sel?.carga}
      <section class="card col-span-5">
        <div class="card-titulo">Memória de cálculo — {sel.nome} às {sel.carga.pico.hora} h (sem o fator de segurança)</div>
        <div class="overflow-x-auto p-3">
          <table class="tabela">
            <thead><tr><th>Componente</th><th>Fórmula</th><th>Valores</th><th class="num">kcal/h</th></tr></thead>
            <tbody>
              {#each [...sel.carga.memoria, ...sel.carga.fechamento] as l}
                <tr><td>{l.componente}</td><td class="t-legenda">{l.formula}</td><td class="t-legenda">{l.valores}</td><td class="num">{br(l.kcal_h, Math.abs(l.kcal_h) < 10 ? 2 : 0)}</td></tr>
              {/each}
            </tbody>
          </table>
        </div>
      </section>
    {/if}

    {#if carta}
      <section class="card col-span-5">
        <div class="card-titulo">Carta psicrométrica</div>
        <!-- SVG do próprio núcleo (texto gerado pelo programa, sem dado de fora) -->
        <div class="m-3 max-w-4xl rounded bg-white p-2">{@html carta}</div>
      </section>
    {/if}
  </div>
</div>
