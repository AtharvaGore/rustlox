pub mod chunk;
pub mod vm;
pub mod scanner;
pub mod heap;
pub mod parser;

use std::collections::HashMap;

pub fn start(code: String) -> (){
    //let splitcode = code.split(" ").map(|s| s.to_string()).collect();
    let mut sc = scanner::instantiateScanner(code);
    let mut tokenlist : Vec<scanner::Token> = vec![];
    let mut heap = heap::Heap::new();
    match scanner::scanToken(&mut sc,&mut tokenlist){
        Err(value) =>{
            println!("{:?}",value);
            return;
        } ,
        _ => ()
    }
    //println!("this is the original list {:?}",sc.code);
    //println!("this is the token list {:?}",tokenlist);
    let mut chunkvector : Vec<chunk::opCode> = vec![chunk::opCode::OP_NOTHING];
    let mut valuevector: Vec<chunk::Value> = vec![];
    let mut variablevector: HashMap<String,chunk::Value> = HashMap::new();
    match parser::parseStatement(&tokenlist,  0, &mut chunkvector,&mut valuevector,&mut heap, &mut variablevector){
        Ok(val)=>(),
        Err(error)=>{
            println!("Encountered some error during parsing statement: {:?}",error);
            println!("this is the chunk list {:?}",chunkvector);
            return;
        } 
    }
    //println!("this is the chunk list {:?}",chunkvector);
    vm::run(&mut vm::instantiateVm(chunkvector,valuevector,heap,variablevector));
    
    
}