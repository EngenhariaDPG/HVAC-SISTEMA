//! `enghvac servir`: o núcleo do Eng HVAC por HTTP, para desenvolver e conferir as telas no
//! navegador sem o `EngHVAC.exe`.
//!
//! As telas, fora da janela do programa, mandam cada comando como `POST /api/<comando>` com os
//! argumentos em JSON (`$lib/canal`, `chamarCru`). Este servidor recebe, chama o mesmo
//! `Hvac::chamar` que a janela usa e devolve o JSON (ou o erro como `{ tipo, mensagem, campo }`,
//! com status 422). Rode `pnpm dev` em `app/` ao lado: o Vite manda `/api` para cá.
//!
//! Só escuta em 127.0.0.1 (o próprio computador) e atende um pedido por vez: é ferramenta de
//! desenvolvimento, não servidor de produção. As janelas de arquivo do Windows não existem aqui;
//! para abrir um projeto, passe o caminho na linha de comando.

use eng_plataforma::erro::ErroApi;
use hvac_app_api::Hvac;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};

/// Porta padrão (a mesma do proxy do `vite.config.ts`).
pub const PORTA_PADRAO: u16 = 8787;

/// Sobe o servidor e atende até o processo ser encerrado (Ctrl+C).
pub fn servir(porta: u16, projeto: Option<&str>) -> Result<(), String> {
    // configuração numa pasta própria: não mexe no cadastro do programa instalado
    let pasta = std::env::var("HVAC_CONFIG")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::temp_dir().join("eng-hvac-servir"));
    std::fs::create_dir_all(&pasta).map_err(|e| e.to_string())?;
    let hvac = Hvac::novo(pasta.clone());
    if let Some(arq) = projeto {
        hvac.abrir(Path::new(arq))
            .map_err(|e| format!("{arq}: {e}"))?;
    }
    let rt = tokio::runtime::Builder::new_current_thread()
        .build()
        .map_err(|e| e.to_string())?;
    let ouvinte =
        TcpListener::bind(("127.0.0.1", porta)).map_err(|e| format!("porta {porta}: {e}"))?;
    println!(
        "Eng HVAC servindo em http://127.0.0.1:{porta}/api (configuração em {})",
        pasta.display()
    );
    for conexao in ouvinte.incoming().flatten() {
        if let Err(e) = atender(conexao, &hvac, &rt) {
            eprintln!("pedido recusado: {e}");
        }
    }
    Ok(())
}

/// Lê um pedido HTTP, chama o comando e responde.
fn atender(mut c: TcpStream, hvac: &Hvac, rt: &tokio::runtime::Runtime) -> Result<(), String> {
    let (metodo, caminho, corpo) = ler_pedido(&mut c)?;
    let Some(cmd) = caminho.strip_prefix("/api/").filter(|_| metodo == "POST") else {
        return responder(
            &mut c,
            404,
            r#"{"tipo":"comando_desconhecido","mensagem":"use POST /api/<comando>"}"#,
        );
    };
    let args: serde_json::Value = if corpo.trim().is_empty() {
        serde_json::json!({})
    } else {
        serde_json::from_str(&corpo).map_err(|e| e.to_string())?
    };
    match rt.block_on(hvac.chamar(cmd, args)) {
        Ok(v) => responder(&mut c, 200, &v.to_string()),
        Err(e) => {
            let api = ErroApi::from(&e);
            let corpo = serde_json::json!({ "tipo": api.tipo, "mensagem": api.mensagem, "campo": api.campo });
            responder(&mut c, 422, &corpo.to_string())
        }
    }
}

/// Método, caminho e corpo de um pedido HTTP/1.1 (só o que as telas mandam).
fn ler_pedido(c: &mut TcpStream) -> Result<(String, String, String), String> {
    let mut leitor = BufReader::new(c.try_clone().map_err(|e| e.to_string())?);
    let mut linha = String::new();
    leitor.read_line(&mut linha).map_err(|e| e.to_string())?;
    let mut partes = linha.split_whitespace();
    let metodo = partes.next().unwrap_or_default().to_string();
    let caminho = partes.next().unwrap_or_default().to_string();
    // cabeçalhos: só o tamanho do corpo interessa
    let mut tamanho = 0usize;
    loop {
        let mut h = String::new();
        leitor.read_line(&mut h).map_err(|e| e.to_string())?;
        let h = h.trim_end();
        if h.is_empty() {
            break;
        }
        if let Some((nome, valor)) = h.split_once(':') {
            if nome.eq_ignore_ascii_case("content-length") {
                tamanho = valor.trim().parse().unwrap_or(0);
            }
        }
    }
    let mut corpo = vec![0u8; tamanho];
    leitor.read_exact(&mut corpo).map_err(|e| e.to_string())?;
    Ok((
        metodo,
        caminho,
        String::from_utf8_lossy(&corpo).into_owned(),
    ))
}

/// Resposta JSON com o status.
fn responder(c: &mut TcpStream, status: u16, corpo: &str) -> Result<(), String> {
    let texto = match status {
        200 => "OK",
        404 => "Not Found",
        _ => "Unprocessable Entity",
    };
    write!(
        c,
        "HTTP/1.1 {status} {texto}\r\ncontent-type: application/json; charset=utf-8\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{corpo}",
        corpo.len()
    )
    .map_err(|e| e.to_string())
}
