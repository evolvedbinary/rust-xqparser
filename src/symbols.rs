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

/// A lexicographical token produced by the Lexer
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Token {
    IntegerLiteral(TokenContextWithBigUint),
    DecimalLiteral(TokenContextWithBigDecimal),
    DoubleLiteral(TokenContextWithBigDecimal),
    StringLiteral(TokenContextWithStringType),

    PredefinedEntityRef(TokenContext),
    CharRef(TokenContextWithUint32),
    URIQualifiedName(TokenContextWithSubTokens),
    BracedURILiteral(TokenContextWithSubTokens),
    
    NCName(TokenContext),

    EscapeQuot(TokenContext),
    EscapeApos(TokenContext),

    // whitespace
    S(TokenContext),

    // Used for sub-tokens
    UnnamedLiteral(TokenContext)
}

impl Token {
    // /// A string representation of the token
    // pub fn as_string(&self) -> String {
    //     format!("<{:?}, TODO:symbolTablePtr>", self.symbol_name)
    //     //return "<".to_owned().push_str(self.symbol_name);// + ">".to_owned()
    // }

    pub fn extent(&self) -> &Extent {
        use self::Token::*;
        match *&self {
            PredefinedEntityRef(tc)     |
            NCName(tc)                  |
            EscapeQuot(tc)              |
            EscapeApos(tc)              |
            S(tc)                       |
            UnnamedLiteral(tc)
                => tc.extent(),

            URIQualifiedName(st)        |
            BracedURILiteral(st)
                => st.token_context.extent(),

            IntegerLiteral(bu) => bu.token_context.extent(),
            DecimalLiteral(bd) |
                DoubleLiteral(bd) => bd.token_context.extent(),
            StringLiteral(st) => st.token_context.extent(),

            CharRef(u) => u.token_context.extent()
        }
    }

    pub fn extent_mut(&mut self) -> &mut Extent {
        use self::Token::*;
        match self {
            PredefinedEntityRef(tc)     |
            NCName(tc)                  |
            EscapeQuot(tc)              |
            EscapeApos(tc)              |
            S(tc)                       |
            UnnamedLiteral(tc)
                => tc.extent_mut(),

            URIQualifiedName(st)        |
            BracedURILiteral(st)
                => st.token_context.extent_mut(),

            IntegerLiteral(bu) => bu.token_context.extent_mut(),
            DecimalLiteral(bd) |
                DoubleLiteral(bd) => bd.token_context.extent_mut(),
            StringLiteral(st) => st.token_context.extent_mut(),

            CharRef(u) => u.token_context.extent_mut()
        }
    }

    pub fn location(&self) -> &Location {
        use self::Token::*;
        match *&self {
            PredefinedEntityRef(tc)     |
            NCName(tc)                  |
            EscapeQuot(tc)              |
            EscapeApos(tc)              |
            S(tc)                       |
            UnnamedLiteral(tc)
                => tc.location(),

            URIQualifiedName(st)        |
            BracedURILiteral(st)
                => st.token_context.location(),

            IntegerLiteral(bu) => bu.token_context.location(),
            DecimalLiteral(bd) |
                DoubleLiteral(bd) => bd.token_context.location(),
            StringLiteral(st) => st.token_context.location(),

            CharRef(u) => u.token_context.location()
        }
    }

    pub fn location_mut(&mut self) -> &mut Location {
        use self::Token::*;
        match self {
            PredefinedEntityRef(tc)     |
            NCName(tc)                  |
            EscapeQuot(tc)              |
            EscapeApos(tc)              |
            S(tc)                       |
            UnnamedLiteral(tc)
                => tc.location_mut(),

            URIQualifiedName(st)        |
            BracedURILiteral(st)
                => st.token_context.location_mut(),

            IntegerLiteral(bu) => bu.token_context.location_mut(),
            DecimalLiteral(bd) |
                DoubleLiteral(bd) => bd.token_context.location_mut(),
            StringLiteral(st) => st.token_context.location_mut(),

            CharRef(u) => u.token_context.location_mut()
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenContext (pub Extent, pub Location);

impl TokenContext {
    fn extent(&self) -> &Extent {
        &self.0
    }

    fn extent_mut(&mut self) -> &mut Extent {
        &mut self.0
    }

    fn location(&self) -> &Location {
        &self.1
    }

    fn location_mut(&mut self) -> &mut Location {
        &mut self.1
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenContextWithUint32 {
    token_context: TokenContext,
    value: u32
}

impl TokenContextWithUint32 {
    pub fn new(token_context: TokenContext, value: u32) -> TokenContextWithUint32 {
        TokenContextWithUint32 {
            token_context,
            value
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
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

#[derive(Debug, Clone, PartialEq, Eq)]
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

    // pub fn value(&self) -> &BigDecimal {
    //     &self.value
    // }
}

#[derive(Debug, Clone, PartialEq, Eq)]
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenContextWithSubTokens {
    token_context: TokenContext,
    pub sub_tokens: Vec<Token>
}

impl TokenContextWithSubTokens {
    pub fn new(token_context: TokenContext, sub_tokens: Vec<Token>) -> TokenContextWithSubTokens {
        TokenContextWithSubTokens {
            token_context,
            sub_tokens
        }
    }
}