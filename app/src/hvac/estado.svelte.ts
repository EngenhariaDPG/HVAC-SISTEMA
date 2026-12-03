// O estado das telas do Eng HVAC: o último Painel que o núcleo devolveu, a tela aberta e o
// ambiente selecionado. Toda alteração passa por `alterar`, que manda o comando e troca o
// painel pelo que voltou (projeto + resultado já recalculado) — a tela nunca calcula nada.

import type { Ambiente, Comandos, Painel, Planta, Trecho } from './gerado/api';
import { chamar, escolherArquivo, salvarComo, FILTRO_DXF, FILTRO_PLANILHA, FILTRO_PROJETO } from './api';
import { tratarErro } from '$lib/canal';
import { toast } from '$lib/toast.svelte';

/** O que ocupa o centro da janela: a planta (o modelo) ou um dos documentos do projeto. */
export type Vista = 'planta' | 'obra' | 'resultados' | 'especiais' | 'centrais' | 'simulacao' | 'folhas' | 'memorial' | 'cadastro';

/** As abas da faixa de cima, na ordem do trabalho (cada uma traz as ferramentas da etapa). */
export type Aba = 'arquivo' | 'arquitetura' | 'carga' | 'ar' | 'dutos' | 'frigorigena' | 'centrais' | 'saidas';

/** As abas do painel de baixo (as tabelas do projeto e os alertas). */
export type AbaInferior = 'ambientes' | 'equipamentos' | 'dutos' | 'alertas';

/** As ferramentas da planta. */
export type Ferramenta = 'selecionar' | 'contorno' | 'janela' | 'porta' | 'duto' | 'frigorigena' | 'medir' | 'norte';

/** Pedido de outra parte da janela para a planta (enquadrar, redesenhar um contorno). `n` muda a
 * cada pedido, para o mesmo pedido duas vezes seguidas também valer. */
export type PedidoPlanta = { tipo: 'enquadrar'; n: number } | { tipo: 'redesenhar'; id: number; n: number };

/** Comandos que devolvem o Painel (os que alteram o projeto). */
export type ComandoPainel = {
  [K in keyof Comandos]: Comandos[K]['saida'] extends Painel ? K : never;
}[keyof Comandos];

export const estado = $state<{
  painel: Painel | null;
  /** O que está no centro. */
  vista: Vista;
  /** A aba aberta na faixa de cima. */
  aba: Aba;
  /** Ferramenta ativa na planta. */
  ferramenta: Ferramenta;
  /** Último pedido feito à planta. */
  pedidoPlanta: PedidoPlanta | null;
  /** Painel de baixo: a aba, se está aberto e a altura (px). */
  inferior: { aba: AbaInferior; aberto: boolean; altura: number };
  /** A planta acabou de ser importada: a planta mostra o aviso para conferir a escala. */
  conferirEscala: boolean;
  /** O que o painel Propriedades mostra: o ambiente ou o trecho selecionado. */
  foco: 'ambiente' | 'trecho' | null;
  /** Id do ambiente selecionado (planta, grade e resultados mostram o mesmo). */
  selecionado: number | null;
  /** Id da rede selecionada (planta e tela de redes). */
  rede: number | null;
  /** Id do trecho selecionado. */
  trecho: number | null;
  /** A planta de fundo com as linhas (pedida à parte: pode ser grande). */
  planta: Planta | null;
  ocupado: boolean;
}>({
  painel: null,
  vista: 'planta',
  aba: 'arquitetura',
  ferramenta: 'selecionar',
  pedidoPlanta: null,
  inferior: { aba: 'ambientes', aberto: true, altura: 260 },
  foco: null,
  conferirEscala: false,
  selecionado: null,
  rede: null,
  trecho: null,
  planta: null,
  ocupado: false,
});

/** Seleciona um ambiente (planta, árvore, tabelas e alertas usam esta): as Propriedades mostram ele. */
export function selecionarAmbiente(id: number | null) {
  estado.selecionado = id;
  estado.foco = id === null ? null : 'ambiente';
}

/** Seleciona um trecho de duto (e a rede dele): as Propriedades mostram o trecho. */
export function selecionarTrecho(rede: number, trecho: number | null) {
  estado.rede = rede;
  estado.trecho = trecho;
  estado.foco = trecho === null ? null : 'trecho';
}

/** Abre um documento no centro (dados da obra, memorial…) ou volta para a planta. */
export function abrirVista(v: Vista) {
  estado.vista = v;
}

/** Abre uma aba do painel de baixo (e o painel, se estiver fechado). */
export function abrirInferior(aba: AbaInferior) {
  estado.inferior.aba = aba;
  estado.inferior.aberto = true;
}

/** Pede à planta para enquadrar tudo ou para redesenhar o contorno de um ambiente. */
export function pedirPlanta(p: { tipo: 'enquadrar' } | { tipo: 'redesenhar'; id: number }) {
  estado.vista = 'planta';
  estado.pedidoPlanta = { ...p, n: (estado.pedidoPlanta?.n ?? 0) + 1 } as PedidoPlanta;
}

/** Manda um comando que altera o projeto e guarda o painel novo. Devolve `false` se deu erro. */
export async function alterar<K extends ComandoPainel>(cmd: K, args: Comandos[K]['entrada'], sucesso?: string): Promise<boolean> {
  try {
    const antes = estado.painel?.linhas_planta ?? 0;
    const escalaAntes = estado.painel?.projeto.planta?.fator_para_metro;
    const p = (await (chamar as (c: K, a: Comandos[K]['entrada']) => Promise<Painel>)(cmd, args));
    estado.painel = p;
    // o que estava selecionado e deixou de existir (excluído, desfeito) sai da seleção
    if (estado.selecionado !== null && !p.projeto.ambientes.some((a) => a.id === estado.selecionado)) {
      estado.selecionado = null;
      if (estado.foco === 'ambiente') estado.foco = null;
    }
    const rede = p.projeto.redes.find((r) => r.id === estado.rede);
    if (!rede) estado.rede = null;
    if (estado.trecho !== null && !rede?.trechos.some((t) => t.id === estado.trecho)) {
      estado.trecho = null;
      if (estado.foco === 'trecho') estado.foco = null;
    }
    // a planta mudou (importou, removeu, desfez a importação): busca as linhas de novo
    // ou a escala mudou (as linhas são as mesmas, em outro tamanho)
    if (p.linhas_planta !== antes || (p.projeto.planta === null) !== (estado.planta === null) || p.projeto.planta?.fator_para_metro !== escalaAntes) {
      await carregarPlanta();
    }
    if (sucesso) toast.ok(sucesso);
    return true;
  } catch (e) {
    tratarErro(e);
    return false;
  }
}

/** Busca as linhas da planta de fundo. */
export async function carregarPlanta() {
  try {
    estado.planta = await chamar('hvac_planta');
  } catch (e) {
    tratarErro(e);
  }
}

/** Primeira carga, ao abrir o programa. */
export async function iniciar() {
  try {
    estado.painel = await chamar('hvac_painel');
    await carregarPlanta();
  } catch (e) {
    tratarErro(e);
  }
}

/** O ambiente com o id (do painel atual). */
export function ambiente(id: number | null): Ambiente | undefined {
  return estado.painel?.projeto.ambientes.find((a) => a.id === id);
}

/** O resultado do ambiente com o id. */
export function resultado(id: number | null) {
  return estado.painel?.resultado.ambientes.find((a) => a.id === id);
}

/** Manda o ambiente editado (uma cópia profunda alterada pela tela). */
export function salvarAmbiente(a: Ambiente) {
  return alterar('hvac_alterar_ambiente', { ambiente: a });
}

/** Muda uma cópia do trecho e manda ao núcleo (um passo no desfazer). */
export function alterarTrecho(rede: number, t: Trecho, f: (c: Trecho) => void) {
  const c = copia(t);
  f(c);
  return alterar('hvac_alterar_trecho', { rede, trecho: c });
}

/** Unidades em que um DXF pode ter sido desenhado: nome e metros por unidade. */
export const UNIDADES_DESENHO: [string, number][] = [
  ['milímetro', 0.001],
  ['centímetro', 0.01],
  ['metro', 1],
  ['polegada', 0.0254],
  ['pé', 0.3048],
];

/** A unidade mais próxima do fator da planta (`null` = desconhecida, projeto antigo). */
export function unidadeDaPlanta(fator: number | undefined): [string, number] | null {
  if (!fator || fator <= 0) return null;
  return UNIDADES_DESENHO.reduce((m, u) => (Math.abs(Math.log(u[1] / fator)) < Math.abs(Math.log(m[1] / fator)) ? u : m));
}

/** Corrige a escala da planta pelo fator. Se já há ambientes ou dutos desenhados, pergunta se eles
 * foram desenhados sobre a planta errada (e então também precisam mudar). */
export async function escalarPlanta(fator: number, desenho?: boolean) {
  const p = estado.painel!.projeto;
  const temDesenho = p.ambientes.some((a) => a.contorno.length >= 3) || p.redes.some((r) => r.trechos.some((t) => t.percurso.length));
  const tambem = desenho ?? (temDesenho && confirm('Os ambientes e dutos já desenhados foram desenhados sobre esta planta? Se sim, eles também mudam de tamanho.'));
  if (await alterar('hvac_escalar_planta', { fator, desenho: tambem })) {
    // diz o resultado em termos de unidade, que é como o projetista pensa ("desenho em cm")
    const u = unidadeDaPlanta(estado.painel?.projeto.planta?.fator_para_metro);
    const exata = u && Math.abs(u[1] / (estado.painel?.projeto.planta?.fator_para_metro ?? 1) - 1) < 0.005;
    toast.ok(exata ? `Escala corrigida: desenho em ${u![0]}` : 'Escala corrigida pela medida');
    pedirPlanta({ tipo: 'enquadrar' });
  }
}

/** Define o norte (graus a partir do "para cima" da planta, sentido horário), mantendo as outras opções. */
export function definirNorte(graus: number) {
  const p = estado.painel!.projeto;
  const g = ((graus % 360) + 360) % 360;
  return alterar('hvac_definir_opcoes', { norte_graus: Math.round(g * 10) / 10, nivel_ar_externo: p.nivel_ar_externo, perfil_normativo: p.perfil_normativo }, `Norte a ${g.toLocaleString('pt-BR', { maximumFractionDigits: 1 })}°`);
}

/** Cópia profunda de um valor do painel, para editar sem mexer no estado. */
export function copia<T>(v: T): T {
  return JSON.parse(JSON.stringify(v)) as T;
}

// ------------------------------------------------------------------ arquivo

export async function novoProjeto() {
  if (estado.painel?.alterado && !confirm('Começar um projeto novo? O atual fica gravado no arquivo de recuperação.')) return;
  await alterar('hvac_novo', {});
  selecionarAmbiente(null);
  estado.vista = 'obra';
}

export async function abrirProjeto() {
  const caminho = await escolherArquivo('Abrir projeto', FILTRO_PROJETO);
  if (caminho && (await alterar('hvac_abrir', { caminho }))) {
    selecionarAmbiente(null);
    pedirPlanta({ tipo: 'enquadrar' });
    toast.ok('Projeto aberto');
  }
}

export async function salvarProjeto(comoNovo = false) {
  let caminho: string | null = null;
  if (comoNovo || !estado.painel?.caminho) {
    const nome = estado.painel?.projeto.obra.obra || 'projeto';
    caminho = await salvarComo('Salvar projeto', `${nome}.enghvac`, FILTRO_PROJETO);
    if (!caminho) return;
  }
  await alterar('hvac_salvar', { caminho }, 'Projeto salvo');
}

export async function importarDxf() {
  const caminho = await escolherArquivo('Importar planta (DXF)', FILTRO_DXF);
  if (caminho && (await alterar('hvac_importar_dxf', { caminho }))) {
    estado.conferirEscala = true;
    pedirPlanta({ tipo: 'enquadrar' });
  }
}

/** Pede o painel de novo (depois de mudar o cadastro, que não passa pelo desfazer). */
export async function recarregar() {
  try {
    estado.painel = await chamar('hvac_painel');
  } catch (e) {
    tratarErro(e);
  }
}

/** Importa a planilha de carga térmica antiga (.xls/.xlsx) como projeto novo. */
export async function importarPlanilha() {
  if (estado.painel?.alterado && !confirm('Importar a planilha como projeto novo? O atual fica gravado no arquivo de recuperação.')) return;
  const caminho = await escolherArquivo('Importar planilha de carga térmica', FILTRO_PLANILHA);
  if (caminho && (await alterar('hvac_importar_planilha', { caminho }, 'Planilha importada: confira o tipo de uso de cada ambiente'))) {
    selecionarAmbiente(null);
    estado.vista = 'planta';
    abrirInferior('ambientes');
  }
}
