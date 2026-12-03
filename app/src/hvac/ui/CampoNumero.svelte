<!-- Campo de número que aceita vírgula ("12,5"), mostra no formato brasileiro e só avisa o pai
     quando o usuário termina (sai do campo ou aperta Enter) — assim cada alteração vira um passo
     só no desfazer, e não um por tecla. -->
<script lang="ts">
  import { br, lerNumero } from '../formato';

  let {
    valor,
    casas = 2,
    min = -Infinity,
    max = Infinity,
    vazio = false,
    aoMudar,
    titulo = '',
    classe = '',
    dica = '',
  }: {
    valor: number | null;
    casas?: number;
    min?: number;
    max?: number;
    /** Aceita apagar o campo (devolve `null`). */
    vazio?: boolean;
    aoMudar: (v: number | null) => void;
    titulo?: string;
    classe?: string;
    /** Texto cinza mostrado com o campo vazio (o valor que vale quando nada é digitado). */
    dica?: string;
  } = $props();

  let texto = $state('');
  let editando = $state(false);

  $effect(() => {
    if (!editando) texto = valor === null ? '' : br(valor, casas).replace(/\./g, '');
  });

  function confirmar() {
    editando = false;
    const n = lerNumero(texto);
    if (n === null) {
      if (vazio && valor !== null) aoMudar(null);
      texto = valor === null ? '' : br(valor, casas).replace(/\./g, '');
      return;
    }
    const v = Math.min(max, Math.max(min, n));
    if (v !== valor) aoMudar(v);
  }
</script>

<input
  class="input num {classe}"
  title={titulo}
  placeholder={dica}
  bind:value={texto}
  onfocus={() => (editando = true)}
  onblur={confirmar}
  onkeydown={(e) => {
    if (e.key === 'Enter') (e.target as HTMLInputElement).blur();
    if (e.key === 'Escape') {
      editando = false;
      texto = valor === null ? '' : br(valor, casas);
      (e.target as HTMLInputElement).blur();
    }
  }}
/>
