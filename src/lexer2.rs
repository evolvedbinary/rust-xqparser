extern crate bigdecimal;
extern crate num_bigint;

use bigdecimal::BigDecimal;
use num_bigint::BigUint;
use std::str::FromStr;

use crate::xmlspec::XmlSpecification;
use crate::xmlnsspec;
use crate::symbols::Token;
use crate::symbols::TokenContext;
use crate::symbols::TokenContextWithBigUint;
use crate::symbols::TokenContextWithBigDecimal;
use crate::symbols::TokenContextWithStringType;
use crate::symbols::TokenContextWithSubTokens;
use crate::symbols::Tables;
use crate::common::Extent;
use crate::common::Location;


// #[derive(Debug, PartialEq, Eq)]
// pub struct Token {
//     symbol_name: SymbolName,
//     location: Location
// }

// impl Token {
//     pub fn new(symbol_name: SymbolName, location: Location) -> Token {
//         Token {
//             symbol_name,
//             location
//         }
//     }

//     /// A string representation of the token
//     pub fn as_string(&self) -> String {
//         format!("<{:?}, TODO:symbolTablePtr>", self.symbol_name)
//         //return "<".to_owned().push_str(self.symbol_name);// + ">".to_owned()
//     }
// }

/// The context of the Lexer.
/// The context is a slice of the lexer's buffer.
/// The slice contains the current string that the lexer is operating upon.
#[derive(Clone)]
struct Context {
    // buffer
    index: usize,
    length: usize,

    // location
    line: u32,
    column: u32
}

impl Context {
    /// get the start offset of the context
    fn start(&self) -> usize {
        self.index
    }

    /// get the end offset of the context
    fn end(&self) -> usize {
        return self.index + self.length;
    }

    /// prepare the context for processing a new token
    fn reset(&mut self, looked_ahead: usize) {
        self.index = self.index + self.length - looked_ahead;
        self.length = 0;
    }

    /// moves the current location to the next line(s)
    pub fn advance_line_column(&mut self, lines: u32, column: u32) {
        self.line += lines;
        self.column = column;
    }

    pub fn advance_column(&mut self, columns: u32) {
        self.column += columns;
    }

    pub fn set_line_column(&mut self, line: u32, column: u32) {
        self.line = line;
        self.column = column;
    }
}

// trait LexerInput : Iterator<Item = char> {}

/// Function type that represents a lexer state, and whose implementation processes characters for that state
type ProcessFunction<'tbl, XS, I> = fn(lexer: &mut Lexer<'tbl, XS, I>, c: char) -> Option<Token>;

/// Lexer structure
pub struct Lexer<'tbl, XS: XmlSpecification, I: Iterator<Item = char>> {
    xml_spec: XS,
    source: I,                  /// input source for the lexer to process
    ignore_whitespace: bool,    /// when true whitespace tokens are not returned by the lexer
    tables: &'tbl mut Tables,             /// tables for holding symbol attributes

    context: Vec<Context>, /// the current index and length of the string within `Tables::buffer` that is being tokenized and its line and column number

    /// the distance that the lexer is looking ahead
    looked_ahead: usize,

    /// the current state function for processing a character
    process_fn: ProcessFunction<'tbl, XS, I>
}

/// Lexer implementation
impl <'tbl, XS: XmlSpecification, I: Iterator<Item = char>> Lexer<'tbl, XS, I> {

    /// Creates a new instance of the Lexer
    pub fn new(xml_spec: XS, source: I, ignore_whitespace: bool, tables: &'tbl mut Tables) -> Lexer<'tbl, XS, I> {
        Lexer {
            xml_spec,
            source,
            ignore_whitespace,
            tables,
            context: vec![Context {index: 0, length: 0, line: 1, column: 1}],
            looked_ahead: 0,
            process_fn: Self::start_state
        }
    }

    /// Switches the state to the new process function and immediately calls it on `c`
    fn switch_and_run(&mut self, new_process_fn: ProcessFunction<'tbl, XS, I>, c: char) -> Option<Token> {
        self.process_fn = new_process_fn;
        let result = (self.process_fn)(self, c);

        // restore initial state
        self.process_fn = Self::start_state;  // TODO(AR) is this enough of do we need a stack

        return result;
    }

    fn current_context(&self) -> &Context {
        match self.context.last() {
            Some(context) => context,
            None => panic!("No context")
        }
    }

    fn current_context_mut(&mut self) -> &mut Context {
        match self.context.last_mut() {
            Some(context) => context,
            None => panic!("No context")
        }
    }

    fn push_sub_context(&mut self) {
        let mut sub_context = self.current_context().clone();
        sub_context.reset(self.looked_ahead);
        self.context.push(sub_context);
    }

    fn pop_sub_context(&mut self) {
        let looked_ahead = self.looked_ahead;
        match self.context.pop() {
            Some(sub_context) => {
                let mut outer_context = self.current_context_mut();
                outer_context.length = (sub_context.index - outer_context.index) + looked_ahead;  //TODO(AR) temp

                // outer_context.set_line_column(sub_context.line, sub_context.column);
            },
            None => panic!("No context")
        }
    }

    // TODO(AR) is this the most efficient way getting a single character from a string?
    // fn char_at(s: &str, offset: usize) -> Option<char> {
    //     return s.chars().nth(offset);
    // }

    /// Reads the next character to be processed
    fn next_char(&mut self) -> Option<char> {
        if self.looked_ahead > 0 {
            // read from the lookahead
            let offset = self.tables.buffer.len() - self.looked_ahead;
            let maybe_c = self.tables.buffer.char_at(offset);  
            self.looked_ahead -= 1; // back up

            // increment the context
            self.current_context_mut().length += 1;

            return maybe_c;
        } else {
            // read from the input source
            let maybe_c = self.source.next();
            if maybe_c.is_some() {
                // record the new character in our buffer
                let c = maybe_c.unwrap();
                self.tables.buffer.push(c);

                // increment the context
                self.current_context_mut().length += 1;

                return maybe_c
            
            } else {
                // EOF
                return None
            }
        }
    }

    /// set the amount of lookahead
    fn set_looked_ahead(&mut self, looked_ahead: usize) {
        self.looked_ahead = looked_ahead;
    }

    /// Get the buffer context as a string for the token currently being processed
    fn buffer_context_full(&mut self) -> &str {
        self.tables.buffer.slice(self.current_context().start(), self.current_context().end())
    }

    /// Get the buffer context (without look-ahead) as a string for the token currently being processed
    fn buffer_context(&mut self) -> &str {
        self.tables.buffer.slice(self.current_context().start(), self.current_context().end() - self.looked_ahead)
    }

    // TODO(AR) do we need this?
    // fn token_context_postfix(&mut self, postfix_len: usize) -> &str {
    //     let start = self.context.end() - postfix_len;
    //     &self.buffer[postfix_len..]
    // }

    /// Produces the next token from the input, or None
    /// if the of the input is reached.
    fn next_token(&mut self) -> Option<Token> {
        // for each character in the input source
        while let Some(c) = self.next_char() {
            let maybe_token = (self.process_fn)(self, c);  //self.start_state(c);
            
            // TODO(AR) causes unknown runs of chars to be ignored as they return None... is that what we want or should we add a strict mode? useful for ignoring whitespace!
            if maybe_token.is_some() {
                return maybe_token;
            }
        }
        return None;
    }

    /// Creates a token from the current buffer context
    // fn produce_token(&mut self, symbol_name: SymbolName) -> Token {
    //     let token = Token {
    //         symbol_name,
    //         location: self.location
    //     };
    //     self.reset_for_next_token();
    //     return token;
    // }

    fn current_extent(&mut self) -> Extent {
        Extent(self.current_context().start(), self.current_context().end() - self.looked_ahead)
    }

    fn produce_token_with_value<TC, T: Clone>(&mut self, token_context_with_value_fn: fn(TokenContext, T) -> TC, token_fn: fn(TC) -> Token, value: &T) -> Token {
        let token_fn_with_value = |token_context| {
            token_fn(token_context_with_value_fn(token_context, value.clone()))
        };
        self.produce_token(token_fn_with_value)
    }

    fn produce_token_extent_with_value<TC, T: Clone>(&mut self, token_context_with_value_fn: fn(TokenContext, T) -> TC, token_fn: fn(TC) -> Token, extent: Extent, value: &T) -> Token {
        let token_fn_with_value = |token_context| {
            token_fn(token_context_with_value_fn(token_context, value.clone()))
        };
        self.produce_token_extent(token_fn_with_value, extent)
    }

    fn produce_token_extent_location_with_value<TC, T: Clone>(&mut self, token_context_with_value_fn: fn(TokenContext, T) -> TC, token_fn: fn(TC) -> Token, extent: Extent, location: Location, value: &T) -> Token {
        let token_fn_with_value = |token_context| {
            token_fn(token_context_with_value_fn(token_context, value.clone()))
        };
        self.produce_token_extent_location(token_fn_with_value, extent, location)
    }

    //fn produce_token(&mut self, token_fn: fn(TokenContext) -> Token) -> Token {
    fn produce_token(&mut self, token_fn: impl Fn(TokenContext) -> Token) -> Token {
        let extent = self.current_extent();
        self.produce_token_extent(token_fn, extent)
    }

    fn produce_token_extent(&mut self, token_fn: impl Fn(TokenContext) -> Token, extent: Extent) -> Token {
        let lexer_context = self.current_context();
        let token_context = TokenContext(extent, Location(lexer_context.line, lexer_context.column));
        self.produce_token_of(token_fn, token_context)
    }

    fn produce_token_extent_location(&mut self, token_fn: impl Fn(TokenContext) -> Token, extent: Extent, location: Location) -> Token {
        let token_context = TokenContext(extent, location);
        self.produce_token_of(token_fn, token_context)
    }

    // fn produce_token_of<TC>(&mut self, token_fn: fn(TC) -> Token, token_context: TC) -> Token {
    fn produce_token_of<TC>(&mut self, token_fn: impl Fn(TC) -> Token, token_context: TC) -> Token {
        self.reset_for_next_token();
        token_fn(token_context)
    }

    fn reset_for_next_token(&mut self) {
        let looked_ahead = self.looked_ahead;
        let lexer_context = self.current_context_mut();
        // bump column number
        // if self.current_context().length > 0 {
            lexer_context.advance_column(lexer_context.length as u32 - looked_ahead as u32);
        // }
        // reset the buffer context
        lexer_context.reset(looked_ahead);
    }

    // state functions below...

    // TODO(AR) could our state functions return `Token` instead of `Option<Token>`

    // TODO(AR) could we remove the outer loops from our state_functions, instead relying on the function to be executed by the loop around next_token()/process_fn

    /// The initial state of the parser
    //fn start_state(&'a mut self, c: char) -> Option<Token> {
    fn start_state(&mut self, c: char) -> Option<Token> {
        if self.xml_spec.is_whitespace(c as u32) {
            return self.switch_and_run(Lexer::<XS, I>::whitespace_state, c);
        }

        // IntegerLiteral or (DecimalLiteral or Double Literal) starting with a digit
        if is_digit(c) {
            return self.switch_and_run(Lexer::<XS, I>::integer_literal_state, c);
        }

        // Decimal Literal or Double Literal starting with a '.'
        if c == '.' {  // TODO(AR) use a constant 
            return self.switch_and_run(Lexer::<XS, I>::decimal_literal_state, c)
        }

        // StringLiteral
        if c == '"' || c == '\'' {  // TODO(AR) use a constant 
            return self.switch_and_run(Lexer::<XS, I>::string_literal_state, c)
        }
        
        // URIQualifiedName
        if c == 'Q' {
            return self.switch_and_run(Lexer::<XS, I>::uri_qualified_name_state, c)
        }

        panic!(format!("unknown token: '{}'", c))
    }

    /// Processes whitespace.
    ///
    /// https://www.w3.org/TR/xquery-31/#prod-xquery31-S
    ///
    /// This state starts when `c` is one of: \s \t \r \n.
    fn whitespace_state(&mut self, c: char) -> Option<Token> {
        let mut line_count = 0;
        let mut ws_column_count = 1;

        if c == '\n'  {  // TODO(AR) use the constant from fn: is_whitespace
            // record new line
            line_count += 1;
        }

        loop {
            // peek ahead with `c1`
            let maybe_c1 = self.next_char();
            if maybe_c1.is_some() {
                let c1 = maybe_c1.unwrap();
                if self.xml_spec.is_whitespace(c1 as u32) {

                    if c1 == '\n'  {  // TODO(AR) use the constant from fn: is_whitespace
                        // record new line
                        line_count += 1;
                    } else {
                        // record additional ws column
                        ws_column_count += 1;
                    }

                    // c1 is whitespace; check for next char...
                    continue;
                }

                // c1 not whitespace, record that we looked ahead by 1 char
                self.set_looked_ahead(1);  
            }
            
            // found S
            let token = if !self.ignore_whitespace {
                Some(self.produce_token(Token::S))
            } else {
                self.reset_for_next_token();
                None
            };

            // advance line number and reset/advance the column number
            if line_count > 0 {
                let mut lexer_context = self.current_context_mut();
                lexer_context.advance_line_column(line_count, ws_column_count);
            }

            return token;
        }
    }

    /// Processes an IntegerLiteral, or a DecimalLiteral, or DoubleLiteral.
    /// The token variance is due to the fact that we may not be able to
    /// determine the concrete token immediately due to the fact that
    /// DecimalLiteral and DoubleLiteral can share a prefix
    /// with IntegerLiteral.
    /// 
    /// https://www.w3.org/TR/xquery-31/#doc-xquery31-IntegerLiteral
    /// 
    /// This state starts when `c == [0-9]`.
    fn integer_literal_state(&mut self, _: char) -> Option<Token> {
        loop {
            // peek ahead with `c1`
            let maybe_c1 = self.next_char();
            if maybe_c1.is_some() {
                let c1 = maybe_c1.unwrap();
                if is_digit(c1) {
                    // c1 is digit; check for next char...
                    continue;

                } else if c1 == '.' {  // TODO(AR) use a constant
                    // switch to DecimalLiteral
                    return self.switch_and_run(Lexer::<XS, I>::decimal_literal_state, c1);
                
                } else if c1 == 'e' || c1 == 'E' {  // TODO(AR) use a constant
                    // switch to DoubleLiteral
                    return self.switch_and_run(Lexer::<XS, I>::double_literal_state, c1);
                }

                // c1 not digit, record that we looked ahead by 1 char
                self.set_looked_ahead(1);  
            }

            // found IntegerLiteral
            let string_value = self.buffer_context();
            match BigUint::parse_bytes(string_value.as_bytes(), 10) {
                Some(value) => return Some(self.produce_token_with_value(TokenContextWithBigUint::new, Token::IntegerLiteral, &value)),
                None => panic!(format!("unable to parse integer literal: '{}'", self.buffer_context_full()))
            }
        }
    }

    /// Processes a DecimalLiteral, or DoubleLiteral.
    /// The token variance is due to the fact that we may not be able to
    /// determine the concrete token immediately due to the fact that
    /// DoubleLiteral shares a prefix with DecimalLiteral.
    /// 
    /// https://www.w3.org/TR/xquery-31/#doc-xquery31-DecimalLiteral
    /// 
    /// This state starts when `c == '.'`.
    fn decimal_literal_state(&mut self, _: char) -> Option<Token> {
        loop {
            // peek ahead with `c1`
            let maybe_c1 = self.next_char();
            if maybe_c1.is_some() {
                let c1 = maybe_c1.unwrap();
                if is_digit(c1) {
                    // c1 is digit; check for next char...
                    continue;

                } else if c1 == 'e' || c1 == 'E' {  // TODO(AR) use a constant
                    // switch to DoubleLiteral
                    return self.switch_and_run(Lexer::<XS, I>::double_literal_state, c1);
                }

                // c1 not digit, record that we looked ahead by 1 char
                self.set_looked_ahead(1);  
            }
            
            // found DecimalLiteral
            match BigDecimal::from_str(self.buffer_context()) {
                Ok(value) => return Some(self.produce_token_with_value(TokenContextWithBigDecimal::new, Token::DecimalLiteral, &value)),
                Err(error_message) => panic!(format!("unable to parse decimal literal: '{}': {}", self.buffer_context_full(), error_message))
            }
        }
    }

    /// Processes a DoubleLiteral.
    /// 
    /// https://www.w3.org/TR/xquery-31/#doc-xquery31-DoubleLiteral
    /// 
    /// This state starts when `c == 'e' || c == 'E'`.
    fn double_literal_state(&mut self, _: char) -> Option<Token> {
        let mut sign_idx = 0_usize;
        loop {
            // peek ahead with `c1`
            let maybe_c1 = self.next_char();
            if maybe_c1.is_some() {
                let c1 = maybe_c1.unwrap();
                if is_digit(c1) {
                    // c1 is digit; check for next char...
                    continue;

                } else if sign_idx == 0 && (c1 == '+' || c1 == '-') {  // TODO(AR) use a constant
                    // c1 is a sign; check for next char...
                    sign_idx = self.current_context().end();
                    continue;
                }

                // c1 not digit, record that we looked ahead by 1 char
                self.set_looked_ahead(1);  
            }

            if sign_idx == self.current_context().end() {
                // last matched char was sign, but we need digits after it!
                panic!("DoubleLiteral missing digits after sign");
            }
            
            // found DoubleLiteral
            match BigDecimal::from_str(self.buffer_context()) {
                Ok(value) => return Some(self.produce_token_with_value(TokenContextWithBigDecimal::new, Token::DoubleLiteral, &value)),
                Err(error_message) => panic!(format!("unable to parse double literal: '{}': {}", self.buffer_context_full(), error_message))
            }
        }
    }

    /// Processes a StringLiteral.
    /// 
    /// https://www.w3.org/TR/xquery-31/#doc-xquery31-StringLiteral
    /// 
    /// This state starts when `c == '"' || c == '\''`.
    fn string_literal_state(&mut self, c: char) -> Option<Token> {
        let quote_mark = c;

        //TODO(AR) need to fix and reinstate the sub-tokens stuff 

        // let mut sub_tokens = Vec::<Token>::with_capacity(1_usize);  // assume that it is likely that most string literals have just one string run within them!

        // switch `context` to a new sub-context
        // let mut string_context = self.context.clone();
        // self.context.reset(self.looked_ahead);

        let mut prev_quote = false;

        loop {
            // peek ahead with `c1`
            let maybe_c1 = self.next_char();
            if maybe_c1.is_some() {
                let c1 = maybe_c1.unwrap();

                // PredefinedEntityRef
                if c1 == '&' {  // TODO(AR) use a constant
                    // switch to PredefinedEntityRef or CharRef
                    let maybe_token = self.switch_and_run(Lexer::<XS, I>::predefined_entity_ref_state, c1);  //TODO(AR) may raise error!

                    // extend `string_context` to cover the sub-context
                    // string_context.length += self.context.index - string_context.index;

                    // if maybe_token.is_some() {
                    //     sub_tokens.push(maybe_token.unwrap());
                    // } else {
                    //     panic!(format!("Inavlid Ref within StringLiteral: {}", self.token_context_full()));
                    // }
                    continue;
                }

                // EscapeQuot, EscapeApos, or end of StringLiteral
                if c1 == quote_mark {
                    if !prev_quote {
                        // char could mark the end of StringLiteral, or an escape of the quote mark, so check for next char...
                        prev_quote = true;
                        continue;
                    } else {
                        // char is an escape of the quote mark

                        // if c == '"' {  // TODO(AR) use a constant
                        //     sub_tokens.push(self.produce_token(SymbolName::EscapeQuot));
                        // } else if c == '\'' {  // TODO(AR) use a constant
                        //     sub_tokens.push(self.produce_token(SymbolName::EscapeApos))
                        // } else {
                        //     panic!(format!("Inavlid escape within StringLiteral: {}", self.token_context_full()));
                        // }

                        prev_quote = false;
                        continue;
                    }
                }

                // end of StringLiteral
                if prev_quote {
                    // previous iteration was the end of the string

                    // c1 not part of the StringLiteral, record that we looked ahead by 1 char
                    self.set_looked_ahead(1);

                    // found StringLiteral

                    // TODO(AR) store sub_tokens
                    let is_quote = c == '"'; // TODO(AR) use a constant 
                    // ignore start and end quote/apostrophe
                    let extent = Extent(self.current_context().start() + 1, (self.current_context().end() - self.looked_ahead) - 1);
                    return Some(self.produce_token_extent_with_value(TokenContextWithStringType::new, Token::StringLiteral, extent, &is_quote));
                }

                // TODO(AR) move to bottom as default!
                // [^"&] or [^'&] depdending on the quote type... just another character in the literal
                if c1 != quote_mark && c1 != '&' {  // TODO(AR) use a constant
                    continue;
                }

            } else if prev_quote {
                // previous iteration was the end of the string

                //TODO(AR) can we abstract this as it is a copy of the code above!

                // c1 not part of the StringLiteral, record that we looked ahead by 1 char

                //TODO(AR) what to do here?
                //self.set_looked_ahead(0);

                // found StringLiteral

                // TODO(AR) store sub_tokens
                let is_quote = c == '"'; // TODO(AR) use a constant 
                // ignore start and end quote/apostrophe
                let extent = Extent(self.current_context().start() + 1, (self.current_context().end() - self.looked_ahead) - 1);
                return Some(self.produce_token_extent_with_value(TokenContextWithStringType::new, Token::StringLiteral, extent, &is_quote));
            } else {
                break;  // TODO(AR) should we instead raise an error here?
            }
        }

        panic!("incomplete string")
    }

    /// Processes a PredefinedEntityRef, or CharRef.
    /// The token variance is due to the fact that we may not be able to
    /// determine the concrete token immediately due to the fact that
    /// CharRef shares a prefix with PredefinedEntityRef.
    /// 
    /// https://www.w3.org/TR/xquery-31/#doc-xquery31-PredefinedEntityRef
    /// 
    /// This state starts when `c == '&'`.
    fn predefined_entity_ref_state(&mut self, _: char) -> Option<Token> {
        // read ahead with `c1`, `c2`, and `c3`

        //TODO(AR) write a loop {} based variant of this function to see if it would be simpler!

        let maybe_c1 = self.next_char();
        if maybe_c1.is_some() {
            let c1: char = maybe_c1.unwrap();

            if c1 == '#' {
                return self.switch_and_run(Lexer::<XS, I>::char_ref_state, c1);
            }

            let maybe_c2c3 = self.next_chars(3);
            if maybe_c2c3.is_some() {
                let c2c3 = maybe_c2c3.unwrap();
                let c2: char = c2c3[0];
                let c3: char = c2c3[1];

                // TODO(AR) use constants instead of literal chars below

                if (c1 == 'l' || c1 == 'g') && c2 == 't' && c3 == ';' {
                    // consumed: lt or gt
                    return Some(self.produce_token(Token::PredefinedEntityRef));  //TODO(AR) store in symbol table that this is a lt or gt
                }

                if c1 == 'a' {
                    if c2 == 'm' && c3 == 'p' {
                        // consumed: amp
                        let maybe_c4 = self.next_char();
                        if maybe_c4.is_some() && maybe_c4.unwrap() == ';' {
                            return Some(self.produce_token(Token::PredefinedEntityRef));  //TODO(AR) store in symbol table that this is an amp
                        }
                    }

                    if c2 == 'p' && c3 == 'o' {
                        // read ahead with `c3` and `c4`
                        let maybe_c3c4 = self.next_chars(2);
                        if maybe_c3c4.is_some() {
                            let c3c4 = maybe_c3c4.unwrap();
                            let c3: char = c3c4[0];
                            let c4: char = c3c4[1];

                            if c3 == 's' && c4 == ';' {
                                // consumed: apos
                                return Some(self.produce_token(Token::PredefinedEntityRef));  //TODO(AR) store in symbol table that this is an apos
                            }
                        }
                    }
                }

                if c1 == 'q' && c2 == 'u' && c3 == 'o' {
                    // read ahead with `c3` and `c4`
                    let maybe_c3c4 = self.next_chars(2);
                    if maybe_c3c4.is_some() {
                        let c3c4 = maybe_c3c4.unwrap();
                        let c3: char = c3c4[0];
                        let c4: char = c3c4[1];

                        if c3 == 't' && c4 == ';' {
                            // consumed: quot
                            return Some(self.produce_token(Token::PredefinedEntityRef));  //TODO(AR) store in symbol table that this is a quot
                        }
                    }
                }
            }
        }
        
        panic!(format!("invalid PredefinedEntityRef: {}", self.buffer_context_full()));
    }

    /// Processes a CharRef.
    /// 
    /// https://www.w3.org/TR/xquery-31/#prod-xquery31-CharRef
    /// 
    /// This state starts when `c == '#'`.
    fn char_ref_state(&mut self, _: char) -> Option<Token> {
        let mut iteration = 0_usize;
        let mut is_hexidecimal = false;
        
        // TODO(AR) use constants instead of literal chars below

        loop {
            iteration += 1;

            // peek ahead with `c1`
            let maybe_c1 = self.next_char();
            if maybe_c1.is_some() {
                let c1 = maybe_c1.unwrap();

                if c1 == 'x' && (!is_hexidecimal) && iteration == 1 {
                    is_hexidecimal = true;
                    continue;
                }

                if is_digit(c1) {
                    continue;
                }

                if is_hexidecimal && (('A' <= c1 && c1 <= 'Z') || ('a' <= c1 && c1 <= 'z')) {
                    continue;
                }

                if c1 == ';' {
                    // check codepoint as per `WFC: Legal Character`
                    let codepoint =
                            if is_hexidecimal {
                                let start = self.current_context().start() + 2;
                                let end = self.current_context().end() - 3;
                                let hex = self.tables.buffer.slice(start, end);
                                u32::from_str_radix(hex, 16).unwrap()
                            } else {
                                // integer
                                let start = self.current_context().start() + 1;
                                let end = self.current_context().end() - 2;
                                let int = self.tables.buffer.slice(start, end);
                                u32::from_str(int).unwrap()
                            };

                    if !self.xml_spec.wfc_legal_character(codepoint) {
                        panic!(format!("Invalid codepoint in CharRef: {}", self.buffer_context_full()));
                    }
                    
                    // TODO(AR) attach the codepoint to the produced Token... then we don't need to parse/check it again in the parser!

                    // end of CharRef
                    return Some(self.produce_token(Token::CharRef));  // TODO(AR) store in symbol table value of CharRef
                }

                // c1 not valid, record that we looked ahead by 1 char
                self.set_looked_ahead(1);
            }

            panic!(format!("invalid CharRef: {}", self.buffer_context()));
        }
    }

    /// Processes a URIQualifiedName.
    /// 
    /// https://www.w3.org/TR/xquery-31/#doc-xquery31-URIQualifiedName
    /// 
    /// This state starts when `c == 'Q'`.
    fn uri_qualified_name_state(&mut self, c: char) -> Option<Token> {
        // switch `context` to a new sub-context
        self.push_sub_context();

        // 1. process BracedURILiteral
        let maybe_token = self.switch_and_run(Lexer::<XS, I>::braced_uri_literal_state, c);  //TODO(AR) may raise error!

        let sub_token1 =
                if maybe_token.is_some() {
                    maybe_token.unwrap()
                } else {
                    panic!(format!("Inavlid BracedURILiteral within URIQualifiedName: {}", self.buffer_context()));
                };

        // TODO(AR) why do we need this?
        // adjust the line column
        self.current_context_mut().advance_column(1);
        
        // 2. process NCName
        let maybe_token = self.switch_and_run(Lexer::<XS, I>::nc_name_state, c);  //TODO(AR) may raise error!

        let sub_token2 =
                if maybe_token.is_some() {
                    maybe_token.unwrap()
                } else {
                    panic!(format!("Inavlid NCName within URIQualifiedName: {}", self.buffer_context()));
                };
        
        // found URIQualifiedName
        let sub_tokens = vec![sub_token1, sub_token2];

        // restore outer context
        self.pop_sub_context();

        return Some(self.produce_token_with_value(TokenContextWithSubTokens::new, Token::URIQualifiedName, &sub_tokens));
    }

    /// Processes a BracedURILiteral.
    /// 
    /// https://www.w3.org/TR/xquery-31/#doc-xquery31-BracedURILiteral
    /// 
    /// This state starts when `c == 'Q'`.
    fn braced_uri_literal_state(&mut self, _: char) -> Option<Token> {
        let mut iteration = 0_usize;
        let mut sub_tokens = Vec::<Token>::with_capacity(1_usize);

        // switch `context` to a new sub-context
        // let mut braced_uri_literal_context = self.context.clone();
        // self.context.reset(self.looked_ahead);

        // TODO(AR) what other things can start with a 'Q' -- QName?

        loop {
            iteration += 1;

            // peek ahead with `c1`
            let maybe_c1 = self.next_char();
            if maybe_c1.is_some() {
                let c1 = maybe_c1.unwrap();

                if iteration == 1 {
                    if c1 == '{' {  // TODO(AR) use a constant
                        continue;
                    }
                
                } else {

                    // PredefinedEntityRef
                    if c1 == '&' {  // TODO(AR) use a constant
                        // switch to PredefinedEntityRef or CharRef
                        let maybe_token = self.switch_and_run(Lexer::<XS, I>::predefined_entity_ref_state, c1);  //TODO(AR) may raise error!

                        // extend `braced_uri_literal_context` to cover the sub-context
                        // braced_uri_literal_context.length += self.context.index - braced_uri_literal_context.index;

                        if maybe_token.is_some() {
                            sub_tokens.push(maybe_token.unwrap());
                        } else {
                            panic!(format!("Inavlid Ref within BracedURILiteral: {}", self.buffer_context()));
                        }
                        continue;
                    }

                    // [^&{}]... just another character in the literal
                    if c1 != '&' && c1 != '{' && c1 != '}' {  // TODO(AR) use a constant
                        continue;
                    }

                    // end of BracedURILiteral
                    if c1 == '}' {  // TODO(AR) use a constant

                        // found BracedURILiteral
                        // ignore wrapping Q{}
                        let extent = Extent(self.current_context().start() + 1, (self.current_context().end() - self.looked_ahead) - 1);
                        return Some(self.produce_token_extent(Token::BracedURILiteral, extent));  // TODO(AR) store sub-tokens
                    }
                }

                // c1 not viable, record that we looked ahead by 1 char
                self.set_looked_ahead(1);
            }

            panic!(format!("invalid BracedURILiteral: {}", self.buffer_context()));
        }
    }


    /// Processes an NCName.
    /// 
    /// https://www.w3.org/TR/xquery-31/#prod-xquery31-NCName
    /// 
    /// This state starts when `c` is the character before the NCName
    fn nc_name_state(&mut self, _: char) -> Option<Token> {
        let mut iteration = 0_usize;

        loop {
            iteration += 1;

            // peek ahead with `c1`
            let maybe_c1 = self.next_char();
            if maybe_c1.is_some() {
                let c1 = maybe_c1.unwrap();

                if iteration == 1 && xmlnsspec::is_nc_name_start_char(&self.xml_spec, c1 as u32) {
                    continue;
                } else if xmlnsspec::is_nc_name_char(&self.xml_spec, c1 as u32) {
                    continue;
                } else if !self.xml_spec.is_whitespace(c1 as u32) {
                    panic!(format!("invalid NCName: {}", self.buffer_context()));
                }

                self.set_looked_ahead(1);
            }

            // found NCName
            return Some(self.produce_token(Token::NCName));
        }   
    }



    // fn next_chars(&mut self, num: usize) -> Option<&str> {
    //     for _ in 0..num {
    //         if self.next_char().is_none() {
    //             return None
    //         }
    //     }
    //     return Some(self.token_context_postfix(num))
    // }

     fn next_chars(&mut self, num: usize) -> Option<Vec<char>> {
        let mut vec = Vec::with_capacity(num);
        for _ in 0..num {
            match self.next_char() {
                Some(c) => vec.push(c),
                None => return None
            }
        }
        return Some(vec);
    }
}

impl <'tbl, XS: XmlSpecification, I: Iterator<Item = char>> Iterator for Lexer<'tbl, XS, I> {
    type Item = Token;

    //fn next(&mut self) -> Option<Token> {
    fn next(&mut self) -> Option<Self::Item> {
        self.next_token()
    }
}

/// Determines if the character is a digit
/// as defined by https://www.w3.org/TR/xquery-31/#prod-xquery31-Digits
fn is_digit(c: char) -> bool {
    '0' <= c && c <= '9'
}
