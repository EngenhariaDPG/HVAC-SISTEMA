//! Testes do núcleo pelos comandos, como as telas chamam.

use super::*;
use serde_json::json;

fn hvac(nome: &str) -> (Hvac, PathBuf) {
    let pasta = std::env::temp_dir().join(format!("hvac-api-{}-{nome}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    (Hvac::novo(pasta.clone()), pasta)
}

async fn chamar(h: &Hvac, cmd: &str, args: serde_json::Value) -> Painel {
    let v = h
        .chamar(cmd, args)
        .await
        .unwrap_or_else(|e| panic!("{cmd}: {e}"));
    serde_json::from_value::<serde_json::Value>(v.clone()).unwrap();
    // o painel volta como JSON; para os testes, basta ler de novo o estado
    h.painel()
}

fn quadrado() -> serde_json::Value {
    json!([{"x": 0.0, "y": 0.0}, {"x": 4.0, "y": 0.0}, {"x": 4.0, "y": 5.0}, {"x": 0.0, "y": 5.0}])
}

#[tokio::test]
async fn criar_desfazer_refazer() {
    let (h, pasta) = hvac("desfazer");
    let p = chamar(
        &h,
        "hvac_criar_ambiente",
        json!({"nome": "Sala 1", "contorno": quadrado(), "tipo_uso": "escritorio"}),
    )
    .await;
    let a = &p.projeto.ambientes[0];
    assert_eq!(a.paredes.len(), 4);
    // densidade da NBR 16401-3 (escritório de média densidade, 14 pessoas/100 m²): 20 m² → 2,8 → 3
    assert_eq!(a.pessoas.quantidade, 3.0);
    assert!(p.resultado.ambientes[0].carga.is_some());
    assert_eq!(p.desfazer.as_deref(), Some("Criar Sala 1"));
    let p = chamar(&h, "hvac_desfazer", json!({})).await;
    assert!(p.projeto.ambientes.is_empty());
    assert_eq!(p.refazer.as_deref(), Some("Criar Sala 1"));
    let p = chamar(&h, "hvac_refazer", json!({})).await;
    assert_eq!(p.projeto.ambientes.len(), 1);
    // o projeto sem nome foi para o arquivo de recuperação
    assert!(pasta.join(ARQUIVO_RECUPERACAO).exists());
    let _ = std::fs::remove_dir_all(pasta);
}

#[tokio::test]
async fn validacao_recusa_e_nada_muda() {
    let (h, pasta) = hvac("validacao");
    chamar(
        &h,
        "hvac_criar_ambiente",
        json!({"nome": "Sala", "contorno": quadrado()}),
    )
    .await;
    let id = h.painel().projeto.ambientes[0].id;
    let antes = h.painel().projeto;
    // janela de 3,5 m num pé-direito de 2,8 m
    let e = h
        .chamar(
            "hvac_adicionar_abertura",
            json!({"id": id, "abertura": {"parede": 0, "largura_m": 1.0, "altura_m": 3.5}}),
        )
        .await
        .unwrap_err();
    assert!(matches!(e, Erro::Validacao { .. }), "{e}");
    assert_eq!(h.painel().projeto, antes);
    // contorno de dois pontos
    assert!(h
        .chamar(
            "hvac_definir_contorno",
            json!({"id": id, "contorno": [{"x": 0, "y": 0}, {"x": 1, "y": 0}]})
        )
        .await
        .is_err());
    assert!(h.chamar("hvac_nao_existe", json!({})).await.is_err());
    let _ = std::fs::remove_dir_all(pasta);
}

#[tokio::test]
async fn salvar_e_abrir_com_historico() {
    let (h, pasta) = hvac("salvar");
    std::fs::create_dir_all(&pasta).unwrap();
    chamar(
        &h,
        "hvac_criar_ambiente",
        json!({"nome": "Sala", "contorno": quadrado()}),
    )
    .await;
    let arquivo = pasta.join("obra");
    let p = chamar(
        &h,
        "hvac_salvar",
        json!({"caminho": arquivo.display().to_string()}),
    )
    .await;
    assert!(p.caminho.as_deref().unwrap().ends_with(".enghvac"));
    assert!(!p.alterado);
    let (h2, _) = hvac("salvar-2");
    let p2 = chamar(&h2, "hvac_abrir", json!({"caminho": p.caminho.unwrap()})).await;
    assert_eq!(p2.projeto, p.projeto);
    // o desfazer veio junto com o arquivo
    assert_eq!(p2.desfazer.as_deref(), Some("Criar Sala"));
    let _ = std::fs::remove_dir_all(pasta);
}

#[tokio::test]
async fn parede_externa_e_janela_entram_na_carga() {
    let (h, pasta) = hvac("janela");
    chamar(
        &h,
        "hvac_criar_ambiente",
        json!({"nome": "Sala", "contorno": quadrado()}),
    )
    .await;
    let id = h.painel().projeto.ambientes[0].id;
    chamar(
        &h,
        "hvac_definir_parede",
        json!({"id": id, "indice": 2, "parede": {"tipo": "externa"}}),
    )
    .await;
    let p = chamar(&h, "hvac_adicionar_abertura", json!({"id": id, "abertura": {"parede": 2, "largura_m": 2.0, "altura_m": 1.2, "peitoril_m": 1.0}})).await;
    let c = p.resultado.ambientes[0].carga.as_ref().unwrap();
    let vidro = c
        .componentes
        .iter()
        .find(|c| c.nome == "NORTE (VIDROS)")
        .unwrap();
    assert!(vidro.maximo() > 0.0);
    let _ = std::fs::remove_dir_all(pasta);
}

#[tokio::test]
async fn cadastro_grava_em_arquivo() {
    let (h, pasta) = hvac("cadastro");
    let v = h.chamar("hvac_salvar_item", json!({"item": {"tipo": "evaporadora", "fabricante": "X", "modelo": "HW-12", "capacidade_kcal_h": 3024.0}})).await.unwrap();
    assert_eq!(v["itens"][0]["id"], 1);
    let h2 = Hvac::novo(pasta.clone());
    assert_eq!(h2.cadastro().itens.len(), 1);
    assert!(h
        .chamar("hvac_salvar_item", json!({"item": {"modelo": " "}}))
        .await
        .is_err());
    let _ = std::fs::remove_dir_all(pasta);
}

/// Procurar no catálogo de fabricantes e copiar para o cadastro: entra com id novo e a origem
/// anotada; copiar de novo o mesmo modelo não duplica (e avisa).
#[tokio::test]
async fn catalogo_copia_para_o_cadastro() {
    let (h, pasta) = hvac("catalogo");
    let r = h
        .chamar(
            "hvac_catalogo",
            json!({"filtro": {"texto": "MV8-252WV2GN1M"}}),
        )
        .await
        .unwrap();
    let chave = r["itens"][0]["chave"].as_str().unwrap().to_string();
    assert!(r["fabricantes"]
        .as_array()
        .unwrap()
        .iter()
        .any(|f| f == "Hitachi"));
    let c = h
        .chamar("hvac_importar_catalogo", json!({"chaves": [chave.clone()]}))
        .await
        .unwrap();
    assert_eq!(c["itens"][0]["id"], 1);
    assert_eq!(c["itens"][0]["tipo"], "condensadora_vrf");
    assert!(c["itens"][0]["origem"]
        .as_str()
        .unwrap()
        .contains("Midea V8"));
    assert!(h
        .chamar("hvac_importar_catalogo", json!({"chaves": [chave]}))
        .await
        .is_err());
    assert_eq!(h.cadastro().itens.len(), 1);
    let _ = std::fs::remove_dir_all(pasta);
}

#[tokio::test]
async fn rede_desenhada_liga_os_trechos_e_puxa_a_vazao_do_ambiente() {
    let (h, pasta) = hvac("rede");
    chamar(
        &h,
        "hvac_criar_ambiente",
        json!({"nome": "Sala", "contorno": quadrado()}),
    )
    .await;
    let amb = h.painel().projeto.ambientes[0].id;
    let p = chamar(
        &h,
        "hvac_criar_rede",
        json!({"nome": "Insuflamento 1", "tipo": "insuflamento"}),
    )
    .await;
    let rede = p.projeto.redes[0].id;
    chamar(
        &h,
        "hvac_criar_trecho",
        json!({"rede": rede, "percurso": [{"x": 0, "y": 0}, {"x": 5, "y": 0}]}),
    )
    .await;
    // começa a 0,2 m do fim do primeiro: liga-se sozinho a ele
    let p = chamar(
        &h,
        "hvac_criar_trecho",
        json!({"rede": rede, "percurso": [{"x": 5.2, "y": 0}, {"x": 5.2, "y": 3}]}),
    )
    .await;
    let r = &p.projeto.redes[0];
    assert_eq!(r.trechos[1].pai, Some(r.trechos[0].id));
    let t2 = r.trechos[1].id;
    let p = chamar(
        &h,
        "hvac_adicionar_terminal",
        json!({"rede": rede, "trecho": t2, "terminal": {"ambiente": amb}}),
    )
    .await;
    let insu = p.resultado.ambientes[0]
        .carga
        .as_ref()
        .unwrap()
        .pico
        .insuflamento_max_m3h;
    let rr = &p.resultado.redes[0];
    assert!((rr.trechos[0].vazao_m3h - insu).abs() < 1e-9);
    assert!((rr.trechos[0].comprimento_m - 5.0).abs() < 1e-9);
    assert_eq!(rr.caminho_critico.len(), 2);
    assert_eq!(p.resultado.terminais.len(), 1);
    // pai que forma círculo é recusado
    let mut t1 = p.projeto.redes[0].trechos[0].clone();
    t1.pai = Some(t2);
    assert!(h
        .chamar("hvac_alterar_trecho", json!({"rede": rede, "trecho": t1}))
        .await
        .is_err());
    // excluir o primeiro: o segundo passa a sair do equipamento
    let p = chamar(
        &h,
        "hvac_excluir_trecho",
        json!({"rede": rede, "id": p.projeto.redes[0].trechos[0].id}),
    )
    .await;
    assert_eq!(p.projeto.redes[0].trechos[0].pai, None);
    let _ = std::fs::remove_dir_all(pasta);
}

#[tokio::test]
async fn selecao_pelo_cadastro() {
    let (h, pasta) = hvac("selecao");
    chamar(
        &h,
        "hvac_criar_ambiente",
        json!({"nome": "Sala", "contorno": quadrado()}),
    )
    .await;
    for (m, kcal) in [("P", 3024.0), ("G", 9072.0)] {
        h.chamar("hvac_salvar_item", json!({"item": {"tipo": "evaporadora", "modelo": m, "capacidade_kcal_h": kcal, "tubo_liquido": "1/4\"", "tubo_succao": "1/2\""}})).await.unwrap();
    }
    let p = h.painel();
    let s = p.resultado.ambientes[0].equipamento.as_ref().unwrap();
    assert!(s.automatica && s.item.is_some() && s.oferecido >= s.necessario);
    let id = p.projeto.ambientes[0].id;
    let p = chamar(
        &h,
        "hvac_escolher_equipamento",
        json!({"id": id, "escolha": {"item": 2, "quantidade": 1}}),
    )
    .await;
    let s = p.resultado.ambientes[0].equipamento.as_ref().unwrap();
    assert!(!s.automatica);
    assert!(p.resultado.ambientes[0].instalacao.is_some());
    let _ = std::fs::remove_dir_all(pasta);
}

#[tokio::test]
async fn importa_ifc_com_paredes_externas_sugeridas() {
    let (h, pasta) = hvac("ifc");
    let arquivo = concat!(env!("CARGO_MANIFEST_DIR"), "/../../testes/ifc/exemplo.ifc");
    let resumo = h
        .chamar("hvac_ler_ifc", json!({"caminho": arquivo}))
        .await
        .unwrap();
    assert_eq!(resumo["pavimentos"][0], "Térreo");
    assert_eq!(resumo["espacos"][0], 3);
    let p = chamar(
        &h,
        "hvac_importar_ifc",
        json!({"caminho": arquivo, "pavimento": "Térreo"}),
    )
    .await;
    assert_eq!(p.projeto.ambientes.len(), 3);
    assert_eq!(p.projeto.ambientes[0].nome, "Sala d'Espera");
    assert!((p.projeto.ambientes[0].pe_direito_m - 2.8).abs() < 1e-9);
    assert!(p.projeto.ambientes[0]
        .paredes
        .iter()
        .any(|w| w.tipo == hvac_model::TipoParede::Externa));
    assert_eq!(p.linhas_planta, 4);
    // desfazer tira tudo de uma vez
    let p = chamar(&h, "hvac_desfazer", json!({})).await;
    assert!(p.projeto.ambientes.is_empty());
    let _ = std::fs::remove_dir_all(pasta);
}

/// Com o EnergyPlus instalado, a simulação roda pelo comando e compara com o programa.
#[tokio::test]
async fn simula_no_energyplus() {
    let (h, pasta) = hvac("simular");
    if h.chamar("hvac_energyplus", json!({}))
        .await
        .unwrap()
        .is_null()
    {
        eprintln!("EnergyPlus não instalado: teste pulado");
        return;
    }
    chamar(
        &h,
        "hvac_criar_ambiente",
        json!({"nome": "Sala 1", "contorno": quadrado(), "tipo_uso": "escritorio"}),
    )
    .await;
    let mut a = h.painel().projeto.ambientes[0].clone();
    a.paredes[0].tipo = hvac_model::TipoParede::Externa;
    chamar(&h, "hvac_alterar_ambiente", json!({"ambiente": a})).await;
    let idf = pasta.join("teste.idf");
    h.chamar("hvac_gerar_idf", json!({"caminho": idf}))
        .await
        .unwrap();
    assert!(std::fs::read_to_string(&idf).unwrap().contains("Zone,"));
    let v = h
        .chamar("hvac_simular", json!({}))
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    let c = &v["comparacao"][0];
    eprintln!("EnergyPlus × programa: {c}");
    assert!(c["zona"]["pico_w"].as_f64().unwrap() > 0.0, "{v}");
    assert!(c["programa_kcal_h"].as_f64().unwrap() > 0.0);
    let _ = std::fs::remove_dir_all(pasta);
}

/// Escada e coifa pelos comandos: criar, alterar, desfazer.
#[tokio::test]
async fn escada_e_coifa() {
    let (h, pasta) = hvac("especiais");
    let p = chamar(
        &h,
        "hvac_salvar_escada",
        json!({"escada": hvac_model::Escada::default()}),
    )
    .await;
    let e = p.projeto.escadas[0].clone();
    assert!(e.id > 0);
    assert!(p.resultado.escadas[0].projeto_m3h > 10000.0);
    let mut e2 = e.clone();
    e2.pavimentos = 10;
    let p = chamar(&h, "hvac_salvar_escada", json!({"escada": e2})).await;
    assert_eq!(p.projeto.escadas.len(), 1);
    assert_eq!(p.resultado.escadas[0].portas, 10);
    // pressão absurda é recusada
    let mut ruim = e.clone();
    ruim.dp_fechadas_pa = 500.0;
    assert!(h
        .chamar("hvac_salvar_escada", json!({"escada": ruim}))
        .await
        .is_err());
    let p = chamar(
        &h,
        "hvac_salvar_coifa",
        json!({"coifa": hvac_model::Coifa::default()}),
    )
    .await;
    assert!(p.resultado.coifas[0].exaustao_m3h > 3000.0);
    assert!(p
        .resultado
        .alertas
        .iter()
        .any(|a| a.mensagem.contains("NBR 14518")));
    let p = chamar(&h, "hvac_desfazer", json!({})).await;
    assert!(p.projeto.coifas.is_empty());
    let _ = std::fs::remove_dir_all(pasta);
}

/// Município da obra → cidade da norma sugerida → clima aplicado; troca de frequência.
#[tokio::test]
async fn local_e_clima_da_norma() {
    let (h, pasta) = hvac("local");
    let p = chamar(
        &h,
        "hvac_definir_local",
        json!({"municipio": "Juiz de Fora", "uf": "MG", "altitude_m": null}),
    )
    .await;
    assert_eq!(p.projeto.local.municipio, "Juiz de Fora");
    assert_eq!(p.projeto.clima.cidade, "Belo Horizonte");
    assert_eq!(p.projeto.clima.tbs_ext, 31.9);
    assert_eq!(p.projeto.rts.mes, 2);
    let v = h.chamar("hvac_cidades_clima", json!({})).await.unwrap();
    assert!(
        v[0]["nome"].as_str().unwrap().starts_with("Rio de Janeiro")
            || v[0]["nome"] == "Santa Cruz"
    );
    let p = chamar(
        &h,
        "hvac_aplicar_cidade",
        json!({"cidade": "Belo Horizonte", "frequencia_pct": 0.4}),
    )
    .await;
    assert_eq!(p.projeto.clima.tbs_ext, 32.9);
    assert!(h
        .chamar(
            "hvac_definir_local",
            json!({"municipio": "Xyz", "uf": "MG", "altitude_m": null})
        )
        .await
        .is_err());
    let _ = std::fs::remove_dir_all(pasta);
}

/// Detalhe importado de DXF: entra no cadastro em mm; escolhido, a folha de detalhes passa a ter
/// sete detalhes e o projeto, três folhas.
#[tokio::test]
async fn detalhe_do_usuario() {
    let (h, pasta) = hvac("detalhes");
    std::fs::create_dir_all(&pasta).unwrap();
    let dxf = pasta.join("suporte.dxf");
    std::fs::write(&dxf, "0\nSECTION\n2\nHEADER\n9\n$INSUNITS\n70\n4\n0\nENDSEC\n0\nSECTION\n2\nENTITIES\n0\nLINE\n8\n0\n10\n100\n20\n100\n11\n400\n21\n100\n0\nTEXT\n8\n0\n10\n100\n20\n150\n40\n25\n1\nCantoneira\n0\nENDSEC\n0\nEOF\n").unwrap();
    let c = h
        .chamar(
            "hvac_importar_detalhe",
            json!({"caminho": dxf, "titulo": ""}),
        )
        .await
        .unwrap();
    let d = &c["detalhes"][0];
    assert_eq!(d["titulo"], "suporte");
    assert!((d["linhas"][0][2].as_f64().unwrap() - 300.0).abs() < 1e-9);
    assert_eq!(d["textos"][0]["texto"], "Cantoneira");
    let mut lista = h.painel().projeto.folhas.detalhes.clone();
    for _ in 0..4 {
        lista.push(hvac_model::DetalheEscolhido::Proprio(
            serde_json::from_value(d.clone()).unwrap(),
        ));
    }
    let p = chamar(&h, "hvac_definir_detalhes", json!({"detalhes": lista})).await;
    assert_eq!(hvac_drawing::quantidade_de_folhas(&p.projeto), 3);
    let f = h.chamar("hvac_folha", json!({"numero": 3})).await.unwrap();
    assert!(f["svg"].as_str().unwrap().contains("Cantoneira"));
    let _ = std::fs::remove_dir_all(pasta);
}

#[tokio::test]
async fn ambiente_novo_comeca_como_escritorio_e_segue_o_ultimo() {
    let (h, _) = hvac("tipo-padrao");
    let p = chamar(
        &h,
        "hvac_criar_ambiente",
        json!({"nome": "Sala 1", "contorno": quadrado()}),
    )
    .await;
    assert_eq!(p.projeto.ambientes[0].tipo_uso, "escritorio");
    let id = p.projeto.ambientes[0].id;
    let mut a = p.projeto.ambientes[0].clone();
    a.tipo_uso = "loja".into();
    chamar(&h, "hvac_alterar_ambiente", json!({"ambiente": a})).await;
    let p = chamar(
        &h,
        "hvac_criar_ambiente",
        json!({"nome": "Sala 2", "contorno": quadrado()}),
    )
    .await;
    assert_eq!(
        p.projeto.ambientes[1].tipo_uso, "loja",
        "o novo segue o último ({id})"
    );
}
