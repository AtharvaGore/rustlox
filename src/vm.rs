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
        Err(error)=> println!("Encountered some error during parsing expression {:?}",error)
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
                //vm.ip+=1;
                //println!("found a constant {:?}",vm.chunk[vm.ip]);
                vm.stack.push(vm.value[address].clone());
                println!("stack {:?}",vm);
            }

            chunk::opCode::OP_ADD => {

                match (vm.stack.pop(),vm.stack.pop()){
                    (Some(operand1),Some(operand2)) => {
                        let result = addnumbers(operand1,operand2);
                        vm.stack.push(result);
                        println!("stack {:?}",vm);
                    },

                    _ => ()
                }
            }
            chunk::opCode::OP_SUBTRACT => {

            }
            chunk::opCode::OP_MULTIPLY => {
                
            }
            chunk::opCode::OP_DIVIDE => {
                
            }

            _ => ()
        }
        vm.ip+=1;
    }
    interpretResult::INTERPRET_OK
}   


fn addnumbers(op1: chunk::Value, op2: chunk::Value) -> chunk::Value{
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

fn instantiateVm(chunk: Vec<chunk::opCode>,values: Vec<chunk::Value>) -> vm{
    let a = vm{
        ip: 0,
        chunk: chunk,
        stack: vec![],
        value: values,
    };
    a
}