<!-- O painel de baixo: as tabelas do projeto (ambientes, equipamentos, dutos) e os alertas, em abas.
     Selecionar uma linha seleciona o item na planta e nas Propriedades. A borda de cima arrasta para
     mudar a altura; o botão ▾ recolhe o painel (fica só a linha das abas). -->
<script lang="ts">
  import { estado, type AbaInferior } from '../estado.svelte';
  import Alertas from '../ui/Alertas.svelte';
  import TelaAmbientes from '../telas/Ambientes.svelte';
  import TelaEquipamentos from '../telas/Equipamentos.svelte';
  import TelaRedes from '../telas/Redes.svelte';

  const alertas = $derived(estado.painel?.resultado.alertas ?? []);
  const erros = $derived(alertas.filter((a) => a.gravidade === 'erro').length);

  const ABAS: [AbaInferior, string][] = [
    ['ambientes', 'Ambientes'],
    ['equipamentos', 'Equipamentos'],
    ['dutos', 'Dutos'],
    ['alertas', 'Alertas'],
  ];

  function escolher(a: AbaInferior) {
    // clicar na aba aberta recolhe; em outra, abre nela
    if (estado.inferior.aberto && estado.inferior.aba === a) estado.inferior.aberto = false;
    else {
      estado.inferior.aba = a;
      estado.inferior.aberto = true;
    }
  }

  // arrastar a borda de cima muda a altura (entre 120 px e 70 % da janela)
  let arrasto: { y: number; altura: number } | null = null;
  function apertar(e: MouseEvent) {
    arrasto = { y: e.clientY, altura: estado.inferior.altura };
    e.preventDefault();
  }
  function mover(e: MouseEvent) {
    if (!arrasto) return;
    const max = window.innerHeight * 0.7;
    estado.inferior.altura = Math.min(max, Math.max(120, arrasto.altura + arrasto.y - e.clientY));
  }
</script>

<svelte:window onmousemove={mover} onmouseup={() => (arrasto = null)} />

<section class="flex shrink-0 flex-col border-t border-borda bg-superficie" style:height={estado.inferior.aberto ? `${estado.inferior.altura}px` : 'auto'}>
  {#if estado.inferior.aberto}
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="h-1 shrink-0 cursor-row-resize hover:bg-acento-suave" onmousedown={apertar} title="Arraste para mudar a altura"></div>
  {/if}
  <div class="flex shrink-0 items-center gap-0.5 border-b border-borda px-2">
    {#each ABAS as [id, nome]}
      <button
        class="border-b-2 px-3 py-1.5 t-texto {estado.inferior.aberto && estado.inferior.aba === id ? 'border-acento text-texto' : 'border-transparent text-texto-2 hover:text-texto'}"
        onclick={() => escolher(id)}
      >
        {nome}{#if id === 'alertas'}<span class="ml-1.5 rounded-full px-1.5 t-legenda {erros ? 'bg-perigo text-white' : alertas.length ? 'bg-alerta/20 text-alerta' : 'text-texto-3'}">{alertas.length}</span>{/if}
      </button>
    {/each}
    <button class="btn btn-sm btn-fantasma ml-auto" title={estado.inferior.aberto ? 'Recolher' : 'Abrir'} onclick={() => (estado.inferior.aberto = !estado.inferior.aberto)}>{estado.inferior.aberto ? '▾' : '▴'}</button>
  </div>
  {#if estado.inferior.aberto}
    <div class="min-h-0 flex-1 overflow-auto">
      {#if estado.inferior.aba === 'ambientes'}
        <TelaAmbientes />
      {:else if estado.inferior.aba === 'equipamentos'}
        <TelaEquipamentos />
      {:else if estado.inferior.aba === 'dutos'}
        <TelaRedes />
      {:else}
        <Alertas />
      {/if}
    </div>
  {/if}
</section>
