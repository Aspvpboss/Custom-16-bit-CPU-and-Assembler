use core::fmt;
use std::rc::Rc;
use asm_core::error::*;


#[derive(Debug)]
pub enum Directives {
    GLOBAL,
}

#[derive(Debug)]
pub enum TokenType {
    DIR(Directives),
    UNKNOWN(String),
}

pub struct Token {
    kind: TokenType,    
    location: SrcLocation,
}


impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} - {:?}", self.location, self.kind)
    }
}


pub fn lex_token(token: &str, line: usize, name: Rc<str>) -> Token {

    
    Token { kind: TokenType::UNKNOWN(token.to_string()), location: SrcLocation { src_file: name, row: line } }
}