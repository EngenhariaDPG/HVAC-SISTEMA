<!-- Cartão "Local da obra e clima externo" da tela Projeto: o município (lista do IBGE) dá as
     coordenadas, a altitude e o fuso; a cidade da NBR 16401-1:2024 de clima mais parecido vem
     sugerida, e a frequência (0,4, 1 ou 2 %) escolhe a linha da tabela. Tudo aplica o clima externo
     de projeto (bulbo seco, umidade e pressão) e, para o RTS, o mês e a amplitude. -->
<script lang="ts">
  import type { OpcaoCidade } from '../gerado/api';
  import { estado, alterar } from '../estado.svelte';
  import { chamar } from '../api';
  import { tratarErro } from '$lib/canal';
  import { br } from '../formato';
  import CampoNumero from './CampoNumero.svelte';

  const p = $derived(estado.painel!.projeto);
  let municipios = $state<string[]>([]);
  let cidades = $state<OpcaoCidade[]>([]);
  const FREQ: [number, string][] = [[0.4, '0,4 % (projetos críticos)'], [1, '1 % (comercial e residencial)'], [2, '2 %']];

  chamar('hvac_municipios').then((m) => (municipios = m)).catch(tratarErro);

  // a lista de cidades da norma depende do local: recarrega quando ele muda
  $effect(() => {
    void p.local.latitude;
    void p.local.longitude;
    void p.local.altitude_m;
    chamar('hvac_cidades_clima').then((c) => (cidades = c)).catch(tratarErro);
  });

  /** "Juiz de Fora - MG" → município e UF. */
  function escolher(texto: string, altitude: number | null = null) {
    const m = texto.match(/^(.*)\s+-\s+([A-Z]{2})$/);
    if (!m) return;
    alterar('hvac_definir_local', { municipio: m[1].trim(), uf: m[2], altitude_m: altitude });
  }

  const cidadeAtual = $derived(cidades.find((c) => c.nome === p.clima.cidade));
  const i = $derived([0.4, 1, 2].indexOf(p.clima.frequencia_pct));
</script>

<section class="card">
  <div class="card-titulo">Local da obra e clima externo (NBR 16401-1:2024)</div>
  <div class="grid grid-cols-3 gap-3 p-4">
    <label class="col-span-2">
      <span class="rotulo">Município da obra</span>
      <input class="input" list="municipios-ibge" placeholder="Digite e escolha: Juiz de Fora - MG"
        value={p.local.municipio ? `${p.local.municipio} - ${p.local.uf}` : ''}
        onchange={(e) => escolher(e.currentTarget.value)} />
      <datalist id="municipios-ibge">{#each municipios as m}<option value={m}></option>{/each}</datalist>
    </label>
    <label>
      <span class="rotulo">Altitude (m)</span>
      <CampoNumero valor={p.local.altitude_m} casas={0} min={-100} max={6000}
        titulo="Altitude da sede do município (IBGE); corrija se a obra estiver noutra cota"
        aoMudar={(v) => v !== null && p.local.municipio && escolher(`${p.local.municipio} - ${p.local.uf}`, v)} />
    </label>
    {#if p.local.municipio}
      <p class="col-span-3 t-legenda text-texto-3">
        Latitude {br(p.local.latitude, 3)}°, longitude {br(p.local.longitude, 3)}°, fuso {br(p.local.fuso_h, 0)} h.
      </p>
    {/if}
    <label class="col-span-2">
      <span class="rotulo">Cidade de referência da norma</span>
      <select class="input" value={p.clima.cidade}
        onchange={(e) => alterar('hvac_aplicar_cidade', { cidade: e.currentTarget.value, frequencia_pct: p.clima.frequencia_pct })}>
        {#if !p.clima.cidade}<option value="">(condições digitadas à mão)</option>{/if}
        {#each cidades as c}
          <option value={c.nome}>{c.nome} - {c.uf} · {br(c.distancia_km, 0)} km, {c.diferenca_altitude_m >= 0 ? '+' : ''}{br(c.diferenca_altitude_m, 0)} m{c.sugerida ? ' · sugerida' : ''}</option>
        {/each}
      </select>
    </label>
    <label>
      <span class="rotulo">Frequência (verão)</span>
      <select class="input" value={p.clima.frequencia_pct} disabled={!p.clima.cidade}
        onchange={(e) => alterar('hvac_aplicar_cidade', { cidade: p.clima.cidade, frequencia_pct: Number(e.currentTarget.value) })}>
        {#each FREQ as [f, n]}<option value={f}>{n}</option>{/each}
      </select>
    </label>
    {#if cidadeAtual && i >= 0}
      <p class="col-span-3 t-texto">
        Externa: <b>{br(cidadeAtual.tbs_tbuc[i][0], 1)} °C</b> de bulbo seco, {br(cidadeAtual.tbs_tbuc[i][1], 1)} °C de bulbo úmido
        coincidente → <b>{br(p.clima.ur_ext, 0)} %</b> de umidade a {br(cidadeAtual.pressao_kpa, 2)} kPa.
        Mês mais quente {p.rts.mes}, variação diária {br(p.rts.amplitude_c, 1)} °C.
      </p>
      {#if cidadeAtual.nota}<p class="col-span-3 t-legenda text-alerta">{cidadeAtual.nota}</p>{/if}
    {/if}
  </div>
</section>
