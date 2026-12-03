<!-- Os alertas do projeto (painel de baixo). Clicar num alerta de ambiente seleciona o ambiente e traz
     a planta, com as Propriedades dele à direita; um alerta geral abre os dados da obra. -->
<script lang="ts">
  import { estado, selecionarAmbiente, abrirVista } from '../estado.svelte';

  const alertas = $derived(estado.painel?.resultado.alertas ?? []);
  const nomes = $derived(new Map(estado.painel?.projeto.ambientes.map((a) => [a.id, a.nome]) ?? []));

  function ir(id: number | null) {
    if (id === null) {
      abrirVista('obra');
      return;
    }
    selecionarAmbiente(id);
    abrirVista('planta');
  }
</script>

{#if alertas.length === 0}
  <p class="p-4 t-texto text-texto-3">Nenhum alerta.</p>
{:else}
  <table class="tabela">
    <thead><tr><th class="w-20">Tipo</th><th class="w-48">Onde</th><th>O que fazer</th></tr></thead>
    <tbody>
      {#each alertas as a}
        <tr class="clicavel" onclick={() => ir(a.ambiente)} title={a.ambiente === null ? 'Abrir os dados da obra' : 'Selecionar o ambiente'}>
          <td class="t-legenda font-semibold uppercase {a.gravidade === 'erro' ? 'text-perigo' : 'text-alerta'}">{a.gravidade}</td>
          <td class="text-texto-2">{a.ambiente === null ? 'Projeto' : (nomes.get(a.ambiente) ?? '—')}</td>
          <td>{a.mensagem}</td>
        </tr>
      {/each}
    </tbody>
  </table>
{/if}
