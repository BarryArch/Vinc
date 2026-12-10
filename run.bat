@echo off
setlocal

cd /d "%~dp0"

call "%~dp0build.bat"
if errorlevel 1 (
    endlocal
    exit /b 1
)

echo.
echo Starting winc...
"target\release\winc.exe" %*
endlocal
