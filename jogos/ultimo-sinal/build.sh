#!/bin/sh
set -eu
cd "$(dirname "$0")"
mkdir -p build
"${SJASMPLUS:-sjasmplus}" --raw=build/ultimo-sinal.rom --sym=build/symbols.txt src/main.asm
[ "$(wc -c < build/ultimo-sinal.rom)" -eq 16384 ]
echo 'ROM pronta: build/ultimo-sinal.rom (16 KiB)'
