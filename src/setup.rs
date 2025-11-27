use std::{fmt::Display, str::FromStr};

use egg::*;
use itertools::Itertools;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Clone)]
pub enum Node {
    // LLVM IR operators
    OpAdd(DType, [Id; 2]),
    OpAlloca(DType, String), // String = tag
    OpAnd(DType, [Id; 2]),
    OpAshr(DType, [Id; 2]),
    OpBr([Id; 3]),
    OpBrUncond([Id; 1]),
    OpCall(DType, Vec<Id>),
    OpConstant(DType, String), // String = tag
    OpGetElementPtr(DType, Vec<Id>),
    OpIcmp(DType, String, [Id; 2]), // String = predicate
    OpLabel(String), // String = tag
    OpLoad(DType, [Id; 1]),
    OpLshr(DType, [Id; 2]),
    OpMul(DType, [Id; 2]),
    OpOr(DType, [Id; 2]),
    OpPhi(DType, Vec<Id>),
    OpRet(DType, [Id; 1]),
    OpSdiv(DType, [Id; 2]),
    OpSelect(DType, DType, [Id; 3]),
    OpSext(DType, DType, [Id; 1]),
    OpShl(DType, [Id; 2]),
    OpSrem(DType, [Id; 2]),
    OpStore(DType, [Id; 2]),
    OpSub(DType, [Id; 2]),
    OpTrunc(DType, DType, [Id; 1]),
    OpUdiv(DType, [Id; 2]),
    OpUrem(DType, [Id; 2]),
    OpXor(DType, [Id; 2]),
    OpZext(DType, DType, [Id; 1]),
    // x86 instructions
    Add8ri(String, [Id; 2]),
    Add32ri(String, [Id; 2]),
    Add32rm(String, [Id; 5]),
    Add32rr(String, [Id; 2]),
    Add64ri32(String, [Id; 2]),
    Add64rr(String, [Id; 2]),
    Add64rm(String, [Id; 5]),
    AdjCallStackDown,
    AdjCallStackUp(String, [Id; 1]),
    And8ri(String, [Id; 2]),
    And32ri(String, [Id; 2]),
    And32rm(String, [Id; 5]),
    And32rr(String, [Id; 2]),
    And64ri32(String, [Id; 2]),
    And64rm(String, [Id; 5]),
    And64rr(String, [Id; 2]),
    Call64Pcrel32(String, [Id; 2]),
    Cdq(String, [Id; 1]),
    Cmov32rr(String, [Id; 3]),
    Cmov64rr(String, [Id; 3]),
    Cmp8ri(String, [Id; 2]),
    Cmp32ri(String, [Id; 2]),
    Cmp32rr(String, [Id; 2]),
    Cmp64ri32(String, [Id; 2]),
    Cmp64rr(String, [Id; 2]),
    Copy(String, [Id; 1]),
    CopySub16bit(String, [Id; 1]),
    CopySub32bit(String, [Id; 1]),
    CopySub8bit(String, [Id; 1]),
    Div32m(String, [Id; 5]),
    Div32r(String, [Id; 2]),
    Idiv32m(String, [Id; 5]),
    Idiv32r(String, [Id; 2]),
    Imul32rri(String, [Id; 2]),
    Imul32rm(String, [Id; 5]),
    Imul32rmi(String, [Id; 5]),
    Imul32rr(String, [Id; 2]),
    Imul64rri32(String, [Id; 2]),
    Imul64rm(String, [Id; 5]),
    Imul64rmi32(String, [Id; 5]),
    Imul64rr(String, [Id; 2]),
    Jcc1([Id; 2]),
    Jmp1([Id; 1]),
    Kill(String, [Id; 1]),
    Lea64r(String, [Id; 4]),
    Mov16mi([Id; 5]),
    Mov16mr([Id; 5]),
    Mov32mi([Id; 5]),
    Mov32mr([Id; 5]),
    Mov32r0(String),
    Mov32ri(String, [Id; 1]),
    Mov16rm(String, [Id; 4]),
    Mov32rm(String, [Id; 4]),
    Mov64mi32([Id; 5]),
    Mov64mr([Id; 5]),
    Mov64ri(String, [Id; 1]),
    Mov64rm(String, [Id; 4]),
    Mov8mi([Id; 5]),
    Mov8mr([Id; 5]),
    Mov8ri(String, [Id; 1]),
    Mov8rm(String, [Id; 4]),
    Movsx32rm8(String, [Id; 4]),
    Movsx64rm32(String, [Id; 4]),
    Movsx32rr8(String, [Id; 1]),
    Movsx32rr16(String, [Id; 1]),
    Movsx64rr32(String, [Id; 1]),
    Movzx32rm8(String, [Id; 4]),
    Movzx64rm32(String, [Id; 4]),
    Movzx64rr32(String, [Id; 1]),
    Movzx32rr8(String, [Id; 1]),
    Movzx64rr8(String, [Id; 1]),
    Neg8r(String, [Id; 1]),
    Nop(Vec<Id>),
    Or32ri(String, [Id; 2]),
    Or32rm(String, [Id; 5]),
    Or32rr(String, [Id; 2]),
    Or64ri32(String, [Id; 2]),
    Or64rm(String, [Id; 5]),
    Or64rr(String, [Id; 2]),
    Phi(String, Vec<Id>),
    Register(String),
    Ret64([Id; 1]),
    Sar32rCl(String, [Id; 2]),
    Sar32ri(String, [Id; 2]),
    Sar64ri(String, [Id; 2]),
    Setccr(String, [Id; 1]),
    Shl32rCl(String, [Id; 2]),
    Shl32ri(String, [Id; 2]),
    Shl64ri(String, [Id; 2]),
    Shr32rCl(String, [Id; 2]),
    Shr32ri(String, [Id; 2]),
    Shr64ri(String, [Id; 2]),
    Sub32ri(String, [Id; 2]),
    Sub32rm(String, [Id; 5]),
    Sub32rr(String, [Id; 2]),
    Sub64ri32(String, [Id; 2]),
    Sub64rm(String, [Id; 5]),
    Sub64rr(String, [Id; 2]),
    Xor32ri(String, [Id; 2]),
    Xor32rm(String, [Id; 5]),
    Xor32rr(String, [Id; 2]),
    Xor64ri32(String, [Id; 2]),
    Xor64rm(String, [Id; 5]),
    Xor64rr(String, [Id; 2]),
}

impl Node {
    pub fn is_instr(&self) -> bool {
        match self {
            Node::Add8ri(..) => true,
            Node::Add32ri(..) => true,
            Node::Add32rm(..) => true,
            Node::Add32rr(..) => true,
            Node::Add64ri32(..) => true,
            Node::Add64rm(..) => true,
            Node::AdjCallStackDown => true,
            Node::AdjCallStackUp(..) => true,
            Node::Add64rr(..) => true,
            Node::And8ri(..) => true,
            Node::And32ri(..) => true,
            Node::And32rm(..) => true,
            Node::And32rr(..) => true,
            Node::And64ri32(..) => true,
            Node::And64rm(..) => true,
            Node::And64rr(..) => true,
            Node::Call64Pcrel32(..) => true,
            Node::Cdq(..) => true,
            Node::Cmov32rr(..) => true,
            Node::Cmov64rr(..) => true,
            Node::Cmp8ri(..) => true,
            Node::Cmp32ri(..) => true,
            Node::Cmp32rr(..) => true,
            Node::Cmp64ri32(..) => true,
            Node::Cmp64rr(..) => true,
            Node::Copy(..) => true,
            Node::CopySub16bit(..) => true,
            Node::CopySub32bit(..) => true,
            Node::CopySub8bit(..) => true,
            Node::Div32m(..) => true,
            Node::Div32r(..) => true,
            Node::Idiv32m(..) => true,
            Node::Idiv32r(..) => true,
            Node::Imul32rri(..) => true,
            Node::Imul32rm(..) => true,
            Node::Imul32rmi(..) => true,
            Node::Imul32rr(..) => true,
            Node::Imul64rri32(..) => true,
            Node::Imul64rm(..) => true,
            Node::Imul64rmi32(..) => true,
            Node::Imul64rr(..) => true,
            Node::Jcc1(..) => true,
            Node::Jmp1(..) => true,
            Node::Kill(..) => true,
            Node::Lea64r(..) => true,
            Node::Mov16mi(..) => true,
            Node::Mov16mr(..) => true,
            Node::Mov32mi(..) => true,
            Node::Mov32mr(..) => true,
            Node::Mov32r0(..) => true,
            Node::Mov32ri(..) => true,
            Node::Mov16rm(..) => true,
            Node::Mov32rm(..) => true,
            Node::Mov64mr(..) => true,
            Node::Mov64mi32(..) => true,
            Node::Mov64ri(..) => true,
            Node::Mov64rm(..) => true,
            Node::Mov8mi(..) => true,
            Node::Mov8mr(..) => true,
            Node::Mov8ri(..) => true,
            Node::Mov8rm(..) => true,
            Node::Movsx32rm8(..) => true,
            Node::Movsx64rm32(..) => true,
            Node::Movsx32rr8(..) => true,
            Node::Movsx32rr16(..) => true,
            Node::Movsx64rr32(..) => true,
            Node::Movzx32rm8(..) => true,
            Node::Movzx64rm32(..) => true,
            Node::Movzx64rr32(..) => true,
            Node::Movzx32rr8(..) => true,
            Node::Movzx64rr8(..) => true,
            Node::Neg8r(..) => true,
            Node::Nop(..) => true,
            Node::Or32ri(..) => true,
            Node::Or32rm(..) => true,
            Node::Or32rr(..) => true,
            Node::Or64ri32(..) => true,
            Node::Or64rm(..) => true,
            Node::Or64rr(..) => true,
            Node::Phi(..) => true,
            Node::Ret64(..) => true,
            Node::Sar32rCl(..) => true,
            Node::Sar32ri(..) => true,
            Node::Sar64ri(..) => true,
            Node::Setccr(..) => true,
            Node::Shl32rCl(..) => true,
            Node::Shl32ri(..) => true,
            Node::Shl64ri(..) => true,
            Node::Shr32rCl(..) => true,
            Node::Shr32ri(..) => true,
            Node::Shr64ri(..) => true,
            Node::Sub32ri(..) => true,
            Node::Sub32rm(..) => true,
            Node::Sub32rr(..) => true,
            Node::Sub64ri32(..) => true,
            Node::Sub64rm(..) => true,
            Node::Sub64rr(..) => true,
            Node::Xor32ri(..) => true,
            Node::Xor32rm(..) => true,
            Node::Xor32rr(..) => true,
            Node::Xor64ri32(..) => true,
            Node::Xor64rm(..) => true,
            Node::Xor64rr(..) => true,
            _ => false,
        }
    }

    pub fn is_nop(&self) -> bool {
        match self {
            Node::Nop(..) => true,
            _ => false,
        }
    }

    pub fn get_tag(&self) -> &str {
        match self {
            Node::OpAlloca(_, tag) => tag,
            Node::OpConstant(_, tag) => tag,
            Node::OpLabel(label) => label,
            Node::Add8ri(reg, _) => reg,
            Node::Add32ri(reg, _) => reg,
            Node::Add32rm(reg, _) => reg,
            Node::Add32rr(reg, _) => reg,
            Node::Add64ri32(reg, _) => reg,
            Node::Add64rm(reg, _) => reg,
            Node::AdjCallStackUp(reg, _) => reg,
            Node::Add64rr(reg, _) => reg,
            Node::And8ri(reg, _) => reg,
            Node::And32ri(reg, _) => reg,
            Node::And32rm(reg, _) => reg,
            Node::And32rr(reg, _) => reg,
            Node::And64ri32(reg, _) => reg,
            Node::And64rm(reg, _) => reg,
            Node::And64rr(reg, _) => reg,
            Node::Call64Pcrel32(reg, _) => reg,
            Node::Cdq(reg, _) => reg,
            Node::Cmov32rr(reg, _) => reg,
            Node::Cmov64rr(reg, _) => reg,
            Node::Cmp8ri(cc, _) => cc,
            Node::Cmp32ri(cc, _) => cc,
            Node::Cmp32rr(cc, _) => cc,
            Node::Cmp64ri32(cc, _) => cc,
            Node::Cmp64rr(cc, _) => cc,
            Node::Copy(reg, _) => reg,
            Node::CopySub16bit(reg, _) => reg,
            Node::CopySub32bit(reg, _) => reg,
            Node::CopySub8bit(reg, _) => reg,
            Node::Div32m(reg, _) => reg,
            Node::Div32r(reg, _) => reg,
            Node::Idiv32m(reg, _) => reg,
            Node::Idiv32r(reg, _) => reg,
            Node::Imul32rri(reg, _) => reg,
            Node::Imul32rm(reg, _) => reg,
            Node::Imul32rmi(reg, _) => reg,
            Node::Imul32rr(reg, _) => reg,
            Node::Imul64rri32(reg, _) => reg,
            Node::Imul64rm(reg, _) => reg,
            Node::Imul64rmi32(reg, _) => reg,
            Node::Imul64rr(reg, _) => reg,
            Node::Kill(reg, _) => reg,
            Node::Lea64r(reg, _) => reg,
            Node::Mov32r0(reg) => reg,
            Node::Mov32ri(reg, _) => reg,
            Node::Mov16rm(reg, _) => reg,
            Node::Mov32rm(reg, _) => reg,
            Node::Mov64ri(reg, _) => reg,
            Node::Mov64rm(reg, _) => reg,
            Node::Mov8ri(reg, _) => reg,
            Node::Mov8rm(reg, _) => reg,
            Node::Movsx32rm8(reg, _) => reg,
            Node::Movsx64rm32(reg, _) => reg,
            Node::Movsx32rr8(reg, _) => reg,
            Node::Movsx32rr16(reg, _) => reg,
            Node::Movsx64rr32(reg, _) => reg,
            Node::Movzx32rm8(reg, _) => reg,
            Node::Movzx64rm32(reg, _) => reg,
            Node::Movzx64rr32(reg, _) => reg,
            Node::Movzx32rr8(reg, _) => reg,
            Node::Movzx64rr8(reg, _) => reg,
            Node::Neg8r(reg, _) => reg,
            Node::Or32ri(reg, _) => reg,
            Node::Or32rm(reg, _) => reg,
            Node::Or32rr(reg, _) => reg,
            Node::Or64ri32(reg, _) => reg,
            Node::Or64rm(reg, _) => reg,
            Node::Or64rr(reg, _) => reg,
            Node::Phi(reg, _) => reg,
            Node::Register(reg) => reg,
            Node::Sar32rCl(reg, _) => reg,
            Node::Sar32ri(reg, _) => reg,
            Node::Sar64ri(reg, _) => reg,
            Node::Setccr(reg, _) => reg,
            Node::Shl32rCl(reg, _) => reg,
            Node::Shl32ri(reg, _) => reg,
            Node::Shl64ri(reg, _) => reg,
            Node::Shr32rCl(reg, _) => reg,
            Node::Shr32ri(reg, _) => reg,
            Node::Shr64ri(reg, _) => reg,
            Node::Sub32ri(reg, _) => reg,
            Node::Sub32rm(reg, _) => reg,
            Node::Sub32rr(reg, _) => reg,
            Node::Sub64ri32(reg, _) => reg,
            Node::Sub64rm(reg, _) => reg,
            Node::Sub64rr(reg, _) => reg,
            Node::Xor32ri(reg, _) => reg,
            Node::Xor32rm(reg, _) => reg,
            Node::Xor32rr(reg, _) => reg,
            Node::Xor64ri32(reg, _) => reg,
            Node::Xor64rm(reg, _) => reg,
            Node::Xor64rr(reg, _) => reg,
            _ => "",
        }
    }

    pub fn set_vreg(&mut self) {
        let reg = match self {
            Node::Add8ri(reg, _) => reg,
            Node::Add32ri(reg, _) => reg,
            Node::Add32rm(reg, _) => reg,
            Node::Add32rr(reg, _) => reg,
            Node::Add64ri32(reg, _) => reg,
            Node::Add64rm(reg, _) => reg,
            Node::Add64rr(reg, _) => reg,
            Node::And8ri(reg, _) => reg,
            Node::And32ri(reg, _) => reg,
            Node::And32rm(reg, _) => reg,
            Node::And32rr(reg, _) => reg,
            Node::And64ri32(reg, _) => reg,
            Node::And64rm(reg, _) => reg,
            Node::And64rr(reg, _) => reg,
            Node::Copy(reg, _) => reg,
            Node::CopySub16bit(reg, _) => reg,
            Node::CopySub32bit(reg, _) => reg,
            Node::CopySub8bit(reg, _) => reg,
            Node::Cmov32rr(reg, _) => reg,
            Node::Cmov64rr(reg, _) => reg,
            Node::Imul32rri(reg, _) => reg,
            Node::Imul32rm(reg, _) => reg,
            Node::Imul32rmi(reg, _) => reg,
            Node::Imul32rr(reg, _) => reg,
            Node::Imul64rri32(reg, _) => reg,
            Node::Imul64rm(reg, _) => reg,
            Node::Imul64rmi32(reg, _) => reg,
            Node::Imul64rr(reg, _) => reg,
            Node::Kill(reg, _) => reg,
            Node::Lea64r(reg, _) => reg,
            Node::Mov32r0(reg) => reg,
            Node::Mov32ri(reg, _) => reg,
            Node::Mov16rm(reg, _) => reg,
            Node::Mov32rm(reg, _) => reg,
            Node::Mov64ri(reg, _) => reg,
            Node::Mov64rm(reg, _) => reg,
            Node::Mov8ri(reg, _) => reg,
            Node::Mov8rm(reg, _) => reg,
            Node::Movsx32rm8(reg, _) => reg,
            Node::Movsx64rm32(reg, _) => reg,
            Node::Movsx32rr8(reg, _) => reg,
            Node::Movsx32rr16(reg, _) => reg,
            Node::Movsx64rr32(reg, _) => reg,
            Node::Movzx32rm8(reg, _) => reg,
            Node::Movzx64rm32(reg, _) => reg,
            Node::Movzx64rr32(reg, _) => reg,
            Node::Movzx32rr8(reg, _) => reg,
            Node::Movzx64rr8(reg, _) => reg,
            Node::Neg8r(reg, _) => reg,
            Node::Or32ri(reg, _) => reg,
            Node::Or32rm(reg, _) => reg,
            Node::Or32rr(reg, _) => reg,
            Node::Or64ri32(reg, _) => reg,
            Node::Or64rm(reg, _) => reg,
            Node::Or64rr(reg, _) => reg,
            Node::Phi(reg, _) => reg,
            Node::Sar32rCl(reg, _) => reg,
            Node::Sar32ri(reg, _) => reg,
            Node::Sar64ri(reg, _) => reg,
            Node::Setccr(reg, _) => reg,
            Node::Shl32rCl(reg, _) => reg,
            Node::Shl32ri(reg, _) => reg,
            Node::Shl64ri(reg, _) => reg,
            Node::Shr32rCl(reg, _) => reg,
            Node::Shr32ri(reg, _) => reg,
            Node::Shr64ri(reg, _) => reg,
            Node::Sub32ri(reg, _) => reg,
            Node::Sub32rm(reg, _) => reg,
            Node::Sub32rr(reg, _) => reg,
            Node::Sub64ri32(reg, _) => reg,
            Node::Sub64rm(reg, _) => reg,
            Node::Sub64rr(reg, _) => reg,
            Node::Xor32ri(reg, _) => reg,
            Node::Xor32rm(reg, _) => reg,
            Node::Xor32rr(reg, _) => reg,
            Node::Xor64ri32(reg, _) => reg,
            Node::Xor64rm(reg, _) => reg,
            Node::Xor64rr(reg, _) => reg,
            _ => panic!("Enode {} does not need a vreg!", self),
        };

        let i = reg.find(":").unwrap();
        reg.replace_range(0..i, get_fresh_vreg().as_str());
    }

    pub fn print(&self, src_tags: &Vec<&str>, curr_bb: usize) {
        match self {
            Node::Copy(..) | Node::Kill(..) => {
                let src = src_tags[0];
                println!("{} {}", self, src); // always print the operand
            },
            Node::CopySub16bit(..) => {
                let src = src_tags[0];
                let src = src.replace(":", ".sub_16bit:");
                println!("{} {}", self, src);
            },
            Node::CopySub32bit(..) => {
                let src = src_tags[0];
                let src = src.replace(":", ".sub_32bit:");
                println!("{} {}", self, src);
            },
            Node::CopySub8bit(..) => {
                let src = src_tags[0];
                let src = src.replace(":", ".sub_8bit:");
                println!("{} {}", self, src);
            },
            Node::Jmp1(..) => {
                let l1 = src_tags[0];
                let tgt1: usize = l1.split(".").last().unwrap()
                    .parse().expect("Unable to get BB number!");

                // No need to print JMP if its target is the next basic block
                if tgt1 != curr_bb + 1 {
                    println!("{} {}", self, l1);
                }
            },
            Node::Mov16mi(..) | Node::Mov16mr(..) |
            Node::Mov8mi(..) | Node::Mov8mr(..) |
            Node::Mov32mi(..) | Node::Mov32mr(..) |
            Node::Mov64mr(..) | Node::Mov64mi32(..) => {
                print!("{}", self);
                // Print memory address first
                for tag in &src_tags[1..] {
                    print!(" {}", tag);
                }
                println!(" {}", src_tags[0]);
            },
            Node::Nop(..) => (),
            _ => {
                print!("{}", self);
                for tag in src_tags {
                    if *tag == "$noreg" || !tag.starts_with("$") {
                        print!(" {}", tag);
                    }
                }
                println!();
            },
        }
    }
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Clone)]
pub enum DType {
    I1,
    I8,
    I16,
    I32,
    I64,
    Ptr,
    Void,
    Array(Box<DType>, i64),
    Struct(Box<[DType]>),
}
impl DType {
    pub fn sizeof(&self) -> i64 {
        match self {
            DType::I1 => 1,
            DType::I8 => 1,
            DType::I16 => 2,
            DType::I32 => 4,
            DType::I64 => 8,
            DType::Ptr => 8,
            DType::Void => 0,
            DType::Array(ty, len) => ty.sizeof() * len,
            DType::Struct(tys) => tys.iter().map(|ty| ty.sizeof()).sum(),
        }
    }
    pub fn get_type_at_index(&self, index: usize) -> &Self {
        match self {
            DType::Array(ty, _) => ty,
            DType::Struct(tys) => &tys[index],
            _ => panic!("{} has no inner type!", self),
        }
    }
}

impl FromStr for DType {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "i1" => Ok(DType::I1),
            "i8" => Ok(DType::I8),
            "i16" => Ok(DType::I16),
            "i32" => Ok(DType::I32),
            "i64" => Ok(DType::I64),
            "ptr" => Ok(DType::Ptr),
            "void" => Ok(DType::Void),
            _ => Err(()),
        }
    }
}
impl Display for DType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DType::I1 => write!(f, "i1"),
            DType::I8 => write!(f, "i8"),
            DType::I16 => write!(f, "i16"),
            DType::I32 => write!(f, "i32"),
            DType::I64 => write!(f, "i64"),
            DType::Ptr => write!(f, "ptr"),
            DType::Void => write!(f, "void"),
            DType::Array(ty, len) => {
                let _ = write!(f, "[{}x", len);
                let _ = ty.fmt(f);
                write!(f, "]")
            },
            DType::Struct(tys) => {
                let _ = write!(f, "{{");
                for ty in tys {
                    let _ = ty.fmt(f);
                }
                write!(f, "}}")
            },
        }
    }
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Clone, Copy)]
pub enum OpType {
    Reg8,
    Reg16,
    Reg32,
    Reg64,
    Imm8,
    Imm16,
    Imm32,
    Imm64,
    Mem,
    None, // for enodes that produce no value
    Unknown, // op type of instructions unknown until merged with an operator
}

fn get_fresh_vreg() -> String {
    static mut COUNTER: u32 = 1;

    unsafe {
        let tmp = COUNTER;
        COUNTER += 1;
        format!("%{}", tmp)
    }
}

/// Define eclass metadata
#[derive(Debug, Clone, Copy, Default)]
pub struct TypeInfo;

impl Analysis<Node> for TypeInfo {
    type Data = OpType;

    fn make(_egraph: &mut EGraph<Node, Self>, enode: &Node) -> Self::Data {
        match enode {
            Node::OpAdd(DType::I32, ..) => OpType::Reg32,
            Node::OpAdd(DType::I64, ..) => OpType::Reg64,
            Node::OpAdd(DType::I8, ..) => OpType::Reg8,
            Node::OpAlloca(..) => OpType::Mem,
            Node::OpAnd(DType::I32, ..) => OpType::Reg32,
            Node::OpAnd(DType::I64, ..) => OpType::Reg64,
            Node::OpAnd(DType::I8, ..) => OpType::Reg8,
            Node::OpAshr(DType::I32, ..) => OpType::Reg32,
            Node::OpAshr(DType::I64, ..) => OpType::Reg64,
            Node::OpAshr(DType::I8, ..) => OpType::Reg8,
            Node::OpBr(..) => OpType::None,
            Node::OpBrUncond(..) => OpType::None,
            Node::OpCall(DType::I32, ..) => OpType::Reg32,
            Node::OpCall(DType::I64, ..) => OpType::Reg64,
            Node::OpCall(DType::I8, ..) => OpType::Reg8,
            Node::OpCall(DType::Ptr, ..) => OpType::Mem,
            Node::OpCall(DType::Void, ..) => OpType::None,
            Node::OpConstant(_, tag) if tag.starts_with("@") => OpType::Mem,
            Node::OpConstant(DType::I16, ..) => OpType::Imm16,
            Node::OpConstant(DType::I32, ..) => OpType::Imm32,
            Node::OpConstant(DType::I64, ..) => OpType::Imm64,
            Node::OpConstant(DType::I8, ..) => OpType::Imm8,
            Node::OpGetElementPtr(..) => OpType::Mem,
            Node::OpIcmp(..) => OpType::None, // value is implicit in $eflags
            Node::OpLabel(..) => OpType::None,
            Node::OpLoad(DType::I16, ..) => OpType::Reg16,
            Node::OpLoad(DType::I32, ..) => OpType::Reg32,
            Node::OpLoad(DType::I64, ..) => OpType::Reg64,
            Node::OpLoad(DType::I8, ..) => OpType::Reg8,
            Node::OpLoad(DType::Ptr, ..) => OpType::Mem,
            Node::OpLshr(DType::I32, ..) => OpType::Reg32,
            Node::OpLshr(DType::I64, ..) => OpType::Reg64,
            Node::OpLshr(DType::I8, ..) => OpType::Reg8,
            Node::OpMul(DType::I32, ..) => OpType::Reg32,
            Node::OpMul(DType::I64, ..) => OpType::Reg64,
            Node::OpMul(DType::I8, ..) => OpType::Reg8,
            Node::OpOr(DType::I32, ..) => OpType::Reg32,
            Node::OpOr(DType::I64, ..) => OpType::Reg64,
            Node::OpOr(DType::I8, ..) => OpType::Reg8,
            Node::OpPhi(DType::I32, ..) => OpType::Reg32,
            Node::OpPhi(DType::I64, ..) => OpType::Reg64,
            Node::OpPhi(DType::I8, ..) => OpType::Reg8,
            Node::OpPhi(DType::Ptr, ..) => OpType::Mem,
            Node::OpRet(..) => OpType::None,
            Node::OpSdiv(DType::I32, ..) => OpType::Reg32,
            Node::OpSdiv(DType::I64, ..) => OpType::Reg64,
            Node::OpSdiv(DType::I8, ..) => OpType::Reg8,
            Node::OpSelect(DType::I32, DType::I32, ..) => OpType::Reg32,
            Node::OpSelect(DType::I64, DType::I64, ..) => OpType::Reg64,
            Node::OpSelect(DType::I8, DType::I8, ..) => OpType::Reg8,
            Node::OpSext(_, DType::I16, _) => OpType::Reg16,
            Node::OpSext(_, DType::I32, _) => OpType::Reg32,
            Node::OpSext(_, DType::I64, _) => OpType::Reg64,
            Node::OpShl(DType::I32, ..) => OpType::Reg32,
            Node::OpShl(DType::I64, ..) => OpType::Reg64,
            Node::OpShl(DType::I8, ..) => OpType::Reg8,
            Node::OpSrem(DType::I32, ..) => OpType::Reg32,
            Node::OpSrem(DType::I64, ..) => OpType::Reg64,
            Node::OpSrem(DType::I8, ..) => OpType::Reg8,
            Node::OpStore(..) => OpType::None,
            Node::OpSub(DType::I32, ..) => OpType::Reg32,
            Node::OpSub(DType::I64, ..) => OpType::Reg64,
            Node::OpSub(DType::I8, ..) => OpType::Reg8,
            Node::OpTrunc(_, DType::I8, _) => OpType::Reg8,
            Node::OpTrunc(_, DType::I16, _) => OpType::Reg16,
            Node::OpTrunc(_, DType::I32, _) => OpType::Reg32,
            Node::OpUdiv(DType::I32, ..) => OpType::Reg32,
            Node::OpUdiv(DType::I64, ..) => OpType::Reg64,
            Node::OpUdiv(DType::I8, ..) => OpType::Reg8,
            Node::OpUrem(DType::I32, ..) => OpType::Reg32,
            Node::OpUrem(DType::I64, ..) => OpType::Reg64,
            Node::OpUrem(DType::I8, ..) => OpType::Reg8,
            Node::OpXor(DType::I32, ..) => OpType::Reg32,
            Node::OpXor(DType::I64, ..) => OpType::Reg64,
            Node::OpXor(DType::I8, ..) => OpType::Reg8,
            Node::OpZext(_, DType::I16, _) => OpType::Reg16,
            Node::OpZext(_, DType::I32, _) => OpType::Reg32,
            Node::OpZext(_, DType::I64, _) => OpType::Reg64,
            // Conversion operators
            Node::Mov8ri(..) => OpType::Reg8,
            Node::Mov32ri(..) => OpType::Reg32,
            Node::Mov64ri(..) => OpType::Reg64,
            _ => OpType::Unknown,
        }
    }

    fn merge(&mut self, a: &mut Self::Data, b: Self::Data) -> DidMerge {
        match (&a, b) {
            (OpType::Unknown, OpType::Unknown) => {
                DidMerge(false, false)
            }
            (OpType::Unknown, _) => {
                *a = b;
                DidMerge(true, false)
            }
            (_, OpType::Unknown) => {
                DidMerge(false, true)
            }
            _ => {
                assert_eq!(a, &b);
                DidMerge(false, false)
            }
        }
    }
}

impl Language for Node {
    type Discriminant = std::mem::Discriminant<Self>;

    fn discriminant(&self) -> Self::Discriminant {
        std::mem::discriminant(self)
    }

    fn matches(&self, other: &Self) -> bool {
        match (self, other) {
            (Node::OpConstant(ty1, val1), Node::OpConstant(ty2, val2)) => ty1 == ty2 && val1 == val2,
            (Node::OpGetElementPtr(.., ids1), Node::OpGetElementPtr(.., ids2)) => ids1.len() == ids2.len(),
            _ => self.to_string() == other.to_string(),
        }
    }

    fn children(&self) -> &[Id] {
        match self {
            Node::OpAdd(.., ids) => LanguageChildren::as_slice(ids),
            Node::OpAlloca(..) => &[],
            Node::OpAnd(.., ids) => LanguageChildren::as_slice(ids),
            Node::OpAshr(.., ids) => LanguageChildren::as_slice(ids),
            Node::OpBr(ids) => LanguageChildren::as_slice(ids),
            Node::OpBrUncond(ids) => LanguageChildren::as_slice(ids),
            Node::OpCall(.., ids) => LanguageChildren::as_slice(ids),
            Node::OpConstant(..) => &[],
            Node::OpIcmp(.., ids) => LanguageChildren::as_slice(ids),
            Node::OpGetElementPtr(.., ids) => LanguageChildren::as_slice(ids),
            Node::OpLabel(_) => &[],
            Node::OpLoad(.., ids) => LanguageChildren::as_slice(ids),
            Node::OpLshr(.., ids) => LanguageChildren::as_slice(ids),
            Node::OpMul(.., ids) => LanguageChildren::as_slice(ids),
            Node::OpOr(.., ids) => LanguageChildren::as_slice(ids),
            Node::OpPhi(.., ids) => LanguageChildren::as_slice(ids),
            Node::OpRet(.., ids) => LanguageChildren::as_slice(ids),
            Node::OpSdiv(.., ids) => LanguageChildren::as_slice(ids),
            Node::OpSelect(.., ids) => LanguageChildren::as_slice(ids),
            Node::OpSext(.., ids) => LanguageChildren::as_slice(ids),
            Node::OpShl(.., ids) => LanguageChildren::as_slice(ids),
            Node::OpSrem(.., ids) => LanguageChildren::as_slice(ids),
            Node::OpStore(.., ids) => LanguageChildren::as_slice(ids),
            Node::OpSub(.., ids) => LanguageChildren::as_slice(ids),
            Node::OpTrunc(.., ids) => LanguageChildren::as_slice(ids),
            Node::OpUdiv(.., ids) => LanguageChildren::as_slice(ids),
            Node::OpUrem(.., ids) => LanguageChildren::as_slice(ids),
            Node::OpXor(.., ids) => LanguageChildren::as_slice(ids),
            Node::OpZext(.., ids) => LanguageChildren::as_slice(ids),
            Node::Add8ri(.., ids) => LanguageChildren::as_slice(ids),
            Node::Add32ri(.., ids) => LanguageChildren::as_slice(ids),
            Node::Add32rm(.., ids) => LanguageChildren::as_slice(ids),
            Node::Add32rr(.., ids) => LanguageChildren::as_slice(ids),
            Node::Add64ri32(.., ids) => LanguageChildren::as_slice(ids),
            Node::Add64rm(.., ids) => LanguageChildren::as_slice(ids),
            Node::AdjCallStackDown => &[],
            Node::AdjCallStackUp(.., ids) => LanguageChildren::as_slice(ids),
            Node::Add64rr(.., ids) => LanguageChildren::as_slice(ids),
            Node::And8ri(.., ids) => LanguageChildren::as_slice(ids),
            Node::And32ri(.., ids) => LanguageChildren::as_slice(ids),
            Node::And32rm(.., ids) => LanguageChildren::as_slice(ids),
            Node::And32rr(.., ids) => LanguageChildren::as_slice(ids),
            Node::And64ri32(.., ids) => LanguageChildren::as_slice(ids),
            Node::And64rm(.., ids) => LanguageChildren::as_slice(ids),
            Node::And64rr(.., ids) => LanguageChildren::as_slice(ids),
            Node::Call64Pcrel32(.., ids) => LanguageChildren::as_slice(ids),
            Node::Cdq(.., ids) => LanguageChildren::as_slice(ids),
            Node::Cmov32rr(.., ids) => LanguageChildren::as_slice(ids),
            Node::Cmov64rr(.., ids) => LanguageChildren::as_slice(ids),
            Node::Cmp8ri(.., ids) => LanguageChildren::as_slice(ids),
            Node::Cmp32ri(.., ids) => LanguageChildren::as_slice(ids),
            Node::Cmp32rr(.., ids) => LanguageChildren::as_slice(ids),
            Node::Cmp64ri32(.., ids) => LanguageChildren::as_slice(ids),
            Node::Cmp64rr(.., ids) => LanguageChildren::as_slice(ids),
            Node::Copy(.., ids) => LanguageChildren::as_slice(ids),
            Node::CopySub16bit(.., ids) => LanguageChildren::as_slice(ids),
            Node::CopySub32bit(.., ids) => LanguageChildren::as_slice(ids),
            Node::CopySub8bit(.., ids) => LanguageChildren::as_slice(ids),
            Node::Div32m(.., ids) => LanguageChildren::as_slice(ids),
            Node::Div32r(.., ids) => LanguageChildren::as_slice(ids),
            Node::Idiv32m(.., ids) => LanguageChildren::as_slice(ids),
            Node::Idiv32r(.., ids) => LanguageChildren::as_slice(ids),
            Node::Imul32rri(.., ids) => LanguageChildren::as_slice(ids),
            Node::Imul32rm(.., ids) => LanguageChildren::as_slice(ids),
            Node::Imul32rmi(.., ids) => LanguageChildren::as_slice(ids),
            Node::Imul32rr(.., ids) => LanguageChildren::as_slice(ids),
            Node::Imul64rri32(.., ids) => LanguageChildren::as_slice(ids),
            Node::Imul64rm(.., ids) => LanguageChildren::as_slice(ids),
            Node::Imul64rmi32(.., ids) => LanguageChildren::as_slice(ids),
            Node::Imul64rr(.., ids) => LanguageChildren::as_slice(ids),
            Node::Jcc1(ids) => LanguageChildren::as_slice(ids),
            Node::Jmp1(ids) => LanguageChildren::as_slice(ids),
            Node::Kill(.., ids) => LanguageChildren::as_slice(ids),
            Node::Lea64r(.., ids) => LanguageChildren::as_slice(ids),
            Node::Mov16mi(ids) => LanguageChildren::as_slice(ids),
            Node::Mov16mr(ids) => LanguageChildren::as_slice(ids),
            Node::Mov32mi(ids) => LanguageChildren::as_slice(ids),
            Node::Mov32mr(ids) => LanguageChildren::as_slice(ids),
            Node::Mov32r0(..) => &[],
            Node::Mov32ri(.., ids) => LanguageChildren::as_slice(ids),
            Node::Mov16rm(.., ids) => LanguageChildren::as_slice(ids),
            Node::Mov32rm(.., ids) => LanguageChildren::as_slice(ids),
            Node::Mov64mi32(ids) => LanguageChildren::as_slice(ids),
            Node::Mov64mr(ids) => LanguageChildren::as_slice(ids),
            Node::Mov64ri(.., ids) => LanguageChildren::as_slice(ids),
            Node::Mov64rm(.., ids) => LanguageChildren::as_slice(ids),
            Node::Mov8mi(ids) => LanguageChildren::as_slice(ids),
            Node::Mov8mr(ids) => LanguageChildren::as_slice(ids),
            Node::Mov8ri(.., ids) => LanguageChildren::as_slice(ids),
            Node::Mov8rm(.., ids) => LanguageChildren::as_slice(ids),
            Node::Movsx32rm8(.., ids) => LanguageChildren::as_slice(ids),
            Node::Movsx64rm32(.., ids) => LanguageChildren::as_slice(ids),
            Node::Movsx32rr8(.., ids) => LanguageChildren::as_slice(ids),
            Node::Movsx32rr16(.., ids) => LanguageChildren::as_slice(ids),
            Node::Movsx64rr32(.., ids) => LanguageChildren::as_slice(ids),
            Node::Movzx32rm8(.., ids) => LanguageChildren::as_slice(ids),
            Node::Movzx64rm32(.., ids) => LanguageChildren::as_slice(ids),
            Node::Movzx64rr32(.., ids) => LanguageChildren::as_slice(ids),
            Node::Movzx32rr8(.., ids) => LanguageChildren::as_slice(ids),
            Node::Movzx64rr8(.., ids) => LanguageChildren::as_slice(ids),
            Node::Neg8r(.., ids) => LanguageChildren::as_slice(ids),
            Node::Nop(ids) => LanguageChildren::as_slice(ids),
            Node::Or32ri(.., ids) => LanguageChildren::as_slice(ids),
            Node::Or32rm(.., ids) => LanguageChildren::as_slice(ids),
            Node::Or32rr(.., ids) => LanguageChildren::as_slice(ids),
            Node::Or64ri32(.., ids) => LanguageChildren::as_slice(ids),
            Node::Or64rm(.., ids) => LanguageChildren::as_slice(ids),
            Node::Or64rr(.., ids) => LanguageChildren::as_slice(ids),
            Node::Phi(.., ids) => LanguageChildren::as_slice(ids),
            Node::Register(..) => &[],
            Node::Ret64(ids) => LanguageChildren::as_slice(ids),
            Node::Sar32rCl(.., ids) => LanguageChildren::as_slice(ids),
            Node::Sar32ri(.., ids) => LanguageChildren::as_slice(ids),
            Node::Sar64ri(.., ids) => LanguageChildren::as_slice(ids),
            Node::Setccr(.., ids) => LanguageChildren::as_slice(ids),
            Node::Shl32rCl(.., ids) => LanguageChildren::as_slice(ids),
            Node::Shl32ri(.., ids) => LanguageChildren::as_slice(ids),
            Node::Shl64ri(.., ids) => LanguageChildren::as_slice(ids),
            Node::Shr32rCl(.., ids) => LanguageChildren::as_slice(ids),
            Node::Shr32ri(.., ids) => LanguageChildren::as_slice(ids),
            Node::Shr64ri(.., ids) => LanguageChildren::as_slice(ids),
            Node::Sub32ri(.., ids) => LanguageChildren::as_slice(ids),
            Node::Sub32rm(.., ids) => LanguageChildren::as_slice(ids),
            Node::Sub32rr(.., ids) => LanguageChildren::as_slice(ids),
            Node::Sub64ri32(.., ids) => LanguageChildren::as_slice(ids),
            Node::Sub64rm(.., ids) => LanguageChildren::as_slice(ids),
            Node::Sub64rr(.., ids) => LanguageChildren::as_slice(ids),
            Node::Xor32ri(.., ids) => LanguageChildren::as_slice(ids),
            Node::Xor32rm(.., ids) => LanguageChildren::as_slice(ids),
            Node::Xor32rr(.., ids) => LanguageChildren::as_slice(ids),
            Node::Xor64ri32(.., ids) => LanguageChildren::as_slice(ids),
            Node::Xor64rm(.., ids) => LanguageChildren::as_slice(ids),
            Node::Xor64rr(.., ids) => LanguageChildren::as_slice(ids),
        }
    }

    fn children_mut(&mut self) -> &mut [Id] {
        match self {
            Node::OpAdd(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::OpAlloca(..) => &mut [],
            Node::OpAnd(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::OpAshr(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::OpBr(ids) => LanguageChildren::as_mut_slice(ids),
            Node::OpBrUncond(ids) => LanguageChildren::as_mut_slice(ids),
            Node::OpCall(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::OpConstant(..) => &mut [],
            Node::OpIcmp(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::OpGetElementPtr(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::OpLabel(_) => &mut [],
            Node::OpLoad(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::OpLshr(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::OpMul(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::OpOr(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::OpPhi(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::OpRet(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::OpSdiv(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::OpSelect(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::OpSext(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::OpShl(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::OpSrem(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::OpStore(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::OpSub(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::OpTrunc(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::OpUdiv(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::OpUrem(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::OpXor(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::OpZext(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Add8ri(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Add32ri(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Add32rm(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Add32rr(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Add64ri32(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Add64rm(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::AdjCallStackDown => &mut [],
            Node::AdjCallStackUp(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Add64rr(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::And8ri(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::And32ri(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::And32rm(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::And32rr(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::And64ri32(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::And64rm(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::And64rr(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Call64Pcrel32(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Cdq(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Cmov32rr(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Cmov64rr(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Cmp8ri(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Cmp32ri(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Cmp32rr(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Cmp64ri32(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Cmp64rr(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Copy(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::CopySub16bit(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::CopySub32bit(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::CopySub8bit(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Div32m(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Div32r(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Idiv32m(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Idiv32r(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Imul32rri(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Imul32rm(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Imul32rmi(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Imul32rr(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Imul64rri32(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Imul64rm(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Imul64rmi32(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Imul64rr(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Jcc1(ids) => LanguageChildren::as_mut_slice(ids),
            Node::Jmp1(ids) => LanguageChildren::as_mut_slice(ids),
            Node::Kill(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Lea64r(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Mov16mi(ids) => LanguageChildren::as_mut_slice(ids),
            Node::Mov16mr(ids) => LanguageChildren::as_mut_slice(ids),
            Node::Mov32mi(ids) => LanguageChildren::as_mut_slice(ids),
            Node::Mov32mr(ids) => LanguageChildren::as_mut_slice(ids),
            Node::Mov32r0(..) => &mut [],
            Node::Mov32ri(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Mov16rm(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Mov32rm(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Mov64mi32(ids) => LanguageChildren::as_mut_slice(ids),
            Node::Mov64mr(ids) => LanguageChildren::as_mut_slice(ids),
            Node::Mov64ri(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Mov64rm(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Mov8mi(ids) => LanguageChildren::as_mut_slice(ids),
            Node::Mov8mr(ids) => LanguageChildren::as_mut_slice(ids),
            Node::Mov8ri(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Mov8rm(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Movsx32rm8(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Movsx64rm32(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Movsx32rr8(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Movsx32rr16(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Movsx64rr32(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Movzx32rm8(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Movzx64rm32(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Movzx64rr32(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Movzx32rr8(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Movzx64rr8(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Neg8r(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Nop(ids) => LanguageChildren::as_mut_slice(ids),
            Node::Or32ri(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Or32rm(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Or32rr(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Or64ri32(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Or64rm(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Or64rr(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Phi(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Register(..) => &mut [],
            Node::Ret64(ids) => LanguageChildren::as_mut_slice(ids),
            Node::Sar32rCl(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Sar32ri(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Sar64ri(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Setccr(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Shl32rCl(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Shl32ri(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Shl64ri(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Shr32rCl(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Shr32ri(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Shr64ri(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Sub32ri(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Sub32rm(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Sub32rr(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Sub64ri32(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Sub64rm(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Sub64rr(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Xor32ri(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Xor32rm(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Xor32rr(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Xor64ri32(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Xor64rm(.., ids) => LanguageChildren::as_mut_slice(ids),
            Node::Xor64rr(.., ids) => LanguageChildren::as_mut_slice(ids),
        }
    }
}

impl FromOp for Node {
    type Error = FromOpError;

    fn from_op(op: &str, children: Vec<Id>) -> Result<Self, Self::Error> {
        match op {
            op if op.starts_with("add_") => {
                let ty = op.split("_").last().unwrap().parse().expect("Unable to parse dtype!");
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::OpAdd(ty, children))
            },
            op if op.starts_with("and_") => {
                let ty = op.split("_").last().unwrap().parse().expect("Unable to parse dtype!");
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::OpAnd(ty, children))
            },
            op if op.starts_with("ashr_") => {
                let ty = op.split("_").last().unwrap().parse().expect("Unable to parse dtype!");
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::OpAshr(ty, children))
            },
            op if op == "br" => {
                let children = <[Id; 3] as LanguageChildren>::from_vec(children);
                Ok(Node::OpBr(children))
            },
            op if op == "br_uncond" => {
                let children = <[Id; 1] as LanguageChildren>::from_vec(children);
                Ok(Node::OpBrUncond(children))
            },
            op if op.starts_with("call_") => {
                let ty = op.split("_").last().unwrap().parse().expect("Unable to parse dtype!");
                Ok(Node::OpCall(ty, children))
            },
            op if op.starts_with("constant_") && children.len() == 0 => {
                let params = op.split("_").collect_vec();
                let ty = params[1].parse().expect("Unable to parse dtype!");
                let val = params[2..].join("_");
                Ok(Node::OpConstant(ty, val.to_string()))
            },
            op if op.starts_with("icmp_") => {
                let params = op.split("_").collect_array::<3>().expect("Expected icmp_<pred>_<ty>!");
                let pred = params[1];
                let ty = params[2].parse().expect("Unable to parse dtype!");
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::OpIcmp(ty, pred.to_string(), children))
            },
            op if op == "getelementptr" => {
                Ok(Node::OpGetElementPtr(DType::Void, children))
            },
            op if op.starts_with("load_") => {
                let ty = op.split("_").last().unwrap().parse().expect("Unable to parse dtype!");
                let children = <[Id; 1] as LanguageChildren>::from_vec(children);
                Ok(Node::OpLoad(ty, children))
            },
            op if op.starts_with("lshr_") => {
                let ty = op.split("_").last().unwrap().parse().expect("Unable to parse dtype!");
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::OpLshr(ty, children))
            },
            op if op.starts_with("mul_") => {
                let ty = op.split("_").last().unwrap().parse().expect("Unable to parse dtype!");
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::OpMul(ty, children))
            },
            op if op == "nop" => {
                Ok(Node::Nop(children))
            },
            op if op.starts_with("or_") => {
                let ty = op.split("_").last().unwrap().parse().expect("Unable to parse dtype!");
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::OpOr(ty, children))
            },
            op if op.starts_with("phi_") => {
                let ty = op.split("_").last().unwrap().parse().expect("Unable to parse dtype!");
                Ok(Node::OpPhi(ty, vec![]))
            },
            op if op.starts_with("ret_") => {
                let ty = op.split("_").last().unwrap().parse().expect("Unable to parse dtype!");
                let children = <[Id; 1] as LanguageChildren>::from_vec(children);
                Ok(Node::OpRet(ty, children))
            },
            op if op.starts_with("sdiv_") => {
                let ty = op.split("_").last().unwrap().parse().expect("Unable to parse dtype!");
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::OpSdiv(ty, children))
            },
            op if op.starts_with("select_") => {
                let params = op.split("_").collect_array::<3>().expect("Expected select_<ty1>_<ty2>!");
                let ty1 = params[1].parse().expect("Unable to parse dtype!");
                let ty2 = params[2].parse().expect("Unable to parse dtype!");
                let children = <[Id; 3] as LanguageChildren>::from_vec(children);
                Ok(Node::OpSelect(ty1, ty2, children))
            },
            op if op.starts_with("sext_") => {
                let params = op.split("_").collect_array::<4>().expect("Expected sext_<ty1>_to_<ty2>!");
                let ty1 = params[1].parse().expect("Unable to parse dtype!");
                let ty2 = params[3].parse().expect("Unable to parse dtype!");
                let children = <[Id; 1] as LanguageChildren>::from_vec(children);
                Ok(Node::OpSext(ty1, ty2, children))
            },
            op if op.starts_with("shl_") => {
                let ty = op.split("_").last().unwrap().parse().expect("Unable to parse dtype!");
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::OpShl(ty, children))
            },
            op if op.starts_with("srem_") => {
                let ty = op.split("_").last().unwrap().parse().expect("Unable to parse dtype!");
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::OpSrem(ty, children))
            },
            op if op.starts_with("store_") => {
                let ty = op.split("_").last().unwrap().parse().expect("Unable to parse dtype!");
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::OpStore(ty, children))
            },
            op if op.starts_with("sub_") => {
                let ty = op.split("_").last().unwrap().parse().expect("Unable to parse dtype!");
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::OpSub(ty, children))
            },
            op if op.starts_with("trunc_") => {
                let params = op.split("_").collect_array::<4>().expect("Expected sext_<ty1>_to_<ty2>!");
                let ty1 = params[1].parse().expect("Unable to parse dtype!");
                let ty2 = params[3].parse().expect("Unable to parse dtype!");
                let children = <[Id; 1] as LanguageChildren>::from_vec(children);
                Ok(Node::OpTrunc(ty1, ty2, children))
            },
            op if op.starts_with("udiv_") => {
                let ty = op.split("_").last().unwrap().parse().expect("Unable to parse dtype!");
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::OpUdiv(ty, children))
            },
            op if op.starts_with("urem_") => {
                let ty = op.split("_").last().unwrap().parse().expect("Unable to parse dtype!");
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::OpUrem(ty, children))
            },
            op if op.starts_with("xor_") => {
                let ty = op.split("_").last().unwrap().parse().expect("Unable to parse dtype!");
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::OpXor(ty, children))
            },
            op if op.starts_with("zext_") => {
                let params = op.split("_").collect_array::<4>().expect("Expected sext_<ty1>_to_<ty2>!");
                let ty1 = params[1].parse().expect("Unable to parse dtype!");
                let ty2 = params[3].parse().expect("Unable to parse dtype!");
                let children = <[Id; 1] as LanguageChildren>::from_vec(children);
                Ok(Node::OpZext(ty1, ty2, children))
            },
            op if op == "ADD8ri" => {
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::Add8ri(":gr8".to_string(), children))
            },
            op if op == "ADD32ri" => {
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::Add32ri(":gr32".to_string(), children))
            },
            op if op == "ADD32rm" => {
                let children = <[Id; 5] as LanguageChildren>::from_vec(children);
                Ok(Node::Add32rm(":gr32".to_string(), children))
            },
            op if op == "ADD32rr" => {
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::Add32rr(":gr32".to_string(), children))
            },
            op if op == "ADD64ri32" => {
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::Add64ri32(":gr64".to_string(), children))
            },
            op if op == "ADD64rm" => {
                let children = <[Id; 5] as LanguageChildren>::from_vec(children);
                Ok(Node::Add64rm(":gr64".to_string(), children))
            },
            op if op == "ADJCALLSTACKDOWN64" => {
                Ok(Node::AdjCallStackDown)
            },
            op if op.starts_with("ADJCALLSTACKUP64") => {
                let reg = op.split("_").last().unwrap();
                let children = <[Id; 1] as LanguageChildren>::from_vec(children);
                Ok(Node::AdjCallStackUp(reg.to_string(), children))
            },
            op if op == "ADD64rr" => {
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::Add64rr(":gr64".to_string(), children))
            },
            op if op == "AND8ri" => {
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::And8ri(":gr8".to_string(), children))
            },
            op if op == "AND32ri" => {
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::And32ri(":gr32".to_string(), children))
            },
            op if op == "AND32rm" => {
                let children = <[Id; 5] as LanguageChildren>::from_vec(children);
                Ok(Node::And32rm(":gr32".to_string(), children))
            },
            op if op == "AND32rr" => {
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::And32rr(":gr32".to_string(), children))
            },
            op if op == "AND64ri32" => {
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::And64ri32(":gr64".to_string(), children))
            },
            op if op == "AND64rm" => {
                let children = <[Id; 5] as LanguageChildren>::from_vec(children);
                Ok(Node::And64rm(":gr64".to_string(), children))
            },
            op if op == "AND64rr" => {
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::And64rr(":gr64".to_string(), children))
            },
            op if op.starts_with("CALL64pcrel32_") => {
                let reg = op.split("_").last().unwrap();
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::Call64Pcrel32(format!("${}", reg), children))
            },
            op if op == "CDQ" => {
                let children = <[Id; 1] as LanguageChildren>::from_vec(children);
                Ok(Node::Cdq("$edx:$eax".to_string(), children))
            },
            op if op == "CMOV32rr" => {
                let children = <[Id; 3] as LanguageChildren>::from_vec(children);
                Ok(Node::Cmov32rr(":gr32".to_string(), children))
            },
            op if op == "CMOV64rr" => {
                let children = <[Id; 3] as LanguageChildren>::from_vec(children);
                Ok(Node::Cmov64rr(":gr64".to_string(), children))
            },
            op if op.starts_with("CMP8ri_") => {
                let cc = op.split("_").last().unwrap();
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::Cmp8ri(cc.to_string(), children))
            },
            op if op.starts_with("CMP32ri_") => {
                let cc = op.split("_").last().unwrap();
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::Cmp32ri(cc.to_string(), children))
            },
            op if op.starts_with("CMP32rr_") => {
                let cc = op.split("_").last().unwrap();
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::Cmp32rr(cc.to_string(), children))
            },
            op if op.starts_with("CMP64ri32_") => {
                let cc = op.split("_").last().unwrap();
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::Cmp64ri32(cc.to_string(), children))
            },
            op if op.starts_with("CMP64rr_") => {
                let cc = op.split("_").last().unwrap();
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::Cmp64rr(cc.to_string(), children))
            },
            op if op == "COPY_gr8" => {
                let children = <[Id; 1] as LanguageChildren>::from_vec(children);
                Ok(Node::Copy(":gr8".to_string(), children))
            },
            op if op == "COPY_gr32" => {
                let children = <[Id; 1] as LanguageChildren>::from_vec(children);
                Ok(Node::Copy(":gr32".to_string(), children))
            },
            op if op == "COPY_gr64" => {
                let children = <[Id; 1] as LanguageChildren>::from_vec(children);
                Ok(Node::Copy(":gr64".to_string(), children))
            },
            op if op == "COPY_sub16bit" => {
                let children = <[Id; 1] as LanguageChildren>::from_vec(children);
                Ok(Node::CopySub16bit(":gr16".to_string(), children))
            },
            op if op == "COPY_sub32bit" => {
                let children = <[Id; 1] as LanguageChildren>::from_vec(children);
                Ok(Node::CopySub32bit(":gr32".to_string(), children))
            },
            op if op == "COPY_sub8bit" => {
                let children = <[Id; 1] as LanguageChildren>::from_vec(children);
                Ok(Node::CopySub8bit(":gr8".to_string(), children))
            },
            op if op.starts_with("COPY_") => {
                let reg = op.split("_").last().unwrap();
                let children = <[Id; 1] as LanguageChildren>::from_vec(children);
                Ok(Node::Copy(format!("${}", reg), children))
            },
            op if op == "DIV32m_eax" => {
                let children = <[Id; 5] as LanguageChildren>::from_vec(children);
                Ok(Node::Div32m("$eax".to_string(), children))
            },
            op if op == "DIV32r_eax" => {
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::Div32r("$eax".to_string(), children))
            },
            op if op == "DIV32m_edx" => {
                let children = <[Id; 5] as LanguageChildren>::from_vec(children);
                Ok(Node::Div32m("$edx".to_string(), children))
            },
            op if op == "DIV32r_edx" => {
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::Div32r("$edx".to_string(), children))
            },
            op if op == "IDIV32m_eax" => {
                let children = <[Id; 5] as LanguageChildren>::from_vec(children);
                Ok(Node::Idiv32m("$eax".to_string(), children))
            },
            op if op == "IDIV32r_eax" => {
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::Idiv32r("$eax".to_string(), children))
            },
            op if op == "IDIV32m_edx" => {
                let children = <[Id; 5] as LanguageChildren>::from_vec(children);
                Ok(Node::Idiv32m("$edx".to_string(), children))
            },
            op if op == "IDIV32r_edx" => {
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::Idiv32r("$edx".to_string(), children))
            },
            op if op == "IMUL32rri" => {
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::Imul32rri(":gr32".to_string(), children))
            },
            op if op == "IMUL32rm" => {
                let children = <[Id; 5] as LanguageChildren>::from_vec(children);
                Ok(Node::Imul32rm(":gr32".to_string(), children))
            },
            op if op == "IMUL32rmi" => {
                let children = <[Id; 5] as LanguageChildren>::from_vec(children);
                Ok(Node::Imul32rmi(":gr32".to_string(), children))
            },
            op if op == "IMUL32rr" => {
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::Imul32rr(":gr32".to_string(), children))
            },
            op if op == "IMUL64rri32" => {
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::Imul64rri32(":gr64".to_string(), children))
            },
            op if op == "IMUL64rm" => {
                let children = <[Id; 5] as LanguageChildren>::from_vec(children);
                Ok(Node::Imul64rm(":gr64".to_string(), children))
            },
            op if op == "IMUL64rmi32" => {
                let children = <[Id; 5] as LanguageChildren>::from_vec(children);
                Ok(Node::Imul64rmi32(":gr64".to_string(), children))
            },
            op if op == "IMUL64rr" => {
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::Imul64rr(":gr64".to_string(), children))
            },
            op if op == "JCC_1" => {
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::Jcc1(children))
            },
            op if op == "JMP_1" => {
                let children = <[Id; 1] as LanguageChildren>::from_vec(children);
                Ok(Node::Jmp1(children))
            },
            op if op == "KILL_cl" => {
                let children = <[Id; 1] as LanguageChildren>::from_vec(children);
                Ok(Node::Kill("$cl".to_string(), children))
            },
            op if op == "LEA64r" => {
                let children = <[Id; 4] as LanguageChildren>::from_vec(children);
                Ok(Node::Lea64r(":gr64".to_string(), children))
            },
            op if op == "MOV16mi" => {
                let children = <[Id; 5] as LanguageChildren>::from_vec(children);
                Ok(Node::Mov16mi(children))
            },
            op if op == "MOV16mr" => {
                let children = <[Id; 5] as LanguageChildren>::from_vec(children);
                Ok(Node::Mov16mr(children))
            },
            op if op == "MOV32mi" => {
                let children = <[Id; 5] as LanguageChildren>::from_vec(children);
                Ok(Node::Mov32mi(children))
            },
            op if op == "MOV32mr" => {
                let children = <[Id; 5] as LanguageChildren>::from_vec(children);
                Ok(Node::Mov32mr(children))
            },
            op if op == "MOV32r0" && children.len() == 0 => {
                Ok(Node::Mov32r0(":gr32".to_string()))
            },
            op if op == "MOV32ri" => {
                let children = <[Id; 1] as LanguageChildren>::from_vec(children);
                Ok(Node::Mov32ri(":gr32".to_string(), children))
            },
            op if op == "MOV16rm" => {
                let children = <[Id; 4] as LanguageChildren>::from_vec(children);
                Ok(Node::Mov16rm(":gr16".to_string(), children))
            },
            op if op == "MOV32rm" => {
                let children = <[Id; 4] as LanguageChildren>::from_vec(children);
                Ok(Node::Mov32rm(":gr32".to_string(), children))
            },
            op if op == "MOV64mi32" => {
                let children = <[Id; 5] as LanguageChildren>::from_vec(children);
                Ok(Node::Mov64mi32(children))
            },
            op if op == "MOV64mr" => {
                let children = <[Id; 5] as LanguageChildren>::from_vec(children);
                Ok(Node::Mov64mr(children))
            },
            op if op == "MOV64ri" => {
                let children = <[Id; 1] as LanguageChildren>::from_vec(children);
                Ok(Node::Mov64ri(":gr64".to_string(), children))
            },
            op if op == "MOV64rm" => {
                let children = <[Id; 4] as LanguageChildren>::from_vec(children);
                Ok(Node::Mov64rm(":gr64".to_string(), children))
            },
            op if op == "MOV8mi" => {
                let children = <[Id; 5] as LanguageChildren>::from_vec(children);
                Ok(Node::Mov8mi(children))
            },
            op if op == "MOV8mr" => {
                let children = <[Id; 5] as LanguageChildren>::from_vec(children);
                Ok(Node::Mov8mr(children))
            },
            op if op == "MOV8ri" => {
                let children = <[Id; 1] as LanguageChildren>::from_vec(children);
                Ok(Node::Mov8ri(":gr8".to_string(), children))
            },
            op if op == "MOV8ri_al" => {
                let children = <[Id; 1] as LanguageChildren>::from_vec(children);
                Ok(Node::Mov8ri("$al".to_string(), children))
            },
            op if op == "MOV8rm" => {
                let children = <[Id; 4] as LanguageChildren>::from_vec(children);
                Ok(Node::Mov8rm(":gr8".to_string(), children))
            },
            op if op == "MOVSX32rm8" => {
                let children = <[Id; 4] as LanguageChildren>::from_vec(children);
                Ok(Node::Movsx32rm8(":gr32".to_string(), children))
            },
            op if op == "MOVSX64rm32" => {
                let children = <[Id; 4] as LanguageChildren>::from_vec(children);
                Ok(Node::Movsx64rm32(":gr64_nosp".to_string(), children))
            },
            op if op == "MOVSX32rr8" => {
                let children = <[Id; 1] as LanguageChildren>::from_vec(children);
                Ok(Node::Movsx32rr8(":gr8".to_string(), children))
            },
            op if op == "MOVSX32rr16" => {
                let children = <[Id; 1] as LanguageChildren>::from_vec(children);
                Ok(Node::Movsx32rr16(":gr32".to_string(), children))
            },
            op if op == "MOVSX64rr32" => {
                let children = <[Id; 1] as LanguageChildren>::from_vec(children);
                Ok(Node::Movsx64rr32(":gr64_nosp".to_string(), children))
            },
            op if op == "MOVZX32rm8" => {
                let children = <[Id; 4] as LanguageChildren>::from_vec(children);
                Ok(Node::Movzx32rm8(":gr32".to_string(), children))
            },
            op if op == "MOVZX64rm32" => {
                let children = <[Id; 4] as LanguageChildren>::from_vec(children);
                Ok(Node::Movzx64rm32(":gr64_nosp".to_string(), children))
            },
            op if op == "MOVZX64rr32" => {
                let children = <[Id; 1] as LanguageChildren>::from_vec(children);
                Ok(Node::Movzx64rr32(":gr64_nosp".to_string(), children))
            },
            op if op == "MOVZX32rr8" => {
                let children = <[Id; 1] as LanguageChildren>::from_vec(children);
                Ok(Node::Movzx32rr8(":gr32".to_string(), children))
            },
            op if op == "MOVZX64rr8" => {
                let children = <[Id; 1] as LanguageChildren>::from_vec(children);
                Ok(Node::Movzx64rr8(":gr64_nosp".to_string(), children))
            },
            op if op == "NEG8r" => {
                let children = <[Id; 1] as LanguageChildren>::from_vec(children);
                Ok(Node::Neg8r(":gr8".to_string(), children))
            },
            op if op.starts_with("$") => {
                Ok(Node::Register(op.to_string()))
            },
            op if op == "OR32ri" => {
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::Or32ri(":gr32".to_string(), children))
            },
            op if op == "OR32rm" => {
                let children = <[Id; 5] as LanguageChildren>::from_vec(children);
                Ok(Node::Or32rm(":gr32".to_string(), children))
            },
            op if op == "OR32rr" => {
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::Or32rr(":gr32".to_string(), children))
            },
            op if op == "OR64ri32" => {
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::Or64ri32(":gr64".to_string(), children))
            },
            op if op == "OR64rm" => {
                let children = <[Id; 5] as LanguageChildren>::from_vec(children);
                Ok(Node::Or64rm(":gr64".to_string(), children))
            },
            op if op == "OR64rr" => {
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::Or64rr(":gr64".to_string(), children))
            },
            op if op == "RET64" => {
                let children = <[Id; 1] as LanguageChildren>::from_vec(children);
                Ok(Node::Ret64(children))
            },
            op if op == "SAR32rCl" => {
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::Sar32rCl(":gr32".to_string(), children))
            },
            op if op == "SAR32ri" => {
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::Sar32ri(":gr32".to_string(), children))
            },
            op if op == "SAR64ri" => {
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::Sar64ri(":gr64".to_string(), children))
            },
            op if op == "SETCCr" => {
                let children = <[Id; 1] as LanguageChildren>::from_vec(children);
                Ok(Node::Setccr(":gr8".to_string(), children))
            },
            op if op == "SHL32rCl" => {
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::Shl32rCl(":gr32".to_string(), children))
            },
            op if op == "SHL32ri" => {
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::Shl32ri(":gr32".to_string(), children))
            },
            op if op == "SHL64ri" => {
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::Shl64ri(":gr64".to_string(), children))
            },
            op if op == "SHR32rCl" => {
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::Shr32rCl(":gr32".to_string(), children))
            },
            op if op == "SHR32ri" => {
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::Shr32ri(":gr32".to_string(), children))
            },
            op if op == "SHR64ri" => {
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::Shr64ri(":gr64".to_string(), children))
            },
            op if op == "SUB32ri" => {
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::Sub32ri(":gr32".to_string(), children))
            },
            op if op == "SUB32rm" => {
                let children = <[Id; 5] as LanguageChildren>::from_vec(children);
                Ok(Node::Sub32rm(":gr32".to_string(), children))
            },
            op if op == "SUB32rr" => {
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::Sub32rr(":gr32".to_string(), children))
            },
            op if op == "SUB64ri32" => {
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::Sub64ri32(":gr64".to_string(), children))
            },
            op if op == "SUB64rm" => {
                let children = <[Id; 5] as LanguageChildren>::from_vec(children);
                Ok(Node::Sub64rm(":gr64".to_string(), children))
            },
            op if op == "SUB64rr" => {
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::Sub64rr(":gr64".to_string(), children))
            },
            op if op == "XOR32ri" => {
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::Xor32ri(":gr32".to_string(), children))
            },
            op if op == "XOR32rm" => {
                let children = <[Id; 5] as LanguageChildren>::from_vec(children);
                Ok(Node::Xor32rm(":gr32".to_string(), children))
            },
            op if op == "XOR32rr" => {
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::Xor32rr(":gr32".to_string(), children))
            },
            op if op == "XOR64ri32" => {
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::Xor64ri32(":gr64".to_string(), children))
            },
            op if op == "XOR64rm" => {
                let children = <[Id; 5] as LanguageChildren>::from_vec(children);
                Ok(Node::Xor64rm(":gr64".to_string(), children))
            },
            op if op == "XOR64rr" => {
                let children = <[Id; 2] as LanguageChildren>::from_vec(children);
                Ok(Node::Xor64rr(":gr64".to_string(), children))
            },
            _ => Err(FromOpError::new(op, children)),
        }
    }
}

impl Display for Node {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Node::Nop(..) => write!(f, "nop"),
            Node::OpAdd(ty, ..) => write!(f, "add {}", ty),
            Node::OpAlloca(ty, tag) => write!(f, "{}:{}", tag, ty),
            Node::OpAnd(ty, ..) => write!(f, "and {}", ty),
            Node::OpAshr(ty, ..) => write!(f, "ashr {}", ty),
            Node::OpBr(..) => write!(f, "br"),
            Node::OpBrUncond(..) => write!(f, "br_uncond"),
            Node::OpCall(ty, ..) => write!(f, "call {}", ty),
            Node::OpConstant(ty, tag) => write!(f, "{} {}", ty, tag),
            Node::OpIcmp(ty, pred, _) => write!(f, "icmp {} {}", pred, ty),
            Node::OpGetElementPtr(..) => write!(f, "getelementptr"),
            Node::OpLabel(label) => write!(f, "{}", label),
            Node::OpLoad(ty, ..) => write!(f, "load {}", ty),
            Node::OpLshr(ty, ..) => write!(f, "lshr {}", ty),
            Node::OpMul(ty, ..) => write!(f, "mul {}", ty),
            Node::OpOr(ty, ..) => write!(f, "or {}", ty),
            Node::OpPhi(ty, ..) => write!(f, "phi {}", ty),
            Node::OpRet(ty, ..) => write!(f, "ret {}", ty),
            Node::OpSdiv(ty, ..) => write!(f, "sdiv {}", ty),
            Node::OpSelect(ty1, ty2, ..) => write!(f, "select {} {}", ty1, ty2),
            Node::OpSext(ty1, ty2, _) => write!(f, "sext {} to {}", ty1, ty2),
            Node::OpShl(ty, ..) => write!(f, "shl {}", ty),
            Node::OpSrem(ty, ..) => write!(f, "srem {}", ty),
            Node::OpStore(ty, ..) => write!(f, "store {}", ty),
            Node::OpSub(ty, ..) => write!(f, "sub {}", ty),
            Node::OpTrunc(ty1, ty2, _) => write!(f, "trunc {} to {}", ty1, ty2),
            Node::OpUdiv(ty, ..) => write!(f, "udiv {}", ty),
            Node::OpUrem(ty, ..) => write!(f, "urem {}", ty),
            Node::OpXor(ty, ..) => write!(f, "xor {}", ty),
            Node::OpZext(ty1, ty2, _) => write!(f, "zext {} to {}", ty1, ty2),
            Node::Add8ri(reg, _) => write!(f, "{} = ADD8ri", reg),
            Node::Add32ri(reg, _) => write!(f, "{} = ADD32ri", reg),
            Node::Add32rm(reg, _) => write!(f, "{} = ADD32rm", reg),
            Node::Add32rr(reg, _) => write!(f, "{} = ADD32rr", reg),
            Node::Add64ri32(reg, _) => write!(f, "{} = ADD64ri32", reg),
            Node::Add64rm(reg, _) => write!(f, "{} = ADD64rm", reg),
            Node::AdjCallStackDown => write!(f, "ADJCALLSTACKDOWN64 0 0 0"),
            Node::AdjCallStackUp(..) => write!(f, "ADJCALLSTACKUP64 0 0"),
            Node::Add64rr(reg, _) => write!(f, "{} = ADD64rr", reg),
            Node::And8ri(reg, _) => write!(f, "{} = AND8ri", reg),
            Node::And32ri(reg, _) => write!(f, "{} = AND32ri", reg),
            Node::And32rm(reg, _) => write!(f, "{} = AND32rm", reg),
            Node::And32rr(reg, _) => write!(f, "{} = AND32rr", reg),
            Node::And64ri32(reg, _) => write!(f, "{} = AND64ri32", reg),
            Node::And64rm(reg, _) => write!(f, "{} = AND64rm", reg),
            Node::And64rr(reg, _) => write!(f, "{} = AND64rr", reg),
            Node::Call64Pcrel32(..) => write!(f, "CALL64pcrel32"),
            Node::Cdq(..) => write!(f, "CDQ"),
            Node::Cmov32rr(reg, _) => write!(f, "{} = CMOV32rr", reg),
            Node::Cmov64rr(reg, _) => write!(f, "{} = CMOV64rr", reg),
            Node::Cmp8ri(..) => write!(f, "CMP8ri"),
            Node::Cmp32ri(..) => write!(f, "CMP32ri"),
            Node::Cmp32rr(..) => write!(f, "CMP32rr"),
            Node::Cmp64ri32(..) => write!(f, "CMP64ri32"),
            Node::Cmp64rr(..) => write!(f, "CMP64rr"),
            Node::Copy(reg, _) => write!(f, "{} = COPY", reg),
            Node::CopySub16bit(reg, _) => write!(f, "{} = COPY", reg),
            Node::CopySub32bit(reg, _) => write!(f, "{} = COPY", reg),
            Node::CopySub8bit(reg, _) => write!(f, "{} = COPY", reg),
            Node::Div32m(..) => write!(f, "DIV32m"),
            Node::Div32r(..) => write!(f, "DIV32r"),
            Node::Idiv32m(..) => write!(f, "IDIV32m"),
            Node::Idiv32r(..) => write!(f, "IDIV32r"),
            Node::Imul32rri(reg, _) => write!(f, "{} = IMUL32rri", reg),
            Node::Imul32rm(reg, _) => write!(f, "{} = IMUL32rm", reg),
            Node::Imul32rmi(reg, _) => write!(f, "{} = IMUL32rmi", reg),
            Node::Imul32rr(reg, _) => write!(f, "{} = IMUL32rr", reg),
            Node::Imul64rri32(reg, _) => write!(f, "{} = IMUL64rri32", reg),
            Node::Imul64rm(reg, _) => write!(f, "{} = IMUL64rm", reg),
            Node::Imul64rmi32(reg, _) => write!(f, "{} = IMUL64rmi32", reg),
            Node::Imul64rr(reg, _) => write!(f, "{} = IMUL64rr", reg),
            Node::Jcc1(..) => write!(f, "JCC_1"),
            Node::Jmp1(..) => write!(f, "JMP_1"),
            Node::Kill(reg, _) => write!(f, "{} = KILL", reg),
            Node::Lea64r(reg, _) => write!(f, "{} = LEA64r", reg),
            Node::Mov16mi(..) => write!(f, "MOV16mi"),
            Node::Mov16mr(..) => write!(f, "MOV16mr"),
            Node::Mov32mi(..) => write!(f, "MOV32mi"),
            Node::Mov32mr(..) => write!(f, "MOV32mr"),
            Node::Mov32r0(reg) => write!(f, "{} = MOV32r0", reg),
            Node::Mov32ri(reg, _) => write!(f, "{} = MOV32ri", reg),
            Node::Mov16rm(reg, _) => write!(f, "{} = MOV16rm", reg),
            Node::Mov32rm(reg, _) => write!(f, "{} = MOV32rm", reg),
            Node::Mov64mi32(..) => write!(f, "MOV64mi32"),
            Node::Mov64mr(..) => write!(f, "MOV64mr"),
            Node::Mov64ri(reg, _) => write!(f, "{} = MOV64ri", reg),
            Node::Mov64rm(reg, _) => write!(f, "{} = MOV64rm", reg),
            Node::Mov8mi(..) => write!(f, "MOV8mi"),
            Node::Mov8mr(..) => write!(f, "MOV8mr"),
            Node::Mov8ri(reg, _) => write!(f, "{} = MOV8ri", reg),
            Node::Mov8rm(reg, _) => write!(f, "{} = MOV8rm", reg),
            Node::Movsx32rm8(reg, _) => write!(f, "{} = MOVSX32rm8", reg),
            Node::Movsx64rm32(reg, _) => write!(f, "{} = MOVSX64rm32", reg),
            Node::Movsx32rr8(reg, _) => write!(f, "{} = MOVSX32rr8", reg),
            Node::Movsx32rr16(reg, _) => write!(f, "{} = MOVSX32rr16", reg),
            Node::Movsx64rr32(reg, _) => write!(f, "{} = MOVSX64rr32", reg),
            Node::Movzx32rm8(reg, _) => write!(f, "{} = MOVZX32rm8", reg),
            Node::Movzx64rm32(reg, _) => write!(f, "{} = MOVZX64rm32", reg),
            Node::Movzx64rr32(reg, _) => write!(f, "{} = MOVZX64rr32", reg),
            Node::Movzx32rr8(reg, _) => write!(f, "{} = MOVZX32rr8", reg),
            Node::Movzx64rr8(reg, _) => write!(f, "{} = MOVZX64rr8", reg),
            Node::Neg8r(reg, _) => write!(f, "{} = NEG8r", reg),
            Node::Or32ri(reg, _) => write!(f, "{} = OR32ri", reg),
            Node::Or32rm(reg, _) => write!(f, "{} = OR32rm", reg),
            Node::Or32rr(reg, _) => write!(f, "{} = OR32rr", reg),
            Node::Or64ri32(reg, _) => write!(f, "{} = OR64ri32", reg),
            Node::Or64rm(reg, _) => write!(f, "{} = OR64rm", reg),
            Node::Or64rr(reg, _) => write!(f, "{} = OR64rr", reg),
            Node::Phi(reg, _) => write!(f, "{} = PHI", reg),
            Node::Register(reg) => write!(f, "{}", reg),
            Node::Ret64(..) => write!(f, "RET64"),
            Node::Sar32rCl(reg, _) => write!(f, "{} = SAR32rCl", reg),
            Node::Sar32ri(reg, _) => write!(f, "{} = SAR32ri", reg),
            Node::Sar64ri(reg, _) => write!(f, "{} = SAR64ri", reg),
            Node::Setccr(reg, _) => write!(f, "{} = SETCCr", reg),
            Node::Shl32rCl(reg, _) => write!(f, "{} = SHL32rCl", reg),
            Node::Shl32ri(reg, _) => write!(f, "{} = SHL32ri", reg),
            Node::Shl64ri(reg, _) => write!(f, "{} = SHL64ri", reg),
            Node::Shr32rCl(reg, _) => write!(f, "{} = SHR32rCl", reg),
            Node::Shr32ri(reg, _) => write!(f, "{} = SHR32ri", reg),
            Node::Shr64ri(reg, _) => write!(f, "{} = SHR64ri", reg),
            Node::Sub32ri(reg, _) => write!(f, "{} = SUB32ri", reg),
            Node::Sub32rm(reg, _) => write!(f, "{} = SUB32rm", reg),
            Node::Sub32rr(reg, _) => write!(f, "{} = SUB32rr", reg),
            Node::Sub64ri32(reg, _) => write!(f, "{} = SUB64ri32", reg),
            Node::Sub64rm(reg, _) => write!(f, "{} = SUB64rm", reg),
            Node::Sub64rr(reg, _) => write!(f, "{} = SUB64rr", reg),
            Node::Xor32ri(reg, _) => write!(f, "{} = XOR32ri", reg),
            Node::Xor32rm(reg, _) => write!(f, "{} = XOR32rm", reg),
            Node::Xor32rr(reg, _) => write!(f, "{} = XOR32rr", reg),
            Node::Xor64ri32(reg, _) => write!(f, "{} = XOR64ri32", reg),
            Node::Xor64rm(reg, _) => write!(f, "{} = XOR64rm", reg),
            Node::Xor64rr(reg, _) => write!(f, "{} = XOR64rr", reg),
        }
    }
}
