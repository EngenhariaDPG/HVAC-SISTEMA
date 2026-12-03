// O canal com o núcleo Rust, sem tipos de comando: as telas do Eng HVAC acrescentam por cima os tipos
// dos comandos (`src/hvac/api.ts`, gerados em `src/hvac/gerado/api.ts`).
// No programa instalado usa o comando Tauri `chamar`; no navegador (`eng serve`), POST /api/<cmd>.

import type { ErroApi } from './tipos';
import { toast } from './toast.svelte';

declare global {
  interface Window {
    __TAURI_INTERNALS__?: unknown;
  }
}

/** Erro do núcleo como as telas o veem: mensagem, tipo e o campo recusado (validação). */
export class ErroEng extends Error {
  tipo: string;
  campo?: string;
  constructor(e: ErroApi) {
    super(e.mensagem);
    this.tipo = e.tipo;
    this.campo = e.campo;
  }
}

/** Qualquer erro (do Tauri, do fetch, do núcleo) vira um `ErroEng`. */
export function paraErro(e: unknown): ErroEng {
  if (e instanceof ErroEng) return e;
  if (e && typeof e === 'object' && 'mensagem' in e) return new ErroEng(e as ErroApi);
  if (typeof e === 'string') return new ErroEng({ tipo: 'desconhecido', mensagem: e });
  return new ErroEng({ tipo: 'rede', mensagem: 'Não foi possível falar com o Eng. Ele está aberto?' });
}

/** Rodando dentro do programa instalado (janela Tauri)? */
export const noDesktop = typeof window !== 'undefined' && !!window.__TAURI_INTERNALS__;

let invokeTauri: (<T>(cmd: string, args: Record<string, unknown>) => Promise<T>) | null = null;

/** Chama um comando Tauri da janela (`chamar`, `escolher_arquivos`…). */
export async function invocar<T>(cmd: string, args: Record<string, unknown> = {}): Promise<T> {
  if (!invokeTauri) {
    const mod = await import('@tauri-apps/api/core');
    invokeTauri = mod.invoke;
  }
  try {
    return await invokeTauri<T>(cmd, args);
  } catch (e) {
    throw paraErro(e);
  }
}

/** Chama um comando do núcleo pelo nome, sem conferir tipos (use o `chamar` tipado do produto). */
export async function chamarCru<T>(cmd: string, args: Record<string, unknown>): Promise<T> {
  if (noDesktop) return invocar<T>('chamar', { cmd, args });
  let r: Response;
  try {
    r = await fetch(`/api/${cmd}`, {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify(args),
    });
  } catch (e) {
    throw paraErro(e);
  }
  const corpo = await r.json().catch(() => null);
  if (!r.ok) throw paraErro(corpo ?? { tipo: 'rede', mensagem: `Erro HTTP ${r.status}` });
  return corpo as T;
}

/** Mostra o erro em toast; erros de campo ficam para o formulário (retorna o campo). */
export function tratarErro(e: unknown): string | undefined {
  const err = paraErro(e);
  toast.erro(err.message);
  return err.campo;
}

/** Copia texto para a área de transferência. */
export async function copiar(texto: string, aviso = 'Copiado') {
  try {
    await navigator.clipboard.writeText(texto);
    toast.ok(aviso);
  } catch {
    const t = document.createElement('textarea');
    t.value = texto;
    document.body.appendChild(t);
    t.select();
    document.execCommand('copy');
    t.remove();
    toast.ok(aviso);
  }
}

/** Escolhe arquivos no computador (anexos). Só no programa instalado. Vazio = cancelou. */
export async function escolherArquivos(): Promise<string[]> {
  if (!noDesktop) {
    toast.erro('Anexar arquivos só funciona no programa instalado (não no navegador).');
    return [];
  }
  return invocar<string[]>('escolher_arquivos');
}
