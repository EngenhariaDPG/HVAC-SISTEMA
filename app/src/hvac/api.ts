// Os comandos do Eng HVAC, tipados pelos tipos gerados do Rust (`gerado/api.ts`, do
// `hvac-app-api`): um nome de comando ou campo errado é erro de compilação. O canal com o núcleo está
// em `$lib/canal`: no programa instalado, o comando Tauri `chamar`.

import type { Comandos } from './gerado/api';
import { chamarCru, invocar, tratarErro } from '$lib/canal';

/** Entrada de um comando tipado: opcional quando nenhum campo é obrigatório. */
type Entrada<K extends keyof Comandos> = {} extends Comandos[K]['entrada']
  ? [args?: Comandos[K]['entrada']]
  : [args: Comandos[K]['entrada']];

/** Chama um comando do núcleo do Eng HVAC (o erro sobe para quem chamou). */
export async function chamar<K extends keyof Comandos>(cmd: K, ...entrada: Entrada<K>): Promise<Comandos[K]['saida']> {
  return chamarCru<Comandos[K]['saida']>(cmd, (entrada[0] ?? {}) as Record<string, unknown>);
}

/** Um filtro das janelas de arquivo do Windows. */
export interface Filtro {
  nome: string;
  extensoes: string[];
}

export const FILTRO_PROJETO: Filtro = { nome: 'Projeto Eng HVAC', extensoes: ['enghvac'] };
export const FILTRO_DXF: Filtro = { nome: 'Desenho DXF', extensoes: ['dxf'] };
export const FILTRO_IFC: Filtro = { nome: 'Modelo IFC (BIM)', extensoes: ['ifc'] };
export const FILTRO_PLANILHA: Filtro = { nome: 'Planilha de carga térmica', extensoes: ['xls', 'xlsx'] };

/** A janela "Abrir" do Windows; `null` = cancelou (ou deu erro, já mostrado). */
export async function escolherArquivo(titulo: string, filtro: Filtro): Promise<string | null> {
  try {
    return await invocar<string | null>('escolher_arquivo', { titulo, filtro });
  } catch (e) {
    tratarErro(e);
    return null;
  }
}

/** A janela "Salvar como" do Windows; `null` = cancelou. */
export async function salvarComo(titulo: string, nome: string, filtro: Filtro): Promise<string | null> {
  try {
    return await invocar<string | null>('salvar_como', { titulo, nome, filtro });
  } catch (e) {
    tratarErro(e);
    return null;
  }
}
