#![allow(nonstandard_style)]
use std::collections::{HashMap, HashSet};

use egg::*;
use itertools::Itertools;

pub mod setup;
pub mod unit_tests;
pub mod initializer;
pub mod applier;
pub mod extractor;

use crate::setup::*;
use crate::applier::*;
use crate::extractor::*;
use crate::initializer::*;

fn main() {
    for (func, (name, liveins)) in FUNCS.iter().zip(NAMES.iter().zip(LIVEINS.iter())) {
        let liveins = (*liveins)
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect_vec()
            .join(", ");

        println!("# Machine code for function {}", name);
        println!("# Function Live Ins: {}", liveins);
        lower_func(*func);
        println!("# End machine code for function {}\n", name);
    }
}

fn lower_func(build_egraph: fn(&mut EGraph<Node, TypeInfo>, &mut Vec<&str>) -> Vec<Vec<Id>>) -> bool {
    // frame_objs[i] = String for each frame object, its size, and alignment.
    let mut frame_objs = vec![];
    // instr_map[eclass] = index of selected enode.
    let mut instr_map = HashMap::new();

    // 1. Initializer
    let mut init_egraph = EGraph::<Node, TypeInfo>::default();
    let roots = build_egraph(&mut init_egraph, &mut frame_objs);
    // init_egraph.dot().to_svg("target/egraph.svg").unwrap();
    for frame_obj in &frame_objs {
        println!("{}", frame_obj);
    }

    // 2. Applier
    let mut rules = vec![];
    rules.extend(get_terminator_rewrites());
    rules.extend(get_binary_rewrites());
    rules.extend(get_bitwise_rewrites());
    rules.extend(get_memory_rewrites());
    rules.extend(get_conversion_rewrites());
    rules.extend(get_other_rewrites());
    rules.extend(get_ir2ir_rewrites());
    rules.extend(get_in2in_rewrites());

    let runner = Runner::default()
        .with_egraph(init_egraph)
        .with_node_limit(1000)
        .run(&rules.clone());
    // println!("EqSat finished: {:?}", runner.stop_reason.unwrap());
    let mut final_egraph = runner.egraph;
    // final_egraph.dot().to_svg("target/egraph.svg").unwrap();

    // 3. Extractor
    for root in roots.iter().flatten() {
        if extract_from_eclass(&mut final_egraph, *root, &mut instr_map).is_none() {
            panic!("Extraction from root {} failed!", root);
        }
    }
    //println!("Extraction succeeded!");

    // 4. Print
    for (i, bb_roots) in roots.iter().enumerate() {
        println!("\nbb.{}:", i);
        for root in bb_roots {
            // Must assign new vregs starting for each root to handle multiple paths to an enode
            assign_vregs(&mut final_egraph, *root, &mut instr_map);
            print_lowering(&final_egraph, *root, &instr_map, &mut HashSet::new(), i);
        }
    }
    // final_egraph.dot().to_svg("target/egraph.svg").unwrap();
    true
}

#[cfg(test)]
use crate::unit_tests::*;

#[test]
fn test_ADDri() {
    assert!(lower_func(ADDri));
}

#[test]
fn test_ADDrm_rr() {
    assert!(lower_func(ADDrm_rr));
}

#[test]
fn test_SUBri() {
    assert!(lower_func(SUBri));
}

#[test]
fn test_SUBrm_rr() {
    assert!(lower_func(SUBrm_rr));
}

#[test]
fn test_ANDri() {
    assert!(lower_func(ANDri));
}

#[test]
fn test_ANDrm_rr() {
    assert!(lower_func(ANDrm_rr));
}

#[test]
fn test_ORri() {
    assert!(lower_func(ORri));
}

#[test]
fn test_ORrm_rr() {
    assert!(lower_func(ORrm_rr));
}

#[test]
fn test_XORri() {
    assert!(lower_func(XORri));
}

#[test]
fn test_XORrm_rr() {
    assert!(lower_func(XORrm_rr));
}

#[test]
fn test_SHLri() {
    assert!(lower_func(SHLri));
}

#[test]
fn test_SHLrCl() {
    assert!(lower_func(SHLrCl));
}

#[test]
fn test_SARri() {
    assert!(lower_func(SARri));
}

#[test]
fn test_SARrCl() {
    assert!(lower_func(SARrCl));
}

#[test]
fn test_IMULri() {
    assert!(lower_func(IMULri));
}

#[test]
fn test_IMULrm_rr() {
    assert!(lower_func(IMULrm_rr));
}

#[test]
fn test_IDIV32m() {
    assert!(lower_func(IDIV32m));
}

#[test]
fn test_IDIV32r() {
    assert!(lower_func(IDIV32r));
}

#[test]
fn test_DIV32m() {
    assert!(lower_func(DIV32m));
}

#[test]
fn test_DIV32r() {
    assert!(lower_func(DIV32r));
}

#[test]
fn test_sext() {
    assert!(lower_func(sext));
}

#[test]
fn test_zext() {
    assert!(lower_func(zext));
}

#[test]
fn test_trunc() {
    assert!(lower_func(trunc));
}

#[test]
fn test_pointer1() {
    assert!(lower_func(pointer1));
}

#[test]
fn test_pointer2() {
    assert!(lower_func(pointer2));
}

#[test]
fn test_if() {
    assert!(lower_func(_if));
}

#[test]
fn test_call_imm() {
    assert!(lower_func(call_imm));
}

#[test]
fn test_call_reg() {
    assert!(lower_func(call_reg));
}

#[test]
fn test_array_reg() {
    assert!(lower_func(array_reg));
}

#[test]
fn test_array_imm() {
    assert!(lower_func(array_imm));
}
