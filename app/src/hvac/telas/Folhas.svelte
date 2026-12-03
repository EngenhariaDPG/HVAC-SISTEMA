<!-- Tela Folhas: a configuração do desenho (formato, escala, carimbo, camadas, notas) à esquerda e a
     prévia da folha à direita, com "Salvar DXF" (AutoCAD) e "Imprimir / salvar PDF". -->
<script lang="ts">
  import type { ConfigFolhas, FolhaDesenhada, FormatoFolha } from '../gerado/api';
  import { estado, alterar, copia } from '../estado.svelte';
  import { chamar, salvarComo } from '../api';
  import { tratarErro } from '$lib/canal';
  import { toast } from '$lib/toast.svelte';
  import CampoNumero from '../ui/CampoNumero.svelte';
  import DetalhesFolha from '../ui/DetalhesFolha.svelte';

  const CHAVES: [string, string][] = [
    ['', '(texto fixo)'], ['obra', 'Obra'], ['cliente', 'Cliente'], ['endereco', 'Endereço'], ['responsavel', 'Responsável'],
    ['crea', 'CREA'], ['art', 'ART'], ['revisao', 'Revisão'], ['data', 'Data de hoje'], ['escala', 'Escala'], ['folha', 'Número da folha'], ['titulo', 'Título da folha'],
  ];
  const cfg = $derived(estado.painel!.projeto.folhas);
  let numero = $state(1);
  // a planta e uma folha de detalhes para cada seis detalhes
  const totalFolhas = $derived(1 + Math.ceil(cfg.detalhes.length / 6));
  $effect(() => {
    if (numero > totalFolhas) numero = totalFolhas;
  });
  let folha = $state<FolhaDesenhada | null>(null);
  let quadro: HTMLIFrameElement | undefined = $state();

  // redesenha a prévia quando o projeto muda ou a folha troca
  $effect(() => {
    void estado.painel;
    const n = numero;
    chamar('hvac_folha', { numero: n }).then((f) => (folha = f)).catch(tratarErro);
  });

  function mudar(f: (c: ConfigFolhas) => void) {
    const c = copia(cfg);
    f(c);
    alterar('hvac_definir_folhas', { config: c });
  }

  async function exportar() {
    const nome = `${estado.painel!.projeto.obra.obra || 'projeto'} - folha ${numero}.dxf`;
    const caminho = await salvarComo('Salvar folha', nome, { nome: 'Desenho DXF', extensoes: ['dxf', 'svg'] });
    if (!caminho) return;
    try {
      await chamar('hvac_exportar_folha', { numero, caminho });
      toast.ok('Folha salva');
    } catch (e) {
      tratarErro(e);
    }
  }

  // página de impressão do tamanho do papel (o Windows salva em PDF)
  const pagina = $derived(
    folha
      ? `<!doctype html><html><head><style>@page{size:${folha.largura_mm}mm ${folha.altura_mm}mm;margin:0}html,body{margin:0}svg{display:block}</style></head><body>${folha.svg}</body></html>`
      : '',
  );
</script>

<div class="flex h-full">
  <aside class="flex w-96 shrink-0 flex-col gap-4 overflow-y-auto border-r border-borda bg-superficie p-4">
    <div class="grid grid-cols-2 gap-3">
      <label><span class="rotulo">Formato</span>
        <select class="input" value={cfg.formato} onchange={(e) => mudar((c) => (c.formato = e.currentTarget.value as FormatoFolha))}>
          {#each ['a0', 'a1', 'a2', 'a3'] as f}<option value={f}>{f.toUpperCase()}</option>{/each}
        </select>
      </label>
      <label><span class="rotulo">Escala 1: (vazio = automática)</span><CampoNumero valor={cfg.escala || null} casas={0} vazio min={1} aoMudar={(v) => mudar((c) => (c.escala = v ?? 0))} /></label>
      <label class="col-span-2"><span class="rotulo">Empresa (cabeça do carimbo)</span><input class="input" value={cfg.empresa} onchange={(e) => mudar((c) => (c.empresa = e.currentTarget.value))} /></label>
      <label class="col-span-2 flex items-center gap-2 t-texto"><input type="checkbox" checked={cfg.quadro_de_cargas} onchange={(e) => mudar((c) => (c.quadro_de_cargas = e.currentTarget.checked))} /> Quadro de cargas na planta</label>
    </div>

    <div>
      <div class="mb-1 flex items-center justify-between"><span class="rotulo mb-0">Carimbo</span>
        <button class="btn btn-sm" onclick={() => mudar((c) => c.carimbo.push({ rotulo: 'Novo campo', valor: '', chave: '' }))}>Adicionar campo</button>
      </div>
      {#each cfg.carimbo as campo, i}
        <div class="mb-1 grid grid-cols-[1fr_1fr_auto] gap-1">
          <input class="input h-7" value={campo.rotulo} onchange={(e) => mudar((c) => (c.carimbo[i].rotulo = e.currentTarget.value))} />
          {#if campo.chave}
            <select class="input h-7" value={campo.chave} onchange={(e) => mudar((c) => (c.carimbo[i].chave = e.currentTarget.value))}>{#each CHAVES as [k, n]}<option value={k}>{n}</option>{/each}</select>
          {:else}
            <input class="input h-7" placeholder="texto fixo" value={campo.valor} onchange={(e) => mudar((c) => (c.carimbo[i].valor = e.currentTarget.value))} />
          {/if}
          <button class="btn btn-sm btn-fantasma" title="Tirar" onclick={() => mudar((c) => c.carimbo.splice(i, 1))}>✕</button>
        </div>
      {/each}
    </div>

    <div>
      <span class="rotulo">Camadas (nome no DXF, cor do AutoCAD, visível)</span>
      {#each cfg.camadas as cam, i}
        <div class="mb-1 grid grid-cols-[1fr_4rem_auto] items-center gap-1">
          <input class="input h-7" value={cam.nome} onchange={(e) => mudar((c) => (c.camadas[i].nome = e.currentTarget.value))} />
          <CampoNumero valor={cam.cor} casas={0} min={1} max={255} classe="h-7" aoMudar={(v) => v !== null && mudar((c) => (c.camadas[i].cor = v))} />
          <input type="checkbox" checked={cam.visivel} onchange={(e) => mudar((c) => (c.camadas[i].visivel = e.currentTarget.checked))} />
        </div>
      {/each}
    </div>

    <label><span class="rotulo">Notas gerais (uma por linha)</span>
      <textarea class="input h-28" value={cfg.notas.join('\n')} onchange={(e) => mudar((c) => (c.notas = e.currentTarget.value.split('\n').map((l) => l.trim()).filter(Boolean)))}></textarea>
    </label>
    <DetalhesFolha />
  </aside>

  <div class="flex min-w-0 flex-1 flex-col">
    <div class="flex h-10 shrink-0 items-center gap-2 border-b border-borda bg-superficie px-3">
      {#each Array.from({ length: totalFolhas }, (_, k) => k + 1) as n}
        <button class="btn btn-sm {numero === n ? 'btn-escolhido' : 'btn-fantasma'}" onclick={() => (numero = n)}>{n} — {n === 1 ? 'Planta de climatização' : 'Detalhes típicos'}</button>
      {/each}
      {#each folha?.alertas ?? [] as a}<span class="t-legenda text-alerta">{a}</span>{/each}
      <span class="ml-auto flex gap-2">
        <button class="btn btn-sm" onclick={exportar}>Salvar DXF</button>
        <button class="btn btn-sm btn-primario" onclick={() => quadro?.contentWindow?.print()}>Imprimir / salvar PDF</button>
      </span>
    </div>
    <div class="min-h-0 flex-1 overflow-auto bg-fundo p-4">
      {#if folha}<div class="folha mx-auto bg-white shadow">{@html folha.svg}</div>{/if}
    </div>
    <iframe bind:this={quadro} title="Impressão" class="hidden" srcdoc={pagina}></iframe>
  </div>
</div>

<style>
  .folha :global(svg) {
    width: 100%;
    height: auto;
    display: block;
  }
</style>
