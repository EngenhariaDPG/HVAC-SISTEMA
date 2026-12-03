<!-- Tela Exaustão e pressurização: escadas de segurança pressurizadas (NBR 14880) à esquerda e
     coifas de cozinha profissional (NBR 14518) à direita. Cada cartão tem os parâmetros (todos
     editáveis, de fábrica os usuais da literatura) e o resultado logo abaixo. -->
<script lang="ts">
  import type { Coifa, Escada, ServicoCoifa, TipoCoifa } from '../gerado/api';
  import { estado, alterar, copia } from '../estado.svelte';
  import { br } from '../formato';
  import CampoNumero from '../ui/CampoNumero.svelte';

  const p = $derived(estado.painel!);

  // valores de fábrica de um item novo (id 0: o núcleo numera)
  const ESCADA: Escada = {
    id: 0, nome: 'Escada', pavimentos: 5, portas_por_pavimento: 1, porta_largura_m: 0.9, porta_altura_m: 2.1,
    fresta_porta_m2: 0.01, outras_frestas_m2: 0, dp_fechadas_pa: 50, dp_com_aberta_pa: 10, portas_abertas: 2,
    velocidade_porta_ms: 1, fator_seguranca: 1.25, forca_mola_n: 40, forca_max_n: 133, perdas_pa: 150, conferido: false,
  };
  const COIFA: Coifa = {
    id: 0, nome: 'Coifa', ambiente: null, tipo: 'parede', servico: 'medio', comprimento_m: 2, profundidade_m: 1,
    vazao_m3h_por_m: null, reposicao_pct: 85, velocidade_duto_ms: 7.6, conferido: false,
  };

  function escada(e: Escada, f: (x: Escada) => void) {
    const c = copia(e);
    f(c);
    alterar('hvac_salvar_escada', { escada: c });
  }
  function coifa(e: Coifa, f: (x: Coifa) => void) {
    const c = copia(e);
    f(c);
    alterar('hvac_salvar_coifa', { coifa: c });
  }

  // campos numéricos de cada cartão: rótulo, chave, casas decimais
  const CAMPOS_ESCADA: [string, keyof Escada, number][] = [
    ['Pavimentos', 'pavimentos', 0], ['Portas por pavimento', 'portas_por_pavimento', 0], ['Portas abertas juntas', 'portas_abertas', 0],
    ['Largura da porta (m)', 'porta_largura_m', 2], ['Altura da porta (m)', 'porta_altura_m', 2], ['Fresta por porta (m²)', 'fresta_porta_m2', 3],
    ['Outras frestas (m²)', 'outras_frestas_m2', 3], ['ΔP portas fechadas (Pa)', 'dp_fechadas_pa', 0], ['ΔP com porta aberta (Pa)', 'dp_com_aberta_pa', 0],
    ['Velocidade na porta (m/s)', 'velocidade_porta_ms', 2], ['Fator de segurança', 'fator_seguranca', 2], ['Mola do fecha-porta (N)', 'forca_mola_n', 0],
    ['Força máxima (N)', 'forca_max_n', 0], ['Perdas até a escada (Pa)', 'perdas_pa', 0],
  ];
  const TIPOS: [TipoCoifa, string][] = [['parede', 'Parede'], ['ilha_simples', 'Ilha simples'], ['ilha_dupla', 'Ilha dupla (por lado)']];
  const SERVICOS: [ServicoCoifa, string][] = [['leve', 'Leve (fornos, banho-maria)'], ['medio', 'Médio (fogões, fritadeiras)'], ['pesado', 'Pesado (chapas, grelhas)'], ['extra_pesado', 'Extrapesado (lenha, carvão)']];
</script>

<div class="grid h-full grid-cols-2 gap-4 overflow-y-auto p-4">
  <section>
    <div class="mb-2 flex items-center justify-between">
      <h2 class="t-cartao font-semibold">Pressurização de escadas (NBR 14880)</h2>
      <button class="btn btn-sm btn-primario" onclick={() => alterar('hvac_salvar_escada', { escada: { ...ESCADA, nome: `Escada ${p.projeto.escadas.length + 1}` } })}>Nova escada</button>
    </div>
    {#each p.projeto.escadas as e, i (e.id)}
      {@const r = p.resultado.escadas[i]}
      <div class="mb-3 rounded border border-borda bg-superficie p-3">
        <div class="mb-2 flex gap-2">
          <input class="input flex-1" value={e.nome} onchange={(ev) => escada(e, (x) => (x.nome = ev.currentTarget.value))} />
          <button class="btn btn-sm btn-fantasma" onclick={() => alterar('hvac_excluir_escada', { id: e.id })}>Excluir</button>
        </div>
        <div class="grid grid-cols-3 gap-2">
          {#each CAMPOS_ESCADA as [rotulo, chave, casas]}
            <label><span class="rotulo">{rotulo}</span><CampoNumero valor={e[chave] as number} {casas} min={0} aoMudar={(v) => v !== null && escada(e, (x) => ((x[chave] as number) = v))} /></label>
          {/each}
        </div>
        <label class="mt-2 flex items-center gap-2 t-texto"><input type="checkbox" checked={e.conferido} onchange={(ev) => escada(e, (x) => (x.conferido = ev.currentTarget.checked))} /> Conferido com a NBR 14880 e a IT do estado</label>
        {#if r}
          <div class="mt-2 grid grid-cols-3 gap-2 t-texto">
            <span>Ventilador <b>{br(r.projeto_m3h, 0)} m³/h</b></span>
            <span>Pressão <b>{br(r.pressao_ventilador_pa, 0)} Pa</b></span>
            <span>Alívio <b>{br(r.alivio_area_m2, 3)} m²</b></span>
            <span>Portas fechadas {br(r.fechadas_m3h, 0)} m³/h</span>
            <span>Portas abertas {br(r.abertas_m3h, 0)} m³/h</span>
            <span class={r.forca_porta_n > e.forca_max_n ? 'text-perigo' : ''}>Força na porta {br(r.forca_porta_n, 0)} N</span>
          </div>
          {#each r.contas as c}<p class="t-legenda text-texto-3">{c}</p>{/each}
        {/if}
      </div>
    {:else}
      <p class="t-texto text-texto-3">Nenhuma escada pressurizada.</p>
    {/each}
  </section>

  <section>
    <div class="mb-2 flex items-center justify-between">
      <h2 class="t-cartao font-semibold">Coifas de cozinha (NBR 14518)</h2>
      <button class="btn btn-sm btn-primario" onclick={() => alterar('hvac_salvar_coifa', { coifa: { ...COIFA, nome: `Coifa ${p.projeto.coifas.length + 1}` } })}>Nova coifa</button>
    </div>
    {#each p.projeto.coifas as c, i (c.id)}
      {@const r = p.resultado.coifas[i]}
      <div class="mb-3 rounded border border-borda bg-superficie p-3">
        <div class="mb-2 flex gap-2">
          <input class="input flex-1" value={c.nome} onchange={(ev) => coifa(c, (x) => (x.nome = ev.currentTarget.value))} />
          <button class="btn btn-sm btn-fantasma" onclick={() => alterar('hvac_excluir_coifa', { id: c.id })}>Excluir</button>
        </div>
        <div class="grid grid-cols-3 gap-2">
          <label><span class="rotulo">Ambiente</span>
            <select class="input" value={c.ambiente ?? ''} onchange={(ev) => coifa(c, (x) => (x.ambiente = ev.currentTarget.value ? Number(ev.currentTarget.value) : null))}>
              <option value="">(nenhum)</option>
              {#each p.projeto.ambientes as a}<option value={a.id}>{a.nome}</option>{/each}
            </select>
          </label>
          <label><span class="rotulo">Tipo</span>
            <select class="input" value={c.tipo} onchange={(ev) => coifa(c, (x) => (x.tipo = ev.currentTarget.value as TipoCoifa))}>{#each TIPOS as [k, n]}<option value={k}>{n}</option>{/each}</select>
          </label>
          <label><span class="rotulo">Regime</span>
            <select class="input" value={c.servico} onchange={(ev) => coifa(c, (x) => (x.servico = ev.currentTarget.value as ServicoCoifa))}>{#each SERVICOS as [k, n]}<option value={k}>{n}</option>{/each}</select>
          </label>
          <label><span class="rotulo">Comprimento (m)</span><CampoNumero valor={c.comprimento_m} min={0.1} aoMudar={(v) => v !== null && coifa(c, (x) => (x.comprimento_m = v))} /></label>
          <label><span class="rotulo">Profundidade (m)</span><CampoNumero valor={c.profundidade_m} min={0.1} aoMudar={(v) => v !== null && coifa(c, (x) => (x.profundidade_m = v))} /></label>
          <label><span class="rotulo">m³/h por metro (vazio = tabela)</span><CampoNumero valor={c.vazao_m3h_por_m} casas={0} vazio min={1} aoMudar={(v) => coifa(c, (x) => (x.vazao_m3h_por_m = v))} /></label>
          <label><span class="rotulo">Reposição (%)</span><CampoNumero valor={c.reposicao_pct} casas={0} min={0} max={100} aoMudar={(v) => v !== null && coifa(c, (x) => (x.reposicao_pct = v))} /></label>
          <label><span class="rotulo">Velocidade no duto (m/s)</span><CampoNumero valor={c.velocidade_duto_ms} casas={1} min={1} aoMudar={(v) => v !== null && coifa(c, (x) => (x.velocidade_duto_ms = v))} /></label>
        </div>
        <label class="mt-2 flex items-center gap-2 t-texto"><input type="checkbox" checked={c.conferido} onchange={(ev) => coifa(c, (x) => (x.conferido = ev.currentTarget.checked))} /> Conferido com a NBR 14518</label>
        {#if r}
          <div class="mt-2 grid grid-cols-3 gap-2 t-texto">
            <span>Exaustão <b>{br(r.exaustao_m3h, 0)} m³/h</b></span>
            <span>Reposição <b>{br(r.reposicao_m3h, 0)} m³/h</b></span>
            <span>Duto Ø <b>{br(r.duto_diametro_mm, 0)} mm</b></span>
          </div>
        {/if}
      </div>
    {:else}
      <p class="t-texto text-texto-3">Nenhuma coifa.</p>
    {/each}
  </section>
</div>
