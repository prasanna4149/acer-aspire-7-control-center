; What the installer does besides copying the app. The vendor's DLL and drivers are not in git. A build on a computer
; that has them in `vendor/` packs them into the installer. Without them the build warns, and the installer takes the
; DLL from the old Control Center on the laptop, a folder that only admins can change.

!define VENDOR_DLL "InsydeDCHU.dll"
!define VENDOR_DIR "${__FILEDIR__}\..\vendor"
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
  SetOutPath "$INSTDIR"
  File /nonfatal "${VENDOR_DIR}\${VENDOR_DLL}"
  ${IfNot} ${FileExists} "$INSTDIR\${VENDOR_DLL}"
  ${AndIf} ${FileExists} "$PROGRAMFILES32\ControlCenter\DCHU\${VENDOR_DLL}"
    CopyFiles /SILENT "$PROGRAMFILES32\ControlCenter\DCHU\${VENDOR_DLL}" "$INSTDIR\${VENDOR_DLL}"
  ${EndIf}
  ; The two drivers under the DLL, the second with the service that reports the Fn keys. Only on this laptop, and only
  ; when one of them is missing. $R8 and $R9 still hold the model from before the install.
  ReadRegStr $R6 HKLM "SYSTEM\CurrentControlSet\Services\AcpiBridge" "ImagePath"
  ReadRegStr $R7 HKLM "SYSTEM\CurrentControlSet\Services\CCDCHUService" "ImagePath"
  ${If} $R8 == "${LAPTOP}"
  ${OrIf} $R9 == "${LAPTOP}"
    ${If} $R6 == ""
    ${OrIf} $R7 == ""
      InitPluginsDir
      SetOutPath "$PLUGINSDIR\drivers"
      File /nonfatal /r "${VENDOR_DIR}\drivers\*.*"
      SetOutPath "$INSTDIR"
      ${If} ${FileExists} "$PLUGINSDIR\drivers\*.*"
        ; Sysnative: this installer is 32-bit, and pnputil exists only as 64-bit.
        nsExec::ExecToLog '"$WINDIR\Sysnative\pnputil.exe" /add-driver "$PLUGINSDIR\drivers\*.inf" /subdirs /install'
        Pop $R6
        ${If} $R6 == 3010
          MessageBox MB_OK|MB_ICONINFORMATION "Restart Windows to finish setting up the laptop drivers." /SD IDOK
        ${ElseIf} $R6 != 0
          MessageBox MB_OK|MB_ICONEXCLAMATION "The laptop drivers could not be installed (code $R6). Restart Windows and run this installer again." /SD IDOK
        ${EndIf}
      ${EndIf}
    ${EndIf}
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
