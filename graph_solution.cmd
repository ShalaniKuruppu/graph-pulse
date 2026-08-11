@echo off
setlocal EnableExtensions

set "SCRIPT_DIR=%~dp0"
set "CARGO_TARGET_DIR=%SCRIPT_DIR%target"
set "BIN=%CARGO_TARGET_DIR%\release\graph-pulse.exe"
set "CARGO=cargo"

where cargo >nul 2>&1
if errorlevel 1 (
  if exist "%USERPROFILE%\.cargo\bin\cargo.exe" (
    set "CARGO=%USERPROFILE%\.cargo\bin\cargo.exe"
  ) else (
    echo Error: Rust toolchain ^(cargo^) is required to build graph_solution.
    echo Install from https://rustup.rs/ and ensure cargo is on PATH.
    exit /b 1
  )
)

if not exist "%BIN%" (
  echo Building graph-pulse ^(release^)...
  "%CARGO%" build --release --manifest-path "%SCRIPT_DIR%Cargo.toml"
  if errorlevel 1 exit /b 1
)

if not exist "%BIN%" (
  echo Error: expected binary at %BIN%
  exit /b 1
)

"%BIN%" %*
