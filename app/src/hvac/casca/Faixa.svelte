<!-- A faixa de cima, como a do Revit: a linha do título (arquivo, salvar, desfazer, totais do projeto) e
     as abas das etapas do trabalho. Cada aba mostra as suas ferramentas em grupos com nome embaixo.
     Escolher uma ferramenta da planta traz a planta para o centro; os documentos (dados da obra,
     memorial, folhas…) abrem no centro no lugar dela. -->
<script lang="ts">
  import {
    estado,
    alterar,
    novoProjeto,
    abrirProjeto,
    salvarProjeto,
    importarDxf,
    importarPlanilha,
    abrirVista,
    abrirInferior,
    pedirPlanta,
    definirNorte,
    type Aba,
    type Ferramenta,
    type Vista,
    type AbaInferior,
  } from '../estado.svelte';
  import { br } from '../formato';
  import CampoNumero from '../ui/CampoNumero.svelte';

  let { importarIfc }: { importarIfc: () => void } = $props();

  const p = $derived(estado.painel);
  const nomeArquivo = $derived(p?.caminho ? p.caminho.split(/[\\/]/).pop() : 'Projeto sem nome');

  const ABAS: [Aba, string][] = [
    ['arquivo', 'Arquivo'],
    ['arquitetura', 'Arquitetura'],
    ['carga', 'Carga térmica'],
    ['ar', 'Ar externo'],
    ['dutos', 'Dutos'],
    ['frigorigena', 'Frigorígena'],
    ['centrais', 'VRF e água gelada'],
    ['saidas', 'Saídas'],
  ];

  /** Um botão da faixa: o texto, a dica (com a tecla) e o que faz; `ativo` marca o escolhido. */
  type Botao = { texto: string; dica?: string; acao: () => void; ativo?: boolean; desligado?: boolean };
  type Grupo = { nome: string; botoes: Botao[] };

  /** Botão que escolhe uma ferramenta da planta. */
  const ferramenta = (f: Ferramenta, texto: string, tecla: string): Botao => ({
    texto,
    dica: `Tecla ${tecla}`,
    ativo: estado.vista === 'planta' && estado.ferramenta === f,
    acao: () => {
      abrirVista('planta');
      estado.ferramenta = f;
    },
  });
  /** Botão que abre um documento no centro. */
  const vista = (v: Vista, texto: string, dica?: string): Botao => ({ texto, dica, ativo: estado.vista === v, acao: () => abrirVista(v) });
  /** Botão que abre uma tabela no painel de baixo. */
  const tabela = (t: AbaInferior, texto: string): Botao => ({
    texto,
    ativo: estado.inferior.aberto && estado.inferior.aba === t,
    acao: () => abrirInferior(t),
  });
  const planta: Botao = { texto: 'Planta', dica: 'Volta a planta para o centro', ativo: estado.vista === 'planta', acao: () => abrirVista('planta') };

  /** As ferramentas de cada aba. */
  const grupos = $derived.by((): Grupo[] => {
    switch (estado.aba) {
      case 'arquivo':
        return [
          { nome: 'Projeto', botoes: [{ texto: 'Novo', dica: 'Ctrl+N', acao: novoProjeto }, { texto: 'Abrir', dica: 'Ctrl+O', acao: abrirProjeto }, { texto: 'Salvar', dica: 'Ctrl+S', acao: () => salvarProjeto() }, { texto: 'Salvar como', dica: 'Ctrl+Shift+S', acao: () => salvarProjeto(true) }] },
          { nome: 'Importar', botoes: [{ texto: 'Planta DXF', dica: 'Planta de fundo (no AutoCAD: Salvar como → DXF)', acao: importarDxf }, { texto: 'Modelo IFC', dica: 'Espaços e paredes de um modelo BIM (Revit)', acao: importarIfc }, { texto: 'Planilha antiga', dica: 'Planilha de carga térmica .xls ou .xlsx', acao: importarPlanilha }] },
          { nome: 'Obra', botoes: [vista('obra', 'Dados da obra', 'Obra, local, clima, método de carga e regras por tipo de uso'), vista('cadastro', 'Cadastro', 'Os modelos de equipamentos e terminais que você usa')] },
        ];
      case 'arquitetura':
        return [
          { nome: 'Desenhar', botoes: [ferramenta('selecionar', 'Selecionar', 'V'), ferramenta('contorno', 'Ambiente', 'C'), ferramenta('janela', 'Janela', 'J'), ferramenta('porta', 'Porta', 'P')] },
          { nome: 'Vista', botoes: [planta, { texto: 'Enquadrar', dica: 'Tecla F', acao: () => pedirPlanta({ tipo: 'enquadrar' }) }] },
          {
            nome: 'Planta DXF',
            botoes: [
              { texto: 'Importar', dica: 'No AutoCAD: Salvar como → DXF', acao: importarDxf },
              { ...ferramenta('medir', 'Calibrar escala', 'M'), dica: 'Meça uma distância conhecida na planta e digite o valor real (tecla M)', desligado: !p?.projeto.planta },
              { texto: 'Remover', desligado: !p?.projeto.planta, acao: () => alterar('hvac_remover_planta', {}) },
            ],
          },
          { nome: 'Orientação', botoes: [{ ...ferramenta('norte', 'Alinhar norte', 'N'), dica: 'Clique a base e a ponta da seta do norte da planta (tecla N)' }] },
          { nome: 'Tabelas', botoes: [tabela('ambientes', 'Ambientes')] },
        ];
      case 'carga':
        return [
          { nome: 'Método e clima', botoes: [vista('obra', 'Dados da obra', 'Método de carga (Carrier ou RTS), clima e materiais')] },
          { nome: 'Resultados', botoes: [vista('resultados', 'Resultados', 'Carga por ambiente, 24 horas, memória de cálculo e carta psicrométrica'), tabela('ambientes', 'Tabela de ambientes')] },
          { nome: 'Vista', botoes: [planta] },
        ];
      case 'ar':
        return [
          { nome: 'Ar externo', botoes: [tabela('ambientes', 'Tabela de ambientes'), vista('obra', 'Regras por tipo de uso', 'NBR 16401-3 e as demais, em Dados da obra')] },
          { nome: 'Especiais', botoes: [vista('especiais', 'Escadas e cozinhas', 'Pressurização de escadas (NBR 14880) e coifas (NBR 14518)')] },
          { nome: 'Vista', botoes: [planta] },
        ];
      case 'dutos':
        return [
          { nome: 'Desenhar', botoes: [ferramenta('selecionar', 'Selecionar', 'V'), ferramenta('duto', 'Duto', 'D')] },
          { nome: 'Redes', botoes: [tabela('dutos', 'Tabela de dutos')] },
          { nome: 'Vista', botoes: [planta] },
        ];
      case 'frigorigena':
        return [
          { nome: 'Desenhar', botoes: [ferramenta('selecionar', 'Selecionar', 'V'), ferramenta('frigorigena', 'Linha frigorígena', 'selecione o ambiente antes')] },
          { nome: 'Equipamentos', botoes: [tabela('equipamentos', 'Tabela de equipamentos'), vista('cadastro', 'Cadastro')] },
          { nome: 'Vista', botoes: [planta] },
        ];
      case 'centrais':
        return [
          { nome: 'Sistemas', botoes: [vista('centrais', 'VRF e água gelada', 'Redes de VRF e de água gelada, com a tabela do fabricante')] },
          { nome: 'Equipamentos', botoes: [vista('cadastro', 'Cadastro')] },
          { nome: 'Vista', botoes: [planta] },
        ];
      case 'saidas':
        return [
          { nome: 'Documentos', botoes: [vista('folhas', 'Folhas'), vista('memorial', 'Memorial'), vista('resultados', 'Resultados')] },
          { nome: 'Conferência', botoes: [vista('simulacao', 'Simulação EnergyPlus')] },
          { nome: 'Vista', botoes: [planta] },
        ];
    }
  });
</script>

<header class="shrink-0 border-b border-borda bg-barra">
  <!-- linha do título: arquivo, acesso rápido e os totais do projeto -->
  <div class="flex h-9 items-center gap-2 px-3">
    <img src="/icone-hvac.png" alt="" width="18" height="18" />
    <span class="t-texto font-semibold">Eng HVAC</span>
    <span class="t-legenda text-texto-3">·</span>
    <span class="t-texto text-texto-2" title={p?.caminho ?? ''}>{nomeArquivo}{p?.alterado ? ' •' : ''}</span>
    <div class="ml-3 flex gap-0.5">
      <button class="btn btn-sm btn-fantasma" title="Salvar (Ctrl+S)" onclick={() => salvarProjeto()}>Salvar</button>
      <button class="btn btn-sm btn-fantasma" disabled={!p?.desfazer} title={p?.desfazer ? `Desfazer: ${p.desfazer} (Ctrl+Z)` : 'Nada para desfazer'} onclick={() => alterar('hvac_desfazer', {})}>↶</button>
      <button class="btn btn-sm btn-fantasma" disabled={!p?.refazer} title={p?.refazer ? `Refazer: ${p.refazer} (Ctrl+Y)` : 'Nada para refazer'} onclick={() => alterar('hvac_refazer', {})}>↷</button>
    </div>
    {#if p}
      <div class="ml-auto flex items-center gap-4 t-texto">
        <span class="text-texto-2">{p.projeto.ambientes.length} ambientes</span>
        <span class="text-texto-2" title="Maior soma hora a hora das cargas de todos os ambientes">Simultâneo <b class="text-texto">{br(p.resultado.simultaneo.tr, 2)} TR</b> às {p.resultado.simultaneo.hora} h</span>
        <span class="text-texto-2" title="Soma dos picos de cada ambiente (cada um na sua hora)">Soma dos picos <b class="text-texto">{br(p.resultado.soma_picos_tr, 2)} TR</b></span>
      </div>
    {/if}
  </div>

  <!-- as abas -->
  <nav class="flex gap-0.5 px-2">
    {#each ABAS as [id, nome]}
      <button
        class="rounded-t-[3px] border border-b-0 px-3 py-1 t-texto {estado.aba === id ? 'border-borda bg-superficie font-medium text-texto' : 'border-transparent text-texto-2 hover:text-texto'}"
        onclick={() => (estado.aba = id)}>{nome}</button
      >
    {/each}
  </nav>

  <!-- as ferramentas da aba, em grupos com o nome embaixo -->
  <div class="flex h-16 items-stretch gap-0 border-t border-borda bg-superficie px-2">
    {#each grupos as g}
      <div class="flex flex-col justify-between border-r border-borda px-2 pt-1.5 pb-0.5 last:border-r-0">
        <div class="flex gap-1">
          {#each g.botoes as b}
            <button class="btn btn-sm {b.ativo ? 'btn-escolhido' : 'btn-fantasma'}" title={b.dica} disabled={b.desligado} onclick={b.acao}>{b.texto}</button>
          {/each}
        </div>
        <span class="text-center t-legenda text-texto-3">{g.nome}</span>
      </div>
    {/each}
    {#if estado.aba === 'arquitetura' && p}
      <label class="flex flex-col justify-between px-2 pt-1.5 pb-0.5" title="Graus a partir do 'para cima' da planta, no sentido horário">
        <CampoNumero valor={p.projeto.norte_graus} casas={1} classe="h-7 w-20" aoMudar={(v) => v !== null && definirNorte(v)} />
        <span class="text-center t-legenda text-texto-3">Norte (°)</span>
      </label>
    {/if}
    {#if estado.aba === 'dutos'}
      <!-- a rede onde a ferramenta Duto desenha -->
      <label class="flex flex-col justify-between px-2 pt-1.5 pb-0.5">
        <select class="input h-7 w-52" value={estado.rede === null ? '' : String(estado.rede)} onchange={(e) => (estado.rede = e.currentTarget.value ? Number(e.currentTarget.value) : null)}>
          <option value="">Escolha a rede…</option>
          {#each p?.projeto.redes ?? [] as r}<option value={String(r.id)}>{r.nome}</option>{/each}
        </select>
        <span class="text-center t-legenda text-texto-3">Rede em desenho</span>
      </label>
    {/if}
  </div>
</header>
