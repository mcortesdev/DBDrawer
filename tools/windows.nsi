Unicode true
Name "DBDrawer"
OutFile "..\target\DBDrawer-windows-x64.exe"
InstallDir "$LOCALAPPDATA\Programs\DBDrawer Native"
RequestExecutionLevel user
Icon "..\native\assets\icons\icon.ico"
UninstallIcon "..\native\assets\icons\icon.ico"
!define REG "Software\Microsoft\Windows\CurrentVersion\Uninstall\DBDrawerNative"
Page instfiles
UninstPage uninstConfirm
UninstPage instfiles

Section
  SetOutPath "$INSTDIR"
  Delete "$INSTDIR\DBDrawer.old"
  ClearErrors
  File /oname=DBDrawer.new "..\target\release\dbdrawer-native.exe"
  IfErrors failed
  IfFileExists "$INSTDIR\DBDrawer.exe" 0 replace
  Rename "$INSTDIR\DBDrawer.exe" "$INSTDIR\DBDrawer.old"
  IfErrors failed
  replace:
  Rename "$INSTDIR\DBDrawer.new" "$INSTDIR\DBDrawer.exe"
  IfErrors 0 installed
  Rename "$INSTDIR\DBDrawer.old" "$INSTDIR\DBDrawer.exe"
  failed:
  Delete "$INSTDIR\DBDrawer.new"
  SetErrorLevel 1
  Abort "No se pudo instalar DBDrawer."
  installed:
  Delete "$INSTDIR\DBDrawer.old"
  File "..\native\assets\fonts\*.txt"
  File /oname=Engines-LICENSE.txt "..\native\assets\engines\LICENSE"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortCut "$SMPROGRAMS\DBDrawer.lnk" "$INSTDIR\DBDrawer.exe"
  WriteRegStr HKCU "${REG}" "DisplayName" "DBDrawer Native"
  WriteRegStr HKCU "${REG}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${REG}" "DisplayIcon" "$INSTDIR\DBDrawer.exe"
  WriteRegStr HKCU "${REG}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
SectionEnd

Section "Uninstall"
  Delete "$INSTDIR\Engines-LICENSE.txt"
  Delete "$INSTDIR\Inter-OFL.txt"
  Delete "$INSTDIR\JetBrainsMono-OFL.txt"
  Delete "$INSTDIR\Lucide-LICENSE.txt"
  Delete "$SMPROGRAMS\DBDrawer.lnk"
  Delete "$INSTDIR\DBDrawer.exe"
  Delete "$INSTDIR\DBDrawer.old"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "${REG}"
SectionEnd
