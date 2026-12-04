<!-- Tela 6 — Cadastro: os equipamentos e terminais que o usuário usa. Preenche à mão ou copia do
     catálogo de fabricantes (dados públicos, com a fonte anotada no item). Vale para todos os
     projetos; a seleção automática usa só este cadastro. -->
<script lang="ts">
  import type { Cadastro, ItemCadastro, TipoItem } from '../gerado/api';
  import { chamar } from '../api';
  import { br } from '../formato';
  import { tratarErro } from '$lib/canal';
  import { toast } from '$lib/toast.svelte';
  import CampoNumero from '../ui/CampoNumero.svelte';
  import { recarregar } from '../estado.svelte';
  import CatalogoFabricantes from '../ui/CatalogoFabricantes.svelte';

  const TIPOS: [TipoItem, string][] = [
    ['evaporadora', 'Evaporadora'], ['condensadora', 'Condensadora'], ['difusor', 'Difusor'], ['grelha', 'Grelha'],
    ['veneziana', 'Veneziana'], ['filtro', 'Filtro'], ['ventilador', 'Ventilador'], ['exaustor', 'Exaustor'],
    ['condensadora_vrf', 'Condensadora VRF'], ['fancoil', 'Fancoil'], ['chiller', 'Chiller'], ['bomba', 'Bomba'], ['torre', 'Torre'],
  ];
  // limites da condensadora VRF (manual do fabricante): rótulo, campo
  const LIMITES_VRF: [string, 'taxa_min_pct' | 'taxa_max_pct' | 'total_max_m' | 'maior_max_m' | 'apos_primeira_max_m' | 'desnivel_max_m' | 'desnivel_internas_max_m'][] = [
    ['Taxa mínima (%)', 'taxa_min_pct'], ['Taxa máxima (%)', 'taxa_max_pct'], ['Comprimento total máx. (m)', 'total_max_m'], ['Maior comprimento real máx. (m)', 'maior_max_m'],
    ['Após a 1ª derivação máx. (m)', 'apos_primeira_max_m'], ['Desnível cond. × evap. máx. (m)', 'desnivel_max_m'], ['Desnível entre evap. máx. (m)', 'desnivel_internas_max_m'],
  ];
  const AGUA = ['fancoil', 'chiller', 'bomba'];
  const vazio = (): ItemCadastro => ({ id: 0, tipo: 'evaporadora', fabricante: '', modelo: '', capacidade_kcal_h: 0, vazao_m3_h: 0, potencia_w: 0, pressao_pa: 0, observacao: '', tubo_liquido: '', tubo_succao: '', comprimento_max_m: 0, desnivel_max_m: 0, comprimento_com_carga_m: 0, carga_adicional_g_m: 0, dreno: '', inclinacao_dreno_pct: 1,
    vazao_agua_m3h: 0, perda_agua_kpa: 0, altura_mca: 0, origem: '',
    vrf: { taxa_min_pct: 50, taxa_max_pct: 130, total_max_m: 0, maior_max_m: 0, apos_primeira_max_m: 0, desnivel_max_m: 0, desnivel_internas_max_m: 0, faixas: [] } });

  let cadastro = $state<Cadastro>({ itens: [], detalhes: [], proximo_id: 1 });
  let item = $state<ItemCadastro>(vazio());
  let filtro = $state<TipoItem | ''>('');
  let catalogoAberto = $state(false);

  $effect(() => {
    chamar('hvac_cadastro').then((c) => (cadastro = c)).catch(tratarErro);
  });

  const lista = $derived(cadastro.itens.filter((i) => !filtro || i.tipo === filtro));

  async function salvar() {
    try {
      cadastro = await chamar('hvac_salvar_item', { item });
      await recarregar();
      toast.ok(item.id ? 'Item alterado' : 'Item cadastrado');
      item = vazio();
    } catch (e) {
      tratarErro(e);
    }
  }

  async function excluir(id: number) {
    if (!confirm('Excluir este item do cadastro?')) return;
    try {
      cadastro = await chamar('hvac_excluir_item', { id });
      await recarregar();
      if (item.id === id) item = vazio();
    } catch (e) {
      tratarErro(e);
    }
  }
</script>

<div class="grid h-full grid-cols-3 gap-4 overflow-hidden p-5">
  <section class="card col-span-2 flex min-h-0 flex-col">
    <div class="card-titulo">
      <span>Cadastro de equipamentos e terminais</span>
      <button class="btn btn-sm btn-primario ml-auto mr-2" onclick={() => (catalogoAberto = true)}>Catálogo de fabricantes…</button>
      <select class="input h-7 w-48" bind:value={filtro}>
        <option value="">Todos os tipos</option>
        {#each TIPOS as [v, n]}<option value={v}>{n}</option>{/each}
      </select>
    </div>
    <div class="min-h-0 flex-1 overflow-y-auto">
      <table class="tabela">
        <thead><tr><th>Tipo</th><th>Fabricante</th><th>Modelo</th><th class="num">kcal/h</th><th class="num">TR</th><th class="num">m³/h</th><th class="num">W</th><th class="num">Pa</th><th></th></tr></thead>
        <tbody>
          {#each lista as i (i.id)}
            <tr class="clicavel {i.id === item.id ? 'selecionada' : ''}" onclick={() => (item = JSON.parse(JSON.stringify(i)))}>
              <td>{TIPOS.find(([v]) => v === i.tipo)?.[1]}</td><td>{i.fabricante}</td><td title={i.origem}>{i.modelo}{#if i.origem}<span class="ml-1 t-legenda text-texto-3">(catálogo)</span>{/if}</td>
              <td class="num">{br(i.capacidade_kcal_h)}</td><td class="num">{br(i.capacidade_kcal_h / 3024, 2)}</td>
              <td class="num">{br(i.vazao_m3_h)}</td><td class="num">{br(i.potencia_w)}</td><td class="num">{br(i.pressao_pa)}</td>
              <td><button class="btn btn-sm btn-fantasma" onclick={(e) => { e.stopPropagation(); excluir(i.id); }}>✕</button></td>
            </tr>
          {:else}
            <tr><td colspan="9" class="p-6 text-center text-texto-3">Nada cadastrado. Copie do “Catálogo de fabricantes” ou preencha ao lado com os dados do manual.</td></tr>
          {/each}
        </tbody>
      </table>
    </div>
  </section>

  <section class="card flex flex-col">
    <div class="card-titulo">{item.id ? 'Alterar item' : 'Novo item'}</div>
    <form class="grid grid-cols-2 gap-3 p-4" onsubmit={(e) => { e.preventDefault(); salvar(); }}>
      <label class="col-span-2"><span class="rotulo">Tipo</span><select class="input" bind:value={item.tipo}>{#each TIPOS as [v, n]}<option value={v}>{n}</option>{/each}</select></label>
      <label><span class="rotulo">Fabricante</span><input class="input" bind:value={item.fabricante} /></label>
      <label><span class="rotulo">Modelo</span><input class="input" bind:value={item.modelo} /></label>
      <label><span class="rotulo">Capacidade (kcal/h)</span><CampoNumero valor={item.capacidade_kcal_h} casas={0} min={0} aoMudar={(v) => (item.capacidade_kcal_h = v ?? 0)} /></label>
      <label><span class="rotulo">Vazão (m³/h)</span><CampoNumero valor={item.vazao_m3_h} casas={0} min={0} aoMudar={(v) => (item.vazao_m3_h = v ?? 0)} /></label>
      <label><span class="rotulo">Potência (W)</span><CampoNumero valor={item.potencia_w} casas={0} min={0} aoMudar={(v) => (item.potencia_w = v ?? 0)} /></label>
      <label><span class="rotulo">Pressão (Pa)</span><CampoNumero valor={item.pressao_pa} casas={0} min={0} aoMudar={(v) => (item.pressao_pa = v ?? 0)} /></label>
      <label class="col-span-2"><span class="rotulo">Observação (tensão, gás, classe do filtro…)</span><input class="input" bind:value={item.observacao} title={item.observacao} /></label>
      {#if item.origem}<p class="col-span-2 t-legenda text-texto-3">Origem: {item.origem}. Confira no manual antes de usar.</p>{/if}
      {#if item.tipo === 'evaporadora' || item.tipo === 'condensadora'}
        <span class="col-span-2 rotulo mt-2">Linha frigorígena (manual do fabricante)</span>
        <label><span class="rotulo">Tubo de líquido</span><input class="input" placeholder={'1/4"'} bind:value={item.tubo_liquido} /></label>
        <label><span class="rotulo">Tubo de sucção</span><input class="input" placeholder={'1/2"'} bind:value={item.tubo_succao} /></label>
        <label><span class="rotulo">Comprimento máximo (m)</span><CampoNumero valor={item.comprimento_max_m} casas={1} min={0} aoMudar={(v) => (item.comprimento_max_m = v ?? 0)} /></label>
        <label><span class="rotulo">Desnível máximo (m)</span><CampoNumero valor={item.desnivel_max_m} casas={1} min={0} aoMudar={(v) => (item.desnivel_max_m = v ?? 0)} /></label>
        <label><span class="rotulo">Comprimento com carga de fábrica (m)</span><CampoNumero valor={item.comprimento_com_carga_m} casas={1} min={0} aoMudar={(v) => (item.comprimento_com_carga_m = v ?? 0)} /></label>
        <label><span class="rotulo">Carga adicional (g/m)</span><CampoNumero valor={item.carga_adicional_g_m} casas={0} min={0} aoMudar={(v) => (item.carga_adicional_g_m = v ?? 0)} /></label>
      {/if}
      {#if item.tipo === 'evaporadora'}
        <span class="col-span-2 rotulo mt-2">Dreno (manual do fabricante)</span>
        <label><span class="rotulo">Diâmetro da conexão</span><input class="input" placeholder={'3/4"'} bind:value={item.dreno} /></label>
        <label><span class="rotulo">Inclinação mínima (%)</span><CampoNumero valor={item.inclinacao_dreno_pct} casas={1} min={0} aoMudar={(v) => (item.inclinacao_dreno_pct = v ?? 1)} /></label>
      {/if}
      {#if AGUA.includes(item.tipo)}
        <span class="col-span-2 rotulo mt-2">Lado da água (catálogo)</span>
        <label><span class="rotulo">Vazão de água (m³/h)</span><CampoNumero valor={item.vazao_agua_m3h} casas={2} min={0} aoMudar={(v) => (item.vazao_agua_m3h = v ?? 0)} /></label>
        {#if item.tipo === 'bomba'}
          <label><span class="rotulo">Altura manométrica (mca)</span><CampoNumero valor={item.altura_mca} casas={1} min={0} aoMudar={(v) => (item.altura_mca = v ?? 0)} /></label>
        {:else}
          <label><span class="rotulo">Perda de carga (kPa)</span><CampoNumero valor={item.perda_agua_kpa} casas={1} min={0} aoMudar={(v) => (item.perda_agua_kpa = v ?? 0)} /></label>
        {/if}
      {/if}
      {#if item.tipo === 'condensadora_vrf'}
        <span class="col-span-2 rotulo mt-2">Limites do VRF (manual do fabricante)</span>
        {#each LIMITES_VRF as [rotulo, campo]}
          <label><span class="rotulo">{rotulo}</span><CampoNumero valor={item.vrf[campo]} casas={1} min={0} aoMudar={(v) => (item.vrf[campo] = v ?? 0)} /></label>
        {/each}
        <span class="col-span-2 rotulo mt-2">Tabela de tubulação por capacidade a jusante</span>
        <table class="tabela col-span-2">
          <thead><tr><th class="num">Até kcal/h</th><th>Líquido</th><th>Gás</th><th>Derivação</th><th class="num">g/m</th><th></th></tr></thead>
          <tbody>
            {#each item.vrf.faixas as f, i}
              <tr>
                <td class="w-24"><CampoNumero valor={f.ate_kcal_h} casas={0} min={0} classe="h-7" aoMudar={(v) => (f.ate_kcal_h = v ?? 0)} /></td>
                <td><input class="input h-7" bind:value={f.liquido} /></td>
                <td><input class="input h-7" bind:value={f.gas} /></td>
                <td><input class="input h-7" bind:value={f.derivacao} /></td>
                <td class="w-16"><CampoNumero valor={f.carga_g_m} casas={0} min={0} classe="h-7" aoMudar={(v) => (f.carga_g_m = v ?? 0)} /></td>
                <td><button type="button" class="btn btn-sm btn-fantasma" onclick={() => item.vrf.faixas.splice(i, 1)}>✕</button></td>
              </tr>
            {/each}
          </tbody>
        </table>
        <button type="button" class="btn btn-sm col-span-2 justify-self-start" onclick={() => item.vrf.faixas.push({ ate_kcal_h: 0, liquido: '', gas: '', derivacao: '', carga_g_m: 0 })}>Nova faixa</button>
      {/if}
      <div class="col-span-2 flex justify-end gap-2">
        {#if item.id}<button type="button" class="btn" onclick={() => (item = vazio())}>Novo</button>{/if}
        <button class="btn btn-primario">{item.id ? 'Salvar alteração' : 'Cadastrar'}</button>
      </div>
    </form>
  </section>
</div>

<CatalogoFabricantes bind:aberto={catalogoAberto} aoImportar={(c) => (cadastro = c)} />
