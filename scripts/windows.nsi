Unicode true
!include "MUI2.nsh"
!include "x64.nsh"
!define APP "Look at the Hand"
!define UNINSTALL "Software\Microsoft\Windows\CurrentVersion\Uninstall\LookTheHand"
Name "${APP}"
OutFile "..\dist\look-at-the-hand-windows-setup-x86_64.exe"
InstallDir "$LOCALAPPDATA\Programs\Look at the Hand"
InstallDirRegKey HKCU "${UNINSTALL}" "InstallLocation"
RequestExecutionLevel user
SetCompressor /SOLID lzma
VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "${APP}"
VIAddVersionKey "FileDescription" "Look at the Hand Setup"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "Copyright 2026 Armando Bueno"

!define MUI_ICON "..\assets\icon.ico"
!define MUI_UNICON "..\assets\icon.ico"
!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\look-at-the-hand.exe"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!ifndef IMPORT_UNINSTALLER
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!endif
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Spanish"
!insertmacro MUI_LANGUAGE "French"
!insertmacro MUI_LANGUAGE "German"
!insertmacro MUI_LANGUAGE "Italian"
!insertmacro MUI_LANGUAGE "Portuguese"

Function .onInit
  ${IfNot} ${RunningX64}
    MessageBox MB_ICONSTOP "Look at the Hand requires 64-bit Windows."
    Abort
  ${EndIf}
FunctionEnd

Section
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  File "..\dist\bundle\look-at-the-hand.exe"
  File "..\dist\bundle\LICENSE"
  File "..\dist\bundle\PRIVACY.md"
  File "..\dist\bundle\SECURITY.md"
  File "..\dist\bundle\THIRD-PARTY.txt"
  SetOutPath "$INSTDIR\assets"
  File "..\dist\bundle\assets\icon.svg"
  File "..\dist\bundle\assets\Inter-LICENSE.txt"
  File "..\dist\bundle\assets\Slint-LICENSE.md"
  SetOutPath "$INSTDIR"
!ifdef IMPORT_UNINSTALLER
  File "..\dist\components\Uninstall.exe"
!else
  WriteUninstaller "$INSTDIR\Uninstall.exe"
!endif
  CreateShortcut "$SMPROGRAMS\Look at the Hand.lnk" "$INSTDIR\look-at-the-hand.exe"
  ; Keep the uninstall ID and custom install location on an in-place upgrade.
  ReadRegStr $0 HKCU "${UNINSTALL}" "DisplayIcon"
  ${If} $0 == "$INSTDIR\look-the-hand.exe"
    Delete "$SMPROGRAMS\Look the Hand.lnk"
    Delete "$INSTDIR\look-the-hand.exe"
    SetRegView 64
    ReadRegStr $1 HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "LookTheHand"
    ${If} $1 == '"$INSTDIR\look-the-hand.exe"'
      WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "LookTheHand" '"$INSTDIR\look-at-the-hand.exe"'
    ${EndIf}
    SetRegView 32
  ${EndIf}
  WriteRegStr HKCU "${UNINSTALL}" "DisplayName" "${APP}"
  WriteRegStr HKCU "${UNINSTALL}" "Publisher" "Armando Bueno"
  WriteRegStr HKCU "${UNINSTALL}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTALL}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL}" "DisplayIcon" "$INSTDIR\look-at-the-hand.exe"
  WriteRegStr HKCU "${UNINSTALL}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegDWORD HKCU "${UNINSTALL}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL}" "NoRepair" 1
SectionEnd

!ifdef EXPORT_UNINSTALLER
  !uninstfinalize 'copy /Y "%1" "${EXPORT_UNINSTALLER}" >nul' = 0
!endif
!ifndef IMPORT_UNINSTALLER
Section "Uninstall"
  SetShellVarContext current
  Delete "$INSTDIR\look-at-the-hand.exe"
  IfFileExists "$INSTDIR\look-at-the-hand.exe" 0 +2
    Abort
  Delete "$SMPROGRAMS\Look at the Hand.lnk"
  Delete "$INSTDIR\assets\icon.svg"
  Delete "$INSTDIR\assets\Inter-LICENSE.txt"
  Delete "$INSTDIR\assets\Slint-LICENSE.md"
  RMDir "$INSTDIR\assets"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\PRIVACY.md"
  Delete "$INSTDIR\SECURITY.md"
  Delete "$INSTDIR\THIRD-PARTY.txt"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "${UNINSTALL}"
  SetRegView 64
  ReadRegStr $0 HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "LookTheHand"
  StrCmp $0 '"$INSTDIR\look-at-the-hand.exe"' 0 +2
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "LookTheHand"
SectionEnd
!endif
