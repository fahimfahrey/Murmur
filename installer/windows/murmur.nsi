; Murmur's installer for Windows. Only for this user: no administrator.
Unicode true
!include "MUI2.nsh"
!include "x64.nsh"
!include "WinVer.nsh"
!include "LogicLib.nsh"

!define UNINSTALL "Software\Microsoft\Windows\CurrentVersion\Uninstall\Murmur"
!define ROOT "..\.."

Name "Murmur"
OutFile "${ROOT}\target\installer\Murmur-Setup.exe"
InstallDir "$LOCALAPPDATA\Programs\Murmur"
RequestExecutionLevel user
SetCompressor /SOLID lzma
ManifestDPIAware true
BrandingText "Murmur ${VERSION}"
VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "Murmur"
VIAddVersionKey "FileDescription" "Murmur installer"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "MIT License"

!define MUI_ICON "${ROOT}\assets\murmur.ico"
!define MUI_UNICON "${ROOT}\assets\murmur.ico"
!define MUI_WELCOMEPAGE_TITLE "Install Murmur"
!define MUI_WELCOMEPAGE_TEXT "Click a text field, hold Right Ctrl, speak and release to insert. Bengali and English are bundled for offline use. Microsoft Edge WebView2 Runtime is required."
!define MUI_FINISHPAGE_RUN "$INSTDIR\murmur.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Start Murmur"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "${ROOT}\LICENSE"
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

; Ask a running Murmur to close, and wait for it.
!macro CloseMurmur un
Function ${un}CloseMurmur
  StrCpy $1 0
  ${Do}
    FindWindow $0 "MurmurWindow"
    ${If} $0 = 0
      ${ExitDo}
    ${EndIf}
    SendMessage $0 ${WM_CLOSE} 0 0 /TIMEOUT=2000
    IntOp $1 $1 + 1
    ${If} $1 > 20
      MessageBox MB_OK|MB_ICONEXCLAMATION "Quit Murmur from its icon near the clock, then try again." /SD IDOK
      Abort
    ${EndIf}
    Sleep 250
  ${Loop}
  Sleep 500
FunctionEnd
!macroend
!insertmacro CloseMurmur ""
!insertmacro CloseMurmur "un."

Function CheckWebView2
  StrCpy $0 ""
  ReadRegStr $0 HKLM "SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
  ${If} $0 == ""
    ReadRegStr $0 HKCU "Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
  ${EndIf}
  ${If} $0 == ""
    MessageBox MB_YESNO|MB_ICONINFORMATION "Murmur's window uses Microsoft Edge WebView2 Runtime, which is not installed. Open the Microsoft download page now? Speaking in other apps works without it." /SD IDNO IDNO +2
      ExecShell "open" "https://go.microsoft.com/fwlink/p/?LinkId=2124703"
  ${EndIf}
FunctionEnd

Function .onInit
  ${IfNot} ${RunningX64}
  ${OrIfNot} ${AtLeastWin10}
    MessageBox MB_OK|MB_ICONSTOP "Murmur needs 64-bit Windows 10 or 11." /SD IDOK
    Abort
  ${EndIf}
  Call CheckWebView2
FunctionEnd

Section "Murmur"
  SetShellVarContext current
  Call CloseMurmur
  SetOutPath "$INSTDIR"
  File "${ROOT}\target\x86_64-pc-windows-gnu\release\murmur.exe"
  File "${ROOT}\target\x86_64-pc-windows-gnu\release\WebView2Loader.dll"
  File "${ROOT}\LICENSE"
  File "${ROOT}\THIRD-PARTY-NOTICES.md"
  File "${ROOT}\assets\Noto-OFL.txt"
  SetOutPath "$INSTDIR\models"
  File "${ROOT}\models\*.tzf"
  File "${ROOT}\models\*.bin"
  File "${ROOT}\models\*.onnx"
  SetOutPath "$INSTDIR"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\Murmur.lnk" "$INSTDIR\murmur.exe"
  WriteRegStr HKCU "${UNINSTALL}" "DisplayName" "Murmur"
  WriteRegStr HKCU "${UNINSTALL}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTALL}" "DisplayIcon" "$INSTDIR\murmur.exe"
  WriteRegStr HKCU "${UNINSTALL}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegDWORD HKCU "${UNINSTALL}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL}" "NoRepair" 1
SectionEnd

Section "Uninstall"
  SetShellVarContext current
  Call un.CloseMurmur
  Delete "$INSTDIR\murmur.exe"
  Delete "$INSTDIR\WebView2Loader.dll"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\THIRD-PARTY-NOTICES.md"
  Delete "$INSTDIR\Noto-OFL.txt"
  Delete "$INSTDIR\models\bn.tzf"
  Delete "$INSTDIR\models\en-ru-uk.tzf"
  Delete "$INSTDIR\models\tinylid.bin"
  Delete "$INSTDIR\models\silero_vad.onnx"
  RMDir "$INSTDIR\models"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\Murmur.lnk"
  Delete "$APPDATA\Murmur\settings.txt"
  Delete "$APPDATA\Murmur\voice.json"
  RMDir /r "$LOCALAPPDATA\Murmur\languages"
  RMDir /r "$LOCALAPPDATA\Murmur\web"
  RMDir "$LOCALAPPDATA\Murmur"
  IfFileExists "$APPDATA\Murmur\words.json" 0 +3
    MessageBox MB_YESNO|MB_ICONQUESTION "Delete your saved notes and transcripts too?" /SD IDNO IDNO +2
    Delete "$APPDATA\Murmur\words.json"
  RMDir "$APPDATA\Murmur"
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Murmur"
  DeleteRegKey HKCU "${UNINSTALL}"
SectionEnd
