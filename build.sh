#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
cc=${CC:-x86_64-w64-mingw32-gcc-posix}
mkdir -p target
x86_64-w64-mingw32-windres --preprocessor="$cc" --preprocessor-arg=-E --preprocessor-arg=-xc --preprocessor-arg=-DRC_INVOKED app.rc -O coff -o target/app.res
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER="$cc"
cargo rustc --locked --release --target x86_64-pc-windows-gnu "$@" -- -C link-self-contained=no -C link-arg=-nostdlib -C link-arg=-nostartfiles -C link-arg=-Wl,--entry,entry,--no-insert-timestamp,--dynamicbase,--nxcompat,--high-entropy-va -C link-arg=target/app.res -C link-arg=-lgcc
cp target/x86_64-pc-windows-gnu/release/lidless.exe Lidless.exe
