// O estado das telas do Eng HVAC: o último Painel que o núcleo devolveu, a tela aberta e o
// ambiente selecionado. Toda alteração passa por `alterar`, que manda o comando e troca o
// painel pelo que voltou (projeto + resultado já recalculado) — a tela nunca calcula nada.

import type { Ambiente, Comandos, Painel, Planta } from './gerado/api';
import { chamar, escolherArquivo, salvarComo, FILTRO_DXF, FILTRO_PLANILHA, FILTRO_PROJETO } from './api';
import { tratarErro } from '$lib/canal';
import { toast } from '$lib/toast.svelte';

/** As telas, na ordem do fluxo do projeto. */
export type Tela = 'projeto' | 'planta' | 'ambientes' | 'equipamentos' | 'redes' | 'especiais' | 'centrais' | 'resultados' | 'simulacao' | 'folhas' | 'memorial' | 'cadastro';

/** Comandos que devolvem o Painel (os que alteram o projeto). */
export type ComandoPainel = {
  [K in keyof Comandos]: Comandos[K]['saida'] extends Painel ? K : never;
}[keyof Comandos];

export const estado = $state<{
  painel: Painel | null;
  tela: Tela;
  /** Id do ambiente selecionado (planta, grade e resultados mostram o mesmo). */
  selecionado: number | null;
  /** Id da rede selecionada (planta e tela de redes). */
  rede: number | null;
  /** Id do trecho selecionado. */
  trecho: number | null;
  /** A planta de fundo com as linhas (pedida à parte: pode ser grande). */
  planta: Planta | null;
  ocupado: boolean;
}>({ painel: null, tela: 'projeto', selecionado: null, rede: null, trecho: null, planta: null, ocupado: false });

/** Manda um comando que altera o projeto e guarda o painel novo. Devolve `false` se deu erro. */
export async function alterar<K extends ComandoPainel>(cmd: K, args: Comandos[K]['entrada'], sucesso?: string): Promise<boolean> {
  try {
    const antes = estado.painel?.linhas_planta ?? 0;
    const p = (await (chamar as (c: K, a: Comandos[K]['entrada']) => Promise<Painel>)(cmd, args));
    estado.painel = p;
    if (estado.selecionado !== null && !p.projeto.ambientes.some((a) => a.id === estado.selecionado)) {
      estado.selecionado = null;
    }
    const rede = p.projeto.redes.find((r) => r.id === estado.rede);
    if (!rede) estado.rede = null;
    if (estado.trecho !== null && !rede?.trechos.some((t) => t.id === estado.trecho)) estado.trecho = null;
    // a planta mudou (importou, removeu, desfez a importação): busca as linhas de novo
    if (p.linhas_planta !== antes || (p.projeto.planta === null) !== (estado.planta === null)) {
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

/** Cópia profunda de um valor do painel, para editar sem mexer no estado. */
export function copia<T>(v: T): T {
  return JSON.parse(JSON.stringify(v)) as T;
}

// ------------------------------------------------------------------ arquivo

export async function novoProjeto() {
  if (estado.painel?.alterado && !confirm('Começar um projeto novo? O atual fica gravado no arquivo de recuperação.')) return;
  await alterar('hvac_novo', {});
  estado.selecionado = null;
  estado.tela = 'projeto';
}

export async function abrirProjeto() {
  const caminho = await escolherArquivo('Abrir projeto', FILTRO_PROJETO);
  if (caminho && (await alterar('hvac_abrir', { caminho }))) {
    estado.selecionado = null;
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
  if (caminho) await alterar('hvac_importar_dxf', { caminho }, 'Planta importada');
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
    estado.selecionado = null;
    estado.tela = 'ambientes';
  }
}
