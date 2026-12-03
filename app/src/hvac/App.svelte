<!-- A janela do Eng HVAC: barra de cima (arquivo, desfazer), etapas à esquerda, a tela da etapa no
     meio e os alertas à direita. A tela de cada etapa fica em `telas/`. -->
<script lang="ts">
  import { onMount } from 'svelte';
  import Toasts from '$lib/ui/Toasts.svelte';
  import { estado, iniciar, alterar, novoProjeto, abrirProjeto, salvarProjeto, importarPlanilha, type Tela } from './estado.svelte';
  import { br } from './formato';
  import Alertas from './ui/Alertas.svelte';
  import TelaProjeto from './telas/Projeto.svelte';
  import TelaPlanta from './telas/Planta.svelte';
  import TelaAmbientes from './telas/Ambientes.svelte';
  import TelaResultados from './telas/Resultados.svelte';
  import TelaMemorial from './telas/Memorial.svelte';
  import TelaCadastro from './telas/Cadastro.svelte';
  import TelaEquipamentos from './telas/Equipamentos.svelte';
  import TelaRedes from './telas/Redes.svelte';
  import TelaFolhas from './telas/Folhas.svelte';
  import TelaSimulacao from './telas/Simulacao.svelte';
  import TelaEspeciais from './telas/Especiais.svelte';
  import TelaCentrais from './telas/Centrais.svelte';
  import ImportarIfc from './ui/ImportarIfc.svelte';
  import type { ResumoIfc } from './gerado/api';
  import { chamar, escolherArquivo, FILTRO_IFC } from './api';
  import { tratarErro } from '$lib/canal';

  const etapas: { id: Tela; nome: string; atalho: string }[] = [
    { id: 'projeto', nome: 'Projeto e normas', atalho: '1' },
    { id: 'planta', nome: 'Planta', atalho: '2' },
    { id: 'ambientes', nome: 'Ambientes', atalho: '3' },
    { id: 'equipamentos', nome: 'Equipamentos', atalho: '4' },
    { id: 'redes', nome: 'Redes de dutos', atalho: '5' },
    { id: 'especiais', nome: 'Exaustão e pressurização', atalho: '' },
    { id: 'centrais', nome: 'VRF e água gelada', atalho: '' },
    { id: 'resultados', nome: 'Resultados', atalho: '6' },
    { id: 'simulacao', nome: 'Simulação', atalho: '7' },
    { id: 'folhas', nome: 'Folhas', atalho: '8' },
    { id: 'memorial', nome: 'Memorial', atalho: '9' },
    { id: 'cadastro', nome: 'Cadastro', atalho: '0' },
  ];

  let mostrarAlertas = $state(true);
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
  const nomeArquivo = $derived(p?.caminho ? p.caminho.split(/[\\/]/).pop() : 'Projeto sem nome');
  const erros = $derived(p?.resultado.alertas.filter((a) => a.gravidade === 'erro').length ?? 0);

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
    } else if (/^[0-9]$/.test(k)) {
      // Ctrl+1 a Ctrl+9 e Ctrl+0 (a décima etapa)
      e.preventDefault();
      estado.tela = etapas.filter((et) => et.atalho)[(Number(k) + 9) % 10].id;
    }
  }
</script>

<svelte:window onkeydown={teclado} />

<div class="flex h-full flex-col">
  <header class="flex h-11 shrink-0 items-center gap-2 border-b border-borda bg-barra px-3">
    <img src="/icone-hvac.png" alt="" width="22" height="22" />
    <span class="t-cartao font-semibold">Eng HVAC</span>
    <span class="t-legenda text-texto-3">·</span>
    <span class="t-texto text-texto-2" title={p?.caminho ?? ''}>{nomeArquivo}{p?.alterado ? ' •' : ''}</span>
    <div class="ml-4 flex gap-1">
      <button class="btn btn-sm btn-fantasma" onclick={novoProjeto} title="Ctrl+N">Novo</button>
      <button class="btn btn-sm btn-fantasma" onclick={abrirProjeto} title="Ctrl+O">Abrir</button>
      <button class="btn btn-sm btn-fantasma" onclick={() => salvarProjeto()} title="Ctrl+S">Salvar</button>
      <button class="btn btn-sm btn-fantasma" onclick={() => salvarProjeto(true)} title="Ctrl+Shift+S">Salvar como</button>
      <button class="btn btn-sm btn-fantasma" onclick={importarIfc} title="Espaços e paredes de um modelo BIM (Revit)">Importar IFC</button>
      <button class="btn btn-sm btn-fantasma" onclick={importarPlanilha} title="Planilha de carga térmica antiga (.xls ou .xlsx)">Importar planilha</button>
    </div>
    <div class="ml-2 flex gap-1 border-l border-borda pl-2">
      <button class="btn btn-sm btn-fantasma" disabled={!p?.desfazer} title={p?.desfazer ? `Desfazer: ${p.desfazer} (Ctrl+Z)` : 'Nada para desfazer'} onclick={() => alterar('hvac_desfazer', {})}>↶ Desfazer</button>
      <button class="btn btn-sm btn-fantasma" disabled={!p?.refazer} title={p?.refazer ? `Refazer: ${p.refazer} (Ctrl+Y)` : 'Nada para refazer'} onclick={() => alterar('hvac_refazer', {})}>↷ Refazer</button>
    </div>
    <div class="ml-auto flex items-center gap-4 t-texto">
      {#if p}
        <span class="text-texto-2">Simultâneo <b class="text-texto">{br(p.resultado.simultaneo.tr, 2)} TR</b> às {p.resultado.simultaneo.hora} h</span>
        <span class="text-texto-2">Soma <b class="text-texto">{br(p.resultado.soma_picos_tr, 2)} TR</b></span>
      {/if}
      <button class="btn btn-sm {erros ? 'btn-perigo' : 'btn-fantasma'}" onclick={() => (mostrarAlertas = !mostrarAlertas)}>
        Alertas {p?.resultado.alertas.length ?? 0}
      </button>
    </div>
  </header>

  <div class="flex min-h-0 flex-1">
    <nav class="flex w-48 shrink-0 flex-col gap-0.5 border-r border-borda bg-superficie p-2">
      {#each etapas as et}
        <button
          class="flex items-center justify-between rounded-[2px] px-3 py-2 text-left t-texto {estado.tela === et.id ? 'bg-acento-suave font-medium text-acento' : 'text-texto-2 hover:bg-superficie-2'}"
          onclick={() => (estado.tela = et.id)}
        >
          <span>{et.nome}</span>{#if et.atalho}<span class="kbd">Ctrl {et.atalho}</span>{/if}
        </button>
      {/each}
    </nav>

    <main class="min-w-0 flex-1 overflow-hidden">
      {#if !p}
        <div class="p-6 t-texto text-texto-3">Carregando…</div>
      {:else if estado.tela === 'projeto'}
        <TelaProjeto />
      {:else if estado.tela === 'planta'}
        <TelaPlanta />
      {:else if estado.tela === 'ambientes'}
        <TelaAmbientes />
      {:else if estado.tela === 'equipamentos'}
        <TelaEquipamentos />
      {:else if estado.tela === 'redes'}
        <TelaRedes />
      {:else if estado.tela === 'resultados'}
        <TelaResultados />
      {:else if estado.tela === 'especiais'}
        <TelaEspeciais />
      {:else if estado.tela === 'centrais'}
        <TelaCentrais />
      {:else if estado.tela === 'simulacao'}
        <TelaSimulacao />
      {:else if estado.tela === 'folhas'}
        <TelaFolhas />
      {:else if estado.tela === 'memorial'}
        <TelaMemorial />
      {:else}
        <TelaCadastro />
      {/if}
    </main>

    {#if mostrarAlertas && p}
      <aside class="w-80 shrink-0 overflow-y-auto border-l border-borda bg-superficie">
        <Alertas />
      </aside>
    {/if}
  </div>
</div>

{#if ifc}
  <ImportarIfc caminho={ifc.caminho} resumo={ifc.resumo} fechar={() => (ifc = null)} />
{/if}

<Toasts />
