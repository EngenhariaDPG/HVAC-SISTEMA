// Tipos comuns do canal com o núcleo Rust (o que todo comando pode devolver).
// Os tipos dos comandos do Eng HVAC são gerados em `src/hvac/gerado/api.ts`.

/** Erro do núcleo: o tipo (validação, não encontrado, rede…), a mensagem e o campo recusado. */
export interface ErroApi {
  tipo: string;
  mensagem: string;
  campo?: string;
}
