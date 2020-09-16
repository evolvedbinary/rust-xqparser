extern crate num_bigint;
extern crate rust_xqparser;

use num_bigint::BigUint;
use num_bigint::ToBigUint;

use rust_xqparser::xmlspec::XmlSpecification;
use rust_xqparser::xmlspec10;
use rust_xqparser::symbols::SymbolName;
use rust_xqparser::symbols::SymbolName::*;
use rust_xqparser::symbols::Tables;
use rust_xqparser::lexer2::Lexer;
use rust_xqparser::lexer2::Location;
use rust_xqparser::lexer2::Token;

#[test]
fn test_integer_literal() {
    let actual = lex("1234567");
    let expected = vec![token(SymbolName::IntegerLiteral(biguint(1234567)), 1, 7)];
    assert_eq!(expected, actual);
}

fn biguint(num: i64) -> BigUint {
    num.to_biguint().unwrap()
}

fn token(symbol_name: SymbolName, line: u32, column: u32) -> Token {
    Token::new(symbol_name, Location::new(line, column))
}

fn lex(input: &str) -> Vec<Token> {
    let xml_spec = xmlspec10::XmlSpecification_1_0::new();
    let tables = Tables::new();
    let lexer = Lexer::new(xml_spec, input.chars(), tables);
    lexer.collect()
}