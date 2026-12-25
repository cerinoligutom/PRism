; The words and the font of the Windows setup program. Tauri's template includes
; this file before its pages, so what's defined here wins over the defaults.

; The font of Windows itself. NSIS falls back to the one of Windows 2000.
SetFont "Segoe UI" 9

!define MUI_WELCOMEPAGE_TITLE "Welcome to PRism"
!define MUI_WELCOMEPAGE_TEXT "Every GitHub pull request you're involved in, which ones need you, and where.$\r$\n$\r$\nClick Next to choose a folder and install PRism."

!define MUI_FINISHPAGE_TITLE "PRism is installed"
!define MUI_FINISHPAGE_TEXT "It opens with a page where you sign in with GitHub.$\r$\n$\r$\nClick Finish to close Setup."
