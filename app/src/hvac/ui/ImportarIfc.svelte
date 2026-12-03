<!-- Importar IFC: escolhe o pavimento (com quantos espaços cada um tem) e traz os espaços como
     ambientes, com as paredes externas sugeridas e as paredes do modelo como planta de fundo. -->
<script lang="ts">
  import Modal from '$lib/ui/Modal.svelte';
  import type { ResumoIfc } from '../gerado/api';
  import { alterar, pedirPlanta } from '../estado.svelte';

  let { caminho, resumo, fechar }: { caminho: string; resumo: ResumoIfc; fechar: () => void } = $props();
  let aberto = $state(true);
  let pavimento = $state('');

  $effect(() => {
    if (!aberto) fechar();
  });
  // começa no pavimento com mais espaços
  $effect(() => {
    const i = resumo.espacos.indexOf(Math.max(...resumo.espacos));
    pavimento = resumo.pavimentos[i] ?? '';
  });

  async function importar() {
    if (await alterar('hvac_importar_ifc', { caminho, pavimento }, 'IFC importado: confira as paredes externas e o tipo de uso')) {
      aberto = false;
      pedirPlanta({ tipo: 'enquadrar' });
    }
  }
</script>

<Modal bind:aberto titulo="Importar IFC" largura="max-w-lg" onenviar={importar}>
  <label class="block">
    <span class="rotulo">Pavimento</span>
    <select class="input" bind:value={pavimento}>
      {#each resumo.pavimentos as p, i}<option value={p}>{p || '(sem pavimento)'} — {resumo.espacos[i]} espaços</option>{/each}
    </select>
  </label>
  {#each resumo.alertas as a}<p class="mt-2 t-legenda text-alerta">{a}</p>{/each}
  <p class="mt-3 t-legenda text-texto-3">Os espaços entram como ambientes com o contorno e o pé-direito do modelo. Os lados sem outro espaço encostado são marcados como paredes externas: confira na planta. Janelas e portas são desenhadas na planta com a altura.</p>
  {#snippet rodape()}
    <button class="btn" onclick={() => (aberto = false)}>Cancelar</button>
    <button class="btn btn-primario" onclick={importar}>Importar</button>
  {/snippet}
</Modal>
