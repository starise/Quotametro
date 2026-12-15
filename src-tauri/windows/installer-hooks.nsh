; Tauri uses the MUI Readme checkbox to create the desktop shortcut.
!define MUI_FINISHPAGE_SHOWREADME_NOTCHECKED

; Tauri removes only the Run entry on uninstall; auto-launch also writes the
; Task Manager override. Keep both on updates, like Tauri does for Run.
!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $UpdateMode <> 1
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run" "${PRODUCTNAME}"
  ${EndIf}
!macroend
