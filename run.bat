@echo off
setlocal

cd /d "%~dp0"

rem Pass "release" as the first argument to run the optimized binary.
rem Remaining arguments are forwarded to the program.
set "PROFILE=%~1"
if /i "%PROFILE%"=="--release" set "PROFILE=release"
if /i not "%PROFILE%"=="release" (
    set "PROFILE=dev"
    set "ARGS=%*"
) else (
    set "ARGS=%2 %3 %4 %5 %6 %7 %8 %9"
)

if /i "%PROFILE%"=="release" (
    set "TARGET=release"
) else (
    set "TARGET=debug"
)

call "%~dp0build.bat" %PROFILE%
if errorlevel 1 (
    endlocal
    exit /b 1
)

echo.
echo Starting vinc (%PROFILE%)...
"target\%TARGET%\vinc.exe" %ARGS%
endlocal
