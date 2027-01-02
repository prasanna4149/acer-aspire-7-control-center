; What the installer does besides copying the app. The vendor's DLL may not be published, so it is not in the
; installer: it is taken from the old Control Center on this laptop, a folder that only admins can change.

!define VENDOR_DLL "InsydeDCHU.dll"
!define RUN_KEY "Software\Microsoft\Windows\CurrentVersion\Run"

; The same two names as in `os/system.rs`. The app itself also sends nothing to another model.
!define BIOS_KEY "HARDWARE\DESCRIPTION\System\BIOS"
!define LAPTOP "Aspire A715-79G"

!macro NSIS_HOOK_PREINSTALL
  ReadRegStr $R8 HKLM "${BIOS_KEY}" "SystemProductName"
  ReadRegStr $R9 HKLM "${BIOS_KEY}" "BaseBoardProduct"
  ${If} $R8 != "${LAPTOP}"
  ${AndIf} $R9 != "${LAPTOP}"
    MessageBox MB_OK|MB_ICONEXCLAMATION "This app is made for the Acer ${LAPTOP}. This computer says it is: $R8$\n$\nHere the app only shows readings. It does not change fans, power modes or the keyboard light." /SD IDOK
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTINSTALL
  ${If} ${FileExists} "$PROGRAMFILES32\ControlCenter\DCHU\${VENDOR_DLL}"
    CopyFiles /SILENT "$PROGRAMFILES32\ControlCenter\DCHU\${VENDOR_DLL}" "$INSTDIR\${VENDOR_DLL}"
  ${EndIf}
  ${IfNot} ${FileExists} "$INSTDIR\${VENDOR_DLL}"
    MessageBox MB_OK|MB_ICONEXCLAMATION "${VENDOR_DLL} was not found, so the app cannot reach the laptop yet.$\n$\nInstall the old Control Center from Acer and run this installer again, or copy the file to:$\n$INSTDIR" /SD IDOK
  ${EndIf}
  ; So that Windows does not ask for permission each time the NVIDIA GPU is switched. Without them it asks.
  ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" --tasks on'
  ; "Start with Windows" may still point to an older copy of the app.
  ReadRegStr $R9 HKCU "${RUN_KEY}" "ControlCenter"
  ${If} $R9 != ""
    WriteRegStr HKCU "${RUN_KEY}" "ControlCenter" '"$INSTDIR\${MAINBINARYNAME}.exe" --tray'
  ${EndIf}
!macroend

; An installer that replaces this version runs the uninstaller in its own folder. Started by the user, it runs from a
; temporary copy. Only then is the app really going away; an update keeps the choices made on this laptop.
!macro NSIS_HOOK_PREUNINSTALL
  ${If} $UpdateMode <> 1
  ${AndIf} $EXEDIR != $INSTDIR
    ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" --tasks off'
    ; Windows decides again when the processor may boost.
    ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" --boost off'
  ${EndIf}
  ; The old app works again after this one is gone.
  ${If} $UpdateMode <> 1
  ${AndIf} $EXEDIR != $INSTDIR
  ${AndIf} ${FileExists} "$PROGRAMFILES32\ControlCenter\DCHU\AddFn.exe"
    ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" --old-app on'
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $UpdateMode <> 1
  ${AndIf} $EXEDIR != $INSTDIR
    Delete "$INSTDIR\${VENDOR_DLL}"
    RMDir "$INSTDIR"
    DeleteRegValue HKCU "${RUN_KEY}" "ControlCenter"
  ${EndIf}
!macroend
