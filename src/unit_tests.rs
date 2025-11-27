use egg::*;

use crate::setup::*;

pub fn ADDri(egraph: &mut EGraph<Node, TypeInfo>, frame_objs: &mut Vec<&str>) -> Vec<Vec<Id>> {
    let mut roots = vec![];
    let mut bb_roots = vec![];

    let bb_entry = egraph.add(Node::OpLabel("%bb.0".to_string()));
    bb_roots.push(bb_entry);

    let alloca1 = egraph.add(Node::OpAlloca(DType::I32, "%stack.0".to_string()));
    frame_objs.push("%stack.0 4");
    let alloca2 = egraph.add(Node::OpAlloca(DType::I32, "%stack.1".to_string()));
    frame_objs.push("%stack.1 4");
    let alloca3 = egraph.add(Node::OpAlloca(DType::I32, "%stack.2".to_string()));
    frame_objs.push("%stack.2 4");

    let constant0 = egraph.add(Node::OpConstant(DType::I32, "0".to_string()));
    let constant1 = egraph.add(Node::OpConstant(DType::I32, "1".to_string()));
    let constant2 = egraph.add(Node::OpConstant(DType::I32, "2".to_string()));

    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca1]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant1, alloca2]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca3]));
    bb_roots.push(store);

    let load4 = egraph.add(Node::OpLoad(DType::I32, [alloca2]));
    let add5 = egraph.add(Node::OpAdd(DType::I32, [load4, constant2]));
    let store = egraph.add(Node::OpStore(DType::I32, [add5, alloca3]));
    bb_roots.push(store);

    let load6 = egraph.add(Node::OpLoad(DType::I32, [alloca3]));
    let ret = egraph.add(Node::OpRet(DType::I32, [load6]));
    bb_roots.push(ret);
    roots.push(bb_roots);

    roots
}

pub fn ADDrm_rr(egraph: &mut EGraph<Node, TypeInfo>, frame_objs: &mut Vec<&str>) -> Vec<Vec<Id>> {
    let mut roots = vec![];
    let mut bb_roots = vec![];

    let bb_entry = egraph.add(Node::OpLabel("%bb.0".to_string()));
    bb_roots.push(bb_entry);

    let alloca1 = egraph.add(Node::OpAlloca(DType::I32, "%stack.0".to_string()));
    frame_objs.push("%stack.0 4");
    let alloca2 = egraph.add(Node::OpAlloca(DType::I32, "%stack.1".to_string()));
    frame_objs.push("%stack.1 4");
    let alloca3 = egraph.add(Node::OpAlloca(DType::I32, "%stack.2".to_string()));
    frame_objs.push("%stack.2 4");
    let alloca4 = egraph.add(Node::OpAlloca(DType::I32, "%stack.3".to_string()));
    frame_objs.push("%stack.3 4");

    let constant0 = egraph.add(Node::OpConstant(DType::I32, "0".to_string()));
    let constant1 = egraph.add(Node::OpConstant(DType::I32, "1".to_string()));
    let constant2 = egraph.add(Node::OpConstant(DType::I32, "2".to_string()));

    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca1]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant1, alloca2]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant2, alloca3]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca4]));
    bb_roots.push(store);

    let load5 = egraph.add(Node::OpLoad(DType::I32, [alloca2]));
    let load6 = egraph.add(Node::OpLoad(DType::I32, [alloca3]));
    let add7 = egraph.add(Node::OpAdd(DType::I32, [load5, load6]));
    let store = egraph.add(Node::OpStore(DType::I32, [add7, alloca4]));
    bb_roots.push(store);

    let load8 = egraph.add(Node::OpLoad(DType::I32, [alloca4]));
    let ret = egraph.add(Node::OpRet(DType::I32, [load8]));
    bb_roots.push(ret);
    roots.push(bb_roots);

    roots
}

pub fn SUBri(egraph: &mut EGraph<Node, TypeInfo>, frame_objs: &mut Vec<&str>) -> Vec<Vec<Id>> {
    let mut roots = vec![];
    let mut bb_roots = vec![];

    let bb_entry = egraph.add(Node::OpLabel("%bb.0".to_string()));
    bb_roots.push(bb_entry);

    let alloca1 = egraph.add(Node::OpAlloca(DType::I32, "%stack.0".to_string()));
    frame_objs.push("%stack.0 4");
    let alloca2 = egraph.add(Node::OpAlloca(DType::I32, "%stack.1".to_string()));
    frame_objs.push("%stack.1 4");
    let alloca3 = egraph.add(Node::OpAlloca(DType::I32, "%stack.2".to_string()));
    frame_objs.push("%stack.2 4");

    let constant0 = egraph.add(Node::OpConstant(DType::I32, "0".to_string()));
    let constant1 = egraph.add(Node::OpConstant(DType::I32, "1".to_string()));
    let constant2 = egraph.add(Node::OpConstant(DType::I32, "2".to_string()));

    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca1]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant1, alloca2]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca3]));
    bb_roots.push(store);

    let load4 = egraph.add(Node::OpLoad(DType::I32, [alloca2]));
    let add5 = egraph.add(Node::OpSub(DType::I32, [load4, constant2]));
    let store = egraph.add(Node::OpStore(DType::I32, [add5, alloca3]));
    bb_roots.push(store);

    let load6 = egraph.add(Node::OpLoad(DType::I32, [alloca3]));
    let ret = egraph.add(Node::OpRet(DType::I32, [load6]));
    bb_roots.push(ret);
    roots.push(bb_roots);

    roots
}

pub fn SUBrm_rr(egraph: &mut EGraph<Node, TypeInfo>, frame_objs: &mut Vec<&str>) -> Vec<Vec<Id>> {
    let mut roots = vec![];
    let mut bb_roots = vec![];

    let bb_entry = egraph.add(Node::OpLabel("%bb.0".to_string()));
    bb_roots.push(bb_entry);

    let alloca1 = egraph.add(Node::OpAlloca(DType::I32, "%stack.0".to_string()));
    frame_objs.push("%stack.0 4");
    let alloca2 = egraph.add(Node::OpAlloca(DType::I32, "%stack.1".to_string()));
    frame_objs.push("%stack.1 4");
    let alloca3 = egraph.add(Node::OpAlloca(DType::I32, "%stack.2".to_string()));
    frame_objs.push("%stack.2 4");
    let alloca4 = egraph.add(Node::OpAlloca(DType::I32, "%stack.3".to_string()));
    frame_objs.push("%stack.3 4");

    let constant0 = egraph.add(Node::OpConstant(DType::I32, "0".to_string()));
    let constant1 = egraph.add(Node::OpConstant(DType::I32, "1".to_string()));
    let constant2 = egraph.add(Node::OpConstant(DType::I32, "2".to_string()));

    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca1]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant1, alloca2]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant2, alloca3]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca4]));
    bb_roots.push(store);

    let load5 = egraph.add(Node::OpLoad(DType::I32, [alloca2]));
    let load6 = egraph.add(Node::OpLoad(DType::I32, [alloca3]));
    let add7 = egraph.add(Node::OpSub(DType::I32, [load5, load6]));
    let store = egraph.add(Node::OpStore(DType::I32, [add7, alloca4]));
    bb_roots.push(store);

    let load8 = egraph.add(Node::OpLoad(DType::I32, [alloca4]));
    let ret = egraph.add(Node::OpRet(DType::I32, [load8]));
    bb_roots.push(ret);
    roots.push(bb_roots);

    roots
}

pub fn ANDri(egraph: &mut EGraph<Node, TypeInfo>, frame_objs: &mut Vec<&str>) -> Vec<Vec<Id>> {
    let mut roots = vec![];
    let mut bb_roots = vec![];

    let bb_entry = egraph.add(Node::OpLabel("%bb.0".to_string()));
    bb_roots.push(bb_entry);

    let alloca1 = egraph.add(Node::OpAlloca(DType::I32, "%stack.0".to_string()));
    frame_objs.push("%stack.0 4");
    let alloca2 = egraph.add(Node::OpAlloca(DType::I32, "%stack.1".to_string()));
    frame_objs.push("%stack.1 4");
    let alloca3 = egraph.add(Node::OpAlloca(DType::I32, "%stack.2".to_string()));
    frame_objs.push("%stack.2 4");

    let constant0 = egraph.add(Node::OpConstant(DType::I32, "0".to_string()));
    let constant1 = egraph.add(Node::OpConstant(DType::I32, "1".to_string()));
    let constant5 = egraph.add(Node::OpConstant(DType::I32, "5".to_string()));

    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca1]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant1, alloca2]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca3]));
    bb_roots.push(store);

    let load4 = egraph.add(Node::OpLoad(DType::I32, [alloca2]));
    let add5 = egraph.add(Node::OpAnd(DType::I32, [load4, constant5]));
    let store = egraph.add(Node::OpStore(DType::I32, [add5, alloca3]));
    bb_roots.push(store);

    let load6 = egraph.add(Node::OpLoad(DType::I32, [alloca3]));
    let ret = egraph.add(Node::OpRet(DType::I32, [load6]));
    bb_roots.push(ret);
    roots.push(bb_roots);

    roots
}

pub fn ANDrm_rr(egraph: &mut EGraph<Node, TypeInfo>, frame_objs: &mut Vec<&str>) -> Vec<Vec<Id>> {
    let mut roots = vec![];
    let mut bb_roots = vec![];

    let bb_entry = egraph.add(Node::OpLabel("%bb.0".to_string()));
    bb_roots.push(bb_entry);

    let alloca1 = egraph.add(Node::OpAlloca(DType::I32, "%stack.0".to_string()));
    frame_objs.push("%stack.0 4");
    let alloca2 = egraph.add(Node::OpAlloca(DType::I32, "%stack.1".to_string()));
    frame_objs.push("%stack.1 4");
    let alloca3 = egraph.add(Node::OpAlloca(DType::I32, "%stack.2".to_string()));
    frame_objs.push("%stack.2 4");
    let alloca4 = egraph.add(Node::OpAlloca(DType::I32, "%stack.3".to_string()));
    frame_objs.push("%stack.3 4");

    let constant0 = egraph.add(Node::OpConstant(DType::I32, "0".to_string()));
    let constant1 = egraph.add(Node::OpConstant(DType::I32, "1".to_string()));
    let constant2 = egraph.add(Node::OpConstant(DType::I32, "2".to_string()));

    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca1]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant1, alloca2]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant2, alloca3]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca4]));
    bb_roots.push(store);

    let load5 = egraph.add(Node::OpLoad(DType::I32, [alloca2]));
    let load6 = egraph.add(Node::OpLoad(DType::I32, [alloca3]));
    let add7 = egraph.add(Node::OpAnd(DType::I32, [load5, load6]));
    let store = egraph.add(Node::OpStore(DType::I32, [add7, alloca4]));
    bb_roots.push(store);

    let load8 = egraph.add(Node::OpLoad(DType::I32, [alloca4]));
    let ret = egraph.add(Node::OpRet(DType::I32, [load8]));
    bb_roots.push(ret);
    roots.push(bb_roots);

    roots
}

pub fn ORri(egraph: &mut EGraph<Node, TypeInfo>, frame_objs: &mut Vec<&str>) -> Vec<Vec<Id>> {
    let mut roots = vec![];
    let mut bb_roots = vec![];

    let bb_entry = egraph.add(Node::OpLabel("%bb.0".to_string()));
    bb_roots.push(bb_entry);

    let alloca1 = egraph.add(Node::OpAlloca(DType::I32, "%stack.0".to_string()));
    frame_objs.push("%stack.0 4");
    let alloca2 = egraph.add(Node::OpAlloca(DType::I32, "%stack.1".to_string()));
    frame_objs.push("%stack.1 4");
    let alloca3 = egraph.add(Node::OpAlloca(DType::I32, "%stack.2".to_string()));
    frame_objs.push("%stack.2 4");

    let constant0 = egraph.add(Node::OpConstant(DType::I32, "0".to_string()));
    let constant1 = egraph.add(Node::OpConstant(DType::I32, "1".to_string()));
    let constant2 = egraph.add(Node::OpConstant(DType::I32, "2".to_string()));

    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca1]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant1, alloca2]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca3]));
    bb_roots.push(store);

    let load4 = egraph.add(Node::OpLoad(DType::I32, [alloca2]));
    let add5 = egraph.add(Node::OpOr(DType::I32, [load4, constant2]));
    let store = egraph.add(Node::OpStore(DType::I32, [add5, alloca3]));
    bb_roots.push(store);

    let load6 = egraph.add(Node::OpLoad(DType::I32, [alloca3]));
    let ret = egraph.add(Node::OpRet(DType::I32, [load6]));
    bb_roots.push(ret);
    roots.push(bb_roots);

    roots
}

pub fn ORrm_rr(egraph: &mut EGraph<Node, TypeInfo>, frame_objs: &mut Vec<&str>) -> Vec<Vec<Id>> {
    let mut roots = vec![];
    let mut bb_roots = vec![];

    let bb_entry = egraph.add(Node::OpLabel("%bb.0".to_string()));
    bb_roots.push(bb_entry);

    let alloca1 = egraph.add(Node::OpAlloca(DType::I32, "%stack.0".to_string()));
    frame_objs.push("%stack.0 4");
    let alloca2 = egraph.add(Node::OpAlloca(DType::I32, "%stack.1".to_string()));
    frame_objs.push("%stack.1 4");
    let alloca3 = egraph.add(Node::OpAlloca(DType::I32, "%stack.2".to_string()));
    frame_objs.push("%stack.2 4");
    let alloca4 = egraph.add(Node::OpAlloca(DType::I32, "%stack.3".to_string()));
    frame_objs.push("%stack.3 4");

    let constant0 = egraph.add(Node::OpConstant(DType::I32, "0".to_string()));
    let constant1 = egraph.add(Node::OpConstant(DType::I32, "1".to_string()));
    let constant2 = egraph.add(Node::OpConstant(DType::I32, "2".to_string()));

    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca1]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant1, alloca2]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant2, alloca3]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca4]));
    bb_roots.push(store);

    let load5 = egraph.add(Node::OpLoad(DType::I32, [alloca2]));
    let load6 = egraph.add(Node::OpLoad(DType::I32, [alloca3]));
    let add7 = egraph.add(Node::OpOr(DType::I32, [load5, load6]));
    let store = egraph.add(Node::OpStore(DType::I32, [add7, alloca4]));
    bb_roots.push(store);

    let load8 = egraph.add(Node::OpLoad(DType::I32, [alloca4]));
    let ret = egraph.add(Node::OpRet(DType::I32, [load8]));
    bb_roots.push(ret);
    roots.push(bb_roots);

    roots
}

pub fn XORri(egraph: &mut EGraph<Node, TypeInfo>, frame_objs: &mut Vec<&str>) -> Vec<Vec<Id>> {
    let mut roots = vec![];
    let mut bb_roots = vec![];

    let bb_entry = egraph.add(Node::OpLabel("%bb.0".to_string()));
    bb_roots.push(bb_entry);

    let alloca1 = egraph.add(Node::OpAlloca(DType::I32, "%stack.0".to_string()));
    frame_objs.push("%stack.0 4");
    let alloca2 = egraph.add(Node::OpAlloca(DType::I32, "%stack.1".to_string()));
    frame_objs.push("%stack.1 4");
    let alloca3 = egraph.add(Node::OpAlloca(DType::I32, "%stack.2".to_string()));
    frame_objs.push("%stack.2 4");

    let constant0 = egraph.add(Node::OpConstant(DType::I32, "0".to_string()));
    let constant1 = egraph.add(Node::OpConstant(DType::I32, "1".to_string()));
    let constant3 = egraph.add(Node::OpConstant(DType::I32, "3".to_string()));

    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca1]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant1, alloca2]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca3]));
    bb_roots.push(store);

    let load4 = egraph.add(Node::OpLoad(DType::I32, [alloca2]));
    let xor5 = egraph.add(Node::OpXor(DType::I32, [load4, constant3]));
    let store = egraph.add(Node::OpStore(DType::I32, [xor5, alloca3]));
    bb_roots.push(store);

    let load6 = egraph.add(Node::OpLoad(DType::I32, [alloca3]));
    let ret = egraph.add(Node::OpRet(DType::I32, [load6]));
    bb_roots.push(ret);
    roots.push(bb_roots);

    roots
}

pub fn XORrm_rr(egraph: &mut EGraph<Node, TypeInfo>, frame_objs: &mut Vec<&str>) -> Vec<Vec<Id>> {
    let mut roots = vec![];
    let mut bb_roots = vec![];

    let bb_entry = egraph.add(Node::OpLabel("%bb.0".to_string()));
    bb_roots.push(bb_entry);

    let alloca1 = egraph.add(Node::OpAlloca(DType::I32, "%stack.0".to_string()));
    frame_objs.push("%stack.0 4");
    let alloca2 = egraph.add(Node::OpAlloca(DType::I32, "%stack.1".to_string()));
    frame_objs.push("%stack.1 4");
    let alloca3 = egraph.add(Node::OpAlloca(DType::I32, "%stack.2".to_string()));
    frame_objs.push("%stack.2 4");
    let alloca4 = egraph.add(Node::OpAlloca(DType::I32, "%stack.3".to_string()));
    frame_objs.push("%stack.3 4");

    let constant0 = egraph.add(Node::OpConstant(DType::I32, "0".to_string()));
    let constant1 = egraph.add(Node::OpConstant(DType::I32, "1".to_string()));
    let constant2 = egraph.add(Node::OpConstant(DType::I32, "2".to_string()));

    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca1]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant1, alloca2]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant2, alloca3]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca4]));
    bb_roots.push(store);

    let load5 = egraph.add(Node::OpLoad(DType::I32, [alloca2]));
    let load6 = egraph.add(Node::OpLoad(DType::I32, [alloca3]));
    let add7 = egraph.add(Node::OpXor(DType::I32, [load5, load6]));
    let store = egraph.add(Node::OpStore(DType::I32, [add7, alloca4]));
    bb_roots.push(store);

    let load8 = egraph.add(Node::OpLoad(DType::I32, [alloca4]));
    let ret = egraph.add(Node::OpRet(DType::I32, [load8]));
    bb_roots.push(ret);
    roots.push(bb_roots);

    roots
}

pub fn SHLri(egraph: &mut EGraph<Node, TypeInfo>, frame_objs: &mut Vec<&str>) -> Vec<Vec<Id>> {
    let mut roots = vec![];
    let mut bb_roots = vec![];

    let bb_entry = egraph.add(Node::OpLabel("%bb.0".to_string()));
    bb_roots.push(bb_entry);

    let alloca1 = egraph.add(Node::OpAlloca(DType::I32, "%stack.0".to_string()));
    frame_objs.push("%stack.0 4");
    let alloca2 = egraph.add(Node::OpAlloca(DType::I32, "%stack.1".to_string()));
    frame_objs.push("%stack.1 4");
    let alloca3 = egraph.add(Node::OpAlloca(DType::I32, "%stack.2".to_string()));
    frame_objs.push("%stack.2 4");

    let constant0 = egraph.add(Node::OpConstant(DType::I32, "0".to_string()));
    let constant2 = egraph.add(Node::OpConstant(DType::I32, "2".to_string()));
    let constant1 = egraph.add(Node::OpConstant(DType::I32, "1".to_string()));

    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca1]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant2, alloca2]));
    bb_roots.push(store);

    let load4 = egraph.add(Node::OpLoad(DType::I32, [alloca2]));
    let shl5 = egraph.add(Node::OpShl(DType::I32, [load4, constant1]));
    let store = egraph.add(Node::OpStore(DType::I32, [shl5, alloca3]));
    bb_roots.push(store);

    let load6 = egraph.add(Node::OpLoad(DType::I32, [alloca3]));
    let ret = egraph.add(Node::OpRet(DType::I32, [load6]));
    bb_roots.push(ret);
    roots.push(bb_roots);

    roots
}

pub fn SHLrCl(egraph: &mut EGraph<Node, TypeInfo>, frame_objs: &mut Vec<&str>) -> Vec<Vec<Id>> {
    let mut roots = vec![];
    let mut bb_roots = vec![];

    let bb_entry = egraph.add(Node::OpLabel("%bb.0".to_string()));
    bb_roots.push(bb_entry);

    let alloca1 = egraph.add(Node::OpAlloca(DType::I32, "%stack.0".to_string()));
    frame_objs.push("%stack.0 4");
    let alloca2 = egraph.add(Node::OpAlloca(DType::I32, "%stack.1".to_string()));
    frame_objs.push("%stack.1 4");
    let alloca3 = egraph.add(Node::OpAlloca(DType::I32, "%stack.2".to_string()));
    frame_objs.push("%stack.2 4");
    let alloca4 = egraph.add(Node::OpAlloca(DType::I32, "%stack.3".to_string()));
    frame_objs.push("%stack.3 4");

    let constant0 = egraph.add(Node::OpConstant(DType::I32, "0".to_string()));
    let constant2 = egraph.add(Node::OpConstant(DType::I32, "2".to_string()));
    let constant3 = egraph.add(Node::OpConstant(DType::I32, "3".to_string()));

    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca1]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant2, alloca2]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant3, alloca3]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca4]));
    bb_roots.push(store);

    let load5 = egraph.add(Node::OpLoad(DType::I32, [alloca2]));
    let load6 = egraph.add(Node::OpLoad(DType::I32, [alloca3]));
    let shl7 = egraph.add(Node::OpShl(DType::I32, [load5, load6]));
    let store = egraph.add(Node::OpStore(DType::I32, [shl7, alloca4]));
    bb_roots.push(store);

    let load8 = egraph.add(Node::OpLoad(DType::I32, [alloca4]));
    let ret = egraph.add(Node::OpRet(DType::I32, [load8]));
    bb_roots.push(ret);
    roots.push(bb_roots);

    roots
}

pub fn SARri(egraph: &mut EGraph<Node, TypeInfo>, frame_objs: &mut Vec<&str>) -> Vec<Vec<Id>> {
    let mut roots = vec![];
    let mut bb_roots = vec![];

    let bb_entry = egraph.add(Node::OpLabel("%bb.0".to_string()));
    bb_roots.push(bb_entry);

    let alloca1 = egraph.add(Node::OpAlloca(DType::I32, "%stack.0".to_string()));
    frame_objs.push("%stack.0 4");
    let alloca2 = egraph.add(Node::OpAlloca(DType::I32, "%stack.1".to_string()));
    frame_objs.push("%stack.1 4");
    let alloca3 = egraph.add(Node::OpAlloca(DType::I32, "%stack.2".to_string()));
    frame_objs.push("%stack.2 4");

    let constant0 = egraph.add(Node::OpConstant(DType::I32, "0".to_string()));
    let constant2 = egraph.add(Node::OpConstant(DType::I32, "2".to_string()));
    let constant1 = egraph.add(Node::OpConstant(DType::I32, "1".to_string()));

    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca1]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant2, alloca2]));
    bb_roots.push(store);

    let load4 = egraph.add(Node::OpLoad(DType::I32, [alloca2]));
    let sar5 = egraph.add(Node::OpAshr(DType::I32, [load4, constant1]));
    let store = egraph.add(Node::OpStore(DType::I32, [sar5, alloca3]));
    bb_roots.push(store);

    let load6 = egraph.add(Node::OpLoad(DType::I32, [alloca3]));
    let ret = egraph.add(Node::OpRet(DType::I32, [load6]));
    bb_roots.push(ret);
    roots.push(bb_roots);

    roots
}

pub fn SARrCl(egraph: &mut EGraph<Node, TypeInfo>, frame_objs: &mut Vec<&str>) -> Vec<Vec<Id>> {
    let mut roots = vec![];
    let mut bb_roots = vec![];

    let bb_entry = egraph.add(Node::OpLabel("%bb.0".to_string()));
    bb_roots.push(bb_entry);

    let alloca1 = egraph.add(Node::OpAlloca(DType::I32, "%stack.0".to_string()));
    frame_objs.push("%stack.0 4");
    let alloca2 = egraph.add(Node::OpAlloca(DType::I32, "%stack.1".to_string()));
    frame_objs.push("%stack.1 4");
    let alloca3 = egraph.add(Node::OpAlloca(DType::I32, "%stack.2".to_string()));
    frame_objs.push("%stack.2 4");
    let alloca4 = egraph.add(Node::OpAlloca(DType::I32, "%stack.3".to_string()));
    frame_objs.push("%stack.3 4");

    let constant0 = egraph.add(Node::OpConstant(DType::I32, "0".to_string()));
    let constant2 = egraph.add(Node::OpConstant(DType::I32, "2".to_string()));
    let constant3 = egraph.add(Node::OpConstant(DType::I32, "3".to_string()));

    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca1]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant2, alloca2]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant3, alloca3]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca4]));
    bb_roots.push(store);

    let load5 = egraph.add(Node::OpLoad(DType::I32, [alloca2]));
    let load6 = egraph.add(Node::OpLoad(DType::I32, [alloca3]));
    let sar7 = egraph.add(Node::OpAshr(DType::I32, [load5, load6]));
    let store = egraph.add(Node::OpStore(DType::I32, [sar7, alloca4]));
    bb_roots.push(store);

    let load8 = egraph.add(Node::OpLoad(DType::I32, [alloca4]));
    let ret = egraph.add(Node::OpRet(DType::I32, [load8]));
    bb_roots.push(ret);
    roots.push(bb_roots);

    roots
}

pub fn IMULri(egraph: &mut EGraph<Node, TypeInfo>, frame_objs: &mut Vec<&str>) -> Vec<Vec<Id>> {
    let mut roots = vec![];
    let mut bb_roots = vec![];

    let bb_entry = egraph.add(Node::OpLabel("%bb.0".to_string()));
    bb_roots.push(bb_entry);

    let alloca1 = egraph.add(Node::OpAlloca(DType::I32, "%stack.0".to_string()));
    frame_objs.push("%stack.0 4");
    let alloca2 = egraph.add(Node::OpAlloca(DType::I32, "%stack.1".to_string()));
    frame_objs.push("%stack.1 4");
    let alloca3 = egraph.add(Node::OpAlloca(DType::I32, "%stack.2".to_string()));
    frame_objs.push("%stack.2 4");

    let constant0 = egraph.add(Node::OpConstant(DType::I32, "0".to_string()));
    let constant1 = egraph.add(Node::OpConstant(DType::I32, "1".to_string()));
    let constant3 = egraph.add(Node::OpConstant(DType::I32, "3".to_string()));

    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca1]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant1, alloca2]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca3]));
    bb_roots.push(store);

    let load4 = egraph.add(Node::OpLoad(DType::I32, [alloca2]));
    let add5 = egraph.add(Node::OpMul(DType::I32, [load4, constant3]));
    let store = egraph.add(Node::OpStore(DType::I32, [add5, alloca3]));
    bb_roots.push(store);

    let load6 = egraph.add(Node::OpLoad(DType::I32, [alloca3]));
    let ret = egraph.add(Node::OpRet(DType::I32, [load6]));
    bb_roots.push(ret);
    roots.push(bb_roots);

    roots
}

pub fn IMULrm_rr(egraph: &mut EGraph<Node, TypeInfo>, frame_objs: &mut Vec<&str>) -> Vec<Vec<Id>> {
    let mut roots = vec![];
    let mut bb_roots = vec![];

    let bb_entry = egraph.add(Node::OpLabel("%bb.0".to_string()));
    bb_roots.push(bb_entry);

    let alloca1 = egraph.add(Node::OpAlloca(DType::I32, "%stack.0".to_string()));
    frame_objs.push("%stack.0 4");
    let alloca2 = egraph.add(Node::OpAlloca(DType::I32, "%stack.1".to_string()));
    frame_objs.push("%stack.1 4");
    let alloca3 = egraph.add(Node::OpAlloca(DType::I32, "%stack.2".to_string()));
    frame_objs.push("%stack.2 4");
    let alloca4 = egraph.add(Node::OpAlloca(DType::I32, "%stack.3".to_string()));
    frame_objs.push("%stack.3 4");

    let constant0 = egraph.add(Node::OpConstant(DType::I32, "0".to_string()));
    let constant2 = egraph.add(Node::OpConstant(DType::I32, "2".to_string()));
    let constant3 = egraph.add(Node::OpConstant(DType::I32, "3".to_string()));

    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca1]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant2, alloca2]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant3, alloca3]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca4]));
    bb_roots.push(store);

    let load5 = egraph.add(Node::OpLoad(DType::I32, [alloca2]));
    let load6 = egraph.add(Node::OpLoad(DType::I32, [alloca3]));
    let add7 = egraph.add(Node::OpMul(DType::I32, [load5, load6]));
    let store = egraph.add(Node::OpStore(DType::I32, [add7, alloca4]));
    bb_roots.push(store);

    let load8 = egraph.add(Node::OpLoad(DType::I32, [alloca4]));
    let ret = egraph.add(Node::OpRet(DType::I32, [load8]));
    bb_roots.push(ret);
    roots.push(bb_roots);

    roots
}

pub fn IDIV32m(egraph: &mut EGraph<Node, TypeInfo>, frame_objs: &mut Vec<&str>) -> Vec<Vec<Id>> {
    let mut roots = vec![];
    let mut bb_roots = vec![];

    let bb_entry = egraph.add(Node::OpLabel("%bb.0".to_string()));
    bb_roots.push(bb_entry);

    let alloca1 = egraph.add(Node::OpAlloca(DType::I32, "%stack.0".to_string()));
    frame_objs.push("%stack.0 4");
    let alloca2 = egraph.add(Node::OpAlloca(DType::I32, "%stack.1".to_string()));
    frame_objs.push("%stack.1 4");
    let alloca3 = egraph.add(Node::OpAlloca(DType::I32, "%stack.2".to_string()));
    frame_objs.push("%stack.2 4");
    let alloca4 = egraph.add(Node::OpAlloca(DType::I32, "%stack.3".to_string()));
    frame_objs.push("%stack.3 4");

    let constant0 = egraph.add(Node::OpConstant(DType::I32, "0".to_string()));
    let constant9 = egraph.add(Node::OpConstant(DType::I32, "9".to_string()));
    let constant3 = egraph.add(Node::OpConstant(DType::I32, "3".to_string()));

    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca1]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant9, alloca2]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant3, alloca3]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca4]));
    bb_roots.push(store);

    let load5 = egraph.add(Node::OpLoad(DType::I32, [alloca2]));
    let load6 = egraph.add(Node::OpLoad(DType::I32, [alloca3]));
    let sdiv7 = egraph.add(Node::OpSdiv(DType::I32, [load5, load6]));
    let store = egraph.add(Node::OpStore(DType::I32, [sdiv7,alloca4]));
    bb_roots.push(store);

    let load8 = egraph.add(Node::OpLoad(DType::I32, [alloca4]));
    let ret = egraph.add(Node::OpRet(DType::I32, [load8]));
    bb_roots.push(ret);
    roots.push(bb_roots);

    roots
}

pub fn IDIV32r(egraph: &mut EGraph<Node, TypeInfo>, frame_objs: &mut Vec<&str>) -> Vec<Vec<Id>> {
    let mut roots = vec![];
    let mut bb_roots = vec![];

    let bb_entry = egraph.add(Node::OpLabel("%bb.0".to_string()));
    bb_roots.push(bb_entry);

    let alloca1 = egraph.add(Node::OpAlloca(DType::I32, "%stack.0".to_string()));
    frame_objs.push("%stack.0 4");
    let alloca2 = egraph.add(Node::OpAlloca(DType::I32, "%stack.1".to_string()));
    frame_objs.push("%stack.1 4");
    let alloca3 = egraph.add(Node::OpAlloca(DType::I32, "%stack.2".to_string()));
    frame_objs.push("%stack.2 4");

    let constant0 = egraph.add(Node::OpConstant(DType::I32, "0".to_string()));
    let constant3 = egraph.add(Node::OpConstant(DType::I32, "3".to_string()));
    let constant9 = egraph.add(Node::OpConstant(DType::I32, "9".to_string()));

    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca1]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant9, alloca2]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca3]));
    bb_roots.push(store);

    let load4 = egraph.add(Node::OpLoad(DType::I32, [alloca2]));
    let sdiv5 = egraph.add(Node::OpSdiv(DType::I32, [load4, constant3]));
    let store = egraph.add(Node::OpStore(DType::I32, [sdiv5, alloca3]));
    bb_roots.push(store);

    let load6 = egraph.add(Node::OpLoad(DType::I32, [alloca3]));
    let ret = egraph.add(Node::OpRet(DType::I32, [load6]));
    bb_roots.push(ret);
    roots.push(bb_roots);

    roots
}

pub fn DIV32m(egraph: &mut EGraph<Node, TypeInfo>, frame_objs: &mut Vec<&str>) -> Vec<Vec<Id>> {
    let mut roots = vec![];
    let mut bb_roots = vec![];

    let bb_entry = egraph.add(Node::OpLabel("%bb.0".to_string()));
    bb_roots.push(bb_entry);

    let alloca1 = egraph.add(Node::OpAlloca(DType::I32, "%stack.0".to_string()));
    frame_objs.push("%stack.0 4");
    let alloca2 = egraph.add(Node::OpAlloca(DType::I32, "%stack.1".to_string()));
    frame_objs.push("%stack.1 4");
    let alloca3 = egraph.add(Node::OpAlloca(DType::I32, "%stack.2".to_string()));
    frame_objs.push("%stack.2 4");
    let alloca4 = egraph.add(Node::OpAlloca(DType::I32, "%stack.3".to_string()));
    frame_objs.push("%stack.3 4");

    let constant0 = egraph.add(Node::OpConstant(DType::I32, "0".to_string()));
    let constant9 = egraph.add(Node::OpConstant(DType::I32, "9".to_string()));
    let constant3 = egraph.add(Node::OpConstant(DType::I32, "3".to_string()));

    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca1]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant9, alloca2]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant3, alloca3]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca4]));
    bb_roots.push(store);

    let load5 = egraph.add(Node::OpLoad(DType::I32, [alloca2]));
    let load6 = egraph.add(Node::OpLoad(DType::I32, [alloca3]));
    let sdiv7 = egraph.add(Node::OpUdiv(DType::I32, [load5, load6]));
    let store = egraph.add(Node::OpStore(DType::I32, [sdiv7,alloca4]));
    bb_roots.push(store);

    let load8 = egraph.add(Node::OpLoad(DType::I32, [alloca4]));
    let ret = egraph.add(Node::OpRet(DType::I32, [load8]));
    bb_roots.push(ret);
    roots.push(bb_roots);

    roots
}

pub fn DIV32r(egraph: &mut EGraph<Node, TypeInfo>, frame_objs: &mut Vec<&str>) -> Vec<Vec<Id>> {
    let mut roots = vec![];

    let mut bb_roots = vec![];
    let bb_entry = egraph.add(Node::OpLabel("%bb.0".to_string()));
    bb_roots.push(bb_entry);

    let alloca1 = egraph.add(Node::OpAlloca(DType::I32, "%stack.0".to_string()));
    frame_objs.push("%stack.0 4");
    let alloca2 = egraph.add(Node::OpAlloca(DType::I32, "%stack.1".to_string()));
    frame_objs.push("%stack.1 4");
    let alloca3 = egraph.add(Node::OpAlloca(DType::I32, "%stack.2".to_string()));
    frame_objs.push("%stack.2 4");

    let constant0 = egraph.add(Node::OpConstant(DType::I32, "0".to_string()));
    let constant3 = egraph.add(Node::OpConstant(DType::I32, "3".to_string()));
    let constant9 = egraph.add(Node::OpConstant(DType::I32, "9".to_string()));

    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca1]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant9, alloca2]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca3]));
    bb_roots.push(store);

    let load4 = egraph.add(Node::OpLoad(DType::I32, [alloca2]));
    let sdiv5 = egraph.add(Node::OpUdiv(DType::I32, [load4, constant3]));
    let store = egraph.add(Node::OpStore(DType::I32, [sdiv5, alloca3]));
    bb_roots.push(store);

    let load6 = egraph.add(Node::OpLoad(DType::I32, [alloca3]));
    let ret = egraph.add(Node::OpRet(DType::I32, [load6]));
    bb_roots.push(ret);
    roots.push(bb_roots);

    roots
}

pub fn sext(egraph: &mut EGraph<Node, TypeInfo>, frame_objs: &mut Vec<&str>) -> Vec<Vec<Id>> {
    let mut roots = vec![];
    let mut bb_roots = vec![];

    let bb_entry = egraph.add(Node::OpLabel("%bb.0".to_string()));
    bb_roots.push(bb_entry);

    let alloca1 = egraph.add(Node::OpAlloca(DType::I32, "%stack.0".to_string()));
    frame_objs.push("%stack.0 4");
    let alloca2 = egraph.add(Node::OpAlloca(DType::I8, "%stack.1".to_string()));
    frame_objs.push("%stack.1 1");
    let alloca3 = egraph.add(Node::OpAlloca(DType::I32, "%stack.2".to_string()));
    frame_objs.push("%stack.2 4");

    let constant0 = egraph.add(Node::OpConstant(DType::I32, "0".to_string()));
    let constant1 = egraph.add(Node::OpConstant(DType::I8, "1".to_string()));

    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca1]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I8, [constant1, alloca2]));
    bb_roots.push(store);

    let load4 = egraph.add(Node::OpLoad(DType::I8, [alloca2]));
    let sext5 = egraph.add(Node::OpSext(DType::I8, DType::I32, [load4]));
    let store = egraph.add(Node::OpStore(DType::I32, [sext5, alloca3]));
    bb_roots.push(store);

    let load6 = egraph.add(Node::OpLoad(DType::I8, [alloca2]));
    let sext7 = egraph.add(Node::OpSext(DType::I8, DType::I32, [load6]));
    let ret = egraph.add(Node::OpRet(DType::I32, [sext7]));
    bb_roots.push(ret);
    roots.push(bb_roots);

    roots
}

pub fn zext(egraph: &mut EGraph<Node, TypeInfo>, frame_objs: &mut Vec<&str>) -> Vec<Vec<Id>> {
    let mut roots = vec![];
    let mut bb_roots = vec![];

    let bb_entry = egraph.add(Node::OpLabel("%bb.0".to_string()));
    bb_roots.push(bb_entry);

    let alloca1 = egraph.add(Node::OpAlloca(DType::I32, "%stack.0".to_string()));
    frame_objs.push("%stack.0 4");
    let alloca2 = egraph.add(Node::OpAlloca(DType::I8, "%stack.1".to_string()));
    frame_objs.push("%stack.1 1");
    let alloca3 = egraph.add(Node::OpAlloca(DType::I32, "%stack.2".to_string()));
    frame_objs.push("%stack.2 4");

    let constant0 = egraph.add(Node::OpConstant(DType::I32, "0".to_string()));
    let constant1 = egraph.add(Node::OpConstant(DType::I8, "1".to_string()));

    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca1]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I8, [constant1, alloca2]));
    bb_roots.push(store);

    let load4 = egraph.add(Node::OpLoad(DType::I8, [alloca2]));
    let sext5 = egraph.add(Node::OpZext(DType::I8, DType::I32, [load4]));
    let store = egraph.add(Node::OpStore(DType::I32, [sext5, alloca3]));
    bb_roots.push(store);

    let load6 = egraph.add(Node::OpLoad(DType::I8, [alloca2]));
    let sext7 = egraph.add(Node::OpZext(DType::I8, DType::I32, [load6]));
    let ret = egraph.add(Node::OpRet(DType::I32, [sext7]));
    bb_roots.push(ret);
    roots.push(bb_roots);

    roots
}

pub fn trunc(egraph: &mut EGraph<Node, TypeInfo>, frame_objs: &mut Vec<&str>) -> Vec<Vec<Id>> {
    let mut roots = vec![];
    let mut bb_roots = vec![];

    let bb_entry = egraph.add(Node::OpLabel("%bb.0".to_string()));
    bb_roots.push(bb_entry);

    let alloca1 = egraph.add(Node::OpAlloca(DType::I32, "%stack.0".to_string()));
    frame_objs.push("%stack.0 4");
    let alloca2 = egraph.add(Node::OpAlloca(DType::I32, "%stack.1".to_string()));
    frame_objs.push("%stack.1 4");
    let alloca3 = egraph.add(Node::OpAlloca(DType::I8, "%stack.2".to_string()));
    frame_objs.push("%stack.2 1");

    let constant0 = egraph.add(Node::OpConstant(DType::I32, "0".to_string()));
    let constant1 = egraph.add(Node::OpConstant(DType::I32, "1".to_string()));

    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca1]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant1, alloca2]));
    bb_roots.push(store);

    let load4 = egraph.add(Node::OpLoad(DType::I32, [alloca2]));
    let trunc5 = egraph.add(Node::OpTrunc(DType::I32, DType::I8, [load4]));
    let store = egraph.add(Node::OpStore(DType::I8, [trunc5, alloca3]));
    bb_roots.push(store);

    let load6 = egraph.add(Node::OpLoad(DType::I32, [alloca2]));
    let ret = egraph.add(Node::OpRet(DType::I32, [load6]));
    bb_roots.push(ret);
    roots.push(bb_roots);

    roots
}

pub fn pointer1(egraph: &mut EGraph<Node, TypeInfo>, frame_objs: &mut Vec<&str>) -> Vec<Vec<Id>> {
    let mut roots = vec![];
    let mut bb_roots = vec![];

    let bb_entry = egraph.add(Node::OpLabel("%bb.0".to_string()));
    bb_roots.push(bb_entry);

    let alloca1 = egraph.add(Node::OpAlloca(DType::I32, "%stack.0".to_string()));
    frame_objs.push("%stack.0 4");
    let alloca2 = egraph.add(Node::OpAlloca(DType::I32, "%stack.1".to_string()));
    frame_objs.push("%stack.1 4");
    let alloca3 = egraph.add(Node::OpAlloca(DType::I32, "%stack.2".to_string()));
    frame_objs.push("%stack.2 4");
    let alloca4 = egraph.add(Node::OpAlloca(DType::I32, "%stack.3".to_string()));
    frame_objs.push("%stack.3 4");
    let alloca5 = egraph.add(Node::OpAlloca(DType::Ptr, "%stack.4".to_string()));
    frame_objs.push("%stack.4 8");
    let alloca6 = egraph.add(Node::OpAlloca(DType::Ptr, "%stack.5".to_string()));
    frame_objs.push("%stack.5 8");
    let alloca7 = egraph.add(Node::OpAlloca(DType::Ptr, "%stack.6".to_string()));
    frame_objs.push("%stack.6 8");

    let constant0 = egraph.add(Node::OpConstant(DType::I32, "0".to_string()));
    let constant1 = egraph.add(Node::OpConstant(DType::I32, "1".to_string()));
    let constant2 = egraph.add(Node::OpConstant(DType::I32, "2".to_string()));

    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca1]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant1, alloca2]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant2, alloca3]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca4]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::Ptr, [alloca2, alloca5]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::Ptr, [alloca3, alloca6]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::Ptr, [alloca4, alloca7]));
    bb_roots.push(store);

    let load8 = egraph.add(Node::OpLoad(DType::Ptr, [alloca5]));
    let load9 = egraph.add(Node::OpLoad(DType::I32, [load8]));
    let load10 = egraph.add(Node::OpLoad(DType::Ptr, [alloca6]));
    let load11 = egraph.add(Node::OpLoad(DType::I32, [load10]));
    let add12 = egraph.add(Node::OpAdd(DType::I32, [load9, load11]));
    let load13 = egraph.add(Node::OpLoad(DType::Ptr, [alloca7]));
    let store = egraph.add(Node::OpStore(DType::I32, [add12, load13]));
    bb_roots.push(store);

    let load14 = egraph.add(Node::OpLoad(DType::Ptr, [alloca7]));
    let load15 = egraph.add(Node::OpLoad(DType::I32, [load14]));
    let ret = egraph.add(Node::OpRet(DType::I32, [load15]));
    bb_roots.push(ret);
    roots.push(bb_roots);

    roots
}

pub fn pointer2(egraph: &mut EGraph<Node, TypeInfo>, frame_objs: &mut Vec<&str>) -> Vec<Vec<Id>> {
    let mut roots = vec![];
    let mut bb_roots = vec![];

    let bb_entry = egraph.add(Node::OpLabel("%bb.0".to_string()));
    bb_roots.push(bb_entry);

    let alloca1 = egraph.add(Node::OpAlloca(DType::I32, "%stack.0".to_string()));
    frame_objs.push("%stack.0 4");
    let alloca2 = egraph.add(Node::OpAlloca(DType::I32, "%stack.1".to_string()));
    frame_objs.push("%stack.1 4");
    let alloca3 = egraph.add(Node::OpAlloca(DType::I32, "%stack.2".to_string()));
    frame_objs.push("%stack.2 4");
    let alloca4 = egraph.add(Node::OpAlloca(DType::Ptr, "%stack.3".to_string()));
    frame_objs.push("%stack.3 8");

    let constant0 = egraph.add(Node::OpConstant(DType::I32, "0".to_string()));
    let constant3 = egraph.add(Node::OpConstant(DType::I32, "3".to_string()));
    let constant2 = egraph.add(Node::OpConstant(DType::I32, "2".to_string()));

    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca1]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant3, alloca2]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant2, alloca3]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::Ptr, [alloca2, alloca4]));
    bb_roots.push(store);

    let load5 = egraph.add(Node::OpLoad(DType::I32, [alloca2]));
    let load6 = egraph.add(Node::OpLoad(DType::I32, [alloca3]));
    let mul7 = egraph.add(Node::OpMul(DType::I32, [load5, load6]));
    let load8 = egraph.add(Node::OpLoad(DType::Ptr, [alloca4]));
    let store = egraph.add(Node::OpStore(DType::I32, [mul7, load8]));
    bb_roots.push(store);

    let store = egraph.add(Node::OpStore(DType::Ptr, [alloca3, alloca4]));
    bb_roots.push(store);

    let load9 = egraph.add(Node::OpLoad(DType::I32, [alloca2]));
    let mul10 = egraph.add(Node::OpMul(DType::I32, [load9, constant3]));
    let load11 = egraph.add(Node::OpLoad(DType::Ptr, [alloca4]));
    let store = egraph.add(Node::OpStore(DType::I32, [mul10, load11]));
    bb_roots.push(store);

    let store = egraph.add(Node::OpStore(DType::Ptr, [alloca2, alloca4]));
    bb_roots.push(store);

    let load12 = egraph.add(Node::OpLoad(DType::Ptr, [alloca4]));
    let load13 = egraph.add(Node::OpLoad(DType::I32, [load12]));
    let ret = egraph.add(Node::OpRet(DType::I32, [load13]));
    bb_roots.push(ret);
    roots.push(bb_roots);

    roots
}

pub fn _if(egraph: &mut EGraph<Node, TypeInfo>, frame_objs: &mut Vec<&str>) -> Vec<Vec<Id>> {
    let mut roots = vec![];
    let mut bb_roots = vec![];

    let bb_entry = egraph.add(Node::OpLabel("%bb.0".to_string()));
    let bb_6 = egraph.add(Node::OpLabel("%bb.1".to_string()));
    let bb_7 = egraph.add(Node::OpLabel("%bb.2".to_string()));
    bb_roots.push(bb_entry);

    let alloca1 = egraph.add(Node::OpAlloca(DType::I32, "%stack.0".to_string()));
    frame_objs.push("%stack.0 4");
    let alloca2 = egraph.add(Node::OpAlloca(DType::I32, "%stack.1".to_string()));
    frame_objs.push("%stack.1 4");
    let alloca3 = egraph.add(Node::OpAlloca(DType::I32, "%stack.2".to_string()));
    frame_objs.push("%stack.2 4");

    let constant0 = egraph.add(Node::OpConstant(DType::I32, "0".to_string()));
    let constant5 = egraph.add(Node::OpConstant(DType::I32, "5".to_string()));
    let constant3 = egraph.add(Node::OpConstant(DType::I32, "3".to_string()));
    let constant1 = egraph.add(Node::OpConstant(DType::I32, "1".to_string()));

    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca1]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant5, alloca2]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant3, alloca3]));
    bb_roots.push(store);

    let load4 = egraph.add(Node::OpLoad(DType::I32, [alloca2]));
    let icmp5 = egraph.add(Node::OpIcmp(DType::I32, "eq".to_string(), [load4, constant0]));
    let branch = egraph.add(Node::OpBr([icmp5, bb_6, bb_7]));
    bb_roots.push(branch);
    roots.push(bb_roots);
    bb_roots = vec![];

    bb_roots.push(bb_6);
    let store = egraph.add(Node::OpStore(DType::I32, [constant1, alloca3]));
    bb_roots.push(store);
    let branch = egraph.add(Node::OpBrUncond([bb_7]));
    bb_roots.push(branch);
    roots.push(bb_roots);
    bb_roots = vec![];

    bb_roots.push(bb_7);
    let load8 = egraph.add(Node::OpLoad(DType::I32, [alloca3]));
    let ret = egraph.add(Node::OpRet(DType::I32, [load8]));
    bb_roots.push(ret);
    roots.push(bb_roots);

    roots
}

pub fn call_imm(egraph: &mut EGraph<Node, TypeInfo>, frame_objs: &mut Vec<&str>) -> Vec<Vec<Id>> {
    let mut roots = vec![];
    let mut bb_roots = vec![];
    let tmp1 = egraph.add(Node::OpAlloca(DType::I32, "%stack.0".to_string()));
    frame_objs.push("%stack.0 4 4");
    let constant0 = egraph.add(Node::OpConstant(DType::I32, "0".to_string()));
    let store = egraph.add(Node::OpStore(DType::I32, [constant0, tmp1]));
    bb_roots.push(store);
    let constant = egraph.add(Node::OpConstant(DType::I32, "1".to_string()));
    let constant = egraph.add(Node::Mov32ri(":gr32".to_string(), [constant]));
    let arg0 = egraph.add(Node::Copy("$edi".to_string(), [constant]));
    let constant = egraph.add(Node::OpConstant(DType::I32, "2".to_string()));
    let constant = egraph.add(Node::Mov32ri(":gr32".to_string(), [constant]));
    let arg1 = egraph.add(Node::Copy("$esi".to_string(), [constant]));
    let sum = egraph.add(Node::OpLabel("@sum".to_string()));
    let tmp2 = egraph.add(Node::OpCall(DType::I32, vec![sum, arg0, arg1]));
    let ret = egraph.add(Node::OpRet(DType::I32, [tmp2]));
    bb_roots.push(ret);
    roots.push(bb_roots);
    roots
}

pub fn call_reg(egraph: &mut EGraph<Node, TypeInfo>, frame_objs: &mut Vec<&str>) -> Vec<Vec<Id>> {
    let mut roots = vec![];
    let mut bb_roots = vec![];
    let tmp1 = egraph.add(Node::OpAlloca(DType::I32, "%stack.0".to_string()));
    frame_objs.push("%stack.0 4 4");
    let tmp2 = egraph.add(Node::OpAlloca(DType::I32, "%stack.1".to_string()));
    frame_objs.push("%stack.1 4 4");
    let tmp3 = egraph.add(Node::OpAlloca(DType::I32, "%stack.2".to_string()));
    frame_objs.push("%stack.2 4 4");
    let constant0 = egraph.add(Node::OpConstant(DType::I32, "0".to_string()));
    let store = egraph.add(Node::OpStore(DType::I32, [constant0, tmp1]));
    bb_roots.push(store);
    let constant1 = egraph.add(Node::OpConstant(DType::I32, "1".to_string()));
    let store = egraph.add(Node::OpStore(DType::I32, [constant1, tmp2]));
    bb_roots.push(store);
    let constant2 = egraph.add(Node::OpConstant(DType::I32, "2".to_string()));
    let store = egraph.add(Node::OpStore(DType::I32, [constant2, tmp3]));
    bb_roots.push(store);
    let tmp4 = egraph.add(Node::OpLoad(DType::I32, [tmp2]));
    let tmp5 = egraph.add(Node::OpLoad(DType::I32, [tmp3]));
    let arg0 = egraph.add(Node::Copy("$edi".to_string(), [tmp4]));
    let arg1 = egraph.add(Node::Copy("$esi".to_string(), [tmp5]));
    let sum = egraph.add(Node::OpLabel("@sum".to_string()));
    let tmp6 = egraph.add(Node::OpCall(DType::I32, vec![sum, arg0, arg1]));
    let ret = egraph.add(Node::OpRet(DType::I32, [tmp6]));
    bb_roots.push(ret);
    roots.push(bb_roots);
    roots
}

pub fn call_printf(egraph: &mut EGraph<Node, TypeInfo>, frame_objs: &mut Vec<&str>) -> Vec<Vec<Id>> {
    let mut roots = vec![];
    let mut bb_roots = vec![];
    let tmp1 = egraph.add(Node::OpAlloca(DType::I32, "%stack.0".to_string()));
    frame_objs.push("%stack.0 4 4");
    let constant0 = egraph.add(Node::OpConstant(DType::I32, "0".to_string()));
    let store = egraph.add(Node::OpStore(DType::I32, [constant0, tmp1]));
    bb_roots.push(store);
    let constant = egraph.add(Node::OpConstant(DType::Array(Box::new(DType::I8), 13), "@.str".to_string()));
    let constant = egraph.add(Node::Mov64ri(":gr64".to_string(), [constant]));
    let arg0 = egraph.add(Node::Copy("$rdi".to_string(), [constant]));
    let constant = egraph.add(Node::OpConstant(DType::I8, "0".to_string()));
    let arg_va = egraph.add(Node::Mov8ri("$al".to_string(), [constant]));
    let printf = egraph.add(Node::OpLabel("@printf".to_string()));
    let tmp2 = egraph.add(Node::OpCall(DType::I32, vec![printf, arg0, arg_va]));
    bb_roots.push(tmp2);
    let constant = egraph.add(Node::OpConstant(DType::I32, "0".to_string()));
    let ret = egraph.add(Node::OpRet(DType::I32, [constant]));
    bb_roots.push(ret);
    roots.push(bb_roots);
    roots
}

pub fn array_reg(egraph: &mut EGraph<Node, TypeInfo>, frame_objs: &mut Vec<&str>) -> Vec<Vec<Id>> {
    let mut roots = vec![];
    let mut bb_roots = vec![];

    let bb_entry = egraph.add(Node::OpLabel("%bb.0".to_string()));
    bb_roots.push(bb_entry);

    let alloca1 = egraph.add(Node::OpAlloca(DType::I32, "%stack.0".to_string()));
    frame_objs.push("%stack.0 4");
    let alloca2 = egraph.add(Node::OpAlloca(DType::Array(Box::new(DType::I32), 10), "%stack.1".to_string()));
    frame_objs.push("%stack.1 40");
    let alloca3 = egraph.add(Node::OpAlloca(DType::I32, "%stack.2".to_string()));
    frame_objs.push("%stack.2 4");

    let constant0 = egraph.add(Node::OpConstant(DType::I32, "0".to_string()));
    let constant0_i64 = egraph.add(Node::OpConstant(DType::I64, "0".to_string()));
    let constant1 = egraph.add(Node::OpConstant(DType::I32, "1".to_string()));
    let constant5 = egraph.add(Node::OpConstant(DType::I32, "5".to_string()));

    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca1]));
    bb_roots.push(store);
    let store = egraph.add(Node::OpStore(DType::I32, [constant1, alloca3]));
    bb_roots.push(store);

    let load4 = egraph.add(Node::OpLoad(DType::I32, [alloca3]));
    let sext5 = egraph.add(Node::OpSext(DType::I32, DType::I64, [load4]));
    let gep6 = egraph.add(Node::OpGetElementPtr(DType::Array(Box::new(DType::I32), 10), vec![alloca2, constant0_i64, sext5]));
    let store = egraph.add(Node::OpStore(DType::I32, [constant5, gep6]));
    bb_roots.push(store);

    let ret = egraph.add(Node::OpRet(DType::I32, [constant0]));
    bb_roots.push(ret);
    roots.push(bb_roots);

    roots
}

pub fn array_imm(egraph: &mut EGraph<Node, TypeInfo>, frame_objs: &mut Vec<&str>) -> Vec<Vec<Id>> {
    let mut roots = vec![];
    let mut bb_roots = vec![];

    let bb_entry = egraph.add(Node::OpLabel("%bb.0".to_string()));
    bb_roots.push(bb_entry);

    let alloca1 = egraph.add(Node::OpAlloca(DType::I32, "%stack.0".to_string()));
    frame_objs.push("%stack.0 4");
    let alloca2 = egraph.add(Node::OpAlloca(DType::Array(Box::new(DType::I32), 10), "%stack.1".to_string()));
    frame_objs.push("%stack.1 40");

    let constant0 = egraph.add(Node::OpConstant(DType::I32, "0".to_string()));
    let constant0_i64 = egraph.add(Node::OpConstant(DType::I64, "0".to_string()));
    let constant1_i64 = egraph.add(Node::OpConstant(DType::I64, "1".to_string()));
    let constant5 = egraph.add(Node::OpConstant(DType::I32, "5".to_string()));

    let store = egraph.add(Node::OpStore(DType::I32, [constant0, alloca1]));
    bb_roots.push(store);

    let gep3 = egraph.add(Node::OpGetElementPtr(DType::Array(Box::new(DType::I32), 10), vec![alloca2, constant0_i64, constant1_i64]));
    let store = egraph.add(Node::OpStore(DType::I32, [constant5, gep3]));
    bb_roots.push(store);

    let ret = egraph.add(Node::OpRet(DType::I32, [constant0]));
    bb_roots.push(ret);
    roots.push(bb_roots);

    roots
}
