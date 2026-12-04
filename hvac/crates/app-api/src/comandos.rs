//! Os comandos `hvac_*` que as telas chamam. Cada um é uma struct (os campos são a entrada) e uma
//! linha de código que chama o [`Hvac`]; a regra fica no `Hvac`, nos motores e na validação.
//!
//! Comando novo: declare com [`comando!`], registre em [`ModuloHvac::comandos`] e rode
//! `ENG_GERAR_TIPOS=1 cargo test -p hvac-app-api tipos_das_telas_em_dia` para as telas verem.

use crate::validacao::invalido;
use crate::{Hvac, Painel, VERSAO};
use eng_plataforma::comando::{Modulo, Registro};
use eng_plataforma::erro::{Erro, Resultado};
use hvac_model::{
    Abertura, Ambiente, Cadastro, CategoriaUso, Clima, DadosObra, FatoresVidro, ItemCadastro,
    Materiais, Parede, Planta, Ponto,
};
use hvac_norms::Biblioteca;
use serde_json::Value;
use std::path::Path;
use std::sync::LazyLock;

/// O módulo no registro de comandos.
pub struct ModuloHvac;

/// Todos os comandos do Eng HVAC.
pub fn registro() -> &'static Registro<Hvac> {
    static R: LazyLock<Registro<Hvac>> = LazyLock::new(|| {
        let mut r = Registro::novo();
        r.modulo::<ModuloHvac>();
        r
    });
    &R
}

impl Hvac {
    /// Executa um comando pelo nome (o que o comando Tauri `chamar` faz).
    pub async fn chamar(&self, cmd: &str, args: Value) -> Resultado<Value> {
        let args = if args.is_null() {
            serde_json::json!({})
        } else {
            args
        };
        match registro().chamar(self, cmd, args) {
            Some(f) => f.await,
            None => Err(Erro::ComandoDesconhecido(cmd.into())),
        }
    }
}

impl Modulo<Hvac> for ModuloHvac {
    const NOME: &'static str = "hvac";
    fn comandos(r: &mut Registro<Hvac>) {
        r.registrar::<HvacVersao>(Self::NOME)
            .registrar::<HvacPainel>(Self::NOME)
            .registrar::<HvacNovo>(Self::NOME)
            .registrar::<HvacAbrir>(Self::NOME)
            .registrar::<HvacSalvar>(Self::NOME)
            .registrar::<HvacImportarPlanilha>(Self::NOME)
            .registrar::<HvacDesfazer>(Self::NOME)
            .registrar::<HvacRefazer>(Self::NOME)
            .registrar::<HvacDefinirObra>(Self::NOME)
            .registrar::<HvacDefinirClima>(Self::NOME)
            .registrar::<HvacDefinirMateriais>(Self::NOME)
            .registrar::<HvacDefinirOpcoes>(Self::NOME)
            .registrar::<HvacSalvarCategoria>(Self::NOME)
            .registrar::<HvacExcluirCategoria>(Self::NOME)
            .registrar::<HvacRestaurarCategorias>(Self::NOME)
            .registrar::<HvacCriarAmbiente>(Self::NOME)
            .registrar::<HvacAlterarAmbiente>(Self::NOME)
            .registrar::<HvacExcluirAmbiente>(Self::NOME)
            .registrar::<HvacDuplicarAmbiente>(Self::NOME)
            .registrar::<HvacDefinirContorno>(Self::NOME)
            .registrar::<HvacDefinirParede>(Self::NOME)
            .registrar::<HvacAdicionarAbertura>(Self::NOME)
            .registrar::<HvacExcluirAbertura>(Self::NOME)
            .registrar::<HvacImportarDxf>(Self::NOME)
            .registrar::<HvacRemoverPlanta>(Self::NOME)
            .registrar::<HvacEscalarPlanta>(Self::NOME)
            .registrar::<HvacCamadasOcultas>(Self::NOME)
            .registrar::<HvacPlanta>(Self::NOME)
            .registrar::<HvacMemorial>(Self::NOME)
            .registrar::<HvacCarta>(Self::NOME)
            .registrar::<HvacDefinirMemorial>(Self::NOME)
            .registrar::<HvacExportarMemorial>(Self::NOME)
            .registrar::<HvacExportarCsv>(Self::NOME)
            .registrar::<HvacNormas>(Self::NOME)
            .registrar::<HvacCadastro>(Self::NOME)
            .registrar::<HvacSalvarItem>(Self::NOME)
            .registrar::<HvacExcluirItem>(Self::NOME);
        crate::comandos_redes::registrar(r, Self::NOME);
        crate::comandos_sim::registrar(r, Self::NOME);
        crate::comandos_especiais::registrar(r, Self::NOME);
        crate::comandos_centrais::registrar(r, Self::NOME);
        crate::comandos_local::registrar(r, Self::NOME);
        crate::comandos_detalhes::registrar(r, Self::NOME);
        crate::comandos_catalogo::registrar(r, Self::NOME);
    }
}

/// O ambiente com o id, para alterar (erro claro quando não existe).
pub(crate) fn amb_mut(p: &mut hvac_model::Projeto, id: u64) -> Resultado<&mut Ambiente> {
    p.ambiente_mut(id)
        .ok_or_else(|| Erro::NaoEncontrado("ambiente".into()))
}

comando!(
    /// A versão do programa.
    HvacVersao, "hvac_versao", String, {}, |s, h| Ok(VERSAO.to_string())
);
comando!(
    /// O estado atual (projeto, resultado, desfazer).
    HvacPainel, "hvac_painel", Painel, {}, |s, h| Ok(h.painel())
);
comando!(
    /// Começa um projeto novo.
    HvacNovo, "hvac_novo", Painel, {}, |s, h| Ok(h.novo_projeto())
);
comando!(
    /// Abre um projeto `.enghvac`.
    HvacAbrir, "hvac_abrir", Painel, {
        /// Caminho do arquivo.
        caminho: String,
    }, |s, h| h.abrir(Path::new(&s.caminho))
);
comando!(
    /// Salva o projeto (sem caminho = no arquivo atual).
    HvacSalvar, "hvac_salvar", Painel, {
        /// Caminho do arquivo ("Salvar como").
        #[ts(optional = nullable)]
        caminho: Option<String>,
    }, |s, h| h.salvar(s.caminho.as_deref().map(Path::new))
);
comando!(
    /// Importa a planilha de carga térmica antiga (.xls ou .xlsx) como projeto novo.
    HvacImportarPlanilha, "hvac_importar_planilha", Painel, {
        /// Caminho da planilha.
        caminho: String,
    }, |s, h| h.importar_planilha(Path::new(&s.caminho))
);
comando!(
    /// Desfaz a última alteração.
    HvacDesfazer, "hvac_desfazer", Painel, {}, |s, h| h.desfazer()
);
comando!(
    /// Refaz o que foi desfeito.
    HvacRefazer, "hvac_refazer", Painel, {}, |s, h| h.refazer()
);
comando!(
    /// Dados da obra e do responsável técnico.
    HvacDefinirObra, "hvac_definir_obra", Painel, {
        /// Os dados.
        obra: DadosObra,
    }, |s, h| h.alterar("Alterar dados da obra", |p| { p.obra = s.obra; Ok(()) })
);
comando!(
    /// Condições de projeto.
    HvacDefinirClima, "hvac_definir_clima", Painel, {
        /// As condições.
        clima: Clima,
    }, |s, h| h.alterar("Alterar condições de projeto", |p| { p.clima = s.clima; Ok(()) })
);
comando!(
    /// Transmitâncias e fatores do vidro.
    HvacDefinirMateriais, "hvac_definir_materiais", Painel, {
        /// Transmitâncias padrão.
        materiais: Materiais,
        /// Fatores do vidro.
        vidro: FatoresVidro,
    }, |s, h| h.alterar("Alterar materiais", |p| { p.materiais = s.materiais; p.vidro = s.vidro; Ok(()) })
);
comando!(
    /// Norte, nível de ar externo e perfil normativo.
    HvacDefinirOpcoes, "hvac_definir_opcoes", Painel, {
        /// Ângulo do norte (graus a partir do +Y da planta, sentido horário).
        norte_graus: f64,
        /// Nível de ar externo da NBR 16401-3 (1 a 3).
        nivel_ar_externo: u8,
        /// Perfil normativo.
        perfil_normativo: String,
    }, |s, h| h.alterar("Alterar opções do projeto", |p| {
        p.norte_graus = s.norte_graus;
        p.nivel_ar_externo = s.nivel_ar_externo;
        p.perfil_normativo = s.perfil_normativo;
        Ok(())
    })
);
comando!(
    /// Cria ou altera uma regra por tipo de uso (pelo id).
    HvacSalvarCategoria, "hvac_salvar_categoria", Painel, {
        /// A regra.
        categoria: CategoriaUso,
    }, |s, h| h.alterar(&format!("Alterar regra {}", s.categoria.nome), |p| {
        match p.categorias.iter_mut().find(|c| c.id == s.categoria.id) {
            Some(c) => *c = s.categoria,
            None => p.categorias.push(s.categoria),
        }
        Ok(())
    })
);
comando!(
    /// Exclui uma regra (só se nenhum ambiente usa).
    HvacExcluirCategoria, "hvac_excluir_categoria", Painel, {
        /// Id da regra.
        id: String,
    }, |s, h| h.alterar("Excluir regra", |p| {
        if let Some(a) = p.ambientes.iter().find(|a| a.tipo_uso == s.id) {
            return Err(Erro::Regra(format!("A regra é usada por \"{}\"; troque o tipo de uso dele antes", a.nome)));
        }
        p.categorias.retain(|c| c.id != s.id);
        Ok(())
    })
);
comando!(
    /// Volta as regras de fábrica (as criadas pelo usuário ficam).
    HvacRestaurarCategorias, "hvac_restaurar_categorias", Painel, {}, |s, h| h.alterar("Restaurar regras de fábrica", |p| {
        let fabrica = hvac_norms::categorias_padrao();
        p.categorias.retain(|c| !fabrica.iter().any(|f| f.id == c.id));
        let proprias = std::mem::replace(&mut p.categorias, fabrica);
        p.categorias.extend(proprias);
        Ok(())
    })
);
comando!(
    /// Cria um ambiente (com contorno desenhado ou vazio, para áreas manuais).
    HvacCriarAmbiente, "hvac_criar_ambiente", Painel, {
        /// Nome.
        nome: String,
        /// Contorno em metros (vazio = áreas manuais).
        #[ts(optional = nullable)]
        contorno: Option<Vec<Ponto>>,
        /// Tipo de uso (id da regra); vazio = o primeiro da lista.
        #[ts(optional = nullable)]
        tipo_uso: Option<String>,
    }, |s, h| h.alterar(&format!("Criar {}", s.nome), |p| criar_ambiente(p, s))
);

/// Tipo de uso de um ambiente novo sem tipo escolhido: o do último ambiente criado (quem desenha
/// várias salas seguidas costuma desenhar salas do mesmo uso); no primeiro, o escritório de média
/// densidade, o caso mais comum; sem ele na lista, o primeiro tipo.
fn tipo_padrao(p: &hvac_model::Projeto) -> String {
    let existe = |id: &str| p.categorias.iter().any(|c| c.id == id);
    p.ambientes
        .last()
        .map(|a| a.tipo_uso.clone())
        .filter(|t| existe(t))
        .or_else(|| existe("escritorio").then(|| "escritorio".to_string()))
        .or_else(|| p.categorias.first().map(|c| c.id.clone()))
        .unwrap_or_default()
}

/// Cria o ambiente com as sugestões da regra de uso (iluminação e ocupação pela área).
fn criar_ambiente(p: &mut hvac_model::Projeto, s: HvacCriarAmbiente) -> Resultado<()> {
    let id = p.novo_id();
    let tipo = s
        .tipo_uso
        .filter(|t| !t.is_empty())
        .unwrap_or_else(|| tipo_padrao(p));
    let mut a = Ambiente {
        id,
        nome: s.nome.trim().to_string(),
        tipo_uso: tipo,
        contorno: s.contorno.unwrap_or_default(),
        ..Ambiente::default()
    };
    a.ajustar_paredes();
    if let Some(c) = p.categoria(&a.tipo_uso) {
        if c.iluminacao_w_m2 > 0.0 {
            a.iluminacao.w_m2 = c.iluminacao_w_m2;
        }
        let area = hvac_geom::area(&a.contorno);
        if c.m2_por_pessoa > 0.0 && area > 0.0 {
            a.pessoas.quantidade = (area / c.m2_por_pessoa).ceil();
        }
    }
    p.ambientes.push(a);
    Ok(())
}

comando!(
    /// Substitui o ambiente inteiro (a grade e o painel de propriedades mandam o ambiente editado).
    HvacAlterarAmbiente, "hvac_alterar_ambiente", Painel, {
        /// O ambiente, com o id de um que já existe.
        ambiente: Ambiente,
    }, |s, h| h.alterar(&format!("Alterar {}", s.ambiente.nome), |p| {
        let mut novo = s.ambiente;
        novo.ajustar_paredes();
        let id = novo.id;
        *amb_mut(p, id)? = novo;
        Ok(())
    })
);
comando!(
    /// Exclui um ambiente.
    HvacExcluirAmbiente, "hvac_excluir_ambiente", Painel, {
        /// Id.
        id: u64,
    }, |s, h| h.alterar("Excluir ambiente", |p| {
        amb_mut(p, s.id)?;
        p.ambientes.retain(|a| a.id != s.id);
        Ok(())
    })
);
comando!(
    /// Duplica um ambiente (para salas iguais).
    HvacDuplicarAmbiente, "hvac_duplicar_ambiente", Painel, {
        /// Id do original.
        id: u64,
    }, |s, h| h.alterar("Duplicar ambiente", |p| {
        let mut c = p.ambiente(s.id).cloned().ok_or_else(|| Erro::NaoEncontrado("ambiente".into()))?;
        c.id = p.novo_id();
        c.nome = format!("{} (cópia)", c.nome);
        for ab in &mut c.aberturas {
            ab.id = p.novo_id();
        }
        p.ambientes.push(c);
        Ok(())
    })
);
comando!(
    /// Troca o contorno (desenhar ou editar cantos). Aberturas de paredes que sumiram saem junto.
    HvacDefinirContorno, "hvac_definir_contorno", Painel, {
        /// Id do ambiente.
        id: u64,
        /// Cantos em metros.
        contorno: Vec<Ponto>,
    }, |s, h| h.alterar("Desenhar contorno", |p| {
        let a = amb_mut(p, s.id)?;
        a.contorno = s.contorno;
        a.ajustar_paredes();
        Ok(())
    })
);
comando!(
    /// Define o tipo e o U de uma parede.
    HvacDefinirParede, "hvac_definir_parede", Painel, {
        /// Id do ambiente.
        id: u64,
        /// Índice da parede.
        indice: u32,
        /// A parede.
        parede: Parede,
    }, |s, h| h.alterar("Alterar parede", |p| {
        let a = amb_mut(p, s.id)?;
        let w = a.paredes.get_mut(s.indice as usize).ok_or_else(|| invalido("indice", "Parede inexistente"))?;
        *w = s.parede;
        Ok(())
    })
);
comando!(
    /// Desenha uma janela ou porta sobre uma parede (o id é dado aqui).
    HvacAdicionarAbertura, "hvac_adicionar_abertura", Painel, {
        /// Id do ambiente.
        id: u64,
        /// A abertura (o id mandado é ignorado).
        abertura: Abertura,
    }, |s, h| h.alterar("Desenhar abertura", |p| {
        let novo = p.novo_id();
        let a = amb_mut(p, s.id)?;
        a.aberturas.push(Abertura { id: novo, ..s.abertura });
        Ok(())
    })
);
comando!(
    /// Apaga uma abertura.
    HvacExcluirAbertura, "hvac_excluir_abertura", Painel, {
        /// Id do ambiente.
        id: u64,
        /// Id da abertura.
        abertura: u64,
    }, |s, h| h.alterar("Apagar abertura", |p| {
        amb_mut(p, s.id)?.aberturas.retain(|a| a.id != s.abertura);
        Ok(())
    })
);
comando!(
    /// Importa a planta de fundo (DXF em texto).
    HvacImportarDxf, "hvac_importar_dxf", Painel, {
        /// Caminho do DXF.
        caminho: String,
    }, |s, h| {
        let texto = ler_texto(Path::new(&s.caminho))?;
        let lida = hvac_io_dxf::ler(&texto).map_err(|e| Erro::Regra(e.to_string()))?;
        let mut planta = Planta::from(lida);
        planta.arquivo = Path::new(&s.caminho).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        h.alterar("Importar planta", |p| { p.planta = Some(planta); Ok(()) })
    }
);

/// Lê um arquivo de texto aceitando UTF-8 ou Latin-1 (DXF antigos do AutoCAD vêm em ANSI).
pub(crate) fn ler_texto(caminho: &Path) -> Resultado<String> {
    let bytes = std::fs::read(caminho).map_err(|e| Erro::Io(e.to_string()))?;
    Ok(String::from_utf8(bytes)
        .unwrap_or_else(|e| e.into_bytes().iter().map(|&b| b as char).collect()))
}

comando!(
    /// Corrige a escala da planta: multiplica as linhas pelo fator (unidade certa ÷ unidade lida, ou
    /// distância real ÷ distância medida). Com `desenho`, também o que foi desenhado sobre ela.
    HvacEscalarPlanta, "hvac_escalar_planta", Painel, {
        /// Fator (maior que zero).
        fator: f64,
        /// Escalar também ambientes, aberturas, dutos e linhas frigorígenas.
        desenho: bool,
    }, |s, h| {
        if !(s.fator.is_finite() && s.fator > 0.0) {
            return Err(Erro::validacao("fator", "A escala tem de ser um número maior que zero"));
        }
        h.alterar("Corrigir a escala da planta", |p| {
            if p.planta.is_none() && !s.desenho {
                return Err(Erro::Regra("Não há planta importada para escalar".into()));
            }
            p.escalar_planta(s.fator, s.desenho);
            Ok(())
        })
    }
);
comando!(
    /// Tira a planta de fundo.
    HvacRemoverPlanta, "hvac_remover_planta", Painel, {}, |s, h| h.alterar("Remover planta", |p| { p.planta = None; Ok(()) })
);
comando!(
    /// Esconde camadas da planta.
    HvacCamadasOcultas, "hvac_camadas_ocultas", Painel, {
        /// Camadas escondidas.
        camadas: Vec<String>,
    }, |s, h| h.alterar("Esconder camadas", |p| {
        if let Some(pl) = &mut p.planta {
            pl.camadas_ocultas = s.camadas;
        }
        Ok(())
    })
);
comando!(
    /// A planta de fundo com as linhas.
    HvacPlanta, "hvac_planta", Option<Planta>, {}, |s, h| Ok(h.planta())
);
comando!(
    /// O memorial de cálculo em HTML.
    HvacMemorial, "hvac_memorial", String, {}, |s, h| {
        let p = h.projeto();
        Ok(hvac_report::memorial(&p, &hvac_calc::calcular(&p, &h.cadastro())))
    }
);
comando!(
    /// Tema e cor de destaque do memorial.
    HvacDefinirMemorial, "hvac_definir_memorial", Painel, {
        /// A configuração.
        config: hvac_model::ConfigMemorial,
    }, |s, h| h.alterar("Alterar o visual do memorial", |p| {
        p.memorial = s.config;
        Ok(())
    })
);
comando!(
    /// A carta psicrométrica do projeto em SVG (externo, interno, mistura, insuflamento).
    HvacCarta, "hvac_carta", String, {}, |s, h| {
        let p = h.projeto();
        Ok(hvac_report::carta_psicrometrica(&p, &hvac_calc::calcular(&p, &h.cadastro())))
    }
);
comando!(
    /// Grava o memorial em HTML (para abrir no navegador e imprimir em PDF).
    HvacExportarMemorial, "hvac_exportar_memorial", String, {
        /// Caminho do arquivo.
        caminho: String,
    }, |s, h| {
        let p = h.projeto();
        std::fs::write(&s.caminho, hvac_report::memorial(&p, &hvac_calc::calcular(&p, &h.cadastro()))).map_err(|e| Erro::Io(e.to_string()))?;
        Ok(s.caminho)
    }
);
comando!(
    /// Grava o resumo por ambiente em CSV.
    HvacExportarCsv, "hvac_exportar_csv", String, {
        /// Caminho do arquivo.
        caminho: String,
    }, |s, h| {
        let p = h.projeto();
        // BOM para o Excel reconhecer o UTF-8 dos acentos
        let csv = format!("\u{feff}{}", hvac_report::resumo_csv(&p, &hvac_calc::calcular(&p, &h.cadastro())));
        std::fs::write(&s.caminho, csv).map_err(|e| Erro::Io(e.to_string()))?;
        Ok(s.caminho)
    }
);
comando!(
    /// A biblioteca normativa de fábrica (quadro de normas e regras).
    HvacNormas, "hvac_normas", Biblioteca, {}, |s, h| Ok(hvac_norms::biblioteca().clone())
);
comando!(
    /// O cadastro de equipamentos e terminais do usuário.
    HvacCadastro, "hvac_cadastro", Cadastro, {}, |s, h| Ok(h.cadastro())
);
comando!(
    /// Cria (id 0) ou altera um item do cadastro.
    HvacSalvarItem, "hvac_salvar_item", Cadastro, {
        /// O item.
        item: ItemCadastro,
    }, |s, h| h.alterar_cadastro(|c| {
        if s.item.modelo.trim().is_empty() {
            return Err(invalido("modelo", "Informe o modelo"));
        }
        let mut item = s.item;
        if item.id == 0 {
            c.proximo_id = c.proximo_id.max(1);
            item.id = c.proximo_id;
            c.proximo_id += 1;
            c.itens.push(item);
        } else {
            let id = item.id;
            *c.itens.iter_mut().find(|i| i.id == id).ok_or_else(|| Erro::NaoEncontrado("item".into()))? = item;
        }
        Ok(())
    })
);
comando!(
    /// Exclui um item do cadastro.
    HvacExcluirItem, "hvac_excluir_item", Cadastro, {
        /// Id.
        id: u64,
    }, |s, h| h.alterar_cadastro(|c| { c.itens.retain(|i| i.id != s.id); Ok(()) })
);

#[cfg(test)]
mod testes {
    use super::*;

    /// O arquivo de tipos das telas tem de bater com os comandos. Para regravar:
    /// `ENG_GERAR_TIPOS=1 cargo test -p hvac-app-api tipos_das_telas_em_dia`.
    #[test]
    fn tipos_das_telas_em_dia() {
        let caminho = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../app/src/hvac/gerado/api.ts"
        );
        let novo = registro().gerar_typescript().replace(
            "// Gerado de `eng-core` (comandos tipados, ADR 0022). NÃO EDITE À MÃO:\n// ENG_GERAR_TIPOS=1 cargo test -p eng-core tipos_das_telas_em_dia",
            "// Gerado de `hvac-app-api` (comandos tipados, ADR 0022). NÃO EDITE À MÃO:\n// ENG_GERAR_TIPOS=1 cargo test -p hvac-app-api tipos_das_telas_em_dia",
        );
        if std::env::var("ENG_GERAR_TIPOS").is_ok() {
            std::fs::create_dir_all(Path::new(caminho).parent().unwrap()).unwrap();
            std::fs::write(caminho, &novo).unwrap();
            return;
        }
        let atual = std::fs::read_to_string(caminho).unwrap_or_default();
        assert!(atual == novo, "gerado/api.ts do Eng HVAC desatualizado: rode ENG_GERAR_TIPOS=1 cargo test -p hvac-app-api tipos_das_telas_em_dia");
    }

    #[test]
    fn todo_comando_comeca_com_hvac() {
        assert!(registro().nomes().all(|n| n.starts_with("hvac_")));
    }
}
