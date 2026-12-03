<!-- Cartão de um sistema VRF: condensadora, desníveis, a tabela de trechos (cada trecho diz de qual
     sai; o que tem ambiente na ponta leva a evaporadora) e o resultado calculado pelo núcleo. -->
<script lang="ts">
  import type { ItemCadastro, RamoVrf, ResultadoVrf, SistemaVrf } from '../gerado/api';
  import { estado, alterar, copia } from '../estado.svelte';
  import { br, HORAS } from '../formato';
  import CampoNumero from './CampoNumero.svelte';

  let { s, r, itens }: { s: SistemaVrf; r: ResultadoVrf | undefined; itens: ItemCadastro[] } = $props();

  const ambientes = $derived(estado.painel!.projeto.ambientes);
  const condensadoras = $derived(itens.filter((i) => i.tipo === 'condensadora_vrf'));
  const evaporadoras = $derived(itens.filter((i) => i.tipo === 'evaporadora'));
  const nome = (i: ItemCadastro) => `${i.fabricante} ${i.modelo} — ${br(i.capacidade_kcal_h)} kcal/h`;

  /** Muda uma cópia do sistema e manda ao núcleo (um passo no desfazer). */
  function mudar(f: (x: SistemaVrf) => void) {
    const c = copia(s);
    f(c);
    alterar('hvac_salvar_vrf', { sistema: c });
  }

  /** Trecho novo: número seguinte, saindo do último trecho (ou da condensadora). */
  function novoTrecho() {
    mudar((x) => {
      const id = Math.max(0, ...x.ramos.map((t) => t.id)) + 1;
      const pai = x.ramos.length ? x.ramos[x.ramos.length - 1].id : 0;
      x.ramos.push({ id, pai, comprimento_m: 5, ambiente: null, evaporadora: null, quantidade: 1 });
    });
  }

  function trecho(i: number, f: (t: RamoVrf) => void) {
    mudar((x) => f(x.ramos[i]));
  }

  const calc = (id: number) => r?.trechos.find((t) => t.id === id);
  const numero = (v: string) => (v === '' ? null : Number(v));
</script>

<div class="mb-3 rounded border border-borda bg-superficie p-3">
  <div class="mb-2 flex gap-2">
    <input class="input flex-1" value={s.nome} onchange={(e) => mudar((x) => (x.nome = e.currentTarget.value))} />
    <button class="btn btn-sm btn-fantasma" onclick={() => alterar('hvac_excluir_vrf', { id: s.id })}>Excluir</button>
  </div>
  <div class="grid grid-cols-3 gap-2">
    <label class="col-span-3"><span class="rotulo">Condensadora VRF (cadastro)</span>
      <select class="input" value={s.condensadora ?? ''} onchange={(e) => mudar((x) => (x.condensadora = numero(e.currentTarget.value)))}>
        <option value="">— escolha —</option>
        {#each condensadoras as i}<option value={i.id}>{nome(i)}</option>{/each}
      </select>
    </label>
    <label><span class="rotulo">Desnível cond. × evap. (m)</span><CampoNumero valor={s.desnivel_m} casas={1} aoMudar={(v) => mudar((x) => (x.desnivel_m = v ?? 0))} /></label>
    <label><span class="rotulo">Desnível entre evap. (m)</span><CampoNumero valor={s.desnivel_internas_m} casas={1} min={0} aoMudar={(v) => mudar((x) => (x.desnivel_internas_m = v ?? 0))} /></label>
  </div>

  <table class="tabela mt-2">
    <thead><tr><th class="num">Trecho</th><th class="num">Sai de</th><th class="num">m</th><th>Ambiente</th><th>Evaporadora</th><th class="num">Qtd</th><th class="num">kcal/h</th><th>Líquido</th><th>Gás</th><th></th></tr></thead>
    <tbody>
      {#each s.ramos as t, i (t.id)}
        {@const c = calc(t.id)}
        <tr>
          <td class="num">{t.id}</td>
          <td class="w-16"><CampoNumero valor={t.pai} casas={0} min={0} classe="h-7" titulo="0 = condensadora" aoMudar={(v) => trecho(i, (x) => (x.pai = v ?? 0))} /></td>
          <td class="w-20"><CampoNumero valor={t.comprimento_m} casas={1} min={0} classe="h-7" aoMudar={(v) => trecho(i, (x) => (x.comprimento_m = v ?? 0))} /></td>
          <td>
            <select class="input h-7" value={t.ambiente ?? ''} onchange={(e) => trecho(i, (x) => (x.ambiente = numero(e.currentTarget.value)))}>
              <option value="">—</option>
              {#each ambientes as a}<option value={a.id}>{a.nome}</option>{/each}
            </select>
          </td>
          <td>
            <select class="input h-7" value={t.evaporadora ?? ''} onchange={(e) => trecho(i, (x) => (x.evaporadora = numero(e.currentTarget.value)))}>
              <option value="">—</option>
              {#each evaporadoras as e}<option value={e.id}>{nome(e)}</option>{/each}
            </select>
          </td>
          <td class="w-16"><CampoNumero valor={t.quantidade} casas={0} min={1} classe="h-7" aoMudar={(v) => trecho(i, (x) => (x.quantidade = v ?? 1))} /></td>
          <td class="num">{br(c?.capacidade_kcal_h)}</td><td>{c?.liquido ?? ''}</td><td>{c?.gas ?? ''}</td>
          <td><button class="btn btn-sm btn-fantasma" onclick={() => mudar((x) => x.ramos.splice(i, 1))}>✕</button></td>
        </tr>
      {/each}
    </tbody>
  </table>
  <button class="btn btn-sm mt-1" onclick={novoTrecho}>Novo trecho</button>

  {#if r}
    <div class="mt-2 grid grid-cols-3 gap-2 t-texto">
      <span>Taxa de combinação <b>{br(r.taxa_pct, 0)} %</b></span>
      <span>Pico simultâneo <b>{br(r.simultanea_kcal_h)} kcal/h</b> às {HORAS[r.hora_indice]} h</span>
      <span>Condensadora {br(r.capacidade_kcal_h)} kcal/h</span>
      <span>Total {br(r.total_m, 1)} m · maior {br(r.maior_m, 1)} m</span>
      <span>Após a 1ª derivação {br(r.apos_primeira_m, 1)} m</span>
      <span>Carga adicional <b>{br(r.carga_adicional_kg, 2)} kg</b></span>
    </div>
    {#each r.derivacoes as d}
      <p class="t-legenda text-texto-3">Após o trecho {d.apos_trecho}: {d.juntas} × {d.modelo || 'junta (sem modelo na tabela)'} ({d.saidas} saídas, {br(d.capacidade_kcal_h)} kcal/h)</p>
    {/each}
  {/if}
</div>
