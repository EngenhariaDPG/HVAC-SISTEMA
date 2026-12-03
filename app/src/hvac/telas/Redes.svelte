<!-- Tela 5 — Redes de dutos: as redes à esquerda; a rede selecionada com os parâmetros, a tabela de
     trechos (o que se digita e o que o cálculo deu lado a lado) e o detalhe do trecho embaixo.
     Os trechos também podem ser desenhados na Planta (ferramenta Duto). -->
<script lang="ts">
  import type { FormaDuto, NormaChapa, Rede, TipoRede, Trecho } from '../gerado/api';
  import { estado, alterar, copia } from '../estado.svelte';
  import { br } from '../formato';
  import CampoNumero from '../ui/CampoNumero.svelte';
  import DetalheTrecho from './DetalheTrecho.svelte';

  const TIPOS: [TipoRede, string][] = [['insuflamento', 'Insuflamento'], ['retorno', 'Retorno'], ['ar_externo', 'Ar externo'], ['exaustao', 'Exaustão']];
  const p = $derived(estado.painel!.projeto);
  const rede = $derived(p.redes.find((r) => r.id === estado.rede) ?? null);
  const rr = $derived(estado.painel!.resultado.redes.find((r) => r.id === estado.rede));
  const trecho = $derived(rede?.trechos.find((t) => t.id === estado.trecho) ?? null);
  let novoNome = $state('');
  let novoTipo = $state<TipoRede>('insuflamento');

  async function criar() {
    const nome = novoNome.trim() || `Rede ${p.redes.length + 1}`;
    if (await alterar('hvac_criar_rede', { nome, tipo: novoTipo })) {
      estado.rede = estado.painel!.projeto.redes.slice(-1)[0]?.id ?? null;
      novoNome = '';
    }
  }

  function mudarRede(f: (r: Rede) => void) {
    if (!rede) return;
    const c = copia(rede);
    f(c);
    alterar('hvac_alterar_rede', { rede: c });
  }

  function mudarTrecho(t: Trecho, f: (c: Trecho) => void) {
    if (!rede) return;
    const c = copia(t);
    f(c);
    alterar('hvac_alterar_trecho', { rede: rede.id, trecho: c });
  }

  async function novoTrecho() {
    if (!rede) return;
    if (await alterar('hvac_criar_trecho', { rede: rede.id, pai: estado.trecho, percurso: null })) {
      estado.trecho = estado.painel!.projeto.redes.find((r) => r.id === rede.id)?.trechos.slice(-1)[0]?.id ?? null;
    }
  }
</script>

<div class="flex h-full">
  <aside class="flex w-64 shrink-0 flex-col border-r border-borda bg-superficie">
    <div class="card-titulo rounded-none">Redes</div>
    <ul class="min-h-0 flex-1 overflow-y-auto">
      {#each p.redes as r (r.id)}
        {@const res = estado.painel!.resultado.redes.find((x) => x.id === r.id)}
        <li>
          <button class="w-full border-b border-borda px-3 py-2 text-left t-texto {r.id === estado.rede ? 'bg-acento-suave text-acento' : 'hover:bg-superficie-2'}" onclick={() => { estado.rede = r.id; estado.trecho = null; }}>
            <div class="font-medium">{r.nome}</div>
            <div class="t-legenda text-texto-3">{TIPOS.find(([v]) => v === r.tipo)?.[1]} · {br(res?.vazao_total_m3h)} m³/h · {br(res?.pressao_pa)} Pa</div>
          </button>
        </li>
      {:else}
        <li class="p-3 t-texto text-texto-3">Nenhuma rede ainda.</li>
      {/each}
    </ul>
    <form class="flex flex-col gap-2 border-t border-borda p-3" onsubmit={(e) => { e.preventDefault(); criar(); }}>
      <input class="input" placeholder="Nome da rede" bind:value={novoNome} />
      <select class="input" bind:value={novoTipo}>{#each TIPOS as [v, n]}<option value={v}>{n}</option>{/each}</select>
      <button class="btn btn-primario">Nova rede</button>
    </form>
  </aside>

  {#if rede && rr}
    <div class="flex min-w-0 flex-1 flex-col">
      <div class="grid shrink-0 grid-cols-7 gap-3 border-b border-borda bg-superficie p-3">
        <label class="col-span-2"><span class="rotulo">Nome</span><input class="input" value={rede.nome} onchange={(e) => mudarRede((r) => (r.nome = e.currentTarget.value))} /></label>
        <label><span class="rotulo">Tipo</span><select class="input" value={rede.tipo} onchange={(e) => mudarRede((r) => (r.tipo = e.currentTarget.value as TipoRede))}>{#each TIPOS as [v, n]}<option value={v}>{n}</option>{/each}</select></label>
        <label><span class="rotulo">Perda (mmca/m)</span><CampoNumero valor={rede.perda_mmca_m} casas={3} min={0.001} aoMudar={(v) => v !== null && mudarRede((r) => (r.perda_mmca_m = v))} /></label>
        <label><span class="rotulo">Velocidade máx. (m/s)</span><CampoNumero valor={rede.velocidade_max_m_s} casas={1} min={0.5} aoMudar={(v) => v !== null && mudarRede((r) => (r.velocidade_max_m_s = v))} /></label>
        <label><span class="rotulo">Chapa</span><select class="input" value={rede.norma_chapa} onchange={(e) => mudarRede((r) => (r.norma_chapa = e.currentTarget.value as NormaChapa))}><option value="smacna">SMACNA</option><option value="abnt">ABNT</option></select></label>
        <label><span class="rotulo">Margem (%)</span><CampoNumero valor={rede.margem_pct} casas={1} min={0} max={100} aoMudar={(v) => v !== null && mudarRede((r) => (r.margem_pct = v))} /></label>
      </div>
      <div class="flex shrink-0 items-center gap-4 border-b border-borda px-3 py-2 t-texto">
        <span>Vazão <b>{br(rr.vazao_total_m3h)} m³/h</b></span>
        <span>Caminho crítico <b>{br(rr.perda_critica_mmca, 2)} mmca</b></span>
        <span>Ventilador <b>{br(rr.pressao_mmca, 2)} mmca · {br(rr.pressao_pa)} Pa</b></span>
        <span class="text-texto-3 t-legenda">{rr.materiais.map((m) => `${m.nome}: ${br(m.quantidade, 1)} ${m.unidade}`).join(' · ')}</span>
        <span class="ml-auto flex gap-2">
          <button class="btn btn-sm" onclick={novoTrecho} title="Sai do trecho selecionado">Novo trecho</button>
          <button class="btn btn-sm btn-perigo" onclick={() => confirm(`Excluir a rede ${rede.nome}?`) && alterar('hvac_excluir_rede', { id: rede.id })}>Excluir rede</button>
        </span>
      </div>
      <div class="min-h-0 flex-1 overflow-auto">
        <table class="tabela">
          <thead>
            <tr>
              <th>Trecho</th><th>Sai de</th><th class="num" title="Vazio = soma dos terminais e dos trechos seguintes">Vazão dig.</th><th>Forma</th><th class="num">Altura cm</th><th class="num" title="Vazio = a do cálculo">Largura cm</th><th class="num">Compr. m</th><th class="num">Term.</th>
              <th class="num">Vazão m³/h</th><th class="num">Seção cm</th><th class="num">v m/s</th><th class="num">Perda mmca</th><th class="num">Acum. mmca</th><th>Chapa</th>
            </tr>
          </thead>
          <tbody>
            {#each rede.trechos as t, i (t.id)}
              {@const res = rr.trechos[i]}
              <tr class="clicavel {t.id === estado.trecho ? 'selecionada' : ''}" onclick={() => (estado.trecho = t.id)}>
                <td class="w-20"><input class="input h-7" value={t.nome} onchange={(e) => mudarTrecho(t, (c) => (c.nome = e.currentTarget.value))} /></td>
                <td>
                  <select class="input h-7" value={t.pai === null ? '' : String(t.pai)} onchange={(e) => mudarTrecho(t, (c) => (c.pai = e.currentTarget.value ? Number(e.currentTarget.value) : null))}>
                    <option value="">equipamento</option>
                    {#each rede.trechos.filter((x) => x.id !== t.id) as x}<option value={String(x.id)}>{x.nome}</option>{/each}
                  </select>
                </td>
                <td class="w-24"><CampoNumero valor={t.vazao_m3h} casas={0} vazio min={0} classe="h-7" aoMudar={(v) => mudarTrecho(t, (c) => (c.vazao_m3h = v))} /></td>
                <td><select class="input h-7" value={t.forma} onchange={(e) => mudarTrecho(t, (c) => (c.forma = e.currentTarget.value as FormaDuto))}><option value="retangular">retangular</option><option value="circular">circular</option></select></td>
                <td class="w-20"><CampoNumero valor={t.altura_cm || null} casas={0} vazio min={0} classe="h-7" titulo="Vazio = o programa escolhe" aoMudar={(v) => mudarTrecho(t, (c) => (c.altura_cm = v ?? 0))} /></td>
                <td class="w-20"><CampoNumero valor={t.largura_cm} casas={0} vazio min={1} classe="h-7" aoMudar={(v) => mudarTrecho(t, (c) => (c.largura_cm = v))} /></td>
                <td class="w-20">
                  {#if t.percurso.length >= 2}<span class="num block" title="Do desenho na planta">{br(res?.comprimento_m, 2)}</span>
                  {:else}<CampoNumero valor={t.comprimento_m} min={0} classe="h-7" aoMudar={(v) => mudarTrecho(t, (c) => (c.comprimento_m = v ?? 0))} />{/if}
                </td>
                <td class="num">{t.terminais.length}</td>
                <td class="num font-medium">{br(res?.vazao_m3h)}</td>
                <td class="num">{res ? `${br(res.largura_cm)} × ${br(res.altura_cm)}` : ''}</td>
                <td class="num {res && res.velocidade_m_s > rede.velocidade_max_m_s ? 'text-perigo' : ''}">{br(res?.velocidade_m_s, 2)}</td>
                <td class="num">{br(res?.perda_mmca, 2)}</td>
                <td class="num {res?.critico ? 'font-semibold text-acento' : ''}">{br(res?.acumulada_mmca, 2)}</td>
                <td>{res?.bitola ? `#${Math.trunc(res.bitola)}` : '—'}</td>
              </tr>
            {:else}
              <tr><td colspan="14" class="p-6 text-center text-texto-3">Sem trechos. Use "Novo trecho" ou desenhe na Planta (ferramenta Duto).</td></tr>
            {/each}
          </tbody>
        </table>
      </div>
      {#if trecho}
        {#key trecho.id}
          <div class="h-[38%] shrink-0 overflow-y-auto border-t border-borda-forte bg-superficie">
            <DetalheTrecho {rede} {trecho} {mudarTrecho} />
          </div>
        {/key}
      {/if}
    </div>
  {:else}
    <div class="flex flex-1 items-center justify-center t-texto text-texto-3">Crie ou selecione uma rede.</div>
  {/if}
</div>
