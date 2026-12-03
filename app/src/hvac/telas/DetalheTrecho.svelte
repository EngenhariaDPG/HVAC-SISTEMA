<!-- Detalhe de um trecho: terminais (ambiente, vazão e modelo sugerido) e perdas localizadas. -->
<script lang="ts">
  import type { Rede, Trecho } from '../gerado/api';
  import { estado, alterar } from '../estado.svelte';
  import { br } from '../formato';
  import CampoNumero from '../ui/CampoNumero.svelte';

  // `estreito`: uma coluna só (no painel Propriedades)
  let { rede, trecho, mudarTrecho, estreito = false }: { rede: Rede; trecho: Trecho; mudarTrecho: (t: Trecho, f: (c: Trecho) => void) => void; estreito?: boolean } = $props();

  // coeficientes típicos de partida (ASHRAE Fundamentals, capítulo de dutos): o projetista confere
  const PRESETS: [string, number][] = [
    ['Curva 90° raio longo', 0.25], ['Curva 90° com veios', 0.35], ['Curva 90° de raio curto', 1.2], ['Derivação (ramal)', 0.5],
    ['Derivação (passagem)', 0.1], ['Registro aberto', 0.2], ['Redução gradual', 0.05], ['Saída para o difusor', 1.0],
  ];

  const ambientes = $derived(estado.painel!.projeto.ambientes);
  const selecoes = $derived(estado.painel!.resultado.terminais.filter((t) => t.trecho === trecho.id));
  let preset = $state(PRESETS[0][0]);
</script>

<div class="grid gap-4 p-4 {estreito ? 'grid-cols-1' : 'grid-cols-2'}">
  <section>
    <div class="mb-2 flex items-center justify-between">
      <h3 class="t-cartao font-semibold">Terminais do trecho {trecho.nome}</h3>
      <button class="btn btn-sm" onclick={() => alterar('hvac_adicionar_terminal', { rede: rede.id, trecho: trecho.id, terminal: { id: 0, ambiente: estado.selecionado, vazao_m3h: 0, item: null, posicao: null } })}>Adicionar</button>
    </div>
    <table class="tabela">
      <thead><tr><th>Ambiente</th><th class="num" title="Zero com ambiente = a parte do ambiente">Vazão dig.</th><th class="num">Vazão m³/h</th><th>Modelo sugerido</th><th></th></tr></thead>
      <tbody>
        {#each trecho.terminais as term, i}
          {@const s = selecoes.find((x) => x.terminal === term.id)}
          <tr>
            <td>
              <select class="input h-7" value={term.ambiente === null ? '' : String(term.ambiente)} onchange={(e) => mudarTrecho(trecho, (c) => (c.terminais[i].ambiente = e.currentTarget.value ? Number(e.currentTarget.value) : null))}>
                <option value="">(vazão digitada)</option>
                {#each ambientes as a}<option value={String(a.id)}>{a.nome}</option>{/each}
              </select>
            </td>
            <td class="w-24"><CampoNumero valor={term.vazao_m3h} casas={0} min={0} classe="h-7" aoMudar={(v) => mudarTrecho(trecho, (c) => (c.terminais[i].vazao_m3h = v ?? 0))} /></td>
            <td class="num">{br(s?.vazao_m3h)}</td>
            <td class="t-legenda">{s?.selecao.item ? `${s.selecao.item.fabricante} ${s.selecao.item.modelo} (${br(s.selecao.oferecido)} m³/h)` : 'sem modelo no cadastro'}</td>
            <td><button class="btn btn-sm btn-fantasma" onclick={() => alterar('hvac_excluir_terminal', { rede: rede.id, trecho: trecho.id, id: term.id })}>✕</button></td>
          </tr>
        {:else}
          <tr><td colspan="5" class="text-texto-3">Sem terminais: a vazão vem dos trechos seguintes ou da digitada.</td></tr>
        {/each}
      </tbody>
    </table>
    <div class="mt-3 flex flex-wrap gap-4 t-texto">
      <label class="flex items-center gap-2"><input type="checkbox" checked={trecho.isolamento_termico} onchange={(e) => mudarTrecho(trecho, (c) => (c.isolamento_termico = e.currentTarget.checked))} /> Isolamento térmico</label>
      <label class="flex items-center gap-2"><input type="checkbox" checked={trecho.isolamento_acustico} onchange={(e) => mudarTrecho(trecho, (c) => (c.isolamento_acustico = e.currentTarget.checked))} /> Isolamento acústico</label>
      {#if trecho.percurso.length >= 2}
        <button class="btn btn-sm" onclick={() => mudarTrecho(trecho, (c) => (c.percurso = []))}>Apagar o desenho (usar o comprimento digitado)</button>
      {/if}
      <button class="btn btn-sm btn-perigo ml-auto" onclick={() => alterar('hvac_excluir_trecho', { rede: rede.id, id: trecho.id })}>Excluir trecho</button>
    </div>
  </section>
  <section>
    <div class="mb-2 flex items-center gap-2">
      <h3 class="t-cartao font-semibold">Perdas localizadas</h3>
      <select class="input ml-auto h-7 w-56" bind:value={preset}>{#each PRESETS as [n, c]}<option value={n}>{n} (Co {br(c, 2)})</option>{/each}</select>
      <button class="btn btn-sm" onclick={() => mudarTrecho(trecho, (c) => c.singularidades.push({ nome: preset, coeficiente: PRESETS.find(([n]) => n === preset)![1], quantidade: 1 }))}>Adicionar</button>
    </div>
    <table class="tabela">
      <thead><tr><th>Peça</th><th class="num">Co</th><th class="num">Qtd.</th><th></th></tr></thead>
      <tbody>
        {#each trecho.singularidades as sg, i}
          <tr>
            <td><input class="input h-7" value={sg.nome} onchange={(e) => mudarTrecho(trecho, (c) => (c.singularidades[i].nome = e.currentTarget.value))} /></td>
            <td class="w-20"><CampoNumero valor={sg.coeficiente} min={0} classe="h-7" aoMudar={(v) => mudarTrecho(trecho, (c) => (c.singularidades[i].coeficiente = v ?? 0))} /></td>
            <td class="w-16"><CampoNumero valor={sg.quantidade} casas={0} min={0} classe="h-7" aoMudar={(v) => mudarTrecho(trecho, (c) => (c.singularidades[i].quantidade = v ?? 0))} /></td>
            <td><button class="btn btn-sm btn-fantasma" onclick={() => mudarTrecho(trecho, (c) => c.singularidades.splice(i, 1))}>✕</button></td>
          </tr>
        {:else}
          <tr><td colspan="4" class="text-texto-3">Nenhuma.</td></tr>
        {/each}
      </tbody>
    </table>
    <p class="mt-2 t-legenda text-texto-3">Coeficientes de partida típicos; confira com o catálogo da peça.</p>
  </section>
</div>
