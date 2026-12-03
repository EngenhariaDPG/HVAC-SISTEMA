<!-- O painel Propriedades, à direita: o que está selecionado, para editar e ver o resultado na hora.
     - Ambiente: resumo do cálculo (carga, hora, ar externo, equipamento), os dados da planta (nome,
       tipo de uso, paredes, aberturas) e o detalhe (vizinhos, equipamentos, perfis);
     - Trecho de duto: terminais e perdas localizadas;
     - Nada: o resumo do projeto e o que fazer em seguida. -->
<script lang="ts">
  import type { Ambiente } from '../gerado/api';
  import { estado, alterarTrecho, ambiente as ambientePorId, resultado, copia, salvarAmbiente, abrirVista } from '../estado.svelte';
  import { br } from '../formato';
  import PainelAmbiente from '../planta/PainelAmbiente.svelte';
  import DetalheAmbiente from '../telas/DetalheAmbiente.svelte';
  import DetalheTrecho from '../telas/DetalheTrecho.svelte';

  const p = $derived(estado.painel!);
  const a = $derived(estado.foco === 'ambiente' ? ambientePorId(estado.selecionado) : undefined);
  const r = $derived(a ? resultado(a.id) : undefined);
  const rede = $derived(estado.foco === 'trecho' ? p.projeto.redes.find((x) => x.id === estado.rede) : undefined);
  const trecho = $derived(rede?.trechos.find((t) => t.id === estado.trecho));

  function mudar(amb: Ambiente, f: (c: Ambiente) => void) {
    const c = copia(amb);
    f(c);
    salvarAmbiente(c);
  }
</script>

<div class="flex h-full flex-col">
  <div class="card-titulo shrink-0 rounded-none">Propriedades</div>
  <div class="min-h-0 flex-1 overflow-y-auto">
    {#if a}
      {#key a.id}
        <!-- resumo: o resultado do ambiente, sempre no alto -->
        {#if r}
          <dl class="grid grid-cols-2 gap-x-3 gap-y-1 border-b border-borda bg-superficie-2 px-3 py-2 t-texto">
            <dt class="text-texto-2">Carga de pico</dt>
            <dd class="text-right">{#if r.carga}<b>{br(r.carga.pico.total_kcal_h, 0)} kcal/h</b>{:else}—{/if}</dd>
            <dt class="text-texto-2">Toneladas</dt>
            <dd class="text-right">{#if r.carga}{br(r.carga.pico.tr, 2)} TR às {r.carga.pico.hora} h{:else}não climatizado{/if}</dd>
            <dt class="text-texto-2">Ar externo</dt>
            <dd class="text-right">{br(r.ar.adotado_m3h, 0)} m³/h</dd>
            {#if r.ar.exaustao_m3h}<dt class="text-texto-2">Exaustão</dt><dd class="text-right">{br(r.ar.exaustao_m3h, 0)} m³/h</dd>{/if}
            <dt class="text-texto-2">Equipamento</dt>
            <dd class="truncate text-right">{r.equipamento?.item ? `${r.equipamento.item.fabricante} ${r.equipamento.item.modelo}` : '—'}</dd>
          </dl>
        {/if}
        <PainelAmbiente />
        <div class="border-t border-borda">
          <div class="px-3 pt-3 t-legenda font-semibold tracking-wide text-texto-2 uppercase">Mais dados do ambiente</div>
          <DetalheAmbiente {a} {mudar} estreito />
        </div>
      {/key}
    {:else if rede && trecho}
      {#key trecho.id}
        <div class="px-3 pt-3 t-legenda text-texto-2">Rede {rede.nome}</div>
        <DetalheTrecho {rede} {trecho} mudarTrecho={(t, f) => alterarTrecho(rede.id, t, f)} estreito />
      {/key}
    {:else}
      <div class="flex flex-col gap-3 p-3 t-texto">
        <div>
          <div class="font-medium">{p.projeto.obra.obra || 'Projeto sem nome'}</div>
          <div class="t-legenda text-texto-2">{p.projeto.local.municipio ? `${p.projeto.local.municipio} – ${p.projeto.local.uf}` : 'Local da obra não informado'}</div>
        </div>
        <dl class="grid grid-cols-2 gap-y-1">
          <dt class="text-texto-2">Ambientes</dt><dd class="text-right">{p.projeto.ambientes.length}</dd>
          <dt class="text-texto-2">Simultâneo</dt><dd class="text-right">{br(p.resultado.simultaneo.tr, 2)} TR</dd>
          <dt class="text-texto-2">Alertas</dt><dd class="text-right">{p.resultado.alertas.length}</dd>
        </dl>
        <p class="t-legenda text-texto-3">Clique num ambiente na planta ou no Navegador para ver e editar as propriedades dele.</p>
        {#if !p.projeto.local.municipio}
          <button class="btn btn-sm self-start" onclick={() => abrirVista('obra')}>Informar o local da obra</button>
        {/if}
      </div>
    {/if}
  </div>
</div>
