<!-- A planta, no centro da janela: a planta DXF de fundo e os ambientes desenhados à mão por cima.
     A ferramenta ativa vem da faixa de cima (`estado.ferramenta`); o ambiente selecionado aparece
     no painel Propriedades, à direita.
     Ferramentas: selecionar (e arrastar cantos), contorno (clicar os cantos; Enter ou clique no
     primeiro canto fecha), janela e porta (dois cliques sobre a parede e a altura digitada).
     Duto: escolha a rede e clique o percurso (Enter termina; começar na ponta de outro trecho liga os
     dois). Frigorígena: o percurso da linha do ambiente selecionado.
     Roda do mouse = zoom; botão do meio ou direito = arrastar a vista; Shift = ortogonal. -->
<script lang="ts">
  import { onMount } from 'svelte';
  import { estado, alterar, ambiente as ambientePorId, selecionarAmbiente, selecionarTrecho, escalarPlanta, definirNorte, unidadeDaPlanta, UNIDADES_DESENHO, type Ferramenta } from '../estado.svelte';
  import { br, lerNumero } from '../formato';
  import { IndicePontos, aoMilimetro, dentro, distancia, enquadrar, ortogonal, paraMundo, paraTela, paredeMaisProxima, zoom, type Pt, type Vista } from '../planta/desenho';
  import { desenhar } from '../planta/render';
  import NovaAbertura from '../planta/NovaAbertura.svelte';
  import type { Ambiente } from '../gerado/api';
  import { toast } from '$lib/toast.svelte';

  // a ferramenta é escolhida na faixa de cima ou pelas teclas; vive no estado comum
  const ferramenta = $derived(estado.ferramenta);
  let canvas: HTMLCanvasElement | undefined = $state();
  let caixa: HTMLDivElement | undefined = $state();
  let tamanho = $state({ largura: 800, altura: 600 });
  let vista = $state<Vista>({ escala: 40, dx: 400, dy: 300 });
  let cursor = $state<Pt | null>(null);
  let atraido = $state(false);
  let rascunho = $state<Pt[]>([]);
  /** Redesenhando o contorno deste ambiente (`null` = ambiente novo). */
  let redesenhar = $state<number | null>(null);
  let nomeNovo = $state<{ contorno: Pt[]; nome: string } | null>(null);
  let arrasto = $state<{ id: number; indice: number; contorno: Pt[] } | null>(null);
  let pan: { x: number; y: number; vista: Vista } | null = null;
  let abertura = $state<{ ambiente: Ambiente; parede: number; t0: number; t1: number; tipo: 'janela' | 'porta' } | null>(null);
  /** Medida feita com a ferramenta Medir, à espera da distância real (calibrar a escala). */
  let medida = $state<{ medido: number; real: number | null; desenho: boolean } | null>(null);
  let aberturaPronta = $state<{ ambiente: Ambiente; parede: number; posicao: number; largura: number; tipo: 'janela' | 'porta' } | null>(null);

  const projeto = $derived(estado.painel!.projeto);
  const resultados = $derived(estado.painel!.resultado.ambientes);
  // durante o arrasto de um canto, a tela mostra o contorno provisório
  const ambientes = $derived(projeto.ambientes.map((a) => (arrasto && a.id === arrasto.id ? { ...a, contorno: arrasto.contorno } : a)));

  /** Pontos de atração: pontas das linhas visíveis do DXF e cantos dos ambientes. */
  const indice = $derived.by(() => {
    const pts: Pt[] = [];
    const pl = estado.planta;
    if (pl) {
      const ocultas = new Set(pl.camadas_ocultas);
      pl.linhas.forEach((l, i) => {
        if (ocultas.has(pl.camadas[i])) return;
        pts.push({ x: l[0], y: l[1] }, { x: l[2], y: l[3] });
      });
    }
    for (const a of projeto.ambientes) pts.push(...a.contorno);
    // pontas dos trechos: um duto novo começa onde outro termina
    for (const r of projeto.redes) for (const t of r.trechos) pts.push(...t.percurso);
    return new IndicePontos(pts, 0.5);
  });

  function enquadrarTudo() {
    const pts: Pt[] = projeto.ambientes.flatMap((a) => a.contorno);
    const pl = estado.planta;
    if (pl) for (const l of pl.linhas) pts.push({ x: l[0], y: l[1] }, { x: l[2], y: l[3] });
    vista = enquadrar(pts, tamanho.largura, tamanho.altura);
  }

  onMount(() => {
    const ro = new ResizeObserver(([e]) => {
      tamanho = { largura: e.contentRect.width, altura: e.contentRect.height };
    });
    if (caixa) ro.observe(caixa);
    setTimeout(enquadrarTudo, 0);
    return () => ro.disconnect();
  });

  // redesenha a cada mudança de qualquer coisa que aparece
  $effect(() => {
    if (!canvas) return;
    const dpr = window.devicePixelRatio || 1;
    canvas.width = tamanho.largura * dpr;
    canvas.height = tamanho.altura * dpr;
    const ctx = canvas.getContext('2d')!;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    desenhar(ctx, { vista, largura: tamanho.largura, altura: tamanho.altura, planta: estado.planta, ambientes, resultados, selecionado: estado.selecionado, rascunho, cursor, atraido, abertura, norteGraus: projeto.norte_graus, redes: projeto.redes, resultadosRedes: estado.painel!.resultado.redes, rede: estado.rede, trecho: estado.trecho });
  });

  function posicao(e: MouseEvent): Pt {
    const r = canvas!.getBoundingClientRect();
    return { x: e.clientX - r.left, y: e.clientY - r.top };
  }

  /** Ponto do mundo sob o cursor, com atração aos cantos e trava ortogonal (Shift). */
  function pontoDoCursor(e: MouseEvent): Pt {
    let p = paraMundo(vista, posicao(e));
    const raio = 10 / vista.escala;
    const alvo = indice.maisProximo(p, raio);
    atraido = !!alvo;
    if (alvo) return alvo;
    const anterior = rascunho[rascunho.length - 1];
    if (e.shiftKey && anterior) p = ortogonal(p, anterior);
    return aoMilimetro(p);
  }

  function selecionadoComContorno(): Ambiente | undefined {
    const a = ambientePorId(estado.selecionado);
    return a && a.contorno.length >= 3 ? a : undefined;
  }

  function clicarContorno(p: Pt) {
    // clicar no primeiro canto fecha o contorno (só no contorno: duto e frigorígena são abertos)
    if (ferramenta === 'contorno' && rascunho.length >= 3 && distancia(p, rascunho[0]) < 8 / vista.escala) {
      fecharContorno();
      return;
    }
    rascunho = [...rascunho, p];
  }

  async function fecharContorno() {
    if (ferramenta === 'duto' || ferramenta === 'frigorigena') return terminarPercurso();
    if (rascunho.length < 3) return;
    const contorno = rascunho;
    rascunho = [];
    if (redesenhar !== null) {
      await alterar('hvac_definir_contorno', { id: redesenhar, contorno });
      redesenhar = null;
      estado.ferramenta = 'selecionar';
    } else {
      nomeNovo = { contorno, nome: `Ambiente ${projeto.ambientes.length + 1}` };
    }
  }

  /** Termina o percurso de duto (cria o trecho) ou da linha frigorígena (grava no ambiente). */
  async function terminarPercurso() {
    if (rascunho.length < 2) return;
    const percurso = rascunho;
    rascunho = [];
    if (ferramenta === 'duto') {
      if (estado.rede === null) return;
      await alterar('hvac_criar_trecho', { rede: estado.rede, pai: null, percurso });
      selecionarTrecho(estado.rede, estado.painel!.projeto.redes.find((r) => r.id === estado.rede)?.trechos.slice(-1)[0]?.id ?? null);
    } else {
      const a = ambientePorId(estado.selecionado);
      if (!a) return;
      await alterar('hvac_definir_frigorigena', { id: a.id, linha: { ...a.frigorigena, percurso } });
    }
  }

  async function criarAmbiente() {
    if (!nomeNovo) return;
    const { contorno, nome } = nomeNovo;
    nomeNovo = null;
    if (await alterar('hvac_criar_ambiente', { nome, contorno, tipo_uso: null })) {
      const novo = estado.painel!.projeto.ambientes.slice(-1)[0];
      selecionarAmbiente(novo?.id ?? null);
    }
  }

  function clicarAbertura(p: Pt) {
    const a = selecionadoComContorno();
    if (!a) {
      // sem ambiente selecionado: o clique seleciona o ambiente embaixo
      selecionarEm(p);
      return;
    }
    const w = paredeMaisProxima(a.contorno, p);
    if (!w || w.dist > 15 / vista.escala) return;
    if (!abertura) {
      abertura = { ambiente: a, parede: w.indice, t0: w.t, t1: w.t, tipo: ferramenta as 'janela' | 'porta' };
      return;
    }
    const larg = Math.abs(abertura.t1 - abertura.t0);
    if (larg < 0.05) return;
    aberturaPronta = { ambiente: a, parede: abertura.parede, posicao: Math.min(abertura.t0, abertura.t1), largura: larg, tipo: abertura.tipo };
    abertura = null;
  }

  /** Medir e Norte: o primeiro clique marca a base, o segundo termina. */
  async function clicarDoisPontos(p: Pt) {
    if (!rascunho.length) {
      rascunho = [p];
      return;
    }
    const [a] = rascunho;
    rascunho = [];
    if (distancia(a, p) < 1e-6) return;
    if (ferramenta === 'medir') {
      const temDesenho = projeto.ambientes.some((x) => x.contorno.length >= 3);
      medida = { medido: distancia(a, p), real: null, desenho: temDesenho };
    } else {
      // norte: ângulo da direção clicada a partir do "para cima" da planta, no sentido horário
      await definirNorte((Math.atan2(p.x - a.x, p.y - a.y) * 180) / Math.PI);
      estado.ferramenta = 'selecionar';
    }
  }

  /** Aplica a distância real digitada: fator = real ÷ medida. */
  async function aplicarMedida() {
    if (!medida || !medida.real || medida.real <= 0) return;
    const { medido, real, desenho } = medida;
    medida = null;
    estado.conferirEscala = false;
    await escalarPlanta(real / medido, desenho);
    estado.ferramenta = 'selecionar';
  }

  // tamanho do desenho importado (para o aviso de conferir a escala)
  const extensao = $derived.by(() => {
    const l = estado.planta?.linhas;
    if (!l?.length) return null;
    let [x0, y0, x1, y1] = [Infinity, Infinity, -Infinity, -Infinity];
    for (const [a, b, c, d] of l) {
      x0 = Math.min(x0, a, c);
      x1 = Math.max(x1, a, c);
      y0 = Math.min(y0, b, d);
      y1 = Math.max(y1, b, d);
    }
    return { largura: x1 - x0, altura: y1 - y0 };
  });
  const unidade = $derived(unidadeDaPlanta(projeto.planta?.fator_para_metro));

  /** Troca a unidade em que o DXF foi lido (fator = unidade nova ÷ unidade lida). */
  function trocarUnidade(nova: number) {
    const atual = projeto.planta?.fator_para_metro || 1;
    estado.conferirEscala = false;
    escalarPlanta(nova / atual);
  }

  function selecionarEm(p: Pt) {
    // o menor ambiente que contém o ponto (salas dentro de áreas grandes)
    const sob = projeto.ambientes.filter((a) => a.contorno.length >= 3 && dentro(a.contorno, p));
    sob.sort((a, b) => area(a.contorno) - area(b.contorno));
    selecionarAmbiente(sob[0]?.id ?? null);
  }

  function area(c: Pt[]) {
    let s = 0;
    for (let i = 0; i < c.length; i++) s += c[i].x * c[(i + 1) % c.length].y - c[(i + 1) % c.length].x * c[i].y;
    return Math.abs(s / 2);
  }

  function apertar(e: MouseEvent) {
    if (e.button === 1 || e.button === 2) {
      pan = { x: e.clientX, y: e.clientY, vista: { ...vista } };
      e.preventDefault();
      return;
    }
    if (e.button !== 0) return;
    const p = pontoDoCursor(e);
    if (ferramenta === 'contorno') return clicarContorno(p);
    if (ferramenta === 'duto') {
      if (estado.rede === null) return toastRede();
      return clicarContorno(p);
    }
    if (ferramenta === 'frigorigena') {
      if (!ambientePorId(estado.selecionado)) return selecionarEm(p);
      return clicarContorno(p);
    }
    if (ferramenta === 'janela' || ferramenta === 'porta') return clicarAbertura(p);
    if (ferramenta === 'medir' || ferramenta === 'norte') return clicarDoisPontos(p);
    // selecionar: perto de um canto do selecionado começa o arrasto do canto
    const a = selecionadoComContorno();
    if (a) {
      const t = posicao(e);
      const i = a.contorno.findIndex((q) => distancia(paraTela(vista, q), t) < 8);
      if (i >= 0) {
        arrasto = { id: a.id, indice: i, contorno: a.contorno.map((q) => ({ ...q })) };
        return;
      }
    }
    selecionarEm(paraMundo(vista, posicao(e)));
  }

  function mover(e: MouseEvent) {
    if (pan) {
      vista = { ...pan.vista, dx: pan.vista.dx + e.clientX - pan.x, dy: pan.vista.dy + e.clientY - pan.y };
      return;
    }
    cursor = pontoDoCursor(e);
    if (arrasto) {
      const c = [...arrasto.contorno];
      c[arrasto.indice] = cursor;
      arrasto = { ...arrasto, contorno: c };
    }
    if (abertura) {
      const w = paredeMaisProxima(abertura.ambiente.contorno, cursor);
      if (w && w.indice === abertura.parede) abertura = { ...abertura, t1: w.t };
    }
  }

  async function soltar() {
    pan = null;
    if (arrasto) {
      const { id, contorno } = arrasto;
      const original = ambientePorId(id)?.contorno;
      arrasto = null;
      if (JSON.stringify(original) !== JSON.stringify(contorno)) await alterar('hvac_definir_contorno', { id, contorno });
    }
  }

  function roda(e: WheelEvent) {
    e.preventDefault();
    vista = zoom(vista, posicao(e), e.deltaY < 0 ? 1.15 : 1 / 1.15);
  }

  function cancelar() {
    rascunho = [];
    abertura = null;
    redesenhar = null;
    arrasto = null;
  }

  function teclado(e: KeyboardEvent) {
    if (e.target instanceof HTMLInputElement || e.target instanceof HTMLSelectElement || e.target instanceof HTMLTextAreaElement) return;
    if (e.key === 'Escape' && medida) {
      medida = null;
      return;
    }
    if (e.key === 'Escape') {
      // Esc com nada em andamento tira a seleção
      if (!rascunho.length && !abertura && redesenhar === null) selecionarAmbiente(null);
      cancelar();
    }
    else if (e.key === 'Enter') fecharContorno();
    else if (e.key === 'Backspace' && rascunho.length) rascunho = rascunho.slice(0, -1);
    else if (e.key.toLowerCase() === 'c' && !e.ctrlKey) escolher('contorno');
    else if (e.key.toLowerCase() === 'j' && !e.ctrlKey) escolher('janela');
    else if (e.key.toLowerCase() === 'p' && !e.ctrlKey) escolher('porta');
    else if (e.key.toLowerCase() === 'v' && !e.ctrlKey) escolher('selecionar');
    else if (e.key.toLowerCase() === 'f' && !e.ctrlKey) enquadrarTudo();
    else if (e.key.toLowerCase() === 'd' && !e.ctrlKey) escolher('duto');
    else if (e.key.toLowerCase() === 'm' && !e.ctrlKey) escolher('medir');
    else if (e.key.toLowerCase() === 'n' && !e.ctrlKey) escolher('norte');
  }

  function toastRede() {
    toast.erro('Escolha a rede na aba Dutos (ou crie uma na tabela de dutos, embaixo)');
  }

  function escolher(f: Ferramenta) {
    cancelar();
    estado.ferramenta = f;
  }

  // trocou de ferramenta (pela faixa ou pelas teclas): o que estava pela metade é descartado,
  // menos o redesenho de contorno, que começa justamente trocando para a ferramenta Contorno
  let ferramentaAnterior: Ferramenta = estado.ferramenta;
  $effect(() => {
    const f = estado.ferramenta;
    if (f === ferramentaAnterior) return;
    ferramentaAnterior = f;
    if (redesenhar === null || f !== 'contorno') {
      rascunho = [];
      abertura = null;
      if (f !== 'contorno') redesenhar = null;
    }
  });

  // a planta de fundo chegou (abriu o programa, importou, mudou a escala): enquadra
  let plantaEnquadrada: unknown = null;
  $effect(() => {
    const pl = estado.planta;
    if (pl && pl !== plantaEnquadrada) {
      plantaEnquadrada = pl;
      setTimeout(enquadrarTudo, 0);
    }
  });

  // pedidos de fora (faixa, Propriedades, árvore): enquadrar ou redesenhar um contorno
  let ultimoPedido = 0;
  $effect(() => {
    const ped = estado.pedidoPlanta;
    if (!ped || ped.n === ultimoPedido) return;
    ultimoPedido = ped.n;
    if (ped.tipo === 'enquadrar') setTimeout(enquadrarTudo, 0);
    else comecarRedesenho(ped.id);
  });

  /** Redesenhar o contorno do selecionado (as aberturas das paredes que sobrarem ficam). */
  function comecarRedesenho(id: number) {
    cancelar();
    redesenhar = id;
    estado.ferramenta = 'contorno';
  }

  const dica = $derived(
    ferramenta === 'contorno'
      ? `Clique os cantos${redesenhar !== null ? ' do novo contorno' : ''}. Enter ou clique no primeiro canto fecha; Backspace apaga o último; Shift trava na horizontal/vertical; Esc cancela.`
      : ferramenta === 'medir'
        ? rascunho.length ? `Clique o fim da medida (${br(cursor ? distancia(rascunho[0], cursor) : 0, 3)} m no desenho). Esc cancela.` : 'Clique o começo de uma medida conhecida (uma porta, uma parede cotada). O cursor atrai às pontas das linhas.'
      : ferramenta === 'norte'
        ? rascunho.length ? 'Clique na direção do norte (a seta do norte da planta do arquiteto, por exemplo). Esc cancela.' : 'Clique a base da seta do norte da planta.'
      : ferramenta === 'selecionar'
        ? 'Clique num ambiente para selecionar; arraste os cantos do selecionado para editar.'
        : ferramenta === 'duto'
          ? 'Escolha a rede e clique o percurso do trecho; Enter termina. Começar na ponta de outro trecho liga os dois.'
          : ferramenta === 'frigorigena'
            ? 'Selecione o ambiente e clique o percurso da linha até a condensadora; Enter termina.'
            : `Selecione o ambiente, clique o início e o fim da ${ferramenta} sobre a parede e digite a altura.`,
  );
</script>

<svelte:window onkeydown={teclado} onmouseup={soltar} />

<div class="flex h-full flex-col">
    <div class="relative min-h-0 flex-1 bg-fundo" bind:this={caixa}>
      <canvas
        bind:this={canvas}
        class="absolute inset-0 h-full w-full {ferramenta === 'selecionar' ? 'cursor-default' : 'cursor-crosshair'}"
        onmousedown={apertar}
        onmousemove={mover}
        onmouseleave={() => (cursor = null)}
        ondblclick={fecharContorno}
        onwheel={roda}
        oncontextmenu={(e) => e.preventDefault()}
      ></canvas>
      {#if cursor}<span class="pointer-events-none absolute right-3 bottom-2 font-mono t-legenda text-texto-3">x {cursor.x.toFixed(3)} · y {cursor.y.toFixed(3)} m</span>{/if}
      <div class="pointer-events-none absolute bottom-2 left-1/2 -translate-x-1/2 rounded-[2px] bg-superficie/90 px-3 py-1 t-legenda text-texto-2">{dica}</div>
      {#if estado.conferirEscala && projeto.planta && extensao}
        <div class="card absolute top-3 left-1/2 flex -translate-x-1/2 items-center gap-3 px-4 py-2 t-texto">
          <span>
            Planta lida em <b>{unidade?.[0] ?? 'unidade desconhecida'}</b>: o desenho tem {br(extensao.largura, 1)} × {br(extensao.altura, 1)} m. As medidas batem?
          </span>
          <select class="input h-7 w-36" value={unidade?.[1] ?? ''} onchange={(e) => trocarUnidade(Number(e.currentTarget.value))} title="A unidade em que o desenho foi feito">
            {#each UNIDADES_DESENHO as [nome, f]}<option value={f}>{nome}</option>{/each}
          </select>
          <button class="btn btn-sm" onclick={() => (estado.ferramenta = 'medir')}>Medir uma distância conhecida</button>
          <button class="btn btn-sm btn-primario" onclick={() => (estado.conferirEscala = false)}>Está certa</button>
        </div>
      {/if}
      {#if medida}
        <form class="card absolute top-4 left-4 flex w-96 flex-col gap-2 p-3" onsubmit={(e) => { e.preventDefault(); aplicarMedida(); }}>
          <span class="t-cartao font-semibold">Calibrar a escala</span>
          <p class="t-texto text-texto-2">No desenho, essa medida tem <b>{br(medida.medido, 3)} m</b>. Quanto ela mede de verdade?</p>
          <!-- campo simples: o botão Aplicar liga enquanto se digita (vírgula ou ponto) -->
          <label>
            <span class="rotulo">Distância real (m)</span>
            <!-- svelte-ignore a11y_autofocus -->
            <input class="input text-right" inputmode="decimal" autofocus placeholder="ex.: 0,80" oninput={(e) => medida && (medida.real = lerNumero(e.currentTarget.value))} />
          </label>
          {#if medida.real}<p class="t-legenda text-texto-3">Tudo fica {br(medida.real / medida.medido, 4)} vezes maior.</p>{/if}
          <label class="flex items-center gap-2 t-texto"><input type="checkbox" bind:checked={medida.desenho} /> Também os ambientes e dutos já desenhados sobre a planta</label>
          <div class="flex justify-end gap-2">
            <button type="button" class="btn btn-sm" onclick={() => (medida = null)}>Cancelar</button>
            <button class="btn btn-sm btn-primario" disabled={!medida.real}>Aplicar</button>
          </div>
        </form>
      {/if}
      {#if nomeNovo}
        <form class="card absolute top-4 left-4 flex w-80 flex-col gap-2 p-3" onsubmit={(e) => { e.preventDefault(); criarAmbiente(); }}>
          <span class="rotulo">Nome do ambiente</span>
          <!-- svelte-ignore a11y_autofocus -->
          <input class="input" bind:value={nomeNovo.nome} autofocus />
          <div class="flex justify-end gap-2">
            <button type="button" class="btn btn-sm" onclick={() => (nomeNovo = null)}>Cancelar</button>
            <button class="btn btn-sm btn-primario">Criar</button>
          </div>
        </form>
      {/if}
      {#if aberturaPronta}
        <NovaAbertura dados={aberturaPronta} peDireito={aberturaPronta.ambiente.pe_direito_m} fechar={() => (aberturaPronta = null)} />
      {/if}
  </div>
</div>
