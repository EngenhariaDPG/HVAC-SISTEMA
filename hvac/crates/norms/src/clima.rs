//! Dados climáticos de projeto das cidades da ABNT NBR 16401-1:2024 (Anexo A).
//!
//! Os números ficam em `hvac/dados/clima_nbr16401-1_2024.json` (Tabelas A.2 a A.6, extraídas da
//! norma), embutido no programa. A norma manda (5.1.1.3) adotar, para uma cidade não listada, a
//! listada de clima mais parecido; [`mais_proximas`] ordena pela distância e mostra a diferença
//! de altitude, para o engenheiro escolher. A fonte e a frequência adotadas vão para o memorial
//! (5.1.3).

use hvac_model::{Clima, LocalObra};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;
use ts_rs::TS;

const CLIMA_JSON: &str = include_str!("../../../dados/clima_nbr16401-1_2024.json");
/// Municípios do IBGE: nome, UF, latitude, longitude, altitude da sede (m) e fuso (h).
const MUNICIPIOS_JSON: &str = include_str!("../../../dados/municipios.json");

/// Um município: nome, UF, latitude, longitude, altitude da sede (m; `None` nos criados depois de
/// 2010, que o usuário digita) e fuso (h).
pub type Municipio = (String, String, f64, f64, Option<f64>, f64);

#[derive(Deserialize)]
struct ArquivoMunicipios {
    municipios: Vec<Municipio>,
}

/// Os 5 570 municípios, em ordem de UF e nome (lidos uma vez).
///
/// # Panics
/// Se o JSON embutido estiver quebrado (o teste [`testes::acha_juiz_de_fora`] pega antes).
pub fn municipios() -> &'static [Municipio] {
    static M: OnceLock<Vec<Municipio>> = OnceLock::new();
    M.get_or_init(|| {
        serde_json::from_str::<ArquivoMunicipios>(MUNICIPIOS_JSON)
            .expect("hvac/dados/municipios.json inválido")
            .municipios
    })
}

/// O local da obra para um município (nome sem diferença de maiúsculas).
pub fn local_do_municipio(nome: &str, uf: &str) -> Option<LocalObra> {
    let (n, u) = (nome.trim().to_lowercase(), uf.trim().to_uppercase());
    municipios()
        .iter()
        .find(|m| m.0.to_lowercase() == n && m.1 == u)
        .map(|m| LocalObra {
            municipio: m.0.clone(),
            uf: m.1.clone(),
            latitude: m.2,
            longitude: m.3,
            // sem altitude na base (município novo): a pressão padrão do nível do mar até o usuário digitar
            altitude_m: m.4.unwrap_or(0.0),
            fuso_h: m.5,
        })
}

/// Quantos km de distância "valem" 1 m de diferença de altitude na escolha da cidade parecida:
/// 1 000 m de desnível pesam como 200 km (a 16401-1, 5.1.1.3, manda considerar a altitude).
const KM_POR_METRO: f64 = 0.2;

/// A cidade da norma sugerida para a obra: a de menor distância somada ao peso do desnível.
pub fn cidade_sugerida(local: &LocalObra) -> usize {
    let nota = |c: &CidadeProxima| c.distancia_km + c.diferenca_altitude_m.abs() * KM_POR_METRO;
    mais_proximas(local.latitude, local.longitude, local.altitude_m, 10)
        .into_iter()
        .min_by(|a, b| nota(a).total_cmp(&nota(b)))
        .map_or(0, |c| c.indice)
}

/// Uma cidade do Anexo A.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
pub struct Cidade {
    /// Nome (com o aeroporto quando a cidade aparece mais de uma vez).
    pub nome: String,
    /// Estado.
    pub uf: String,
    /// Aeroporto da estação.
    pub local: String,
    /// Latitude (graus, negativa ao sul).
    pub latitude: f64,
    /// Longitude (graus, negativa a oeste).
    pub longitude: f64,
    /// Elevação (m).
    pub altitude_m: f64,
    /// Pressão atmosférica (kPa).
    pub pressao_kpa: f64,
    /// Fuso horário (h).
    pub fuso_h: f64,
    /// Mês mais frio.
    pub mes_frio: u32,
    /// Bulbo seco de inverno, 99,6 % e 99 % (°C).
    pub tbs_inverno: [f64; 2],
    /// Umidificação, 99,6 % e 99 %: ponto de orvalho (°C), umidade absoluta (g/kg), bulbo seco coincidente (°C).
    pub umidificacao: [[f64; 3]; 2],
    /// Mês mais quente.
    pub mes_quente: u32,
    /// Variação diária do bulbo seco no mês mais quente (°C).
    pub amplitude_c: f64,
    /// Bulbo seco máximo e bulbo úmido coincidente, 0,4 %, 1 % e 2 % (°C).
    pub tbs_tbuc: [[f64; 2]; 3],
    /// Bulbo úmido máximo e bulbo seco coincidente, 0,4 %, 1 % e 2 % (°C).
    pub tbu_tbsc: [[f64; 2]; 3],
    /// Umidade máxima, 0,4 %, 1 % e 2 %: ponto de orvalho (°C), umidade absoluta (g/kg), bulbo seco coincidente (°C).
    pub umidade: [[f64; 3]; 3],
    /// Observação do programa sobre o dado (ex.: erro de digitação corrigido).
    pub nota: String,
}

/// O arquivo inteiro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
pub struct DadosClima {
    /// De onde vieram os números.
    pub fonte: String,
    /// Fração da variação diária, hora 1 a 24 (Tabela A.8).
    pub fracao_amplitude: [f64; 24],
    /// As cidades.
    pub cidades: Vec<Cidade>,
}

/// Uma cidade e a distância até a obra.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
pub struct CidadeProxima {
    /// Índice em [`DadosClima::cidades`].
    pub indice: usize,
    /// Distância em linha reta (km).
    pub distancia_km: f64,
    /// Altitude da cidade menos a da obra (m).
    pub diferenca_altitude_m: f64,
}

/// Os dados do Anexo A (lidos uma vez).
///
/// # Panics
/// Se o JSON embutido estiver quebrado (o teste [`testes::le_as_cidades`] pega antes).
pub fn dados() -> &'static DadosClima {
    static D: OnceLock<DadosClima> = OnceLock::new();
    D.get_or_init(|| {
        serde_json::from_str(CLIMA_JSON).expect("hvac/dados/clima_nbr16401-1_2024.json inválido")
    })
}

/// As frequências de verão aceitas (%), na ordem das colunas das tabelas.
pub const FREQUENCIAS: [f64; 3] = [0.4, 1.0, 2.0];

/// Distância em linha reta entre dois pontos (km), pela fórmula de haversine.
fn distancia_km(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let (f1, f2) = (lat1.to_radians(), lat2.to_radians());
    let (df, dl) = ((lat2 - lat1).to_radians(), (lon2 - lon1).to_radians());
    let a = (df / 2.0).sin().powi(2) + f1.cos() * f2.cos() * (dl / 2.0).sin().powi(2);
    6371.0 * 2.0 * a.sqrt().asin()
}

/// As `n` cidades mais próximas da obra, da mais perto para a mais longe.
pub fn mais_proximas(
    latitude: f64,
    longitude: f64,
    altitude_m: f64,
    n: usize,
) -> Vec<CidadeProxima> {
    let mut v: Vec<CidadeProxima> = dados()
        .cidades
        .iter()
        .enumerate()
        .map(|(indice, c)| CidadeProxima {
            indice,
            distancia_km: distancia_km(latitude, longitude, c.latitude, c.longitude),
            diferenca_altitude_m: c.altitude_m - altitude_m,
        })
        .collect();
    v.sort_by(|a, b| a.distancia_km.total_cmp(&b.distancia_km));
    v.truncate(n);
    v
}

/// Aplica as condições de verão da cidade (frequência 0,4, 1 ou 2 %) ao clima do projeto:
/// bulbo seco máximo, umidade relativa pelo bulbo úmido coincidente na pressão do local e a
/// pressão. Devolve também o mês mais quente e a amplitude, para o RTS, e o local, para a
/// simulação.
pub fn aplicar(c: &Cidade, frequencia_pct: f64, clima: &mut Clima) {
    let i = FREQUENCIAS
        .iter()
        .position(|f| (f - frequencia_pct).abs() < 1e-9)
        .unwrap_or(1);
    let [tbs, tbuc] = c.tbs_tbuc[i];
    let p = c.pressao_kpa * 1000.0;
    clima.tbs_ext = tbs;
    clima.ur_ext = (hvac_psy::ur_por_bulbo_umido(tbs, tbuc, p) * 10.0).round() / 10.0;
    clima.pressao_pa = p;
    clima.cidade = c.nome.clone();
    clima.frequencia_pct = FREQUENCIAS[i];
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_as_cidades() {
        let d = dados();
        assert_eq!(d.cidades.len(), 51);
        for c in &d.cidades {
            // a frequência maior nunca tem temperatura maior; o úmido coincidente fica abaixo do seco
            assert!(
                c.tbs_tbuc[0][0] >= c.tbs_tbuc[1][0] && c.tbs_tbuc[1][0] >= c.tbs_tbuc[2][0],
                "{}",
                c.nome
            );
            assert!(c.tbs_tbuc.iter().all(|[s, u]| u < s), "{}", c.nome);
            // a pressão bate com a altitude (a da Caravelas foi corrigida)
            let p = hvac_psy::pressao_na_altitude(c.altitude_m) / 1000.0;
            assert!(
                (p - c.pressao_kpa).abs() < 0.7,
                "{}: {p} × {}",
                c.nome,
                c.pressao_kpa
            );
        }
    }

    #[test]
    fn juiz_de_fora_fica_perto_do_rio_e_de_bh() {
        // Juiz de Fora: 21,76 S; 43,35 O; ~940 m
        let v = mais_proximas(-21.76, -43.35, 940.0, 4);
        let nomes: Vec<&str> = v
            .iter()
            .map(|x| dados().cidades[x.indice].nome.as_str())
            .collect();
        assert!(
            nomes[0].starts_with("Rio de Janeiro") || nomes[0] == "Santa Cruz",
            "{nomes:?}"
        );
        assert!(v[0].distancia_km > 100.0 && v[0].distancia_km < 160.0);
        // o Rio está ~930 m abaixo: o engenheiro vê a diferença antes de escolher
        assert!(v[0].diferenca_altitude_m < -800.0);
    }

    #[test]
    fn acha_juiz_de_fora() {
        assert!(municipios().len() > 5500);
        let l = local_do_municipio("juiz de fora", "mg").unwrap();
        assert_eq!(l.municipio, "Juiz de Fora");
        assert!((l.latitude + 21.76).abs() < 0.05 && (l.altitude_m - 690.0).abs() < 60.0);
        // o Rio está mais perto, mas 690 m abaixo: Belo Horizonte (789 m) é a parecida
        assert_eq!(dados().cidades[cidade_sugerida(&l)].nome, "Belo Horizonte");
        // na capital, a própria
        let rio = local_do_municipio("Rio de Janeiro", "RJ").unwrap();
        assert!(dados().cidades[cidade_sugerida(&rio)]
            .nome
            .starts_with("Rio de Janeiro"));
    }

    #[test]
    fn belo_horizonte_um_por_cento() {
        let d = dados();
        let bh = d
            .cidades
            .iter()
            .find(|c| c.nome == "Belo Horizonte")
            .unwrap();
        let mut clima = Clima::default();
        aplicar(bh, 1.0, &mut clima);
        // Tabela A.4: 31,9 °C / 20,2 °C; 92,20 kPa
        assert_eq!(clima.tbs_ext, 31.9);
        assert_eq!(clima.pressao_pa, 92_200.0);
        // umidade relativa de 31,9/20,2 a 92,2 kPa: ~35 %
        assert!((clima.ur_ext - 35.0).abs() < 3.0, "{}", clima.ur_ext);
        assert_eq!(clima.cidade, "Belo Horizonte");
    }
}
