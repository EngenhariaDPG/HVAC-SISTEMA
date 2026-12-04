# Instruções para quem mexe no código (pessoas e agentes)

- Leia `hvac/LEIA-ME.md` antes: ele diz o que cada crate faz e as regras do produto.
- **Código sempre comentado e fácil de manter**: `//!` em todo arquivo, `///` em todo item público, arquivo até
  800 linhas e função até 80 (`hvac/ferramentas/metricas.py` cobra). Toda fórmula cita a norma ou a equação.
- Nenhum cálculo de engenharia nas telas: o motor em Rust entrega os números prontos.
- Antes de cada commit: `bash hvac/ferramentas/conferir.sh` tem de passar.
- Depois de mudar um comando: `ENG_GERAR_TIPOS=1 cargo test -p hvac-app-api` regrava os tipos das telas.
- Versão nova: a mesma em todos os `Cargo.toml` de `hvac/`, no `tauri.conf.json`, no `Cargo.toml` da raiz e no
  `CHANGELOG.md`.
- Nunca entram no repositório: planilhas ou dados de cliente (só os números extraídos), o texto e os PDFs das
  normas (direito autoral da ABNT; só os parâmetros e a referência) e chaves ou senhas.
- Toda versão com instalador: o `.exe` novo em `instalador/` (Git LFS, no lugar do anterior), o link de download do
  `README.md` apontando para ele e as imagens de `docs/imagens/` refeitas quando a janela mudar (`enghvac servir` +
  `pnpm dev` abrem as telas no navegador para fotografar).
