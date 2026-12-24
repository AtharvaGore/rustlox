use crate::chunk;
use crate::scanner;
#[allow(unused_variables)]
#[allow(non_camel_case_types)]
pub struct vm{
    pub ip: usize,
    pub chunk: Vec<chunk::opCode>,
    pub stack: Vec<chunk::opCode>,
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
    match scanner::parseExpression(&tokenlist, scanner::Precedence::NONE, 0, &mut chunkvector){
        Ok(val)=>(),
        Err(error)=> println!("Encountered some error during parsing expression {:?}",error)
    }
    println!("this is the final chunk list {:?}",chunkvector);

}

pub fn run(vm: &mut vm) -> interpretResult{
    while vm.ip<vm.chunk.len().try_into().unwrap(){
        match vm.chunk[vm.ip] {
            chunk::opCode::OP_RETURN => println!("Found a op return"),

            chunk::opCode::OP_CONSTANT => {
                vm.ip+=1;
                println!("found a constant {:?}",vm.chunk[vm.ip]);
                vm.stack.push(vm.chunk[vm.ip].clone());
            }

            chunk::opCode::OP_ADD => {

                match (vm.stack.pop(),vm.stack.pop()){
                    (Some(operand1),Some(operand2)) => {
                        let result = addnumbers(operand1,operand2);
                        vm.stack.push(result);
                    },

                    _ => ()
                }
            }

            _ => ()
        }
        vm.ip+=1;
    }
    interpretResult::INTERPRET_OK
}   


fn addnumbers(op1: chunk::opCode, op2: chunk::opCode) -> chunk::opCode{
    let mut result = 0;
    match op1{
        chunk::opCode::Integer(operand) => {result = result+operand;}
        _ => ()
    }
    match op2{
        chunk::opCode::Integer(operand) => {result = result+operand;}
        _ => ()
    }
    chunk::opCode::Integer(result)
}

// fn instantiateVm(chunk: chunk::chunk) -> vm::vm{
//     let mut a = vm::vm{
//         ip: 0,
//         chunk: chunk,
//         stack: vec![],
//     };
//     a
// }