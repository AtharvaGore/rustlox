#[derive(Debug)]
pub enum tokenType{
    TOKEN_PLUS,TOKEN_MINUS,TOKEN_SLASH,TOKEN_STAR,TOKEN_ERROR,
    TOKEN_CONSTANT(i8),
}
#[derive(Debug)]
pub struct Token{
    tokentype: tokenType,
    line: i8,
    length: usize,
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
        tokentype: tokentype,
        length: length,
        line: line,
    };
    a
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
    let constant = code[first..*current].parse::<i8>().expect("not a constant");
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