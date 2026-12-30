use std::collections::HashMap;

use crate::chunk;
use crate::heap;
use crate::scanner;
use crate::scanner::Token;
use crate::scanner::Precedence;
use crate::scanner::tokenType;
use crate::scanner::makeToken;
use crate::scanner::tokenType::TOKEN_ERROR;
use crate::scanner::tokenType::TOKEN_VARIABLENAME;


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
        tokenType::TOKEN_VARIABLENAME(ref name) => {
            let handle = heap.alloc(heap::Object::string(String::from(name)));
            let reference = values.len();
            chunk.push(chunk::opCode::OP_GETVAR(reference));
            values.push(chunk::Value::Obj(handle));
            current+=1;
        },
        _=>return Err(makeToken(tokenType::TOKEN_ERROR(String::from("no prefix rule found")), 1,token.line))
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
    match &(*currenttoken).tokentype{
        tokenType::TOKEN_CONSTANT(constant) => {
            return Err(makeToken(tokenType::TOKEN_ERROR(String::from("constants do not have infix rules")), 1,currenttoken.line))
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
        tokenType::TOKEN_EOF|tokenType::TOKEN_EXPEND|tokenType::TOKEN_DO => return Ok(current),
        other =>{
            let errormessage = format!("unhandled token: {:?}",other);
            return Err(makeToken(tokenType::TOKEN_ERROR(errormessage), 1, currenttoken.line)) 
        } 
    }
}
Ok(current)
}


pub fn parseStatement(tokenlist: &Vec<Token>,
        mut current: usize,
        chunk: &mut Vec<chunk::opCode>, 
        values: &mut Vec<chunk::Value>,
        heap: &mut heap::Heap,
        variable: &mut HashMap<String,chunk::Value>) -> Result<usize,Token>{

    
    while current<tokenlist.len(){
        let currenttoken = &tokenlist[current];
        match &currenttoken.tokentype{
            scanner::tokenType::TOKEN_PRINT => {
                match parseExpression(tokenlist, Precedence::NONE, current+1, chunk, values, heap){
                    Ok(val) => current = val,
                    Err(val) => return Err(val)
                }
                chunk.push(chunk::opCode::OP_PRINT);
            },
            scanner::tokenType::TOKEN_VARIABLE => {
                current+=1;
                let currenttoken = &tokenlist[current];
                match &currenttoken.tokentype{
                    TOKEN_VARIABLENAME(name) => {
                        let handle = heap.alloc(heap::Object::string(String::from(name)));
                        let reference = values.len();
                        values.push(chunk::Value::Obj(handle));
                        current+=1;
                        let currenttoken = &tokenlist[current];
                        match currenttoken.tokentype{
                            scanner::tokenType::TOKEN_ASSIGNMENT => {
                                match parseExpression(tokenlist, Precedence::NONE, current+1, chunk, values, heap){
                                    Ok(val) => current = val,
                                    Err(val) => return Err(val)
                                }
                            }
                            _ => return Err(makeToken(TOKEN_ERROR(String::from("no initial value given")), 1, currenttoken.line))
                        }
                        chunk.push(chunk::opCode::OP_INITVAR(reference));

                    }
                    _ => return Err(makeToken(TOKEN_ERROR(String::from("unknown statement token")), 1, currenttoken.line))
                }
            }
            scanner::tokenType::TOKEN_VARIABLENAME(name) => {
                let handle = heap.alloc(heap::Object::string(String::from(name)));
                let reference = values.len();
                values.push(chunk::Value::Obj(handle));
                current+=1;
                let currenttoken = &tokenlist[current];
                match currenttoken.tokentype{
                    scanner::tokenType::TOKEN_ASSIGNMENT => {
                        match parseExpression(tokenlist, Precedence::NONE, current+1, chunk, values, heap){
                            Ok(val) => current = val,
                            Err(val) => return Err(val)
                        }
                    }
                    _ => return Err(makeToken(TOKEN_ERROR(String::from("no value found to reassign")), 1, currenttoken.line))
                }
                chunk.push(chunk::opCode::OP_SETVAR(reference));

            }
            scanner::tokenType::TOKEN_IF => {
                match parseExpression(tokenlist, Precedence::NONE, current+1, chunk, values, heap){
                    Ok(val) => current = val,
                    Err(val) => return Err(val)
                }
                match &tokenlist[current].tokentype{
                    scanner::tokenType::TOKEN_DO=>{}
                    _=> return Err(makeToken(TOKEN_ERROR(String::from("no do keyword found")), 1, currenttoken.line))
                }
                let condloc = chunk.len();
                chunk.push(chunk::opCode::OP_JUMPIFFALSE(current.clone()));
                match parseStatement(tokenlist, current+1, chunk, values, heap,variable){
                    Ok(val) => current = val,
                    Err(val) => return Err(val)
                }
                
                if current>=tokenlist.len(){
                    return Err(makeToken(TOKEN_ERROR(String::from("no end keyword found")), 1, currenttoken.line))
                }
                match &tokenlist[current].tokentype{
                    scanner::tokenType::TOKEN_END=>{}
                    _=> return Err(makeToken(TOKEN_ERROR(String::from("no end keyword found")), 1, currenttoken.line))
                }

                chunk[condloc] = chunk::opCode::OP_JUMPIFFALSE(chunk.len());
                chunk.push(chunk::opCode::OP_JUMP(chunk.len()));
            }
            scanner::tokenType::TOKEN_ELSE => {
                let condloc = chunk.len()-1;
                let previouschunk = &chunk[chunk.len()-1];
                
                match previouschunk{
                    chunk::opCode::OP_JUMP(cons) => {
                        chunk.push(chunk::opCode::OP_NOTHING); // needed so that extra "end" can be detected
                        let nexttoken = &tokenlist[current+1];
                        match nexttoken.tokentype{
                            scanner::tokenType::TOKEN_DO => {
                                match parseStatement(tokenlist, current+2, chunk, values, heap,variable){
                                    Ok(val) => current = val,
                                    Err(val) => return Err(val)
                                }
                                if current>=tokenlist.len(){
                                    return Err(makeToken(TOKEN_ERROR(String::from("no end keyword found")), 1, currenttoken.line))
                                }
                                match &tokenlist[current].tokentype{
                                    scanner::tokenType::TOKEN_END=>{}
                                    _=> return Err(makeToken(TOKEN_ERROR(String::from("no end keyword found")), 1, currenttoken.line))
                                }
                                chunk[condloc] = chunk::opCode::OP_JUMP(chunk.len()-1);
                            }
                            _ => {return Err(makeToken(TOKEN_ERROR(String::from("missing keyword DO")), 1, currenttoken.line))}
                        }
                    }
                    _ => {return Err(makeToken(TOKEN_ERROR(String::from("found else without preceding if")), 1, currenttoken.line))}
                }
            }
            scanner::tokenType::TOKEN_WHILE => {
                let beforecond = chunk.len()-1;
                
                match parseExpression(tokenlist, Precedence::NONE, current+1, chunk, values, heap){
                    Ok(val) => current = val,
                    Err(val) => return Err(val)
                }
                if beforecond == chunk.len()-1{
                    return Err(makeToken(TOKEN_ERROR(String::from("no condition found in while statement")), 1, currenttoken.line))
                }
                match &tokenlist[current].tokentype{
                    scanner::tokenType::TOKEN_DO=>{}
                    _=> return Err(makeToken(TOKEN_ERROR(String::from("no do keyword found")), 1, currenttoken.line))
                }
                let condloc = chunk.len();
                chunk.push(chunk::opCode::OP_JUMPIFFALSE(current.clone()));
                match parseStatement(tokenlist, current+1, chunk, values, heap,variable){
                    Ok(val) => current = val,
                    Err(val) => return Err(val)
                }
                if current>=tokenlist.len(){
                    return Err(makeToken(TOKEN_ERROR(String::from("no end keyword found")), 1, currenttoken.line))
                }
                match &tokenlist[current].tokentype{
                    scanner::tokenType::TOKEN_END=>{}
                    _=> return Err(makeToken(TOKEN_ERROR(String::from("no end keyword found")), 1, currenttoken.line))
                }
                chunk[condloc] = chunk::opCode::OP_JUMPIFFALSE(chunk.len());
                chunk.push(chunk::opCode::OP_JUMPTOWHILE(beforecond));
            }
            scanner::tokenType::TOKEN_END => {
                match &chunk[chunk.len()-1]{
                    chunk::opCode::OP_JUMP(j)|chunk::opCode::OP_JUMPTOWHILE(j)=> {
                        return Err(makeToken(TOKEN_ERROR(String::from("what does this end exactly?")), 1, currenttoken.line))
                    }
                    _ => return Ok(current)
                }
                }
                
            
            scanner::tokenType::TOKEN_EOF => {
                return Ok(current)
            }
            scanner::tokenType::TOKEN_EXPEND => {}
            _ => return Err(makeToken(TOKEN_ERROR(String::from("unknown statement token")), 1, currenttoken.line))
        }
        current+=1;
    }
    Ok(current)
}
