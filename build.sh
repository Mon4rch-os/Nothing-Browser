#!/bin/bash
# Cross-compile from Linux (on Windows run build.bat). Usage: ./build.sh nothing|something
export RUSTC_BOOTSTRAP=1
APP=${1:-something}; shift
CARGO_TARGET_DIR=target/$APP cargo build -Zbuild-std=std,panic_abort --target x86_64-pc-windows-gnu --release --no-default-features --features $APP "$@" 2>&1
