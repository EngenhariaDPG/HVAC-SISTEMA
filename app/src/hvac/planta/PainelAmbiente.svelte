<!-- Painel ao lado da planta: o ambiente selecionado (paredes com tipo e orientação, aberturas) ou,
     sem seleção, a lista de ambientes e as camadas do DXF. -->
<script lang="ts">
  import type { TipoParede } from '../gerado/api';
  import { estado, alterar, ambiente as ambientePorId, resultado, copia, salvarAmbiente } from '../estado.svelte';
  import { br } from '../formato';
  import CampoNumero from '../ui/CampoNumero.svelte';

  let { comecarRedesenho }: { comecarRedesenho: (id: number) => void } = $props();

  const a = $derived(ambientePorId(estado.selecionado));
  const r = $derived(resultado(estado.selecionado));
  const categorias = $derived(estado.painel!.projeto.categorias);
  const materiais = $derived(estado.painel!.projeto.materiais);
  const camadas = $derived([...new Set(estado.planta?.camadas ?? [])].sort());
  const ocultas = $derived(new Set(estado.planta?.camadas_ocultas ?? []));

  function parede(indice: number, tipo: TipoParede, u: number | null) {
    if (!a) return;
    alterar('hvac_definir_parede', { id: a.id, indice, parede: { tipo, u } });
  }

  function campo<K extends 'nome' | 'tipo_uso' | 'pe_direito_m'>(k: K, v: (typeof a & object)[K]) {
    if (!a || a[k] === v) return;
    const c = copia(a);
    c[k] = v;
    salvarAmbiente(c);
  }

  function alternarCamada(c: string) {
    const s = new Set(ocultas);
    if (s.has(c)) s.delete(c);
    else s.add(c);
    alterar('hvac_camadas_ocultas', { camadas: [...s] });
  }
</script>

{#if a}
  <div class="card-titulo rounded-none">
    <span>Ambiente</span>
    <button class="btn btn-sm btn-fantasma" onclick={() => (estado.selecionado = null)}>✕</button>
  </div>
  <div class="flex flex-col gap-3 p-3">
    <label><span class="rotulo">Nome</span><input class="input" value={a.nome} onchange={(e) => campo('nome', e.currentTarget.value)} /></label>
    <label>
      <span class="rotulo">Tipo de uso</span>
      <select class="input" value={a.tipo_uso} onchange={(e) => campo('tipo_uso', e.currentTarget.value)}>
        {#each categorias as c}<option value={c.id}>{c.nome}</option>{/each}
      </select>
    </label>
    <label><span class="rotulo">Pé-direito (m)</span><CampoNumero valor={a.pe_direito_m} min={0.5} max={30} aoMudar={(v) => v !== null && campo('pe_direito_m', v)} /></label>
    {#if r}
      <p class="t-legenda text-texto-2">
        {br(r.levantamento.area_piso_m2, 2)} m² · {br(r.levantamento.volume_m3, 1)} m³{#if r.carga} · <b>{br(r.carga.pico.tr, 2)} TR</b> às {r.carga.pico.hora} h{/if}
      </p>
    {/if}
    {#if a.contorno.length >= 3}
      <div>
        <span class="rotulo">Paredes (lado do contorno)</span>
        <table class="tabela">
          <thead><tr><th>#</th><th class="num">m</th><th>Tipo</th><th>Rumo</th><th class="num" title="Coeficiente global de transmissão de calor (kcal/h·m²·°C): calor que passa por m² e por °C de diferença">U</th></tr></thead>
          <tbody>
            {#each a.paredes as w, i}
              {@const lev = r?.levantamento.paredes[i]}
              <tr>
                <td>{i + 1}</td>
                <td class="num">{br(lev?.comprimento_m, 2)}</td>
                <td>
                  <select class="input h-7 min-w-24 px-1" value={w.tipo} onchange={(e) => parede(i, e.currentTarget.value as TipoParede, w.u)}>
                    <option value="externa">externa</option><option value="interna">interna</option><option value="adiabatica">sem troca</option>
                  </select>
                </td>
                <td class="t-legenda">{lev?.rumo ?? ''}</td>
                <td class="w-16">
                  <!-- vazio = U padrão dos materiais do projeto (tela Projeto), mostrado em cinza -->
                  <CampoNumero
                    valor={w.u}
                    vazio
                    min={0}
                    classe="h-7 px-1"
                    dica={w.tipo === 'adiabatica' ? '—' : br(w.tipo === 'externa' ? materiais.u_parede_externa : materiais.u_parede_interna, 2)}
                    titulo="U da parede (kcal/h·m²·°C). Vazio = o padrão dos materiais do projeto, em cinza; digite para esta parede ter outro"
                    aoMudar={(v) => parede(i, w.tipo, v)}
                  />
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
      <div>
        <span class="rotulo">Janelas e portas</span>
        {#if a.aberturas.length === 0}
          <p class="t-legenda text-texto-3">Use as ferramentas Janela (J) e Porta (P) sobre as paredes.</p>
        {:else}
          <ul class="flex flex-col gap-1">
            {#each a.aberturas as ab}
              <li class="flex items-center justify-between t-texto">
                <span>{ab.tipo === 'janela' ? 'Janela' : 'Porta'} · parede {ab.parede + 1} · {br(ab.largura_m, 2)} × {br(ab.altura_m, 2)} m</span>
                <button class="btn btn-sm btn-fantasma" title="Apagar" onclick={() => alterar('hvac_excluir_abertura', { id: a.id, abertura: ab.id })}>✕</button>
              </li>
            {/each}
          </ul>
        {/if}
      </div>
    {:else}
      <p class="t-legenda text-texto-3">Sem contorno: as áreas são digitadas na tela Ambientes, ou desenhe o contorno agora.</p>
    {/if}
    <div class="flex flex-wrap gap-2">
      <button class="btn btn-sm" onclick={() => comecarRedesenho(a.id)}>{a.contorno.length >= 3 ? 'Redesenhar contorno' : 'Desenhar contorno'}</button>
      <button class="btn btn-sm" onclick={() => alterar('hvac_duplicar_ambiente', { id: a.id })}>Duplicar</button>
      <button class="btn btn-sm btn-perigo" onclick={() => confirm(`Excluir ${a.nome}?`) && alterar('hvac_excluir_ambiente', { id: a.id })}>Excluir</button>
    </div>
  </div>
{:else}
  <div class="card-titulo rounded-none">Ambientes</div>
  <ul class="flex flex-col">
    {#each estado.painel!.projeto.ambientes as amb}
      <li><button class="w-full border-b border-borda px-3 py-2 text-left t-texto hover:bg-superficie-2" onclick={() => (estado.selecionado = amb.id)}>{amb.nome}</button></li>
    {:else}
      <li class="p-3 t-texto text-texto-3">Nenhum ambiente. Use a ferramenta Contorno (C) e clique os cantos.</li>
    {/each}
  </ul>
  {#if camadas.length}
    <div class="card-titulo mt-3 rounded-none">Camadas do DXF</div>
    <ul class="flex max-h-96 flex-col overflow-y-auto p-2">
      {#each camadas as c}
        <li><label class="flex items-center gap-2 px-1 py-0.5 t-texto"><input type="checkbox" checked={!ocultas.has(c)} onchange={() => alternarCamada(c)} />{c || '(sem camada)'}</label></li>
      {/each}
    </ul>
  {/if}
{/if}
