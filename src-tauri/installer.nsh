; What the installer does besides copying the app. The vendor's DLL may not be published, so it is not in the
; installer: it is taken from the old Control Center on this laptop, a folder that only admins can change.

!define VENDOR_DLL "InsydeDCHU.dll"
!define RUN_KEY "Software\Microsoft\Windows\CurrentVersion\Run"

!macro NSIS_HOOK_POSTINSTALL
  ${If} ${FileExists} "$PROGRAMFILES32\ControlCenter\DCHU\${VENDOR_DLL}"
    CopyFiles /SILENT "$PROGRAMFILES32\ControlCenter\DCHU\${VENDOR_DLL}" "$INSTDIR\${VENDOR_DLL}"
  ${EndIf}
  ${IfNot} ${FileExists} "$INSTDIR\${VENDOR_DLL}"
    MessageBox MB_OK|MB_ICONEXCLAMATION "${VENDOR_DLL} was not found, so the app cannot reach the laptop yet.$\n$\nInstall the old Control Center from Acer and run this installer again, or copy the file to:$\n$INSTDIR" /SD IDOK
  ${EndIf}
  ; "Start with Windows" may still point to an older copy of the app.
  ReadRegStr $R9 HKCU "${RUN_KEY}" "ControlCenter"
  ${If} $R9 != ""
    WriteRegStr HKCU "${RUN_KEY}" "ControlCenter" '"$INSTDIR\${MAINBINARYNAME}.exe" --tray'
  ${EndIf}
!macroend

; An installer that replaces this version runs the uninstaller in its own folder. Started by the user, it runs from a
; temporary copy. Only then is the app really going away; an update keeps the choices made on this laptop.
!macro NSIS_HOOK_PREUNINSTALL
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
