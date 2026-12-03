<!-- Tela 4 — Equipamentos: para cada ambiente climatizado, a carga, o modelo sugerido pelo cadastro
     (ou o escolhido), a linha frigorígena e o dreno (diâmetros e inclinação do cadastro do modelo). -->
<script lang="ts">
  import type { LinhaFrigorigena } from '../gerado/api';
  import { estado, alterar, copia, selecionarAmbiente } from '../estado.svelte';
  import { chamar } from '../api';
  import { br } from '../formato';
  import CampoNumero from '../ui/CampoNumero.svelte';
  import type { Cadastro } from '../gerado/api';

  const p = $derived(estado.painel!.projeto);
  const r = $derived(estado.painel!.resultado);
  let cadastro = $state<Cadastro>({ itens: [], detalhes: [], proximo_id: 1 });
  const evaporadoras = $derived(cadastro.itens.filter((i) => i.tipo === 'evaporadora').sort((a, b) => a.capacidade_kcal_h - b.capacidade_kcal_h));

  $effect(() => {
    void estado.painel;
    chamar('hvac_cadastro').then((c) => (cadastro = c)).catch(() => {});
  });

  function escolher(id: number, item: string, quantidade: number) {
    alterar('hvac_escolher_equipamento', { id, escolha: item ? { item: Number(item), quantidade: Math.max(1, quantidade) } : null });
  }

  function linha(id: number, atual: LinhaFrigorigena, campo: 'comprimento_m' | 'desnivel_m' | 'comprimento_dreno_m', v: number | null) {
    const l = copia(atual);
    l[campo] = v ?? 0;
    alterar('hvac_definir_frigorigena', { id, linha: l });
  }

</script>

<div class="h-full overflow-y-auto p-5">
  <section class="card">
    <div class="card-titulo">
      <span>Equipamentos por ambiente</span>
      <span class="t-legenda text-texto-3">{evaporadoras.length} evaporadoras no cadastro · "Automático" = o menor modelo que cobre a carga</span>
    </div>
    <table class="tabela">
      <thead>
        <tr>
          <th>Ambiente</th><th class="num">Carga TR</th><th>Modelo</th><th class="num">Qtd.</th><th class="num">Capac. TR</th><th class="num">Folga</th>
          <th class="num">Linha m</th><th class="num">Desnível m</th><th>Líquido / sucção</th><th class="num">Carga adic. g</th><th class="num">Dreno m</th><th>Dreno ⌀</th><th class="num">Queda m</th>
        </tr>
      </thead>
      <tbody>
        {#each p.ambientes as a (a.id)}
          {@const ra = r.ambientes.find((x) => x.id === a.id)}
          {#if ra?.carga}
            {@const s = ra.equipamento}
            {@const inst = ra.instalacao}
            <tr class={a.id === estado.selecionado ? 'selecionada' : ''} onclick={() => selecionarAmbiente(a.id)}>
              <td>{a.nome}</td>
              <td class="num">{br(ra.carga.pico.tr, 2)}</td>
              <td>
                <select class="input h-7" value={a.equipamento ? String(a.equipamento.item) : ''} onchange={(e) => escolher(a.id, e.currentTarget.value, a.equipamento?.quantidade ?? 1)}>
                  <option value="">Automático{s?.automatica && s.item ? ` (${s.item.modelo})` : ''}</option>
                  {#each evaporadoras as i}<option value={String(i.id)}>{i.fabricante} {i.modelo} · {br(i.capacidade_kcal_h / 3024, 2)} TR</option>{/each}
                </select>
              </td>
              <td class="w-16">
                {#if a.equipamento}
                  <CampoNumero valor={a.equipamento.quantidade} casas={0} min={1} classe="h-7" aoMudar={(v) => escolher(a.id, String(a.equipamento!.item), v ?? 1)} />
                {:else}<span class="num block">{s?.quantidade ?? '—'}</span>{/if}
              </td>
              <td class="num">{s?.item ? br(s.oferecido / 3024, 2) : '—'}</td>
              <td class="num {s && s.oferecido < s.necessario ? 'text-perigo' : s && s.folga_pct > 30 ? 'text-alerta' : ''}">{s?.item ? `${br(s.folga_pct)} %` : '—'}</td>
              <td class="w-20"><CampoNumero valor={a.frigorigena.comprimento_m} casas={1} min={0} classe="h-7" titulo={a.frigorigena.percurso.length >= 2 ? 'Desenhado na planta' : ''} aoMudar={(v) => linha(a.id, a.frigorigena, 'comprimento_m', v)} /></td>
              <td class="w-20"><CampoNumero valor={a.frigorigena.desnivel_m} casas={1} classe="h-7" aoMudar={(v) => linha(a.id, a.frigorigena, 'desnivel_m', v)} /></td>
              <td class="t-legenda">{inst ? `${inst.tubo_liquido || '?'} / ${inst.tubo_succao || '?'}` : '—'}</td>
              <td class="num">{inst ? br(inst.carga_adicional_g) : '—'}</td>
              <td class="w-20"><CampoNumero valor={a.frigorigena.comprimento_dreno_m} casas={1} min={0} classe="h-7" aoMudar={(v) => linha(a.id, a.frigorigena, 'comprimento_dreno_m', v)} /></td>
              <td>{inst?.dreno ?? '—'}</td>
              <td class="num">{inst ? br(inst.queda_dreno_m, 2) : '—'}</td>
            </tr>
          {/if}
        {/each}
      </tbody>
    </table>
  </section>

</div>
