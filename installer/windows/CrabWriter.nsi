Unicode true
Icon "..\..\assets\brand\crabwriter.ico"
UninstallIcon "..\..\assets\brand\crabwriter.ico"
Name "CrabWriter ${APP_VERSION}"
OutFile "..\..\dist\CrabWriter-${APP_VERSION}-windows-x86_64-setup.exe"
InstallDir "$LOCALAPPDATA\Programs\CrabWriter"
RequestExecutionLevel user
SetCompressor /SOLID zlib
Page instfiles
UninstPage uninstConfirm
UninstPage instfiles
Section "CrabWriter"
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  File "${APP_BIN}"
  File "..\..\dist\THIRD_PARTY.txt"
  File "..\..\assets\fonts\*.txt"
  File "..\..\README.md"
  File "..\..\LICENSE"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  IfSilent done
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
  IfSilent +2
  Delete "$SMPROGRAMS\CrabWriter.lnk"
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
