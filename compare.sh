#!/bin/bash

ROOT_DIR=$(pwd)

"$ROOT_DIR/llvm-project/build/bin/llc" -stop-after=x86-isel "$ROOT_DIR/test.ll" -o "$ROOT_DIR/after_isel.mir"
"$ROOT_DIR/llvm-project/build/bin/llc" -start-after=x86-isel "$ROOT_DIR/after_isel.mir" -o "$ROOT_DIR/reference.s"

diff "$ROOT_DIR/reference.s" "$ROOT_DIR/out.s"