mod chunk;
mod vm;
mod scanner;
mod heap;
mod parser;
use std::io::Write;
use std::fs;
use std::env;

fn repl() -> i8 {
    ;
    loop{
        let mut input = String::new();
            print!("> ");
            std::io::stdout().flush().unwrap(); // print! doesnt show the output unless we hit enter or flush stdout so we do this

            std::io::stdin()
            .read_line(&mut input)
            .expect("failed to read input");

            vm::start(input);
    }

        //println!("You inputted {input}");
        //input="".to_string(); // read_line appends to strings so we need to overwrite it this way1
    
    0
}


fn main(){
    let arguments: Vec<String>= env::args().collect();
    if arguments.len()<=1{
        repl();
    }
    else{
        let filename = &arguments[1];
        match fs::read_to_string(filename){
            Ok(val) => vm::start(String::from(val)),
            Err(error) => println!("{:?}",error)
        }
    }
    
    // let a = vec![chunk::opCode::OP_CONSTANT,chunk::opCode::Integer(1),chunk::opCode::OP_CONSTANT,chunk::opCode::Integer(2),chunk::opCode
    // ::OP_ADD];

    // let mut b = vm::vm{
    //     ip: 0,
    //     chunk: a,
    //     stack: vec![],
    // };

    // let runresult = vm::run(&mut b);
    // println!("result is {:?}",runresult);

}





