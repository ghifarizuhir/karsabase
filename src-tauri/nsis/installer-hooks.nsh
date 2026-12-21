; karsabase NSIS installer hooks.
;
; The Windows installer ships karsabase-cli.exe next to karsabase.exe (Tauri
; bundles every Cargo [[bin]] target). These hooks add the install directory to
; PATH on install and remove it on uninstall so `karsabase-cli` works from any
; new terminal without manual PATH setup.
;
; The installer uses Tauri's default `currentUser` install mode, so this updates
; the per-user PATH in HKCU\Environment. If installMode is changed to
; `perMachine`, the system PATH in HKLM is updated instead.

!include "LogicLib.nsh"
!include "WinMessages.nsh"

; Trim leading/trailing spaces, tabs and double quotes from a PATH token.
; Uses $3 as scratch. Labels are suffixed with ID to stay unique per call site.
!macro KARSABASE_TRIM_PATH_TOKEN VAR ID
  kb_trim_lead_${ID}:
    StrCpy $3 ${VAR} 1
    StrCmp $3 " " kb_trim_lead_strip_${ID}
    StrCmp $3 '"' kb_trim_lead_strip_${ID}
    StrCmp $3 "$\t" kb_trim_lead_strip_${ID}
    Goto kb_trim_trail_${ID}
  kb_trim_lead_strip_${ID}:
    StrCpy ${VAR} ${VAR} "" 1
    Goto kb_trim_lead_${ID}
  kb_trim_trail_${ID}:
    StrCpy $3 ${VAR} "" -1
    StrCmp $3 " " kb_trim_trail_strip_${ID}
    StrCmp $3 '"' kb_trim_trail_strip_${ID}
    StrCmp $3 "$\t" kb_trim_trail_strip_${ID}
    Goto kb_trim_done_${ID}
  kb_trim_trail_strip_${ID}:
    StrCpy ${VAR} ${VAR} -1
    Goto kb_trim_trail_${ID}
  kb_trim_done_${ID}:
!macroend

; Adds $INSTDIR to PATH unless an equivalent entry already exists.
; Preserves the REG_EXPAND_SZ value type used by HKCU\Environment\Path.
!macro KARSABASE_DEFINE_ADD_FN NAME ROOT SUBKEY
Function ${NAME}
  Push $0
  Push $1
  Push $2
  Push $3
  Push $4
  Push $5

  ReadRegStr $1 ${ROOT} "${SUBKEY}" "Path"
  StrCmp $1 "" kb_add_empty

  ; Scan existing ";"-separated entries for an exact match (case-insensitive).
  StrCpy $0 "$1;"
kb_add_scan:
  StrCmp $0 "" kb_add_append
  StrCpy $2 ""
  StrLen $5 $0
  StrCpy $4 0
kb_add_char:
  IntCmp $4 $5 kb_add_token kb_add_read kb_add_token
kb_add_read:
  StrCpy $3 $0 1 $4
  IntOp $4 $4 + 1
  StrCmp $3 ";" kb_add_token
  StrCpy $2 "$2$3"
  Goto kb_add_char
kb_add_token:
  StrCpy $0 $0 "" $4
  !insertmacro KARSABASE_TRIM_PATH_TOKEN $2 Add
  StrCmp $2 "" kb_add_scan
  StrCmp $2 "$INSTDIR" kb_add_done
  Goto kb_add_scan

kb_add_empty:
  StrCpy $1 "$INSTDIR"
  Goto kb_add_write

kb_add_append:
  StrCpy $3 $1 "" -1
  StrCmp $3 ";" kb_add_append_dir
  StrCpy $1 "$1;"
kb_add_append_dir:
  StrCpy $1 "$1$INSTDIR"

kb_add_write:
  WriteRegExpandStr ${ROOT} "${SUBKEY}" "Path" "$1"
  ; Notify Explorer and other listeners so new terminals pick up the change.
  SendMessage ${HWND_BROADCAST} ${WM_SETTINGCHANGE} 0 "STR:Environment" /TIMEOUT=5000

kb_add_done:
  Pop $5
  Pop $4
  Pop $3
  Pop $2
  Pop $1
  Pop $0
FunctionEnd
!macroend

; Removes all entries matching $INSTDIR from PATH (case-insensitive).
; Only rewrites the registry value when an entry was actually removed.
!macro KARSABASE_DEFINE_REMOVE_FN NAME ROOT SUBKEY
Function ${NAME}
  Push $0
  Push $1
  Push $2
  Push $3
  Push $4
  Push $5
  Push $6
  Push $7

  ReadRegStr $1 ${ROOT} "${SUBKEY}" "Path"
  StrCmp $1 "" kb_rm_done

  StrCpy $0 "$1;"
  StrCpy $6 ""
  StrCpy $7 0
kb_rm_scan:
  StrCmp $0 "" kb_rm_finish
  StrCpy $2 ""
  StrLen $5 $0
  StrCpy $4 0
kb_rm_char:
  IntCmp $4 $5 kb_rm_token kb_rm_read kb_rm_token
kb_rm_read:
  StrCpy $3 $0 1 $4
  IntOp $4 $4 + 1
  StrCmp $3 ";" kb_rm_token
  StrCpy $2 "$2$3"
  Goto kb_rm_char
kb_rm_token:
  StrCpy $0 $0 "" $4
  !insertmacro KARSABASE_TRIM_PATH_TOKEN $2 Rm
  StrCmp $2 "" kb_rm_scan
  StrCmp $2 "$INSTDIR" kb_rm_matched
  StrCmp $6 "" kb_rm_first
  StrCpy $6 "$6;$2"
  Goto kb_rm_scan
kb_rm_first:
  StrCpy $6 "$2"
  Goto kb_rm_scan
kb_rm_matched:
  StrCpy $7 1
  Goto kb_rm_scan

kb_rm_finish:
  StrCmp $7 "0" kb_rm_done
  WriteRegExpandStr ${ROOT} "${SUBKEY}" "Path" "$6"
  SendMessage ${HWND_BROADCAST} ${WM_SETTINGCHANGE} 0 "STR:Environment" /TIMEOUT=5000

kb_rm_done:
  Pop $7
  Pop $6
  Pop $5
  Pop $4
  Pop $3
  Pop $2
  Pop $1
  Pop $0
FunctionEnd
!macroend

!insertmacro KARSABASE_DEFINE_ADD_FN KarsabaseAddToUserPath HKCU "Environment"
!insertmacro KARSABASE_DEFINE_ADD_FN KarsabaseAddToMachinePath HKLM "SYSTEM\CurrentControlSet\Control\Session Manager\Environment"
!insertmacro KARSABASE_DEFINE_REMOVE_FN un.KarsabaseRemoveFromUserPath HKCU "Environment"
!insertmacro KARSABASE_DEFINE_REMOVE_FN un.KarsabaseRemoveFromMachinePath HKLM "SYSTEM\CurrentControlSet\Control\Session Manager\Environment"

!macro NSIS_HOOK_POSTINSTALL
  !if "${INSTALLMODE}" == "perMachine"
    Call KarsabaseAddToMachinePath
  !else
    Call KarsabaseAddToUserPath
  !endif
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ; Keep PATH intact during updates/uninstalls triggered by the updater.
  ${If} $UpdateMode <> 1
    !if "${INSTALLMODE}" == "perMachine"
      Call un.KarsabaseRemoveFromMachinePath
    !else
      Call un.KarsabaseRemoveFromUserPath
    !endif
  ${EndIf}
!macroend
