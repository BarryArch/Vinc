@echo off
setlocal

cd /d "%~dp0"

echo Building winc (release)...
call cargo build --release -p winc
if errorlevel 1 (
    echo.
    echo Build failed.
    endlocal
    exit /b 1
)

echo.
echo Build succeeded: target\release\winc.exe
endlocal
