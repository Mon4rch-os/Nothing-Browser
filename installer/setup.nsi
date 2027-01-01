; Installer for either browser (per-user, no admin rights needed). Usage: makensis -DWHICH=nothing|something setup.nsi
Unicode true
ManifestDPIAware true
SetCompressor /SOLID lzma
!ifndef WHICH
  !define WHICH "nothing"
!endif
!if "${WHICH}" == "nothing"
  !define APP "Nothing Browser"
  !define ID "NothingBrowser"
  !define VERSION "3.2.0"
  !define FILEBASE "Nothing-Browser"
  !define HELLO "A spine of light instead of a tab bar, a glyph display, a board of widgets, and a page that listens: just type.$\r$\n$\r$\nInstalls for you only. No administrator rights are needed."
!else
  !define APP "Something Browser"
  !define ID "SomethingBrowser"
  !define VERSION "1.0.0"
  !define FILEBASE "Something-Browser"
  !define HELLO "The Mac design from Nothing Browser 2, as a browser of its own. The first time it opens it takes your tabs, bookmarks, history, settings and extensions along.$\r$\n$\r$\nInstalls for you only. No administrator rights are needed."
!endif
!define EXE "${APP}.exe"
!define UNINST "Software\Microsoft\Windows\CurrentVersion\Uninstall\${ID}"
Name "${APP}"
OutFile "..\out\${FILEBASE}-Setup-${VERSION}.exe"
InstallDir "$LOCALAPPDATA\Programs\${APP}"
InstallDirRegKey HKCU "Software\${ID}" "InstallDir"
RequestExecutionLevel user
BrandingText "${APP} ${VERSION}"
VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "${APP}"
VIAddVersionKey "FileDescription" "${APP} Setup"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "MIT License"
!include "MUI2.nsh"
!include "LogicLib.nsh"
!define MUI_ICON "..\res\${WHICH}\app.ico"
!define MUI_UNICON "..\res\${WHICH}\app.ico"
!define MUI_WELCOMEPAGE_TITLE "${APP}"
!define MUI_WELCOMEPAGE_TEXT "${HELLO}"
!define MUI_FINISHPAGE_RUN "$INSTDIR\${EXE}"
!define MUI_FINISHPAGE_RUN_TEXT "Open ${APP}"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Section "Install"
  FindWindow $0 "${ID}Window"
  ${If} $0 <> 0
    SendMessage $0 ${WM_CLOSE} 0 0 /TIMEOUT=3000
    Sleep 2500
  ${EndIf}
  SetOutPath "$INSTDIR"
  File "/oname=${EXE}" "..\target\${WHICH}\x86_64-pc-windows-gnu\release\browser.exe"
  File "..\LICENSE.txt"
  File "..\THIRD-PARTY.txt"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\${APP}.lnk" "$INSTDIR\${EXE}" "" "$INSTDIR\${EXE}" 0
  WriteRegStr HKCU "Software\${ID}" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "${UNINST}" "DisplayName" "${APP}"
  WriteRegStr HKCU "${UNINST}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINST}" "Publisher" "Mon4rch"
  WriteRegStr HKCU "${UNINST}" "DisplayIcon" "$INSTDIR\${EXE},0"
  WriteRegStr HKCU "${UNINST}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINST}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegDWORD HKCU "${UNINST}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINST}" "NoRepair" 1
  WriteRegDWORD HKCU "${UNINST}" "EstimatedSize" 5400
SectionEnd

Section "Uninstall"
  FindWindow $0 "${ID}Window"
  ${If} $0 <> 0
    SendMessage $0 ${WM_CLOSE} 0 0 /TIMEOUT=3000
    Sleep 2500
  ${EndIf}
  Delete "$INSTDIR\${EXE}"
  Delete "$INSTDIR\LICENSE.txt"
  Delete "$INSTDIR\THIRD-PARTY.txt"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\${APP}.lnk"
  DeleteRegKey HKCU "${UNINST}"
  DeleteRegKey HKCU "Software\${ID}"
  ; the default-browser registration, if it was set up
  DeleteRegKey HKCU "Software\Classes\${ID}HTML"
  DeleteRegKey HKCU "Software\Clients\StartMenuInternet\${ID}"
  DeleteRegValue HKCU "Software\RegisteredApplications" "${ID}"
  MessageBox MB_YESNO|MB_ICONQUESTION|MB_DEFBUTTON2 "Also delete your tabs, bookmarks, history, settings and sign-ins?" /SD IDNO IDNO keep
    RMDir /r "$APPDATA\${ID}"
    RMDir /r "$LOCALAPPDATA\${ID}"
  keep:
SectionEnd
