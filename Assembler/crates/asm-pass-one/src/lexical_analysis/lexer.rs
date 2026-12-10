use core::fmt;
use std::rc::Rc;
use asm_core::error::*;


#[derive(Debug, PartialEq)]
pub enum Directives {
    PUBLIC,
    BYTE,
    WORD,
    FLOAT,
    ASCII,
    AT,
}

#[derive(Debug, PartialEq)]
pub enum Instructions {
    // Memory
    LOADI,
    LOAD,
    STR,
    PUSH,
    POP,
    MOV,

    // Control Flow
    SYSCALL,
    JMP,
    JMPIF,
    CAL,
    CALIF,
    RET,

    // ALU
    ADD,
    SUB,
    MUL,
    DIV,
    MOD,
    CMP,
    AND,
    NOR,
    XOR,
    ARS,
    LRS,
    LLS,

    // Float
    FADD,
    FSUB,
    FMUL,
    FDIV,
    FSQRT,
    FCMP,
    FINT,
    IFLO,
}

#[derive(Debug, PartialEq)]
pub enum Registers {
    // General Purpose / ALU
    R0,
    R1,
    R2,
    R3,
    R4,
    R5,
    R6,
    R7,
    R8,
    SP,
    FP,
    PC,

    // Floating Point
    F0,
    F1,
    F2,
    F3,
    F4,
    F5,
    F6,
    F7,
    F8,
}

#[derive(Debug, PartialEq)]
pub enum Identifiers {
    LABEL(String),
}

#[derive(Debug, PartialEq)]
pub enum Delimiters {
    LBRACE,
    RBRACE,
    LBRACKET,
    RBRACKET,
    SEMICOLON,
    COLON,
}


#[derive(Debug, PartialEq)]
pub enum Immediates {
    INTEGER(i32),
    FLOAT(f32),
    STRING(String),
}

#[derive(Debug, PartialEq)]
pub enum TokenType {
    DIR(Directives),
    IDEN(Identifiers),
    INST(Instructions),
    REG(Registers),
    IMMED(Immediates),
    DELIM(Delimiters),
    UNKNOWN(String),
}


pub struct Token {
    pub kind: TokenType,    
    pub location: SrcLocation,
}


impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} - {:?}", self.location, self.kind)
    }
}


fn lex_directives(token: &str) -> Option<TokenType> {
    match token {
        ".public" => {Some(TokenType::DIR(Directives::PUBLIC))},
        ".byte" => {Some(TokenType::DIR(Directives::BYTE))},
        ".word" => {Some(TokenType::DIR(Directives::WORD))},
        ".float" => {Some(TokenType::DIR(Directives::FLOAT))},
        ".ascii" => {Some(TokenType::DIR(Directives::ASCII))},
        ".at" => {Some(TokenType::DIR(Directives::AT))},

        _ => {None}
    }
}

fn lex_instructions(token: &str) -> Option<TokenType> {
    match token {
        // Memory
        "loadi" => {Some(TokenType::INST(Instructions::LOADI))},
        "load" => {Some(TokenType::INST(Instructions::LOAD))},
        "str" => {Some(TokenType::INST(Instructions::STR))},
        "push" => {Some(TokenType::INST(Instructions::PUSH))},
        "pop" => {Some(TokenType::INST(Instructions::POP))},
        "mov" => {Some(TokenType::INST(Instructions::MOV))},

        // Control flow
        "syscall" => {Some(TokenType::INST(Instructions::SYSCALL))},
        "jmp" => {Some(TokenType::INST(Instructions::JMP))},
        "jmpif" => {Some(TokenType::INST(Instructions::JMPIF))},
        "cal" => {Some(TokenType::INST(Instructions::CAL))},
        "calif" => {Some(TokenType::INST(Instructions::CALIF))},
        "ret" => {Some(TokenType::INST(Instructions::RET))},

        // ALU
        "add" => {Some(TokenType::INST(Instructions::ADD))},
        "sub" => {Some(TokenType::INST(Instructions::SUB))},
        "mul" => {Some(TokenType::INST(Instructions::MUL))},
        "div" => {Some(TokenType::INST(Instructions::DIV))},
        "mod" => {Some(TokenType::INST(Instructions::MOD))},
        "cmp" => {Some(TokenType::INST(Instructions::CMP))},
        "and" => {Some(TokenType::INST(Instructions::AND))},
        "nor" => {Some(TokenType::INST(Instructions::NOR))},
        "xor" => {Some(TokenType::INST(Instructions::XOR))},
        "ars" => {Some(TokenType::INST(Instructions::ARS))},
        "lrs" => {Some(TokenType::INST(Instructions::LRS))},
        "lls" => {Some(TokenType::INST(Instructions::LLS))},

        // Float
        "fadd" => {Some(TokenType::INST(Instructions::FADD))},
        "fsub" => {Some(TokenType::INST(Instructions::FSUB))},
        "fmul" => {Some(TokenType::INST(Instructions::FMUL))},
        "fdiv" => {Some(TokenType::INST(Instructions::FDIV))},
        "fsqrt" => {Some(TokenType::INST(Instructions::FSQRT))},
        "fcmp" => {Some(TokenType::INST(Instructions::FCMP))},
        "fint" => {Some(TokenType::INST(Instructions::FINT))},
        "iflo" => {Some(TokenType::INST(Instructions::IFLO))},

        _ => {None}
    }
}

fn lex_registers(token: &str) -> Option<TokenType> {
    match token {
        "r0" => {Some(TokenType::REG(Registers::R0))},
        "r1" => {Some(TokenType::REG(Registers::R1))},
        "r2" => {Some(TokenType::REG(Registers::R2))},
        "r3" => {Some(TokenType::REG(Registers::R3))},
        "r4" => {Some(TokenType::REG(Registers::R4))},
        "r5" => {Some(TokenType::REG(Registers::R5))},
        "r6" => {Some(TokenType::REG(Registers::R6))},
        "r7" => {Some(TokenType::REG(Registers::R7))},
        "r8" => {Some(TokenType::REG(Registers::R8))},
        "sp" => {Some(TokenType::REG(Registers::SP))},
        "fp" => {Some(TokenType::REG(Registers::FP))},
        "pc" => {Some(TokenType::REG(Registers::PC))},

        "f0" => {Some(TokenType::REG(Registers::F0))},
        "f1" => {Some(TokenType::REG(Registers::F1))},
        "f2" => {Some(TokenType::REG(Registers::F2))},
        "f3" => {Some(TokenType::REG(Registers::F3))},
        "f4" => {Some(TokenType::REG(Registers::F4))},
        "f5" => {Some(TokenType::REG(Registers::F5))},
        "f6" => {Some(TokenType::REG(Registers::F6))},
        "f7" => {Some(TokenType::REG(Registers::F7))},
        "f8" => {Some(TokenType::REG(Registers::F8))},

        _ => {None}
    }
}

fn lex_delimiters(token: &str) -> Option<TokenType> {
    match token {
        "{" => {Some(TokenType::DELIM(Delimiters::LBRACE))},
        "}" => {Some(TokenType::DELIM(Delimiters::RBRACE))},
        "[" => {Some(TokenType::DELIM(Delimiters::LBRACKET))},
        "]" => {Some(TokenType::DELIM(Delimiters::RBRACKET))},
        ";" => {Some(TokenType::DELIM(Delimiters::SEMICOLON))},
        ":" => {Some(TokenType::DELIM(Delimiters::COLON))},

        _ => {None}
    }
}

fn lex_number_immediates(token_str: &str) -> Option<TokenType> {
    let rest = token_str.strip_prefix('#')?;

    let (rest, negative) = match rest.strip_prefix('-') {
        Some(r) => (r, true),
        None => (rest, false),
    };

    // Floats: only plain decimal, no hex/bin float syntax.
    if rest.contains('.') {
        let value: f32 = rest.parse().ok()?;
        let value = if negative { -value } else { value };
        return Some(TokenType::IMMED(Immediates::FLOAT(value)));
    }

    let value: i32 = if let Some(hex) = rest.strip_prefix("0x").or_else(|| rest.strip_prefix("0X")) {
        i32::from_str_radix(hex, 16).ok()?
    } else if let Some(bin) = rest.strip_prefix("0b").or_else(|| rest.strip_prefix("0B")) {
        i32::from_str_radix(bin, 2).ok()?
    } else {
        rest.parse::<i32>().ok()?
    };

    let value = if negative { -value } else { value };
    Some(TokenType::IMMED(Immediates::INTEGER(value)))
}


fn lex_string_immediate(token_str: &str) -> Option<TokenType> {

    
    let mut first_char = true;
    let mut prev_char = ' ';
    let mut string_lit = String::new();
    let mut chars = token_str.chars();
    while let Some(ch) = chars.next() {

        if first_char && ch != '\"' {
            return None;
        } else {first_char = false}

        if ch == '\\' {
            match chars.next() {
                Some('n') => string_lit.push('\n'),
                Some('t') => string_lit.push('\t'),
                Some('\\') => string_lit.push('\\'),
                Some('"') => string_lit.push('"'),
                Some(other) => {
                    string_lit.push('\\');
                    string_lit.push(other);
                }
                None => string_lit.push('\\'),
            }
        } else {
            string_lit.push(ch);
        }

        prev_char = ch;
    }

    if prev_char != '\"'{
        return None;
    }
    Some(TokenType::IMMED(Immediates::STRING(string_lit)))
}

// returns true on label, false on non-label
fn lex_label(token: &str, prev_token: &mut Token) -> bool {
    if token == ":" {
        if let TokenType::UNKNOWN(ref mut value) = prev_token.kind {
            let label_str = std::mem::take(value);
            prev_token.kind = TokenType::IDEN(Identifiers::LABEL(label_str));
            return true;
        }
        return false
    }
    false
}


pub fn lex_token(token: &str, prev_token: &mut Token, line: u32, name: Rc<str>) -> Option<Token> {

    if lex_label(token, prev_token) {
        return None
    }

    let kind = lex_directives(token)
        .or_else(|| lex_instructions(token))
        .or_else(|| lex_registers(token))
        .or_else(|| lex_delimiters(token))
        .or_else(|| lex_number_immediates(token))
        .or_else(|| lex_string_immediate(token))
        .unwrap_or_else(|| TokenType::UNKNOWN(token.to_string()));

    Some(Token { kind, location: SrcLocation { src_file: name, row: line } })
}
