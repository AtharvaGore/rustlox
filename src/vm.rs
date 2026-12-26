use crate::chunk;
use crate::scanner;
#[allow(unused_variables)]
#[allow(non_camel_case_types)]

#[derive(Debug,Clone)]
pub struct vm{
    pub ip: usize,
    pub chunk: Vec<chunk::opCode>,
    pub value: Vec<chunk::Value>,
    pub stack: Vec<chunk::Value>,
}

#[derive(Debug)]
#[allow(non_camel_case_types)]
pub enum interpretResult{
    INTERPRET_OK,
    INTERPRET_COMPILE_ERROR,
    INTERPRET_RUNTIME_ERROR
}

pub fn start(code: String) -> (){
    //let splitcode = code.split(" ").map(|s| s.to_string()).collect();
    let sc = scanner::instantiateScanner(code);
    let mut tokenlist : Vec<scanner::Token> = vec![];
    match scanner::scanToken(&sc,&mut tokenlist){
        Err(value) =>{
            println!("{:?}",value);
            return;
        } ,
        _ => ()
    }
    println!("this is the original list {:?}",sc.code);
    println!("this is the token list {:?}",tokenlist);
    let mut chunkvector : Vec<chunk::opCode> = vec![];
    let mut valuevector: Vec<chunk::Value> = vec![];
    match scanner::parseExpression(&tokenlist, scanner::Precedence::NONE, 0, &mut chunkvector,&mut valuevector){
        Ok(val)=>(),
        Err(error)=>{
            println!("Encountered some error during parsing expression {:?}",error);
            return;
        } 
    }
    println!("this is the final chunk list {:?}",chunkvector);
    println!("this is the final values list {:?}",valuevector);
    run(&mut instantiateVm(chunkvector,valuevector));
    
}

pub fn run(vm: &mut vm) -> interpretResult{
    while vm.ip<vm.chunk.len().try_into().unwrap(){
        match vm.chunk[vm.ip] {
            chunk::opCode::OP_RETURN => println!("Found a op return"),

            chunk::opCode::OP_CONSTANT(address) => {
                vm.stack.push(vm.value[address].clone());
                println!("stack {:?}",vm);
            }

            chunk::opCode::OP_ADD => binary_operation(vm, add),
            chunk::opCode::OP_SUBTRACT => binary_operation(vm, subtract),
            chunk::opCode::OP_MULTIPLY => binary_operation(vm, multiply),
            chunk::opCode::OP_DIVIDE => binary_operation(vm, divide),
            chunk::opCode::OP_NOT => unary_operation(vm, not),
            chunk::opCode::OP_NEGATE => unary_operation(vm, negate),

            _ => ()
        }
        vm.ip+=1;
    }
    interpretResult::INTERPRET_OK
}   


fn add(op1: chunk::Value, op2: chunk::Value) -> chunk::Value{
    let mut result = 0;
    match op1{
        chunk::Value::Integer(operand) => {result = result+operand;}
        _ => ()
    }
    match op2{
        chunk::Value::Integer(operand) => {result = result+operand;}
        _ => ()
    }
    chunk::Value::Integer(result)
}

fn subtract(op1: chunk::Value, op2: chunk::Value) -> chunk::Value{
    let mut result = 0;
    match op1{
        chunk::Value::Integer(operand) => {result = result+operand;}
        _ => ()
    }
    match op2{
        chunk::Value::Integer(operand) => {result = result-operand;}
        _ => ()
    }
    chunk::Value::Integer(result)
}

fn multiply(op1: chunk::Value, op2: chunk::Value) -> chunk::Value{
    let mut result = 1;
    match op1{
        chunk::Value::Integer(operand) => {result = result*operand;}
        _ => ()
    }
    match op2{
        chunk::Value::Integer(operand) => {result = result*operand;}
        _ => ()
    }
    chunk::Value::Integer(result)
}

fn divide(op1: chunk::Value, op2: chunk::Value) -> chunk::Value{
    let mut result = 0;
    match op1{
        chunk::Value::Integer(operand) => {result = operand;}
        _ => ()
    }
    match op2{
        chunk::Value::Integer(operand) => {result = result/operand;}
        _ => ()
    }
    chunk::Value::Integer(result)
}

fn not(op: chunk::Value) -> chunk::Value {
    match op{
        chunk::Value::Bool(val) => chunk::Value::Bool(!val),
        _ => chunk::Value::Bool(true)
    } 
}

fn negate(op: chunk::Value) -> chunk::Value {
    match op{
        chunk::Value::Integer(val) => chunk::Value::Integer(val*-1),
        _ => chunk::Value::Integer(0)
    } 
}


fn binary_operation(vm: &mut vm,op: fn(chunk::Value,chunk::Value) -> chunk::Value){
        match (vm.stack.pop(),vm.stack.pop()){
        (Some(operand1),Some(operand2)) => {
            let result = op(operand2,operand1);
            vm.stack.push(result);
            println!("stack {:?}",vm);
        },

        _ => ()
    }
}

fn unary_operation(vm: &mut vm,op: fn(chunk::Value) -> chunk::Value) {
        match (vm.stack.pop()){
        (Some(operand1)) => {
            let result = op(operand1);
            vm.stack.push(result);
            println!("stack {:?}",vm);
        },

        _ => ()
    }
}

fn instantiateVm(chunk: Vec<chunk::opCode>,values: Vec<chunk::Value>) -> vm{
    let a = vm{
        ip: 0,
        chunk: chunk,
        stack: vec![],
        value: values,
    };
    a
}