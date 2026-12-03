//! EngHVAC.exe — o **Eng HVAC** (ADR 0050): a janela com as telas (`app/dist-hvac`) e os motores
//! no mesmo processo.
//!
//! Não há servidor nem banco à parte: cada projeto é um arquivo `.enghvac` e as telas chamam o
//! comando Tauri `chamar`, que vai direto para [`hvac_app_api::Hvac::chamar`]. As janelas do
//! Windows (abrir, salvar, escolher DXF) ficam nos comandos `escolher_arquivo` e `salvar_como`.
//! Pastas do produto:
//! - configuração, cadastro, recuperação e logs: `%APPDATA%\eng-hvac`;
//! - programa: `%LOCALAPPDATA%\Programs\Eng HVAC` (instalador, nas próximas versões).

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eng_plataforma::erro::ErroApi;
use hvac_app_api::Hvac;
use serde_json::Value;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::{Manager, State, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_dialog::DialogExt;

/// Pasta de configuração do Eng HVAC (`%APPDATA%\eng-hvac`). `HVAC_CONFIG` troca (testes).
fn pasta_config() -> PathBuf {
    if let Ok(p) = std::env::var("HVAC_CONFIG") {
        return PathBuf::from(p);
    }
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("eng-hvac")
}

/// A porta única das telas para o núcleo: `invoke('chamar', { cmd, args })`.
#[tauri::command]
async fn chamar(app: State<'_, Arc<Hvac>>, cmd: String, args: Value) -> Result<Value, ErroApi> {
    app.chamar(&cmd, args).await.map_err(|e| ErroApi::from(&e))
}

/// Um filtro de extensão das janelas de arquivo: nome e extensões (`["enghvac"]`).
#[derive(serde::Deserialize)]
struct Filtro {
    nome: String,
    extensoes: Vec<String>,
}

/// A janela "Abrir" do Windows. Devolve o caminho escolhido (`None` = cancelou).
#[tauri::command]
async fn escolher_arquivo(
    janela: tauri::WebviewWindow,
    titulo: String,
    filtro: Filtro,
) -> Result<Option<String>, ErroApi> {
    let app = janela.app_handle().clone();
    let r = tauri::async_runtime::spawn_blocking(move || {
        let ext: Vec<&str> = filtro.extensoes.iter().map(String::as_str).collect();
        app.dialog()
            .file()
            .set_title(&titulo)
            .add_filter(&filtro.nome, &ext)
            .set_parent(&janela)
            .blocking_pick_file()
    })
    .await
    .map_err(|e| ErroApi::novo("arquivo", e.to_string()))?;
    Ok(r.and_then(|f| f.into_path().ok())
        .map(|p| p.display().to_string()))
}

/// A janela "Salvar como" do Windows. Devolve o caminho (`None` = cancelou).
#[tauri::command]
async fn salvar_como(
    janela: tauri::WebviewWindow,
    titulo: String,
    nome: String,
    filtro: Filtro,
) -> Result<Option<String>, ErroApi> {
    let app = janela.app_handle().clone();
    let r = tauri::async_runtime::spawn_blocking(move || {
        let ext: Vec<&str> = filtro.extensoes.iter().map(String::as_str).collect();
        app.dialog()
            .file()
            .set_title(&titulo)
            .set_file_name(&nome)
            .add_filter(&filtro.nome, &ext)
            .set_parent(&janela)
            .blocking_save_file()
    })
    .await
    .map_err(|e| ErroApi::novo("arquivo", e.to_string()))?;
    Ok(r.and_then(|f| f.into_path().ok())
        .map(|p| p.display().to_string()))
}

/// Log em arquivo: `%APPDATA%\eng-hvac\logs\hvac-AAAAMMDD.log`.
fn iniciar_log() {
    let pasta = pasta_config().join("logs");
    if std::fs::create_dir_all(&pasta).is_err() {
        return;
    }
    let nome = format!("hvac-{}.log", chrono::Local::now().format("%Y%m%d"));
    if let Ok(f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(pasta.join(nome))
    {
        let _ = tracing_subscriber::fmt()
            .with_env_filter(
                tracing_subscriber::EnvFilter::try_from_env("HVAC_LOG")
                    .unwrap_or_else(|_| "info".into()),
            )
            .with_ansi(false)
            .with_writer(std::sync::Mutex::new(f))
            .try_init();
    }
}

fn trazer_para_frente(app: &tauri::AppHandle) {
    if let Some(j) = app.get_webview_window("main") {
        let _ = j.unminimize();
        let _ = j.show();
        let _ = j.set_focus();
    }
}

/// O projeto passado na linha de comando (duplo clique num `.enghvac`).
fn arquivo_dos_argumentos() -> Option<String> {
    std::env::args()
        .skip(1)
        .find(|a| a.to_lowercase().ends_with(".enghvac"))
}

fn main() {
    if std::env::args().any(|a| a == "--version") {
        println!("Eng HVAC {}", hvac_app_api::VERSAO);
        return;
    }
    iniciar_log();
    let nucleo = Arc::new(Hvac::novo(pasta_config()));
    if let Some(arq) = arquivo_dos_argumentos() {
        if let Err(e) = nucleo.abrir(std::path::Path::new(&arq)) {
            tracing::warn!("não abriu {arq}: {e}");
        }
    }
    tauri::Builder::default()
        // um aberto por vez: abrir de novo traz a janela que já está aberta
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            trazer_para_frente(app)
        }))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(nucleo)
        .invoke_handler(tauri::generate_handler![
            chamar,
            escolher_arquivo,
            salvar_como
        ])
        .setup(|app| {
            WebviewWindowBuilder::new(app, "main", WebviewUrl::App("hvac.html".into()))
                .title("Eng HVAC")
                .inner_size(1440.0, 900.0)
                .min_inner_size(1100.0, 680.0)
                .center()
                .maximized(true)
                // o fundo escuro já na abertura (sem clarão branco)
                .background_color(tauri::window::Color(0x17, 0x1d, 0x1f, 0xff))
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .unwrap_or_else(|e| panic!("erro ao iniciar o Eng HVAC: {e}"));
}
