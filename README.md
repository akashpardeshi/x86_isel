# CS526 Course Project: Equality Saturation-based Instruction Selection Pass for x86

## How to run
To run our work, simply run the following command in our working directory.
```console
./run_eqsat.sh test.c
```

We have already provided existing code in the <code>test.c</code> file that we know works in order to easily showcase our project's functionality. This code is the same as the example we provided in the Appendix of our report.


### Running with an arbitrary file
If you would like to pass in your own file to be compile, you can run the script as seen above, but pass in <code>file.c</code> instead of <code>test.c</code>

However, there are no guarantees your code will successfully compile, as it may introduce unsupported functionality.

## Last Resort: Re-compilation
Hopefully the script is able to run without any issues. However, if it seems that our C++ parsing file cannot find any LLVM-related items, then we may need to relink. This part is only necessary if a final assembly file is desired; our equality saturation pass should still be able to run and perform instruction selection. Unfortunately, LLVM itself will take a long time to recompile, so if that is undesired and you just want to see the selected instructions, you can simply run:
```console
llvm-project/build/bin/clang -S -O0 -emit-llvm test.c -o test.ll
python3 gen_egraph.py --ir-file=test.ll
cargo run > output.txt
```

<code>output.txt</code> will contain the instructions selected from our equality saturation algorithm. 

However, if the entire compilation process is desired (from input LLVM to assembly), then recompilation of <code>llvm-project</code> will be necessary. Please run the following commands:
```console
cd llvm-project
rm -rf build && mkdir build && cd build
cmake ../llvm -G "Unix Makefiles" -DCMAKE_BUILD_TYPE=Release -DLLVM_ENABLE_PROJECTS="clang" -DLLVM_TARGETS_TO_BUILD="X86" -DCMAKE_OSX_ARCHITECTURES=x86_64 -DCMAKE_OSX_SYSROOT=$(xcrun --show-sdk-path) -DLLVM_ENABLE_ZSTD=OFF -DLLVM_ENABLE_DUMP=ON
make
```

After LLVM finishes building, please go back to the working directory and run the following commands:
```console
cd conversion
rm -rf build && mkdir build && cd build
cmake ..
make
```

After these commands finish executing, you should be able to return to the working directory and run the <code>run_eqsat.sh</code> script in its entirety. 

### If compilation fails

If compilation fails, then it may be troublesome to try and fix. In that case, we recommend just running the following commands: 
```console
llvm-project/build/bin/clang -S -O0 -emit-llvm test.c -o test.ll
python3 gen_egraph.py --ir-file=test.ll
cargo run > output.txt
```

These commands will take in an LLVM IR input file, creates an initial e-graph, and perform equality saturation. This work is the crux of our project and the main thing we want to showcase. 