<!-- Tela 3 — Ambientes: uma linha por ambiente com o que se digita (classificação, ocupação,
     iluminação, cobertura) e o resultado ao lado. Clicar na linha abre o detalhe embaixo. -->
<script lang="ts">
  import type { Ambiente, TipoCobertura } from '../gerado/api';
  import { estado, alterar, copia, salvarAmbiente, resultado } from '../estado.svelte';
  import { br } from '../formato';
  import CampoNumero from '../ui/CampoNumero.svelte';
  import DetalheAmbiente from './DetalheAmbiente.svelte';

  const p = $derived(estado.painel!.projeto);
  const sel = $derived(p.ambientes.find((a) => a.id === estado.selecionado));

  /** Aplica uma mudança numa cópia do ambiente e manda ao núcleo. */
  function mudar(a: Ambiente, f: (c: Ambiente) => void) {
    const c = copia(a);
    f(c);
    salvarAmbiente(c);
  }

  async function novo() {
    if (await alterar('hvac_criar_ambiente', { nome: `Ambiente ${p.ambientes.length + 1}`, contorno: null, tipo_uso: null })) {
      estado.selecionado = estado.painel!.projeto.ambientes.slice(-1)[0]?.id ?? null;
    }
  }

  const coberturas: [TipoCobertura, string][] = [
    ['condicionado', 'Ambiente condicionado'], ['laje_exposta', 'Laje exposta'], ['telhado', 'Telhado'], ['forro_nao_condicionado', 'Forro sob não condicionado'],
  ];
</script>

<div class="flex h-full flex-col">
  <div class="flex h-10 shrink-0 items-center gap-2 border-b border-borda bg-superficie px-3">
    <span class="t-cartao font-semibold">Ambientes</span>
    <span class="t-legenda text-texto-3">{p.ambientes.length} ambientes · área climatizada {br(estado.painel!.resultado.area_climatizada_m2, 2)} m²</span>
    <button class="btn btn-sm ml-auto" onclick={novo}>Novo ambiente sem contorno</button>
  </div>
  <div class="min-h-0 flex-1 overflow-auto">
    <table class="tabela">
      <thead>
        <tr>
          <th>Nome</th><th>Tipo de uso</th><th title="Climatização">Clim.</th><th title="Renovação de ar">Renov.</th><th title="Exaustão">Exaust.</th>
          <th class="num">Área m²</th><th class="num">Pé-dir. m</th><th class="num">Pessoas</th><th class="num">Ilum. W/m²</th><th class="num">Equip. W</th>
          <th>Cobertura</th><th class="num" title="Vazio = o da norma">Ar ext. m³/h·p</th><th class="num">Seg. %</th>
          <th class="num">kcal/h</th><th class="num">TR</th><th class="num">m²/TR</th>
        </tr>
      </thead>
      <tbody>
        {#each p.ambientes as a (a.id)}
          {@const r = resultado(a.id)}
          <tr class="clicavel {a.id === estado.selecionado ? 'selecionada' : ''}" onclick={() => (estado.selecionado = a.id)}>
            <td class="min-w-44"><input class="input h-7" value={a.nome} onchange={(e) => mudar(a, (c) => (c.nome = e.currentTarget.value))} /></td>
            <td>
              <select class="input h-7" value={a.tipo_uso} onchange={(e) => mudar(a, (c) => (c.tipo_uso = e.currentTarget.value))}>
                {#each p.categorias as c}<option value={c.id}>{c.nome}</option>{/each}
              </select>
            </td>
            <td><input type="checkbox" checked={a.classificacao.climatizacao} onchange={(e) => mudar(a, (c) => (c.classificacao.climatizacao = e.currentTarget.checked))} /></td>
            <td><input type="checkbox" checked={a.classificacao.renovacao} onchange={(e) => mudar(a, (c) => (c.classificacao.renovacao = e.currentTarget.checked))} /></td>
            <td><input type="checkbox" checked={a.classificacao.exaustao} onchange={(e) => mudar(a, (c) => (c.classificacao.exaustao = e.currentTarget.checked))} /></td>
            <td class="w-24">
              {#if a.contorno.length >= 3}
                <span class="num block" title="Do contorno desenhado">{br(r?.levantamento.area_piso_m2, 2)}</span>
              {:else}
                <CampoNumero valor={a.areas_manuais.area_piso_m2} min={0} classe="h-7" aoMudar={(v) => mudar(a, (c) => (c.areas_manuais.area_piso_m2 = v ?? 0))} />
              {/if}
            </td>
            <td class="w-20"><CampoNumero valor={a.pe_direito_m} min={0.5} max={30} classe="h-7" aoMudar={(v) => v !== null && mudar(a, (c) => (c.pe_direito_m = v))} /></td>
            <td class="w-20"><CampoNumero valor={a.pessoas.quantidade} casas={0} min={0} classe="h-7" aoMudar={(v) => mudar(a, (c) => (c.pessoas.quantidade = v ?? 0))} /></td>
            <td class="w-20"><CampoNumero valor={a.iluminacao.w_m2} casas={1} min={0} classe="h-7" aoMudar={(v) => mudar(a, (c) => (c.iluminacao.w_m2 = v ?? 0))} /></td>
            <td class="num" title="Edite a lista no detalhe">{br(a.equipamentos.reduce((s, e) => s + e.potencia_w * e.quantidade, 0))}</td>
            <td>
              <select class="input h-7" value={a.cobertura.tipo} onchange={(e) => mudar(a, (c) => (c.cobertura.tipo = e.currentTarget.value as TipoCobertura))}>
                {#each coberturas as [v, n]}<option value={v}>{n}</option>{/each}
              </select>
            </td>
            <td class="w-24"><CampoNumero valor={a.ar_externo_m3h_pessoa} vazio min={0} classe="h-7" titulo="Vazio = o da norma" aoMudar={(v) => mudar(a, (c) => (c.ar_externo_m3h_pessoa = v))} /></td>
            <td class="w-16"><CampoNumero valor={a.fator_seguranca_pct} casas={0} min={0} max={100} classe="h-7" aoMudar={(v) => mudar(a, (c) => (c.fator_seguranca_pct = v ?? 0))} /></td>
            <td class="num">{r?.carga ? br(r.carga.pico.total_kcal_h) : '—'}</td>
            <td class="num font-medium">{r?.carga ? br(r.carga.pico.tr, 2) : '—'}</td>
            <td class="num">{br(r?.m2_por_tr, 1)}</td>
          </tr>
        {:else}
          <tr><td colspan="16" class="p-6 text-center text-texto-3">Nenhum ambiente. Desenhe na Planta ou crie um sem contorno.</td></tr>
        {/each}
      </tbody>
    </table>
  </div>
  {#if sel}
    {#key sel.id}
      <div class="h-[45%] shrink-0 overflow-y-auto border-t border-borda-forte bg-superficie">
        <DetalheAmbiente a={sel} {mudar} />
      </div>
    {/key}
  {/if}
</div>
