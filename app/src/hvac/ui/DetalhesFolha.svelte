<!-- Detalhes típicos das folhas de detalhes (tela Folhas): a lista do projeto, na ordem em que
     entram nas folhas (seis por folha), para subir, descer e tirar; e o que dá para acrescentar:
     os três do programa e os do cadastro (importados de DXF, valem para todos os projetos). -->
<script lang="ts">
  import type { Cadastro, DetalheEscolhido } from '../gerado/api';
  import { estado, alterar, copia } from '../estado.svelte';
  import { chamar, escolherArquivo } from '../api';
  import { tratarErro } from '$lib/canal';
  import { toast } from '$lib/toast.svelte';

  const PADRAO: Record<string, string> = { suporte: 'Suporte de duto', dreno: 'Dreno com sifão', split: 'Instalação de split' };
  const lista = $derived(estado.painel!.projeto.folhas.detalhes);
  let cadastro = $state<Cadastro | null>(null);
  let titulo = $state('');

  chamar('hvac_cadastro').then((c) => (cadastro = c)).catch(tratarErro);

  const nome = (d: DetalheEscolhido) => (d.tipo === 'padrao' ? `${PADRAO[d.detalhe] ?? d.detalhe} (do programa)` : d.detalhe.titulo);

  function gravar(nova: DetalheEscolhido[]) {
    alterar('hvac_definir_detalhes', { detalhes: nova });
  }
  function mover(i: number, passo: number) {
    const nova = copia(lista);
    const j = i + passo;
    if (j < 0 || j >= nova.length) return;
    [nova[i], nova[j]] = [nova[j], nova[i]];
    gravar(nova);
  }
  function acrescentar(valor: string) {
    if (!valor) return;
    const nova = copia(lista);
    if (valor.startsWith('padrao:')) nova.push({ tipo: 'padrao', detalhe: valor.slice(7) });
    else {
      const d = cadastro?.detalhes.find((x) => String(x.id) === valor);
      if (d) nova.push({ tipo: 'proprio', detalhe: copia(d) });
    }
    gravar(nova);
  }

  async function importar() {
    const caminho = await escolherArquivo('Detalhe típico (DXF)', { nome: 'Desenho DXF', extensoes: ['dxf'] });
    if (!caminho) return;
    try {
      cadastro = await chamar('hvac_importar_detalhe', { caminho, titulo });
      titulo = '';
      toast.ok('Detalhe no cadastro: acrescente ao projeto na lista');
    } catch (e) {
      tratarErro(e);
    }
  }
  async function excluirDoCadastro(id: number) {
    try {
      cadastro = await chamar('hvac_excluir_detalhe', { id });
    } catch (e) {
      tratarErro(e);
    }
  }
</script>

<div>
  <span class="rotulo">Detalhes típicos ({lista.length}; {Math.ceil(lista.length / 6)} folha(s) de detalhes)</span>
  <ul class="mt-1 flex flex-col gap-1">
    {#each lista as d, i}
      <li class="flex items-center gap-1 t-texto">
        <span class="w-6 text-texto-3">{i + 1}.</span>
        <span class="flex-1 truncate">{nome(d)}</span>
        <button class="btn btn-sm btn-fantasma" title="Subir" onclick={() => mover(i, -1)}>↑</button>
        <button class="btn btn-sm btn-fantasma" title="Descer" onclick={() => mover(i, 1)}>↓</button>
        <button class="btn btn-sm btn-fantasma" title="Tirar do projeto" onclick={() => gravar(lista.filter((_, k) => k !== i))}>✕</button>
      </li>
    {/each}
  </ul>
  <select class="input mt-2" value="" onchange={(e) => { acrescentar(e.currentTarget.value); e.currentTarget.value = ''; }}>
    <option value="">Acrescentar detalhe…</option>
    <optgroup label="Do programa">
      {#each Object.entries(PADRAO) as [k, n]}<option value={`padrao:${k}`}>{n}</option>{/each}
    </optgroup>
    {#if cadastro?.detalhes.length}
      <optgroup label="Do cadastro">
        {#each cadastro.detalhes as d}<option value={String(d.id)}>{d.titulo}</option>{/each}
      </optgroup>
    {/if}
  </select>
  <div class="mt-2 flex gap-2">
    <input class="input flex-1" placeholder="Título do detalhe a importar" bind:value={titulo} />
    <button class="btn btn-sm" onclick={importar}>Importar DXF</button>
  </div>
  {#if cadastro?.detalhes.length}
    <details class="mt-2 t-legenda">
      <summary class="cursor-pointer text-texto-2">Detalhes do cadastro ({cadastro.detalhes.length})</summary>
      {#each cadastro.detalhes as d}
        <div class="flex items-center gap-2"><span class="flex-1">{d.titulo} · {d.linhas.length} linhas, {d.textos.length} textos</span>
          <button class="btn btn-sm btn-fantasma" onclick={() => excluirDoCadastro(d.id)}>Excluir</button></div>
      {/each}
    </details>
  {/if}
  <p class="mt-1 t-legenda text-texto-3">Cada DXF importado vira um detalhe (sem escala: o programa ajusta ao quadro). Ao acrescentar, o desenho é copiado para o projeto.</p>
</div>
