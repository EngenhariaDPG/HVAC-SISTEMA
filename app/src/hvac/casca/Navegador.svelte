<!-- O Navegador do projeto, à esquerda (como o do Revit): os documentos do projeto, os ambientes, as
     redes de dutos com os trechos, os sistemas centrais e as camadas do DXF. Clicar seleciona (e o
     painel Propriedades mostra) ou abre o documento no centro. Cada grupo abre e fecha. -->
<script lang="ts">
  import { estado, alterar, abrirVista, selecionarAmbiente, selecionarTrecho, type Vista } from '../estado.svelte';
  import { br } from '../formato';

  const p = $derived(estado.painel!);
  const resultados = $derived(new Map(p.resultado.ambientes.map((r) => [r.id, r])));
  const camadas = $derived([...new Set(estado.planta?.camadas ?? [])].sort());
  const ocultas = $derived(new Set(estado.planta?.camadas_ocultas ?? []));

  // grupos abertos (começam abertos os de uso diário)
  let aberto = $state<Record<string, boolean>>({ documentos: true, ambientes: true, redes: true, centrais: true, camadas: false });
  // redes com a lista de trechos aberta
  let redesAbertas = $state<Record<number, boolean>>({});

  const DOCUMENTOS: [Vista, string][] = [
    ['planta', 'Planta'],
    ['obra', 'Dados da obra'],
    ['resultados', 'Resultados'],
    ['especiais', 'Escadas e cozinhas'],
    ['centrais', 'VRF e água gelada'],
    ['folhas', 'Folhas'],
    ['memorial', 'Memorial'],
    ['simulacao', 'Simulação'],
    ['cadastro', 'Cadastro'],
  ];

  /** Seleciona o ambiente e traz a planta para o centro (onde ele aparece destacado). */
  function irAmbiente(id: number) {
    selecionarAmbiente(id);
    abrirVista('planta');
  }

  function alternarCamada(c: string) {
    const s = new Set(ocultas);
    if (s.has(c)) s.delete(c);
    else s.add(c);
    alterar('hvac_camadas_ocultas', { camadas: [...s] });
  }
</script>

{#snippet titulo(chave: string, texto: string, n?: number)}
  <button class="flex w-full items-center gap-1 px-2 py-1.5 text-left t-legenda font-semibold tracking-wide text-texto-2 uppercase hover:text-texto" onclick={() => (aberto[chave] = !aberto[chave])}>
    <span class="w-3 text-texto-3">{aberto[chave] ? '▾' : '▸'}</span>{texto}{#if n !== undefined}<span class="ml-auto font-normal text-texto-3">{n}</span>{/if}
  </button>
{/snippet}

<div class="flex flex-col py-1 t-texto">
  {@render titulo('documentos', 'Documentos')}
  {#if aberto.documentos}
    {#each DOCUMENTOS as [v, nome]}
      <button class="item {estado.vista === v ? 'ativo' : ''}" onclick={() => abrirVista(v)}>{nome}</button>
    {/each}
  {/if}

  {@render titulo('ambientes', 'Ambientes', p.projeto.ambientes.length)}
  {#if aberto.ambientes}
    {#each p.projeto.ambientes as a}
      {@const r = resultados.get(a.id)}
      <button class="item flex justify-between gap-2 {estado.foco === 'ambiente' && estado.selecionado === a.id ? 'ativo' : ''}" onclick={() => irAmbiente(a.id)}>
        <span class="truncate">{a.nome}</span>
        {#if r?.carga}<span class="shrink-0 t-legenda text-texto-3">{br(r.carga.pico.tr, 2)} TR</span>{/if}
      </button>
    {:else}
      <p class="px-6 py-1 t-legenda text-texto-3">Nenhum. Aba Arquitetura → Ambiente, e clique os cantos na planta.</p>
    {/each}
  {/if}

  {@render titulo('redes', 'Redes de dutos', p.projeto.redes.length)}
  {#if aberto.redes}
    {#each p.projeto.redes as r}
      <button class="item flex items-center gap-1 {estado.rede === r.id && estado.trecho === null ? 'ativo' : ''}" onclick={() => { redesAbertas[r.id] = !redesAbertas[r.id]; selecionarTrecho(r.id, null); }}>
        <span class="w-3 text-texto-3">{redesAbertas[r.id] ? '▾' : '▸'}</span><span class="truncate">{r.nome}</span>
      </button>
      {#if redesAbertas[r.id]}
        {#each r.trechos as t}
          <button class="item pl-10 {estado.foco === 'trecho' && estado.trecho === t.id ? 'ativo' : ''}" onclick={() => { selecionarTrecho(r.id, t.id); abrirVista('planta'); }}>Trecho {t.nome}</button>
        {/each}
      {/if}
    {:else}
      <p class="px-6 py-1 t-legenda text-texto-3">Nenhuma. Aba Dutos → Tabela de dutos → Nova rede.</p>
    {/each}
  {/if}

  {@render titulo('centrais', 'Sistemas centrais', p.projeto.vrf.length + p.projeto.agua_gelada.length)}
  {#if aberto.centrais}
    {#each p.projeto.vrf as s}<button class="item" onclick={() => abrirVista('centrais')}>{s.nome} <span class="t-legenda text-texto-3">VRF</span></button>{/each}
    {#each p.projeto.agua_gelada as s}<button class="item" onclick={() => abrirVista('centrais')}>{s.nome} <span class="t-legenda text-texto-3">água gelada</span></button>{/each}
  {/if}

  {#if camadas.length}
    {@render titulo('camadas', 'Camadas do DXF', camadas.length)}
    {#if aberto.camadas}
      {#each camadas as c}
        <label class="flex items-center gap-2 px-6 py-0.5"><input type="checkbox" checked={!ocultas.has(c)} onchange={() => alternarCamada(c)} />{c || '(sem camada)'}</label>
      {/each}
    {/if}
  {/if}
</div>

<style>
  /* uma linha da árvore: recuada sob o título do grupo, destacada quando é a escolhida */
  .item {
    display: block;
    width: 100%;
    padding: 0.25rem 0.75rem 0.25rem 1.5rem;
    text-align: left;
    color: var(--color-texto-2);
    border-radius: 2px;
  }
  .item:hover {
    background: var(--color-superficie-2);
    color: var(--color-texto);
  }
  .item.ativo {
    background: var(--color-acento-suave);
    color: var(--color-acento);
  }
</style>
