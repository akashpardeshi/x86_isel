#include "llvm/CodeGen/MachineFunction.h"
#include "llvm/CodeGen/MachineModuleInfo.h"
#include "llvm/CodeGen/MachineInstrBuilder.h"
#include "llvm/CodeGen/MachineFrameInfo.h"
#include "llvm/CodeGen/TargetInstrInfo.h"
#include "llvm/CodeGen/TargetRegisterInfo.h"
#include "llvm/CodeGen/TargetSubtargetInfo.h"
#include "llvm/CodeGen/MIRPrinter.h"
#include "llvm/CodeGen/MIRParser/MIRParser.h"
#include "llvm/MC/TargetRegistry.h"
#include "llvm/Support/TargetSelect.h"
#include "llvm/Target/TargetMachine.h"
#include "llvm/Target/TargetOptions.h"
//#include "llvm/Target/TargetLowering.h"
//#include "llvm/Target/X86/X86TargetMachine.h"
#include "X86InstrInfo.h"
#include "llvm/Passes/PassBuilder.h"
#include "llvm/IR/PassManager.h"
#include "llvm/IR/Verifier.h"
#include "llvm/IRPrinter/IRPrintingPasses.h"
#include "llvm/IR/LLVMContext.h"
#include "llvm/IR/Module.h"
#include "llvm/IR/Function.h"
#include "llvm/IR/IRBuilder.h"
#include "llvm/IR/Type.h"
#include "llvm/Support/CommandLine.h"
#include "llvm/Support/FileSystem.h"
#include "llvm/Support/FormattedStream.h"
#include "llvm/Support/JSON.h"
#include "llvm/Support/raw_ostream.h"

#include <fstream> 
#include <sstream>
#include <string>
#include <regex>

using namespace llvm;

std::map<std::string, int> StackMap;
std::map<std::string, Register> RegMap;
std::map<std::string, MachineBasicBlock*> BBMap;
std::vector<std::string> lines;
std::vector<Register> functionLiveIns;

Register parseReg(const std::string &str) {
  if (str == "$noreg") return Register(0);

  if (str == "$rax") return X86::RAX;
  if (str == "$rbx") return X86::RBX;
  if (str == "$rcx") return X86::RCX;
  if (str == "$rdx") return X86::RDX;
  if (str == "$rsi") return X86::RSI;
  if (str == "$rdi") return X86::RDI;
  if (str == "$rbp") return X86::RBP;
  if (str == "$rsp") return X86::RSP;
  if (str == "$r8")  return X86::R8;
  if (str == "$r9")  return X86::R9;
  if (str == "$r10")  return X86::R10;
  if (str == "$r11")  return X86::R11;
  if (str == "$r12")  return X86::R12;
  if (str == "$r13")  return X86::R13;
  if (str == "$r14")  return X86::R14;
  if (str == "$r15")  return X86::R15;

  // X86 32-bit general-purpose registers
  if (str == "$eax") return X86::EAX;
  if (str == "$ebx") return X86::EBX;
  if (str == "$ecx") return X86::ECX;
  if (str == "$edx") return X86::EDX;
  if (str == "$esi") return X86::ESI;
  if (str == "$edi") return X86::EDI;
  if (str == "$ebp") return X86::EBP;
  if (str == "$esp") return X86::ESP;
  if (str == "$r8d")  return X86::R8D;
  if (str == "$r9d")  return X86::R9D;
  if (str == "$r10d")  return X86::R10D;
  if (str == "$r11d")  return X86::R11D;
  if (str == "$r12d")  return X86::R12D;
  if (str == "$r13d")  return X86::R13D;
  if (str == "$r14d")  return X86::R14D;
  if (str == "$r15d")  return X86::R15D;

  // 8-bit registers
  if (str == "$al")  return X86::AL;
  if (str == "$ah")  return X86::AH;
  if (str == "$bl")  return X86::BL;
  if (str == "$bh")  return X86::BH;
  if (str == "$cl")  return X86::CL;
  if (str == "$ch")  return X86::CH;
  if (str == "$dl")  return X86::DL;
  if (str == "$dh")  return X86::DH;
  if (str == "$sil") return X86::SIL;
  if (str == "$dil") return X86::DIL;
  if (str == "$bpl") return X86::BPL;
  if (str == "$spl") return X86::SPL;
  if (str == "$r8b") return X86::R8B;
  if (str == "$r9b") return X86::R9B;
  if (str == "$r10b") return X86::R10B;
  if (str == "$r11b") return X86::R11B;
  if (str == "$r12b") return X86::R12B;
  if (str == "$r13b") return X86::R13B;
  if (str == "$r14b") return X86::R14B;
  if (str == "$r15b") return X86::R15B;

  if (RegMap.count(str)) return RegMap[str];

  return Register(0);
}

void getLiveIns(std::string regs, MachineFunction &MF) {
  std::stringstream ss(regs);
  std::string reg;
  while (std::getline(ss, reg, ',')) {
    size_t start = reg.find_first_not_of(" \t");
    size_t end = reg.find_last_not_of(" \t");
    if (start != std::string::npos && end != std::string::npos) {
      reg = reg.substr(start, end - start + 1);
    }
    functionLiveIns.push_back(parseReg(reg));
  }
}

Register getVirtReg(MachineFunction &MF, const std::string &name) {
  auto &MRI = MF.getRegInfo();
  if (RegMap.count(name)) {
    // this register already exists, grab it
    return RegMap[name];
  } else {
    //this register doesn't exist yet, create it
    const TargetRegisterClass *RC = &X86::GR32RegClass;
    if (name.find(":gr8") != std::string::npos) {
      RC = &X86::GR8RegClass;
    } else if (name.find(":gr64") != std::string::npos) {
      if (name.find("_nosp") != std::string::npos) {
        RC = &X86::GR64_NOSPRegClass;
      } else {
        RC = &X86::GR64RegClass;
      }
    }

    Register reg = MRI.createVirtualRegister(RC);
    RegMap[name] = reg;
    return reg;
  }
}

MachineBasicBlock *getMBB(MachineFunction &MF, const std::string &label) {
  if (BBMap.count(label)) {
    return BBMap[label];
  } else {
    auto *MBB = MF.CreateMachineBasicBlock();
    BBMap[label] = MBB;
    MF.push_back(MBB);
    return MBB;
  }
}

void discoverMBBs(size_t start, size_t end, MachineFunction &MF) {
  for (size_t i = start; i < end; ++i) {
    std::string line = lines[i];

    std::istringstream iss(line);
    std::string token;
    iss >> token;

    if (token.size() > 3 && token.substr(0, 3) == "bb." && token.back() == ':') {
      std::string label = token.substr(0, token.size() - 1);
      getMBB(MF, label);
    }    
  }

  // add live-ins after MBBs are created since we need to add them to the first entry MBB, not the MF itself
  MachineBasicBlock* EntryMBB = &MF.front();
  for (size_t i = 0; i < functionLiveIns.size(); ++i) {
    EntryMBB->addLiveIn(functionLiveIns[i]);
  }
}

void parse(size_t start, size_t end, MachineFunction &MF, const TargetInstrInfo &TII, Module &M) {
  MachineBasicBlock *CurMBB = nullptr;
  bool unconditionalInCurMBB = false;
  bool returnValue = false;
  std::vector<std::string> successors;
  auto &MFI = MF.getFrameInfo();

  for (size_t i = start; i < end; ++i) {
    std::string line = lines[i];
    std::istringstream iss(line);
    std::string token;
    iss >> token;

    // Stack object line
    if (token.find("%stack.") == 0) {
      int size;
      iss >> size;
      Align alignment = size >= 16 ? Align(16) : 
                        size >= 8 ? Align(8) :
                        size >= 4 ? Align(4) :
                        size >= 2 ? Align(2) :
                                    Align(1);
      int FI = MFI.CreateStackObject(size, alignment, false);
      StackMap[token] = FI;
      continue;
    }

    // Handle basic blocks
    if (token.size() > 3 && token.substr(0, 3) == "bb." && token.back() == ':') {
      std::string label = token.substr(0, token.size() - 1);
      if (CurMBB != nullptr && !unconditionalInCurMBB && !std::count(successors.begin(), successors.end(), label)) {
        CurMBB->addSuccessor(getMBB(MF, label));
      }
      CurMBB = getMBB(MF, label);
      successors.clear();
      unconditionalInCurMBB = false;
      continue;
    }

    // Handle destination register
    std::string destReg;
    std::string opcode;
    if (token[0] == '%') {
      destReg = token;
      iss >> token;
      iss >> opcode;
    } else if (token[0] == '$') {
      destReg = token;
      iss >> token;
      iss >> opcode;
    } else {
      opcode = token;
    }

    // Handle instructions
    if (opcode == "MOV64mi32") {
      std::string base;
      int scale, disp, imm;
      std::string indexRegStr;
      iss >> base >> scale >> indexRegStr >> disp >> imm;

      Register Rbase = parseReg(base);
      BuildMI(CurMBB, DebugLoc(), TII.get(X86::MOV64mi32))
        .addReg(Rbase)
        .addImm(scale)
        .addReg(parseReg(indexRegStr))
        .addImm(disp)
        .addReg(0)
        .addImm(imm);
    } else if (opcode == "MOV32mi") {
      std::string stack; 
      int scale, disp, imm;
      std::string indexRegStr;
      iss >> stack >> scale >> indexRegStr >> disp >> imm;
      int FI = StackMap[stack];
      BuildMI(CurMBB, DebugLoc(), TII.get(X86::MOV32mi))
        .addFrameIndex(FI).addImm(scale).addReg(parseReg(indexRegStr)).addImm(disp).addReg(0)
        .addImm(imm);
    } else if (opcode == "MOV8mi") {
      std::string stack; 
      int scale, disp, imm;
      std::string indexRegStr;
      iss >> stack >> scale >> indexRegStr >> disp >> imm;
      int FI = StackMap[stack];
      BuildMI(CurMBB, DebugLoc(), TII.get(X86::MOV8mi))
        .addFrameIndex(FI).addImm(scale).addReg(parseReg(indexRegStr)).addImm(disp).addReg(0)
        .addImm(imm);
    } else if (opcode == "MOV64ri") {
      std::string immToken;
      int imm;
      iss >> immToken;
      Register Rdest = getVirtReg(MF, destReg);

      if (immToken[0] == '@') {
        GlobalValue *GV = MF.getFunction().getParent()->getNamedValue(immToken.substr(1));
        BuildMI(CurMBB, DebugLoc(), TII.get(X86::LEA64r), Rdest)
          .addReg(X86::RIP)
          .addImm(1)
          .addReg(0)
          .addGlobalAddress(GV)
          .addReg(0);
          
      } else {
        imm = std::stoi(immToken);
        BuildMI(CurMBB, DebugLoc(), TII.get(X86::MOV64ri), Rdest)
          .addImm(imm);
      }
    } else if (opcode == "MOV32ri") {
      int imm;
      iss >> imm;
      Register Rdest = getVirtReg(MF, destReg);
      BuildMI(CurMBB, DebugLoc(), TII.get(X86::MOV32ri), Rdest)
        .addImm(imm);
    } else if (opcode == "MOV8ri") {
      int imm;
      iss >> imm;
      Register Rdest = parseReg(destReg);
      if (!Rdest) {
        Rdest = getVirtReg(MF, destReg);
      }
      BuildMI(CurMBB, DebugLoc(), TII.get(X86::MOV8ri), Rdest)
        .addImm(imm);
    } else if (opcode == "MOV64mr") {
      std::string base, src, dispToken;
      int scale, disp;
      std::string indexRegStr, global;
      iss >> base >> scale >> indexRegStr >> dispToken >> src;

      MachineInstrBuilder MIB = BuildMI(CurMBB, DebugLoc(), TII.get(X86::MOV64mr));
      Register Rsrc = parseReg(src);
      if (std::isdigit(dispToken[0]) || dispToken[0] == '-') {
        disp = std::stoi(dispToken);
        if (base.find("%stack.") == 0) {
          int FI = StackMap[base];
          MIB.addFrameIndex(FI)
            .addImm(scale)
            .addReg(parseReg(indexRegStr))
            .addImm(disp);
        } else if (base[0] == '@') {
          GlobalValue *GV = MF.getFunction().getParent()->getNamedValue(base.substr(1));
          MIB.addReg(X86::RIP)
            .addImm(scale)
            .addReg(parseReg(indexRegStr))
            .addGlobalAddress(GV);
        } else {
          Register baseReg = getVirtReg(MF, base);
          MIB.addReg(baseReg)
            .addImm(scale)
            .addReg(parseReg(indexRegStr))
            .addImm(disp);
        }
      } else {
        global = dispToken;
        GlobalValue *GV = MF.getFunction().getParent()->getNamedValue(global.substr(1));
        MIB.addReg(X86::RIP)
          .addImm(scale)
          .addReg(0)
          .addGlobalAddress(GV);
      }
      MIB.addReg(0)
        .addReg(Rsrc);
    } else if (opcode == "MOV32mr") {
      std::string base, src;
      int scale, disp;
      std::string indexRegStr;
      iss >> base >> scale >> indexRegStr >> disp >> src;
      Register Rsrc = getVirtReg(MF, src);

      MachineInstrBuilder MIB = BuildMI(CurMBB, DebugLoc(), TII.get(X86::MOV32mr));

      if (base.find("%stack.") == 0) {
        int FI = StackMap[base];
        MIB.addFrameIndex(FI)
          .addImm(scale)
          .addReg(parseReg(indexRegStr))
          .addImm(disp);
      } else if (base[0] == '@') {
        GlobalValue *GV = MF.getFunction().getParent()->getNamedValue(base.substr(1));
        MIB.addReg(X86::RIP)
          .addImm(scale)
          .addReg(parseReg(indexRegStr))
          .addGlobalAddress(GV);
      } else {
        Register baseReg = getVirtReg(MF, base);
        MIB.addReg(baseReg)
          .addImm(scale)
          .addReg(parseReg(indexRegStr))
          .addImm(disp);
      }
      MIB.addReg(0)
        .addReg(Rsrc);
    } else if (opcode == "MOV8mr") {
      std::string base, src;
      int scale, disp;
      std::string indexRegStr;
      iss >> base >> scale >> indexRegStr >> disp >> src;
      Register Rsrc = getVirtReg(MF, src);

      MachineInstrBuilder MIB = BuildMI(CurMBB, DebugLoc(), TII.get(X86::MOV8mr));

      if (base.find("%stack.") == 0) {
        int FI = StackMap[base];
        MIB.addFrameIndex(FI)
          .addImm(scale)
          .addReg(parseReg(indexRegStr))
          .addImm(disp);
      } else if (base[0] == '@') {
        GlobalValue *GV = MF.getFunction().getParent()->getNamedValue(base.substr(1));
        MIB.addReg(X86::RIP)
          .addImm(scale)
          .addReg(parseReg(indexRegStr))
          .addGlobalAddress(GV);
      } else {
        Register baseReg = getVirtReg(MF, base);
        MIB.addReg(baseReg)
          .addImm(scale)
          .addReg(parseReg(indexRegStr))
          .addImm(disp);
      }
      MIB.addReg(0)
        .addReg(Rsrc);
    } else if (opcode == "MOV64rm") {
      std::string stack, dispToken;
      int scale, disp;
      std::string indexRegStr;
      iss >> stack >> scale >> indexRegStr >> dispToken;
      Register Rdest = getVirtReg(MF, destReg);

      MachineInstrBuilder MIB = BuildMI(CurMBB, DebugLoc(), TII.get(X86::MOV64rm), Rdest);

      if (stack.find("%stack.") == 0) {
        int FI = StackMap[stack];
        disp = std::stoi(dispToken);
        MIB.addFrameIndex(FI)
          .addImm(scale)
          .addReg(parseReg(indexRegStr))
          .addImm(disp)
          .addReg(0);
      } else if (stack[0] == '%') {
        Register Rsrc = getVirtReg(MF, stack);
        disp = std::stoi(dispToken);
        MIB.addReg(Rsrc)
          .addImm(scale)
          .addReg(parseReg(indexRegStr))
          .addImm(disp)
          .addReg(0);
      } else if (stack[0] == '@') {
        GlobalValue *GV = MF.getFunction().getParent()->getNamedValue(stack.substr(1));
        MIB.addReg(X86::RIP)
          .addImm(scale)
          .addReg(parseReg(indexRegStr))
          .addGlobalAddress(GV)
          .addReg(0);
      } else {
        GlobalValue *GV = MF.getFunction().getParent()->getNamedValue(dispToken.substr(1));
        MIB.addReg(X86::RIP)
          .addImm(scale)
          .addReg(parseReg(indexRegStr))
          .addGlobalAddress(GV)
          .addReg(0);
      }
    } else if (opcode == "MOV32rm") {
      std::string base;
      int scale, disp;
      std::string indexRegStr;
      iss >> base >> scale >> indexRegStr >> disp;
      Register Rdest = getVirtReg(MF, destReg);

      MachineInstrBuilder MIB = BuildMI(CurMBB, DebugLoc(), TII.get(X86::MOV32rm), Rdest);
      if (base.find("%stack.") == 0) {
        int FI = StackMap[base];
        MIB.addFrameIndex(FI)
          .addImm(scale)
          .addReg(parseReg(indexRegStr))
          .addImm(disp)
          .addReg(0);
      } else if (base[0] == '@') {
        GlobalValue *GV = MF.getFunction().getParent()->getNamedValue(base.substr(1));
        MIB.addReg(X86::RIP)
          .addImm(scale)
          .addReg(parseReg(indexRegStr))
          .addGlobalAddress(GV)
          .addReg(0);
      } else {
        Register baseReg = getVirtReg(MF, base);
        MIB.addReg(baseReg)
          .addImm(scale)
          .addReg(parseReg(indexRegStr))
          .addImm(disp)
          .addReg(0);
      }
    } else if (opcode == "MOV8rm") {
      std::string base;
      int scale, disp;
      std::string indexRegStr;
      iss >> base >> scale >> indexRegStr >> disp;
      Register Rdest = getVirtReg(MF, destReg);

      MachineInstrBuilder MIB = BuildMI(CurMBB, DebugLoc(), TII.get(X86::MOV8rm), Rdest);
      if (base.find("%stack.") == 0) {
        int FI = StackMap[base];
        MIB.addFrameIndex(FI)
          .addImm(scale)
          .addReg(parseReg(indexRegStr))
          .addImm(disp)
          .addReg(0);
      } else {
        Register baseReg = getVirtReg(MF, base);
        MIB.addReg(baseReg)
          .addImm(scale)
          .addReg(parseReg(indexRegStr))
          .addImm(disp)
          .addReg(0);
      }
    } else if (opcode == "LEA64r") {
      std::string base;
      int scale, disp;
      std::string indexRegStr;
      iss >> base >> scale >> indexRegStr >> disp;

      Register Rdest = getVirtReg(MF, destReg);
      MachineInstrBuilder MIB = BuildMI(CurMBB, DebugLoc(), TII.get(X86::LEA64r), Rdest);
      if (base.find("%stack.") == 0) {
        int FI = StackMap[base];
        MIB.addFrameIndex(FI)
          .addImm(scale)
          .addReg(parseReg(indexRegStr))
          .addImm(disp)
          .addReg(0);
      } else {
        Register Rbase = getVirtReg(MF, base);        
        MIB.addReg(Rbase)
          .addImm(scale)
          .addReg(parseReg(indexRegStr))
          .addImm(disp)
          .addReg(0);
      }
    } else if (opcode == "MOV32r0") {
      Register Rdest = getVirtReg(MF, destReg);
      BuildMI(CurMBB, DebugLoc(), TII.get(X86::MOV32r0), Rdest);
    } else if (opcode == "MOVSX32rm8") {
      std::string stack;
      int scale, disp;
      std::string indexRegStr;
      iss >> stack >> scale >> indexRegStr >> disp;

      int FI = StackMap[stack];
      Register Rdest = getVirtReg(MF, destReg);
      BuildMI(CurMBB, DebugLoc(), TII.get(X86::MOVSX32rm8), Rdest)
        .addFrameIndex(FI)
        .addImm(scale)
        .addReg(parseReg(indexRegStr))
        .addImm(disp)
        .addReg(0);
    } else if (opcode == "MOVSX64rm32") {
      std::string stack;
      int scale, disp;
      std::string indexRegStr;
      iss >> stack >> scale >> indexRegStr >> disp;

      int FI = StackMap[stack];
      Register Rdest = getVirtReg(MF, destReg);
      BuildMI(CurMBB, DebugLoc(), TII.get(X86::MOVSX64rm32), Rdest)
        .addFrameIndex(FI)
        .addImm(scale)
        .addReg(parseReg(indexRegStr))
        .addImm(disp)
        .addReg(0);
    } else if (opcode == "MOVSX64rr32") {
      std::string src;
      iss >> src;

      Register Rsrc = getVirtReg(MF, src);
      Register Rdest = getVirtReg(MF, destReg);
      BuildMI(CurMBB, DebugLoc(), TII.get(X86::MOVSX64rr32), Rdest)
        .addReg(Rsrc);
    } else if (opcode == "MOVZX64rr8") {
      std::string src;
      iss >> src;

      Register Rsrc = getVirtReg(MF, src);
      Register Rdest = getVirtReg(MF, destReg);
      BuildMI(CurMBB, DebugLoc(), TII.get(X86::MOVSX64rr8), Rdest)
        .addReg(Rsrc);
    } else if (opcode == "MOVZX32rm8") {
      std::string stack;
      int scale, disp;
      std::string indexRegStr;
      iss >> stack >> scale >> indexRegStr >> disp;

      int FI = StackMap[stack];
      Register Rdest = getVirtReg(MF, destReg);
      BuildMI(CurMBB, DebugLoc(), TII.get(X86::MOVZX32rm8), Rdest)
        .addFrameIndex(FI)
        .addImm(scale)
        .addReg(parseReg(indexRegStr))
        .addImm(disp)
        .addReg(0);
    }
    else if (opcode == "MOVZX32rr8") {
      std::string src;
      iss >> src;

      Register Rsrc = getVirtReg(MF, src);
      Register Rdest = getVirtReg(MF, destReg);
      BuildMI(CurMBB, DebugLoc(), TII.get(X86::MOVSX32rr8), Rdest)
        .addReg(Rsrc);
    } else if (opcode == "ADD32ri") {
      std::string src; int imm;
      iss >> src >> imm;
      Register Rsrc = getVirtReg(MF, src);
      Register Rdest = getVirtReg(MF, destReg);
      BuildMI(CurMBB, DebugLoc(), TII.get(X86::ADD32ri), Rdest)
        .addReg(Rsrc)
        .addImm(imm);
    } else if (opcode == "ADD8ri") {
      std::string src; int imm;
      iss >> src >> imm;
      Register Rsrc = getVirtReg(MF, src);
      Register Rdest = getVirtReg(MF, destReg);
      BuildMI(CurMBB, DebugLoc(), TII.get(X86::ADD8ri), Rdest)
        .addReg(Rsrc)
        .addImm(imm);
    } else if (opcode == "ADD32rm") {
      std::string lhs, src;
      int scale, disp;
      std::string indexRegStr;
      iss >> lhs >> src >> scale >> indexRegStr >> disp;
      Register Rlhs = getVirtReg(MF, lhs);
      Register Rdest = getVirtReg(MF, destReg);

      MachineInstrBuilder MIB = BuildMI(CurMBB, DebugLoc(), TII.get(X86::ADD32rm), Rdest).addReg(Rlhs);
      if (src.find("%stack.") == 0) {
        int FI = StackMap[src];
        MIB.addFrameIndex(FI)
          .addImm(scale)
          .addReg(parseReg(indexRegStr))
          .addImm(disp)
          .addReg(0);
      } else if (src[0] == '@') {
        GlobalValue *GV = MF.getFunction().getParent()->getNamedValue(src.substr(1));
        MIB.addReg(X86::RIP)
          .addImm(scale)
          .addReg(parseReg(indexRegStr))
          .addGlobalAddress(GV)
          .addReg(0);
      } else {
        Register Rsrc = getVirtReg(MF, src);
        MIB.addReg(Rsrc)
          .addImm(scale)
          .addReg(parseReg(indexRegStr))
          .addImm(disp)
          .addReg(0);
      }
    } else if (opcode == "ADD64rm") {
      std::string lhs, src;
      int scale, disp;
      std::string indexRegStr;
      iss >> lhs >> src >> scale >> indexRegStr >> disp;
      Register Rlhs = getVirtReg(MF, lhs);
      Register Rdest = getVirtReg(MF, destReg);

      MachineInstrBuilder MIB = BuildMI(CurMBB, DebugLoc(), TII.get(X86::ADD64rm), Rdest).addReg(Rlhs);
      if (src.find("%stack.") == 0) {
        int FI = StackMap[src];
        MIB.addFrameIndex(FI)
          .addImm(scale)
          .addReg(parseReg(indexRegStr))
          .addImm(disp)
          .addReg(0);
      } else if (src[0] == '@') {
        GlobalValue *GV = MF.getFunction().getParent()->getNamedValue(src.substr(1));
        MIB.addReg(X86::RIP)
          .addImm(scale)
          .addReg(parseReg(indexRegStr))
          .addGlobalAddress(GV)
          .addReg(0);
      } else {
        Register Rsrc = getVirtReg(MF, src);
        MIB.addReg(Rsrc)
          .addImm(scale)
          .addReg(parseReg(indexRegStr))
          .addImm(disp)
          .addReg(0);
      }
    } else if (opcode == "ADD64rr") {
      std::string op1, op2;
      iss >> op1 >> op2;
      Register Rop1 = getVirtReg(MF, op1);
      Register Rop2 = getVirtReg(MF, op2);
      Register Rdest = getVirtReg(MF, destReg);
      BuildMI(CurMBB, DebugLoc(), TII.get(X86::ADD64rr), Rdest)
        .addReg(Rop1)
        .addReg(Rop2);
    } else if (opcode == "ADD32rr") {
      std::string op1, op2;
      iss >> op1 >> op2;
      Register Rop1 = getVirtReg(MF, op1);
      Register Rop2 = getVirtReg(MF, op2);
      Register Rdest = getVirtReg(MF, destReg);
      BuildMI(CurMBB, DebugLoc(), TII.get(X86::ADD32rr), Rdest)
        .addReg(Rop1)
        .addReg(Rop2);
    } else if (opcode == "ADD64ri32") {
      std::string src;
      int imm;
      iss >> src >> imm;
      Register Rsrc = getVirtReg(MF, src);
      Register Rdest = getVirtReg(MF, destReg);
      BuildMI(CurMBB, DebugLoc(), TII.get(X86::ADD64ri32), Rdest)
        .addReg(Rsrc)
        .addImm(imm);
    } else if (opcode == "SUB32ri") {
      std::string src; int imm;
      iss >> src >> imm;
      Register Rsrc = getVirtReg(MF, src);
      Register Rdest = getVirtReg(MF, destReg);
      BuildMI(CurMBB, DebugLoc(), TII.get(X86::SUB32ri), Rdest)
        .addReg(Rsrc)
        .addImm(imm);
    } else if (opcode == "SUB32rm") {
      std::string lhs, src;
      int scale, disp;
      std::string indexRegStr;
      iss >> lhs >> src >> scale >> indexRegStr >> disp;
      Register Rlhs = getVirtReg(MF, lhs);
      Register Rdest = getVirtReg(MF, destReg);

      MachineInstrBuilder MIB = BuildMI(CurMBB, DebugLoc(), TII.get(X86::SUB32rm), Rdest).addReg(Rlhs);
      if (src.find("%stack.") == 0) {
        int FI = StackMap[src];
        MIB.addFrameIndex(FI)
          .addImm(scale)
          .addReg(parseReg(indexRegStr))
          .addImm(disp)
          .addReg(0);
      } else if (src[0] == '@') {
        GlobalValue *GV = MF.getFunction().getParent()->getNamedValue(src.substr(1));
        MIB.addReg(X86::RIP)
          .addImm(scale)
          .addReg(parseReg(indexRegStr))
          .addGlobalAddress(GV)
          .addReg(0);
      } else {
        Register Rsrc = getVirtReg(MF, src);
        MIB.addReg(Rsrc)
          .addImm(scale)
          .addReg(parseReg(indexRegStr))
          .addImm(disp)
          .addReg(0);
      }
    } else if (opcode == "AND32ri") {
      std::string src; int imm;
      iss >> src >> imm;
      Register Rsrc = getVirtReg(MF, src);
      Register Rdest = getVirtReg(MF, destReg);
      BuildMI(CurMBB, DebugLoc(), TII.get(X86::AND32ri), Rdest)
        .addReg(Rsrc)
        .addImm(imm);
    } else if (opcode == "AND8ri") {
      std::string src; int imm;
      iss >> src >> imm;
      Register Rsrc = getVirtReg(MF, src);
      Register Rdest = getVirtReg(MF, destReg);
      BuildMI(CurMBB, DebugLoc(), TII.get(X86::AND8ri), Rdest)
        .addReg(Rsrc)
        .addImm(imm);
    } else if (opcode == "AND64ri32") {
      std::string src; int imm;
      iss >> src >> imm;
      Register Rsrc = getVirtReg(MF, src);
      Register Rdest = getVirtReg(MF, destReg);
      BuildMI(CurMBB, DebugLoc(), TII.get(X86::AND64ri32), Rdest)
        .addReg(Rsrc)
        .addImm(imm);
    } else if (opcode == "AND32rm") {
      std::string lhs, src;
      int scale, disp;
      std::string indexRegStr;
      iss >> lhs >> src >> scale >> indexRegStr >> disp;
      Register Rlhs = getVirtReg(MF, lhs);
      Register Rdest = getVirtReg(MF, destReg);

      MachineInstrBuilder MIB = BuildMI(CurMBB, DebugLoc(), TII.get(X86::AND32rm), Rdest).addReg(Rlhs);
      if (src.find("%stack.") == 0) {
        int FI = StackMap[src];
        MIB.addFrameIndex(FI)
          .addImm(scale)
          .addReg(parseReg(indexRegStr))
          .addImm(disp)
          .addReg(0);
      } else if (src[0] == '@') {
        GlobalValue *GV = MF.getFunction().getParent()->getNamedValue(src.substr(1));
        MIB.addReg(X86::RIP)
          .addImm(scale)
          .addReg(parseReg(indexRegStr))
          .addGlobalAddress(GV)
          .addReg(0);
      } else {
        Register Rsrc = getVirtReg(MF, src);
        MIB.addReg(Rsrc)
          .addImm(scale)
          .addReg(parseReg(indexRegStr))
          .addImm(disp)
          .addReg(0);
      }
    } else if (opcode == "AND64rm") {
      std::string lhs, src;
      int scale, disp;
      std::string indexRegStr;
      iss >> lhs >> src >> scale >> indexRegStr >> disp;
      Register Rlhs = getVirtReg(MF, lhs);
      Register Rdest = getVirtReg(MF, destReg);

      MachineInstrBuilder MIB = BuildMI(CurMBB, DebugLoc(), TII.get(X86::AND64rm), Rdest).addReg(Rlhs);
      if (src.find("%stack.") == 0) {
        int FI = StackMap[src];
        MIB.addFrameIndex(FI)
          .addImm(scale)
          .addReg(parseReg(indexRegStr))
          .addImm(disp)
          .addReg(0);
      } else if (src[0] == '@') {
        GlobalValue *GV = MF.getFunction().getParent()->getNamedValue(src.substr(1));
        MIB.addReg(X86::RIP)
          .addImm(scale)
          .addReg(parseReg(indexRegStr))
          .addGlobalAddress(GV)
          .addReg(0);
      } else {
        Register Rsrc = getVirtReg(MF, src);
        MIB.addReg(Rsrc)
          .addImm(scale)
          .addReg(parseReg(indexRegStr))
          .addImm(disp)
          .addReg(0);
      }
    } else if (opcode == "OR32ri") {
      std::string src; int imm;
      iss >> src >> imm;
      Register Rsrc = getVirtReg(MF, src);
      Register Rdest = getVirtReg(MF, destReg);
      BuildMI(CurMBB, DebugLoc(), TII.get(X86::OR32ri), Rdest)
        .addReg(Rsrc)
        .addImm(imm);
    } else if (opcode == "OR32rr") {
      std::string op1, op2;
      iss >> op1 >> op2;
      Register Rop1 = getVirtReg(MF, op1);
      Register Rop2 = getVirtReg(MF, op2);
      Register Rdest = getVirtReg(MF, destReg);
      BuildMI(CurMBB, DebugLoc(), TII.get(X86::OR32rr), Rdest)
        .addReg(Rop1)
        .addReg(Rop2);
    } else if (opcode == "OR64rr") {
      std::string op1, op2;
      iss >> op1 >> op2;
      Register Rop1 = getVirtReg(MF, op1);
      Register Rop2 = getVirtReg(MF, op2);
      Register Rdest = getVirtReg(MF, destReg);
      BuildMI(CurMBB, DebugLoc(), TII.get(X86::OR64rr), Rdest)
        .addReg(Rop1)
        .addReg(Rop2);
    } else if (opcode == "OR32rm") {
      std::string lhs, src;
      int scale, disp;
      std::string indexRegStr;
      iss >> lhs >> src >> scale >> indexRegStr >> disp;
      Register Rlhs = getVirtReg(MF, lhs);
      Register Rdest = getVirtReg(MF, destReg);

      MachineInstrBuilder MIB = BuildMI(CurMBB, DebugLoc(), TII.get(X86::OR32rm), Rdest).addReg(Rlhs);
      if (src.find("%stack.") == 0) {
        int FI = StackMap[src];
        MIB.addFrameIndex(FI)
          .addImm(scale)
          .addReg(parseReg(indexRegStr))
          .addImm(disp)
          .addReg(0);
      } else if (src[0] == '@') {
        GlobalValue *GV = MF.getFunction().getParent()->getNamedValue(src.substr(1));
        MIB.addReg(X86::RIP)
          .addImm(scale)
          .addReg(parseReg(indexRegStr))
          .addGlobalAddress(GV)
          .addReg(0);
      } else {
        Register Rsrc = getVirtReg(MF, src);
        MIB.addReg(Rsrc)
          .addImm(scale)
          .addReg(parseReg(indexRegStr))
          .addImm(disp)
          .addReg(0);
      }
    } else if (opcode == "XOR32ri") {
      std::string src; int imm;
      iss >> src >> imm;
      Register Rsrc = getVirtReg(MF, src);
      Register Rdest = getVirtReg(MF, destReg);
      BuildMI(CurMBB, DebugLoc(), TII.get(X86::XOR32ri), Rdest)
        .addReg(Rsrc)
        .addImm(imm);
    } else if (opcode == "XOR64ri32") {
      std::string src; int imm;
      iss >> src >> imm;
      Register Rsrc = getVirtReg(MF, src);
      Register Rdest = getVirtReg(MF, destReg);
      BuildMI(CurMBB, DebugLoc(), TII.get(X86::XOR64ri32), Rdest)
        .addReg(Rsrc)
        .addImm(imm);
    } else if (opcode == "XOR32rm") {
      std::string lhs, src;
      int scale, disp;
      std::string indexRegStr;
      iss >> lhs >> src >> scale >> indexRegStr >> disp;
      Register Rlhs = getVirtReg(MF, lhs);
      Register Rdest = getVirtReg(MF, destReg);

      MachineInstrBuilder MIB = BuildMI(CurMBB, DebugLoc(), TII.get(X86::XOR32rm), Rdest).addReg(Rlhs);
      if (src.find("%stack.") == 0) {
        int FI = StackMap[src];
        MIB.addFrameIndex(FI)
          .addImm(scale)
          .addReg(parseReg(indexRegStr))
          .addImm(disp)
          .addReg(0);
      } else if (src[0] == '@') {
        GlobalValue *GV = MF.getFunction().getParent()->getNamedValue(src.substr(1));
        MIB.addReg(X86::RIP)
          .addImm(scale)
          .addReg(parseReg(indexRegStr))
          .addGlobalAddress(GV)
          .addReg(0);
      } else {
        Register Rsrc = getVirtReg(MF, src);
        MIB.addReg(Rsrc)
          .addImm(scale)
          .addReg(parseReg(indexRegStr))
          .addImm(disp)
          .addReg(0);
      }
    } else if (opcode == "XOR64rm") {
      std::string lhs, src;
      int scale, disp;
      std::string indexRegStr;
      iss >> lhs >> src >> scale >> indexRegStr >> disp;
      Register Rlhs = getVirtReg(MF, lhs);
      Register Rdest = getVirtReg(MF, destReg);

      MachineInstrBuilder MIB = BuildMI(CurMBB, DebugLoc(), TII.get(X86::XOR64rm), Rdest).addReg(Rlhs);
      if (src.find("%stack.") == 0) {
        int FI = StackMap[src];
        MIB.addFrameIndex(FI)
          .addImm(scale)
          .addReg(parseReg(indexRegStr))
          .addImm(disp)
          .addReg(0);
      } else if (src[0] == '@') {
        GlobalValue *GV = MF.getFunction().getParent()->getNamedValue(src.substr(1));
        MIB.addReg(X86::RIP)
          .addImm(scale)
          .addReg(parseReg(indexRegStr))
          .addGlobalAddress(GV)
          .addReg(0);
      } else {
        Register Rsrc = getVirtReg(MF, src);
        MIB.addReg(Rsrc)
          .addImm(scale)
          .addReg(parseReg(indexRegStr))
          .addImm(disp)
          .addReg(0);
      }
    } else if (opcode == "XOR64rr") {
      std::string lhs, rhs;
      iss >> lhs >> rhs;
      Register Rlhs = getVirtReg(MF, lhs);
      Register Rrhs = getVirtReg(MF, rhs);
      Register Rdest = getVirtReg(MF, destReg);

      BuildMI(CurMBB, DebugLoc(), TII.get(X86::XOR64rr), Rdest)
        .addReg(Rlhs)
        .addReg(Rrhs);
    } else if (opcode == "SHL32ri") {
      std::string src; int imm;
      iss >> src >> imm;
      Register Rsrc = getVirtReg(MF, src);
      Register Rdest = getVirtReg(MF, destReg);
      BuildMI(CurMBB, DebugLoc(), TII.get(X86::SHL32ri), Rdest)
        .addReg(Rsrc)
        .addImm(imm);
    } else if (opcode == "SHL64ri") {
      std::string src; int imm;
      iss >> src >> imm;
      Register Rsrc = getVirtReg(MF, src);
      Register Rdest = getVirtReg(MF, destReg);
      BuildMI(CurMBB, DebugLoc(), TII.get(X86::SHL64ri), Rdest)
        .addReg(Rsrc)
        .addImm(imm);
    } else if (opcode == "SHR64ri") {
      std::string src; int imm;
      iss >> src >> imm;
      Register Rsrc = getVirtReg(MF, src);
      Register Rdest = getVirtReg(MF, destReg);
      BuildMI(CurMBB, DebugLoc(), TII.get(X86::SHR64ri), Rdest)
        .addReg(Rsrc)
        .addImm(imm);
    } else if (opcode == "SHL32rCl") {
      std::string src;
      iss >> src;
      Register Rsrc = getVirtReg(MF, src);
      Register Rdest = getVirtReg(MF, destReg);

      BuildMI(CurMBB, DebugLoc(), TII.get(X86::SHL32rCL), Rdest)
        .addReg(Rsrc);
    } else if (opcode == "SAR64ri") {
      std::string src; int imm;
      iss >> src >> imm;
      Register Rsrc = getVirtReg(MF, src);
      Register Rdest = getVirtReg(MF, destReg);
      BuildMI(CurMBB, DebugLoc(), TII.get(X86::SAR64ri), Rdest)
        .addReg(Rsrc)
        .addImm(imm);
    } else if (opcode == "SAR32ri") {
      std::string src; int imm;
      iss >> src >> imm;
      Register Rsrc = getVirtReg(MF, src);
      Register Rdest = getVirtReg(MF, destReg);
      BuildMI(CurMBB, DebugLoc(), TII.get(X86::SAR32ri), Rdest)
        .addReg(Rsrc)
        .addImm(imm);
    } else if (opcode == "SAR32rCl") {
      std::string src;
      iss >> src;
      Register Rsrc = getVirtReg(MF, src);
      Register Rdest = getVirtReg(MF, destReg);

      BuildMI(CurMBB, DebugLoc(), TII.get(X86::SAR32rCL), Rdest)
        .addReg(Rsrc);
    } else if (opcode == "IMUL64rri32") {
      std::string lhs;
      int imm;
      iss >> lhs >> imm;

      Register Rlhs = getVirtReg(MF, lhs);
      Register Rdest = getVirtReg(MF, destReg);

      BuildMI(CurMBB, DebugLoc(), TII.get(X86::IMUL64rri32), Rdest)
        .addReg(Rlhs)
        .addImm(imm);
    } else if (opcode == "IMUL32rmi") {
      std::string base;
      int scale, disp, imm;
      std::string indexRegStr;
      
      iss >> base >> scale >> indexRegStr >> disp >> imm;

      int FI = StackMap[base];
      Register Rdest = getVirtReg(MF, destReg);

      BuildMI(CurMBB, DebugLoc(), TII.get(X86::IMUL32rmi), Rdest)
        .addFrameIndex(FI)
        .addImm(scale)
        .addReg(parseReg(indexRegStr))
        .addImm(disp)
        .addReg(0)
        .addImm(imm);
    } else if (opcode == "IMUL32rr") {
      std::string lhs, rhs;

      iss >> lhs >> rhs;

      Register Rlhs = getVirtReg(MF, lhs);
      Register Rrhs = getVirtReg(MF, rhs);
      Register Rdest = getVirtReg(MF, destReg);

      BuildMI(CurMBB, DebugLoc(), TII.get(X86::IMUL32rr), Rdest)
        .addReg(Rlhs)
        .addReg(Rrhs);
    } else if (opcode == "IMUL32rm") {
      std::string lhs, src;
      int scale, disp;
      std::string indexRegStr;
      iss >> lhs >> src >> scale >> indexRegStr >> disp;
      Register Rlhs = getVirtReg(MF, lhs);
      Register Rdest = getVirtReg(MF, destReg);

      MachineInstrBuilder MIB = BuildMI(CurMBB, DebugLoc(), TII.get(X86::IMUL32rm), Rdest).addReg(Rlhs);
      if (src.find("%stack.") == 0) {
        int FI = StackMap[src];
        MIB.addFrameIndex(FI)
          .addImm(scale)
          .addReg(parseReg(indexRegStr))
          .addImm(disp)
          .addReg(0);
      } else if (src[0] == '@') {
        GlobalValue *GV = MF.getFunction().getParent()->getNamedValue(src.substr(1));
        MIB.addReg(X86::RIP)
          .addImm(scale)
          .addReg(parseReg(indexRegStr))
          .addGlobalAddress(GV)
          .addReg(0);
      } else {
        Register Rsrc = getVirtReg(MF, src);
        MIB.addReg(Rsrc)
          .addImm(scale)
          .addReg(parseReg(indexRegStr))
          .addImm(disp)
          .addReg(0);
      }
    } else if (opcode == "CDQ") {
      BuildMI(CurMBB, DebugLoc(), TII.get(X86::CDQ));
    } else if (opcode == "IDIV32r") {
      std::string src;

      iss >> src;

      Register Rsrc = getVirtReg(MF, src);

      BuildMI(CurMBB, DebugLoc(), TII.get(X86::IDIV32r))
        .addReg(Rsrc);
    } else if (opcode == "IDIV32m") {
      std::string stack;
      int scale, disp;
      std::string indexRegStr;
      iss >> stack >> scale >> indexRegStr >> disp;

      int FI = StackMap[stack];

      BuildMI(CurMBB, DebugLoc(), TII.get(X86::IDIV32m))
        .addFrameIndex(FI)
        .addImm(scale)
        .addReg(parseReg(indexRegStr))
        .addImm(disp)
        .addReg(0);
    } else if (opcode == "DIV32r") {
      std::string src;

      iss >> src;

      Register Rsrc = getVirtReg(MF, src);

      BuildMI(CurMBB, DebugLoc(), TII.get(X86::DIV32r))
        .addReg(Rsrc);
    } else if (opcode == "DIV32m") {
      std::string stack;
      int scale, disp;
      std::string indexRegStr;
      iss >> stack >> scale >> indexRegStr >> disp;

      int FI = StackMap[stack];

      BuildMI(CurMBB, DebugLoc(), TII.get(X86::DIV32m))
        .addFrameIndex(FI)
        .addImm(scale)
        .addReg(parseReg(indexRegStr))
        .addImm(disp)
        .addReg(0);
    } else if (opcode == "CALL64pcrel32") {
      std::string func;
      iss >> func;

      if (!func.empty() && func[0] == '@') {
        func = func.substr(1);
      }

      Function *Callee = M.getFunction(func);
      if (!Callee) {
        FunctionType *FType = FunctionType::get(Type::getInt32Ty(M.getContext()), false);
        Callee = Function::Create(FType, Function::ExternalLinkage, func, &M);
        Callee->setCallingConv(CallingConv::C);
      }
      const TargetRegisterInfo *TRI = MF.getSubtarget().getRegisterInfo();
      auto* RegMask = TRI->getCallPreservedMask(MF, CallingConv::C);
      BuildMI(CurMBB, DebugLoc(), TII.get(X86::CALL64pcrel32))
        .addGlobalAddress(Callee)
        .addRegMask(RegMask)
        .addReg(X86::EAX, RegState::Define | RegState::Implicit);
    } else if (opcode == "CMP32mi") {
      std::string src;
      int scale, disp, imm;
      std::string indexRegStr;
      iss >> src >> scale >> indexRegStr >> disp >> imm;

      MachineInstrBuilder MIB = BuildMI(CurMBB, DebugLoc(), TII.get(X86::CMP32mi));
      if (src.find("%stack.") == 0) {
        int FI = StackMap[src];
        MIB.addFrameIndex(FI);
      } else {
        Register Rsrc = getVirtReg(MF, src);
        MIB.addReg(Rsrc);
      }
      MIB.addImm(scale)
        .addReg(parseReg(indexRegStr))
        .addImm(disp)
        .addReg(0)
        .addImm(imm);
    } else if (opcode == "CMP32ri") {
      std::string src;
      int imm;
      iss >> src >> imm;
      Register Rsrc = getVirtReg(MF, src);
      BuildMI(CurMBB, DebugLoc(), TII.get(X86::CMP32ri))
        .addReg(Rsrc)
        .addImm(imm);
    } else if (opcode == "CMP64ri32") {
      std::string src;
      int imm;
      iss >> src >> imm;
      Register Rsrc = getVirtReg(MF, src);
      BuildMI(CurMBB, DebugLoc(), TII.get(X86::CMP64ri32))
        .addReg(Rsrc)
        .addImm(imm);
    } else if (opcode == "CMP32rr") {
      std::string src1, src2;
      iss >> src1 >> src2;
      Register Rsrc1 = getVirtReg(MF, src1);
      Register Rsrc2 = getVirtReg(MF, src2);
      BuildMI(CurMBB, DebugLoc(), TII.get(X86::CMP32rr))
        .addReg(Rsrc1)
        .addReg(Rsrc2);
    } else if (opcode == "CMP64rr") {
      std::string src1, src2;
      iss >> src1 >> src2;
      Register Rsrc1 = getVirtReg(MF, src1);
      Register Rsrc2 = getVirtReg(MF, src2);
      BuildMI(CurMBB, DebugLoc(), TII.get(X86::CMP64rr))
        .addReg(Rsrc1)
        .addReg(Rsrc2);
    } else if (opcode == "JCC_1") {
      std::string label;
      int cc;
      iss >> label >> cc;
      
      MachineBasicBlock* TargetMBB = getMBB(MF, label.substr(1, label.size()));
      CurMBB->addSuccessor(TargetMBB);
      successors.push_back(label.substr(1, label.size()));
      BuildMI(CurMBB, DebugLoc(), TII.get(X86::JCC_1))
        .addMBB(TargetMBB)
        .addImm(cc);
    } else if (opcode == "SETCCr") {
      int imm;
      iss >> imm;

      Register Rdest = getVirtReg(MF, destReg);
      BuildMI(CurMBB, DebugLoc(), TII.get(X86::SETCCr), Rdest)
        .addImm(imm);
    } else if (opcode == "ADJCALLSTACKDOWN64") {
      int size, align, calleepop;
      iss >> size >> align >> calleepop;
      BuildMI(CurMBB, DebugLoc(), TII.get(X86::ADJCALLSTACKDOWN64))
        .addImm(size)
        .addImm(align)
        .addImm(calleepop);
    } else if (opcode == "ADJCALLSTACKUP64") {
      int size, align;
      iss >> size >> align;
      BuildMI(CurMBB, DebugLoc(), TII.get(X86::ADJCALLSTACKUP64))
        .addImm(size)
        .addImm(align);
    } else if (opcode == "PHI") {
      std::string src1, src2, bb1, bb2;
      iss >> src1 >> bb1 >> src2 >> bb2;
      
      Register Rsrc1 = getVirtReg(MF, src1);
      Register Rsrc2 = getVirtReg(MF, src2);
      Register Rdest = getVirtReg(MF, destReg);
      BuildMI(CurMBB, DebugLoc(), TII.get(X86::PHI), Rdest)
        .addReg(Rsrc1)
        .addMBB(getMBB(MF, bb1))
        .addReg(Rsrc2)
        .addMBB(getMBB(MF, bb2));
    } else if (opcode == "KILL") {
      std::string src;
      iss >> src;
      Register Rsrc = StringSwitch<Register>(src).Case("$eax", X86::EAX).Case("$ecx", X86::ECX).Default(0);
      Register Rdest = StringSwitch<Register>(destReg).Case("$cl", X86::CL).Default(0);

      BuildMI(CurMBB, DebugLoc(), TII.get(TargetOpcode::KILL), Rdest)
        .addReg(Rsrc, RegState::Kill);
    } else if (opcode == "RET64") {
      unconditionalInCurMBB = true;
      if (returnValue) {
        BuildMI(CurMBB, DebugLoc(), TII.get(X86::RET64)).addReg(X86::EAX, RegState::Implicit);
      } else {
        BuildMI(CurMBB, DebugLoc(), TII.get(X86::RET64));
      }
      
    } if (opcode == "COPY") {
      std::string src;
      iss >> src;
      if (src.find("%stack.") == 0) {
        int FI = StackMap[src];
        Register Rdest = parseReg(destReg);

        if (destReg == "$eax") {
          returnValue = true;
        } else {
          returnValue = false;
        }

        if (Rdest == 0) {
          Rdest = getVirtReg(MF, destReg);
        }

        BuildMI(CurMBB, DebugLoc(), TII.get(TargetOpcode::COPY), Rdest)
          .addFrameIndex(FI);
      } else {
        Register Rsrc = parseReg(src);
        Register Rdest = parseReg(destReg);

        if (destReg == "$eax") {
          returnValue = true;
        } else {
          returnValue = false;
        }

        if (Rdest == 0) {
          Rdest = getVirtReg(MF, destReg);
        }

        unsigned SubIdx = 0;
        if (Rsrc == 0) {
          bool sub = false;
          std::string baseSrc, subReg, regClass;
          if (src.find(".") != std::string::npos) {
            std::string afterDot;
            baseSrc = src.substr(0, src.find("."));
            afterDot = src.substr(src.find(".") + 1);

            if (afterDot.find(':') != std::string::npos) {
              sub = true;
              subReg = afterDot.substr(0, afterDot.find(':'));
              regClass = afterDot.substr(afterDot.find(':') + 1);
            }
          } else {
            baseSrc = src;
            subReg = "";
          }
          if (sub) {
            Rsrc = getVirtReg(MF, baseSrc + ":" + regClass);
          } else {
            Rsrc = getVirtReg(MF, baseSrc);
          }
          if (subReg == "sub_8bit") {
            SubIdx = X86::sub_8bit;
          } else if (subReg == "sub_32bit") {
            SubIdx = X86::sub_32bit;
          }
        }

        BuildMI(CurMBB, DebugLoc(), TII.get(TargetOpcode::COPY), Rdest)
          .addReg(Rsrc, 0, SubIdx);
      }
    } else {
      returnValue = false;
    }
  }
}


int main(int argc, char **argv) {
  LLVMInitializeX86TargetInfo();
  LLVMInitializeX86Target();
  LLVMInitializeX86TargetMC();
  LLVMInitializeX86AsmPrinter();

  std::vector<MachineFunction*> MFs;

  std::string TripleStr = "x86_64-pc-linux-gnu";

  LLVMContext Context;
  SMDiagnostic Err;

  auto MBuffer = MemoryBuffer::getFile("../before_isel.mir");
  if (!MBuffer) {
    errs() << "Failed to open input mir file\n";
    return 1;
  }

  std::unique_ptr<MemoryBuffer> MB = std::move(*MBuffer);

  std::unique_ptr<MIRParser> Parser = createMIRParser(std::move(MB), Context);
  if (!Parser) {
    Err.print(argv[0], errs());
    return 1;
  }

  //std::unique_ptr<Module> M = std::make_unique<Module>("test", Context);
  std::unique_ptr<Module> M = Parser->parseIRModule();
  if (!M) {
    errs() << "Failed to parse IR module\n";
    return 1;
  }

  std::string Error;
  const Target *T = TargetRegistry::lookupTarget(TripleStr, Error);
  if (!T) {
    errs() << "Target not found: " << Error << "\n";
    return 1;
  }

  TargetOptions opt;
  auto RM = std::optional<Reloc::Model>();
  std::unique_ptr<TargetMachine> TM(T->createTargetMachine(TripleStr, "generic", "", opt, RM));
  M->setDataLayout(TM->createDataLayout());
  llvm::Triple TheTriple(TripleStr);
  M->setTargetTriple(TheTriple);

  MachineModuleInfo MMI(TM.get());
  Parser->parseMachineFunctions(*M, MMI);

  std::ifstream file("../egraph_output.txt");
  if (!file) {
    errs() << "Could not open egraph file\n";
    return 1;
  }

  std::error_code EC;
  raw_fd_ostream OS("out.mir", EC, sys::fs::OF_Text);
  if (EC) {
    errs() << "Could not open output file: " << EC.message() << "\n";
    return 1;
  }

  printMIR(OS, *M);

  std::string line;
  while (std::getline(file, line)) {
    lines.push_back(line);
  }

  std::regex newFuncPattern(R"(^# Machine code for function (\w+)$)");
  std::regex endFuncPattern(R"(^# End machine code for function (\w+)$)");
  std::regex liveInsPattern(R"(^# Function Live Ins:\s*(.*)$)");
  std::smatch match;

  for (size_t i = 0; i < lines.size(); ++i) {
    if (std::regex_match(lines[i], match, newFuncPattern)) {
      StackMap.clear();
      RegMap.clear();
      BBMap.clear();
      functionLiveIns.clear();
      std::string func = match[1];
      size_t startIdx = i + 1;
      size_t endIdx = startIdx;
    
      while (endIdx < lines.size()) {
        if (std::regex_match(lines[endIdx], match, endFuncPattern)) {
          break;
        }
        ++endIdx;
      }

      Function *F = M->getFunction(func);
      if (!F) {
        errs() << "Function '" << func << "' not found in module\n";
        continue;
      }

      MachineFunction &MF = MMI.getOrCreateMachineFunction(*F);
      const TargetSubtargetInfo *STI = (TM.get())->getSubtargetImpl(*F);
      const TargetInstrInfo *TII = STI->getInstrInfo();

      // Should always be true
      if (std::regex_match(lines[startIdx], match, liveInsPattern)) {
        getLiveIns(match[1], MF);
      }
      discoverMBBs(startIdx + 1, endIdx, MF);
      parse(startIdx + 1, endIdx, MF, *TII, *M);
      printMIR(OS, MMI, MF);
    }
  }
  return 0;
}
