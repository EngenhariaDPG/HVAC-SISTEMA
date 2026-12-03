<!-- O painel de alertas: os mesmos em todas as telas. Clicar num alerta de ambiente seleciona o
     ambiente e leva à grade de ambientes. -->
<script lang="ts">
  import { estado } from '../estado.svelte';

  const alertas = $derived(estado.painel?.resultado.alertas ?? []);

  function ir(id: number | null) {
    if (id === null) {
      estado.tela = 'projeto';
      return;
    }
    estado.selecionado = id;
    estado.tela = 'ambientes';
  }
</script>

<div class="card-titulo rounded-none">Alertas</div>
{#if alertas.length === 0}
  <p class="p-4 t-texto text-texto-3">Nenhum alerta.</p>
{:else}
  <ul class="flex flex-col">
    {#each alertas as a}
      <li>
        <button class="w-full border-b border-borda px-4 py-2.5 text-left t-texto hover:bg-superficie-2" onclick={() => ir(a.ambiente)}>
          <span class="mr-1 t-legenda font-semibold uppercase {a.gravidade === 'erro' ? 'text-perigo' : 'text-alerta'}">{a.gravidade}</span>
          {a.mensagem}
        </button>
      </li>
    {/each}
  </ul>
{/if}
