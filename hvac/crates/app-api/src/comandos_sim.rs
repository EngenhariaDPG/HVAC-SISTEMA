//! Comandos da simulação no EnergyPlus: configurar, gerar o IDF, rodar e comparar com o cálculo do
//! programa.
//!
//! O caminho do `energyplus.exe` é da máquina, não do projeto: fica em `energyplus.txt` na pasta de
//! configuração. Sem ele, o programa procura nas pastas de instalação comuns (`C:\EnergyPlusV*`).

use crate::{Hvac, Painel};
use eng_plataforma::comando::Registro;
use eng_plataforma::erro::Erro;
use hvac_model::{ConfigSimulacao, PicoSimulado, Projeto};
use hvac_sim::{ResultadoSimulacao, ZonaSimulada};
use serde::Serialize;
use std::collections::HashMap;
use std::path::PathBuf;
use ts_rs::TS;

/// Arquivo, na pasta de configuração, com o caminho do EnergyPlus escolhido pelo usuário.
pub const ARQUIVO_ENERGYPLUS: &str = "energyplus.txt";

/// Registra os comandos deste arquivo no módulo `hvac`.
pub fn registrar(r: &mut Registro<Hvac>, modulo: &'static str) {
    r.registrar::<HvacDefinirSimulacao>(modulo)
        .registrar::<HvacEnergyplus>(modulo)
        .registrar::<HvacDefinirEnergyplus>(modulo)
        .registrar::<HvacGerarIdf>(modulo)
        .registrar::<HvacSimular>(modulo)
        .registrar::<HvacAbrirRelatorio>(modulo);
}

/// Uma linha da comparação: o programa e o EnergyPlus, lado a lado.
#[derive(Debug, Clone, Serialize, TS)]
pub struct Comparacao {
    /// O que o EnergyPlus deu.
    pub zona: ZonaSimulada,
    /// Pico do programa (kcal/h).
    pub programa_kcal_h: f64,
    /// Hora do pico do programa.
    pub programa_hora: u32,
    /// (EnergyPlus − programa) / programa, em %.
    pub diferenca_pct: f64,
    /// Carga do programa nas 24 horas (kcal/h), na ordem de `HORAS` (6 h a 5 h).
    pub programa_24h_kcal: Vec<f64>,
    /// Carga do EnergyPlus nas mesmas horas (kcal/h), para o gráfico lado a lado.
    pub energyplus_24h_kcal: Vec<f64>,
}

/// O resultado da simulação comparado com o cálculo.
#[derive(Debug, Clone, Serialize, TS)]
pub struct SimulacaoComparada {
    /// O que veio do EnergyPlus.
    pub resultado: ResultadoSimulacao,
    /// Zona a zona.
    pub comparacao: Vec<Comparacao>,
    /// Vista 3D (SVG) do modelo mandado ao EnergyPlus.
    pub vista_svg: String,
}

/// O EnergyPlus desta máquina: o escolhido (arquivo de configuração) ou o achado nas pastas comuns.
fn energyplus(h: &Hvac) -> Option<PathBuf> {
    let escolhido =
        std::fs::read_to_string(h.pasta_config().join(ARQUIVO_ENERGYPLUS)).unwrap_or_default();
    hvac_sim::achar_energyplus(escolhido.trim())
}

/// O ar externo adotado de cada ambiente (m³/h), do cálculo do programa.
fn ar_externo(r: &hvac_calc::ResultadoProjeto) -> HashMap<u64, f64> {
    r.ambientes
        .iter()
        .map(|a| (a.id, a.ar.adotado_m3h))
        .collect()
}

fn idf(p: &Projeto, r: &hvac_calc::ResultadoProjeto) -> hvac_sim::idf::Idf {
    hvac_sim::idf::gerar(p, &ar_externo(r), !p.simulacao.epw.trim().is_empty())
}

comando!(
    /// Local (longitude, fuso, altitude) e arquivo climático da simulação.
    HvacDefinirSimulacao, "hvac_definir_simulacao", Painel, {
        /// A configuração.
        config: ConfigSimulacao,
    }, |s, h| h.alterar("Alterar simulação", |p| {
        p.simulacao = s.config;
        Ok(())
    })
);
comando!(
    /// O caminho do EnergyPlus desta máquina (`None` = não achado).
    HvacEnergyplus, "hvac_energyplus", Option<String>, {}, |s, h| {
        Ok(energyplus(h).map(|c| c.display().to_string()))
    }
);
comando!(
    /// Guarda o caminho do `energyplus.exe` desta máquina.
    HvacDefinirEnergyplus, "hvac_definir_energyplus", String, {
        /// Caminho do executável.
        caminho: String,
    }, |s, h| {
        if !std::path::Path::new(&s.caminho).is_file() {
            return Err(Erro::Regra(format!("Não achei o arquivo {}", s.caminho)));
        }
        std::fs::create_dir_all(h.pasta_config()).map_err(|e| Erro::Io(e.to_string()))?;
        std::fs::write(h.pasta_config().join(ARQUIVO_ENERGYPLUS), &s.caminho).map_err(|e| Erro::Io(e.to_string()))?;
        Ok(s.caminho)
    }
);
comando!(
    /// Grava o IDF do projeto (para abrir no EnergyPlus ou em outro programa).
    HvacGerarIdf, "hvac_gerar_idf", String, {
        /// Caminho do .idf.
        caminho: String,
    }, |s, h| {
        let p = h.projeto();
        let g = idf(&p, &hvac_calc::calcular(&p, &h.cadastro()));
        std::fs::write(&s.caminho, g.texto).map_err(|e| Erro::Io(e.to_string()))?;
        Ok(s.caminho)
    }
);
comando!(
    /// Roda o EnergyPlus (dia de projeto; e o ano, com arquivo climático) e compara com o programa.
    HvacSimular, "hvac_simular", SimulacaoComparada, {}, |s, h| {
        let ep = energyplus(h).ok_or_else(|| Erro::Regra(hvac_sim::ErroSimulacao::SemEnergyPlus.to_string()))?;
        let p = h.projeto();
        if p.ambientes.is_empty() {
            return Err(Erro::Regra("O projeto não tem ambientes".into()));
        }
        let r = hvac_calc::calcular(&p, &h.cadastro());
        let gerado = idf(&p, &r);
        let vista_svg = hvac_sim::vista::svg(&gerado.texto);
        let pasta = std::env::temp_dir().join("eng-hvac-energyplus");
        let _ = std::fs::remove_dir_all(&pasta);
        let epw = Some(PathBuf::from(p.simulacao.epw.trim())).filter(|w| !w.as_os_str().is_empty());
        // o EnergyPlus leva de segundos a minutos: roda fora da linha das telas
        let resultado = tokio::task::spawn_blocking(move || hvac_sim::simular(&ep, &gerado, &pasta, epw.as_deref()))
            .await
            .map_err(|e| Erro::Io(e.to_string()))?
            .map_err(|e| Erro::Regra(e.to_string()))?;
        let mut c = comparar(resultado, &r);
        c.vista_svg = vista_svg;
        // guarda os picos no projeto, para o memorial (desfazível como qualquer alteração)
        let ultima: Vec<PicoSimulado> = c.comparacao.iter().map(|x| PicoSimulado { ambiente: x.zona.ambiente, pico_kcal_h: x.zona.pico_kcal_h, hora: x.zona.hora, programa_kcal_h: x.programa_kcal_h, anual_kwh: x.zona.anual_kwh }).collect();
        h.alterar("Simular no EnergyPlus", |p| {
            p.simulacao.ultima = ultima;
            p.simulacao.data_ultima = chrono::Local::now().format("%d/%m/%Y %H:%M").to_string();
            Ok(())
        })?;
        Ok(c)
    }
);

comando!(
    /// Abre no navegador o relatório do EnergyPlus (`eplustbl.htm`) da última simulação.
    HvacAbrirRelatorio, "hvac_abrir_relatorio", String, {}, |s, _h| {
        let arquivo = std::env::temp_dir().join("eng-hvac-energyplus").join("eplustbl.htm");
        if !arquivo.is_file() {
            return Err(Erro::Regra("Simule primeiro: ainda não há relatório do EnergyPlus".into()));
        }
        abrir_no_sistema(&arquivo).map_err(|e| Erro::Io(e.to_string()))?;
        Ok(arquivo.display().to_string())
    }
);

/// Abre um arquivo com o programa padrão do sistema (o navegador, para .htm).
fn abrir_no_sistema(arquivo: &std::path::Path) -> std::io::Result<()> {
    #[cfg(windows)]
    let mut cmd = {
        use std::os::windows::process::CommandExt;
        let mut c = std::process::Command::new("cmd");
        // CREATE_NO_WINDOW: sem a janela preta do cmd piscando
        c.args(["/C", "start", ""])
            .arg(arquivo)
            .creation_flags(0x0800_0000);
        c
    };
    #[cfg(not(windows))]
    let mut cmd = {
        let mut c = std::process::Command::new("xdg-open");
        c.arg(arquivo);
        c
    };
    cmd.spawn().map(|_| ())
}

/// Junta o resultado do EnergyPlus com os picos do programa, zona a zona.
fn comparar(resultado: ResultadoSimulacao, r: &hvac_calc::ResultadoProjeto) -> SimulacaoComparada {
    let comparacao = resultado
        .zonas
        .iter()
        .map(|z| {
            let pico = r
                .ambientes
                .iter()
                .find(|a| a.id == z.ambiente)
                .and_then(|a| a.carga.as_ref())
                .map(|c| (c.pico.total_kcal_h, c.pico.hora as u32));
            let (programa_kcal_h, programa_hora) = pico.unwrap_or((0.0, 0));
            let programa_24h_kcal = r
                .ambientes
                .iter()
                .find(|a| a.id == z.ambiente)
                .and_then(|a| a.carga.as_ref())
                .map_or_else(Vec::new, |c| c.total.clone());
            // a hora "h" do programa é a carga às h horas; no EnergyPlus é a hora que termina às h
            let energyplus_24h_kcal = hvac_model::HORAS
                .iter()
                .map(|&h| {
                    z.horas_w
                        .get((h as usize + 23) % 24)
                        .copied()
                        .unwrap_or(0.0)
                        * hvac_sim::KCAL_H_POR_W
                })
                .collect();
            let diferenca_pct = if programa_kcal_h > 0.0 {
                (z.pico_kcal_h - programa_kcal_h) / programa_kcal_h * 100.0
            } else {
                0.0
            };
            Comparacao {
                zona: z.clone(),
                programa_kcal_h,
                programa_hora,
                diferenca_pct,
                programa_24h_kcal,
                energyplus_24h_kcal,
            }
        })
        .collect();
    SimulacaoComparada {
        resultado,
        comparacao,
        vista_svg: String::new(),
    }
}
