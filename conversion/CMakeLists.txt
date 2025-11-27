cmake_minimum_required(VERSION 3.13)
project(emit_mir)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_OSX_ARCHITECTURES "x86_64")
set(LLVM_USE_STATIC_LIBS ON)
set(LLVM_DIR "${CMAKE_SOURCE_DIR}/../llvm-project/build/lib/cmake/llvm")
set(LLVM_BINARY_DIR "${CMAKE_SOURCE_DIR}/../llvm-project/build")
set(LLVM_MAIN_SRC_DIR "${CMAKE_SOURCE_DIR}/../llvm-project/llvm")


find_package(LLVM REQUIRED CONFIG)

include_directories(
    ${LLVM_INCLUDE_DIRS}
    ${LLVM_BINARY_DIR}/include
    ${LLVM_BINARY_DIR}/lib/Target/X86
    ${LLVM_MAIN_SRC_DIR}/lib/Target/X86
)
link_directories(${LLVM_LIBRARY_DIRS})
add_definitions(${LLVM_DEFINITIONS})

llvm_map_components_to_libnames(llvm_libs
  Core
  Support
  CodeGen
  Target
  MC
  MIRParser
  IRPrinter
  X86
  X86Info
  X86Desc
  X86AsmParser
  AsmPrinter
  AsmPrinter
  Analysis
  ScalarOpts
  TransformUtils
  IRReader
  Passes
  GlobalISel
)

add_executable(emit_mir main.cpp)
target_link_libraries(emit_mir PRIVATE ${llvm_libs})
