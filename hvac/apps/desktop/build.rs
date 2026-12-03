//! Build do Tauri: gera o contexto da janela (configuração, ícones e permissões) a partir do `tauri.conf.json`.

fn main() {
    tauri_build::build()
}
