<!-- Tela Sistemas centrais: VRF à esquerda e água gelada à direita. Os equipamentos vêm do cadastro
     (condensadora VRF com a tabela do fabricante, fancoil, chiller, bomba, torre); cada cartão
     calcula a rede inteira no núcleo (`hvac-central`). -->
<script lang="ts">
  import type { ItemCadastro } from '../gerado/api';
  import { chamar } from '../api';
  import { tratarErro } from '$lib/canal';
  import { estado, alterar } from '../estado.svelte';
  import SistemaVrf from '../ui/SistemaVrf.svelte';
  import SistemaAgua from '../ui/SistemaAgua.svelte';

  const p = $derived(estado.painel!);
  let itens = $state<ItemCadastro[]>([]);
  chamar('hvac_cadastro').then((c) => (itens = c.itens)).catch(tratarErro);

  function novoVrf() {
    alterar('hvac_salvar_vrf', { sistema: { id: 0, nome: `VRF-${String(p.projeto.vrf.length + 1).padStart(2, '0')}`, condensadora: null, desnivel_m: 0, desnivel_internas_m: 0, ramos: [] } });
  }
  function novoAgua() {
    alterar('hvac_salvar_agua_gelada', {
      sistema: {
        id: 0, nome: `AG-${String(p.projeto.agua_gelada.length + 1).padStart(2, '0')}`, chiller: null, bomba: null, torre: null, condensacao_agua: false, material: 'aco_sch40',
        dt_agua_c: 5, velocidade_max_m_s: 2.4, perda_max_pa_m: 400, margem_bomba_pct: 15, trechos: [],
      },
    });
  }
</script>

<div class="grid h-full grid-cols-2 gap-4 overflow-y-auto p-4">
  <section>
    <div class="mb-2 flex items-center justify-between">
      <h2 class="t-cartao font-semibold">Sistemas VRF</h2>
      <button class="btn btn-sm btn-primario" onclick={novoVrf}>Novo sistema VRF</button>
    </div>
    {#each p.projeto.vrf as s, i (s.id)}
      <SistemaVrf {s} r={p.resultado.vrf[i]} {itens} />
    {:else}
      <p class="t-texto text-texto-3">Nenhum sistema VRF. Cadastre a condensadora VRF (com a tabela de diâmetros do manual) e crie o sistema.</p>
    {/each}
  </section>
  <section>
    <div class="mb-2 flex items-center justify-between">
      <h2 class="t-cartao font-semibold">Água gelada</h2>
      <button class="btn btn-sm btn-primario" onclick={novoAgua}>Novo sistema</button>
    </div>
    {#each p.projeto.agua_gelada as s, i (s.id)}
      <SistemaAgua {s} r={p.resultado.agua_gelada[i]} {itens} />
    {:else}
      <p class="t-texto text-texto-3">Nenhum sistema de água gelada. Cadastre chiller, bomba e fancoils e crie o sistema.</p>
    {/each}
  </section>
</div>
