Unicode true
!include "MUI2.nsh"
!include "x64.nsh"
!define APP "Look the Hand"
!define UNINSTALL "Software\Microsoft\Windows\CurrentVersion\Uninstall\LookTheHand"
Name "${APP}"
OutFile "..\dist\look-the-hand-windows-setup-x86_64.exe"
InstallDir "$LOCALAPPDATA\Programs\Look the Hand"
InstallDirRegKey HKCU "${UNINSTALL}" "InstallLocation"
RequestExecutionLevel user
SetCompressor /SOLID lzma
VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "${APP}"
VIAddVersionKey "FileDescription" "Look the Hand Setup"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "Copyright 2026 Armando Bueno"

!define MUI_ICON "..\assets\icon.ico"
!define MUI_UNICON "..\assets\icon.ico"
!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\look-the-hand.exe"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Spanish"
!insertmacro MUI_LANGUAGE "French"
!insertmacro MUI_LANGUAGE "German"
!insertmacro MUI_LANGUAGE "Italian"
!insertmacro MUI_LANGUAGE "Portuguese"

Function .onInit
  ${IfNot} ${RunningX64}
    MessageBox MB_ICONSTOP "Look the Hand requires 64-bit Windows."
    Abort
  ${EndIf}
FunctionEnd

Section
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  File "..\dist\bundle\look-the-hand.exe"
  File "..\dist\bundle\LICENSE"
  File "..\dist\bundle\THIRD-PARTY.txt"
  SetOutPath "$INSTDIR\assets"
  File "..\dist\bundle\assets\icon.svg"
  File "..\dist\bundle\assets\Inter-LICENSE.txt"
  File "..\dist\bundle\assets\Slint-LICENSE.md"
  SetOutPath "$INSTDIR"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\Look the Hand.lnk" "$INSTDIR\look-the-hand.exe"
  WriteRegStr HKCU "${UNINSTALL}" "DisplayName" "${APP}"
  WriteRegStr HKCU "${UNINSTALL}" "Publisher" "Armando Bueno"
  WriteRegStr HKCU "${UNINSTALL}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTALL}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL}" "DisplayIcon" "$INSTDIR\look-the-hand.exe"
  WriteRegStr HKCU "${UNINSTALL}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegDWORD HKCU "${UNINSTALL}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL}" "NoRepair" 1
SectionEnd

Section "Uninstall"
  SetShellVarContext current
  Delete "$INSTDIR\look-the-hand.exe"
  IfFileExists "$INSTDIR\look-the-hand.exe" 0 +2
    Abort
  Delete "$SMPROGRAMS\Look the Hand.lnk"
  Delete "$INSTDIR\assets\icon.svg"
  Delete "$INSTDIR\assets\Inter-LICENSE.txt"
  Delete "$INSTDIR\assets\Slint-LICENSE.md"
  RMDir "$INSTDIR\assets"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\THIRD-PARTY.txt"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "${UNINSTALL}"
  SetRegView 64
  ReadRegStr $0 HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "LookTheHand"
  StrCmp $0 '"$INSTDIR\look-the-hand.exe"' 0 +2
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "LookTheHand"
SectionEnd
