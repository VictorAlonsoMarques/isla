; Setup wizard of Isla. From the root of the repository, after the release build:
;   makensis /INPUTCHARSET UTF8 /DVERSION=0.4.1 installer\isla.nsi
Unicode true
!include "MUI2.nsh"

!ifndef VERSION
  !define VERSION "0.0.0"
!endif
!define RUN "Software\Microsoft\Windows\CurrentVersion\Run"
!define APPROVED "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run"
!define REMOVE "Software\Microsoft\Windows\CurrentVersion\Uninstall\Isla"

Name "Isla"
OutFile "..\target\Isla-Setup-${VERSION}.exe"
RequestExecutionLevel user
InstallDir "$LOCALAPPDATA\Programs\Isla"
InstallDirRegKey HKCU "${REMOVE}" "InstallLocation"
SetCompressor /SOLID lzma

!define MUI_ICON "..\crates\shell\res\smooth.ico"
!define MUI_UNICON "..\crates\shell\res\smooth.ico"
!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\isla.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Abrir Isla"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "..\LICENSE"
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "Spanish"

Section "Isla" SecApp
  SectionIn RO
  ; A copy that is running, from here or from anywhere else, ends first.
  InitPluginsDir
  File "/oname=$PLUGINSDIR\isla.exe" "..\target\release\isla.exe"
  ExecWait '"$PLUGINSDIR\isla.exe" --quit'
  Sleep 1500
  SetOutPath "$INSTDIR"
  File "..\target\release\isla.exe"
  File "/oname=LICENSE.txt" "..\LICENSE"
  WriteUninstaller "$INSTDIR\Desinstalar.exe"
  CreateShortcut "$SMPROGRAMS\Isla.lnk" "$INSTDIR\isla.exe"
  WriteRegStr HKCU "${REMOVE}" "DisplayName" "Isla"
  WriteRegStr HKCU "${REMOVE}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${REMOVE}" "Publisher" "Isla (basado en Smooth)"
  WriteRegStr HKCU "${REMOVE}" "DisplayIcon" "$INSTDIR\isla.exe"
  WriteRegStr HKCU "${REMOVE}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${REMOVE}" "UninstallString" '"$INSTDIR\Desinstalar.exe"'
  WriteRegDWORD HKCU "${REMOVE}" "NoModify" 1
  WriteRegDWORD HKCU "${REMOVE}" "NoRepair" 1
SectionEnd

Section "Arrancar con Windows" SecRun
  DeleteRegValue HKCU "${APPROVED}" "Isla"
  WriteRegStr HKCU "${RUN}" "Isla" '"$INSTDIR\isla.exe"'
SectionEnd

Section /o "Acceso en el escritorio" SecDesk
  CreateShortcut "$DESKTOP\Isla.lnk" "$INSTDIR\isla.exe"
SectionEnd

!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
  !insertmacro MUI_DESCRIPTION_TEXT ${SecApp} "La barra, el menú inicio y lo demás."
  !insertmacro MUI_DESCRIPTION_TEXT ${SecRun} "Isla se abre sola al iniciar sesión."
  !insertmacro MUI_DESCRIPTION_TEXT ${SecDesk} "Un icono de Isla en el escritorio."
!insertmacro MUI_FUNCTION_DESCRIPTION_END

Section "Uninstall"
  ; Ending it brings the Windows taskbar back.
  ExecWait '"$INSTDIR\isla.exe" --quit'
  ExecWait '"$INSTDIR\isla.exe" --restore'
  Sleep 1500
  Delete "$INSTDIR\isla.exe"
  Delete "$INSTDIR\LICENSE.txt"
  Delete "$INSTDIR\Desinstalar.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\Isla.lnk"
  Delete "$DESKTOP\Isla.lnk"
  DeleteRegValue HKCU "${RUN}" "Isla"
  DeleteRegValue HKCU "${APPROVED}" "Isla"
  DeleteRegKey HKCU "${REMOVE}"
  ; The settings in %LOCALAPPDATA%\Isla stay, for another time.
SectionEnd
