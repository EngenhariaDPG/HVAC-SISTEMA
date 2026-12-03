<!-- Tela 1 — Projeto e normas: dados da obra, condições de projeto, materiais, opções e as regras
     normativas por tipo de uso (editáveis, com a marcação de "conferida"). -->
<script lang="ts">
  import type { CategoriaUso, DadosObra } from '../gerado/api';
  import { estado, alterar, copia } from '../estado.svelte';
  import { br } from '../formato';
  import CampoNumero from '../ui/CampoNumero.svelte';
  import EditarRegra from '../ui/EditarRegra.svelte';
  import MetodoCarga from '../ui/MetodoCarga.svelte';
  import LocalObra from '../ui/LocalObra.svelte';

  const p = $derived(estado.painel!.projeto);
  let regra = $state<CategoriaUso | null>(null);

  const camposObra: [keyof DadosObra, string][] = [
    ['obra', 'Obra'], ['cliente', 'Cliente'], ['endereco', 'Endereço'],
    ['responsavel', 'Responsável técnico'], ['crea', 'CREA'], ['art', 'ART'], ['revisao', 'Revisão'],
  ];

  function obra(campo: keyof DadosObra, valor: string) {
    if (p.obra[campo] === valor) return;
    const o = copia(p.obra);
    o[campo] = valor;
    alterar('hvac_definir_obra', { obra: o });
  }

  function clima(campo: 'tbs_ext' | 'ur_ext' | 'tbs_int' | 'ur_int' | 'tbs_insuflamento' | 'ur_insuflamento', v: number | null) {
    if (v === null) return;
    const externa = campo === 'tbs_ext' || campo === 'ur_ext';
    alterar('hvac_definir_clima', { clima: { ...copia(p.clima), [campo]: v, cidade: externa ? '' : p.clima.cidade } });
  }

  type CampoU = 'u_parede_externa' | 'u_parede_interna' | 'u_vidro' | 'u_piso' | 'u_teto' | 'u_telhado' | 'u_porta';
  const camposU: [CampoU, string][] = [
    ['u_parede_externa', 'Parede externa'], ['u_parede_interna', 'Parede interna'], ['u_vidro', 'Vidro'],
    ['u_piso', 'Piso'], ['u_teto', 'Teto (laje)'], ['u_telhado', 'Telhado'], ['u_porta', 'Porta'],
  ];

  function material(campo: CampoU, v: number | null) {
    if (v === null) return;
    alterar('hvac_definir_materiais', { materiais: { ...copia(p.materiais), [campo]: v }, vidro: copia(p.vidro) });
  }

  function vidro(campo: 'persiana' | 'marco' | 'altitude', v: number | null) {
    if (v === null) return;
    alterar('hvac_definir_materiais', { materiais: copia(p.materiais), vidro: { ...copia(p.vidro), [campo]: v } });
  }

  function opcoes(norte: number, nivel: number) {
    alterar('hvac_definir_opcoes', { norte_graus: norte, nivel_ar_externo: nivel, perfil_normativo: p.perfil_normativo });
  }

  function novaRegra() {
    regra = {
      id: '', nome: 'Nova regra', grupo: 'Outros', fp_l_s_pessoa: [], fa_l_s_m2: [], ar_minimo_m3h_pessoa: null,
      ar_externo_m3h_m2: null, ar_total_m3h_m2: null, exaustao_m3h_m2: null, exaustao_renovacoes_h: null,
      pressao: 'indiferente', filtragem: '', m2_por_pessoa: 0, iluminacao_w_m2: 0, fonte: '', conferido: false, observacao: '',
    };
  }
</script>

<div class="h-full overflow-y-auto p-5">
  <div class="grid max-w-[1400px] grid-cols-2 gap-4">
    <section class="card">
      <div class="card-titulo">Obra e responsável técnico</div>
      <div class="grid grid-cols-2 gap-3 p-4">
        {#each camposObra as [campo, nome]}
          <label class={campo === 'obra' || campo === 'endereco' ? 'col-span-2' : ''}>
            <span class="rotulo">{nome}</span>
            <input class="input" value={p.obra[campo]} onchange={(e) => obra(campo, e.currentTarget.value)} />
          </label>
        {/each}
      </div>
    </section>

    <section class="card">
      <div class="card-titulo">Condições de projeto</div>
      <div class="p-4">
        <table class="tabela">
          <thead><tr><th></th><th class="num">TBS (°C)</th><th class="num">UR (%)</th></tr></thead>
          <tbody>
            <tr><td>Externa</td><td><CampoNumero valor={p.clima.tbs_ext} casas={1} aoMudar={(v) => clima('tbs_ext', v)} /></td><td><CampoNumero valor={p.clima.ur_ext} casas={0} min={0} max={100} aoMudar={(v) => clima('ur_ext', v)} /></td></tr>
            <tr><td>Interna</td><td><CampoNumero valor={p.clima.tbs_int} casas={1} aoMudar={(v) => clima('tbs_int', v)} /></td><td><CampoNumero valor={p.clima.ur_int} casas={0} min={0} max={100} aoMudar={(v) => clima('ur_int', v)} /></td></tr>
            <tr><td>Insuflamento</td><td><CampoNumero valor={p.clima.tbs_insuflamento} casas={1} aoMudar={(v) => clima('tbs_insuflamento', v)} /></td><td><CampoNumero valor={p.clima.ur_insuflamento} casas={0} min={0} max={100} aoMudar={(v) => clima('ur_insuflamento', v)} /></td></tr>
          </tbody>
        </table>
        <p class="mt-3 t-legenda text-texto-3">
          Método Carrier, tabelas de latitude {p.clima.latitude} (20 de fevereiro / 20 de outubro). 1 TR = 3.024 kcal/h.
        </p>
        <div class="mt-4 grid grid-cols-2 gap-3">
          <label>
            <span class="rotulo">Norte da planta (graus a partir de "para cima", sentido horário)</span>
            <CampoNumero valor={p.norte_graus} casas={1} min={-360} max={360} aoMudar={(v) => v !== null && opcoes(v, p.nivel_ar_externo)} />
          </label>
          <label>
            <span class="rotulo">Nível de ar externo (NBR 16401-3)</span>
            <select class="input" value={p.nivel_ar_externo} onchange={(e) => opcoes(p.norte_graus, Number(e.currentTarget.value))}>
              <option value={1}>Nível 1 (mínimo)</option><option value={2}>Nível 2</option><option value={3}>Nível 3</option>
            </select>
          </label>
        </div>
      </div>
    </section>

    <section class="card">
      <div class="card-titulo">Transmitâncias (U, kcal/h·m²·°C) e vidros</div>
      <div class="grid grid-cols-4 gap-3 p-4">
        {#each camposU as [campo, nome]}
          <label><span class="rotulo">{nome}</span><CampoNumero valor={p.materiais[campo]} min={0} aoMudar={(v) => material(campo, v)} /></label>
        {/each}
        <label><span class="rotulo">Fator de proteção</span><CampoNumero valor={p.vidro.persiana} casas={2} min={0} aoMudar={(v) => vidro('persiana', v)} /></label>
        <label><span class="rotulo">Fator do marco</span><CampoNumero valor={p.vidro.marco} casas={2} min={0} aoMudar={(v) => vidro('marco', v)} /></label>
        <label><span class="rotulo">Fator de altitude</span><CampoNumero valor={p.vidro.altitude} casas={3} min={0} aoMudar={(v) => vidro('altitude', v)} /></label>
      </div>
    </section>

    <LocalObra />

    <MetodoCarga />

    <section class="card col-span-2">
      <div class="card-titulo">
        <span>Regras por tipo de uso</span>
        <span class="flex gap-2">
          <button class="btn btn-sm" onclick={novaRegra}>Nova regra</button>
          <button class="btn btn-sm" onclick={() => confirm('Voltar as regras de fábrica? As que você criou ficam.') && alterar('hvac_restaurar_categorias', {}, 'Regras de fábrica restauradas')}>Restaurar de fábrica</button>
        </span>
      </div>
      <table class="tabela">
        <thead><tr><th>Tipo de uso</th><th>Grupo</th><th class="num">Fp (L/s·p)</th><th class="num">Fa (L/s·m²)</th><th class="num">Mín. m³/h·p</th><th class="num">Ar total m³/h·m²</th><th>Pressão</th><th>Filtragem</th><th>Fonte</th><th>Conferida</th></tr></thead>
        <tbody>
          {#each p.categorias as c (c.id)}
            <tr class="clicavel" onclick={() => (regra = copia(c))}>
              <td>{c.nome}</td><td class="text-texto-2">{c.grupo}</td>
              <td class="num">{c.fp_l_s_pessoa.length ? br(c.fp_l_s_pessoa[p.nivel_ar_externo - 1] ?? c.fp_l_s_pessoa[0], 1) : '—'}</td>
              <td class="num">{c.fa_l_s_m2.length ? br(c.fa_l_s_m2[p.nivel_ar_externo - 1] ?? c.fa_l_s_m2[0], 2) : '—'}</td>
              <td class="num">{br(c.ar_minimo_m3h_pessoa)}</td><td class="num">{br(c.ar_total_m3h_m2)}</td>
              <td>{c.pressao}</td><td>{c.filtragem}</td><td class="t-legenda text-texto-2">{c.fonte}</td>
              <td class={c.conferido ? 'text-ok' : 'text-alerta'}>{c.conferido ? 'sim' : 'não'}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    </section>
  </div>
</div>

{#if regra}
  <EditarRegra {regra} fechar={() => (regra = null)} />
{/if}
