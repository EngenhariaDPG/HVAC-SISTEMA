<!-- Cartão de um sistema de água gelada: chiller, bomba e torre do cadastro, os limites de
     dimensionamento, a tabela de trechos (cada um diz de qual sai; o que tem ambiente na ponta leva
     o fancoil) e o resultado do núcleo (DN, velocidade, perda, altura da bomba). -->
<script lang="ts">
  import type { ItemCadastro, MaterialTubo, ResultadoAgua, SistemaAguaGelada, TipoItem, TrechoAgua } from '../gerado/api';
  import { estado, alterar, copia } from '../estado.svelte';
  import { br, HORAS } from '../formato';
  import CampoNumero from './CampoNumero.svelte';

  let { s, r, itens }: { s: SistemaAguaGelada; r: ResultadoAgua | undefined; itens: ItemCadastro[] } = $props();

  const ambientes = $derived(estado.painel!.projeto.ambientes);
  const doTipo = (t: TipoItem) => itens.filter((i) => i.tipo === t);
  const nome = (i: ItemCadastro) => `${i.fabricante} ${i.modelo}`.trim();

  /** Muda uma cópia do sistema e manda ao núcleo (um passo no desfazer). */
  function mudar(f: (x: SistemaAguaGelada) => void) {
    const c = copia(s);
    f(c);
    alterar('hvac_salvar_agua_gelada', { sistema: c });
  }

  /** Trecho novo: número seguinte, saindo do último trecho (ou do chiller). */
  function novoTrecho() {
    mudar((x) => {
      const id = Math.max(0, ...x.trechos.map((t) => t.id)) + 1;
      const pai = x.trechos.length ? x.trechos[x.trechos.length - 1].id : 0;
      x.trechos.push({ id, pai, comprimento_m: 10, acessorios_pct: 50, ambiente: null, fancoil: null, quantidade: 1 });
    });
  }

  function trecho(i: number, f: (t: TrechoAgua) => void) {
    mudar((x) => f(x.trechos[i]));
  }

  const calc = (id: number) => r?.trechos.find((t) => t.id === id);
  const numero = (v: string) => (v === '' ? null : Number(v));
  // os três equipamentos do sistema: rótulo, tipo no cadastro, campo
  const EQUIP: [string, TipoItem, 'chiller' | 'bomba' | 'torre'][] = [['Chiller', 'chiller', 'chiller'], ['Bomba', 'bomba', 'bomba'], ['Torre', 'torre', 'torre']];
  // limites editáveis: rótulo, campo, casas
  const LIMITES: [string, 'dt_agua_c' | 'velocidade_max_m_s' | 'perda_max_pa_m' | 'margem_bomba_pct', number][] = [
    ['ΔT da água (°C)', 'dt_agua_c', 1], ['Velocidade máx. (m/s)', 'velocidade_max_m_s', 1], ['Perda máx. (Pa/m)', 'perda_max_pa_m', 0], ['Margem da bomba (%)', 'margem_bomba_pct', 0],
  ];
</script>

<div class="mb-3 rounded border border-borda bg-superficie p-3">
  <div class="mb-2 flex gap-2">
    <input class="input flex-1" value={s.nome} onchange={(e) => mudar((x) => (x.nome = e.currentTarget.value))} />
    <button class="btn btn-sm btn-fantasma" onclick={() => alterar('hvac_excluir_agua_gelada', { id: s.id })}>Excluir</button>
  </div>
  <div class="grid grid-cols-4 gap-2">
    {#each EQUIP as [rotulo, tipo, campo]}
      <label><span class="rotulo">{rotulo}</span>
        <select class="input" value={s[campo] ?? ''} onchange={(e) => mudar((x) => (x[campo] = numero(e.currentTarget.value)))}>
          <option value="">—</option>
          {#each doTipo(tipo) as i}<option value={i.id}>{nome(i)}</option>{/each}
        </select>
      </label>
    {/each}
    <label><span class="rotulo">Tubulação</span>
      <select class="input" value={s.material} onchange={(e) => mudar((x) => (x.material = e.currentTarget.value as MaterialTubo))}>
        <option value="aco_sch40">Aço carbono Schedule 40</option>
        <option value="pvc_soldavel">PVC soldável (NBR 5648)</option>
      </select>
    </label>
    <label class="flex items-end gap-2 t-texto"><input type="checkbox" checked={s.condensacao_agua} onchange={(e) => mudar((x) => (x.condensacao_agua = e.currentTarget.checked))} /> Condensação a água</label>
    {#each LIMITES as [rotulo, campo, casas]}
      <label><span class="rotulo">{rotulo}</span><CampoNumero valor={s[campo]} {casas} min={0} aoMudar={(v) => v !== null && mudar((x) => (x[campo] = v))} /></label>
    {/each}
  </div>

  <table class="tabela mt-2">
    <thead><tr><th class="num">Trecho</th><th class="num">Sai de</th><th class="num">m</th><th class="num" title="Perdas localizadas em % do comprimento">Acess. %</th><th>Ambiente</th><th>Fancoil</th><th class="num">Qtd</th><th class="num">m³/h</th><th class="num">Diâmetro</th><th class="num">m/s</th><th class="num">Pa/m</th><th></th></tr></thead>
    <tbody>
      {#each s.trechos as t, i (t.id)}
        {@const c = calc(t.id)}
        <tr>
          <td class="num">{t.id}</td>
          <td class="w-16"><CampoNumero valor={t.pai} casas={0} min={0} classe="h-7" titulo="0 = chiller" aoMudar={(v) => trecho(i, (x) => (x.pai = v ?? 0))} /></td>
          <td class="w-20"><CampoNumero valor={t.comprimento_m} casas={1} min={0} classe="h-7" aoMudar={(v) => trecho(i, (x) => (x.comprimento_m = v ?? 0))} /></td>
          <td class="w-16"><CampoNumero valor={t.acessorios_pct} casas={0} min={0} classe="h-7" aoMudar={(v) => trecho(i, (x) => (x.acessorios_pct = v ?? 0))} /></td>
          <td>
            <select class="input h-7" value={t.ambiente ?? ''} onchange={(e) => trecho(i, (x) => (x.ambiente = numero(e.currentTarget.value)))}>
              <option value="">—</option>
              {#each ambientes as a}<option value={a.id}>{a.nome}</option>{/each}
            </select>
          </td>
          <td>
            <select class="input h-7" value={t.fancoil ?? ''} onchange={(e) => trecho(i, (x) => (x.fancoil = numero(e.currentTarget.value)))}>
              <option value="">—</option>
              {#each doTipo('fancoil') as f}<option value={f.id}>{nome(f)}</option>{/each}
            </select>
          </td>
          <td class="w-16"><CampoNumero valor={t.quantidade} casas={0} min={1} classe="h-7" aoMudar={(v) => trecho(i, (x) => (x.quantidade = v ?? 1))} /></td>
          <td class="num">{br(c?.vazao_m3h, 2)}</td><td class="num">{c?.diametro ?? ''}</td><td class="num">{br(c?.velocidade_m_s, 2)}</td><td class="num">{br(c?.perda_pa_m)}</td>
          <td><button class="btn btn-sm btn-fantasma" onclick={() => mudar((x) => x.trechos.splice(i, 1))}>✕</button></td>
        </tr>
      {/each}
    </tbody>
  </table>
  <button class="btn btn-sm mt-1" onclick={novoTrecho}>Novo trecho</button>

  {#if r}
    <div class="mt-2 grid grid-cols-3 gap-2 t-texto">
      <span>Vazão total <b>{br(r.vazao_m3h, 2)} m³/h</b></span>
      <span>Bomba <b>{br(r.altura_mca, 1)} mca</b> (crítico: trecho {r.ponta_critica})</span>
      <span>Pico simultâneo <b>{br(r.simultanea_kcal_h)} kcal/h</b> às {HORAS[r.hora_indice]} h</span>
      <span>Chiller {br(r.capacidade_kcal_h)} kcal/h</span>
      {#if r.rejeicao_kcal_h}<span>Torre: rejeitar {br(r.rejeicao_kcal_h)} kcal/h</span>{/if}
    </div>
  {/if}
</div>
