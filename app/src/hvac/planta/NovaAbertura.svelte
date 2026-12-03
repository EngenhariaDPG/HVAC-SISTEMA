<!-- A altura (e o peitoril) da janela ou porta recém-desenhada. A largura veio do desenho. -->
<script lang="ts">
  import { untrack } from 'svelte';
  import type { Ambiente } from '../gerado/api';
  import { alterar } from '../estado.svelte';
  import { br } from '../formato';
  import CampoNumero from '../ui/CampoNumero.svelte';

  let { dados, peDireito, fechar }: {
    dados: { ambiente: Ambiente; parede: number; posicao: number; largura: number; tipo: 'janela' | 'porta' };
    peDireito: number;
    fechar: () => void;
  } = $props();

  // valores iniciais do formulário: os do desenho (o usuário pode mudar antes de criar)
  const inicio = untrack(() => dados);
  let tipo = $state(inicio.tipo);
  let largura = $state(Math.round(inicio.largura * 100) / 100);
  let altura = $state(inicio.tipo === 'janela' ? 1.2 : 2.1);
  let peitoril = $state(inicio.tipo === 'janela' ? 1.0 : 0);

  async function criar() {
    const ok = await alterar('hvac_adicionar_abertura', {
      id: dados.ambiente.id,
      abertura: { id: 0, parede: dados.parede, tipo, posicao_m: dados.posicao, largura_m: largura, altura_m: altura, peitoril_m: peitoril },
    });
    if (ok) fechar();
  }
</script>

<form class="card absolute top-4 left-4 grid w-80 grid-cols-2 gap-2 p-3" onsubmit={(e) => { e.preventDefault(); criar(); }}>
  <span class="col-span-2 t-cartao font-semibold">Nova {tipo} — parede {dados.parede + 1}</span>
  <label class="col-span-2">
    <span class="rotulo">Tipo</span>
    <select class="input" bind:value={tipo}><option value="janela">Janela</option><option value="porta">Porta</option></select>
  </label>
  <label><span class="rotulo">Largura (m)</span><CampoNumero valor={largura} min={0.05} aoMudar={(v) => (largura = v ?? largura)} /></label>
  <label><span class="rotulo">Altura (m)</span><CampoNumero valor={altura} min={0.05} max={peDireito} aoMudar={(v) => (altura = v ?? altura)} /></label>
  <label class="col-span-2"><span class="rotulo">Peitoril (m)</span><CampoNumero valor={peitoril} min={0} aoMudar={(v) => (peitoril = v ?? 0)} /></label>
  <span class="col-span-2 t-legenda text-texto-3">Área {br(largura * altura, 2)} m² · pé-direito {br(peDireito, 2)} m</span>
  <div class="col-span-2 flex justify-end gap-2">
    <button type="button" class="btn btn-sm" onclick={fechar}>Cancelar</button>
    <button class="btn btn-sm btn-primario">Criar</button>
  </div>
</form>
