use crate::heap;
#[derive(Debug,Clone)]
#[allow(non_camel_case_types)]
pub enum opCode{
    OP_RETURN,
    OP_CONSTANT(usize),
    OP_ADD,
    OP_MULTIPLY,
    OP_DIVIDE,
    OP_NEGATE,
    OP_SUBTRACT,
    OP_NOT,
    OP_EQUAL,
    OP_PRINT,
    OP_NOTEQUAL,
    OP_INITVAR(usize),
    OP_GETVAR(usize),
    OP_SETVAR(usize),
    OP_JUMPIFFALSE(usize),
    OP_JUMP(usize),
    OP_JUMPTOWHILE(usize),
    OP_NOTHING,
}
#[derive(Debug,Clone)]
pub enum Value{
    Integer(i16),
    Bool(bool),
    Obj(heap::Handle),
    Nil
}



pub fn writeChunk(chunk: &mut Vec<opCode>, op: opCode) -> i8{
    chunk.push(op);
    0
}

