//! `enghvac`: o Eng HVAC pela linha de comando.
//!
//! ```text
//! enghvac calcular obra.enghvac            resumo por ambiente e pico simultâneo
//! enghvac memorial obra.enghvac saida.html memorial de cálculo em HTML
//! enghvac csv obra.enghvac saida.csv       resumo em CSV (Excel)
//! enghvac importar planilha.xls obra.enghvac  planilha de carga térmica antiga → projeto
//! enghvac ifc modelo.ifc                  pavimentos e espaços de um modelo IFC
//! enghvac folha obra.enghvac 1 planta.dxf  folha de desenho (1 planta, 2 detalhes) em .dxf ou .svg
//! enghvac idf obra.enghvac modelo.idf      modelo do EnergyPlus (para simular à parte)
//! enghvac servir [porta] [obra.enghvac] o núcleo por HTTP para as telas no navegador (desenvolvimento)
//! enghvac --version
//! ```
//!
//! Serve para conferir projetos em lote e para o CI rodar um projeto de exemplo do começo ao fim.

mod servir;

use std::path::Path;
use std::process::ExitCode;

const AJUDA: &str = "Uso:
  enghvac calcular <projeto.enghvac>
  enghvac memorial <projeto.enghvac> <saida.html>
  enghvac csv <projeto.enghvac> <saida.csv>
  enghvac importar <planilha.xls> <projeto.enghvac>
  enghvac folha <projeto.enghvac> <número> <saida.dxf|saida.svg>
  enghvac ifc <modelo.ifc>
  enghvac idf <projeto.enghvac> <saida.idf>
  enghvac servir [porta] [projeto.enghvac]
  enghvac --version";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match executar(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn executar(args: &[String]) -> Result<(), String> {
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    match a.as_slice() {
        ["--version"] => {
            println!("Eng HVAC {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        ["calcular", arq] => calcular(arq),
        ["servir"] => servir::servir(servir::PORTA_PADRAO, None),
        ["servir", porta] => servir::servir(porta.parse().map_err(|_| AJUDA.to_string())?, None),
        ["servir", porta, arq] => {
            servir::servir(porta.parse().map_err(|_| AJUDA.to_string())?, Some(arq))
        }
        ["memorial", arq, saida] => gravar(arq, saida, hvac_report::memorial),
        ["csv", arq, saida] => gravar(arq, saida, |p, r| {
            format!("\u{feff}{}", hvac_report::resumo_csv(p, r))
        }),
        ["folha", arq, numero, saida] => {
            let n: u32 = numero.parse().map_err(|_| AJUDA.to_string())?;
            gravar(arq, saida, |p, r| {
                let d = hvac_drawing::folha(p, r, n);
                if saida.to_lowercase().ends_with(".svg") {
                    hvac_drawing::svg(&d, &p.folhas)
                } else {
                    hvac_drawing::dxf(&d, &p.folhas)
                }
            })
        }
        ["idf", arq, saida] => gravar(arq, saida, |p, r| {
            let ar = r
                .ambientes
                .iter()
                .map(|a| (a.id, a.ar.adotado_m3h))
                .collect();
            hvac_sim::idf::gerar(p, &ar, !p.simulacao.epw.trim().is_empty()).texto
        }),
        ["ifc", arq] => {
            let texto = std::fs::read(arq).map_err(|e| format!("{arq}: {e}"))?;
            let m =
                hvac_io_ifc::ler(&String::from_utf8_lossy(&texto)).map_err(|e| e.to_string())?;
            for e in &m.espacos {
                println!(
                    "{:<20} {:<36} {:>6.2} m²  pé-direito {:.2} m",
                    e.pavimento,
                    e.nome,
                    area(&e.contorno),
                    e.altura_m
                );
            }
            println!(
                "{} espaços, {} linhas de parede",
                m.espacos.len(),
                m.paredes.len()
            );
            m.alertas.iter().for_each(|a| println!("! {a}"));
            Ok(())
        }
        ["importar", planilha, saida] => {
            let p = hvac_io_sheet::importar(Path::new(planilha)).map_err(|e| e.to_string())?;
            hvac_store::salvar(Path::new(saida), &p, &[]).map_err(|e| e.to_string())?;
            println!("{} ambientes → {saida}", p.ambientes.len());
            Ok(())
        }
        _ => Err(AJUDA.into()),
    }
}

/// Área de um contorno (m²).
fn area(c: &[hvac_model::Ponto]) -> f64 {
    (0..c.len())
        .map(|i| c[i].x * c[(i + 1) % c.len()].y - c[(i + 1) % c.len()].x * c[i].y)
        .sum::<f64>()
        .abs()
        / 2.0
}

/// O cadastro de `HVAC_CADASTRO` (o `cadastro.json` do programa), ou vazio.
fn cadastro() -> hvac_model::Cadastro {
    std::env::var("HVAC_CADASTRO")
        .ok()
        .and_then(|c| std::fs::read_to_string(c).ok())
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

fn abrir(arq: &str) -> Result<hvac_store::Arquivo, String> {
    hvac_store::abrir(Path::new(arq)).map_err(|e| format!("{arq}: {e}"))
}

fn calcular(arq: &str) -> Result<(), String> {
    let p = abrir(arq)?.projeto;
    let r = hvac_calc::calcular(&p, &cadastro());
    println!(
        "{:<36} {:>10} {:>12} {:>8} {:>6}",
        "Ambiente", "Área m²", "kcal/h", "TR", "Hora"
    );
    for ra in &r.ambientes {
        match &ra.carga {
            Some(c) => println!(
                "{:<36} {:>10.2} {:>12.0} {:>8.3} {:>6}",
                ra.nome, ra.levantamento.area_piso_m2, c.pico.total_kcal_h, c.pico.tr, c.pico.hora
            ),
            None => println!(
                "{:<36} {:>10.2} {:>12}",
                ra.nome, ra.levantamento.area_piso_m2, "—"
            ),
        }
    }
    println!(
        "\nSoma dos picos: {:.3} TR   Simultâneo: {:.3} TR às {} h",
        r.soma_picos_tr, r.simultaneo.tr, r.simultaneo.hora
    );
    for (e, re) in p.escadas.iter().zip(&r.escadas) {
        println!(
            "Escada {}: ventilador {:.0} m³/h a {:.0} Pa, alívio {:.3} m²",
            e.nome, re.projeto_m3h, re.pressao_ventilador_pa, re.alivio_area_m2
        );
    }
    for (c, rc) in p.coifas.iter().zip(&r.coifas) {
        println!(
            "Coifa {}: exaustão {:.0} m³/h, reposição {:.0} m³/h, duto Ø {:.0} mm",
            c.nome, rc.exaustao_m3h, rc.reposicao_m3h, rc.duto_diametro_mm
        );
    }
    for a in &r.alertas {
        println!("! {}", a.mensagem);
    }
    Ok(())
}

fn gravar(
    arq: &str,
    saida: &str,
    f: impl Fn(&hvac_model::Projeto, &hvac_calc::ResultadoProjeto) -> String,
) -> Result<(), String> {
    let p = abrir(arq)?.projeto;
    let r = hvac_calc::calcular(&p, &cadastro());
    std::fs::write(saida, f(&p, &r)).map_err(|e| format!("{saida}: {e}"))?;
    println!("{saida}");
    Ok(())
}
