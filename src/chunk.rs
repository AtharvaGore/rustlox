#[derive(Debug,Clone)]
#[allow(non_camel_case_types)]
pub enum opCode{
    OP_RETURN,
    OP_CONSTANT,
    OP_ADD,
    OP_MULTIPLY,
    OP_DIVIDE,
    OP_NEGATE,
    OP_SUBTRACT,
    Integer(i16)
}



pub fn writeChunk(chunk: &mut Vec<opCode>, op: opCode) -> i8{
    chunk.push(op);
    0
}

