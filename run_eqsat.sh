#!/bin/bash

if [ $# -lt 1 ]; then
    echo "Usage: $0 <source_file.c>"
    exit 1
fi

set -e
set -o pipefail

ROOT_DIR=$(pwd)
SRC_FILE="$1"
LL_FILE="${SRC_FILE%.c}.ll"

echo "----- Generating EGraph -----"

"$ROOT_DIR/llvm-project/build/bin/clang" -S -O0 -emit-llvm  "$SRC_FILE" -o "$LL_FILE"

python3 gen_egraph.py --ir-file="$LL_FILE"

echo "----- Running Equality Saturation -----"

cargo run > "$ROOT_DIR/conversion/egraph_output.txt"

"$ROOT_DIR/llvm-project/build/bin/llc" -stop-before=x86-isel "$LL_FILE" -o "$ROOT_DIR/conversion/before_isel.mir"

echo "----- Creating Machine Instructions from Equality Saturation -----"

cd "$ROOT_DIR/conversion/build"

./emit_mir

cd "$ROOT_DIR"

echo "----- Passing ISel Results to Rest of LLVM Compiler -----"

"$ROOT_DIR/llvm-project/build/bin/llc" -start-after=x86-isel "$ROOT_DIR/conversion/build/out.mir" -o "$ROOT_DIR/out.s"

"$ROOT_DIR/llvm-project/build/bin/clang" "$ROOT_DIR/out.s" -o "$ROOT_DIR/out"
