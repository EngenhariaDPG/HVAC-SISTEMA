<!-- A janela do Eng HVAC, no formato do Revit: a faixa de cima com as abas das etapas
     (`casca/Faixa`), o Navegador do projeto à esquerda, a planta (ou o documento aberto) no centro,
     as Propriedades do item selecionado à direita e as tabelas e os alertas embaixo
     (`casca/PainelInferior`). As telas de cada documento ficam em `telas/`. -->
<script lang="ts">
  import { onMount } from 'svelte';
  import Toasts from '$lib/ui/Toasts.svelte';
  import { estado, iniciar, alterar, novoProjeto, abrirProjeto, salvarProjeto, abrirVista, type Vista } from './estado.svelte';
  import Faixa from './casca/Faixa.svelte';
  import Navegador from './casca/Navegador.svelte';
  import Propriedades from './casca/Propriedades.svelte';
  import PainelInferior from './casca/PainelInferior.svelte';
  import TelaProjeto from './telas/Projeto.svelte';
  import TelaPlanta from './telas/Planta.svelte';
  import TelaResultados from './telas/Resultados.svelte';
  import TelaMemorial from './telas/Memorial.svelte';
  import TelaCadastro from './telas/Cadastro.svelte';
  import TelaFolhas from './telas/Folhas.svelte';
  import TelaSimulacao from './telas/Simulacao.svelte';
  import TelaEspeciais from './telas/Especiais.svelte';
  import TelaCentrais from './telas/Centrais.svelte';
  import ImportarIfc from './ui/ImportarIfc.svelte';
  import type { ResumoIfc } from './gerado/api';
  import { chamar, escolherArquivo, FILTRO_IFC } from './api';
  import { tratarErro } from '$lib/canal';

  // o Navegador (esquerda) e as Propriedades (direita) recolhem para a planta ganhar espaço
  let navegador = $state(true);
  let propriedades = $state(true);

  /** Nome de cada documento, para o título do centro. */
  const NOMES: Record<Vista, string> = {
    planta: 'Planta',
    obra: 'Dados da obra',
    resultados: 'Resultados',
    especiais: 'Escadas e cozinhas',
    centrais: 'VRF e água gelada',
    simulacao: 'Simulação EnergyPlus',
    folhas: 'Folhas',
    memorial: 'Memorial',
    cadastro: 'Cadastro',
  };
  let ifc = $state<{ caminho: string; resumo: ResumoIfc } | null>(null);

  /** Escolhe o IFC e lê os pavimentos; a janela de importação faz o resto. */
  async function importarIfc() {
    const caminho = await escolherArquivo('Importar modelo IFC', FILTRO_IFC);
    if (!caminho) return;
    try {
      ifc = { caminho, resumo: await chamar('hvac_ler_ifc', { caminho }) };
    } catch (e) {
      tratarErro(e);
    }
  }

  const p = $derived(estado.painel);

  onMount(() => {
    iniciar();
  });

  /** Atalhos de teclado do programa (os de texto ficam com o campo em edição). */
  function teclado(e: KeyboardEvent) {
    const emCampo = e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement || e.target instanceof HTMLSelectElement;
    if (!e.ctrlKey && !e.metaKey) return;
    const k = e.key.toLowerCase();
    if (k === 's') {
      e.preventDefault();
      salvarProjeto(e.shiftKey);
    } else if (k === 'o') {
      e.preventDefault();
      abrirProjeto();
    } else if (k === 'n') {
      e.preventDefault();
      novoProjeto();
    } else if (!emCampo && k === 'z' && !e.shiftKey) {
      e.preventDefault();
      if (p?.desfazer) alterar('hvac_desfazer', {});
    } else if (!emCampo && (k === 'y' || (k === 'z' && e.shiftKey))) {
      e.preventDefault();
      if (p?.refazer) alterar('hvac_refazer', {});
    }
  }
</script>

<svelte:window onkeydown={teclado} />

<div class="flex h-full flex-col">
  <Faixa {importarIfc} />

  <div class="flex min-h-0 flex-1">
    <!-- esquerda: o Navegador do projeto -->
    {#if p}
      {#if navegador}
        <aside class="flex w-60 shrink-0 flex-col border-r border-borda bg-superficie">
          <div class="card-titulo shrink-0 rounded-none">
            <span>Navegador</span>
            <button class="btn btn-sm btn-fantasma" title="Recolher" onclick={() => (navegador = false)}>«</button>
          </div>
          <div class="min-h-0 flex-1 overflow-y-auto"><Navegador /></div>
        </aside>
      {:else}
        <button class="w-6 shrink-0 border-r border-borda bg-superficie t-legenda text-texto-3 hover:text-texto" title="Mostrar o Navegador" onclick={() => (navegador = true)}>»</button>
      {/if}
    {/if}

    <!-- centro: a planta ou o documento aberto, e as tabelas embaixo -->
    <div class="flex min-w-0 flex-1 flex-col">
      {#if p && estado.vista !== 'planta'}
        <div class="flex h-8 shrink-0 items-center gap-2 border-b border-borda bg-superficie px-3 t-texto">
          <button class="btn btn-sm btn-fantasma" onclick={() => abrirVista('planta')}>← Planta</button>
          <span class="font-medium">{NOMES[estado.vista]}</span>
        </div>
      {/if}
      <main class="min-h-0 flex-1 overflow-hidden">
        {#if !p}
          <div class="p-6 t-texto text-texto-3">Carregando…</div>
        {:else if estado.vista === 'planta'}
          <TelaPlanta />
        {:else if estado.vista === 'obra'}
          <TelaProjeto />
        {:else if estado.vista === 'resultados'}
          <TelaResultados />
        {:else if estado.vista === 'especiais'}
          <TelaEspeciais />
        {:else if estado.vista === 'centrais'}
          <TelaCentrais />
        {:else if estado.vista === 'simulacao'}
          <TelaSimulacao />
        {:else if estado.vista === 'folhas'}
          <TelaFolhas />
        {:else if estado.vista === 'memorial'}
          <TelaMemorial />
        {:else}
          <TelaCadastro />
        {/if}
      </main>
      {#if p}<PainelInferior />{/if}
    </div>

    <!-- direita: as Propriedades do que está selecionado -->
    {#if p}
      {#if propriedades}
        <aside class="relative w-[360px] shrink-0 border-l border-borda bg-superficie">
          <Propriedades />
          <button class="btn btn-sm btn-fantasma absolute top-1.5 right-1" title="Recolher" onclick={() => (propriedades = false)}>»</button>
        </aside>
      {:else}
        <button class="w-6 shrink-0 border-l border-borda bg-superficie t-legenda text-texto-3 hover:text-texto" title="Mostrar as Propriedades" onclick={() => (propriedades = true)}>«</button>
      {/if}
    {/if}
  </div>
</div>

{#if ifc}
  <ImportarIfc caminho={ifc.caminho} resumo={ifc.resumo} fechar={() => (ifc = null)} />
{/if}

<Toasts />
