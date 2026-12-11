@echo off
setlocal EnableExtensions

cd /d "%~dp0"

set "DEST=D:\Apps\Winc-0.2.441-windows-x64-portable"

if not exist "%DEST%" (
    echo Deploy target not found: %DEST%
    pause
    exit /b 1
)

rem Replacing a running executable fails on Windows, so refuse to deploy while Winc is open.
tasklist /FI "IMAGENAME eq winc.exe" 2>nul | find /I "winc.exe" >nul
if not errorlevel 1 (
    echo Winc is running. Close it before deploying.
    pause
    exit /b 1
)

echo Building winc and winc-pty [release]...
call cargo build --release -p winc -p winc-pty
if errorlevel 1 (
    echo.
    echo Build failed.
    pause
    exit /b 1
)

for %%F in (winc.exe winc-pty.exe) do (
    if not exist "target\release\%%F" (
        echo Missing target\release\%%F
        pause
        exit /b 1
    )
    copy /Y "target\release\%%F" "%DEST%\%%F" >nul
    if errorlevel 1 (
        echo Failed to copy %%F. Is Winc still running?
        pause
        exit /b 1
    )
    echo   replaced %%F
)

if exist "target\x86_64-unknown-linux-musl\release\winc-watch" (
    copy /Y "target\x86_64-unknown-linux-musl\release\winc-watch" "%DEST%\winc-watch" >nul
    echo   replaced winc-watch
)

echo.
echo Deployed to %DEST%
pause
endlocal
