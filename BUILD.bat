@echo off
setlocal
cd /d "%~dp0"
echo SwiftTray v1.1.0 - local release candidate build (NO publication)
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0tools\Build-Release-Candidate.ps1" -BuildMSIX
if errorlevel 1 (
    echo [FAILED] No release approved. Review the error above.
    pause
    exit /b 1
)
echo [SUCCESS] Candidate EXE and unsigned Store MSIX built for review.
pause
exit /b 0
