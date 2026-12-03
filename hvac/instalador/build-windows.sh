#!/usr/bin/env bash
# Eng HVAC: compilação cruzada Linux → Windows (x86_64-pc-windows-gnu), pacote zip e instalador.
# Uso (na raiz): bash hvac/instalador/build-windows.sh
#
# O mesmo jeito do Eng ERP (erp/instalador/build-windows.sh), com a saída em dist-windows-hvac/. Pedido
# do Denys: o instalador sai a cada três versões (0.3.0, 0.6.0…); nas outras, só código.
# Tudo o que o programa usa vai no instalador (pedido do Denys): EnergyPlus e o WebView2 completo.
set -euo pipefail
cd "$(dirname "$0")/../.."
VERSAO=$(grep -m1 '^version' hvac/apps/desktop/Cargo.toml | cut -d'"' -f2)
ALVO=x86_64-pc-windows-gnu

(cd app && pnpm install --frozen-lockfile && pnpm build:hvac)

CARGO=(cargo)
EXTRA=()
if ! rustup target list --installed 2>/dev/null | grep -q "$ALVO"; then
  echo "target $ALVO ausente no rustup: usando rustc-1.91 do sistema com build-std"
  export RUSTC=rustc-1.91 RUSTC_BOOTSTRAP=1
  export __CARGO_TESTS_ONLY_SRC_ROOT="${ENG_RUST_SRC:-/opt/rust-src-win/library}"
  export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER="${ENG_LIGADOR:-/opt/mingw-ligador.sh}"
  CARGO=(cargo-1.91)
  EXTRA=(-Zbuild-std=std,panic_abort)
fi
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-target-windows}"
"${CARGO[@]}" build --release --target "$ALVO" "${EXTRA[@]}" -p hvac-desktop --features custom-protocol
"${CARGO[@]}" build --release --target "$ALVO" "${EXTRA[@]}" -p hvac-cli

R="$CARGO_TARGET_DIR/$ALVO/release"
SAIDA=dist-windows-hvac/EngHVAC
rm -rf dist-windows-hvac && mkdir -p "$SAIDA/cli"
cp "$R/EngHVAC.exe" "$SAIDA/"
cp "$(find "$R" -name WebView2Loader.dll | head -1)" "$SAIDA/"
cp "$R/enghvac.exe" "$SAIDA/cli/enghvac.exe"
cp hvac/instalador/LEIA-ME.txt "$SAIDA/"

# EnergyPlus para Windows (o que a simulação usa: o programa, as DLLs, o dicionário de objetos, o
# ExpandObjects das HVACTemplate e o ReadVarsESO do CSV). Fica em cache fora do repositório (180 MB).
EP_VERSAO=24.1.0-9d7789a3ac
EP_ZIP="${ENG_ENERGYPLUS_ZIP:-/opt/ep-win/ep.zip}"
EP_SHA=1c51fe7cce5fd16829f5e2206c2c6041c4038e3a8c4f3b57cc77c1c5558b5e8a
if [ ! -f "$EP_ZIP" ]; then
  mkdir -p "$(dirname "$EP_ZIP")"
  curl -sSL -o "$EP_ZIP" "https://github.com/NREL/EnergyPlus/releases/download/v24.1.0/EnergyPlus-$EP_VERSAO-Windows-x86_64.zip"
fi
echo "$EP_SHA  $EP_ZIP" | sha256sum -c -
EP_TMP=$(mktemp -d)
unzip -q "$EP_ZIP" -d "$EP_TMP"
EP="$EP_TMP/EnergyPlus-$EP_VERSAO-Windows-x86_64"
mkdir -p "$SAIDA/energyplus/PostProcess"
cp "$EP"/energyplus.exe "$EP"/ExpandObjects.exe "$EP"/*.dll "$EP"/Energy+.idd "$EP"/Energy+.schema.epJSON \
  "$EP"/LICENSE.txt "$EP"/PythonLicense.txt "$SAIDA/energyplus/"
cp "$EP"/PostProcess/ReadVarsESO.exe "$SAIDA/energyplus/PostProcess/"
rm -rf "$EP_TMP"

# instalador completo do WebView2 (a janela), usado só onde o Windows não tem
WV2="${ENG_WEBVIEW2:-/opt/ep-win/MicrosoftEdgeWebView2RuntimeInstallerX64.exe}"
if [ ! -f "$WV2" ]; then
  mkdir -p "$(dirname "$WV2")"
  curl -sSL -o "$WV2" "https://go.microsoft.com/fwlink/?linkid=2124701"
fi
cp "$WV2" dist-windows-hvac/MicrosoftEdgeWebView2RuntimeInstallerX64.exe

(cd dist-windows-hvac && zip -qr "EngHVAC-$VERSAO-windows-x64.zip" EngHVAC)
(cd hvac/instalador && makensis -V2 -DVERSAO="$VERSAO" -DORIGEM="../../$SAIDA" hvac.nsi && mv "EngHVAC-$VERSAO-setup.exe" ../../dist-windows-hvac/)
rm dist-windows-hvac/MicrosoftEdgeWebView2RuntimeInstallerX64.exe
ls -la dist-windows-hvac
