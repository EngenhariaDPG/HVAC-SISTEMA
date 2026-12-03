<!-- Detalhe de um ambiente: classificação, vizinhos, áreas digitadas (sem contorno), equipamentos e
     os perfis horários. Cada mudança manda o ambiente inteiro (um passo no desfazer). -->
<script lang="ts">
  import type { Ambiente, DistribuicaoAr, OpcaoDistribuicao, Rumo } from '../gerado/api';
  import { chamar } from '../api';
  import { tratarErro } from '$lib/canal';
  import { HORAS, br } from '../formato';
  import CampoNumero from '../ui/CampoNumero.svelte';
  import { resultado } from '../estado.svelte';

  // `estreito`: uma coluna só (no painel Propriedades); sem ele, três colunas lado a lado
  let { a, mudar, estreito = false }: { a: Ambiente; mudar: (a: Ambiente, f: (c: Ambiente) => void) => void; estreito?: boolean } = $props();

  const RUMOS: Rumo[] = ['NORTE', 'NORDESTE', 'LESTE', 'SUDESTE', 'SUL', 'SUDOESTE', 'OESTE', 'NOROESTE'];
  const r = $derived(resultado(a.id));

  // Opções da Tabela 2 da NBR 16401-3 (Ez); vêm do núcleo para a tabela existir num lugar só.
  let distribuicoes = $state<OpcaoDistribuicao[]>([]);
  chamar('hvac_distribuicoes_ar').then((d) => (distribuicoes = d)).catch(tratarErro);

  function fachada(rumo: Rumo) {
    return a.areas_manuais.fachadas.find((f) => f.rumo === rumo);
  }

  function mudarFachada(rumo: Rumo, campo: 'alvenaria_m2' | 'vidro_m2', v: number) {
    mudar(a, (c) => {
      let f = c.areas_manuais.fachadas.find((x) => x.rumo === rumo);
      if (!f) {
        f = { rumo, alvenaria_m2: 0, vidro_m2: 0 };
        c.areas_manuais.fachadas.push(f);
      }
      f[campo] = v;
      c.areas_manuais.fachadas = c.areas_manuais.fachadas.filter((x) => x.alvenaria_m2 > 0 || x.vidro_m2 > 0);
    });
  }

  type QualPerfil = 'pessoas' | 'iluminacao' | 'equipamentos';
  function perfil(q: QualPerfil, c: Ambiente): number[] {
    return q === 'pessoas' ? c.pessoas.perfil : q === 'iluminacao' ? c.iluminacao.perfil : c.perfil_equipamentos;
  }
</script>

<div class="grid gap-4 p-4 {estreito ? 'grid-cols-1' : 'grid-cols-3'}">
  <section class="flex flex-col gap-3">
    {#if !estreito}<h3 class="t-cartao font-semibold">{a.nome}</h3>{/if}
    <label>
      <span class="rotulo">Observação da classificação</span>
      <input class="input" value={a.classificacao.observacao} onchange={(e) => mudar(a, (c) => (c.classificacao.observacao = e.currentTarget.value))} />
    </label>
    <div class="grid grid-cols-2 gap-2">
      <label><span class="rotulo">ΔT paredes internas (°C)</span><CampoNumero valor={a.vizinhos.dt_parede_interna} casas={1} aoMudar={(v) => mudar(a, (c) => (c.vizinhos.dt_parede_interna = v ?? 0))} /></label>
      <label><span class="rotulo">ΔT portas (°C)</span><CampoNumero valor={a.vizinhos.dt_porta} casas={1} aoMudar={(v) => mudar(a, (c) => (c.vizinhos.dt_porta = v ?? 0))} /></label>
      <label><span class="rotulo">ΔT piso (°C)</span><CampoNumero valor={a.vizinhos.dt_piso} casas={1} aoMudar={(v) => mudar(a, (c) => (c.vizinhos.dt_piso = v ?? 0))} /></label>
      <label><span class="rotulo">ΔT forro (°C)</span><CampoNumero valor={a.vizinhos.dt_forro} casas={1} aoMudar={(v) => mudar(a, (c) => (c.vizinhos.dt_forro = v ?? 0))} /></label>
      <label class="col-span-2 flex items-center gap-2 t-texto"><input type="checkbox" checked={a.vizinhos.piso_troca_calor} onchange={(e) => mudar(a, (c) => (c.vizinhos.piso_troca_calor = e.currentTarget.checked))} /> O piso troca calor (sobre solo ou não condicionado)</label>
      <label><span class="rotulo">Cobertura ao sol (0 a 1)</span><CampoNumero valor={a.cobertura.fracao_sol} min={0} max={1} aoMudar={(v) => mudar(a, (c) => (c.cobertura.fracao_sol = v ?? 1))} /></label>
      <label><span class="rotulo">Calor por pessoa (kcal/h)</span><CampoNumero valor={a.pessoas.calor_total_kcal_h} casas={0} min={0} aoMudar={(v) => mudar(a, (c) => (c.pessoas.calor_total_kcal_h = v ?? 0))} /></label>
      <label><span class="rotulo">Fator do reator</span><CampoNumero valor={a.iluminacao.fator_reator} min={0} aoMudar={(v) => mudar(a, (c) => (c.iluminacao.fator_reator = v ?? 1))} /></label>
    </div>
    <label>
      <span class="rotulo">Distribuição do ar (NBR 16401-3, Tabela 2)</span>
      <select class="input" value={a.distribuicao_ar} onchange={(e) => mudar(a, (c) => (c.distribuicao_ar = e.currentTarget.value as DistribuicaoAr))}>
        {#each distribuicoes as d}<option value={d.valor}>{d.descricao} — Ez {br(d.ez, 1)}</option>{/each}
      </select>
    </label>
    {#if r && r.ar.parcelas.length}
      <div>
        <span class="rotulo">Ar externo pela norma</span>
        <ul class="t-legenda text-texto-2">
          {#each r.ar.parcelas as pa}<li>{pa.descricao} = {br(pa.m3h, 1)} m³/h</li>{/each}
          <li class="font-medium text-texto">Adotado: {br(r.ar.adotado_m3h, 1)} m³/h{r.ar.exaustao_m3h ? ` · exaustão ${br(r.ar.exaustao_m3h)} m³/h` : ''}</li>
        </ul>
      </div>
    {/if}
  </section>

  <section class="flex flex-col gap-3">
    {#if a.contorno.length < 3}
      <span class="rotulo">Áreas digitadas (sem contorno)</span>
      <table class="tabela">
        <thead><tr><th>Fachada</th><th class="num">Alvenaria m²</th><th class="num">Vidro m²</th></tr></thead>
        <tbody>
          {#each RUMOS as rumo}
            <tr>
              <td>{rumo}</td>
              <td><CampoNumero valor={fachada(rumo)?.alvenaria_m2 ?? 0} min={0} classe="h-7" aoMudar={(v) => mudarFachada(rumo, 'alvenaria_m2', v ?? 0)} /></td>
              <td><CampoNumero valor={fachada(rumo)?.vidro_m2 ?? 0} min={0} classe="h-7" aoMudar={(v) => mudarFachada(rumo, 'vidro_m2', v ?? 0)} /></td>
            </tr>
          {/each}
        </tbody>
      </table>
      <div class="grid grid-cols-3 gap-2">
        <label><span class="rotulo">Paredes internas m²</span><CampoNumero valor={a.areas_manuais.parede_interna_m2} min={0} aoMudar={(v) => mudar(a, (c) => (c.areas_manuais.parede_interna_m2 = v ?? 0))} /></label>
        <label><span class="rotulo">Vidro interno m²</span><CampoNumero valor={a.areas_manuais.vidro_interno_m2} min={0} aoMudar={(v) => mudar(a, (c) => (c.areas_manuais.vidro_interno_m2 = v ?? 0))} /></label>
        <label><span class="rotulo">Portas m²</span><CampoNumero valor={a.areas_manuais.portas_m2} min={0} aoMudar={(v) => mudar(a, (c) => (c.areas_manuais.portas_m2 = v ?? 0))} /></label>
      </div>
    {:else if r}
      <span class="rotulo">Áreas do contorno</span>
      <table class="tabela">
        <thead><tr><th>Fachada</th><th class="num">Alvenaria m²</th><th class="num">Vidro m²</th></tr></thead>
        <tbody>
          {#each r.levantamento.fachadas.filter((f) => f.alvenaria_m2 + f.vidro_m2 > 0) as f}
            <tr><td>{f.rumo}</td><td class="num">{br(f.alvenaria_m2, 2)}</td><td class="num">{br(f.vidro_m2, 2)}</td></tr>
          {:else}
            <tr><td colspan="3" class="text-texto-3">Sem paredes externas (marque na Planta).</td></tr>
          {/each}
        </tbody>
      </table>
      <p class="t-legenda text-texto-2">Internas {br(r.levantamento.interna_alvenaria_m2, 2)} m² · vidro interno {br(r.levantamento.interna_vidro_m2, 2)} m² · portas {br(r.levantamento.portas_m2, 2)} m²</p>
    {/if}
    <div>
      <div class="mb-1 flex items-center justify-between">
        <span class="rotulo mb-0">Equipamentos que dissipam calor</span>
        <button class="btn btn-sm" onclick={() => mudar(a, (c) => c.equipamentos.push({ nome: 'Equipamento', potencia_w: 100, quantidade: 1 }))}>Adicionar</button>
      </div>
      <table class="tabela">
        <thead><tr><th>Nome</th><th class="num">W</th><th class="num">Qtd.</th><th></th></tr></thead>
        <tbody>
          {#each a.equipamentos as e, i}
            <tr>
              <td><input class="input h-7" value={e.nome} onchange={(ev) => mudar(a, (c) => (c.equipamentos[i].nome = ev.currentTarget.value))} /></td>
              <td class="w-24"><CampoNumero valor={e.potencia_w} casas={0} min={0} classe="h-7" aoMudar={(v) => mudar(a, (c) => (c.equipamentos[i].potencia_w = v ?? 0))} /></td>
              <td class="w-16"><CampoNumero valor={e.quantidade} casas={0} min={0} classe="h-7" aoMudar={(v) => mudar(a, (c) => (c.equipamentos[i].quantidade = v ?? 0))} /></td>
              <td><button class="btn btn-sm btn-fantasma" onclick={() => mudar(a, (c) => c.equipamentos.splice(i, 1))}>✕</button></td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  </section>

  <section class="flex flex-col gap-2 overflow-x-auto">
    <span class="rotulo">Perfis horários (1 = 100 %)</span>
    <table class="t-legenda">
      <thead><tr><th class="pr-2 text-left text-texto-3">h</th><th class="text-texto-3">Pessoas</th><th class="text-texto-3">Ilum.</th><th class="text-texto-3">Equip.</th></tr></thead>
      <tbody>
        {#each HORAS as h, i}
          <tr>
            <td class="pr-2 text-texto-3">{h}</td>
            {#each ['pessoas', 'iluminacao', 'equipamentos'] as QualPerfil[] as q}
              <td class="px-0.5"><CampoNumero valor={perfil(q, a)[i]} min={0} max={2} classe="h-6 w-16 px-1" aoMudar={(v) => mudar(a, (c) => (perfil(q, c)[i] = v ?? 0))} /></td>
            {/each}
          </tr>
        {/each}
      </tbody>
    </table>
  </section>
</div>
