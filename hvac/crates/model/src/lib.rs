//! Tipos do projeto do Eng HVAC: só dados, sem cálculo.
//!
//! Tudo o que o usuário digita ou desenha fica aqui e é gravado no arquivo `.enghvac`
//! (`hvac-store`). Os motores (`hvac-geom`, `hvac-loads`, `hvac-air`…) recebem estes tipos e
//! devolvem resultados novos; nunca guardam nada dentro deles. Assim o arquivo só tem o que o
//! usuário decidiu, e qualquer resultado pode ser refeito a qualquer hora.
//!
//! Convenções que valem para o crate inteiro:
//! - comprimentos em metro, áreas em m², temperaturas em °C, umidade relativa em %;
//! - cargas em kcal/h e vazões em m³/h (as telas convertem com `hvac-units`);
//! - perfis horários têm 24 valores na ordem do método Carrier da planilha de referência:
//!   **6 h, 7 h, … 24 h, 1 h, … 5 h** ([`HORAS`]).

mod ambiente;
mod cadastro;
mod central;
mod distribuicao;
mod escala;
mod especiais;
mod folhas;
mod projeto;
mod rede;
mod regras;
mod rts;
pub mod rts_ashrae;

pub use ambiente::*;
pub use cadastro::*;
pub use central::*;
pub use distribuicao::*;
pub use especiais::*;
pub use folhas::*;
pub use projeto::*;
pub use rede::*;
pub use regras::*;
pub use rts::*;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// As 24 horas na ordem em que todo perfil e todo resultado horário aparece (começa às 6 h).
pub const HORAS: [u8; 24] = [
    6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 1, 2, 3, 4, 5,
];

/// Um ponto da planta, em metros.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
pub struct Ponto {
    /// Coordenada horizontal (m).
    pub x: f64,
    /// Coordenada vertical (m).
    pub y: f64,
}

/// As oito direções de fachada (rumos), na ordem das tabelas Carrier da planilha.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Rumo {
    /// Sul.
    Sul,
    /// Sudeste.
    Sudeste,
    /// Leste.
    Leste,
    /// Nordeste.
    Nordeste,
    /// Norte.
    Norte,
    /// Noroeste.
    Noroeste,
    /// Oeste.
    Oeste,
    /// Sudoeste.
    Sudoeste,
}

impl Rumo {
    /// Todos os rumos, na ordem das tabelas.
    pub const TODOS: [Rumo; 8] = [
        Rumo::Sul,
        Rumo::Sudeste,
        Rumo::Leste,
        Rumo::Nordeste,
        Rumo::Norte,
        Rumo::Noroeste,
        Rumo::Oeste,
        Rumo::Sudoeste,
    ];

    /// Nome como aparece nas tabelas e no memorial ("SUL", "NORDESTE"…).
    pub fn nome(self) -> &'static str {
        match self {
            Rumo::Sul => "SUL",
            Rumo::Sudeste => "SUDESTE",
            Rumo::Leste => "LESTE",
            Rumo::Nordeste => "NORDESTE",
            Rumo::Norte => "NORTE",
            Rumo::Noroeste => "NOROESTE",
            Rumo::Oeste => "OESTE",
            Rumo::Sudoeste => "SUDOESTE",
        }
    }

    /// Sigla curta para a planta ("S", "NE"…).
    pub fn sigla(self) -> &'static str {
        match self {
            Rumo::Sul => "S",
            Rumo::Sudeste => "SE",
            Rumo::Leste => "L",
            Rumo::Nordeste => "NE",
            Rumo::Norte => "N",
            Rumo::Noroeste => "NO",
            Rumo::Oeste => "O",
            Rumo::Sudoeste => "SO",
        }
    }

    /// Azimute do centro do setor, em graus a partir do norte, no sentido horário.
    pub fn azimute(self) -> f64 {
        match self {
            Rumo::Norte => 0.0,
            Rumo::Nordeste => 45.0,
            Rumo::Leste => 90.0,
            Rumo::Sudeste => 135.0,
            Rumo::Sul => 180.0,
            Rumo::Sudoeste => 225.0,
            Rumo::Oeste => 270.0,
            Rumo::Noroeste => 315.0,
        }
    }

    /// O rumo cujo setor de 45° contém o azimute (graus a partir do norte, sentido horário).
    pub fn do_azimute(azimute: f64) -> Rumo {
        let a = azimute.rem_euclid(360.0);
        // cada setor vai de centro − 22,5° a centro + 22,5°
        let i = (((a + 22.5) / 45.0).floor() as usize) % 8;
        [
            Rumo::Norte,
            Rumo::Nordeste,
            Rumo::Leste,
            Rumo::Sudeste,
            Rumo::Sul,
            Rumo::Sudoeste,
            Rumo::Oeste,
            Rumo::Noroeste,
        ][i]
    }
}

/// Um perfil horário: 24 frações (0 a 1) na ordem de [`HORAS`].
pub type Perfil = Vec<f64>;

/// Perfil de ocupação da planilha de referência (comercial, 8 h às 19 h).
pub fn perfil_pessoas_padrao() -> Perfil {
    let mut p = vec![0.1; 24];
    p[1] = 0.3; // 7 h
    for v in p.iter_mut().take(14).skip(2) {
        *v = 1.0; // 8 h a 19 h
    }
    p[14] = 0.3; // 20 h
    p
}

/// Perfil de iluminação da planilha de referência.
pub fn perfil_iluminacao_padrao() -> Perfil {
    vec![
        0.1, 0.2, 0.3, 0.3, 0.3, 0.5, 1.0, 0.9, 0.8, 0.6, 0.3, 0.7, 0.8, 1.0, 1.0, 1.0, 1.0, 1.0,
        0.3, 0.3, 0.3, 0.3, 0.3, 0.3,
    ]
}

/// Perfil constante (equipamentos ligados o dia inteiro).
pub fn perfil_constante(v: f64) -> Perfil {
    vec![v; 24]
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Um projeto gravado pela 0.1.0 (sem método, folhas, simulação, escadas nem coifas) abre com
    /// os valores de fábrica no que falta.
    #[test]
    fn projeto_antigo_abre_com_os_campos_novos_de_fabrica() {
        let antigo = r#"{"versao_formato":1,"obra":{"obra":"Antiga"},"ambientes":[{"id":1,"nome":"Sala"}],"proximo_id":2}"#;
        let p: Projeto = serde_json::from_str(antigo).unwrap();
        assert_eq!(p.obra.obra, "Antiga");
        assert_eq!(p.metodo, MetodoCarga::Carrier);
        assert!(p.escadas.is_empty() && p.coifas.is_empty() && p.simulacao.ultima.is_empty());
        assert_eq!(p.folhas, ConfigFolhas::default());
        assert_eq!(p.ambientes[0].nome, "Sala");
    }

    #[test]
    fn rumo_do_azimute_cobre_os_setores() {
        assert_eq!(Rumo::do_azimute(0.0), Rumo::Norte);
        assert_eq!(Rumo::do_azimute(22.4), Rumo::Norte);
        assert_eq!(Rumo::do_azimute(22.6), Rumo::Nordeste);
        assert_eq!(Rumo::do_azimute(180.0), Rumo::Sul);
        assert_eq!(Rumo::do_azimute(-45.0), Rumo::Noroeste);
        assert_eq!(Rumo::do_azimute(359.0), Rumo::Norte);
        for r in Rumo::TODOS {
            assert_eq!(Rumo::do_azimute(r.azimute()), r);
        }
    }

    #[test]
    fn perfis_padrao_tem_24_horas() {
        assert_eq!(perfil_pessoas_padrao().len(), 24);
        assert_eq!(perfil_iluminacao_padrao().len(), 24);
        // 8 h a 19 h com ocupação total, como na planilha
        let p = perfil_pessoas_padrao();
        assert_eq!(p[2], 1.0);
        assert_eq!(p[13], 1.0);
        assert_eq!(p[14], 0.3);
    }
}
