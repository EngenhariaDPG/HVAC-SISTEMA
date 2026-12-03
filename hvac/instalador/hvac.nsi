; Instalador do Eng HVAC (NSIS). Gera EngHVAC-<versao>-setup.exe.
; Uso: makensis -DVERSAO=0.9.1 -DORIGEM=<pasta com EngHVAC.exe, WebView2Loader.dll, LEIA-ME.txt, cli\enghvac.exe e
; energyplus\; o instalador do WebView2 fica na pasta de cima> hvac.nsi
;
; O Eng HVAC é OUTRO produto, ao lado do Eng CRM e do Eng ERP (ADR 0050), com identidade própria que
; nunca muda: chave HKCU\Software\Eng HVAC, chave de desinstalação "Eng HVAC", pasta
; $LOCALAPPDATA\Programs\Eng HVAC e configuração (cadastro, recuperação, logs) em %APPDATA%\eng-hvac.
; Todo instalador do Eng HVAC é uma ATUALIZAÇÃO do Eng HVAC instalado (a regra da ADR 0011).
; Não há banco de dados nem servidor: cada projeto é um arquivo .enghvac, que este instalador liga ao
; programa (duplo clique abre o projeto). Não toca em nada do Eng CRM nem do Eng ERP.
;
; Parâmetro: /S (silencioso)

Unicode true
!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "FileFunc.nsh"
!include "WordFunc.nsh"

!ifndef VERSAO
  !define VERSAO "0.3.0"
!endif
!ifndef ORIGEM
  !define ORIGEM "..\..\dist-windows-hvac\EngHVAC"
!endif
!define REGISTRO "Software\Eng HVAC"
!define CHAVE "Software\Microsoft\Windows\CurrentVersion\Uninstall\Eng HVAC"
!define TIPO_ARQUIVO "EngHVAC.Projeto"

Name "Eng HVAC ${VERSAO}"
OutFile "EngHVAC-${VERSAO}-setup.exe"
InstallDir "$LOCALAPPDATA\Programs\Eng HVAC"
InstallDirRegKey HKCU "${REGISTRO}" "InstallDir"
RequestExecutionLevel user
SetCompressor /SOLID lzma
BrandingText "Eng HVAC"

Var Modo            ; instalar | atualizar | reinstalar | voltar
Var VersaoAnterior

!define MUI_ICON "..\apps\desktop\icons\icon.ico"
!define MUI_UNICON "..\apps\desktop\icons\icon.ico"
!define MUI_ABORTWARNING
!define MUI_WELCOMEFINISHPAGE_BITMAP "imagens\boas-vindas.bmp"
!define MUI_UNWELCOMEFINISHPAGE_BITMAP "imagens\boas-vindas.bmp"
!define MUI_HEADERIMAGE
!define MUI_HEADERIMAGE_RIGHT
!define MUI_HEADERIMAGE_BITMAP "imagens\cabecalho.bmp"
!define MUI_HEADERIMAGE_UNBITMAP "imagens\cabecalho.bmp"
!define MUI_FINISHPAGE_RUN "$INSTDIR\EngHVAC.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Abrir o Eng HVAC"
!define MUI_FINISHPAGE_TEXT "O Eng HVAC ${VERSAO} está instalado.$\r$\n$\r$\nComece pelo Cadastro (os modelos dos fabricantes que você usa) e pelas regras em Projeto e normas."

!define MUI_WELCOMEPAGE_TEXT "Instala o Eng HVAC: carga térmica, ar externo, equipamentos e dutos.$\r$\nNão precisa de internet: o EnergyPlus e o WebView2 vão junto.$\r$\nO Eng CRM e o Eng ERP, se instalados, não são tocados."
!define MUI_PAGE_CUSTOMFUNCTION_SHOW MostrarBoasVindas
!insertmacro MUI_PAGE_WELCOME
!define MUI_PAGE_CUSTOMFUNCTION_PRE PularNaAtualizacao
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!define MUI_WELCOMEPAGE_TITLE "Desinstalar o Eng HVAC"
!define MUI_WELCOMEPAGE_TEXT "O programa sai deste computador. Ficam:$\r$\n$\r$\n• os seus projetos (.enghvac), onde você salvou$\r$\n• cadastro, recuperação e logs: %APPDATA%\eng-hvac$\r$\n$\r$\nAo instalar de novo, tudo volta como estava."
!insertmacro MUI_UNPAGE_WELCOME
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "PortugueseBR"

VIProductVersion "${VERSAO}.0"
VIAddVersionKey /LANG=${LANG_PORTUGUESEBR} "ProductName" "Eng HVAC"
VIAddVersionKey /LANG=${LANG_PORTUGUESEBR} "FileDescription" "Instalador do Eng HVAC"
VIAddVersionKey /LANG=${LANG_PORTUGUESEBR} "FileVersion" "${VERSAO}"
VIAddVersionKey /LANG=${LANG_PORTUGUESEBR} "LegalCopyright" "Eng. Denys Pinto Gonçalves"

; cada etapa acima da barra ("Copiando os arquivos, 2 de 4"); os detalhes só na lista
!define ETAPAS 4
!macro Etapa NUMERO TEXTO
  SetDetailsPrint both
  DetailPrint "${TEXTO}, ${NUMERO} de ${ETAPAS}"
  SetDetailsPrint listonly
!macroend
!macro Detalhe TEXTO
  SetDetailsPrint listonly
  DetailPrint "${TEXTO}"
!macroend

; ------------------------------------------------------------------ páginas

Function MostrarBoasVindas
  ${If} $Modo == "atualizar"
    SendMessage $mui.WelcomePage.Title ${WM_SETTEXT} 0 "STR:Atualizar o Eng HVAC"
    SendMessage $mui.WelcomePage.Text ${WM_SETTEXT} 0 "STR:Atualiza o Eng HVAC $VersaoAnterior para a ${VERSAO}.$\r$\nSeus projetos e o cadastro continuam como estão.$\r$\nSe o Eng HVAC estiver aberto, ele é fechado antes."
  ${ElseIf} $Modo == "reinstalar"
    SendMessage $mui.WelcomePage.Title ${WM_SETTEXT} 0 "STR:Reinstalar o Eng HVAC ${VERSAO}"
    SendMessage $mui.WelcomePage.Text ${WM_SETTEXT} 0 "STR:Troca os arquivos do programa por cópias novas.$\r$\nSeus projetos não são tocados.$\r$\nClique em Avançar para reinstalar."
  ${ElseIf} $Modo == "voltar"
    SendMessage $mui.WelcomePage.Title ${WM_SETTEXT} 0 "STR:Voltar o Eng HVAC para a ${VERSAO}"
    SendMessage $mui.WelcomePage.Text ${WM_SETTEXT} 0 "STR:Instalada: $VersaoAnterior. Esta: ${VERSAO}.$\r$\nProjetos salvos pela versão mais nova podem não abrir.$\r$\nClique em Avançar para continuar."
  ${EndIf}
FunctionEnd

Function PularNaAtualizacao
  ${If} $Modo != "instalar"
    Abort
  ${EndIf}
FunctionEnd

; ------------------------------------------------------------------ programa aberto

; $0 = 1 se o EngHVAC.exe estiver rodando
Function HvacRodando
  nsExec::ExecToStack 'cmd /c tasklist /FI "IMAGENAME eq EngHVAC.exe" /NH'
  Pop $1
  Pop $2
  StrCpy $0 0
  ${WordFind} "$2" "EngHVAC.exe" "E+1{" $3
  IfErrors +2
  StrCpy $0 1
FunctionEnd

; fecha o Eng HVAC: ele grava sozinho a cada alteração, então fechar não perde nada
Function FecharHvac
  Call HvacRodando
  ${If} $0 == 1
    ${IfNot} ${Silent}
      MessageBox MB_ICONINFORMATION|MB_OKCANCEL "O Eng HVAC está aberto e vai ser fechado para a atualização.$\r$\nO projeto aberto já está gravado. Clique em OK." IDOK +2
      Abort "Atualização cancelada: o Eng HVAC continua aberto."
    ${EndIf}
    !insertmacro Detalhe "Fechando o Eng HVAC…"
    nsExec::Exec 'taskkill /IM EngHVAC.exe'
    Sleep 2000
    nsExec::Exec 'taskkill /F /IM EngHVAC.exe'
    Sleep 1000
  ${EndIf}
FunctionEnd

; A janela usa o Microsoft Edge WebView2 (já vem no Windows 10/11 atualizado). Quando falta, o
; instalador completo da Microsoft vai dentro deste instalador: não precisa de internet.
Function GarantirWebView2
  ReadRegStr $0 HKLM "SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
  ${If} $0 == ""
    ReadRegStr $0 HKCU "Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
  ${EndIf}
  ${If} $0 != ""
  ${AndIf} $0 != "0.0.0.0"
    Return
  ${EndIf}
  !insertmacro Detalhe "Instalando o Microsoft Edge WebView2…"
  InitPluginsDir
  File "/oname=$PLUGINSDIR\WebView2.exe" "${ORIGEM}\..\MicrosoftEdgeWebView2RuntimeInstallerX64.exe"
  ExecWait '"$PLUGINSDIR\WebView2.exe" /silent /install' $1
  Delete "$PLUGINSDIR\WebView2.exe"
  ${If} $1 != 0
  ${AndIfNot} ${Silent}
    MessageBox MB_ICONEXCLAMATION|MB_OK "O Microsoft Edge WebView2 não instalou (código $1).$\r$\nSe a janela do Eng HVAC não abrir, instale em: https://developer.microsoft.com/microsoft-edge/webview2/"
  ${EndIf}
FunctionEnd

; ------------------------------------------------------------------ seção

Section "Eng HVAC" SecPrincipal
  SectionIn RO
  ${If} $Modo != "instalar"
    !insertmacro Detalhe "Atualizando o Eng HVAC $VersaoAnterior para ${VERSAO} em $INSTDIR"
  ${EndIf}
  !insertmacro Etapa 1 "Fechando o Eng HVAC"
  Call FecharHvac
  !insertmacro Etapa 2 "Copiando os arquivos"
  SetOutPath "$INSTDIR"
  File "${ORIGEM}\EngHVAC.exe"
  File "${ORIGEM}\WebView2Loader.dll"
  File "${ORIGEM}\LEIA-ME.txt"
  SetOutPath "$INSTDIR\cli"
  File "${ORIGEM}\cli\enghvac.exe"
  ; o EnergyPlus (DOE/NREL, licença BSD em energyplus\LICENSE.txt) para a tela Simulação
  RMDir /r "$INSTDIR\energyplus"
  SetOutPath "$INSTDIR\energyplus"
  File /r "${ORIGEM}\energyplus\*.*"
  SetOutPath "$INSTDIR"
  !insertmacro Etapa 3 "Conferindo o Windows"
  Call GarantirWebView2

  !insertmacro Etapa 4 "Criando os atalhos"
  CreateDirectory "$SMPROGRAMS\Eng HVAC"
  Delete "$SMPROGRAMS\Eng HVAC\Eng HVAC.lnk"
  Delete "$SMPROGRAMS\Eng HVAC\Desinstalar Eng HVAC.lnk"
  CreateShortcut "$SMPROGRAMS\Eng HVAC\Eng HVAC.lnk" "$INSTDIR\EngHVAC.exe" "" "$INSTDIR\EngHVAC.exe" 0
  CreateShortcut "$SMPROGRAMS\Eng HVAC\Desinstalar Eng HVAC.lnk" "$INSTDIR\Desinstalar.exe" "" "$INSTDIR\Desinstalar.exe" 0
  ${If} $Modo == "instalar"
  ${OrIf} ${FileExists} "$DESKTOP\Eng HVAC.lnk"
    Delete "$DESKTOP\Eng HVAC.lnk"
    CreateShortcut "$DESKTOP\Eng HVAC.lnk" "$INSTDIR\EngHVAC.exe" "" "$INSTDIR\EngHVAC.exe" 0
  ${EndIf}
  ; duplo clique num .enghvac abre o projeto
  WriteRegStr HKCU "Software\Classes\.enghvac" "" "${TIPO_ARQUIVO}"
  WriteRegStr HKCU "Software\Classes\${TIPO_ARQUIVO}" "" "Projeto do Eng HVAC"
  WriteRegStr HKCU "Software\Classes\${TIPO_ARQUIVO}\DefaultIcon" "" "$INSTDIR\EngHVAC.exe,0"
  WriteRegStr HKCU "Software\Classes\${TIPO_ARQUIVO}\shell\open\command" "" "$\"$INSTDIR\EngHVAC.exe$\" $\"%1$\""

  WriteUninstaller "$INSTDIR\Desinstalar.exe"
  WriteRegStr HKCU "${REGISTRO}" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "${REGISTRO}" "Versao" "${VERSAO}"
  WriteRegStr HKCU "${CHAVE}" "DisplayName" "Eng HVAC"
  WriteRegStr HKCU "${CHAVE}" "DisplayVersion" "${VERSAO}"
  WriteRegStr HKCU "${CHAVE}" "Publisher" "Eng. Denys Pinto Gonçalves"
  WriteRegStr HKCU "${CHAVE}" "DisplayIcon" "$INSTDIR\EngHVAC.exe"
  WriteRegStr HKCU "${CHAVE}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${CHAVE}" "UninstallString" "$\"$INSTDIR\Desinstalar.exe$\""
  WriteRegDWORD HKCU "${CHAVE}" "NoModify" 1
  WriteRegDWORD HKCU "${CHAVE}" "NoRepair" 1
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  IntFmt $0 "0x%08X" $0
  WriteRegDWORD HKCU "${CHAVE}" "EstimatedSize" "$0"
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0x1000, p 0, p 0)'
  SetDetailsPrint both
  DetailPrint "Pronto: o Eng HVAC ${VERSAO} está instalado."
SectionEnd

; ------------------------------------------------------------------ detecção

Function .onInit
  StrCpy $Modo "instalar"
  ReadRegStr $1 HKCU "${REGISTRO}" "InstallDir"
  ReadRegStr $VersaoAnterior HKCU "${CHAVE}" "DisplayVersion"
  ${If} $1 != ""
  ${AndIf} ${FileExists} "$1\EngHVAC.exe"
    StrCpy $INSTDIR $1
    ${VersionCompare} "$VersaoAnterior" "${VERSAO}" $2
    ${If} $VersaoAnterior == ""
      StrCpy $VersaoAnterior "anterior"
      StrCpy $Modo "atualizar"
    ${ElseIf} $2 == 0
      StrCpy $Modo "reinstalar"
    ${ElseIf} $2 == 1
      StrCpy $Modo "voltar"
    ${Else}
      StrCpy $Modo "atualizar"
    ${EndIf}
  ${EndIf}
  ${If} $Modo == "reinstalar"
  ${AndIfNot} ${Silent}
    MessageBox MB_ICONQUESTION|MB_YESNO "O Eng HVAC ${VERSAO} já está instalado neste computador.$\r$\n$\r$\nReinstalar mesmo assim? (serve para reparar a instalação; seus projetos não são tocados)" IDYES +2
    Quit
  ${ElseIf} $Modo == "voltar"
    ${If} ${Silent}
      Quit ; nunca volta versão sem alguém confirmar
    ${EndIf}
    MessageBox MB_ICONEXCLAMATION|MB_YESNO "Está instalada uma versão MAIS NOVA do Eng HVAC ($VersaoAnterior) do que esta (${VERSAO}).$\r$\n$\r$\nProjetos salvos pela mais nova podem não abrir. Continuar mesmo assim?" IDYES +2
    Quit
  ${EndIf}
FunctionEnd

; ------------------------------------------------------------------ desinstalar

Section "Uninstall"
  ; projetos e %APPDATA%\eng-hvac (cadastro, recuperação, logs) ficam
  nsExec::Exec 'taskkill /IM EngHVAC.exe'
  Sleep 2000
  nsExec::Exec 'taskkill /F /IM EngHVAC.exe'
  Delete "$INSTDIR\EngHVAC.exe"
  Delete "$INSTDIR\WebView2Loader.dll"
  Delete "$INSTDIR\LEIA-ME.txt"
  Delete "$INSTDIR\cli\enghvac.exe"
  RMDir "$INSTDIR\cli"
  RMDir /r "$INSTDIR\energyplus"
  Delete "$INSTDIR\Desinstalar.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\Eng HVAC\Eng HVAC.lnk"
  Delete "$SMPROGRAMS\Eng HVAC\Desinstalar Eng HVAC.lnk"
  RMDir "$SMPROGRAMS\Eng HVAC"
  Delete "$DESKTOP\Eng HVAC.lnk"
  DeleteRegKey HKCU "Software\Classes\${TIPO_ARQUIVO}"
  ReadRegStr $0 HKCU "Software\Classes\.enghvac" ""
  ${If} $0 == "${TIPO_ARQUIVO}"
    DeleteRegKey HKCU "Software\Classes\.enghvac"
  ${EndIf}
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0x1000, p 0, p 0)'
  DeleteRegKey HKCU "${CHAVE}"
  DeleteRegKey HKCU "${REGISTRO}"
SectionEnd
