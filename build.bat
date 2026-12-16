@echo off
setlocal

cd /d "%~dp0"

rem Default to the dev profile: fast incremental builds.
rem Pass "release" to build the optimized binary (fat LTO, much slower).
set "PROFILE=%~1"
if /i "%PROFILE%"=="--release" set "PROFILE=release"
if /i not "%PROFILE%"=="release" set "PROFILE=dev"

if /i "%PROFILE%"=="release" (
    set "TARGET=release"
) else (
    set "TARGET=debug"
)

echo Building vinc (%PROFILE%)...
call cargo build --profile %PROFILE% -p winc
if errorlevel 1 (
    echo.
    echo Build failed.
    endlocal
    exit /b 1
)

echo.
echo Build succeeded: target\%TARGET%\vinc.exe
pause
endlocal
