@echo off
rem Needs Rust (https://rustup.rs) with the default MSVC toolchain. NSIS is only needed for the installers.
rem Usage: build.bat nothing   or   build.bat something
set WHICH=%1
if "%WHICH%"=="" set WHICH=nothing
cargo build --release --no-default-features --features %WHICH% --target-dir target\%WHICH% || exit /b 1
if "%WHICH%"=="nothing" (set NAME=Nothing Browser) else (set NAME=Something Browser)
copy /y "target\%WHICH%\release\browser.exe" "%NAME%.exe" >nul
echo Built "%NAME%.exe"
