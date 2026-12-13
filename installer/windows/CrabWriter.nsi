Unicode true
!include "MUI2.nsh"
Name "CrabWriter ${APP_VERSION}"
OutFile "..\..\dist\CrabWriter-${APP_VERSION}-windows-x86_64-setup.exe"
InstallDir "$LOCALAPPDATA\Programs\CrabWriter"
RequestExecutionLevel user
SetCompressor /SOLID zlib

BrandingText "CrabWriter   ·   ${APP_VERSION}"
!define ARP "Software\Microsoft\Windows\CurrentVersion\Uninstall\CrabWriter"
!define MUI_ICON "..\..\assets\brand\crabwriter.ico"
!define MUI_UNICON "..\..\assets\brand\crabwriter.ico"
!define MUI_WELCOMEFINISHPAGE_BITMAP "..\..\dist\welcome.bmp"
!define MUI_UNWELCOMEFINISHPAGE_BITMAP "..\..\dist\welcome.bmp"
!define MUI_HEADERIMAGE
!define MUI_HEADERIMAGE_RIGHT
!define MUI_HEADERIMAGE_BITMAP "..\..\dist\header.bmp"
!define MUI_ABORTWARNING
!define MUI_WELCOMEPAGE_TITLE "Tu espacio de escritura"
!define MUI_WELCOMEPAGE_TITLE_3LINES
!define MUI_WELCOMEPAGE_TEXT "CrabWriter ${APP_VERSION} para tu cuenta de Windows.$\r$\n$\r$\nGuarda tus cambios y cierra la aplicación antes de continuar. Tus proyectos y preferencias se conservarán.$\r$\n$\r$\nAntes de actualizar, copia DatosCrabWriter y tus libros .cw a otra carpeta. Las versiones anteriores pueden requerir ese respaldo para abrir tu biblioteca."
!insertmacro MUI_PAGE_WELCOME
!define MUI_DIRECTORYPAGE_TEXT_TOP "Usa la misma carpeta para actualizar. La instalación personal guarda los proyectos nuevos en DatosCrabWriter cuando la carpeta permite escritura."
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_TITLE "CrabWriter está listo"
!define MUI_FINISHPAGE_TEXT "Abre CrabWriter desde Inicio y pulsa Ctrl+M. En Archivo encontrarás Primeros pasos. En Revisiones puedes elegir otra carpeta para tus respaldos."
!define MUI_FINISHPAGE_RUN "$INSTDIR\crabwriter.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Abrir CrabWriter"
!define MUI_FINISHPAGE_SHOWREADME
!define MUI_FINISHPAGE_SHOWREADME_NOTCHECKED
!define MUI_FINISHPAGE_SHOWREADME_TEXT "Crear un acceso directo en el escritorio"
!define MUI_FINISHPAGE_SHOWREADME_FUNCTION DesktopLink
!insertmacro MUI_PAGE_FINISH
!define MUI_UNCONFIRMPAGE_TEXT_TOP "Se quitará CrabWriter. Tus proyectos, documentos y la carpeta DatosCrabWriter se conservarán."
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_UNPAGE_FINISH
!insertmacro MUI_LANGUAGE "SpanishInternational"
Function DesktopLink
    CreateShortcut "$DESKTOP\CrabWriter.lnk" "$INSTDIR\crabwriter.exe"
    WriteRegDWORD HKCU "${ARP}" "DesktopLink" 1
FunctionEnd
Function .onInit
    IfSilent done
    ReadRegStr $0 HKCU "${ARP}" "InstallLocation"
    StrCmp $0 "" done
    IfFileExists "$0\crabwriter.exe" 0 done
    StrCpy $INSTDIR "$0"
    done:
FunctionEnd

Section "CrabWriter"
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  IfFileExists "$INSTDIR\crabwriter.exe" 0 +2
  DetailPrint "Actualizando CrabWriter en la carpeta existente"
  DetailPrint "Se conservan la biblioteca y los manuscritos"
  File "${APP_BIN}"
  File "..\..\dist\THIRD_PARTY.txt"
  File "..\..\assets\fonts\*.txt"
  File "..\..\README.md"
  File "..\..\LICENSE"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  IfSilent done
  WriteRegStr HKCU "${ARP}" "DisplayName" "CrabWriter"
  WriteRegStr HKCU "${ARP}" "Publisher" "M. H. Alberto"
  WriteRegStr HKCU "${ARP}" "DisplayVersion" "${APP_VERSION}"
  WriteRegStr HKCU "${ARP}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${ARP}" "DisplayIcon" "$INSTDIR\crabwriter.exe"
  WriteRegStr HKCU "${ARP}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegDWORD HKCU "${ARP}" "NoModify" 1
  WriteRegDWORD HKCU "${ARP}" "NoRepair" 1
  WriteRegStr HKCU "Software\Classes\CrabWriter.Project" "" "Proyecto de CrabWriter"
  WriteRegStr HKCU "Software\Classes\CrabWriter.Project\DefaultIcon" "" '"$INSTDIR\crabwriter.exe",0'
  WriteRegStr HKCU "Software\Classes\CrabWriter.Project\shell\open\command" "" '"$INSTDIR\crabwriter.exe" "%1"'
  WriteRegStr HKCU "Software\Classes\.cw\OpenWithProgids" "CrabWriter.Project" ""
  ReadRegStr $0 HKCR ".cw" ""
  StrCmp $0 "" 0 +2
  WriteRegStr HKCU "Software\Classes\.cw" "" "CrabWriter.Project"
  CreateShortcut "$SMPROGRAMS\CrabWriter.lnk" "$INSTDIR\crabwriter.exe"
  done:
SectionEnd
Section "Uninstall"
  SetShellVarContext current
  ReadRegStr $0 HKCU "Software\Classes\CrabWriter.Project\shell\open\command" ""
  StrCmp $0 '"$INSTDIR\crabwriter.exe" "%1"' 0 leaveAssociation
  ReadRegStr $0 HKCU "Software\Classes\.cw" ""
  StrCmp $0 "CrabWriter.Project" 0 +2
  DeleteRegValue HKCU "Software\Classes\.cw" ""
  DeleteRegValue HKCU "Software\Classes\.cw\OpenWithProgids" "CrabWriter.Project"
  DeleteRegKey /ifempty HKCU "Software\Classes\.cw\OpenWithProgids"
  DeleteRegKey /ifempty HKCU "Software\Classes\.cw"
  DeleteRegKey HKCU "Software\Classes\CrabWriter.Project"
  leaveAssociation:
  ReadRegStr $0 HKCU "${ARP}" "InstallLocation"
  StrCmp $0 "$INSTDIR" 0 leaveLinks
  ReadRegDWORD $1 HKCU "${ARP}" "DesktopLink"
  StrCmp $1 1 0 +2
  Delete "$DESKTOP\CrabWriter.lnk"
  Delete "$SMPROGRAMS\CrabWriter.lnk"
  DeleteRegKey HKCU "${ARP}"
  leaveLinks:
  Delete "$INSTDIR\crabwriter.exe"
  Delete "$INSTDIR\THIRD_PARTY.txt"
  Delete "$INSTDIR\OFL.txt"
  Delete "$INSTDIR\ebgaramond-OFL.txt"
  Delete "$INSTDIR\ibmplexmono-OFL.txt"
  Delete "$INSTDIR\literata-OFL.txt"
  Delete "$INSTDIR\README.md"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
SectionEnd
