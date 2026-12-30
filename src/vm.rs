

use std::collections::HashMap;

use crate::chunk;
use crate::scanner;
use crate::heap;
use crate::parser;
#[allow(unused_variables)]
#[allow(non_camel_case_types)]

#[derive(Debug)]
pub struct vm{
    pub ip: usize,
    pub chunk: Vec<chunk::opCode>,
    pub value: Vec<chunk::Value>,
    pub stack: Vec<chunk::Value>,
    pub variable: HashMap<String,chunk::Value>,
    pub heap: heap::Heap
}

impl vm{
    pub fn alloc(&mut self,obj: heap::Object) -> heap::Handle{
        let mut root = vec![];
        for handle in &self.stack{
            match handle{
                chunk::Value::Obj(arg) => {
                    root.push(arg);
                }
                _ => {continue;}
            }
        }
        for handle in &self.value{
            match handle{
                chunk::Value::Obj(arg) => {
                    root.push(arg);
                }
                _ => {continue;}
            }
        }
        for handle in self.variable.values(){
            match handle{
                chunk::Value::Obj(arg) => {
                    root.push(arg);
                }
                _ => {continue;}
            }
        }
        self.heap.marksweep(root);
        self.heap.alloc(obj)
    }
}

#[derive(Debug)]
#[allow(non_camel_case_types)]
pub enum interpretResult{
    INTERPRET_OK,
    INTERPRET_COMPILE_ERROR,
    INTERPRET_RUNTIME_ERROR
}

// pub fn start(code: String) -> (){
//     //let splitcode = code.split(" ").map(|s| s.to_string()).collect();
//     let mut sc = scanner::instantiateScanner(code);
//     let mut tokenlist : Vec<scanner::Token> = vec![];
//     let mut heap = heap::Heap::new();
//     match scanner::scanToken(&mut sc,&mut tokenlist){
//         Err(value) =>{
//             println!("{:?}",value);
//             return;
//         } ,
//         _ => ()
//     }
//     //println!("this is the original list {:?}",sc.code);
//     //println!("this is the token list {:?}",tokenlist);
//     let mut chunkvector : Vec<chunk::opCode> = vec![];
//     let mut valuevector: Vec<chunk::Value> = vec![];
//     let mut variablevector: HashMap<String,chunk::Value> = HashMap::new();
//     match parser::parseStatement(&tokenlist,  0, &mut chunkvector,&mut valuevector,&mut heap, &mut variablevector){
//         Ok(val)=>(),
//         Err(error)=>{
//             println!("Encountered some error during parsing statement: {:?}",error);
//             println!("this is the chunk list {:?}",chunkvector);
//             return;
//         } 
//     }
//     //println!("this is the chunk list {:?}",chunkvector);
//     run(&mut instantiateVm(chunkvector,valuevector,heap,variablevector));
    
    
// }

pub fn run(vm: &mut vm) -> interpretResult{
    while vm.ip<vm.chunk.len().try_into().unwrap(){
        match vm.chunk[vm.ip] {
            chunk::opCode::OP_RETURN => println!("Found a op return"),

            chunk::opCode::OP_CONSTANT(address) => {
                vm.stack.push(vm.value[address].clone());
            }

            chunk::opCode::OP_ADD =>{
                match binary_operation(vm, add){
                    interpretResult::INTERPRET_RUNTIME_ERROR=>return interpretResult::INTERPRET_RUNTIME_ERROR,
                    _ => {}
                }
            }
            chunk::opCode::OP_SUBTRACT =>{
                match binary_operation(vm, subtract){
                    interpretResult::INTERPRET_RUNTIME_ERROR=>return interpretResult::INTERPRET_RUNTIME_ERROR,
                    _ => {}
                }
            }
            chunk::opCode::OP_MULTIPLY =>{
                match binary_operation(vm, multiply){
                    interpretResult::INTERPRET_RUNTIME_ERROR=>return interpretResult::INTERPRET_RUNTIME_ERROR,
                    _ => {}
                }
            }
            chunk::opCode::OP_DIVIDE =>{
                match binary_operation(vm, divide){
                    interpretResult::INTERPRET_RUNTIME_ERROR=>return interpretResult::INTERPRET_RUNTIME_ERROR,
                    _ => {}
                }
            }
            chunk::opCode::OP_EQUAL =>{
                match binary_operation(vm, equal){
                    interpretResult::INTERPRET_RUNTIME_ERROR=>return interpretResult::INTERPRET_RUNTIME_ERROR,
                    _ => {}
                }
            }
            chunk::opCode::OP_NOTEQUAL =>{
                match binary_operation(vm, notequal){
                    interpretResult::INTERPRET_RUNTIME_ERROR=>return interpretResult::INTERPRET_RUNTIME_ERROR,
                    _ => {}
                }
            }
            chunk::opCode::OP_NOT =>{
                match unary_operation(vm, not){
                    interpretResult::INTERPRET_RUNTIME_ERROR=>return interpretResult::INTERPRET_RUNTIME_ERROR,
                    _ => {}
                }
            }
            chunk::opCode::OP_NEGATE =>{
                match unary_operation(vm, negate){
                    interpretResult::INTERPRET_RUNTIME_ERROR=>return interpretResult::INTERPRET_RUNTIME_ERROR,
                    _ => {}
                }
            }
            chunk::opCode::OP_PRINT => {
                match vm.stack.pop(){
                Some(operand1) => {
                    printstatement(operand1,vm);
                },

                _ => ()
                }
            },
            chunk::opCode::OP_INITVAR(reference) => {
                match &vm.value[reference] {
                    chunk::Value::Obj(handle) => {
                        let handlecopy = handle.clone();
                        let Some(varname) = vm.heap.get(handlecopy) else {return interpretResult::INTERPRET_RUNTIME_ERROR;};
                        match (varname,vm.stack.pop()){
                            (heap::Object::string(name),Some(operand)) => {
                                vm.variable.insert(String::from(name),operand);
                            }
                            _ => return interpretResult::INTERPRET_RUNTIME_ERROR
                        }
                    }
                    _ => return interpretResult::INTERPRET_RUNTIME_ERROR
                }
            }
            chunk::opCode::OP_GETVAR(reference) => {
                match &vm.value[reference] {
                    chunk::Value::Obj(handle) => {
                        let handlecopy = handle.clone();
                        let Some(varname) = vm.heap.get(handlecopy) else {return interpretResult::INTERPRET_RUNTIME_ERROR;};
                        match varname{
                            heap::Object::string(name) => {
                                let Some(value) = vm.variable.get(name) else {return interpretResult::INTERPRET_RUNTIME_ERROR};
                                vm.stack.push(value.clone());
                            }


                            _ => return interpretResult::INTERPRET_RUNTIME_ERROR
                        }
                    }


                    _ => return interpretResult::INTERPRET_RUNTIME_ERROR
                }
            }
            chunk::opCode::OP_SETVAR(reference) => {
                match &vm.value[reference] {
                    chunk::Value::Obj(handle) => {
                        let handlecopy = handle.clone();
                        let Some(varname) = vm.heap.get(handlecopy) else {return interpretResult::INTERPRET_RUNTIME_ERROR;};
                        match (varname,vm.stack.pop()){
                            (heap::Object::string(name),Some(operand)) => {
                                if vm.variable.contains_key(name){
                                    vm.variable.insert(String::from(name),operand);
                                }
                                else {
                                    return interpretResult::INTERPRET_RUNTIME_ERROR
                                }
                            }
                            _ => return interpretResult::INTERPRET_RUNTIME_ERROR
                        }
                    }
                    _ => return interpretResult::INTERPRET_RUNTIME_ERROR
                }
            }
            chunk::opCode::OP_JUMP(loc)|chunk::opCode::OP_JUMPTOWHILE(loc) => {
                vm.ip=loc;
            }
            chunk::opCode::OP_JUMPIFFALSE(loc) => {
                match &vm.stack.pop(){
                    Some(cond) => {
                        match cond{
                            chunk::Value::Bool(boolean) =>{
                                if !boolean{
                                    vm.ip=loc;
                                }
                            }
                            _ => return interpretResult::INTERPRET_RUNTIME_ERROR
                        }
                    }
                    _ => return interpretResult::INTERPRET_RUNTIME_ERROR
                }
            }
            chunk::opCode::OP_NOTHING => {}

            _ => ()
        }
        vm.ip+=1;
    }
    //println!("this is the final heap {:?}",vm.heap);
    //println!("this is the variables list {:?}",vm.variable);
    interpretResult::INTERPRET_OK
}   


fn add(op1: chunk::Value, op2: chunk::Value,vm:&mut vm) -> chunk::Value{
    let mut intresult = 0;
    let mut stringresult = String::new();
    let mut flag = false;
    match op1{
        chunk::Value::Integer(operand) => {intresult = intresult+operand;},
        chunk::Value::Obj(handle) => {
            flag = true;
            let obj = vm.heap.get(handle);
            let Some(operand) = obj else {return chunk::Value::Bool(false)};
            match operand{
                heap::Object::string(s)=>{
                    stringresult.push_str(&s);
                }
            }
            
        }
        _ => return chunk::Value::Nil
    }
    match op2{
        chunk::Value::Integer(operand) => {
            if flag{
                return chunk::Value::Nil
            }
            intresult = intresult+operand;
        },
        chunk::Value::Obj(handle) => {
            if !flag{
                return chunk::Value::Nil
            }
            let obj = vm.heap.get(handle);
            let Some(operand) = obj else {return chunk::Value::Bool(false)};
            match operand{
                heap::Object::string(s)=>{
                    stringresult.push_str(&s);
                }
            }
            
        }
        _ => return chunk::Value::Nil
    }
    if flag{
        let handle = vm.alloc(heap::Object::string(stringresult));
        chunk::Value::Obj(handle)
    }
    else{
    chunk::Value::Integer(intresult)
    }
}

fn subtract(op1: chunk::Value, op2: chunk::Value,vm:&mut vm) -> chunk::Value{
    let mut result = 0;
    match op1{
        chunk::Value::Integer(operand) => {result = result+operand;}
        _ => return chunk::Value::Nil
    }
    match op2{
        chunk::Value::Integer(operand) => {result = result-operand;}
        _ => return chunk::Value::Nil
    }
    chunk::Value::Integer(result)
}

fn multiply(op1: chunk::Value, op2: chunk::Value,vm:&mut vm) -> chunk::Value{
    let mut result = 1;
    match op1{
        chunk::Value::Integer(operand) => {result = result*operand;}
        _ => return chunk::Value::Nil
    }
    match op2{
        chunk::Value::Integer(operand) => {result = result*operand;}
        _ => return chunk::Value::Nil
    }
    chunk::Value::Integer(result)
}

fn divide(op1: chunk::Value, op2: chunk::Value,vm:&mut vm) -> chunk::Value{
    let mut result = 0;
    match op1{
        chunk::Value::Integer(operand) => {result = operand;}
        _ => return chunk::Value::Nil
    }
    match op2{
        chunk::Value::Integer(operand) => {
            if operand==0{
                return chunk::Value::Nil
            }
            result = result/operand;}
        _ => return chunk::Value::Nil
    }
    chunk::Value::Integer(result)
}

fn equal(op1: chunk::Value, op2: chunk::Value,vm:&mut vm) -> chunk::Value{
    match (op1,op2){
        (chunk::Value::Bool(arg1),chunk::Value::Bool(arg2)) => {
            chunk::Value::Bool(arg1==arg2)
        },
        (chunk::Value::Integer(arg1),chunk::Value::Integer(arg2)) => {
            chunk::Value::Bool(arg1==arg2)
        }
        (chunk::Value::Obj(arg1),chunk::Value::Obj(arg2)) => {
            let temp = {
                let Some(a) = vm.heap.get(arg1) else {return chunk::Value::Nil};
                match a{
                    heap::Object::string(s1) =>s1.clone()
                }
            };
            let Some(b) = vm.heap.get(arg2) else {return chunk::Value::Nil};
            match b{
                heap::Object::string(s2) => return chunk::Value::Bool(&temp==s2),
                _ => return chunk::Value::Nil
            }
        }
        _ => chunk::Value::Nil
    }
}
fn notequal(op1: chunk::Value, op2: chunk::Value,vm:&mut vm) -> chunk::Value{
    match (op1,op2){
        (chunk::Value::Bool(arg1),chunk::Value::Bool(arg2)) => {
            chunk::Value::Bool(arg1!=arg2)
        },
        (chunk::Value::Integer(arg1),chunk::Value::Integer(arg2)) => {
            chunk::Value::Bool(arg1!=arg2)
        },
        (chunk::Value::Obj(arg1),chunk::Value::Obj(arg2)) => {
            let temp = {
                let Some(a) = vm.heap.get(arg1) else {return chunk::Value::Nil};
                match a{
                    heap::Object::string(s1) =>s1.clone()
                }
            };
            let Some(b) = vm.heap.get(arg2) else {return chunk::Value::Nil};
            match b{
                heap::Object::string(s2) => return chunk::Value::Bool(&temp!=s2),
                _ => return chunk::Value::Nil
            }
        }
        _ => chunk::Value::Nil
    }
}

fn not(op: chunk::Value,vm:&mut vm) -> chunk::Value {
    match op{
        chunk::Value::Bool(val) => chunk::Value::Bool(!val),
        _ => chunk::Value::Nil
    } 
}

fn negate(op: chunk::Value,vm:&mut vm) -> chunk::Value {
    match op{
        chunk::Value::Integer(val) => chunk::Value::Integer(val*-1),
        _ => chunk::Value::Nil
    } 
}

fn printstatement(op: chunk::Value,vm:&mut vm) -> chunk::Value{
    match op{
        chunk::Value::Obj(handle) => {
            let handlecopy = handle.clone();
            let temp = vm.heap.get(handlecopy);
            match temp{
                Some(val)=>{
                    println!("{:?}",val);
                    chunk::Value::Obj(handle)
                }
                None=>chunk::Value::Obj(handle)
            }
        }
        _ =>{
            println!("{:?}",op);
            op
        } 
    }
    
}


fn binary_operation(vm: &mut vm,op: fn(chunk::Value,chunk::Value,&mut vm) -> chunk::Value) -> interpretResult{
        match (vm.stack.pop(),vm.stack.pop()){
        (Some(operand1),Some(operand2)) => {
            let result = op(operand2,operand1,vm);
            match result{
                chunk::Value::Nil => {
                    return interpretResult::INTERPRET_RUNTIME_ERROR
                }
                _ => {
                    vm.stack.push(result);
                    return interpretResult::INTERPRET_OK
                }
            }
        },

        _ => return interpretResult::INTERPRET_RUNTIME_ERROR
    }
}

fn unary_operation(vm: &mut vm,op: fn(chunk::Value,&mut vm) -> chunk::Value) -> interpretResult {
        match vm.stack.pop(){
        Some(operand1) => {
            let result = op(operand1,vm);
            match result{
                chunk::Value::Nil => {
                    return interpretResult::INTERPRET_RUNTIME_ERROR
                }
                _ => {
                    vm.stack.push(result);
                    return interpretResult::INTERPRET_OK
                }
            }
        },

        _ => return interpretResult::INTERPRET_RUNTIME_ERROR
    }
}

pub fn instantiateVm(chunk: Vec<chunk::opCode>,values: Vec<chunk::Value>,heap: heap::Heap,variable: HashMap<String, chunk::Value> ) -> vm{
    let a = vm{
        ip: 0,
        chunk: chunk,
        stack: vec![],
        value: values,
        variable: variable,
        heap: heap
    };
    a
}