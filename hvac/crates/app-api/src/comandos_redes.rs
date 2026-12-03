//! Comandos de redes de dutos, de seleção de equipamento e de instalação (frigorígena e dreno).

use crate::comandos::amb_mut;
use crate::validacao::invalido;
use crate::{Hvac, Painel};
use eng_plataforma::comando::Registro;
use eng_plataforma::erro::{Erro, Resultado};
use hvac_model::{
    ConfigFolhas, Escolha, LinhaFrigorigena, MetodoCarga, ParametrosRts, Ponto, Projeto, Rede,
    Terminal, TipoRede, Trecho,
};
use serde::Serialize;
use ts_rs::TS;

/// Registra os comandos deste arquivo no módulo `hvac`.
pub fn registrar(r: &mut Registro<Hvac>, modulo: &'static str) {
    r.registrar::<HvacCriarRede>(modulo)
        .registrar::<HvacAlterarRede>(modulo)
        .registrar::<HvacExcluirRede>(modulo)
        .registrar::<HvacCriarTrecho>(modulo)
        .registrar::<HvacAlterarTrecho>(modulo)
        .registrar::<HvacExcluirTrecho>(modulo)
        .registrar::<HvacAdicionarTerminal>(modulo)
        .registrar::<HvacExcluirTerminal>(modulo)
        .registrar::<HvacEscolherEquipamento>(modulo)
        .registrar::<HvacDefinirFrigorigena>(modulo)
        .registrar::<HvacDefinirMetodo>(modulo)
        .registrar::<HvacSeriesRts>(modulo)
        .registrar::<HvacDefinirFolhas>(modulo)
        .registrar::<HvacFolha>(modulo)
        .registrar::<HvacExportarFolha>(modulo)
        .registrar::<HvacLerIfc>(modulo)
        .registrar::<HvacImportarIfc>(modulo);
}

fn rede_mut(p: &mut Projeto, id: u64) -> Resultado<&mut Rede> {
    p.rede_mut(id)
        .ok_or_else(|| Erro::NaoEncontrado("rede".into()))
}

fn trecho_mut(r: &mut Rede, id: u64) -> Resultado<&mut Trecho> {
    r.trechos
        .iter_mut()
        .find(|t| t.id == id)
        .ok_or_else(|| Erro::NaoEncontrado("trecho".into()))
}

/// Dá id aos trechos e terminais novos (id 0) de uma rede vinda da tela.
fn numerar(p: &mut Projeto, rede: &mut Rede) {
    for t in &mut rede.trechos {
        if t.id == 0 {
            t.id = p.novo_id();
        }
        for term in &mut t.terminais {
            if term.id == 0 {
                term.id = p.novo_id();
            }
        }
    }
}

/// O trecho da rede cujo fim (ou início) está mais perto de `p`, a até 0,5 m: o pai natural de um
/// trecho desenhado a partir dali.
fn pai_pelo_desenho(rede: &Rede, p: Ponto) -> Option<u64> {
    let d = |a: &Ponto| ((a.x - p.x).powi(2) + (a.y - p.y).powi(2)).sqrt();
    rede.trechos
        .iter()
        .filter_map(|t| {
            let pontos = [t.percurso.last(), t.percurso.first()];
            let m = pontos
                .iter()
                .flatten()
                .map(|q| d(q))
                .fold(f64::INFINITY, f64::min);
            (m <= 0.5).then_some((t.id, m))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(id, _)| id)
}

comando!(
    /// Cria uma rede de dutos vazia.
    HvacCriarRede, "hvac_criar_rede", Painel, {
        /// Nome.
        nome: String,
        /// Tipo (insuflamento, retorno, ar externo, exaustão).
        tipo: TipoRede,
    }, |s, h| h.alterar(&format!("Criar rede {}", s.nome), |p| {
        let id = p.novo_id();
        p.redes.push(Rede { id, nome: s.nome.trim().to_string(), tipo: s.tipo, ..Rede::default() });
        Ok(())
    })
);
comando!(
    /// Substitui a rede inteira (parâmetros e trechos; trechos e terminais com id 0 ganham id).
    HvacAlterarRede, "hvac_alterar_rede", Painel, {
        /// A rede.
        rede: Rede,
    }, |s, h| h.alterar(&format!("Alterar rede {}", s.rede.nome), |p| {
        let mut nova = s.rede;
        numerar(p, &mut nova);
        let id = nova.id;
        *rede_mut(p, id)? = nova;
        Ok(())
    })
);
comando!(
    /// Exclui uma rede.
    HvacExcluirRede, "hvac_excluir_rede", Painel, {
        /// Id.
        id: u64,
    }, |s, h| h.alterar("Excluir rede", |p| {
        rede_mut(p, s.id)?;
        p.redes.retain(|r| r.id != s.id);
        Ok(())
    })
);
comando!(
    /// Cria um trecho. Desenhado (com percurso) e sem pai, liga-se sozinho ao trecho que termina onde
    /// ele começa.
    HvacCriarTrecho, "hvac_criar_trecho", Painel, {
        /// Rede.
        rede: u64,
        /// Trecho de onde vem.
        #[ts(optional = nullable)]
        pai: Option<u64>,
        /// Percurso desenhado (m).
        #[ts(optional = nullable)]
        percurso: Option<Vec<Ponto>>,
    }, |s, h| h.alterar("Criar trecho", |p| {
        let id = p.novo_id();
        let r = rede_mut(p, s.rede)?;
        let percurso = s.percurso.unwrap_or_default();
        let pai = s.pai.or_else(|| percurso.first().and_then(|q| pai_pelo_desenho(r, *q)));
        let nome = (r.trechos.len() + 1).to_string();
        let altura_cm = r.trechos.iter().find(|t| Some(t.id) == pai).map_or(0.0, |t| t.altura_cm);
        r.trechos.push(Trecho { id, nome, pai, percurso, altura_cm, ..Trecho::default() });
        Ok(())
    })
);
comando!(
    /// Substitui um trecho (terminais com id 0 ganham id).
    HvacAlterarTrecho, "hvac_alterar_trecho", Painel, {
        /// Rede.
        rede: u64,
        /// O trecho.
        trecho: Trecho,
    }, |s, h| h.alterar(&format!("Alterar trecho {}", s.trecho.nome), |p| {
        let mut t = s.trecho;
        for term in &mut t.terminais {
            if term.id == 0 {
                term.id = p.novo_id();
            }
        }
        let id = t.id;
        *trecho_mut(rede_mut(p, s.rede)?, id)? = t;
        Ok(())
    })
);
comando!(
    /// Exclui um trecho; os que saíam dele passam a sair do pai dele.
    HvacExcluirTrecho, "hvac_excluir_trecho", Painel, {
        /// Rede.
        rede: u64,
        /// Trecho.
        id: u64,
    }, |s, h| h.alterar("Excluir trecho", |p| {
        let r = rede_mut(p, s.rede)?;
        let pai = trecho_mut(r, s.id)?.pai;
        r.trechos.retain(|t| t.id != s.id);
        for t in r.trechos.iter_mut().filter(|t| t.pai == Some(s.id)) {
            t.pai = pai;
        }
        Ok(())
    })
);
comando!(
    /// Põe um difusor, grelha ou veneziana na ponta do trecho.
    HvacAdicionarTerminal, "hvac_adicionar_terminal", Painel, {
        /// Rede.
        rede: u64,
        /// Trecho.
        trecho: u64,
        /// O terminal (o id mandado é ignorado).
        terminal: Terminal,
    }, |s, h| h.alterar("Adicionar terminal", |p| {
        let id = p.novo_id();
        trecho_mut(rede_mut(p, s.rede)?, s.trecho)?.terminais.push(Terminal { id, ..s.terminal });
        Ok(())
    })
);
comando!(
    /// Tira um terminal.
    HvacExcluirTerminal, "hvac_excluir_terminal", Painel, {
        /// Rede.
        rede: u64,
        /// Trecho.
        trecho: u64,
        /// Terminal.
        id: u64,
    }, |s, h| h.alterar("Tirar terminal", |p| {
        trecho_mut(rede_mut(p, s.rede)?, s.trecho)?.terminais.retain(|t| t.id != s.id);
        Ok(())
    })
);
comando!(
    /// Fixa o equipamento do ambiente (`None` = volta à sugestão automática).
    HvacEscolherEquipamento, "hvac_escolher_equipamento", Painel, {
        /// Ambiente.
        id: u64,
        /// Modelo e quantidade.
        #[ts(optional = nullable)]
        escolha: Option<Escolha>,
    }, |s, h| h.alterar("Escolher equipamento", |p| {
        if let Some(e) = &s.escolha {
            if e.quantidade == 0 {
                return Err(invalido("quantidade", "Quantidade de unidades maior que zero"));
            }
        }
        amb_mut(p, s.id)?.equipamento = s.escolha;
        Ok(())
    })
);
comando!(
    /// Linha frigorígena e dreno do ambiente.
    HvacDefinirFrigorigena, "hvac_definir_frigorigena", Painel, {
        /// Ambiente.
        id: u64,
        /// Os dados.
        linha: LinhaFrigorigena,
    }, |s, h| h.alterar("Alterar linha frigorígena", |p| {
        amb_mut(p, s.id)?.frigorigena = s.linha;
        Ok(())
    })
);
/// Uma construção das Tabelas 20 e 21 do ASHRAE, para a escolha na tela.
#[derive(Debug, Clone, serde::Serialize, ts_rs::TS)]
pub struct ConstrucaoRts {
    /// Número na tabela.
    pub numero: u8,
    /// Descrição (de fora para dentro).
    pub descricao: String,
    /// U (W/m²·K).
    pub u_w_m2k: f64,
    /// Massa (kg/m²).
    pub massa_kg_m2: f64,
}

/// As séries do RTS em uso e as construções para escolher.
#[derive(Debug, Clone, serde::Serialize, ts_rs::TS)]
pub struct SeriesRts {
    /// RTS não solar em uso.
    pub rts_nao_solar: Vec<f64>,
    /// RTS solar em uso.
    pub rts_solar: Vec<f64>,
    /// CTS da parede em uso.
    pub cts_parede: Vec<f64>,
    /// CTS da cobertura em uso.
    pub cts_cobertura: Vec<f64>,
    /// Parede e cobertura em uso (números das tabelas).
    pub parede: u8,
    /// Cobertura em uso.
    pub cobertura: u8,
    /// Paredes da Tabela 20.
    pub paredes: Vec<ConstrucaoRts>,
    /// Coberturas da Tabela 21.
    pub coberturas: Vec<ConstrucaoRts>,
}

fn lista_construcoes(l: &[hvac_model::rts_ashrae::Construcao]) -> Vec<ConstrucaoRts> {
    l.iter()
        .enumerate()
        .map(|(i, c)| ConstrucaoRts {
            numero: i as u8 + 1,
            descricao: c.0.to_string(),
            u_w_m2k: c.1,
            massa_kg_m2: c.2,
        })
        .collect()
}

comando!(
    /// As séries do RTS em uso no projeto e as construções das tabelas do ASHRAE.
    HvacSeriesRts, "hvac_series_rts", SeriesRts, {}, |s, h| {
        let r = h.projeto().rts;
        let (parede, cobertura) = r.construcoes();
        Ok(SeriesRts {
            rts_nao_solar: r.rts_nao_solar_efetiva(),
            rts_solar: r.rts_solar_efetiva(),
            cts_parede: r.cts_parede_efetiva(),
            cts_cobertura: r.cts_cobertura_efetiva(),
            parede,
            cobertura,
            paredes: lista_construcoes(&hvac_model::rts_ashrae::PAREDES),
            coberturas: lista_construcoes(&hvac_model::rts_ashrae::COBERTURAS),
        })
    }
);
comando!(
    /// Método de carga térmica (Carrier ou RTS) e os parâmetros do RTS.
    HvacDefinirMetodo, "hvac_definir_metodo", Painel, {
        /// Método.
        metodo: MetodoCarga,
        /// Parâmetros do RTS (guardados mesmo com o Carrier escolhido).
        rts: ParametrosRts,
    }, |s, h| h.alterar("Alterar método de carga", |p| {
        p.metodo = s.metodo;
        p.rts = s.rts;
        Ok(())
    })
);

/// Uma folha desenhada, para a prévia.
#[derive(Debug, Clone, Serialize, TS)]
pub struct FolhaDesenhada {
    /// O SVG da folha (tamanho do papel em mm).
    pub svg: String,
    /// Avisos do desenho.
    pub alertas: Vec<String>,
    /// Largura do papel (mm).
    pub largura_mm: f64,
    /// Altura do papel (mm).
    pub altura_mm: f64,
}

comando!(
    /// Formato, escala, carimbo, camadas e notas das folhas.
    HvacDefinirFolhas, "hvac_definir_folhas", Painel, {
        /// A configuração.
        config: ConfigFolhas,
    }, |s, h| h.alterar("Alterar folhas", |p| {
        p.folhas = s.config;
        Ok(())
    })
);
comando!(
    /// Desenha a folha (1 = planta de climatização, 2 = detalhes) para a prévia.
    HvacFolha, "hvac_folha", FolhaDesenhada, {
        /// Número da folha.
        numero: u32,
    }, |s, h| {
        let p = h.projeto();
        let r = hvac_calc::calcular(&p, &h.cadastro());
        let d = hvac_drawing::folha(&p, &r, s.numero);
        Ok(FolhaDesenhada { svg: hvac_drawing::svg(&d, &p.folhas), alertas: d.alertas.clone(), largura_mm: d.largura, altura_mm: d.altura })
    }
);
comando!(
    /// Grava a folha em DXF (AutoCAD) ou SVG, pela extensão do caminho.
    HvacExportarFolha, "hvac_exportar_folha", String, {
        /// Número da folha.
        numero: u32,
        /// Caminho (.dxf ou .svg).
        caminho: String,
    }, |s, h| {
        let p = h.projeto();
        let r = hvac_calc::calcular(&p, &h.cadastro());
        let d = hvac_drawing::folha(&p, &r, s.numero);
        let texto = if s.caminho.to_lowercase().ends_with(".svg") { hvac_drawing::svg(&d, &p.folhas) } else { hvac_drawing::dxf(&d, &p.folhas) };
        std::fs::write(&s.caminho, texto).map_err(|e| Erro::Io(e.to_string()))?;
        Ok(s.caminho)
    }
);

/// O resumo de um IFC antes de importar (para escolher o pavimento).
#[derive(Debug, Clone, Serialize, TS)]
pub struct ResumoIfc {
    /// Pavimentos.
    pub pavimentos: Vec<String>,
    /// Espaços por pavimento (mesma ordem).
    pub espacos: Vec<u32>,
    /// Avisos da leitura.
    pub alertas: Vec<String>,
}

fn ler_ifc(caminho: &str) -> Resultado<hvac_io_ifc::ModeloIfc> {
    let texto = std::fs::read(caminho).map_err(|e| Erro::Io(e.to_string()))?;
    hvac_io_ifc::ler(&String::from_utf8_lossy(&texto)).map_err(|e| Erro::Regra(e.to_string()))
}

comando!(
    /// Lê o IFC e diz quais pavimentos e quantos espaços ele tem.
    HvacLerIfc, "hvac_ler_ifc", ResumoIfc, {
        /// Caminho do IFC.
        caminho: String,
    }, |s, h| {
        let m = ler_ifc(&s.caminho)?;
        let mut pavimentos = m.pavimentos.clone();
        if m.espacos.iter().any(|e| e.pavimento.is_empty()) {
            pavimentos.push(String::new());
        }
        let espacos = pavimentos.iter().map(|p| m.espacos.iter().filter(|e| &e.pavimento == p).count() as u32).collect();
        Ok(ResumoIfc { pavimentos, espacos, alertas: m.alertas })
    }
);
comando!(
    /// Importa os espaços de um pavimento do IFC como ambientes (com as paredes externas sugeridas)
    /// e as paredes como planta de fundo.
    HvacImportarIfc, "hvac_importar_ifc", Painel, {
        /// Caminho do IFC.
        caminho: String,
        /// Pavimento ("" = os espaços sem pavimento).
        pavimento: String,
    }, |s, h| {
        let m = ler_ifc(&s.caminho)?;
        let espacos: Vec<hvac_io_ifc::EspacoIfc> = m.espacos.into_iter().filter(|e| e.pavimento == s.pavimento).collect();
        if espacos.is_empty() {
            return Err(Erro::Regra("Nenhum espaço nesse pavimento".into()));
        }
        let externas = hvac_io_ifc::sugerir_externas(&espacos, 0.6);
        let linhas: Vec<[f64; 4]> = m.paredes.into_iter().filter(|(_, p)| *p == s.pavimento).map(|(l, _)| l).collect();
        let arquivo = std::path::Path::new(&s.caminho).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        h.alterar(&format!("Importar IFC ({} espaços)", espacos.len()), |p| {
            for (e, ext) in espacos.into_iter().zip(externas) {
                let id = p.novo_id();
                let mut a = hvac_model::Ambiente { id, nome: e.nome.clone(), tipo_uso: hvac_norms::tipo_pelo_nome(&e.nome).into(), contorno: e.contorno, pe_direito_m: if e.altura_m > 0.5 { e.altura_m } else { 2.8 }, ..hvac_model::Ambiente::default() };
                a.classificacao.observacao = format!("Importado do IFC (espaço {}); paredes externas sugeridas, confira", e.numero);
                a.ajustar_paredes();
                for (w, x) in a.paredes.iter_mut().zip(ext) {
                    w.tipo = if x { hvac_model::TipoParede::Externa } else { hvac_model::TipoParede::Interna };
                }
                p.ambientes.push(a);
            }
            if !linhas.is_empty() {
                let n = linhas.len();
                p.planta = Some(hvac_model::Planta { arquivo, linhas, camadas: vec!["IFC-PAREDE".into(); n], camadas_ocultas: Vec::new(), fator_para_metro: 1.0 });
            }
            Ok(())
        })
    }
);
