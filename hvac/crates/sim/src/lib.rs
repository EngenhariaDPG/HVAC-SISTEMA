//! Simulação no EnergyPlus.
//!
//! O EnergyPlus (programa gratuito do Departamento de Energia dos EUA, licença BSD) vem com o
//! instalador do Eng HVAC, na pasta `energyplus\` ao lado do `EngHVAC.exe`; o usuário pode apontar
//! outra instalação ([`achar_energyplus`]). Então:
//! 1. [`idf::gerar`] escreve o IDF do projeto;
//! 2. [`simular`] roda `energyplus -x -r` numa pasta de trabalho (só o dia de projeto, ou o dia de
//!    projeto e o ano inteiro quando há arquivo climático .epw);
//! 3. [`ler_resultados`] lê o `eplusout.csv`: o pico de resfriamento de cada zona no dia de projeto
//!    e, com o ano, a energia de resfriamento anual; e conta os erros do `eplusout.err`.

pub mod idf;
pub mod vista;

use serde::Serialize;
use std::path::{Path, PathBuf};
use ts_rs::TS;

/// W → kcal/h (fator exato, o mesmo do motor).
pub const KCAL_H_POR_W: f64 = 0.23885 * 3.6;

/// Erros da simulação.
#[derive(Debug, thiserror::Error)]
pub enum ErroSimulacao {
    /// Não achou o EnergyPlus.
    #[error(
        "Não achei o EnergyPlus. Instale (energyplus.net) ou informe o caminho do energyplus.exe"
    )]
    SemEnergyPlus,
    /// Falha de arquivo ou ao rodar o programa.
    #[error("{0}")]
    Io(String),
    /// O EnergyPlus parou com erro fatal.
    #[error("O EnergyPlus parou com erro: {0}")]
    Fatal(String),
}

/// O resultado de uma zona.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
pub struct ZonaSimulada {
    /// Id do ambiente.
    pub ambiente: u64,
    /// Nome da zona.
    pub zona: String,
    /// Pico de resfriamento no dia de projeto (W).
    pub pico_w: f64,
    /// O mesmo em kcal/h.
    pub pico_kcal_h: f64,
    /// Hora do pico (1 a 24).
    pub hora: u32,
    /// Energia de resfriamento no ano (kWh), quando há arquivo climático.
    pub anual_kwh: Option<f64>,
    /// Carga de resfriamento de cada hora do dia de projeto (W), da hora 1 (0 h a 1 h) à 24.
    pub horas_w: Vec<f64>,
}

/// O resultado da simulação.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
pub struct ResultadoSimulacao {
    /// Uma por zona.
    pub zonas: Vec<ZonaSimulada>,
    /// Pasta com os arquivos do EnergyPlus (relatório HTML incluso).
    pub pasta: String,
    /// Avisos graves (Severe) do EnergyPlus.
    pub severos: Vec<String>,
    /// Quantidade de avisos (Warning) do EnergyPlus.
    pub avisos: u32,
    /// Simplificações do modelo gerado.
    pub simplificacoes: Vec<String>,
}

/// O EnergyPlus que vem com o instalador: `energyplus\` ao lado do `EngHVAC.exe` (ou uma pasta
/// acima, para o `cli\enghvac.exe`).
pub fn energyplus_do_instalador() -> Option<PathBuf> {
    let exe = if cfg!(windows) {
        "energyplus.exe"
    } else {
        "energyplus"
    };
    let atual = std::env::current_exe().ok()?;
    atual
        .ancestors()
        .skip(1)
        .take(2)
        .map(|d| d.join("energyplus").join(exe))
        .find(|c| c.is_file())
}

/// Acha o EnergyPlus, nesta ordem: o caminho escolhido pelo usuário, o que vem com o instalador, a
/// variável `ENERGYPLUS` e as pastas de instalação comuns (`C:\EnergyPlusV*`).
pub fn achar_energyplus(dado: &str) -> Option<PathBuf> {
    let escolhido = Some(PathBuf::from(dado)).filter(|c| !dado.is_empty() && c.is_file());
    let variavel = std::env::var("ENERGYPLUS")
        .ok()
        .map(PathBuf::from)
        .filter(|c| c.is_file());
    if let Some(c) = escolhido.or_else(energyplus_do_instalador).or(variavel) {
        return Some(c);
    }
    let raizes = if cfg!(windows) {
        vec![PathBuf::from("C:\\")]
    } else {
        vec![
            PathBuf::from("/usr/local"),
            PathBuf::from("/opt"),
            PathBuf::from("/opt/ep"),
        ]
    };
    let exe = if cfg!(windows) {
        "energyplus.exe"
    } else {
        "energyplus"
    };
    let mut achados: Vec<PathBuf> = raizes
        .iter()
        .filter_map(|r| std::fs::read_dir(r).ok())
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .is_some_and(|n| n.to_string_lossy().to_lowercase().starts_with("energyplus"))
        })
        .map(|p| p.join(exe))
        .filter(|p| p.is_file())
        .collect();
    // a versão mais nova (o nome da pasta tem o número)
    achados.sort();
    achados.pop()
}

/// Roda o EnergyPlus no IDF dentro de `pasta` e lê os resultados das `zonas`.
pub fn simular(
    energyplus: &Path,
    gerado: &idf::Idf,
    pasta: &Path,
    epw: Option<&Path>,
) -> Result<ResultadoSimulacao, ErroSimulacao> {
    let io = |e: std::io::Error| ErroSimulacao::Io(e.to_string());
    std::fs::create_dir_all(pasta).map_err(io)?;
    let entrada = pasta.join("in.idf");
    std::fs::write(&entrada, &gerado.texto).map_err(io)?;
    let mut cmd = std::process::Command::new(energyplus);
    cmd.arg("-x").arg("-r").arg("-d").arg(pasta);
    match epw {
        Some(w) => cmd.arg("-w").arg(w),
        None => cmd.arg("-D"),
    };
    let saida = cmd.arg(&entrada).output().map_err(io)?;
    let err = std::fs::read_to_string(pasta.join("eplusout.err")).unwrap_or_default();
    let severos: Vec<String> = err
        .lines()
        .filter(|l| l.contains("** Severe"))
        .map(|l| l.trim().to_string())
        .collect();
    if !saida.status.success() || err.contains("**  Fatal") {
        let fatal = err
            .lines()
            .find(|l| l.contains("Fatal"))
            .unwrap_or("veja o eplusout.err")
            .trim()
            .to_string();
        return Err(ErroSimulacao::Fatal(format!(
            "{fatal} ({} avisos graves; pasta {})",
            severos.len(),
            pasta.display()
        )));
    }
    let csv = std::fs::read_to_string(pasta.join("eplusout.csv")).map_err(io)?;
    Ok(ResultadoSimulacao {
        zonas: ler_resultados(&csv, &gerado.zonas, epw.is_some()),
        pasta: pasta.display().to_string(),
        avisos: err.lines().filter(|l| l.contains("** Warning")).count() as u32,
        severos,
        simplificacoes: gerado.avisos.clone(),
    })
}

/// Lê o `eplusout.csv`: as primeiras 24 linhas são o dia de projeto; as demais, o ano.
pub fn ler_resultados(csv: &str, zonas: &[(u64, String)], anual: bool) -> Vec<ZonaSimulada> {
    let mut linhas = csv.lines();
    let cab: Vec<String> = linhas
        .next()
        .unwrap_or("")
        .split(',')
        .map(|c| c.trim().to_uppercase())
        .collect();
    let dados: Vec<Vec<f64>> = linhas
        .map(|l| {
            l.split(',')
                .map(|c| c.trim().parse().unwrap_or(0.0))
                .collect()
        })
        .collect();
    zonas
        .iter()
        .map(|(id, zona)| {
            let z = zona.to_uppercase();
            let coluna = |var: &str| {
                cab.iter()
                    .position(|c| c.starts_with(&format!("{z} IDEAL LOADS AIR")) && c.contains(var))
            };
            let taxa = coluna("TOTAL COOLING RATE");
            let energia = coluna("TOTAL COOLING ENERGY");
            let dia: Vec<f64> = dados
                .iter()
                .take(24)
                .map(|l| taxa.and_then(|i| l.get(i)).copied().unwrap_or(0.0))
                .collect();
            let (hora, pico_w) = dia.iter().enumerate().fold((0, 0.0_f64), |(h, m), (i, v)| {
                if *v > m {
                    (i + 1, *v)
                } else {
                    (h, m)
                }
            });
            let anual_kwh = (anual && energia.is_some()).then(|| {
                dados
                    .iter()
                    .skip(24)
                    .map(|l| energia.and_then(|i| l.get(i)).copied().unwrap_or(0.0))
                    .sum::<f64>()
                    / 3.6e6
            });
            ZonaSimulada {
                ambiente: *id,
                zona: zona.clone(),
                pico_w,
                pico_kcal_h: pico_w * KCAL_H_POR_W,
                hora: hora as u32,
                anual_kwh,
                horas_w: dia,
            }
        })
        .collect()
}

#[cfg(test)]
mod testes;
