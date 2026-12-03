<!-- Editar uma regra por tipo de uso. Os três níveis de Fp e Fa ficam lado a lado; campo vazio =
     a norma não dá esse valor. "Conferida" é a marca do responsável técnico. -->
<script lang="ts">
  import { untrack } from 'svelte';
  import Modal from '$lib/ui/Modal.svelte';
  import type { CategoriaUso, Pressao } from '../gerado/api';
  import { alterar, estado } from '../estado.svelte';
  import CampoNumero from './CampoNumero.svelte';

  let { regra, fechar }: { regra: CategoriaUso; fechar: () => void } = $props();

  // a cópia que a tela edita (o original fica no painel até salvar)
  let r = $state<CategoriaUso>(untrack(() => JSON.parse(JSON.stringify(regra))));
  let aberto = $state(true);
  const nova = untrack(() => !regra.id);
  const emUso = $derived(estado.painel!.projeto.ambientes.some((a) => a.tipo_uso === regra.id));

  $effect(() => {
    if (!aberto) fechar();
  });

  /** Lista de três níveis: preenche com o valor digitado; tudo vazio = lista vazia. */
  function nivel(lista: number[], i: number, v: number | null): number[] {
    const n = [lista[0] ?? null, lista[1] ?? null, lista[2] ?? null] as (number | null)[];
    n[i] = v;
    if (n.every((x) => x === null)) return [];
    // o nível sem valor repete o anterior, para não deixar a lista pela metade
    for (let k = 0; k < 3; k++) if (n[k] === null) n[k] = n[k - 1] ?? n.find((x) => x !== null) ?? 0;
    return n as number[];
  }

  function idDoNome(nome: string) {
    return nome.normalize('NFD').replace(/[̀-ͯ]/g, '').toLowerCase().replace(/[^a-z0-9]+/g, '_').replace(/^_|_$/g, '');
  }

  async function salvar() {
    if (nova) r.id = idDoNome(r.nome);
    if (await alterar('hvac_salvar_categoria', { categoria: r }, 'Regra salva')) aberto = false;
  }

  async function excluir() {
    if (confirm(`Excluir a regra "${regra.nome}"?`) && (await alterar('hvac_excluir_categoria', { id: regra.id }, 'Regra excluída'))) aberto = false;
  }

  const opcional = (v: number | null) => v;
</script>

<Modal bind:aberto titulo={nova ? 'Nova regra' : `Regra: ${regra.nome}`} largura="max-w-3xl" onenviar={salvar}>
  <div class="grid grid-cols-6 gap-3">
    <label class="col-span-3"><span class="rotulo">Nome</span><input class="input" bind:value={r.nome} /></label>
    <label class="col-span-3"><span class="rotulo">Grupo</span><input class="input" bind:value={r.grupo} /></label>
    {#each [0, 1, 2] as i}
      <label><span class="rotulo">Fp nível {i + 1} (L/s·pessoa)</span><CampoNumero valor={r.fp_l_s_pessoa[i] ?? null} vazio min={0} aoMudar={(v) => (r.fp_l_s_pessoa = nivel(r.fp_l_s_pessoa, i, v))} /></label>
    {/each}
    {#each [0, 1, 2] as i}
      <label><span class="rotulo">Fa nível {i + 1} (L/s·m²)</span><CampoNumero valor={r.fa_l_s_m2[i] ?? null} vazio min={0} aoMudar={(v) => (r.fa_l_s_m2 = nivel(r.fa_l_s_m2, i, v))} /></label>
    {/each}
    <label class="col-span-2"><span class="rotulo">Ar externo mínimo (m³/h·pessoa)</span><CampoNumero valor={r.ar_minimo_m3h_pessoa} vazio min={0} aoMudar={(v) => (r.ar_minimo_m3h_pessoa = opcional(v))} /></label>
    <label class="col-span-2"><span class="rotulo">Ar externo mínimo (m³/h·m²)</span><CampoNumero valor={r.ar_externo_m3h_m2} vazio min={0} aoMudar={(v) => (r.ar_externo_m3h_m2 = v)} /></label>
    <label class="col-span-2"><span class="rotulo">Vazão total mínima (m³/h·m²)</span><CampoNumero valor={r.ar_total_m3h_m2} vazio min={0} aoMudar={(v) => (r.ar_total_m3h_m2 = v)} /></label>
    <label class="col-span-2"><span class="rotulo">Exaustão (m³/h·m²)</span><CampoNumero valor={r.exaustao_m3h_m2} vazio min={0} aoMudar={(v) => (r.exaustao_m3h_m2 = v)} /></label>
    <label class="col-span-2"><span class="rotulo">Exaustão (renovações/h)</span><CampoNumero valor={r.exaustao_renovacoes_h} vazio min={0} aoMudar={(v) => (r.exaustao_renovacoes_h = v)} /></label>
    <label class="col-span-2">
      <span class="rotulo">Pressão</span>
      <select class="input" bind:value={r.pressao}>
        {#each ['indiferente', 'positiva', 'negativa'] as Pressao[] as pr}<option value={pr}>{pr}</option>{/each}
      </select>
    </label>
    <label class="col-span-2"><span class="rotulo">Filtragem</span><input class="input" bind:value={r.filtragem} /></label>
    <label class="col-span-2"><span class="rotulo">m² por pessoa (sugestão)</span><CampoNumero valor={r.m2_por_pessoa} min={0} aoMudar={(v) => (r.m2_por_pessoa = v ?? 0)} /></label>
    <label class="col-span-2"><span class="rotulo">Iluminação (W/m², sugestão)</span><CampoNumero valor={r.iluminacao_w_m2} min={0} aoMudar={(v) => (r.iluminacao_w_m2 = v ?? 0)} /></label>
    <label class="col-span-6"><span class="rotulo">Fonte (norma, edição, tabela)</span><input class="input" bind:value={r.fonte} /></label>
    <label class="col-span-6"><span class="rotulo">Observação</span><input class="input" bind:value={r.observacao} /></label>
    <label class="col-span-6 flex items-center gap-2 t-texto">
      <input type="checkbox" bind:checked={r.conferido} /> Conferi estes valores com o texto da norma em vigor
    </label>
  </div>
  {#snippet rodape()}
    {#if !nova}<button class="btn btn-perigo mr-auto" disabled={emUso} title={emUso ? 'Há ambientes com este tipo de uso' : ''} onclick={excluir}>Excluir</button>{/if}
    <button class="btn" onclick={() => (aberto = false)}>Cancelar</button>
    <button class="btn btn-primario" onclick={salvar}>Salvar</button>
  {/snippet}
</Modal>
