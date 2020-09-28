extern crate bigdecimal;
extern crate num_bigint;
extern crate rust_xqparser;

use bigdecimal::BigDecimal;
use bigdecimal::FromPrimitive;
use std::str::FromStr;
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
    let expected = vec![token(SymbolName::IntegerLiteral(integer(1234567)), 1, 1)];
    assert_eq!(expected, actual);

    let actual = lex("1");
    let expected = vec![token(SymbolName::IntegerLiteral(integer(1)), 1, 1)];
    assert_eq!(expected, actual);

    let actual = lex("0");
    let expected = vec![token(SymbolName::IntegerLiteral(integer(0)), 1, 1)];
    assert_eq!(expected, actual);

    let actual = lex_no_ws("1\n2\n3");
    let expected = vec![
        token(SymbolName::IntegerLiteral(integer(1)), 1, 1),
        token(SymbolName::IntegerLiteral(integer(2)), 2, 1),
        token(SymbolName::IntegerLiteral(integer(3)), 3, 1)
    ];
    assert_eq!(expected, actual);

    let actual = lex("1\n2\n3");
    let expected = vec![
        token(SymbolName::IntegerLiteral(integer(1)), 1, 1),
        token(SymbolName::S("\n".to_owned()), 1, 2),
        token(SymbolName::IntegerLiteral(integer(2)), 2, 1),
        token(SymbolName::S("\n".to_owned()), 2, 2),
        token(SymbolName::IntegerLiteral(integer(3)), 3, 1)
    ];
    assert_eq!(expected, actual);

    let actual = lex_no_ws("  123 45\t67\n89  \n");
    let expected = vec![
        token(SymbolName::IntegerLiteral(integer(123)), 1, 3),
        token(SymbolName::IntegerLiteral(integer(45)), 1, 7),
        token(SymbolName::IntegerLiteral(integer(67)), 1, 10),
        token(SymbolName::IntegerLiteral(integer(89)), 2, 1),
    ];
    assert_eq!(expected, actual);

    let actual = lex("  123 45\t67\n89  \n");
    let expected = vec![
        token(SymbolName::S("  ".to_owned()), 1, 1),
        token(SymbolName::IntegerLiteral(integer(123)), 1, 3),
        token(SymbolName::S(" ".to_owned()), 1, 6),
        token(SymbolName::IntegerLiteral(integer(45)), 1, 7),
        token(SymbolName::S("\t".to_owned()), 1, 9),
        token(SymbolName::IntegerLiteral(integer(67)), 1, 10),
        token(SymbolName::S("\n".to_owned()), 1, 12),
        token(SymbolName::IntegerLiteral(integer(89)), 2, 1),
        token(SymbolName::S("  \n".to_owned()), 2, 3),
    ];
    assert_eq!(expected, actual);
}

#[test]
fn test_decimal_literal() {
    let actual = lex("1234.567");
    let expected = vec![token(SymbolName::DecimalLiteral(decimal(1234.567f32)), 1, 1)];
    assert_eq!(expected, actual);

    let actual = lex("0.1");
    let expected = vec![token(SymbolName::DecimalLiteral(decimal(0.1)), 1, 1)];
    assert_eq!(expected, actual);

    let actual = lex("000.1");
    let expected = vec![token(SymbolName::DecimalLiteral(decimal(0.1)), 1, 1)];
    assert_eq!(expected, actual);

    let actual = lex("000.1000");
    let expected = vec![token(SymbolName::DecimalLiteral(decimal(0.1)), 1, 1)];
    assert_eq!(expected, actual);

    let actual = lex(".123");
    let expected = vec![token(SymbolName::DecimalLiteral(decimal(0.123)), 1, 1)];
    assert_eq!(expected, actual);

    let actual = lex(".0");
    let expected = vec![token(SymbolName::DecimalLiteral(decimal(0.0)), 1, 1)];
    assert_eq!(expected, actual);

    let actual = lex("0.");
    let expected = vec![token(SymbolName::DecimalLiteral(decimal(0.0)), 1, 1)];
    assert_eq!(expected, actual);

    let actual = lex(".000");
    let expected = vec![token(SymbolName::DecimalLiteral(decimal(0.0)), 1, 1)];
    assert_eq!(expected, actual);

    let actual = lex("0.0");
    let expected = vec![token(SymbolName::DecimalLiteral(decimal(0.0)), 1, 1)];
    assert_eq!(expected, actual);

    let actual = lex_no_ws("\t1.1 2.2  333.333   .4\n\n");
    let expected = vec![
        token(SymbolName::DecimalLiteral(decimal(1.1)), 1, 2),
        token(SymbolName::DecimalLiteral(decimal(2.2)), 1, 6),
        token(SymbolName::DecimalLiteral(decimal(333.333)), 1, 11),
        token(SymbolName::DecimalLiteral(decimal(0.4)), 1, 21)
    ];
    assert_eq!(expected, actual);

    let actual = lex("\t1.1 2.2  333.333   .4\n\n");
    let expected = vec![
        token(SymbolName::S("\t".to_owned()), 1, 1),
        token(SymbolName::DecimalLiteral(decimal(1.1)), 1, 2),
        token(SymbolName::S(" ".to_owned()), 1, 5),
        token(SymbolName::DecimalLiteral(decimal(2.2)), 1, 6),
        token(SymbolName::S("  ".to_owned()), 1, 9),
        token(SymbolName::DecimalLiteral(decimal(333.333)), 1, 11),
        token(SymbolName::S("   ".to_owned()), 1, 18),
        token(SymbolName::DecimalLiteral(decimal(0.4)), 1, 21),
        token(SymbolName::S("\n\n".to_owned()), 1, 23),
    ];
    assert_eq!(expected, actual);
}

#[test]
fn test_double_literal() {
    let actual = lex("1234.5679e3");
    let expected = vec![token(SymbolName::DoubleLiteral(double("1234.5679e3")), 1, 1)];
    assert_eq!(expected, actual);

    let actual = lex("1234.5679E3");
    let expected = vec![token(SymbolName::DoubleLiteral(double("1234.5679e3")), 1, 1)];
    assert_eq!(expected, actual);

    let actual = lex("1234.5679e+4");
    let expected = vec![token(SymbolName::DoubleLiteral(double("1234.5679e4")), 1, 1)];
    assert_eq!(expected, actual);

    let actual = lex("1234.5679E+4");
    let expected = vec![token(SymbolName::DoubleLiteral(double("1234.5679e4")), 1, 1)];
    assert_eq!(expected, actual);

    let actual = lex("1234.5679e-5");
    let expected = vec![token(SymbolName::DoubleLiteral(double("1234.5679e-5")), 1, 1)];
    assert_eq!(expected, actual);

    let actual = lex("1234.5679E-5");
    let expected = vec![token(SymbolName::DoubleLiteral(double("1234.5679e-5")), 1, 1)];
    assert_eq!(expected, actual);

    let actual = lex_no_ws("\n\t1e5  2.2e-12\n3.3e+6 ");
    let expected = vec![
        token(SymbolName::DoubleLiteral(double("1e5")), 2, 2),
        token(SymbolName::DoubleLiteral(double("2.2e-12")), 2, 7),
        token(SymbolName::DoubleLiteral(double("3.3e6")), 3, 1)
    ];
    assert_eq!(expected, actual);

    let actual = lex("\n\t1e5  2.2e-12\n3.3e+6 ");
    let expected = vec![
        token(SymbolName::S("\n\t".to_owned()), 1, 1),
        token(SymbolName::DoubleLiteral(double("1e5")), 2, 2),
        token(SymbolName::S("  ".to_owned()), 2, 5),
        token(SymbolName::DoubleLiteral(double("2.2e-12")), 2, 7),
        token(SymbolName::S("\n".to_owned()), 2, 14),
        token(SymbolName::DoubleLiteral(double("3.3e6")), 3, 1),
        token(SymbolName::S(" ".to_owned()), 3, 7),
    ];
    assert_eq!(expected, actual);
}

#[test]
fn test_string_literal() {
    let actual = lex("\"Adam\"");
    let expected = vec![token(SymbolName::StringLiteral("Adam".to_owned()), 1, 1)];
    assert_eq!(expected, actual);

    let actual = lex("'Adam'");
    let expected = vec![token(SymbolName::StringLiteral("Adam".to_owned()), 1, 1)];
    assert_eq!(expected, actual);

    let actual = lex_no_ws("\"Adam\" \"Retter\"");
    let expected = vec![
        token(SymbolName::StringLiteral("Adam".to_owned()), 1, 1),
        token(SymbolName::StringLiteral("Retter".to_owned()), 1, 8)
    ];
    assert_eq!(expected, actual);

    let actual = lex("\"Adam\" \"Retter\"");
    let expected = vec![
        token(SymbolName::StringLiteral("Adam".to_owned()), 1, 1),
        token(SymbolName::S(" ".to_owned()), 1, 7),
        token(SymbolName::StringLiteral("Retter".to_owned()), 1, 8)
    ];
    assert_eq!(expected, actual);

    let actual = lex_no_ws("'Adam' 'Retter'");
    let expected = vec![
        token(SymbolName::StringLiteral("Adam".to_owned()), 1, 1),
        token(SymbolName::StringLiteral("Retter".to_owned()), 1, 8)
    ];
    assert_eq!(expected, actual);

    let actual = lex("'Adam' 'Retter'");
    let expected = vec![
        token(SymbolName::StringLiteral("Adam".to_owned()), 1, 1),
        token(SymbolName::S(" ".to_owned()), 1, 7),
        token(SymbolName::StringLiteral("Retter".to_owned()), 1, 8)
    ];
    assert_eq!(expected, actual);

    let actual = lex_no_ws("\t\"Adam\"\n\t\"Retter\"\n");
    let expected = vec![
        token(SymbolName::StringLiteral("Adam".to_owned()), 1, 2),
        token(SymbolName::StringLiteral("Retter".to_owned()), 2, 2)
    ];
    assert_eq!(expected, actual);

    let actual = lex("\t\"Adam\"\n\t\"Retter\"\n");
    let expected = vec![
        token(SymbolName::S("\t".to_owned()), 1, 1),
        token(SymbolName::StringLiteral("Adam".to_owned()), 1, 2),
        token(SymbolName::S("\n\t".to_owned()), 1, 8),
        token(SymbolName::StringLiteral("Retter".to_owned()), 2, 2),
        token(SymbolName::S("\n".to_owned()), 2, 10),
    ];
    assert_eq!(expected, actual);

    let actual = lex_no_ws("\t'Adam'\n\t'Retter'\n");
    let expected = vec![
        token(SymbolName::StringLiteral("Adam".to_owned()), 1, 2),
        token(SymbolName::StringLiteral("Retter".to_owned()), 2, 2)
    ];
    assert_eq!(expected, actual);

    let actual = lex("\t'Adam'\n\t'Retter'\n");
    let expected = vec![
        token(SymbolName::S("\t".to_owned()), 1, 1),
        token(SymbolName::StringLiteral("Adam".to_owned()), 1, 2),
        token(SymbolName::S("\n\t".to_owned()), 1, 8),
        token(SymbolName::StringLiteral("Retter".to_owned()), 2, 2),
        token(SymbolName::S("\n".to_owned()), 2, 10),
    ];
    assert_eq!(expected, actual);
}

fn integer(num: i64) -> BigUint {
    num.to_biguint().unwrap()
}

fn decimal(num: f32) -> BigDecimal {
    FromPrimitive::from_f32(num).unwrap()
}

fn double(num: &str) -> BigDecimal {
    BigDecimal::from_str(num).unwrap()
}

fn token(symbol_name: SymbolName, line: u32, column: u32) -> Token {
    Token::new(symbol_name, Location::new(line, column))
}


fn lex(input: &str) -> Vec<Token> {
    lex_input(input, false)
}

fn lex_no_ws(input: &str) -> Vec<Token> {
    lex_input(input, true)
}

fn lex_input(input: &str, ignore_whitespace: bool) -> Vec<Token> {
    let xml_spec = xmlspec10::XmlSpecification_1_0::new();
    let tables = Tables::new();
    let lexer = Lexer::new(xml_spec, input.chars(), ignore_whitespace, tables);
    lexer.collect()
}
