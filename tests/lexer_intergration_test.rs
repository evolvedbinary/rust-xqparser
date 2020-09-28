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
use rust_xqparser::symbols::Token;
use rust_xqparser::symbols::TokenContext;
use rust_xqparser::symbols::TokenContextWithBigUint;
use rust_xqparser::symbols::TokenContextWithBigDecimal;
use rust_xqparser::symbols::TokenContextWithStringType;
use rust_xqparser::symbols::Tables;
use rust_xqparser::lexer2::Lexer;
use rust_xqparser::common::Extent;
use rust_xqparser::common::Location;


#[test]
fn test_integer_literal() {
    let mut tables = Tables::new();

    let actual = lex("1234567", &mut tables);
    let expected = vec![token_i(Token::IntegerLiteral, int(1234567), Extent(0, 7), Location(1, 1))];
    assert_eq!(actual, expected);

    let actual = lex("1", &mut tables);
    let expected = vec![token_i(Token::IntegerLiteral, int(1), Extent(0, 1), Location(1, 1))];
    assert_eq!(actual, expected);

    let actual = lex("0", &mut tables);
    let expected = vec![token_i(Token::IntegerLiteral, int(0), Extent(0, 1), Location(1, 1))];
    assert_eq!(actual, expected);

    let actual = lex_no_ws("1\n2\n3", &mut tables);
    let expected = vec![
        token_i(Token::IntegerLiteral, int(1), Extent(0, 1), Location(1, 1)),
        token_i(Token::IntegerLiteral, int(2), Extent(2, 3), Location(2, 1)),
        token_i(Token::IntegerLiteral, int(3), Extent(4, 5), Location(3, 1))
    ];
    assert_eq!(actual, expected);

    let actual = lex("1\n2\n3", &mut tables);
    let expected = vec![
        token_i(Token::IntegerLiteral, int(1), Extent(0, 1), Location(1, 1)),
        token_l(Token::S, "\n", Extent(1, 2), Location(1, 2)),
        token_i(Token::IntegerLiteral, int(2), Extent(2, 3), Location(2, 1)),
        token_l(Token::S, "\n", Extent(3, 4), Location(2, 2)),
        token_i(Token::IntegerLiteral, int(3), Extent(4, 5), Location(3, 1))
    ];
    assert_eq!(actual, expected);

    let actual = lex_no_ws("  123 45\t67\n89  \n", &mut tables);
    let expected = vec![
        token_i(Token::IntegerLiteral, int(123), Extent(2, 5), Location(1, 3)),
        token_i(Token::IntegerLiteral, int(45), Extent(6, 8), Location(1, 7)),
        token_i(Token::IntegerLiteral, int(67), Extent(9, 11), Location(1, 10)),
        token_i(Token::IntegerLiteral, int(89), Extent(12, 14), Location(2, 1))
    ];
    assert_eq!(actual, expected);

    let actual = lex("  123 45\t67\n89  \n", &mut tables);
    let expected = vec![
        token_l(Token::S, "  ", Extent(0, 2), Location(1, 1)),
        token_i(Token::IntegerLiteral, int(123), Extent(2, 5), Location(1, 3)),
        token_l(Token::S, " ", Extent(5, 6), Location(1, 6)),
        token_i(Token::IntegerLiteral, int(45), Extent(6, 8), Location(1, 7)),
        token_l(Token::S, "\t", Extent(8, 9), Location(1, 9)),
        token_i(Token::IntegerLiteral, int(67), Extent(9, 11), Location(1, 10)),
        token_l(Token::S, "\n", Extent(11, 12), Location(1, 12)),
        token_i(Token::IntegerLiteral, int(89), Extent(12, 14), Location(2, 1)),
        token_l(Token::S, "  \n", Extent(14, 17), Location(2, 3))
    ];
    assert_eq!(actual, expected);
}

#[test]
fn test_decimal_literal() {
    let mut tables = Tables::new();

    let actual = lex("1234.567", &mut tables);
    let expected = vec![token_d(Token::DecimalLiteral, dec(1234.567f32), Extent(0, 8), Location(1, 1))];
    assert_eq!(actual, expected);

    let actual = lex("0.1", &mut tables);
    let expected = vec![token_d(Token::DecimalLiteral, dec(0.1), Extent(0, 3), Location(1, 1))];
    assert_eq!(actual, expected);

    let actual = lex("000.1", &mut tables);
    let expected = vec![token_d(Token::DecimalLiteral, dec(0.1), Extent(0, 5), Location(1, 1))];
    assert_eq!(actual, expected);

    let actual = lex("000.1000", &mut tables);
    let expected = vec![token_d(Token::DecimalLiteral, dec(0.1), Extent(0, 8), Location(1, 1))];
    assert_eq!(actual, expected);

    let actual = lex(".123", &mut tables);
    let expected = vec![token_d(Token::DecimalLiteral, dec(0.123), Extent(0, 4), Location(1, 1))];
    assert_eq!(actual, expected);

    let actual = lex(".0", &mut tables);
    let expected = vec![token_d(Token::DecimalLiteral, dec(0.0), Extent(0, 2), Location(1, 1))];
    assert_eq!(actual, expected);

    let actual = lex("0.", &mut tables);
    let expected = vec![token_d(Token::DecimalLiteral, dec(0.0), Extent(0, 2), Location(1, 1))];
    assert_eq!(actual, expected);

    let actual = lex(".000", &mut tables);
    let expected = vec![token_d(Token::DecimalLiteral, dec(0.0), Extent(0, 4), Location(1, 1))];
    assert_eq!(actual, expected);

    let actual = lex("0.0", &mut tables);
    let expected = vec![token_d(Token::DecimalLiteral, dec(0.0), Extent(0, 3), Location(1, 1))];
    assert_eq!(actual, expected);

    let actual = lex_no_ws("\t1.1 2.2  333.333   .4\n\n", &mut tables);
    let expected = vec![
        token_d(Token::DecimalLiteral, dec(1.1), Extent(1, 4), Location(1, 2)),
        token_d(Token::DecimalLiteral, dec(2.2), Extent(5, 8), Location(1, 6)),
        token_d(Token::DecimalLiteral, dec(333.333), Extent(10, 17), Location(1, 11)),
        token_d(Token::DecimalLiteral, dec(0.4), Extent(20, 22), Location(1, 21))
    ];
    assert_eq!(actual, expected);

    let actual = lex("\t1.1 2.2  333.333   .4\n\n", &mut tables);
    let expected = vec![
        token_l(Token::S, "\t", Extent(0, 1), Location(1, 1)),
        token_d(Token::DecimalLiteral, dec(1.1), Extent(1, 4), Location(1, 2)),
        token_l(Token::S, " ", Extent(4, 5), Location(1, 5)),
        token_d(Token::DecimalLiteral, dec(2.2), Extent(5, 8), Location(1, 6)),
        token_l(Token::S, "  ", Extent(8, 10), Location(1, 9)),
        token_d(Token::DecimalLiteral, dec(333.333), Extent(10, 17), Location(1, 11)),
        token_l(Token::S, "   ", Extent(17, 20), Location(1, 18)),
        token_d(Token::DecimalLiteral, dec(0.4), Extent(20, 22), Location(1, 21)),
        token_l(Token::S, "\n\n", Extent(22, 24), Location(1, 23))
    ];
    assert_eq!(actual, expected);
}

#[test]
fn test_double_literal() {
    let mut tables = Tables::new();

    let actual = lex("1234.5679e3", &mut tables);
    let expected = vec![token_d(Token::DoubleLiteral, dbl("1234.5679e3"), Extent(0, 11), Location(1, 1))];
    assert_eq!(actual, expected);

    let actual = lex("1234.5679E3", &mut tables);
    let expected = vec![token_d(Token::DoubleLiteral, dbl("1234.5679e3"), Extent(0, 11), Location(1, 1))];
    assert_eq!(actual, expected);

    let actual = lex("1234.5679e+4", &mut tables);
    let expected = vec![token_d(Token::DoubleLiteral, dbl("1234.5679e4"), Extent(0, 12), Location(1, 1))];
    assert_eq!(actual, expected);

    let actual = lex("1234.5679E+4", &mut tables);
    let expected = vec![token_d(Token::DoubleLiteral, dbl("1234.5679e4"), Extent(0, 12), Location(1, 1))];
    assert_eq!(actual, expected);

    let actual = lex("1234.5679e-5", &mut tables);
    let expected = vec![token_d(Token::DoubleLiteral, dbl("1234.5679e-5"), Extent(0, 12), Location(1, 1))];
    assert_eq!(actual, expected);

    let actual = lex("1234.5679E-5", &mut tables);
    let expected = vec![token_d(Token::DoubleLiteral, dbl("1234.5679e-5"), Extent(0, 12), Location(1, 1))];
    assert_eq!(actual, expected);

    let actual = lex_no_ws("\n\t1e5  2.2e-12\n3.3e+6 ", &mut tables);
    let expected = vec![
        token_d(Token::DoubleLiteral, dbl("1e5"), Extent(2, 5), Location(2, 2)),
        token_d(Token::DoubleLiteral, dbl("2.2e-12"), Extent(7, 14), Location(2, 7)),
        token_d(Token::DoubleLiteral, dbl("3.3e6"), Extent(15, 21), Location(3, 1)),
    ];
    assert_eq!(actual, expected);

    let actual = lex("\n\t1e5  2.2e-12\n3.3e+6 ", &mut tables);
    let expected = vec![
        token_l(Token::S, "\n\t", Extent(0, 2), Location(1, 1)),
        token_d(Token::DoubleLiteral, dbl("1e5"), Extent(2, 5), Location(2, 2)),
        token_l(Token::S, "  ", Extent(5, 7), Location(2, 5)),
        token_d(Token::DoubleLiteral, dbl("2.2e-12"), Extent(7, 14), Location(2, 7)),
        token_l(Token::S, "\n", Extent(14, 15), Location(2, 14)),
        token_d(Token::DoubleLiteral, dbl("3.3e6"), Extent(15, 21), Location(3, 1)),
        token_l(Token::S, " ", Extent(21, 22), Location(3, 7)),
    ];
    assert_eq!(actual, expected);
}

#[test]
fn test_string_literal() {
    let mut tables = Tables::new();

    let actual = lex("\"Adam\"", &mut tables);
    let expected = vec![token_s(Token::StringLiteral, "Adam", true, Extent(1, 5), Location(1, 1))];
    assert_eq!(actual, expected);

    let actual = lex("'Adam'", &mut tables);
    let expected = vec![token_s(Token::StringLiteral, "Adam", false, Extent(1, 5), Location(1, 1))];
    assert_eq!(actual, expected);

    let actual = lex_no_ws("\"Adam\" \"Retter\"", &mut tables);
    let expected = vec![
        token_s(Token::StringLiteral, "Adam", true, Extent(1, 5), Location(1, 1)),
        token_s(Token::StringLiteral, "Retter", true, Extent(8, 14), Location(1, 8))
    ];
    assert_eq!(actual, expected);

    let actual = lex("\"Adam\" \"Retter\"", &mut tables);
    let expected = vec![
        token_s(Token::StringLiteral, "Adam", true, Extent(1, 5), Location(1, 1)),
        token_l(Token::S, " ", Extent(6, 7), Location(1, 7)),
        token_s(Token::StringLiteral, "Retter", true, Extent(8, 14), Location(1, 8))
    ];
    assert_eq!(actual, expected);

    let actual = lex_no_ws("'Adam' 'Retter'", &mut tables);
    let expected = vec![
        token_s(Token::StringLiteral, "Adam", false, Extent(1, 5), Location(1, 1)),
        token_s(Token::StringLiteral, "Retter", false, Extent(8, 14), Location(1, 8))
    ];
    assert_eq!(actual, expected);

    let actual = lex("'Adam' 'Retter'", &mut tables);
    let expected = vec![
        token_s(Token::StringLiteral, "Adam", false, Extent(1, 5), Location(1, 1)),
        token_l(Token::S, " ", Extent(6, 7), Location(1, 7)),
        token_s(Token::StringLiteral, "Retter", false, Extent(8, 14), Location(1, 8))
    ];
    assert_eq!(actual, expected);

    let actual = lex_no_ws("\t\"Adam\"\n\t\"Retter\"\n", &mut tables);
    let expected = vec![
        token_s(Token::StringLiteral, "Adam", true, Extent(2, 6), Location(1, 2)),
        token_s(Token::StringLiteral, "Retter", true, Extent(10, 16), Location(2, 2))
    ];
    assert_eq!(actual, expected);

    let actual = lex("\t\"Adam\"\n\t\"Retter\"\n", &mut tables);
    let expected = vec![
        token_l(Token::S, "\t", Extent(0, 1), Location(1, 1)),
        token_s(Token::StringLiteral, "Adam", true, Extent(2, 6), Location(1, 2)),
        token_l(Token::S, "\n\t", Extent(7, 9), Location(1, 8)),
        token_s(Token::StringLiteral, "Retter", true, Extent(10, 16), Location(2, 2)),
        token_l(Token::S, "\n", Extent(17, 18), Location(2, 10)),
    ];
    assert_eq!(actual, expected);

    let actual = lex_no_ws("\t'Adam'\n\t'Retter'\n", &mut tables);
    let expected = vec![
        token_s(Token::StringLiteral, "Adam", false, Extent(2, 6), Location(1, 2)),
        token_s(Token::StringLiteral, "Retter", false, Extent(10, 16), Location(2, 2))
    ];
    assert_eq!(actual, expected);

    let actual = lex("\t'Adam'\n\t'Retter'\n", &mut tables);
    let expected = vec![
        token_l(Token::S, "\t", Extent(0, 1), Location(1, 1)),
        token_s(Token::StringLiteral, "Adam", false, Extent(2, 6), Location(1, 2)),
        token_l(Token::S, "\n\t", Extent(7, 9), Location(1, 8)),
        token_s(Token::StringLiteral, "Retter", false, Extent(10, 16), Location(2, 2)),
        token_l(Token::S, "\n", Extent(17, 18), Location(2, 10)),
    ];
    assert_eq!(actual, expected);
}

fn int(num: i64) -> BigUint {
    num.to_biguint().unwrap()
}

fn dec(num: f32) -> BigDecimal {
    FromPrimitive::from_f32(num).unwrap()
}

fn dbl(num: &str) -> BigDecimal {
    BigDecimal::from_str(num).unwrap()
}

/// A Token that is expected to be return from the Lexer
/// with an additional literal value that can be checked
/// against an actual token returned from the Lexer.
#[derive(Debug)]
pub struct ExpectedToken {
    pub token: Token,
    pub literal: Option<String>
}

impl ExpectedToken {
    pub fn with(token: Token) -> ExpectedToken {
        ExpectedToken {
            token: token,
            literal: None
        }
    }

    pub fn with_literal(token: Token, literal: String) -> ExpectedToken {
        ExpectedToken {
            token: token,
            literal: Some(literal)
        }
    }
}

/// Token with big integer value check
fn token_i(token_fn: fn(TokenContextWithBigUint) -> Token, value: BigUint, extent: Extent, location: Location) -> ExpectedToken {
    ExpectedToken::with(token_fn(TokenContextWithBigUint::new(TokenContext(extent, location), value)))
}

/// Token with big decimal value check
fn token_d(token_fn: fn(TokenContextWithBigDecimal) -> Token, value: BigDecimal, extent: Extent, location: Location) -> ExpectedToken {
    ExpectedToken::with(token_fn(TokenContextWithBigDecimal::new(TokenContext(extent, location), value)))
}

/// Token with string type check and literal value check
fn token_s(token_fn: fn(TokenContextWithStringType) -> Token, value: &str, is_quote: bool, extent: Extent, location: Location) -> ExpectedToken {
    ExpectedToken::with_literal(token_fn(TokenContextWithStringType::new(TokenContext(extent, location), is_quote)), value.to_string())
}

/// Token with additional literal value check
fn token_l(token_fn: fn(TokenContext) -> Token, value: &str, extent: Extent, location: Location) -> ExpectedToken {
    ExpectedToken::with_literal(token_fn(TokenContext(extent, location)), value.to_string())
}

/// Token with only an Extent e.g. no literal value check
fn token_e(token_fn: fn(TokenContext) -> Token, extent: Extent, location: Location) -> ExpectedToken {
    ExpectedToken::with(token_fn(TokenContext(extent, location)))
}

/// Lex the input and populate the tables
fn lex<'tbl>(input: &str, tables: &'tbl mut Tables) -> LexResult<'tbl> {
    lex_input(input, false, tables)
}

/// Lex the input whilst ignoring whitespace and populate the tables
fn lex_no_ws<'tbl>(input: &str, tables: &'tbl mut Tables) -> LexResult<'tbl> {
    lex_input(input, true, tables)
}

/// Lex the input and populate the tables
fn lex_input<'tbl>(input: &str, ignore_whitespace: bool, tables: &'tbl mut Tables) -> LexResult<'tbl> {
    // reset the buffer
    tables.reset();

    let xml_spec = xmlspec10::XmlSpecification_1_0::new();
    // let mut tables = Tables::new();
    let lexer = Lexer::new(xml_spec, input.chars(), ignore_whitespace, tables);
    let result = lexer.collect();
    // let tables_copy = lexer.copy_tables();  // TODO(AR) fix/remove later!
    //LexResult::new(tables_copy, *result)
    // todo!(!)
    LexResult::new(tables, result)
}

#[derive(Debug)]
struct  LexResult<'tbl> {
    tables: &'tbl Tables,
    tokens: Vec<Token>
}

impl <'tbl> LexResult<'tbl> {
    pub fn new(tables: &'tbl Tables, tokens: Vec<Token>) -> LexResult<'tbl> {
        LexResult {
            tables,
            tokens
        }
    }
}

impl <'tbl> PartialEq<Vec<ExpectedToken>> for LexResult<'tbl> {
    fn eq(&self, other: &Vec<ExpectedToken>) -> bool {
        if self.tokens.len() != other.len() {
            return false;
        } else {
            for i in 0..self.tokens.len() {
                let token = &self.tokens[i];
                let expected_token = &other[i];

                let literals_match : bool = match &expected_token.literal {
                    Some(expected_literal) => {
                        let extent = token.extent();
                        let actual_literal: &str = self.tables.buffer.slice(extent.from(), extent.to());
                        expected_literal == actual_literal
                    },
                    None => true
                };

                if !literals_match {
                    return false
                } else if expected_token.token != *token {
                    return false
                }
            }

            return true;
        }
    }
}
