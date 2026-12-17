Unicode true
!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "FileFunc.nsh"
Name "3DRC Meetily"
OutFile "${OUTPUT}"
InstallDir "$LOCALAPPDATA\Programs\3DRC Meetily"
RequestExecutionLevel user
SetCompressor /SOLID zlib
!ifdef SIGN_COMMAND
!uninstfinalize '${SIGN_COMMAND}' = 0
!endif
VIProductVersion "0.5.1.2"
VIAddVersionKey "ProductName" "3DRC Meetily"
VIAddVersionKey "FileDescription" "3DRC Meetily Windows installer"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "Meetily contributors and 3DRC contributors"
!define MUI_ABORTWARNING
!define MUI_ICON "${ICON}"
!define MUI_UNICON "${ICON}"
!define MUI_FINISHPAGE_RUN "$INSTDIR\meetily.exe"
!define MUI_FINISHPAGE_RUN_NOTCHECKED
!define MUI_FINISHPAGE_TEXT "3DRC Meetily has been installed.$\r$\n$\r$\nMeetings, models and settings stay in your existing Meetily profile. Quit any other Meetily version before launching.$\r$\n$\r$\nChoose your AI provider in Settings. Local transcription models can be downloaded in the app."
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "${LICENSE}"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
Var QaMode

Function .onInit
  ${GetParameters} $0
  ClearErrors
  ${GetOptions} $0 "/QA" $1
  ${IfNot} ${Errors}
    StrCpy $QaMode "1"
  ${EndIf}
FunctionEnd

Section "3DRC Meetily" SEC_MAIN
  SetShellVarContext current
  IfFileExists "$INSTDIR\meetily.exe" 0 ready
  System::Call 'kernel32::CreateFileW(w "$INSTDIR\meetily.exe", i 0x40000000, i 0, p 0, i 3, i 0, p 0) p.r0'
  ${If} $0 == -1
    MessageBox MB_ICONSTOP "Quit 3DRC Meetily from its tray menu before installing this update. Your recording and meeting data will be preserved." /SD IDOK
    SetErrorLevel 2
    Abort
  ${EndIf}
  System::Call 'kernel32::CloseHandle(p r0)'
  ready:
  SetOverwrite on
  !include "${INSTALL_FILES}"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  ${If} $QaMode == "1"
    FileOpen $0 "$INSTDIR\qa-install.marker" w
    FileWrite $0 "Isolated installer validation"
    FileClose $0
  ${Else}
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\3DRCMeetily" "DisplayName" "3DRC Meetily"
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\3DRCMeetily" "DisplayVersion" "${VERSION}"
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\3DRCMeetily" "Publisher" "3DRC"
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\3DRCMeetily" "InstallLocation" "$INSTDIR"
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\3DRCMeetily" "UninstallString" '$\"$INSTDIR\Uninstall.exe$\"'
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\3DRCMeetily" "QuietUninstallString" '$\"$INSTDIR\Uninstall.exe$\" /S'
    WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\3DRCMeetily" "NoModify" 1
    WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\3DRCMeetily" "NoRepair" 1
    CreateDirectory "$SMPROGRAMS\3DRC Meetily"
    CreateShortcut "$SMPROGRAMS\3DRC Meetily\3DRC Meetily.lnk" "$INSTDIR\meetily.exe"
    CreateShortcut "$DESKTOP\3DRC Meetily.lnk" "$INSTDIR\meetily.exe"
  ${EndIf}
  ; Microsoft's signed evergreen bootstrapper downloads the runtime only if absent.
  SetRegView 32
  ReadRegStr $0 HKLM "SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
  ReadRegStr $1 HKCU "SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
  ${If} $0 == ""
  ${AndIf} $1 == ""
    DetailPrint "Installing Microsoft WebView2 Runtime..."
    ExecWait '$\"$INSTDIR\MicrosoftEdgeWebview2Setup.exe$\" /silent /install' $2
    ${If} $2 != 0
      MessageBox MB_ICONEXCLAMATION "WebView2 setup did not finish. Install the Microsoft WebView2 Evergreen Runtime, then launch 3DRC Meetily. The application files are installed." /SD IDOK
      SetErrorLevel 3
    ${EndIf}
  ${EndIf}
SectionEnd

Section "Uninstall"
  SetShellVarContext current
  IfFileExists "$INSTDIR\meetily.exe" 0 unready
  System::Call 'kernel32::CreateFileW(w "$INSTDIR\meetily.exe", i 0x40000000, i 0, p 0, i 3, i 0, p 0) p.r0'
  ${If} $0 == -1
    MessageBox MB_ICONSTOP "Quit 3DRC Meetily from its tray menu before uninstalling." /SD IDOK
    SetErrorLevel 2
    Abort
  ${EndIf}
  System::Call 'kernel32::CloseHandle(p r0)'
  unready:
  IfFileExists "$INSTDIR\qa-install.marker" skip_shortcuts
  ; Remove registration only when it still points to this installation.
  ReadRegStr $0 HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\3DRCMeetily" "InstallLocation"
  ${If} $0 == $INSTDIR
    DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\3DRCMeetily"
    Delete "$SMPROGRAMS\3DRC Meetily\3DRC Meetily.lnk"
    RMDir "$SMPROGRAMS\3DRC Meetily"
    Delete "$DESKTOP\3DRC Meetily.lnk"
  ${EndIf}
  skip_shortcuts:
  ; Exact payload files only. No recursive deletion, profile removal or model removal.
  !include "${UNINSTALL_FILES}"
  Delete "$INSTDIR\qa-install.marker"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
SectionEnd
