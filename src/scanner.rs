use crate::scanner::tokenType::TOKEN_ERROR;
//use crate::{chunk::{self, opCode::Integer}, scanner::tokenType::{TOKEN_CONSTANT, TOKEN_ERROR, TOKEN_NOT}};
use crate::vm;
use crate::chunk;
use crate::heap;
#[derive(Debug)]
pub enum tokenType{
    TOKEN_PLUS,TOKEN_MINUS,TOKEN_SLASH,TOKEN_STAR,TOKEN_ERROR(String),
    TOKEN_CONSTANT(i16),TOKEN_NOT,TOKEN_EQUAL,TOKEN_EOF,TOKEN_TRUE,TOKEN_FALSE,TOKEN_NOTEQUAL,
    TOKEN_STRING(String),TOKEN_PRINT
}
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum Precedence{
    NONE,
    COMPARISON,
    ADD,
    MULTIPLY,
    UNARY
}

impl Precedence{
    fn next(self) -> Self{
        match self{

        Precedence::NONE => Precedence::COMPARISON,
        Precedence::COMPARISON => Precedence::ADD,
        Precedence::ADD => Precedence::MULTIPLY,
        Precedence::MULTIPLY => Precedence::UNARY,
        Precedence::UNARY => Precedence::UNARY
        }
    }
}

#[derive(Debug)]
pub struct Token{
    tokentype: tokenType,
    line: i8,
    length: usize,
    precedence:  Precedence,
}

pub struct Scanner{
    pub code: String,
    current: usize,
    line: i8,
}


// fn iterateString(code : String) -> (){
//     length = code.len();
//     let mut current = 0;
//     while current<length{
//         match code[current]{
//             '+'
//         }
//     }
// }

pub fn scanToken(scanner: &Scanner, tokenlist: &mut Vec<Token>) -> Result<vm::interpretResult,vm::interpretResult>{
    let mut current = 0;
    loop {    
        if current>=scanner.code.len(){
            tokenlist.push(makeToken(tokenType::TOKEN_EOF, 1, 1));
            break;
        }
        let i = scanner.code.chars().nth(current).unwrap();


        if '0'<=i && i<='9'{
            tokenlist.push(scanConstant(&mut current,&scanner.code));
            continue;
        }
        let newtoken: Token;
        if 'a'<=i && i<='z'{
            
            match trie_scan(&mut current, tokenlist, scanner, ""){
                Ok(val) => {newtoken = val;},
                Err(val)=>return Err(vm::interpretResult::INTERPRET_COMPILE_ERROR),
                
            }
            current+=newtoken.length;
            tokenlist.push(newtoken);
            continue;
        }
        if '"' == i{
            current+=1;
            tokenlist.push(scan_string(&mut current, &scanner.code));
            current+=1;
            continue;
        }
        match i{
        '+' => {
            tokenlist.push(makeToken(tokenType::TOKEN_PLUS,1,scanner.line));
        },

        '-' => {
            tokenlist.push(makeToken(tokenType::TOKEN_MINUS,1,scanner.line))
        },

        '*' => {
            tokenlist.push(makeToken(tokenType::TOKEN_STAR,1,scanner.line));
        },

        '/' => {
            tokenlist.push(makeToken(tokenType::TOKEN_SLASH,1,scanner.line));
        },
        ' ' => {
            current = current+1;
            continue;
        }
        other => {
            tokenlist.push(makeToken(tokenType::TOKEN_ERROR(String::from("Unknown token")),0,scanner.line));
        }
        
    }
    current= current+1;

}
Ok(vm::interpretResult::INTERPRET_OK)
}

fn trie_scan(current: &mut usize,tokenlist: &mut Vec<Token>, scanner: &Scanner,keyword: &str) -> Result<Token,Token>{
    
    match keyword{
    "not" => {
        
        return Ok(makeToken(tokenType::TOKEN_NOT,3,1))
    },
    "true" => {
        return Ok(makeToken(tokenType::TOKEN_TRUE,4,1))
    },
    "false" => {
        return Ok(makeToken(tokenType::TOKEN_FALSE,5,1))
    }
    "equal" => {
        let tok = tokenlist.pop();
        match tok{
            Some(t) => {
                match t.tokentype{
                    tokenType::TOKEN_NOT => return Ok(makeToken(tokenType::TOKEN_NOTEQUAL,5,1)),
                    tokenType::TOKEN_CONSTANT(value) => {
                        tokenlist.push(makeToken(tokenType::TOKEN_CONSTANT(value), t.length, t.line));
                        return Ok(makeToken(tokenType::TOKEN_EQUAL,5,1))
                    }
                    _ => {
                        tokenlist.push(makeToken(t.tokentype, t.length, t.line));
                        return Ok(makeToken(tokenType::TOKEN_EQUAL,5,1))
                    }
                }
                
            } 
            None => return Ok(makeToken(tokenType::TOKEN_EQUAL,5,1))
            
        }
    }
    "print" => {
        return Ok(makeToken(tokenType::TOKEN_PRINT,5,1))
    }
    _=> ()
    }
    let i = scanner.code.chars().nth(*current).unwrap();
    return match i{
        'n' => {
            match keyword{
                "" => trie_scan(&mut( (*current)+1), tokenlist, scanner, "n"),
                "pri" => trie_scan(&mut( (*current)+1), tokenlist, scanner, "prin"),
                _ => return Err(makeToken(tokenType::TOKEN_ERROR(String::from("Unknown token")), 1, 1))
            }
        }, 
        'o' => {
            match keyword{
                "n" => trie_scan(&mut( (*current)+1), tokenlist, scanner,"no"),
                _ => return Err(makeToken(tokenType::TOKEN_ERROR(String::from("Unknown token")), 1, 1))
            }
        }, 
        't' => {
            match keyword{
                "no" => trie_scan(&mut( (*current)+1),tokenlist,scanner,"not"),
                "" => trie_scan(&mut( (*current)+1),tokenlist,scanner,"t"),
                "prin" => trie_scan(&mut( (*current)+1), tokenlist, scanner, "print"),
                _ => return Err(makeToken(tokenType::TOKEN_ERROR(String::from("Unknown token")), 1, 1))
            }
        },
        'r' => {
            match keyword{
                "t" => trie_scan(&mut( (*current)+1),tokenlist,scanner,"tr"),
                "p" => trie_scan(&mut( (*current)+1),tokenlist,scanner,"pr"),
                _ => return Err(makeToken(tokenType::TOKEN_ERROR(String::from("Unknown token")), 1, 1))
            }
        },
        'u'=>{
            match keyword{
                "eq" => trie_scan(&mut( (*current)+1),tokenlist,scanner,"equ"),
                "tr" => trie_scan(&mut( (*current)+1),tokenlist,scanner,"tru"),
                _ => return Err(makeToken(tokenType::TOKEN_ERROR(String::from("Unknown token")), 1, 1))
            }
        },
        'e' => {
            match keyword{
                "" => trie_scan(&mut( (*current)+1),tokenlist,scanner,"e"),
                "tru"=> trie_scan(&mut( (*current)+1),tokenlist,scanner,"true"),
                "fals"=> trie_scan(&mut( (*current)+1),tokenlist,scanner,"false"),
                _ => return Err(makeToken(tokenType::TOKEN_ERROR(String::from("Unknown token")), 1, 1))
            }
        },
        'f' =>{
            match keyword{
                "" => trie_scan(&mut( (*current)+1),tokenlist,scanner,"f"),
                _ => return Err(makeToken(tokenType::TOKEN_ERROR(String::from("Unknown token")), 1, 1))
            }
            },
        'a' =>{
            match keyword{
                "equ" => trie_scan(&mut( (*current)+1),tokenlist,scanner,"equa"),
                "f" => trie_scan(&mut( (*current)+1),tokenlist,scanner,"fa"),
                _ => return Err(makeToken(tokenType::TOKEN_ERROR(String::from("Unknown token")), 1, 1))
            }
            }
        
        'l' =>{
            match keyword{
                "equa" => trie_scan(&mut( (*current)+1),tokenlist,scanner,"equal"),
                "fa" => trie_scan(&mut( (*current)+1),tokenlist,scanner,"fal"),
                _ => return Err(makeToken(tokenType::TOKEN_ERROR(String::from("Unknown token")), 1, 1))
            }
            }
        
        's' =>{
            match keyword{
                "fal" => trie_scan(&mut( (*current)+1),tokenlist,scanner,"fals"),
                _ => return Err(makeToken(tokenType::TOKEN_ERROR(String::from("Unknown token")), 1, 1))
            }
            }
        'q' =>{
            match keyword{
                "e" => trie_scan(&mut( (*current)+1),tokenlist,scanner,"eq"),
                _ => return Err(makeToken(tokenType::TOKEN_ERROR(String::from("Unknown token")), 1, 1))
            }
            }
        'p' =>{
            match keyword{
                "" => trie_scan(&mut( (*current)+1),tokenlist,scanner,"p"),
                _ => return Err(makeToken(tokenType::TOKEN_ERROR(String::from("Unknown token")), 1, 1))
            }
            }
        'i' =>{
            match keyword{
                "pr" => trie_scan(&mut( (*current)+1),tokenlist,scanner,"pri"),
                _ => return Err(makeToken(tokenType::TOKEN_ERROR(String::from("Unknown token")), 1, 1))
            }
            }
        
        _ => return Err(makeToken(tokenType::TOKEN_ERROR(String::from("Unknown token")), 1, 1))
        }
    }

    




fn makeToken(tokentype: tokenType, length: usize,line: i8) -> Token{
    let a = Token{
        precedence : match tokentype{
            tokenType::TOKEN_PLUS => Precedence::ADD,
            tokenType::TOKEN_MINUS => Precedence::ADD,
            tokenType::TOKEN_STAR => Precedence::MULTIPLY,
            tokenType::TOKEN_SLASH => Precedence::MULTIPLY,
            _ => Precedence::NONE
        },
        tokentype: tokentype,
        length: length,
        line: line,

    };
    a
}

fn prefix_rule(token : &Token,
    tokenlist : &Vec<Token>,
    chunk: &mut Vec<chunk::opCode>, 
    values: &mut Vec<chunk::Value>, 
    mut current: usize,
    heap: &mut heap::Heap) -> Result<usize,Token>{
    match token.tokentype{
        tokenType::TOKEN_CONSTANT(constant)=>{
            let reference = values.len();
            chunk.push(chunk::opCode::OP_CONSTANT(reference));
            values.push(chunk::Value::Integer(constant));
            current+=1;
        },
        tokenType::TOKEN_MINUS =>{
            match parseExpression(tokenlist, Precedence::UNARY, current+1, chunk,values,heap){
                Ok(val) => current = val,
                Err(val)=> return Err(val)
            }
            chunk.push(chunk::opCode::OP_NEGATE)
        }
        tokenType::TOKEN_NOT=> {
            match parseExpression(tokenlist,Precedence::UNARY, current+1,chunk,values,heap){
                Ok(val) => current = val,
                Err(val)=> return Err(val)  
            }
            chunk.push(chunk::opCode::OP_NOT);
            
        }
        tokenType::TOKEN_TRUE=>{
            let reference = values.len();
            chunk.push(chunk::opCode::OP_CONSTANT(reference));
            values.push(chunk::Value::Bool(true));
            current+=1;
        },
        tokenType::TOKEN_FALSE=>{
            let reference = values.len();
            chunk.push(chunk::opCode::OP_CONSTANT(reference));
            values.push(chunk::Value::Bool(false));
            current+=1;
        },
        tokenType::TOKEN_STRING(ref s) => {
            //heap alloc (returns index+generation)
            let handle = heap.alloc(heap::Object::string(String::from(s)));
            let reference = values.len();
            chunk.push(chunk::opCode::OP_CONSTANT(reference));
            values.push(chunk::Value::Obj(handle));
            current+=1;
            //store ind+gen in values vec
            //store index of that in opcode.
        },
        _=>()
    }
    return Ok(current);
}

pub fn parseExpression(tokenlist: &Vec<Token>,
    precedence: Precedence,
    mut current: usize, 
    chunk: &mut Vec<chunk::opCode>,
    values: &mut Vec<chunk::Value>,
    heap: &mut heap::Heap) -> Result<usize,Token>{
    
    
    let currenttoken = &tokenlist[current];
    match prefix_rule(currenttoken, tokenlist, chunk,values, current,heap){
    Ok(val) => current = val,
    Err(val)=> return Err(val)
}
    //current = prefix_rule(currenttoken, tokenlist, chunk, current);
    if current>=tokenlist.len(){
        return Ok(current);
    }


    let currenttoken = &tokenlist[current];
    while currenttoken.precedence>=precedence && current<tokenlist.len(){
        
        let currenttoken = &tokenlist[current];
    match (*currenttoken).tokentype{
        tokenType::TOKEN_CONSTANT(constant) => {
            return Err(makeToken(tokenType::TOKEN_ERROR(String::from("constants do not have infix rules")), 1,1))
        },
        tokenType::TOKEN_PLUS =>{
            if precedence<=Precedence::ADD{
                match parseExpression(tokenlist, Precedence::ADD.next(), current+1, chunk,values,heap){
                    Ok(val) => current = val,
                    Err(val)=> return Err(val)
                }
                
                chunk.push(chunk::opCode::OP_ADD);
                
            }
            else{
                return Ok(current);
            }
        }
        tokenType::TOKEN_STAR =>{
            if precedence<=Precedence::MULTIPLY{
                match parseExpression(tokenlist, Precedence::MULTIPLY.next(), current+1, chunk,values,heap){
                    Ok(val) => current = val,
                    Err(val)=> return Err(val)
                }
                
                chunk.push(chunk::opCode::OP_MULTIPLY);
                
            }
            else{
                return Ok(current);
            }
        }
        tokenType::TOKEN_SLASH => {
            if precedence<=Precedence::MULTIPLY{
                match parseExpression(tokenlist, Precedence::MULTIPLY.next(), current+1, chunk,values,heap){
                    Ok(val) => current = val,
                    Err(val)=> return Err(val)
                }
                
                chunk.push(chunk::opCode::OP_DIVIDE);
                
            }
            else{
                return Ok(current);
            }
        }

        tokenType::TOKEN_MINUS => {
            if precedence<=Precedence::ADD{
                match parseExpression(tokenlist, Precedence::ADD.next(), current+1, chunk,values,heap){
                    Ok(val) => current = val,
                    Err(val)=> return Err(val)
                }
                
                chunk.push(chunk::opCode::OP_SUBTRACT);
                
            }
            else{
                return Ok(current);
            }
        }
        tokenType::TOKEN_EQUAL => {
            if precedence<=Precedence::COMPARISON{
                match parseExpression(tokenlist, Precedence::COMPARISON.next(), current+1, chunk,values,heap){
                    Ok(val) => current = val,
                    Err(val)=> return Err(val)
                }
                
                chunk.push(chunk::opCode::OP_EQUAL);
                
            }
            else{
                return Ok(current);
            }
        }
        tokenType::TOKEN_NOTEQUAL => {
            if precedence<=Precedence::COMPARISON{
                match parseExpression(tokenlist, Precedence::COMPARISON.next(), current+1, chunk,values,heap){
                    Ok(val) => current = val,
                    Err(val)=> return Err(val)
                }
                
                chunk.push(chunk::opCode::OP_NOTEQUAL);
                
            }
            else{
                return Ok(current);
            }
        }
        tokenType::TOKEN_EOF => return Ok(current),
        _ => return Err(makeToken(tokenType::TOKEN_ERROR(String::from("unhandled token")), 1, 1)) 
    }
}
Ok(current)
}

fn scanConstant(current: &mut usize,code:&str) -> Token{
    let mut first = *current;
    let mut i = code.chars().nth(*current).unwrap();
    while *current<code.len() && (i<='9' && i>='0'){
        
        *current+=1;
        if *current<code.len()
        {i = code.chars().nth(*current).unwrap();}
    }
    first = first.try_into().unwrap();
    
    let constant = code[first..*current].parse::<i16>().expect("not a constant");
    makeToken(tokenType::TOKEN_CONSTANT(constant),(*current-first).try_into().unwrap(),1)
    

}

fn scan_string(current: &mut usize,code:&str) -> Token{
    let mut i = code.chars().nth(*current).unwrap();
    let mut result = String::from("");
    while *current<code.len() && i!='"'{
        *current+=1;
        result.push(i);
        i = code.chars().nth(*current).unwrap();
}
let length = result.len();
makeToken(tokenType::TOKEN_STRING(result),length,1)
}


pub fn instantiateScanner(code: String) -> Scanner{
    let mut a = Scanner{
        code: code,
        current: 0,
        line: 1,
    };
    a.code = a.code.trim().to_string();
    a
}