# Catálogo de fabricantes

Equipamentos de marcas reais que vêm com o Eng HVAC. O usuário procura na tela **Cadastro → Catálogo de
fabricantes** e copia para o cadastro dele os modelos que usa; só o cadastro entra na seleção automática.

Um arquivo JSON por documento de origem. **Não edite à mão**: rode o gerador, que baixa os PDFs públicos para uma
pasta temporária, lê os números e regrava os arquivos:

```sh
python3 -I hvac/ferramentas/catalogo/gerar.py              # todos (uns 4 minutos; a tabela do Inmetro é a mais lenta)
python3 -I hvac/ferramentas/catalogo/gerar.py --so lg-multi-v5
cargo test -p hvac-catalogo                                # confere números contra os documentos
```

Arquivo novo nesta pasta também entra na lista `ARQUIVOS` de `hvac/crates/catalogo/src/lib.rs` (o teste
`todos_os_arquivos_embutidos` falha se esquecer).

## O que tem (04/12/2026)

| Arquivo | Origem | O que traz |
| --- | --- | --- |
| `inmetro-pbe.json` | PBE/Inmetro, tabela de condicionadores de ar (atualização 31/12/2025) | 1.463 splits hi-wall, cassete e piso-teto de 50 marcas (Carrier, Daikin, Elgin, Fujitsu, Gree, Hitachi, LG, Midea, Samsung, TCL…): capacidade nominal, potência a 35 °C, tensão, fluido, IDRS, classe, registro |
| `midea-v8.json` | Manuais de projeto Midea V8 220 V, V8 380 V e V8S (Midea Carrier) | 147 condensadoras VRF (módulos e combinações) com conexões, limites de tubulação e a tabela de diâmetros e juntas por capacidade |
| `midea-vcmax.json` | Manuais de projeto Midea VC Max 220 V e 380 V | 84 condensadoras VRF, idem |
| `midea-compactos.json` | Manuais de projeto Midea V8 Easy Fit, V6-i Side Discharge, Mini V6 Dura e Carrier Atom | 20 condensadoras VRF; no Mini VRF os limites mudam com o tamanho |
| `lg-multi-v5.json` | PDB LG Multi V 5 PRO II 220 V e 380 V | 98 condensadoras VRF (8 a 104 HP) com conexões, limites e diâmetros por capacidade |
| `carrier-chillers.json` | Catálogos técnicos Carrier AquaSnap 30RSB e AquaForce 30XSB | 55 chillers a ar: capacidade, potência, vazão e perda de carga da água (AHRI 550/590) |

## Formato

```json
{
  "fonte": {"id": "midea-v8", "fabricante": "Midea", "documento": "...", "url": "...", "consultado_em": "2026-12-04"},
  "familias": [{
    "fabricante": "Midea", "linha": "VRF V8 380 V", "categoria": "VRF", "tipo": "condensadora_vrf",
    "observacao": "limites e notas do manual, com o número da tabela",
    "vrf": {"taxa_min_pct": 50, "taxa_max_pct": 130, "total_max_m": 1100, "...": "...", "faixas": []},
    "modelos": [{"modelo": "MV8-252WV2GN1M", "capacidade_kw": 25.2, "potencia_kw": 4.79,
                 "tubo_liquido": "Ø12,7 (1/2)", "tubo_succao": "Ø25,4 (1)", "observacao": ""}]
  }]
}
```

`tipo` é o `TipoItem` do cadastro (`evaporadora`, `condensadora_vrf`, `chiller`…). Capacidades e potências em kW;
o programa converte para kcal/h com 860 kcal/h por kW. Um modelo pode trazer seu próprio `vrf` quando os limites
mudam com o tamanho.

## Regras

- Só documentos públicos, baixados do site do fabricante ou do governo, sem login. O PDF não entra no repositório
  (direito autoral): só os números, com a URL e a data.
- Blocos CAD/BIM dos fabricantes não são redistribuídos; quando houver, o catálogo aponta o link.
- O que o leitor automático não pega com segurança fica em branco (o usuário completa no cadastro). Exemplos: os
  diâmetros da linha dos splits (a tabela do Inmetro não traz) e os kits Y da LG (o PDB não dá a faixa de cada kit).
- Erros que estão no próprio documento ficam como estão (ex.: `MV8-2640WV2GN1M` no manual do V8 380 V, que pela
  capacidade seria 2460). A tela avisa para conferir no manual antes de usar.

## Ainda não entrou (próximas etapas)

- **Daikin** (VRV), **Gree** (GMV), **Hitachi** (Set Free), **Samsung** (DVM), **Fujitsu** (Airstage V),
  **Mitsubishi Electric** (City Multi) e **Trane**: os sites brasileiros carregam os documentos por script, pedem
  cadastro (Samsung Partner Hub) ou só têm folhetos sem as tabelas. Os splits dessas marcas já estão pela tabela do
  Inmetro.
- Fancoils e unidades terminais VRF (Carrier 42BD, Midea V8 UTs) e a Carrier 30XV (os dados de desempenho são curvas).
