//use crate::{chunk::{self, opCode::Integer}, scanner::tokenType::{TOKEN_CONSTANT, TOKEN_ERROR, TOKEN_NOT}};
use crate::vm;
#[derive(Debug)]
pub enum tokenType{
    TOKEN_PLUS,TOKEN_MINUS,TOKEN_SLASH,TOKEN_STAR,TOKEN_ERROR(String),
    TOKEN_CONSTANT(i16),TOKEN_NOT,TOKEN_EQUAL,TOKEN_EOF,TOKEN_TRUE,TOKEN_FALSE,TOKEN_NOTEQUAL,
    TOKEN_STRING(String),TOKEN_PRINT,TOKEN_EXPEND,TOKEN_VARIABLE,TOKEN_VARIABLENAME(String),TOKEN_ASSIGNMENT,TOKEN_IF,
    TOKEN_DO,TOKEN_END,TOKEN_ELSE,TOKEN_WHILE,
}
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum Precedence{
    NONE,
    ASSIGNMENT,
    COMPARISON,
    ADD,
    MULTIPLY,
    UNARY
}

impl Precedence{
    pub fn next(self) -> Self{
        match self{

        Precedence::NONE => Precedence::ASSIGNMENT,
        Precedence::ASSIGNMENT => Precedence::COMPARISON,
        Precedence::COMPARISON => Precedence::ADD,
        Precedence::ADD => Precedence::MULTIPLY,
        Precedence::MULTIPLY => Precedence::UNARY,
        Precedence::UNARY => Precedence::UNARY
        }
    }
}

#[derive(Debug)]
pub struct Token{
    pub tokentype: tokenType,
    pub line: u8,
    length: usize,
    pub precedence:  Precedence,
}

pub struct Scanner{
    pub code: String,
    current: usize,
    line: u8,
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

pub fn scanToken(scanner: &mut Scanner, tokenlist: &mut Vec<Token>) -> Result<vm::interpretResult,vm::interpretResult>{
    let mut current = 0;
    
    loop {    
        // println!("{:?}",tokenlist);
        if current>=scanner.code.len(){
            tokenlist.push(makeToken(tokenType::TOKEN_EOF, 1, scanner.line));
            break;
        }
        let i = scanner.code.chars().nth(current).unwrap();


        if '0'<=i && i<='9'{
            tokenlist.push(scanConstant(&mut current,&scanner.code,scanner.line));
            continue;
        }
        let newtoken: Token;
        if 'a'<=i && i<='z'{
            newtoken = scan_word(&mut current, &scanner.code,tokenlist,scanner.line);
            tokenlist.push(newtoken);
            continue;
        }
        if '"' == i{
            current+=1;
            tokenlist.push(scan_string(&mut current, &scanner.code,scanner.line));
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
        },
        '=' => {
            tokenlist.push(makeToken(tokenType::TOKEN_ASSIGNMENT,1,scanner.line));
        }
        '\n' => {
            tokenlist.push(makeToken(tokenType::TOKEN_EXPEND,1,scanner.line));
            scanner.line+=1;
        },
        other => {
            tokenlist.push(makeToken(tokenType::TOKEN_ERROR(String::from("Unknown token")),0,scanner.line));
        }
        
    }
    current= current+1;

}
Ok(vm::interpretResult::INTERPRET_OK)
}

pub fn makeToken(tokentype: tokenType, length: usize,line: u8) -> Token{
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

fn scanConstant(current: &mut usize,code:&str,line: u8) -> Token{
    let mut first = *current;
    let mut i = code.chars().nth(*current).unwrap();
    while *current<code.len() && (i<='9' && i>='0'){
        
        *current+=1;
        if *current<code.len()
        {i = code.chars().nth(*current).unwrap();}
    }
    first = first.try_into().unwrap();
    
    let Ok(constant) = code[first..*current].parse::<i16>() else {return makeToken(tokenType::TOKEN_ERROR(String::from("int overflow: max size is 16bits")), 1,line)};
    makeToken(tokenType::TOKEN_CONSTANT(constant),(*current-first).try_into().unwrap(),line)
    

}

fn scan_string(current: &mut usize,code:&str,line: u8) -> Token{
    if *current>=code.len(){
        return makeToken(tokenType::TOKEN_ERROR(String::from("unterminated string")),1,line);
    }
    let mut i = code.chars().nth(*current).unwrap();
    let mut result = String::from("");
    while *current<code.len() && i!='"'{
        *current+=1;
        result.push(i);
        if *current>=code.len(){
            return makeToken(tokenType::TOKEN_ERROR(String::from("unterminated string")),1,line);
        }
        i = code.chars().nth(*current).unwrap();
}
let length = result.len();
makeToken(tokenType::TOKEN_STRING(result),length,line)
}

fn scan_word(current: &mut usize,code:&str,tokenlist: &mut Vec<Token>,line:u8) -> Token{
    let mut result = String::from("");
    loop{
        let i = code.chars().nth(*current).unwrap();
        if i<'a' || i>'z'{
            break;
        }
        result.push(i);
        *current+=1;
        if *current>=code.len(){
            break;
        }
        //println!("{}.{}",result,current);
}

match result.as_str(){
    "not" => return makeToken(tokenType::TOKEN_NOT,3,line),
    "store" => return makeToken(tokenType::TOKEN_VARIABLE,5,line),
    "true" => return makeToken(tokenType::TOKEN_TRUE,4,line),
    "false" => return makeToken(tokenType::TOKEN_FALSE,5,line),
    "print" => return makeToken(tokenType::TOKEN_PRINT,5,line),
    "if" => return makeToken(tokenType::TOKEN_IF,2,line),
    "else" => return makeToken(tokenType::TOKEN_ELSE,4,line),
    "do" => return makeToken(tokenType::TOKEN_DO,2,line),
    "end" => return makeToken(tokenType::TOKEN_END,3,line),
    "while" => return makeToken(tokenType::TOKEN_WHILE,5,line),
    "equal" =>{
        let tok = tokenlist.pop();
        match tok{
            Some(t) => {
                match t.tokentype{
                    tokenType::TOKEN_NOT => return makeToken(tokenType::TOKEN_NOTEQUAL,5,line),
                    tokenType::TOKEN_CONSTANT(value) => {
                        tokenlist.push(makeToken(tokenType::TOKEN_CONSTANT(value), t.length, t.line));
                        return makeToken(tokenType::TOKEN_EQUAL,5,line)
                    }
                    _ => {
                        tokenlist.push(makeToken(t.tokentype, t.length, t.line));
                        return makeToken(tokenType::TOKEN_EQUAL,5,line)
                    }
                }
                
            } 
            None => return makeToken(tokenType::TOKEN_EQUAL,5,line)
            
        }
    }
    other => return makeToken(tokenType::TOKEN_VARIABLENAME(String::from(other)),result.len(),line),
}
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