extern crate bigdecimal;
extern crate num_bigint;

use bigdecimal::BigDecimal;
use num_bigint::BigUint;
use crate::common::Location;
use crate::common::Extent;
// use std::collections::HashSet;

#[derive(Debug)]
pub struct Buffer(String);

impl Buffer {
    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn char_at(&self, offset: usize) -> Option<char> {
        // TODO(AR) is this the most efficient way getting a single character from a string?
        self.0.chars().nth(offset)
    }

    pub fn push(&mut self, c: char) {
        self.0.push(c)
    }

    pub fn slice(&self, start: usize, end: usize) -> &str {
        &self.0[start..end]
    }

    pub fn reset(&mut self) {
        self.0.clear()
    }
}

#[derive(Debug)]
pub struct Tables {   
    // TODO(AR) use Tables::strings if we change the `Lexer::buffer` from keeping all chars to only some
    //strings: HashSet<&str>

    /// append-only buffer which accumulates characters from the lexer
    pub buffer: Buffer
}

impl Tables {
    pub fn new() -> Tables {
        Tables {
            //strings: HashSet::new()
            buffer: Buffer(String::new())
        }
    }

    pub fn reset(&mut self) {
        self.buffer.reset()
    }

    // pub fn addOrGetString(&mut self, value: &str) -> &str {
    //     if !self.strings.contains(value) {
    //         self.strings.insert(value.clone());
    //     }
    //     match self.strings.get(value) {
    //         Some(existing) => return existing,
    //         None => panic!("Should not happen")
    //     }
    // }
}

// TODO(AR) may need to convert this into a series of traits and impls
/// A lexicographical token produced by the Lexer
#[derive(Debug, PartialEq, Eq)]
pub enum Token {
    //TODO(AR) these values could be larger than a ptr - so we should (optionally) put them in tables too?
    IntegerLiteral(TokenContextWithBigUint),
    DecimalLiteral(TokenContextWithBigDecimal),
    DoubleLiteral(TokenContextWithBigDecimal),
    StringLiteral(TokenContextWithStringType),

    // IntegerLiteral { value: BigUint},
    // DecimalLiteral { value: BigDecimal},
    // DoubleLiteral { value: BigDecimal},
    // StringLiteral { value: String },  // TODO(AR) we should have a reference not a copy here!

    PredefinedEntityRef(TokenContext),
    CharRef(TokenContext),
    URIQualifiedName(TokenContext),
    BracedURILiteral(TokenContext),
    
    NCName(TokenContext),

    EscapeQuot(TokenContext),
    EscapeApos(TokenContext),

    // whitespace
    S(TokenContext)   // TODO(AR) we should have a reference not a copy here!
}

impl Token {
    // /// A string representation of the token
    // pub fn as_string(&self) -> String {
    //     format!("<{:?}, TODO:symbolTablePtr>", self.symbol_name)
    //     //return "<".to_owned().push_str(self.symbol_name);// + ">".to_owned()
    // }

    pub fn extent(&self) -> Extent {
        use self::Token::*;
        match *&self {
            PredefinedEntityRef(tc)     |
            CharRef(tc)                 |
            URIQualifiedName(tc)        |
            BracedURILiteral(tc)        |
            NCName(tc)                  |
            EscapeQuot(tc)              |
            EscapeApos(tc)              |
            S(tc)           
                => tc.extent(),

            IntegerLiteral(bu) => bu.token_context.extent(),
            DecimalLiteral(bd) |
            DoubleLiteral(bd) => bd.token_context.extent(),
            StringLiteral(st) => st.token_context.extent()
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct TokenContext (pub Extent, pub Location);

impl TokenContext {
    fn extent(&self) -> Extent {
        self.0
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct TokenContextWithBigUint {
    token_context: TokenContext,
    value: BigUint
}

impl TokenContextWithBigUint {
    pub fn new(token_context: TokenContext, value: BigUint) -> TokenContextWithBigUint {
        TokenContextWithBigUint {
            token_context,
            value
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct TokenContextWithBigDecimal {
    token_context: TokenContext,
    value: BigDecimal
}

impl TokenContextWithBigDecimal {
    pub fn new(token_context: TokenContext, value: BigDecimal) -> TokenContextWithBigDecimal {
        TokenContextWithBigDecimal {
            token_context,
            value
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct TokenContextWithStringType {
    token_context: TokenContext,
    is_quote: bool
}

impl TokenContextWithStringType {
    pub fn new(token_context: TokenContext, is_quote: bool) -> TokenContextWithStringType {
        TokenContextWithStringType {
            token_context,
            is_quote
        }
    }
}