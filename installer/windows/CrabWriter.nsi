Unicode true
Icon "..\..\assets\brand\crabwriter.ico"
UninstallIcon "..\..\assets\brand\crabwriter.ico"
Name "CrabWriter 0.1.0-dev"
OutFile "..\..\dist\CrabWriter-0.1.0-dev-windows-x86_64-setup.exe"
InstallDir "$LOCALAPPDATA\Programs\CrabWriter"
RequestExecutionLevel user
SetCompressor /SOLID zlib
Page instfiles
UninstPage uninstConfirm
UninstPage instfiles
Section "CrabWriter"
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  File "..\..\dist\crabwriter.exe"
  File "..\..\dist\THIRD_PARTY.txt"
  File "..\..\assets\fonts\*.txt"
  File "..\..\README.md"
  File "..\..\LICENSE"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  IfSilent +2
  CreateShortcut "$SMPROGRAMS\CrabWriter.lnk" "$INSTDIR\crabwriter.exe"
SectionEnd
Section "Uninstall"
  SetShellVarContext current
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
