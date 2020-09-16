extern crate bigdecimal;
extern crate num_bigint;

use bigdecimal::BigDecimal;
use num_bigint::BigUint;
// use std::collections::HashSet;

pub struct Tables {   
    // TODO(AR) use Tables::strings if we change the `Lexer::buffer` from keeping all chars to only some
    //strings: HashSet<&str>
}

impl Tables {
    pub fn new() -> Tables {
        Tables {
            //strings: HashSet::new()
        }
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
#[derive(Debug, PartialEq, Eq)]
pub enum SymbolName {
    //TODO(AR) these values could be larger than a ptr - so we should (optionally) put them in tables too?
    IntegerLiteral(BigUint),
    DecimalLiteral(BigDecimal),
    DoubleLiteral(BigDecimal),
    StringLiteral(String),  // TODO(AR) we should have a reference not a copy here!

    // IntegerLiteral { value: BigUint},
    // DecimalLiteral { value: BigDecimal},
    // DoubleLiteral { value: BigDecimal},
    // StringLiteral { value: String },  // TODO(AR) we should have a reference not a copy here!

    PredefinedEntityRef,
    CharRef,
    URIQualifiedName,
    BracedURILiteral,
    
    NCName,

    EscapeQuot,
    EscapeApos,

    // whitespace
    S(String)   // TODO(AR) we should have a reference not a copy here!
}