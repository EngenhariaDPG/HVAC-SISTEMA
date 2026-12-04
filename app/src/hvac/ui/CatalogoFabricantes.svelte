<!-- Catálogo de fabricantes: procura nos modelos que vêm com o programa (PBE/Inmetro e manuais de
     projeto) e copia os escolhidos para o cadastro do usuário. A busca roda no núcleo; a tela só
     manda o filtro e mostra a resposta. -->
<script lang="ts">
  import Modal from '$lib/ui/Modal.svelte';
  import type { Cadastro, FiltroCatalogo, ItemCatalogo, ResultadoCatalogo } from '../gerado/api';
  import { chamar } from '../api';
  import { br } from '../formato';
  import { tratarErro } from '$lib/canal';
  import { toast } from '$lib/toast.svelte';
  import { recarregar } from '../estado.svelte';

  let { aberto = $bindable(false), aoImportar }: { aberto?: boolean; aoImportar: (c: Cadastro) => void } = $props();

  // capacidade digitada em TR na tela (é como o projetista pensa); o núcleo filtra em kcal/h
  const KCAL_H_POR_TR = 3024;
  let texto = $state('');
  let fabricante = $state('');
  let categoria = $state('');
  let trMin = $state('');
  let trMax = $state('');
  let resultado = $state<ResultadoCatalogo | null>(null);
  let marcados = $state<Set<string>>(new Set());
  let detalhe = $state<ItemCatalogo | null>(null);

  /** Número digitado com vírgula ou ponto; vazio = sem limite. */
  const tr = (s: string) => {
    const v = parseFloat(s.replace(',', '.'));
    return Number.isFinite(v) && v > 0 ? v * KCAL_H_POR_TR : 0;
  };

  // procura de novo a cada mudança do filtro (com uma pequena espera enquanto digita)
  $effect(() => {
    if (!aberto) return;
    const filtro: FiltroCatalogo = { texto, fabricante, categoria, capacidade_min: tr(trMin), capacidade_max: tr(trMax), limite: 300 };
    const t = setTimeout(() => {
      chamar('hvac_catalogo', { filtro }).then((r) => (resultado = r)).catch(tratarErro);
    }, 150);
    return () => clearTimeout(t);
  });

  function marcar(chave: string) {
    const novo = new Set(marcados);
    if (novo.has(chave)) novo.delete(chave);
    else novo.add(chave);
    marcados = novo;
  }

  async function importar() {
    try {
      const c = await chamar('hvac_importar_catalogo', { chaves: [...marcados] });
      await recarregar();
      aoImportar(c);
      toast.ok('Copiado para o cadastro (o que já estava lá ficou como estava)');
      marcados = new Set();
    } catch (e) {
      tratarErro(e);
    }
  }

  const fonte = (id: string) => resultado?.fontes.find((f) => f.id === id);
</script>

<Modal bind:aberto titulo="Catálogo de fabricantes" largura="max-w-6xl">
  <div class="grid grid-cols-12 gap-2">
    <label class="col-span-4"><span class="rotulo">Procurar (modelo, linha, marca)</span>
      <input class="input" placeholder="ex.: V8 380, hi-wall 12000, ARUN" bind:value={texto} /></label>
    <label class="col-span-3"><span class="rotulo">Fabricante</span>
      <select class="input" bind:value={fabricante}>
        <option value="">Todos</option>
        {#each resultado?.fabricantes ?? [] as f}<option value={f}>{f}</option>{/each}
      </select></label>
    <label class="col-span-3"><span class="rotulo">Categoria</span>
      <select class="input" bind:value={categoria}>
        <option value="">Todas</option>
        {#each resultado?.categorias ?? [] as c}<option value={c}>{c}</option>{/each}
      </select></label>
    <label class="col-span-1"><span class="rotulo">TR mín.</span><input class="input" inputmode="decimal" bind:value={trMin} /></label>
    <label class="col-span-1"><span class="rotulo">TR máx.</span><input class="input" inputmode="decimal" bind:value={trMax} /></label>
  </div>

  <div class="mt-3 max-h-[50vh] overflow-y-auto border border-borda">
    <table class="tabela">
      <thead><tr><th></th><th>Fabricante</th><th>Linha</th><th>Modelo</th><th class="num">kcal/h</th><th class="num">TR</th><th class="num">kW</th><th class="num">Entrada (kW)</th><th>Líquido / gás</th></tr></thead>
      <tbody>
        {#each resultado?.itens ?? [] as i (i.chave)}
          <tr class="clicavel {detalhe?.chave === i.chave ? 'selecionada' : ''}" onclick={() => (detalhe = i)}>
            <td><input type="checkbox" checked={marcados.has(i.chave)} onclick={(e) => { e.stopPropagation(); marcar(i.chave); }} aria-label="Marcar {i.item.modelo}" /></td>
            <td>{i.item.fabricante}</td><td>{i.linha}</td><td class="font-mono">{i.item.modelo}</td>
            <td class="num">{br(i.item.capacidade_kcal_h)}</td><td class="num">{br(i.item.capacidade_kcal_h / KCAL_H_POR_TR, 2)}</td>
            <td class="num">{br(i.item.capacidade_kcal_h / 860, 1)}</td><td class="num">{br(i.item.potencia_w / 1000, 2)}</td>
            <td>{i.item.tubo_liquido}{i.item.tubo_succao ? ` / ${i.item.tubo_succao}` : ''}</td>
          </tr>
        {:else}
          <tr><td colspan="9" class="p-6 text-center text-texto-3">Nenhum modelo com esse filtro.</td></tr>
        {/each}
      </tbody>
    </table>
  </div>
  <p class="mt-1 t-legenda text-texto-3">
    {#if resultado}{resultado.total} modelo(s){resultado.total > resultado.itens.length ? `, mostrando os ${resultado.itens.length} primeiros: refine a busca` : ''}.{/if}
    Os números vêm de documentos públicos; confira no manual do fabricante antes de usar no projeto.
  </p>

  {#if detalhe}
    {@const f = fonte(detalhe.fonte)}
    <div class="mt-3 rounded border border-borda bg-superficie-2 p-3 t-legenda">
      <div class="font-semibold">{detalhe.item.fabricante} {detalhe.item.modelo} — {detalhe.linha}</div>
      <div class="mt-1 text-texto-2">{detalhe.item.observacao}</div>
      {#if detalhe.item.vrf.total_max_m || detalhe.item.vrf.faixas.length}
        {@const v = detalhe.item.vrf}
        <!-- zero = o documento não dá esse limite -->
        {@const m = (x: number) => (x ? `${br(x)} m` : '—')}
        <div class="mt-1 text-texto-2">
          Limites: total {m(v.total_max_m)} · maior {m(v.maior_max_m)} · após a 1ª derivação {m(v.apos_primeira_max_m)} · desnível {m(v.desnivel_max_m)} ·
          {v.faixas.length ? `${v.faixas.length} faixas de diâmetro` : 'sem tabela de diâmetros (preencha no cadastro)'}
        </div>
      {/if}
      {#if detalhe.item.comprimento_max_m}
        <div class="mt-1 text-texto-2">Linha: até {br(detalhe.item.comprimento_max_m)} m · desnível até {br(detalhe.item.desnivel_max_m)} m</div>
      {/if}
      {#if detalhe.item.vazao_agua_m3h}
        <div class="mt-1 text-texto-2">Água: {br(detalhe.item.vazao_agua_m3h, 1)} m³/h · perda {br(detalhe.item.perda_agua_kpa, 1)} kPa</div>
      {/if}
      {#if f}<div class="mt-1 text-texto-3">Fonte: {f.documento} (consultado em {f.consultado_em}) — <span class="font-mono">{f.url}</span></div>{/if}
    </div>
  {/if}

  {#snippet rodape()}
    <span class="mr-auto t-legenda text-texto-3">{marcados.size} marcado(s)</span>
    <button class="btn" onclick={() => (marcados = new Set())} disabled={!marcados.size}>Limpar</button>
    <button class="btn btn-primario" onclick={importar} disabled={!marcados.size}>Copiar para o meu cadastro</button>
  {/snippet}
</Modal>
