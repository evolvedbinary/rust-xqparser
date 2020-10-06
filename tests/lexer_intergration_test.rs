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
use rust_xqparser::symbols::Token::*;
use rust_xqparser::symbols::TokenContext;
use rust_xqparser::symbols::TokenContextWithBigUint;
use rust_xqparser::symbols::TokenContextWithBigDecimal;
use rust_xqparser::symbols::TokenContextWithStringType;
use rust_xqparser::symbols::TokenContextWithSubTokens;
use rust_xqparser::symbols::TokenContextWithUint32;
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

    let actual = lex("\t1.1", &mut tables);
    let expected = vec![
        token_l(Token::S, "\t", Extent(0, 1), Location(1, 1)),
        token_d(Token::DecimalLiteral, dec(1.1), Extent(1, 4), Location(1, 2))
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

    let actual = lex_no_ws("\"Adam\" ", &mut tables);
    let expected = vec![token_s(Token::StringLiteral, "Adam", true, Extent(1, 5), Location(1, 1))];
    assert_eq!(actual, expected);

    let actual = lex("\"Adam\" ", &mut tables);
    let expected = vec![
        token_s(Token::StringLiteral, "Adam", true, Extent(1, 5), Location(1, 1)),
        token_l(Token::S, " ", Extent(6, 7), Location(1, 7)),
    ];
    assert_eq!(actual, expected);

    let actual = lex_no_ws("'Adam' ", &mut tables);
    let expected = vec![token_s(Token::StringLiteral, "Adam", false, Extent(1, 5), Location(1, 1))];
    assert_eq!(actual, expected);

    let actual = lex("'Adam' ", &mut tables);
    let expected = vec![
        token_s(Token::StringLiteral, "Adam", false, Extent(1, 5), Location(1, 1)),
        token_l(Token::S, " ", Extent(6, 7), Location(1, 7)),
    ];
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

    let actual = lex_no_ws("\t'Adam&lt;'\n\t'&gt;Retter'\n", &mut tables);
    let expected = vec![
        token_s(Token::StringLiteral, "Adam&lt;", false, Extent(2, 10), Location(1, 2)),
        token_s(Token::StringLiteral, "&gt;Retter", false, Extent(14, 24), Location(2, 2)),
    ];
    assert_eq!(actual, expected);

    let actual = lex("\t'Adam&lt;'\n\t'&gt;Retter'\n", &mut tables);
    let expected = vec![
        token_l(Token::S, "\t", Extent(0, 1), Location(1, 1)),
        token_s(Token::StringLiteral, "Adam&lt;", false, Extent(2, 10), Location(1, 2)),
        token_l(Token::S, "\n\t", Extent(11, 13), Location(1, 12)),
        token_s(Token::StringLiteral, "&gt;Retter", false, Extent(14, 24), Location(2, 2)),
        token_l(Token::S, "\n", Extent(25, 26), Location(2, 14)),
    ];
    assert_eq!(actual, expected);

    let actual = lex_no_ws("\t'Adam&#160;'\n\t'&#170;Retter'\n", &mut tables);
    let expected = vec![
        token_s(Token::StringLiteral, "Adam&#160;", false, Extent(2, 12), Location(1, 2)),
        token_s(Token::StringLiteral, "&#170;Retter", false, Extent(16, 28), Location(2, 2)),
    ];
    assert_eq!(actual, expected);

    let actual = lex("\t'Adam&#160;'\n\t'&#170;Retter'\n", &mut tables);
    let expected = vec![
        token_l(Token::S, "\t", Extent(0, 1), Location(1, 1)),
        token_s(Token::StringLiteral, "Adam&#160;", false, Extent(2, 12), Location(1, 2)),
        token_l(Token::S, "\n\t", Extent(13, 15), Location(1, 14)),
        token_s(Token::StringLiteral, "&#170;Retter", false, Extent(16, 28), Location(2, 2)),
        token_l(Token::S, "\n", Extent(29, 30), Location(2, 16)),
    ];
    assert_eq!(actual, expected);

    let actual = lex_no_ws("\t'Adam&#xa0;'\n\t'&#xaa;Retter'\n", &mut tables);
    let expected = vec![
        token_s(Token::StringLiteral, "Adam&#xa0;", false, Extent(2, 12), Location(1, 2)),
        token_s(Token::StringLiteral, "&#xaa;Retter", false, Extent(16, 28), Location(2, 2)),
    ];
    assert_eq!(actual, expected);

    let actual = lex("\t'Adam&#xa0;'\n\t'&#xaa;Retter'\n", &mut tables);
    let expected = vec![
        token_l(Token::S, "\t", Extent(0, 1), Location(1, 1)),
        token_s(Token::StringLiteral, "Adam&#xa0;", false, Extent(2, 12), Location(1, 2)),
        token_l(Token::S, "\n\t", Extent(13, 15), Location(1, 14)),
        token_s(Token::StringLiteral, "&#xaa;Retter", false, Extent(16, 28), Location(2, 2)),
        token_l(Token::S, "\n", Extent(29, 30), Location(2, 16)),
    ];
    assert_eq!(actual, expected);

    let actual = lex_no_ws("\t'Adam&#xA0;'\n\t'&#xAA;Retter'\n", &mut tables);
    let expected = vec![
        token_s(Token::StringLiteral, "Adam&#xA0;", false, Extent(2, 12), Location(1, 2)),
        token_s(Token::StringLiteral, "&#xAA;Retter", false, Extent(16, 28), Location(2, 2)),
    ];
    assert_eq!(actual, expected);

    let actual = lex("\t'Adam&#xA0;'\n\t'&#xAA;Retter'\n", &mut tables);
    let expected = vec![
        token_l(Token::S, "\t", Extent(0, 1), Location(1, 1)),
        token_s(Token::StringLiteral, "Adam&#xA0;", false, Extent(2, 12), Location(1, 2)),
        token_l(Token::S, "\n\t", Extent(13, 15), Location(1, 14)),
        token_s(Token::StringLiteral, "&#xAA;Retter", false, Extent(16, 28), Location(2, 2)),
        token_l(Token::S, "\n", Extent(29, 30), Location(2, 16)),
    ];
    assert_eq!(actual, expected);


//TODO(AR) rewrite StringLiteral so that it is closer to URIBracedLiteral and has sub-tokens

    // TODO(AR) string literal tests with EscapeQuot

    // TODO(AR) string literal tests without Quot inside "

    // TODO(AR) string literal tests with EscapeApos

    // TODO(AR) string literal tests without Apos inside '
}

#[test]
fn test_uri_braced_literal() {
    let mut tables = Tables::new();

    let actual = lex("Q{}local0", &mut tables);
    let expected = vec![
        token_l_st(Token::URIQualifiedName, "Q{}local0", Extent(0, 9), Location(1, 1), vec![
            token_l_st(Token::BracedURILiteral, "", Extent(2, 2), Location(1, 1), vec![]),
            token_l(Token::NCName, "local0", Extent(3, 9), Location(1, 4))
        ])
    ];
    assert_eq!(actual, expected);

    let actual = lex_no_ws("Q{}local0 ", &mut tables);
    let expected = vec![
        token_l_st(Token::URIQualifiedName, "Q{}local0", Extent(0, 9), Location(1, 1), vec![
            token_l_st(Token::BracedURILiteral, "", Extent(2, 2), Location(1, 1), vec![]),
            token_l(Token::NCName, "local0", Extent(3, 9), Location(1, 4))
        ])
    ];
    assert_eq!(actual, expected);

    let actual = lex("Q{}local0 ", &mut tables);
    let expected = vec![
        token_l_st(Token::URIQualifiedName, "Q{}local0", Extent(0, 9), Location(1, 1), vec![
            token_l_st(Token::BracedURILiteral, "", Extent(2, 2), Location(1, 1), vec![]),
            token_l(Token::NCName, "local0", Extent(3, 9), Location(1, 4))
        ]),
        token_l(Token::S, " ", Extent(9, 10), Location(1, 10))
    ];
    assert_eq!(actual, expected);

    let actual = lex_no_ws("Q{}local0 Q{}local1", &mut tables);
    let expected = vec![
        token_l_st(Token::URIQualifiedName, "Q{}local0", Extent(0, 9), Location(1, 1), vec![
            token_l_st(Token::BracedURILiteral, "", Extent(2, 2), Location(1, 1), vec![]),
            token_l(Token::NCName, "local0", Extent(3, 9), Location(1, 4))
        ]),
        token_l_st(Token::URIQualifiedName, "Q{}local1", Extent(10, 19), Location(1, 11), vec![
            token_l_st(Token::BracedURILiteral, "", Extent(12, 12), Location(1, 11), vec![]),
            token_l(Token::NCName, "local1", Extent(13, 19), Location(1, 14))
        ])
    ];
    assert_eq!(actual, expected);

    let actual = lex("Q{}local0 Q{}local1", &mut tables);
    let expected = vec![
        token_l_st(Token::URIQualifiedName, "Q{}local0", Extent(0, 9), Location(1, 1), vec![
            token_l_st(Token::BracedURILiteral, "", Extent(2, 2), Location(1, 1), vec![]),
            token_l(Token::NCName, "local0", Extent(3, 9), Location(1, 4))
        ]),
        token_l(Token::S, " ", Extent(9, 10), Location(1, 10)),
        token_l_st(Token::URIQualifiedName, "Q{}local1", Extent(10, 19), Location(1, 11), vec![
            token_l_st(Token::BracedURILiteral, "", Extent(12, 12), Location(1, 11), vec![]),
            token_l(Token::NCName, "local1", Extent(13, 19), Location(1, 14))
        ])
    ];
    assert_eq!(actual, expected);

    let actual = lex("Q{http://ns.com}local1", &mut tables);
    let expected = vec![
        token_l_st(Token::URIQualifiedName, "Q{http://ns.com}local1", Extent(0, 22), Location(1, 1), vec![
            token_l_st(Token::BracedURILiteral, "http://ns.com", Extent(2, 15), Location(1, 1), vec![
                token_l(Token::UnnamedLiteral, "http://ns.com", Extent(2, 15), Location(1, 3))
            ]),
            token_l(Token::NCName, "local1", Extent(16, 22), Location(1, 17))
        ])
    ];
    assert_eq!(actual, expected);

    let actual = lex_no_ws(" Q{http://ns.com}local1", &mut tables);
    let expected = vec![
        token_l_st(Token::URIQualifiedName, "Q{http://ns.com}local1", Extent(1, 23), Location(1, 2), vec![
            token_l_st(Token::BracedURILiteral, "http://ns.com", Extent(3, 16), Location(1, 2), vec![
                token_l(Token::UnnamedLiteral, "http://ns.com", Extent(3, 16), Location(1, 4))
            ]),
            token_l(Token::NCName, "local1", Extent(17, 23), Location(1, 18))
        ])
    ];
    assert_eq!(actual, expected);

    let actual = lex(" Q{http://ns.com}local1", &mut tables);
    let expected = vec![
        token_l(Token::S, " ", Extent(0, 1), Location(1, 1)),
        token_l_st(Token::URIQualifiedName, "Q{http://ns.com}local1", Extent(1, 23), Location(1, 2), vec![
            token_l_st(Token::BracedURILiteral, "http://ns.com", Extent(3, 16), Location(1, 2), vec![
                token_l(Token::UnnamedLiteral, "http://ns.com", Extent(3, 16), Location(1, 4))
            ]),
            token_l(Token::NCName, "local1", Extent(17, 23), Location(1, 18))
        ])
    ];
    assert_eq!(actual, expected);

    let actual = lex_no_ws("   Q{http://ns.com}local1", &mut tables);
    let expected = vec![
        token_l_st(Token::URIQualifiedName, "Q{http://ns.com}local1", Extent(3, 25), Location(1, 4), vec![
            token_l_st(Token::BracedURILiteral, "http://ns.com", Extent(5, 18), Location(1, 4), vec![
                token_l(Token::UnnamedLiteral, "http://ns.com", Extent(5, 18), Location(1, 6))
            ]),
            token_l(Token::NCName, "local1", Extent(19, 25), Location(1, 20))
        ])
    ];
    assert_eq!(actual, expected);

    let actual = lex("   Q{http://ns.com}local1", &mut tables);
    let expected = vec![
        token_l(Token::S, "   ", Extent(0, 3), Location(1, 1)),
        token_l_st(Token::URIQualifiedName, "Q{http://ns.com}local1", Extent(3, 25), Location(1, 4), vec![
            token_l_st(Token::BracedURILiteral, "http://ns.com", Extent(5, 18), Location(1, 4), vec![
                token_l(Token::UnnamedLiteral, "http://ns.com", Extent(5, 18), Location(1, 6))
            ]),
            token_l(Token::NCName, "local1", Extent(19, 25), Location(1, 20))
        ])
    ];
    assert_eq!(actual, expected);

    let actual = lex_no_ws("\n  Q{http://ns.com}local1\n", &mut tables);
    let expected = vec![
        token_l_st(Token::URIQualifiedName, "Q{http://ns.com}local1", Extent(3, 25), Location(2, 3), vec![
            token_l_st(Token::BracedURILiteral, "http://ns.com", Extent(5, 18), Location(2, 3), vec![
                token_l(Token::UnnamedLiteral, "http://ns.com", Extent(5, 18), Location(2, 5))
            ]),
            token_l(Token::NCName, "local1", Extent(19, 25), Location(2, 19))
        ])
    ];
    assert_eq!(actual, expected);

    let actual = lex("\n  Q{http://ns.com}local1\n", &mut tables);
    let expected = vec![
        token_l(Token::S, "\n  ", Extent(0, 3), Location(1, 1)),
        token_l_st(Token::URIQualifiedName, "Q{http://ns.com}local1", Extent(3, 25), Location(2, 3), vec![
            token_l_st(Token::BracedURILiteral, "http://ns.com", Extent(5, 18), Location(2, 3), vec![
                token_l(Token::UnnamedLiteral, "http://ns.com", Extent(5, 18), Location(2, 5))
            ]),
            token_l(Token::NCName, "local1", Extent(19, 25), Location(2, 19))
        ]),
        token_l(Token::S, "\n", Extent(25, 26), Location(2, 25)),
    ];
    assert_eq!(actual, expected);

    let actual = lex("\n  Q{http://ns1.com}local1\nQ{http://ns2.com}local2", &mut tables);
    let expected = vec![
        token_l(Token::S, "\n  ", Extent(0, 3), Location(1, 1)),
        token_l_st(Token::URIQualifiedName, "Q{http://ns1.com}local1", Extent(3, 26), Location(2, 3), vec![
            token_l_st(Token::BracedURILiteral, "http://ns1.com", Extent(5, 19), Location(2, 3), vec![
                token_l(Token::UnnamedLiteral, "http://ns1.com", Extent(5, 19), Location(2, 5))
            ]),
            token_l(Token::NCName, "local1", Extent(20, 26), Location(2, 20))
        ]),
        token_l(Token::S, "\n", Extent(26, 27), Location(2, 26)),
        token_l_st(Token::URIQualifiedName, "Q{http://ns2.com}local2", Extent(27, 50), Location(3, 1), vec![
            token_l_st(Token::BracedURILiteral, "http://ns2.com", Extent(29, 43), Location(3, 1), vec![
                token_l(Token::UnnamedLiteral, "http://ns2.com", Extent(29, 43), Location(3, 3))
            ]),
            token_l(Token::NCName, "local2", Extent(44, 50), Location(3, 18))
        ]),
    ];
    assert_eq!(actual, expected);

    let actual = lex("Q{adam&lt;retter}local1", &mut tables);
    let expected = vec![
        token_l_st(Token::URIQualifiedName, "Q{adam&lt;retter}local1", Extent(0, 23), Location(1, 1), vec![
            token_l_st(Token::BracedURILiteral, "adam&lt;retter", Extent(2, 16), Location(1, 1), vec![
                token_l(Token::UnnamedLiteral, "adam", Extent(2, 6), Location(1, 3)),
                token_l(Token::PredefinedEntityRef, "&lt;", Extent(6, 10), Location(1, 7)),
                token_l(Token::UnnamedLiteral, "retter", Extent(10, 16), Location(1, 11))
            ]),
            token_l(Token::NCName, "local1", Extent(17, 23), Location(1, 18))
        ])
    ];
    assert_eq!(actual, expected);

    let actual = lex("Q{&lt;adam}local1", &mut tables);
    let expected = vec![
        token_l_st(Token::URIQualifiedName, "Q{&lt;adam}local1", Extent(0, 17), Location(1, 1), vec![
            token_l_st(Token::BracedURILiteral, "&lt;adam", Extent(2, 10), Location(1, 1), vec![
                token_l(Token::PredefinedEntityRef, "&lt;", Extent(2, 6), Location(1, 3)),    
                token_l(Token::UnnamedLiteral, "adam", Extent(6, 10), Location(1, 7)),
            ]),
            token_l(Token::NCName, "local1", Extent(11, 17), Location(1, 12))
        ])
    ];
    assert_eq!(actual, expected);

    let actual = lex("Q{adam&lt;retter&gt;other}local1", &mut tables);
    let expected = vec![
        token_l_st(Token::URIQualifiedName, "Q{adam&lt;retter&gt;other}local1", Extent(0, 32), Location(1, 1), vec![
            token_l_st(Token::BracedURILiteral, "adam&lt;retter&gt;other", Extent(2, 25), Location(1, 1), vec![
                token_l(Token::UnnamedLiteral, "adam", Extent(2, 6), Location(1, 3)),
                token_l(Token::PredefinedEntityRef, "&lt;", Extent(6, 10), Location(1, 7)),
                token_l(Token::UnnamedLiteral, "retter", Extent(10, 16), Location(1, 11)),
                token_l(Token::PredefinedEntityRef, "&gt;", Extent(16, 20), Location(1, 17)),
                token_l(Token::UnnamedLiteral, "other", Extent(20, 25), Location(1, 21)),
            ]),
            token_l(Token::NCName, "local1", Extent(26, 32), Location(1, 27))
        ])
    ];
    assert_eq!(actual, expected);

    let actual = lex("Q{&amp;adam}local1", &mut tables);
    let expected = vec![
        token_l_st(Token::URIQualifiedName, "Q{&amp;adam}local1", Extent(0, 18), Location(1, 1), vec![
            token_l_st(Token::BracedURILiteral, "&amp;adam", Extent(2, 11), Location(1, 1), vec![
                token_l(Token::PredefinedEntityRef, "&amp;", Extent(2, 7), Location(1, 3)),    
                token_l(Token::UnnamedLiteral, "adam", Extent(7, 11), Location(1, 8)),
            ]),
            token_l(Token::NCName, "local1", Extent(12, 18), Location(1, 13))
        ])
    ];
    assert_eq!(actual, expected);

    let actual = lex("Q{adam&amp;retter}local1", &mut tables);
    let expected = vec![
        token_l_st(Token::URIQualifiedName, "Q{adam&amp;retter}local1", Extent(0, 24), Location(1, 1), vec![
            token_l_st(Token::BracedURILiteral, "adam&amp;retter", Extent(2, 17), Location(1, 1), vec![
                token_l(Token::UnnamedLiteral, "adam", Extent(2, 6), Location(1, 3)),
                token_l(Token::PredefinedEntityRef, "&amp;", Extent(6, 11), Location(1, 7)),
                token_l(Token::UnnamedLiteral, "retter", Extent(11, 17), Location(1, 12))
            ]),
            token_l(Token::NCName, "local1", Extent(18, 24), Location(1, 19))
        ])
    ];
    assert_eq!(actual, expected);

    let actual = lex("Q{&apos;adam}local1", &mut tables);
    let expected = vec![
        token_l_st(Token::URIQualifiedName, "Q{&apos;adam}local1", Extent(0, 19), Location(1, 1), vec![
            token_l_st(Token::BracedURILiteral, "&apos;adam", Extent(2, 12), Location(1, 1), vec![
                token_l(Token::PredefinedEntityRef, "&apos;", Extent(2, 8), Location(1, 3)),    
                token_l(Token::UnnamedLiteral, "adam", Extent(8, 12), Location(1, 9)),
            ]),
            token_l(Token::NCName, "local1", Extent(13, 19), Location(1, 14))
        ])
    ];
    assert_eq!(actual, expected);

    let actual = lex("Q{adam&apos;retter}local1", &mut tables);
    let expected = vec![
        token_l_st(Token::URIQualifiedName, "Q{adam&apos;retter}local1", Extent(0, 25), Location(1, 1), vec![
            token_l_st(Token::BracedURILiteral, "adam&apos;retter", Extent(2, 18), Location(1, 1), vec![
                token_l(Token::UnnamedLiteral, "adam", Extent(2, 6), Location(1, 3)),
                token_l(Token::PredefinedEntityRef, "&apos;", Extent(6, 12), Location(1, 7)),
                token_l(Token::UnnamedLiteral, "retter", Extent(12, 18), Location(1, 13))
            ]),
            token_l(Token::NCName, "local1", Extent(19, 25), Location(1, 20))
        ])
    ];
    assert_eq!(actual, expected);

    let actual = lex("Q{&quot;adam}local1", &mut tables);
    let expected = vec![
        token_l_st(Token::URIQualifiedName, "Q{&quot;adam}local1", Extent(0, 19), Location(1, 1), vec![
            token_l_st(Token::BracedURILiteral, "&quot;adam", Extent(2, 12), Location(1, 1), vec![
                token_l(Token::PredefinedEntityRef, "&quot;", Extent(2, 8), Location(1, 3)),    
                token_l(Token::UnnamedLiteral, "adam", Extent(8, 12), Location(1, 9)),
            ]),
            token_l(Token::NCName, "local1", Extent(13, 19), Location(1, 14))
        ])
    ];
    assert_eq!(actual, expected);

    let actual = lex("Q{adam&quot;retter}local1", &mut tables);
    let expected = vec![
        token_l_st(Token::URIQualifiedName, "Q{adam&quot;retter}local1", Extent(0, 25), Location(1, 1), vec![
            token_l_st(Token::BracedURILiteral, "adam&quot;retter", Extent(2, 18), Location(1, 1), vec![
                token_l(Token::UnnamedLiteral, "adam", Extent(2, 6), Location(1, 3)),
                token_l(Token::PredefinedEntityRef, "&quot;", Extent(6, 12), Location(1, 7)),
                token_l(Token::UnnamedLiteral, "retter", Extent(12, 18), Location(1, 13))
            ]),
            token_l(Token::NCName, "local1", Extent(19, 25), Location(1, 20))
        ])
    ];
    assert_eq!(actual, expected);
    
    let actual = lex("Q{&#160;adam}local1", &mut tables);
    let expected = vec![
        token_l_st(Token::URIQualifiedName, "Q{&#160;adam}local1", Extent(0, 19), Location(1, 1), vec![
            token_l_st(Token::BracedURILiteral, "&#160;adam", Extent(2, 12), Location(1, 1), vec![
                token_u32(Token::CharRef, u32("&#160;"), Extent(2, 8), Location(1, 3)),    
                token_l(Token::UnnamedLiteral, "adam", Extent(8, 12), Location(1, 9)),
            ]),
            token_l(Token::NCName, "local1", Extent(13, 19), Location(1, 14))
        ])
    ];
    assert_eq!(actual, expected);

    let actual = lex("Q{adam&#160;retter}local1", &mut tables);
    let expected = vec![
        token_l_st(Token::URIQualifiedName, "Q{adam&#160;retter}local1", Extent(0, 25), Location(1, 1), vec![
            token_l_st(Token::BracedURILiteral, "adam&#160;retter", Extent(2, 18), Location(1, 1), vec![
                token_l(Token::UnnamedLiteral, "adam", Extent(2, 6), Location(1, 3)),
                token_u32(Token::CharRef, u32("&#160;"), Extent(6, 12), Location(1, 7)),
                token_l(Token::UnnamedLiteral, "retter", Extent(12, 18), Location(1, 13))
            ]),
            token_l(Token::NCName, "local1", Extent(19, 25), Location(1, 20))
        ])
    ];
    assert_eq!(actual, expected);

    let actual = lex("Q{&#xa0;adam}local1", &mut tables);
    let expected = vec![
        token_l_st(Token::URIQualifiedName, "Q{&#xa0;adam}local1", Extent(0, 19), Location(1, 1), vec![
            token_l_st(Token::BracedURILiteral, "&#xa0;adam", Extent(2, 12), Location(1, 1), vec![
                token_u32(Token::CharRef, u32("&#xa0;"), Extent(2, 8), Location(1, 3)),    
                token_l(Token::UnnamedLiteral, "adam", Extent(8, 12), Location(1, 9)),
            ]),
            token_l(Token::NCName, "local1", Extent(13, 19), Location(1, 14))
        ])
    ];
    assert_eq!(actual, expected);

    let actual = lex("Q{adam&#xa0;retter}local1", &mut tables);
    let expected = vec![
        token_l_st(Token::URIQualifiedName, "Q{adam&#xa0;retter}local1", Extent(0, 25), Location(1, 1), vec![
            token_l_st(Token::BracedURILiteral, "adam&#xa0;retter", Extent(2, 18), Location(1, 1), vec![
                token_l(Token::UnnamedLiteral, "adam", Extent(2, 6), Location(1, 3)),
                token_u32(Token::CharRef, u32("&#xa0;"), Extent(6, 12), Location(1, 7)),
                token_l(Token::UnnamedLiteral, "retter", Extent(12, 18), Location(1, 13))
            ]),
            token_l(Token::NCName, "local1", Extent(19, 25), Location(1, 20))
        ])
    ];
    assert_eq!(actual, expected);

    let actual = lex("Q{&#xA0;adam}local1", &mut tables);
    let expected = vec![
        token_l_st(Token::URIQualifiedName, "Q{&#xA0;adam}local1", Extent(0, 19), Location(1, 1), vec![
            token_l_st(Token::BracedURILiteral, "&#xA0;adam", Extent(2, 12), Location(1, 1), vec![
                token_u32(Token::CharRef, u32("&#xA0;"), Extent(2, 8), Location(1, 3)),    
                token_l(Token::UnnamedLiteral, "adam", Extent(8, 12), Location(1, 9)),
            ]),
            token_l(Token::NCName, "local1", Extent(13, 19), Location(1, 14))
        ])
    ];
    assert_eq!(actual, expected);

    let actual = lex("Q{adam&#xA0;retter}local1", &mut tables);
    let expected = vec![
        token_l_st(Token::URIQualifiedName, "Q{adam&#xA0;retter}local1", Extent(0, 25), Location(1, 1), vec![
            token_l_st(Token::BracedURILiteral, "adam&#xA0;retter", Extent(2, 18), Location(1, 1), vec![
                token_l(Token::UnnamedLiteral, "adam", Extent(2, 6), Location(1, 3)),
                token_u32(Token::CharRef, u32("&#xA0;"), Extent(6, 12), Location(1, 7)),
                token_l(Token::UnnamedLiteral, "retter", Extent(12, 18), Location(1, 13))
            ]),
            token_l(Token::NCName, "local1", Extent(19, 25), Location(1, 20))
        ])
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

fn u32(num: &str) -> u32 {
    let s = num.to_owned();
    if s.chars().nth(2).unwrap() == 'x' {
        let hex = &s[3..s.len() - 1];
        u32::from_str_radix(hex, 16).unwrap()
    } else {
        let int = &s[2..s.len() - 1];
        u32::from_str(int).unwrap()
    }
}

/// A Token that is expected to be return from the Lexer
/// with an additional literal value that can be checked
/// against an actual token returned from the Lexer.
#[derive(Debug)]
pub struct ExpectedToken {
    pub token: Token,
    pub literal: Option<String>,
    pub sub_tokens: Option<Vec<ExpectedToken>>
}

impl ExpectedToken {
    pub fn with(token: Token) -> ExpectedToken {
        ExpectedToken {
            token: token,
            literal: None,
            sub_tokens: None
        }
    }

    pub fn with_literal(token: Token, literal: String) -> ExpectedToken {
        ExpectedToken {
            token: token,
            literal: Some(literal),
            sub_tokens: None
        }
    }

    pub fn with_literal_and_sub_tokens(token: Token, literal: String, sub_tokens: Vec<ExpectedToken>) -> ExpectedToken {
        ExpectedToken {
            token: token,
            literal: Some(literal),
            sub_tokens: Some(sub_tokens)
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

fn token_u32(token_fn: fn(TokenContextWithUint32) -> Token, value: u32, extent: Extent, location: Location) -> ExpectedToken {
    ExpectedToken::with(token_fn(TokenContextWithUint32::new(TokenContext(extent, location), value)))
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

/// Token with subtokens and additional literal value check
fn token_l_st(token_fn: fn(TokenContextWithSubTokens) -> Token, value: &str, extent: Extent, location: Location, sub_tokens: Vec<ExpectedToken>) -> ExpectedToken {
    ExpectedToken::with_literal_and_sub_tokens(token_fn(TokenContextWithSubTokens::new(TokenContext(extent, location), sub_tokens.iter().map(|st| st.token.clone()).collect())), value.to_string(), sub_tokens)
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

    fn tokens_eq(tables: &'tbl Tables, tokens: &Vec<Token>, other: &Vec<ExpectedToken>) -> bool {
        if tokens.len() != other.len() {
            return false;
        } else {
            for i in 0..tokens.len() {
                let token = &tokens[i];
                let expected_token = &other[i];

                // println!("token={:?}", token);
                // println!("expected_token={:?}", expected_token);

                let literals_match : bool = match &expected_token.literal {
                    Some(expected_literal) => {
                        let extent = token.extent();
                        let actual_literal: &str = tables.buffer.slice(extent.from(), extent.to());
                        expected_literal == actual_literal
                    },
                    None => true
                };

                if !literals_match {
                    return false
                }

                let sub_tokens_match : bool = match token {
                    URIQualifiedName(tcst) => {
                        match &expected_token.sub_tokens {
                            Some(expected_sub_tokens) => Self::tokens_eq(tables, &tcst.sub_tokens, expected_sub_tokens),
                            None if tcst.sub_tokens.len() == 0 => true,
                            _ => false
                        }
                    },
                    _ => true
                };

                if !sub_tokens_match {
                    return false
                }

                if expected_token.token != *token {
                    return false
                }
            }

            return true;
        }
    }
}

impl <'tbl> PartialEq<Vec<ExpectedToken>> for LexResult<'tbl> {
    fn eq(&self, other: &Vec<ExpectedToken>) -> bool {
        Self::tokens_eq(self.tables, &self.tokens, other)
    }
}
