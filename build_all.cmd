@echo off
setlocal
cd /d "%~dp0"
title Frappe Express - compilation
echo ============================================================
echo   FRAPPE EXPRESS - compilation de l'executable et du setup
echo ============================================================
echo.

where cargo >nul 2>nul
if errorlevel 1 (
  echo [ERREUR] Rust ^(cargo^) est introuvable. Installez-le depuis https://rustup.rs
  echo          puis rouvrez cette fenetre.
  goto :fin_erreur
)

rem --- Version lue dans Cargo.toml (source unique du numero de version)
set "VER="
for /f "tokens=2 delims==" %%v in ('findstr /b /c:"version" Cargo.toml') do if not defined VER set "VER=%%v"
set "VER=%VER:"=%"
set "VER=%VER: =%"
echo Version : %VER%
echo.

echo [1/3] Tests unitaires...
cargo test --release --quiet
if errorlevel 1 (
  echo [ERREUR] Des tests unitaires ont echoue.
  goto :fin_erreur
)

echo.
echo [2/3] Compilation de l'executable ^(mode Release^)...
cargo build --release
if errorlevel 1 (
  echo [ERREUR] La compilation Rust a echoue.
  goto :fin_erreur
)
if not exist dist mkdir dist
copy /y "target\release\FrappeExpress.exe" "dist\FrappeExpress.exe" >nul

echo.
echo [3/3] Creation de l'installateur ^(Inno Setup^)...
call :trouver_iscc
if not defined ISCC (
  echo [ATTENTION] ISCC.exe ^(compilateur Inno Setup^) introuvable. Emplacements consultes :
  echo             - variable ISCC_PATH, registre ^(Inno Setup 7 et 6^), association des .iss,
  echo             - Program Files, Program Files ^(x86^), %%LocalAppData%%\Programs, PATH.
  echo             Solution : indiquez le chemin puis relancez, par exemple :
  echo               set "ISCC_PATH=D:\Outils\Inno Setup 7\ISCC.exe"
  echo               build_all.cmd
  echo             ou ouvrez setup.iss dans Inno Setup et compilez-le ^(Ctrl+F9^).
  echo             L'executable seul est dans dist\.
  goto :fin_ok
)
echo Inno Setup : %ISCC%
"%ISCC%" /Q /DAppVersion=%VER% setup.iss
if errorlevel 1 (
  echo [ERREUR] La creation de l'installateur a echoue.
  goto :fin_erreur
)

:fin_ok
echo.
echo ============================================================
echo   TERMINE - version %VER%
echo   Executable   : dist\FrappeExpress.exe
if defined ISCC echo   Installateur : dist\FrappeExpress-Setup-%VER%.exe
echo ============================================================
echo.
pause
exit /b 0

:fin_erreur
echo.
pause
exit /b 1

rem ---------------------------------------------------------------------------
rem Recherche du compilateur Inno Setup (ISCC.exe), du plus precis au plus general
:trouver_iscc
set "ISCC="
if defined ISCC_PATH if exist "%ISCC_PATH%" set "ISCC=%ISCC_PATH%"
if defined ISCC goto :eof
rem 1. Registre : dossier d'installation inscrit par l'installeur d'Inno Setup
for %%v in (7 6) do (
  for %%r in ("HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Inno Setup %%v_is1" "HKLM\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\Inno Setup %%v_is1" "HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Inno Setup %%v_is1") do (
    if not defined ISCC (
      for /f "tokens=2,*" %%a in ('reg query %%r /v InstallLocation 2^>nul ^| findstr /i "InstallLocation"') do (
        if exist "%%~b\ISCC.exe" set "ISCC=%%~b\ISCC.exe"
        if exist "%%~bISCC.exe" set "ISCC=%%~bISCC.exe"
      )
    )
  )
)
if defined ISCC goto :eof
rem 2. Association des fichiers .iss (dossier de Compil32.exe)
for /f "tokens=2,*" %%a in ('reg query "HKCR\InnoSetupScriptFile\shell\open\command" /ve 2^>nul ^| findstr /i "Compil32"') do (
  for %%x in (%%b) do (
    if /i "%%~nxx"=="Compil32.exe" if exist "%%~dpxISCC.exe" set "ISCC=%%~dpxISCC.exe"
  )
)
if defined ISCC goto :eof
rem 3. Dossiers habituels
set "PF86=%ProgramFiles(x86)%"
for %%d in ("%ProgramFiles%" "%PF86%" "%LocalAppData%\Programs") do (
  for %%v in (7 6) do (
    if not defined ISCC if exist "%%~d\Inno Setup %%v\ISCC.exe" set "ISCC=%%~d\Inno Setup %%v\ISCC.exe"
  )
)
if defined ISCC goto :eof
rem 4. PATH
for /f "delims=" %%p in ('where ISCC.exe 2^>nul') do if not defined ISCC set "ISCC=%%p"
goto :eof
