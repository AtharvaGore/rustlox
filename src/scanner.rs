use crate::{chunk::{self, opCode::Integer}, scanner::tokenType::TOKEN_ERROR};

#[derive(Debug)]
pub enum tokenType{
    TOKEN_PLUS,TOKEN_MINUS,TOKEN_SLASH,TOKEN_STAR,TOKEN_ERROR,
    TOKEN_CONSTANT(i16)
}
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum Precedence{
    NONE,
    ADD,
    MULTIPLY,
    UNARY
}

impl Precedence{
    fn next(self) -> Self{
        match self{

        Precedence::NONE => Precedence::ADD,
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

pub fn scanToken(scanner: &Scanner, tokenlist: &mut Vec<Token>) -> (){
    let mut current = 0;
    while current<scanner.code.len(){    

        let i = scanner.code.chars().nth(current).unwrap();


        if '0'<=i && i<='9'{
            tokenlist.push(scanConstant(&mut current,&scanner.code));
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
            tokenlist.push(makeToken(tokenType::TOKEN_ERROR,0,scanner.line));
        }
        
    }
    current= current+1;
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

fn prefix_rule(token : &Token,tokenlist : &Vec<Token>,chunk: &mut Vec<chunk::opCode>, mut current: usize) -> Result<usize,Token>{
    match token.tokentype{
        tokenType::TOKEN_CONSTANT(constant)=>{
            chunk.push(chunk::opCode::OP_CONSTANT);
            chunk.push(Integer(constant));
            current+=1;
        },
        tokenType::TOKEN_MINUS =>{
            match parseExpression(tokenlist, Precedence::UNARY, current+1, chunk){
                Ok(val) => current = val,
                Err(val)=> return Err(val)
            }
            //current = parseExpression(tokenlist, Precedence::UNARY, current+1, chunk);
            chunk.push(chunk::opCode::OP_NEGATE)
        }
        _=>()
    }
    return Ok(current);
}

pub fn parseExpression(tokenlist: &Vec<Token>,precedence: Precedence, mut current: usize, chunk: &mut Vec<chunk::opCode>) -> Result<usize,Token>{
    
    
    let currenttoken = &tokenlist[current];
    match prefix_rule(currenttoken, tokenlist, chunk, current){
    Ok(val) => current = val,
    Err(val)=> return Err(val)
}
    //current = prefix_rule(currenttoken, tokenlist, chunk, current);
    if current>=tokenlist.len(){
        return Ok(current);
    }


    let currenttoken = &tokenlist[current];
    while currenttoken.precedence>=precedence && current<tokenlist.len(){
        println!("{:?}",precedence);
        let currenttoken = &tokenlist[current];
    match (*currenttoken).tokentype{
        tokenType::TOKEN_CONSTANT(constant) => {
            return Err(makeToken(TOKEN_ERROR, 1,1))
        },
        tokenType::TOKEN_PLUS =>{
            if precedence<=Precedence::ADD{
                match parseExpression(tokenlist, Precedence::ADD.next(), current+1, chunk){
                    Ok(val) => current = val,
                    Err(val)=> return Err(val)
                }
                //current = parseExpression(tokenlist, Precedence::ADD.next(), current+1, chunk);
                chunk.push(chunk::opCode::OP_ADD);
                
            }
            else{
                return Ok(current);
            }
        }
        tokenType::TOKEN_STAR =>{
            if precedence<=Precedence::MULTIPLY{
                match parseExpression(tokenlist, Precedence::MULTIPLY.next(), current+1, chunk){
                    Ok(val) => current = val,
                    Err(val)=> return Err(val)
                }
                //current = parseExpression(tokenlist, Precedence::MULTIPLY.next(), current+1, chunk);
                chunk.push(chunk::opCode::OP_MULTIPLY);
                
            }
            else{
                return Ok(current);
            }
        }
        tokenType::TOKEN_SLASH => {
            if precedence<=Precedence::MULTIPLY{
                match parseExpression(tokenlist, Precedence::MULTIPLY.next(), current+1, chunk){
                    Ok(val) => current = val,
                    Err(val)=> return Err(val)
                }
                //current = parseExpression(tokenlist, Precedence::MULTIPLY.next(), current+1, chunk);
                chunk.push(chunk::opCode::OP_DIVIDE);
                
            }
            else{
                return Ok(current);
            }
        }

        tokenType::TOKEN_MINUS => {
            if precedence<=Precedence::ADD{
                match parseExpression(tokenlist, Precedence::ADD.next(), current+1, chunk){
                    Ok(val) => current = val,
                    Err(val)=> return Err(val)
                }
                //current = parseExpression(tokenlist, Precedence::ADD.next(), current+1, chunk);
                chunk.push(chunk::opCode::OP_SUBTRACT);
                
            }
            else{
                return Ok(current);
            }
        }
        _ => return Err(makeToken(TOKEN_ERROR, 1, 1)) 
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
    println!("{:?} {:?}",first,*current);
    let constant = code[first..*current].parse::<i16>().expect("not a constant");
    makeToken(tokenType::TOKEN_CONSTANT(constant),(*current-first).try_into().unwrap(),1)
    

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