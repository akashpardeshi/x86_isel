use std::collections::{HashMap, HashSet};

use egg::*;

use crate::setup::*;

/// Top-down recursive algo.
/// Returns the best lowering from eclass, if one exists.
pub fn extract_from_eclass(
    egraph: &EGraph<Node, TypeInfo>,
    eclass: Id,
    instr_map: &mut HashMap<Id, usize>,
) -> Option<usize> {
    let mut lowest_cost = usize::MAX;

    // get all lowerings (consider all enodes in eclass)
    for (i, en) in egraph[eclass].nodes.iter().enumerate() {
        let new_extr = extract_from_enode(egraph, en, instr_map);
        if let Some(new_cost) = new_extr {
            if new_cost < lowest_cost {
                lowest_cost = new_cost;
                instr_map.insert(eclass, i);
            }
        }
    }

    if instr_map.get(&eclass).is_some() {
        Some(lowest_cost)
    } else {
        None
    }
}

/// Returns the best lowering from enode, if one exists.
fn extract_from_enode(
    egraph: &EGraph<Node, TypeInfo>,
    enode: &Node,
    instr_map: &mut HashMap<Id, usize>,
) -> Option<usize> {
    if enode.is_leaf() {
        return Some(0);
    }

    // only consider instruction enodes
    if enode.is_instr() {
        let mut size: usize = 0;
        for child_ec in enode.children() {
            if let Some(child_size) = extract_from_eclass(egraph, *child_ec, instr_map) {
                size += child_size;
            } else {
                return None;
            }
        }
        return Some(size + if enode.is_nop() { 0 } else { 1 })
    }
    None
}

// Print the selected instructions starting at eclass (post-order).
// Returns the tag for the selected enode in eclass.
pub fn print_lowering<'a>(
    egraph: &'a EGraph<Node, TypeInfo>,
    eclass: Id,
    instr_map: &HashMap<Id, usize>,
    visited: &mut HashSet<Id>,
    curr_bb: usize
) -> &'a str {
    let idx = instr_map.get(&eclass).expect("No instruction selected in eclass!");
    let enode = &egraph[eclass].nodes[*idx];
    if visited.contains(&eclass) {
        return enode.get_tag();
    }

    let mut src_tags = vec![];
    for child_ec in enode.children() {
        let src_tag = print_lowering(egraph, *child_ec, instr_map, visited, curr_bb);
        src_tags.push(src_tag);
    }

    if enode.is_instr() {
        enode.print(&src_tags, curr_bb);
    }
    visited.insert(eclass);
    enode.get_tag()
}

pub fn assign_vregs(egraph: &mut EGraph<Node, TypeInfo>, eclass: Id, instr_map: &HashMap<Id, usize>) {
    let idx = instr_map.get(&eclass).expect("No instruction selected in eclass!");
    let enode = egraph[eclass].nodes[*idx].clone();

    if enode.is_instr() {
        for child_ec in enode.children() {
            assign_vregs(egraph, *child_ec, instr_map);
        }
    }

    let enode = &mut egraph[eclass].nodes[*idx];
    if enode.is_instr() {
        match enode {
            enode if enode.get_tag().contains(":gr") => {
                enode.set_vreg();
            },
            _ => (),
        }
    }
}
