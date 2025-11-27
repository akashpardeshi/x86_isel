use std::str::FromStr;

use egg::*;

use crate::setup::*;

pub fn get_terminator_rewrites() -> Vec<Rewrite<Node, TypeInfo>> {
    vec![
        rewrite!("ret16r";
            "(ret_i16 ?reg16)" => "(RET64 (COPY_ax ?reg16))"
            if is_reg16("?reg16")),
        rewrite!("ret32r";
            "(ret_i32 ?reg32)" => "(RET64 (COPY_eax ?reg32))"
            if is_reg32("?reg32")),
        rewrite!("ret64r";
            "(ret_i64 ?reg64)" => "(RET64 (COPY_rax ?reg64))"
            if is_reg64("?reg64")),
        rewrite!("ret64_ptr";
            "(ret_ptr ?addr)" => "(RET64 (COPY_rax ?addr))"
            if is_mem("?addr")),
        rewrite!("ret32void";
            "(ret_void ?x)" => "(RET64 $noreg)"),

        rewrite!("br";
            "(br ?cond ?l1 ?l2)" => "(nop (JCC_1 ?l2 ?cond) (JMP_1 ?l1))"),
        rewrite!("br_uncond";
            "(br_uncond ?l1)" => "(JMP_1 ?l1)"),
    ]
}

pub fn get_binary_rewrites() -> Vec<Rewrite<Node, TypeInfo>> {
    vec![
        rewrite!("add8ri";
            "(add_i8 ?reg8 ?imm8)" => "(ADD8ri ?reg8 ?imm8)"
            if is_reg8("?reg8") if is_imm8("?imm8")),
        rewrite!("add32rr";
            "(add_i32 ?reg32_1 ?reg32_2)" => "(ADD32rr ?reg32_1 ?reg32_2)"
            if is_reg32("?reg32_1") if is_reg32("?reg32_2")),
        rewrite!("add32ri";
            "(add_i32 ?reg32 ?imm32)" => "(ADD32ri ?reg32 ?imm32)"
            if is_reg32("?reg32") if is_imm32("?imm32")),
        rewrite!("add32rm";
            "(add_i32 ?reg32 (load_i32 ?addr))" => "(ADD32rm ?reg32 ?addr constant_i64_1 $noreg constant_i64_0)"
            if is_reg32("?reg32") if is_mem("?addr")),
        rewrite!("add64rr";
            "(add_i64 ?reg64_1 ?reg64_2)" => "(ADD64rr ?reg64_1 ?reg64_2)"
            if is_reg64("?reg64_1") if is_reg64("?reg64_2")),
        rewrite!("add64ri";
            "(add_i64 ?reg64 ?imm64)" => "(ADD64ri32 ?reg64 ?imm64)"
            if is_reg64("?reg64") if is_imm64("?imm64")),
        rewrite!("add64rm";
            "(add_i64 ?reg64 (load_i64 ?addr))" => "(ADD64rm ?reg64 ?addr constant_i64_1 $noreg constant_i64_0)"
            if is_reg64("?reg64") if is_mem("?addr")),

        rewrite!("sub32rr";
            "(sub_i32 ?reg32_1 ?reg32_2)" => "(SUB32rr ?reg32_1 ?reg32_2)"
            if is_reg32("?reg32_1") if is_reg32("?reg32_2")),
        rewrite!("sub32ri";
            "(sub_i32 ?reg32 ?imm32)" => "(SUB32ri ?reg32 ?imm32)"
            if is_reg32("?reg32") if is_imm32("?imm32")),
        rewrite!("sub32rm";
            "(sub_i32 ?reg32 (load_i32 ?addr))" => "(SUB32rm ?reg32 ?addr constant_i64_1 $noreg constant_i64_0)"
            if is_reg32("?reg32") if is_mem("?addr")),
        rewrite!("sub64rr";
            "(sub_i64 ?reg64_1 ?reg64_2)" => "(SUB64rr ?reg64_1 ?reg64_2)"
            if is_reg64("?reg64_1") if is_reg64("?reg64_2")),
        rewrite!("sub64ri";
            "(sub_i64 ?reg64 ?imm64)" => "(SUB64ri32 ?reg64 ?imm64)"
            if is_reg64("?reg64") if is_imm64("?imm64")),
        rewrite!("sub64rm";
            "(sub_i64 ?reg64 (load_i64 ?addr))" => "(SUB64rm ?reg64 ?addr constant_i64_1 $noreg constant_i64_0)"
            if is_reg64("?reg64") if is_mem("?addr")),

        rewrite!("mul32rr";
            "(mul_i32 ?reg32_1 ?reg32_2)" => "(IMUL32rr ?reg32_1 ?reg32_2)"
            if is_reg32("?reg32_1") if is_reg32("?reg32_2")),
        rewrite!("mul32ri";
            "(mul_i32 ?reg32 ?imm32)" => "(IMUL32rri ?reg32 ?imm32)"
            if is_reg32("?reg32") if is_imm32("?imm32")),
        rewrite!("mul32rm";
            "(mul_i32 ?reg32 (load_i32 ?addr))" => "(IMUL32rm ?reg32 ?addr constant_i64_1 $noreg constant_i64_0)"
            if is_reg32("?reg32") if is_mem("?addr")),
        rewrite!("mul32mi";
            "(mul_i32 (load_i32 ?addr) ?imm32)" => "(IMUL32rmi ?addr constant_i64_1 $noreg constant_i64_0 ?imm32)"
            if is_mem("?addr") if is_imm32("?imm32")),

        rewrite!("mul64rr";
            "(mul_i64 ?reg64_1 ?reg64_2)" => "(IMUL64rr ?reg64_1 ?reg64_2)"
            if is_reg64("?reg64_1") if is_reg64("?reg64_2")),
        rewrite!("mul64ri";
            "(mul_i64 ?reg64 ?imm64)" => "(IMUL64rri32 ?reg64 ?imm64)"
            if is_reg64("?reg64") if is_imm64("?imm64")),
        rewrite!("mul64rm";
            "(mul_i64 ?reg64 (load_i64 ?addr))" => "(IMUL64rm ?reg64 ?addr constant_i64_1 $noreg constant_i64_0)"
            if is_reg64("?reg64") if is_mem("?addr")),
        rewrite!("mul64mi";
            "(mul_i64 (load_i64 ?addr) ?imm64)" => "(IMUL64rmi32 ?addr constant_i64_1 $noreg constant_i64_0 ?imm64)"
            if is_mem("?addr") if is_imm64("?imm64")),

        rewrite!("udiv32rr";
            "(udiv_i32 ?reg32_1 ?reg32_2)" =>
            "(COPY_gr32 (DIV32r_eax (nop (COPY_eax ?reg32_1) (COPY_edx MOV32r0)) ?reg32_2))"
            if is_reg32("?reg32_1") if is_reg32("?reg32_2")),
        rewrite!("udiv32ri";
            "(udiv_i32 ?reg32 ?imm32)" =>
            "(COPY_gr32 (DIV32r_eax (nop (COPY_eax ?reg32) (COPY_edx MOV32r0)) (MOV32ri ?imm32)))"
            if is_reg32("?reg32") if is_imm32("?imm32")),
        rewrite!("udiv32rm";
            "(udiv_i32 ?reg32 (load_i32 ?addr))" =>
            "(COPY_gr32 (DIV32m_eax (nop (COPY_eax ?reg32) (COPY_edx MOV32r0)) ?addr constant_i64_1 $noreg constant_i64_0))"
            if is_reg32("?reg32") if is_mem("?addr")),

        rewrite!("sdiv32rr";
            "(sdiv_i32 ?reg32_1 ?reg32_2)" =>
            "(COPY_gr32 (IDIV32r_eax (CDQ (COPY_eax ?reg32_1)) ?reg32_2))"
            if is_reg32("?reg32_1") if is_reg32("?reg32_2")),
        rewrite!("sdiv32ri";
            "(sdiv_i32 ?reg32 ?imm32)" =>
            "(COPY_gr32 (IDIV32r_eax (CDQ (COPY_eax ?reg32)) (MOV32ri ?imm32)))"
            if is_reg32("?reg32") if is_imm32("?imm32")),
        rewrite!("sdiv32rm";
            "(sdiv_i32 ?reg32 (load_i32 ?addr))" =>
            "(COPY_gr32 (IDIV32m_eax (CDQ (COPY_eax ?reg32)) ?addr constant_i64_1 $noreg constant_i64_0))"
            if is_reg32("?reg32") if is_mem("?addr")),

        rewrite!("urem32rr";
            "(urem_i32 ?reg32_1 ?reg32_2)" =>
            "(COPY_gr32 (DIV32r_edx (nop (COPY_eax ?reg32_1) (COPY_edx MOV32r0)) ?reg32_2))"
            if is_reg32("?reg32_1") if is_reg32("?reg32_2")),
        rewrite!("urem32ri";
            "(urem_i32 ?reg32 ?imm32)" =>
            "(COPY_gr32 (DIV32r_edx (nop (COPY_eax ?reg32) (COPY_edx MOV32r0)) (MOV32ri ?imm32)))"
            if is_reg32("?reg32") if is_imm32("?imm32")),
        rewrite!("urem32rm";
            "(urem_i32 ?reg32 (load_i32 ?addr))" =>
            "(COPY_gr32 (DIV32m_edx (nop (COPY_eax ?reg32) (COPY_edx MOV32r0)) ?addr constant_i64_1 $noreg constant_i64_0))"
            if is_reg32("?reg32") if is_mem("?addr")),

        rewrite!("srem32rr";
            "(srem_i32 ?reg32_1 ?reg32_2)" =>
            "(COPY_gr32 (IDIV32r_edx (CDQ (COPY_eax ?reg32_1)) ?reg32_2))"
            if is_reg32("?reg32_1") if is_reg32("?reg32_2")),
        rewrite!("srem32ri";
            "(srem_i32 ?reg32 ?imm32)" =>
            "(COPY_gr32 (IDIV32r_edx (CDQ (COPY_eax ?reg32)) (MOV32ri ?imm32)))"
            if is_reg32("?reg32") if is_imm32("?imm32")),
        rewrite!("srem32rm";
            "(srem_i32 ?reg32 (load_i32 ?addr))" =>
            "(COPY_gr32 (IDIV32m_edx (CDQ (COPY_eax ?reg32)) ?addr constant_i64_1 $noreg constant_i64_0))"
            if is_reg32("?reg32") if is_mem("?addr")),
    ]
}

pub fn get_bitwise_rewrites() -> Vec<Rewrite<Node, TypeInfo>> {
    vec![
        rewrite!("shl32rr";
            "(shl_i32 ?reg32_1 ?reg32_2)" => "(SHL32rCl (KILL_cl (COPY_ecx ?reg32_1)) ?reg32_2)"
            if is_reg32("?reg32_1") if is_reg32("?reg32_2")),
        rewrite!("shl32ri";
            "(shl_i32 ?reg32 ?imm32)" => "(SHL32ri ?reg32 ?imm32)"
            if is_reg32("?reg32") if is_imm32("?imm32")),
        rewrite!("shl64ri";
            "(shl_i64 ?reg64 ?imm64)" => "(SHL64ri ?reg64 ?imm64)"
            if is_reg64("?reg64") if is_imm64("?imm64")),

        rewrite!("lshr32rr";
            "(lshr_i32 ?reg32_1 ?reg32_2)" => "(SHR32rCl (KILL_cl (COPY_ecx ?reg32_1)) ?reg32_2)"
            if is_reg32("?reg32_1") if is_reg32("?reg32_2")),
        rewrite!("lshr32ri";
            "(lshr_i32 ?reg32 ?imm32)" => "(SHR32ri ?reg32 ?imm32)"
            if is_reg32("?reg32") if is_imm32("?imm32")),
        rewrite!("lshr64ri";
            "(lshr_i64 ?reg64 ?imm64)" => "(SHR64ri ?reg64 ?imm64)"
            if is_reg64("?reg64") if is_imm64("?imm64")),

        rewrite!("ashr32rr";
            "(ashr_i32 ?reg32_1 ?reg32_2)" => "(SAR32rCl (KILL_cl (COPY_ecx ?reg32_1)) ?reg32_2)"
            if is_reg32("?reg32_1") if is_reg32("?reg32_2")),
        rewrite!("ashr32ri";
            "(ashr_i32 ?reg32 ?imm32)" => "(SAR32ri ?reg32 ?imm32)"
            if is_reg32("?reg32") if is_imm32("?imm32")),
        rewrite!("ashr64ri";
            "(ashr_i64 ?reg64 ?imm64)" => "(SAR64ri ?reg64 ?imm64)"
            if is_reg64("?reg64") if is_imm64("?imm64")),

        rewrite!("and32rr";
            "(and_i32 ?reg32_1 ?reg32_2)" => "(AND32rr ?reg32_1 ?reg32_2)"
            if is_reg32("?reg32_1") if is_reg32("?reg32_2")),
        rewrite!("and32ri";
            "(and_i32 ?reg32 ?imm32)" => "(AND32ri ?reg32 ?imm32)"
            if is_reg32("?reg32") if is_imm32("?imm32")),
        rewrite!("and32rm";
            "(and_i32 ?reg32 (load_i32 ?addr))" => "(AND32rm ?reg32 ?addr constant_i64_1 $noreg constant_i64_0)"
            if is_reg32("?reg32") if is_mem("?addr")),
        rewrite!("and64rr";
            "(and_i64 ?reg64_1 ?reg64_2)" => "(AND64rr ?reg64_1 ?reg64_2)"
            if is_reg64("?reg64_1") if is_reg64("?reg64_2")),
        rewrite!("and64ri";
            "(and_i64 ?reg64 ?imm64)" => "(AND64ri32 ?reg64 ?imm64)"
            if is_reg64("?reg64") if is_imm64("?imm64")),
        rewrite!("and64rm";
            "(and_i64 ?reg64 (load_i64 ?addr))" => "(AND64rm ?reg64 ?addr constant_i64_1 $noreg constant_i64_0)"
            if is_reg64("?reg64") if is_mem("?addr")),

        rewrite!("or32rr";
            "(or_i32 ?reg32_1 ?reg32_2)" => "(OR32rr ?reg32_1 ?reg32_2)"
            if is_reg32("?reg32_1") if is_reg32("?reg32_2")),
        rewrite!("or32ri";
            "(or_i32 ?reg32 ?imm32)" => "(OR32ri ?reg32 ?imm32)"
            if is_reg32("?reg32") if is_imm32("?imm32")),
        rewrite!("or32rm";
            "(or_i32 ?reg32 (load_i32 ?addr))" => "(OR32rm ?reg32 ?addr constant_i64_1 $noreg constant_i64_0)"
            if is_reg32("?reg32") if is_mem("?addr")),
        rewrite!("or64rr";
            "(or_i64 ?reg64_1 ?reg64_2)" => "(OR64rr ?reg64_1 ?reg64_2)"
            if is_reg64("?reg64_1") if is_reg64("?reg64_2")),
        rewrite!("or64ri";
            "(or_i64 ?reg64 ?imm64)" => "(OR64ri32 ?reg64 ?imm64)"
            if is_reg64("?reg64") if is_imm64("?imm64")),
        rewrite!("or64rm";
            "(or_i64 ?reg64 (load_i64 ?addr))" => "(OR64rm ?reg64 ?addr constant_i64_1 $noreg constant_i64_0)"
            if is_reg64("?reg64") if is_mem("?addr")),

        rewrite!("xor32rr";
            "(xor_i32 ?reg32_1 ?reg32_2)" => "(XOR32rr ?reg32_1 ?reg32_2)"
            if is_reg32("?reg32_1") if is_reg32("?reg32_2")),
        rewrite!("xor32ri";
            "(xor_i32 ?reg32 ?imm32)" => "(XOR32ri ?reg32 ?imm32)"
            if is_reg32("?reg32") if is_imm32("?imm32")),
        rewrite!("xor32rm";
            "(xor_i32 ?reg32 (load_i32 ?addr))" => "(XOR32rm ?reg32 ?addr constant_i64_1 $noreg constant_i64_0)"
            if is_reg32("?reg32") if is_mem("?addr")),
        rewrite!("xor64rr";
            "(xor_i64 ?reg64_1 ?reg64_2)" => "(XOR64rr ?reg64_1 ?reg64_2)"
            if is_reg64("?reg64_1") if is_reg64("?reg64_2")),
        rewrite!("xor64ri";
            "(xor_i64 ?reg64 ?imm64)" => "(XOR64ri32 ?reg64 ?imm64)"
            if is_reg64("?reg64") if is_imm64("?imm64")),
        rewrite!("xor64rm";
            "(xor_i64 ?reg64 (load_i64 ?addr))" => "(XOR64rm ?reg64 ?addr constant_i64_1 $noreg constant_i64_0)"
            if is_reg64("?reg64") if is_mem("?addr")),
    ]
}

pub fn get_memory_rewrites() -> Vec<Rewrite<Node, TypeInfo>> {
    vec![
        rewrite!("load8";
            "(load_i8 ?addr)" => "(MOV8rm ?addr constant_i64_1 $noreg constant_i64_0)"
            if is_mem("?addr")),
        rewrite!("load16";
            "(load_i16 ?addr)" => "(MOV16rm ?addr constant_i64_1 $noreg constant_i64_0)"
            if is_mem("?addr")),
        rewrite!("load32";
            "(load_i32 ?addr)" => "(MOV32rm ?addr constant_i64_1 $noreg constant_i64_0)"
            if is_mem("?addr")),
        rewrite!("load64";
            "(load_i64 ?addr)" => "(MOV64rm ?addr constant_i64_1 $noreg constant_i64_0)"
            if is_mem("?addr")),
        rewrite!("load_ptr_local";
            "(load_ptr ?addr)" => "(MOV64rm ?addr constant_i64_1 $noreg constant_i64_0)"
            if is_local("?addr")),
        rewrite!("load_ptr_global";
            "(load_ptr ?addr)" => "(MOV64rm $noreg constant_i64_1 $noreg ?addr)"
            if is_global("?addr")),

        rewrite!("store8rm";
            "(store_i8 ?reg8 ?addr)" => "(MOV8mr ?reg8 ?addr constant_i64_1 $noreg constant_i64_0)"
            if is_reg8("?reg8") if is_mem("?addr")),
        rewrite!("store8im";
            "(store_i8 ?imm8 ?addr)" => "(MOV8mi ?imm8 ?addr constant_i64_1 $noreg constant_i64_0)"
            if is_imm8("?imm8") if is_mem("?addr")),

        rewrite!("store16rm";
            "(store_i16 ?reg16 ?addr)" => "(MOV16mr ?reg16 ?addr constant_i64_1 $noreg constant_i64_0)"
            if is_reg16("?reg16") if is_mem("?addr")),
        rewrite!("store16im";
            "(store_i16 ?imm16 ?addr)" => "(MOV16mi ?imm16 ?addr constant_i64_1 $noreg constant_i64_0)"
            if is_imm16("?imm16") if is_mem("?addr")),

        rewrite!("store32rm";
            "(store_i32 ?reg32 ?addr)" => "(MOV32mr ?reg32 ?addr constant_i64_1 $noreg constant_i64_0)"
            if is_reg32("?reg32") if is_mem("?addr")),
        rewrite!("store32im";
            "(store_i32 ?imm32 ?addr)" => "(MOV32mi ?imm32 ?addr constant_i64_1 $noreg constant_i64_0)"
            if is_imm32("?imm32") if is_mem("?addr")),

        rewrite!("store64rm";
            "(store_i64 ?reg64 ?addr)" => "(MOV64mr ?reg64 ?addr constant_i64_1 $noreg constant_i64_0)"
            if is_reg64("?reg64") if is_mem("?addr")),
        rewrite!("store64im";
            "(store_i64 ?imm64 ?addr)" => "(MOV64mi32 ?imm64 ?addr constant_i64_1 $noreg constant_i64_0)"
            if is_imm64("?imm64") if is_mem("?addr")),

        rewrite!("store_ptr_local";
            "(store_ptr ?addr1 ?addr2)" =>
            "(MOV64mr (LEA64r ?addr1 constant_i64_1 $noreg constant_i64_0) ?addr2 constant_i64_1 $noreg constant_i64_0)"
            if is_mem("?addr1") if is_local("?addr2")),
        rewrite!("store_ptr_global";
            "(store_ptr ?addr1 ?addr2)" =>
            "(MOV64mr (LEA64r ?addr1 constant_i64_1 $noreg constant_i64_0) $noreg constant_i64_1 $noreg ?addr2)"
            if is_mem("?addr1") if is_global("?addr2")),
        rewrite!("store_null_local";
            "(store_ptr constant_i64_0 ?addr2)" =>
            "(MOV64mi32 constant_i32_0 ?addr2 constant_i64_1 $noreg constant_i64_0)"
            if is_local("?addr2")),

        rewrite!("gep_local_0_imm64";
            "(getelementptr ?base constant_i64_0 ?idx)" => GEPApplier
            if is_local("?base") if is_imm64("?idx")),
        rewrite!("gep_local_0_imm32";
            "(getelementptr ?base constant_i32_0 ?idx)" => GEPApplier
            if is_local("?base") if is_imm32("?idx")),

        rewrite!("gep_local_0_reg64";
            "(getelementptr ?base constant_i64_0 ?idx)" => GEPApplier
            if is_local("?base") if is_reg64("?idx")),

        rewrite!("gep_global_0_imm64";
            "(getelementptr ?base constant_i64_0 ?idx)" => GEPApplier
            if is_global("?base") if is_imm64("?idx")),
        rewrite!("gep_global_0_reg64";
            "(getelementptr ?base constant_i64_0 ?idx)" => GEPApplier
            if is_global("?base") if is_reg64("?idx")),

        rewrite!("gep_local_imm32";
            "(getelementptr ?base ?idx)" => GEPApplier
            if is_local("?base") if is_imm32("?idx")),
        rewrite!("gep_local_imm64";
            "(getelementptr ?base ?idx)" => GEPApplier
            if is_local("?base") if is_imm64("?idx")),
        rewrite!("gep_local_reg64";
            "(getelementptr ?base ?idx)" => GEPApplier
            if is_local("?base") if is_reg64("?idx")),
    ]
}

pub fn get_ir2ir_rewrites() -> Vec<Rewrite<Node, TypeInfo>> {
    vec![
        // Imm-Reg rules
        rewrite!("ret32i";
            "(ret_i32 ?imm32)" => "(ret_i32 (MOV32ri ?imm32))"
            if is_imm32("?imm32")),

        rewrite!("add32ir";
            "(add_i32 ?imm32 ?reg32)" => "(add_i32 ?reg32 ?imm32)"
            if is_imm32("?imm32") if is_reg32("?reg32")),
        rewrite!("sub32ir";
            "(sub_i32 ?imm32 ?reg32)" => "(sub_i32 (MOV32ri ?imm32) ?reg32)"
            if is_imm32("?imm32") if is_reg32("?reg32")),
        rewrite!("mul32ir";
            "(mul_i32 ?imm32 ?reg32)" => "(mul_i32 ?reg32 ?imm32)"
            if is_imm32("?imm32") if is_reg32("?reg32")),
        rewrite!("udiv32ir";
            "(udiv_i32 ?imm32 ?reg32)" => "(udiv_i32 (MOV32ri ?imm32) ?reg32)"
            if is_imm32("?imm32") if is_reg32("?reg32")),
        rewrite!("sdiv32ir";
            "(sdiv_i32 ?imm32 ?reg32)" => "(sdiv_i32 (MOV32ri ?imm32) ?reg32)"
            if is_imm32("?imm32") if is_reg32("?reg32")),

        rewrite!("add64ir";
            "(add_i64 ?imm64 ?reg64)" => "(add_i64 ?reg64 ?imm64)"
            if is_imm64("?imm64") if is_reg64("?reg64")),
        rewrite!("sub64ir";
            "(sub_i64 ?imm64 ?reg64)" => "(sub_i64 (MOV64ri ?imm64) ?reg64)"
            if is_imm64("?imm64") if is_reg64("?reg64")),
        rewrite!("mul64ir";
            "(mul_i64 ?imm64 ?reg64)" => "(mul_i64 ?reg64 ?imm64)"
            if is_imm64("?imm64") if is_reg64("?reg64")),

        rewrite!("and32ir";
            "(and_i32 ?imm32 ?reg32)" => "(and_i32 ?reg32 ?imm32)"
            if is_imm32("?imm32") if is_reg32("?reg32")),
        rewrite!("or32ir";
            "(or_i32 ?imm32 ?reg32)" => "(or_i32 ?reg32 ?imm32)"
            if is_imm32("?imm32") if is_reg32("?reg32")),
        rewrite!("xor32ir";
            "(xor_i32 ?imm32 ?reg32)" => "(xor_i32 ?reg32 ?imm32)"
            if is_imm32("?imm32") if is_reg32("?reg32")),

        rewrite!("shl32ir";
            "(shl_i32 ?imm32 ?reg32)" => "(shl_i32 (MOV32ri ?imm32) ?reg32)"
            if is_imm32("?imm32") if is_reg32("?reg32")),
        rewrite!("lshr32ir";
            "(lshr_i32 ?imm32 ?reg32)" => "(lshr_i32 (MOV32ri ?imm32) ?reg32 )"
            if is_imm32("?imm32") if is_reg32("?reg32")),
        rewrite!("ashr32ir";
            "(ashr_i32 ?imm32 ?reg32)" => "(ashr_i32 (MOV32ri ?imm32) ?reg32)"
            if is_imm32("?imm32") if is_reg32("?reg32")),

        rewrite!("icmp_eq32ir";
            "(icmp_eq_i32 ?imm32 ?reg32)" =>
            "(CMP32rr_5 (MOV32ri ?imm32) ?reg32)"
            if is_reg32("?reg32") if is_imm32("?imm32")),
        rewrite!("icmp_eq64ir";
            "(icmp_eq_i64 ?imm64 ?reg64)" =>
            "(CMP64rr_5 (MOV64ri ?imm64) ?reg64)"
            if is_reg64("?reg64") if is_imm64("?imm64")),
        rewrite!("icmp_ne64ir";
            "(icmp_ne_i64 ?imm64 ?reg64)" =>
            "(CMP64rr_4 (MOV64ri ?imm64) ?reg64)"
            if is_reg64("?reg64") if is_imm64("?imm64")),

        // Strength reduction rules
        rewrite!("mul64_2_shl";
            "(mul_i64 ?reg64 constant_i64_2)" => "(shl_i64 ?reg64 constant_i64_1)"
            if is_reg64("?reg64")),
        rewrite!("mul64_4_shl";
            "(mul_i64 ?reg64 constant_i64_4)" => "(shl_i64 ?reg64 constant_i64_2)"
            if is_reg64("?reg64")),
        rewrite!("mul64_8_shl";
            "(mul_i64 ?reg64 constant_i64_8)" => "(shl_i64 ?reg64 constant_i64_3)"
            if is_reg64("?reg64")),

        rewrite!("udiv64_2_lshr";
            "(udiv_i64 ?reg64 constant_i64_2)" => "(lshr_i64 ?reg64 constant_i64_1)"
            if is_reg64("?reg64")),
        rewrite!("udiv64_4_lshr";
            "(udiv_i64 ?reg64 constant_i64_4)" => "(lshr_i64 ?reg64 constant_i64_2)"
            if is_reg64("?reg64")),
        rewrite!("udiv64_8_lshr";
            "(udiv_i64 ?reg64 constant_i64_8)" => "(lshr_i64 ?reg64 constant_i64_3)"
            if is_reg64("?reg64")),
    ]
}

pub fn get_in2in_rewrites() -> Vec<Rewrite<Node, TypeInfo>> {
    vec![
        // Lower multiply-add to LEA64r
        rewrite!("lea_reg_scale1";
            "(ADD64rr (LEA64r ?base constant_i64_1 $noreg constant_i64_0) (IMUL64rri32 ?idx constant_i64_1))" =>
            "(LEA64r ?base constant_i64_1 ?idx constant_i64_0)"
            if is_mem("?base") if is_reg64("?idx")),
        rewrite!("lea_reg_scale2";
            "(ADD64rr (LEA64r ?base constant_i64_1 $noreg constant_i64_0) (IMUL64rri32 ?idx constant_i64_2))" =>
            "(LEA64r ?base constant_i64_2 ?idx constant_i64_0)"
            if is_mem("?base") if is_reg64("?idx")),
        rewrite!("lea_reg_scale4";
            "(ADD64rr (LEA64r ?base constant_i64_1 $noreg constant_i64_0) (IMUL64rri32 ?idx constant_i64_4))" =>
            "(LEA64r ?base constant_i64_4 ?idx constant_i64_0)"
            if is_mem("?base") if is_reg64("?idx")),
        rewrite!("lea_reg_scale8";
            "(ADD64rr (LEA64r ?base constant_i64_1 $noreg constant_i64_0) (IMUL64rri32 ?idx constant_i64_8))" =>
            "(LEA64r ?base constant_i64_8 ?idx constant_i64_0)"
            if is_mem("?base") if is_reg64("?idx")),

        rewrite!("lea_imm_scale1";
            "(ADD64rr (MOV64ri ?base) (IMUL64rri32 ?idx constant_i64_1))" =>
            "(LEA64r $noreg constant_i64_1 ?idx ?base)"
            if is_imm64("?base") if is_reg64("?idx")),
        rewrite!("lea_imm_scale2";
            "(ADD64rr (MOV64ri ?base) (IMUL64rri32 ?idx constant_i64_2))" =>
            "(LEA64r $noreg constant_i64_2 ?idx ?base)"
            if is_imm64("?base") if is_reg64("?idx")),
        rewrite!("lea_imm_scale4";
            "(ADD64rr (MOV64ri ?base) (IMUL64rri32 ?idx constant_i64_4))" =>
            "(LEA64r $noreg constant_i64_4 ?idx ?base)"
            if is_imm64("?base") if is_reg64("?idx")),
        rewrite!("lea_imm_scale8";
            "(ADD64rr (MOV64ri ?base) (IMUL64rri32 ?idx constant_i64_8))" =>
            "(LEA64r $noreg constant_i64_8 ?idx ?base)"
            if is_imm64("?base") if is_reg64("?idx")),

        // Inline LEA with subsequent memory instruction
        rewrite!("lea_mov8mi";
            "(MOV8mi ?data (LEA64r ?src1 ?scale ?src2 ?displ) constant_i64_1 $noreg constant_i64_0)" =>
            "(MOV8mi ?data ?src1 ?scale ?src2 ?displ)"),
        rewrite!("lea_mov32mi";
            "(MOV32mi ?data (LEA64r ?src1 ?scale ?src2 ?displ) constant_i64_1 $noreg constant_i64_0)" =>
            "(MOV32mi ?data ?src1 ?scale ?src2 ?displ)"),
    ]
}

pub fn get_conversion_rewrites() -> Vec<Rewrite<Node, TypeInfo>> {
    vec![
        rewrite!("trunci32i8";
            "(trunc_i32_to_i8 ?reg32)" => "(COPY_sub8bit ?reg32)"
            if is_reg32("?reg32")),
        rewrite!("trunci32i6";
            "(trunc_i32_to_i16 ?reg32)" => "(COPY_sub16bit ?reg32)"
            if is_reg32("?reg32")),
        rewrite!("trunci64i32";
            "(trunc_i64_to_i32 ?reg64)" => "(COPY_sub32bit ?reg64)"
            if is_reg64("?reg64")),
        rewrite!("trunci64i16";
            "(trunc_i64_to_i16 ?reg64)" => "(COPY_sub16bit ?reg64)"
            if is_reg64("?reg64")),
        rewrite!("trunci64i8";
            "(trunc_i64_to_i8 ?reg64)" => "(COPY_sub8bit ?reg64)"
            if is_reg64("?reg64")),

        rewrite!("zexti1i32r";
            "(zext_i1_to_i32 ?reg1)" => "(MOVZX32rr8 (AND8ri (SETCCr ?reg1) constant_i8_1))"),
        rewrite!("zexti8i32m";
            "(zext_i8_to_i32 (load_i8 ?addr))" => "(MOVZX32rm8 ?addr constant_i64_1 $noreg constant_i64_0)"
            if is_mem("?addr")),
        rewrite!("zexti32i64m";
            "(zext_i32_to_i64 (load_i32 ?addr))" => "(MOVZX64rm32 ?addr constant_i64_1 $noreg constant_i64_0)"
            if is_mem("?addr")),
        rewrite!("zexti8i32r";
            "(zext_i8_to_i32 ?reg8)" => "(MOVZX32rr8 ?reg8)"
            if is_reg8("?reg8")),
        rewrite!("zexti8i64r";
            "(zext_i8_to_i64 ?reg8)" => "(MOVZX64rr8 ?reg8)"
            if is_reg8("?reg8")),
        rewrite!("zexti32i64r";
            "(zext_i32_to_i64 ?reg32)" => "(MOVZX64rr32 ?reg32)"
            if is_reg32("?reg32")),

        rewrite!("sexti8i32m";
            "(sext_i8_to_i32 (load_i8 ?addr))" => "(MOVSX32rm8 ?addr constant_i64_1 $noreg constant_i64_0)"
            if is_mem("?addr")),
        rewrite!("sexti32i64m";
            "(sext_i32_to_i64 (load_i32 ?addr))" => "(MOVSX64rm32 ?addr constant_i64_1 $noreg constant_i64_0)"
            if is_mem("?addr")),
        rewrite!("sexti8i32r";
            "(sext_i8_to_i32 ?reg8)" => "(MOVSX32rr8 ?reg8)"
            if is_reg8("?reg8")),
        rewrite!("sexti16i32r";
            "(sext_i16_to_i32 ?reg16)" => "(MOVSX32rr16 ?reg16)"
            if is_reg16("?reg16")),
        rewrite!("sexti32i64r";
            "(sext_i32_to_i64 ?reg32)" => "(MOVSX64rr32 ?reg32)"
            if is_reg32("?reg32")),
    ]
}

pub fn get_other_rewrites() -> Vec<Rewrite<Node, TypeInfo>> {
    vec![
        rewrite!("icmp_eq32ri";
            "(icmp_eq_i32 ?reg32 ?imm32)" =>
            "(CMP32ri_5 ?reg32 ?imm32)"
            if is_reg32("?reg32") if is_imm32("?imm32")),
        rewrite!("icmp_eq64ri";
            "(icmp_eq_i64 ?reg64 ?imm64)" =>
            "(CMP64ri32_5 ?reg64 ?imm64)"
            if is_reg64("?reg64") if is_imm64("?imm64")),
        rewrite!("icmp_eq_ptr_ri";
            "(icmp_eq_ptr ?addr ?imm64)" =>
            "(CMP64ri32_5 ?addr ?imm64)"
            if is_mem("?addr") if is_imm64("?imm64")),
        rewrite!("icmp_eq32rr";
            "(icmp_eq_i32 ?reg32_1 ?reg32_2)" =>
            "(CMP32rr_5 ?reg32_1 ?reg32_2)"
            if is_reg32("?reg32_1") if is_reg32("?reg32_2")),
        rewrite!("icmp_eq64rr";
            "(icmp_eq_i64 ?reg64_1 ?reg64_2)" =>
            "(CMP64rr_5 ?reg64_1 ?reg64_2)"
            if is_reg64("?reg64_1") if is_reg64("?reg64_2")),

        rewrite!("icmp_ne8ri";
            "(icmp_ne_i8 ?reg8 ?imm8)" =>
            "(CMP8ri_4 ?reg8 ?imm8)"
            if is_reg8("?reg8") if is_imm8("?imm8")),
        rewrite!("icmp_ne32ri";
            "(icmp_ne_i32 ?reg32 ?imm32)" =>
            "(CMP32ri_4 ?reg32 ?imm32)"
            if is_reg32("?reg32") if is_imm32("?imm32")),
        rewrite!("icmp_ne64ri";
            "(icmp_ne_i64 ?reg64 ?imm64)" =>
            "(CMP64ri32_4 ?reg64 ?imm64)"
            if is_reg64("?reg64") if is_imm64("?imm64")),
        rewrite!("icmp_ne32rr";
            "(icmp_ne_i32 ?reg32_1 ?reg32_2)" =>
            "(CMP32rr_4 ?reg32_1 ?reg32_2)"
            if is_reg32("?reg32_1") if is_reg32("?reg32_2")),
        rewrite!("icmp_ne64rr";
            "(icmp_ne_i64 ?reg64_1 ?reg64_2)" =>
            "(CMP64rr_4 ?reg64_1 ?reg64_2)"
            if is_reg64("?reg64_1") if is_reg64("?reg64_2")),
        rewrite!("icmp_ne_ptr_ri";
            "(icmp_ne_ptr ?addr ?imm64)" =>
            "(CMP64ri32_4 ?addr ?imm64)"
            if is_mem("?addr") if is_imm64("?imm64")),
        rewrite!("icmp_ne_ptr_rr";
            "(icmp_ne_ptr ?reg64_1 ?reg64_2)" =>
            "(CMP64rr_4 ?reg64_1 ?reg64_2)"
            if is_mem("?reg64_1") if is_mem("?reg64_2")),

        rewrite!("icmp_sge32ri";
            "(icmp_sge_i32 ?reg32 ?imm32)" =>
            "(CMP32ri_12 ?reg32 ?imm32)"
            if is_reg32("?reg32") if is_imm32("?imm32")),
        rewrite!("icmp_sge64ri";
            "(icmp_sge_i64 ?reg64 ?imm64)" =>
            "(CMP64ri32_12 ?reg64 ?imm64)"
            if is_reg64("?reg64") if is_imm64("?imm64")),
        rewrite!("icmp_sge32rr";
            "(icmp_sge_i32 ?reg32_1 ?reg32_2)" =>
            "(CMP32ri_12 ?reg32_1 ?reg32_2)"
            if is_reg32("?reg32_1") if is_reg32("?reg32_2")),
        rewrite!("icmp_sge64rr";
            "(icmp_sge_i64 ?reg64_1 ?reg64_2)" =>
            "(CMP64ri32_12 ?reg64_1 ?reg64_2)"
            if is_reg64("?reg64") if is_reg64("?reg64_2")),

        rewrite!("icmp_sgt32ri";
            "(icmp_sgt_i32 ?reg32 ?imm32)" =>
            "(CMP32ri_14 ?reg32 ?imm32)"
            if is_reg32("?reg32") if is_imm32("?imm32")),
        rewrite!("icmp_sgt64ri";
            "(icmp_sgt_i64 ?reg64 ?imm64)" =>
            "(CMP64ri32_14 ?reg64 ?imm64)"
            if is_reg64("?reg64") if is_imm64("?imm64")),
        rewrite!("icmp_sgt32rr";
            "(icmp_sgt_i32 ?reg32_1 ?reg32_2)" =>
            "(CMP32rr_14 ?reg32_1 ?reg32_2)"
            if is_reg32("?reg32_1") if is_reg32("?reg32_2")),
        rewrite!("icmp_sgt64rr";
            "(icmp_sgt_i64 ?reg64_1 ?reg64_2)" =>
            "(CMP64rr_14 ?reg64_1 ?reg64_2)"
            if is_reg64("?reg64_1") if is_reg64("?reg64_2")),

        rewrite!("icmp_slt32ri";
            "(icmp_slt_i32 ?reg32 ?imm32)" =>
            "(CMP32ri_13 ?reg32 ?imm32)"
            if is_reg32("?reg32") if is_imm32("?imm32")),
        rewrite!("icmp_slt64ri";
            "(icmp_slt_i64 ?reg64 ?imm64)" =>
            "(CMP64ri32_13 ?reg64 ?imm64)"
            if is_reg64("?reg64") if is_imm64("?imm64")),
        rewrite!("icmp_slt32rr";
            "(icmp_slt_i32 ?reg32_1 ?reg32_2)" =>
            "(CMP32rr_13 ?reg32_1 ?reg32_2)"
            if is_reg32("?reg32_1") if is_reg32("?reg32_2")),
        rewrite!("icmp_slt64rr";
            "(icmp_slt_i64 ?reg64_1 ?reg64_2)" =>
            "(CMP64rr_13 ?reg64_1 ?reg64_2)"
            if is_reg64("?reg64_1") if is_reg64("?reg64_2")),

        rewrite!("icmp_sle32ri";
            "(icmp_sle_i32 ?reg32 ?imm32)" =>
            "(CMP32ri_15 ?reg32 ?imm32)"
            if is_reg32("?reg32") if is_imm32("?imm32")),
        rewrite!("icmp_sle64ri";
            "(icmp_sle_i64 ?reg64 ?imm64)" =>
            "(CMP64ri32_15 ?reg64 ?imm64)"
            if is_reg64("?reg64") if is_imm64("?imm64")),
        rewrite!("icmp_sle32rr";
            "(icmp_sle_i32 ?reg32_1 ?reg32_2)" =>
            "(CMP32rr_15 ?reg32_1 ?reg32_2)"
            if is_reg32("?reg32_1") if is_reg32("?reg32_2")),
        rewrite!("icmp_sle64rr";
            "(icmp_sle_i64 ?reg64_1 ?reg64_2)" =>
            "(CMP64rr_15 ?reg64_1 ?reg64_2)"
            if is_reg64("?reg64_1") if is_reg64("?reg64_2")),

        rewrite!("icmp_uge32ri";
            "(icmp_uge_i32 ?reg32 ?imm32)" =>
            "(CMP32ri_2 ?reg32 ?imm32)"
            if is_reg32("?reg32") if is_imm32("?imm32")),
        rewrite!("icmp_uge64ri";
            "(icmp_uge_i64 ?reg64 ?imm64)" =>
            "(CMP64ri32_2 ?reg64 ?imm64)"
            if is_reg64("?reg64") if is_imm64("?imm64")),
        rewrite!("icmp_uge32rr";
            "(icmp_uge_i32 ?reg32_1 ?reg32_2)" =>
            "(CMP32rr_2 ?reg32_1 ?reg32_2)"
            if is_reg32("?reg32_1") if is_reg32("?reg32_2")),
        rewrite!("icmp_uge64rr";
            "(icmp_uge_i64 ?reg64_1 ?reg64_2)" =>
            "(CMP64rr_2 ?reg64_1 ?reg64_2)"
            if is_reg64("?reg64_1") if is_reg64("?reg64_2")),

        rewrite!("icmp_ugt32ri";
            "(icmp_ugt_i32 ?reg32 ?imm32)" =>
            "(CMP32ri_6 ?reg32 ?imm32)"
            if is_reg32("?reg32") if is_imm32("?imm32")),
        rewrite!("icmp_ugt64ri";
            "(icmp_ugt_i64 ?reg64 ?imm64)" =>
            "(CMP64ri32_6 ?reg64 ?imm64)"
            if is_reg64("?reg64") if is_imm64("?imm64")),
        rewrite!("icmp_ugt32rr";
            "(icmp_ugt_i32 ?reg32_1 ?reg32_2)" =>
            "(CMP32rr_6 ?reg32_1 ?reg32_2)"
            if is_reg32("?reg32_1") if is_reg32("?reg32_2")),
        rewrite!("icmp_ugt64rr";
            "(icmp_ugt_i64 ?reg64_1 ?reg64_2)" =>
            "(CMP64rr_6 ?reg64_1 ?reg64_2)"
            if is_reg64("?reg64_1") if is_reg64("?reg64_2")),

        rewrite!("icmp_ule32ri";
            "(icmp_ule_i32 ?reg32 ?imm32)" =>
            "(CMP32ri_7 ?reg32 ?imm32)"
            if is_reg32("?reg32") if is_imm32("?imm32")),
        rewrite!("icmp_ule64ri";
            "(icmp_ule_i64 ?reg64 ?imm64)" =>
            "(CMP64ri32_7 ?reg64 ?imm64)"
            if is_reg64("?reg64") if is_imm64("?imm64")),
        rewrite!("icmp_ule32rr";
            "(icmp_ule_i32 ?reg32_1 ?reg32_2)" =>
            "(CMP32rr_7 ?reg32_1 ?reg32_2)"
            if is_reg32("?reg32_1") if is_reg32("?reg32_2")),
        rewrite!("icmp_ule64rr";
            "(icmp_ule_i64 ?reg64_1 ?reg64_2)" =>
            "(CMP64rr_7 ?reg64_1 ?reg64_2)"
            if is_reg64("?reg64_1") if is_reg64("?reg64_2")),

        rewrite!("icmp_ult32ri";
            "(icmp_ult_i32 ?reg32 ?imm32)" =>
            "(CMP32ri_3 ?reg32 ?imm32)"
            if is_reg32("?reg32") if is_imm32("?imm32")),
        rewrite!("icmp_ult64ri";
            "(icmp_ult_i64 ?reg64 ?imm64)" =>
            "(CMP64ri32_3 ?reg64 ?imm64)"
            if is_reg64("?reg64") if is_imm64("?imm64")),
        rewrite!("icmp_ult32rr";
            "(icmp_ult_i32 ?reg32_1 ?reg32_2)" =>
            "(CMP32rr_3 ?reg32_1 ?reg32_2)"
            if is_reg32("?reg32_1") if is_reg32("?reg32_2")),
        rewrite!("icmp_ult64rr";
            "(icmp_ult_i64 ?reg64_1 ?reg64_2)" =>
            "(CMP64rr_3 ?reg64_1 ?reg64_2)"
            if is_reg64("?reg64_1") if is_reg64("?reg64_2")),
        rewrite!("icmp_ult_ptr_rr";
            "(icmp_ult_ptr ?reg64_1 ?reg64_2)" =>
            "(CMP64rr_3 ?reg64_1 ?reg64_2)"
            if is_mem("?reg64_1") if is_mem("?reg64_2")),

        rewrite!("phi32";
            "(phi_i32)" => PhiApplier),
        rewrite!("phi64";
            "(phi_i64)" => PhiApplier),
        rewrite!("phi_ptr";
            "(phi_ptr)" => PhiApplier),

        rewrite!("select_i32";
            "(select_i32_i32 ?cond ?imm32_1 ?imm32_2)" =>
            "(CMOV32rr (MOV32ri ?imm32_1) (MOV32ri ?imm32_2) ?cond)"
            if is_imm32("?imm32_1") if is_imm32("?imm32_2")),
        rewrite!("select_ptr";
            "(select_ptr_ptr ?cond ?addr1 ?addr2)" =>
            "(CMOV64rr (MOV64ri ?addr1) (MOV64ri ?addr2) ?cond)"
            if is_mem("?addr1") if is_mem("?addr2")),

        rewrite!("call_i1";
            "(call_i1)" => CallApplier),
        rewrite!("call_i8";
            "(call_i8)" => CallApplier),
        rewrite!("call_i32";
            "(call_i32)" => CallApplier),
        rewrite!("call_i64";
            "(call_i64)" => CallApplier),
        rewrite!("call_ptr";
            "(call_ptr)" => CallApplier),
        rewrite!("call_void";
            "(call_void)" => CallApplier),
    ]
}

struct GEPApplier;
impl Applier<Node, TypeInfo> for GEPApplier {
    fn apply_one(
        &self,
        egraph: &mut EGraph<Node, TypeInfo>,
        eclass: Id,
        subst: &Subst,
        _searcher_ast: Option<&PatternAst<Node>>,
        rule_name: Symbol,
    ) -> Vec<Id> {
        let base_ty = match &egraph[eclass].nodes[0] {
            Node::OpGetElementPtr(ty, ..) => ty,
            _ => panic!("GEPApplier found no getelementptr operator!"),
        };

        let root = match rule_name.as_str() {
            "gep_local_0_imm64" => {
                let inner_size = base_ty.get_type_at_index(0).sizeof();
                let idx = subst.get(Var::from_str("?idx").unwrap()).unwrap();
                let idx = match &egraph[*idx].nodes[0] {
                    Node::OpConstant(DType::I64, val) => val.parse::<i64>().unwrap(),
                    _ => panic!("gep_local_0_imm64: ?idx must be an i64 value!"),
                };
                let offset = idx * inner_size;
                let rhs = format!("(LEA64r ?base constant_i64_1 $noreg constant_i64_{})", offset)
                    .parse().unwrap();
                egraph.add_instantiation(&rhs, subst)
            },
            "gep_local_0_imm32" => {
                let inner_size = base_ty.get_type_at_index(0).sizeof();
                let idx = subst.get(Var::from_str("?idx").unwrap()).unwrap();
                let idx = match &egraph[*idx].nodes[0] {
                    Node::OpConstant(DType::I32, val) => val.parse::<i64>().unwrap(),
                    _ => panic!("gep_local_0_imm32: ?idx must be an i32 value!"),
                };
                let offset = idx * inner_size;
                let rhs = format!("(LEA64r ?base constant_i64_1 $noreg constant_i64_{})", offset)
                    .parse().unwrap();
                egraph.add_instantiation(&rhs, subst)
            },
            "gep_local_0_reg64" => {
                let inner_size = base_ty.get_type_at_index(0).sizeof();
                let rhs = format!(
                    "(ADD64rr
                        (LEA64r ?base constant_i64_1 $noreg constant_i64_0)
                        (IMUL64rri32 ?idx constant_i64_{}))", inner_size).parse().unwrap();
                egraph.add_instantiation(&rhs, subst)
            },
            "gep_global_0_imm64" => {
                let inner_size = base_ty.get_type_at_index(0).sizeof();
                let idx = subst.get(Var::from_str("?idx").unwrap()).unwrap();
                let idx = match &egraph[*idx].nodes[0] {
                    Node::OpConstant(DType::I64, val) => val.parse::<i64>().unwrap(),
                    _ => panic!("gep_global_0_imm64: ?idx must be an i64 value!"),
                };
                let offset = idx * inner_size;
                let global = subst.get(Var::from_str("?base").unwrap()).unwrap();
                let global = match &egraph[*global].nodes[0] {
                    Node::OpConstant(_, val) => val,
                    _ => panic!("gep_global_0_imm64: ?base must be a (global) constant!"),
                };
                let rhs = format!(
                    "(LEA64r $noreg constant_i64_1 $noreg constant_i64_{}+{})", global, offset).parse().unwrap();
                egraph.add_instantiation(&rhs, subst)
            },
            "gep_global_0_reg64" => {
                let inner_size = base_ty.get_type_at_index(0).sizeof();
                let rhs = format!(
                    "(ADD64rr
                        (MOV64ri ?base)
                        (IMUL64rri32 ?idx constant_i64_{}))", inner_size).parse().unwrap();
                egraph.add_instantiation(&rhs, subst)
            },
            "gep_local_imm32" => {
                let idx = subst.get(Var::from_str("?idx").unwrap()).unwrap();
                let idx = match &egraph[*idx].nodes[0] {
                    Node::OpConstant(DType::I32, val) => val.parse::<i64>().unwrap(),
                    _ => panic!("gep_local_imm32: ?idx must be an i32 value!"),
                };
                let offset = idx * base_ty.sizeof();
                let rhs = format!("(ADD64ri32 ?base constant_i32_{})", offset).parse().unwrap();
                egraph.add_instantiation(&rhs, subst)
            },
            "gep_local_imm64" => {
                let idx = subst.get(Var::from_str("?idx").unwrap()).unwrap();
                let idx = match &egraph[*idx].nodes[0] {
                    Node::OpConstant(DType::I64, val) => val.parse::<i64>().unwrap(),
                    _ => panic!("gep_local_imm64: ?idx must be an i64 value!"),
                };
                let offset = idx * base_ty.sizeof();
                let rhs = format!("(LEA64r ?base constant_i64_1 $noreg constant_i64_{})", offset)
                    .parse().unwrap();
                egraph.add_instantiation(&rhs, subst)
            },
            "gep_local_reg64" => {
                let rhs = format!(
                    "(ADD64rr
                        (LEA64r ?base constant_i64_1 $noreg constant_i64_0)
                        (IMUL64rri32 ?idx constant_i64_{}))", base_ty.sizeof()).parse().unwrap();
                egraph.add_instantiation(&rhs, subst)
            },
            _ => panic!("Unknown rule for GEPApplier!"),
        };
        if egraph.union(eclass, root) {
            vec![root]
        } else {
            vec![]
        }
    }
}

struct PhiApplier;
impl Applier<Node, TypeInfo> for PhiApplier {
    fn apply_one(
        &self,
        egraph: &mut EGraph<Node, TypeInfo>,
        eclass: Id,
        _subst: &Subst,
        _searcher_ast: Option<&PatternAst<Node>>,
        _rule_name: Symbol,
    ) -> Vec<Id> {
        let phi_ty = match &egraph[eclass].nodes[0] {
            Node::OpPhi(ty, _) => ty,
            _ => panic!("PhiApplier found no phi operator!"),
        };
        let phi_children = egraph[eclass].nodes[0].children().to_vec();
        let reg = match phi_ty {
            DType::I8 => ":gr8",
            DType::I32 => ":gr32",
            DType::I64 => ":gr64",
            DType::Ptr => ":gr64",
            _ => panic!("Invalid type in OpPhi! {}", phi_ty),
        };
        let root = egraph.add(Node::Phi(reg.to_string(), phi_children));

        if egraph.union(eclass, root) {
            vec![root]
        } else {
            vec![]
        }
    }
}

struct CallApplier;
impl Applier<Node, TypeInfo> for CallApplier {
    fn apply_one(
        &self,
        egraph: &mut EGraph<Node, TypeInfo>,
        eclass: Id,
        _subst: &Subst,
        _searcher_ast: Option<&PatternAst<Node>>,
        _rule_name: Symbol,
    ) -> Vec<Id> {
        let func = egraph[eclass].nodes[0].children()[0];
        let ret_ty = match &egraph[eclass].nodes[0] {
            Node::OpCall(ty, _) => ty,
            _ => panic!("CallApplier found no call operator!"),
        };
        let is_void = *ret_ty == DType::Void;
        let is_i1 = *ret_ty == DType::I1;

        let (ret_reg, copy_reg) = match *ret_ty {
            DType::I1 => ("$al", ":gr8"),
            DType::I8 => ("$al", ":gr8"),
            DType::I32 => ("$eax", ":gr32"),
            DType::I64 => ("$rax", ":gr64"),
            DType::Ptr => ("$rax", ":gr64"),
            _ => ("$noreg", "$noreg"), // void, array, struct
        };

        let nop = egraph[eclass].nodes[0].children()[1];
        let call = egraph.add(Node::Call64Pcrel32(ret_reg.to_string(), [func, nop]));
        let acs_up = egraph.add(Node::AdjCallStackUp(ret_reg.to_string(), [call]));
        let root = if is_void {
            acs_up
        } else if is_i1 {
            let copy = egraph.add(Node::Copy(copy_reg.to_string(), [acs_up]));
            let one = egraph.add(Node::OpConstant(DType::I8, "1".to_string()));
            let and = egraph.add(Node::And8ri(":gr8".to_string(), [copy, one]));
            let neg = egraph.add(Node::Neg8r(":gr8".to_string(), [and]));
            neg
        } else {
            let copy = egraph.add(Node::Copy(copy_reg.to_string(), [acs_up]));
            copy
        };

        if egraph.union(eclass, root) {
            vec![root]
        } else {
            vec![]
        }
    }
}

fn is_reg8(var: &str) -> impl Fn(&mut EGraph<Node, TypeInfo>, Id, &Subst) -> bool {
    let var = var.parse().unwrap();
    move |egraph, _, subst| egraph[subst[var]].data == OpType::Reg8
}

fn is_reg16(var: &str) -> impl Fn(&mut EGraph<Node, TypeInfo>, Id, &Subst) -> bool {
    let var = var.parse().unwrap();
    move |egraph, _, subst| egraph[subst[var]].data == OpType::Reg16
}

fn is_reg32(var: &str) -> impl Fn(&mut EGraph<Node, TypeInfo>, Id, &Subst) -> bool {
    let var = var.parse().unwrap();
    move |egraph, _, subst| egraph[subst[var]].data == OpType::Reg32
}

fn is_reg64(var: &str) -> impl Fn(&mut EGraph<Node, TypeInfo>, Id, &Subst) -> bool {
    let var = var.parse().unwrap();
    move |egraph, _, subst| egraph[subst[var]].data == OpType::Reg64
}

fn is_imm8(var: &str) -> impl Fn(&mut EGraph<Node, TypeInfo>, Id, &Subst) -> bool {
    let var = var.parse().unwrap();
    move |egraph, _, subst| egraph[subst[var]].data == OpType::Imm8
}

fn is_imm16(var: &str) -> impl Fn(&mut EGraph<Node, TypeInfo>, Id, &Subst) -> bool {
    let var = var.parse().unwrap();
    move |egraph, _, subst| egraph[subst[var]].data == OpType::Imm16
}

fn is_imm32(var: &str) -> impl Fn(&mut EGraph<Node, TypeInfo>, Id, &Subst) -> bool {
    let var = var.parse().unwrap();
    move |egraph, _, subst| egraph[subst[var]].data == OpType::Imm32
}

fn is_imm64(var: &str) -> impl Fn(&mut EGraph<Node, TypeInfo>, Id, &Subst) -> bool {
    let var = var.parse().unwrap();
    move |egraph, _, subst| egraph[subst[var]].data == OpType::Imm64
}

fn is_mem(var: &str) -> impl Fn(&mut EGraph<Node, TypeInfo>, Id, &Subst) -> bool {
    let var = var.parse().unwrap();
    move |egraph, _, subst| egraph[subst[var]].data == OpType::Mem
}

fn is_global(var: &str) -> impl Fn(&mut EGraph<Node, TypeInfo>, Id, &Subst) -> bool {
    let var = var.parse().unwrap();
    move |egraph, _, subst| egraph[subst[var]].nodes[0].to_string().contains("@")
}

fn is_local(var: &str) -> impl Fn(&mut EGraph<Node, TypeInfo>, Id, &Subst) -> bool {
    let var = var.parse().unwrap();
    move |egraph, _, subst| !egraph[subst[var]].nodes[0].to_string().contains("@")
}
