//! Testes do IDF e da leitura dos resultados. Com o EnergyPlus instalado (`ENERGYPLUS` ou pasta
//! comum), o teste `roda_no_energyplus` simula de verdade; sem ele, o teste só confere o IDF.

use super::*;
use hvac_model::{Abertura, Ambiente, Parede, Ponto, Projeto, TipoCobertura, TipoParede};
use std::collections::HashMap;

fn projeto(horario: bool) -> Projeto {
    let mut p = Projeto::default();
    let pt = |x, y| Ponto { x, y };
    let mut c = vec![pt(0.0, 0.0), pt(6.0, 0.0), pt(6.0, 5.0), pt(0.0, 5.0)];
    if horario {
        c.reverse();
    }
    let mut a = Ambiente {
        id: p.novo_id(),
        nome: "Sala, 1; teste".into(),
        contorno: c,
        ..Ambiente::default()
    };
    a.ajustar_paredes();
    a.paredes[0] = Parede {
        tipo: TipoParede::Externa,
        u: None,
    };
    a.aberturas.push(Abertura {
        id: 9,
        parede: 0,
        posicao_m: 1.0,
        largura_m: 2.0,
        altura_m: 1.2,
        peitoril_m: 1.0,
        ..Abertura::default()
    });
    a.pessoas.quantidade = 4.0;
    a.cobertura.tipo = TipoCobertura::Telhado;
    p.ambientes.push(a);
    p
}

fn idf(p: &Projeto) -> idf::Idf {
    idf::gerar(p, &HashMap::from([(p.ambientes[0].id, 108.0)]), false)
}

#[test]
fn idf_bem_formado() {
    let g = idf(&projeto(false));
    assert_eq!(g.zonas.len(), 1);
    assert!(!g.zonas[0].1.contains(',') && !g.zonas[0].1.contains(';'));
    // cada objeto termina em ";" e não sobra vírgula solta
    let objetos: Vec<&str> = g
        .texto
        .split(";\n")
        .filter(|o| !o.trim().is_empty() && !o.trim().starts_with('!'))
        .collect();
    assert!(objetos.len() > 20);
    for t in [
        "Version,",
        "Zone,",
        "FenestrationSurface:Detailed,",
        "HVACTemplate:Zone:IdealLoadsAirSystem,",
        "SizingPeriod:DesignDay,",
    ] {
        assert!(g.texto.contains(t), "falta {t}");
    }
    // telhado vira Roof ao tempo; quatro paredes, uma externa
    assert!(g.texto.contains("Roof"));
    assert_eq!(g.texto.matches("\n  Wall,").count(), 4);
    // a vista 3D acha as mesmas faces: 4 paredes, piso, cobertura e a janela
    let f = vista::faces(&g.texto);
    assert_eq!(f.len(), 7, "{f:?}");
    assert_eq!(f.iter().filter(|x| x.tipo == "Window").count(), 1);
}

#[test]
fn contorno_horario_vira_anti_horario() {
    // a janela continua na mesma parede física (embaixo, y = 0)
    for horario in [false, true] {
        let g = idf(&projeto(horario));
        let i = g.texto.find("FenestrationSurface:Detailed").unwrap();
        let janela = &g.texto[i..i + 600];
        assert!(
            janela.lines().filter(|l| l.trim() == "0.0000,").count() >= 4,
            "{janela}"
        );
    }
}

#[test]
fn le_o_csv() {
    let csv = "Date/Time,Z1 SALA IDEAL LOADS AIR SYSTEM:Zone Ideal Loads Supply Air Total Cooling Rate [W](Hourly),Z1 SALA IDEAL LOADS AIR:Zone Ideal Loads Supply Air Total Cooling Energy [J](Hourly)\n".to_string()
        + &(1..=24).map(|h| format!(" 02/21  {h:02}:00:00,{},{}\n", if h == 15 { 5000.0 } else { 100.0 }, 3.6e6)).collect::<String>()
        + " 01/01  01:00:00,10,7.2e6\n";
    let z = ler_resultados(&csv, &[(1, "Z1 Sala".into())], true);
    assert_eq!(z[0].hora, 15);
    assert!((z[0].pico_w - 5000.0).abs() < 1e-9);
    assert_eq!(z[0].anual_kwh, Some(2.0));
}

#[test]
fn roda_no_energyplus() {
    let Some(ep) = achar_energyplus("") else {
        eprintln!("EnergyPlus não instalado: teste de execução pulado");
        return;
    };
    let p = projeto(true);
    let pasta = std::env::temp_dir().join(format!("hvac-sim-{}", std::process::id()));
    let r = simular(&ep, &idf(&p), &pasta, None).unwrap_or_else(|e| panic!("{e}"));
    assert!(r.severos.is_empty(), "{:?}", r.severos);
    let z = &r.zonas[0];
    // 30 m², 4 pessoas, janela oeste… entre 1 e 15 kW de pico
    assert!(z.pico_w > 1000.0 && z.pico_w < 15000.0, "{}", z.pico_w);
    let _ = std::fs::remove_dir_all(pasta);
}
