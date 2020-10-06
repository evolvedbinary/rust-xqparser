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
    looked_ahead: usize,

    // location
    line: u32,
    column: u32
}

fn TRACE(msg: std::fmt::Arguments) {
    // println!("{}", msg);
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
        TRACE(format_args!("## reset_start\t\t\t\tidx: {}, len: {}, la: {}", self.index, self.length, looked_ahead));
        self.index = self.index + self.length - looked_ahead;
        self.length = 0;
        TRACE(format_args!("## reset_end\t\t\t\tidx: {}, len: {}, la: {}", self.index, self.length, looked_ahead));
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

/// Lexer structure
pub struct Lexer<'tbl, XS: XmlSpecification, I: Iterator<Item = char>> {
    xml_spec: XS,
    source: I,                  /// input source for the lexer to process
    ignore_whitespace: bool,    /// when true whitespace tokens are not returned by the lexer
    tables: &'tbl mut Tables,             /// tables for holding symbol attributes

    context: Vec<Context>, /// the current index and length of the string within `Tables::buffer` that is being tokenized and its line and column number

    temp: Vec<Context>,  // TODO(AR) temp context

    /// the distance that the lexer is looking ahead
    looked_ahead: usize,

    /// the current state function for processing a character
    process_fn: fn(lexer: &mut Self, c: char) -> Option<Token>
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
            context: vec![Context {index: 0, length: 0, looked_ahead: 0, line: 1, column: 1}],
            temp: vec![],  // TODO(AR) temp
            looked_ahead: 0,
            process_fn: Self::start_state
        }
    }


    fn switch_and_run(&mut self, new_process_fn: fn(lexer: &mut Self, c: char) -> Option<Token>, c: char) -> Option<Token> {
        self.switch_and_run_new(new_process_fn, c, true)
    }

    /// Switches the state to the new process function and immediately calls it on `c`
    fn switch_and_run_new(&mut self, new_process_fn: fn(lexer: &mut Self, c: char) -> Option<Token>, c: char, new_context: bool) -> Option<Token> {
        let prev_state_fn = self.process_fn;

        self.process_fn = new_process_fn;

// LOOK HERE ADAM!!!

//TODO(AR) what about if we took a flag about whether to push/pop the context?
// for example in IntegerLiteral where we then go to decimal or double literal - we likely
//don't want to push/pop the context



        // TODO(AR) temp context
        if new_context {
            let ctx_copy = self.current_context().clone();
            self.temp.push(ctx_copy);
        }

        let result = (self.process_fn)(self, c);

        // TODO(AR) temp context  -- perhas this should be in produce_token()? with a check here that to make sure we pop if result is None
        if new_context {
            self.temp.pop();
        }
        // let state_context = self.temp.pop();
        // match &result {
        //     Some(token) => self.update_extent(token, &state_context.unwrap()),
        //     None => ()
        // }

        // restore initial state
        self.process_fn = prev_state_fn;

        return result;
    }

    // fn update_extent(&self, token: &Token, state_context: &Context) {
    //     let start_index = state_context.index;
    //     let end_index = if self.current_context().length == 0 { self.current_context().index - 1 } else { self.current_context().index };
    //     let length = (end_index - start_index) + self.looked_ahead; // taken from pop_sub_context
    //     let extent = Extent(start_index, (start_index + length) - self.looked_ahead);  // taken from current_extent i.e. (context.end()) - looked_ahead
        
    //     //println!("{:?}", token);
    //     //println!("NEW {:?}\n", extent);
    // }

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
        // let mut sub_context = self.current_context().clone();
        // TRACE(format_args!("** PUSH CTX\t\t\t\tidx: {}, len: {}, la: {}", sub_context.index, sub_context.length, self.looked_ahead));
        // sub_context.reset(self.looked_ahead);
        // TRACE(format_args!("** PUSHED SUB_CTX\t\t\tidx: {}, len: {}, la: {}", sub_context.index, sub_context.length, self.looked_ahead));
        // self.context.push(sub_context);
    }

    fn pop_sub_context(&mut self) {
        // let looked_ahead = self.looked_ahead;
        // match self.context.pop() {
        //     Some(sub_context) => {

        //         TRACE(format_args!("** POP SUB_CTX\t\t\t\tidx: {}, len: {}, la: {}", sub_context.index, sub_context.length, looked_ahead));

        //         let mut outer_context = self.current_context_mut();

        //         TRACE(format_args!("**     CTX\t\t\t\tidx: {}, len: {}, la: {}", outer_context.index, outer_context.length, looked_ahead));

        //         outer_context.length = (sub_context.index - outer_context.index) + looked_ahead;  //TODO(AR) temp

        //         TRACE(format_args!("**     ADJ_CTX\t\t\t\tidx: {}, len: {}, la: {}", outer_context.index, outer_context.length, looked_ahead));

        //         // outer_context.set_line_column(sub_context.line, sub_context.column);
        //     },
        //     None => panic!("No context")
        // }
    }

    // TODO(AR) is this the most efficient way getting a single character from a string?
    // fn char_at(s: &str, offset: usize) -> Option<char> {
    //     return s.chars().nth(offset);
    // }

    /// Reads the next character to be processed
    fn next_char(&mut self) -> Option<char> {

        TRACE(format_args!("## next_char_start\t\t\tidx: {}, len: {}, la: {}", self.current_context().index, self.current_context().length, self.looked_ahead));

        if self.looked_ahead > 0 {
            // read from the lookahead
            let offset = self.tables.buffer.len() - self.looked_ahead;
            let maybe_c = self.tables.buffer.char_at(offset);  
            self.looked_ahead -= 1; // back up

            // increment the context
            self.current_context_mut().length += 1;

            TRACE(format_args!("## next_char_end\t\t\tidx: {}, len: {}, la: {}", self.current_context().index, self.current_context().length, self.looked_ahead));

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

                TRACE(format_args!("## next_char_end\t\t\tidx: {}, len: {}, la: {}", self.current_context().index, self.current_context().length, self.looked_ahead));

                return maybe_c
            
            } else {
                // EOF
                return None
            }
        }
    }

    /// set the amount of lookahead
    // fn set_looked_ahead(&mut self, looked_ahead: usize) {
    //     self.looked_ahead = looked_ahead;
    // }

    fn advance_looked_ahead(&mut self) {
        self.looked_ahead += 1;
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

    fn token_location(&self) -> Location {
        let token_context = match self.temp.last() {
            Some(context) => context,
            None =>
                return Location(self.current_context().line, self.current_context().column)
                //panic!("No context")
        };
        
        if token_context.length == 0 {
            // TODO(AR) is this correct?
            Location(token_context.line, token_context.column - 1)
        } else {
            Location(token_context.line, token_context.column)
        }
    }

    fn token_extent(&self) -> Extent {
        // TODO(AR) could be in a current_token_context function?
        let token_context = match self.temp.last() {
            Some(context) => context,
            None =>
                return Extent(self.current_context().start(), self.current_context().end() - self.looked_ahead)
            //panic!("No context")
        };

        // let token_start_index =
        //     if token_context.length == 0 {
        //         token_context.index
        //     } else {
        //         token_context.index + (token_context.length - 1)
        //     };

        // let token_start_index =
        //     if token_context.length == 0 {
        //         token_context.index - 1   // TODO(AR) is this Correct?
        //     } else {
        //         token_context.index + (token_context.length - 1)
        //     };

        let current_start_index = self.current_context().index;
        let current_length = self.current_context().length;

        let token_start_index =
            //IF(AND(B4=0,E4=0, D4=0), 0
            if current_start_index == 0 && token_context.index == 0 && self.looked_ahead == 0 {
                0
            // } else if current_start_index == token_context.index && current_length == 0 && token_context.length == 0 {
            //     token_context.index  // TODO(AR) is this also correct?

                //IF(F4=0, E4 - 1
            } else if token_context.length == 0 {
                token_context.index - 1  + self.looked_ahead // TODO(AR) is this Correct?
            } else {
                token_context.index + (token_context.length - 1)
            };

        let token_end_index =
            if current_start_index == 0 {
                current_length - self.looked_ahead
            } else {

                //IF(AND(B4=E4, C4>F4, D4=0), H4+C4
                if current_start_index == token_context.index && current_length > token_context.length && self.looked_ahead == 0 {
                    token_start_index + current_length

                //IF(AND(B4=E4, C4=F4, D4=0), B4+C4
                } else if current_start_index == token_context.index && current_length == token_context.length && self.looked_ahead == 0 {
                    current_start_index + current_length

                } else {

                    let token_extent = token_context.index + token_context.length;
                    let context_extent = current_start_index + current_length;
                    
                    // let token_extent = token_context.index + token_context.length - token_context.looked_ahead;
                    // let context_extent = current_start_index + current_length - self.looked_ahead;

                    // let token_extent = token_context.index + token_context.length - self.looked_ahead;
                    // let context_extent = current_start_index + current_length - self.looked_ahead;

                    let diff = context_extent - token_extent;
                    token_start_index + diff
                }
            };
        

        //token_context.index + (token_context.length - 1);

        //TODO(AR) prev
        // let start_index = token_context.index;
        // let end_index = if self.current_context().length == 0 { self.current_context().index - 1 } else { self.current_context().index };
        // let length = (end_index - start_index) + self.looked_ahead; // taken from pop_sub_context
        // let extent = Extent(start_index, (start_index + length) - self.looked_ahead);  // taken from current_extent i.e. (context.end()) - looked_ahead

        let extent = Extent(token_start_index, token_end_index);

        // println!("NEW Extent: {:?}", extent);

        return extent;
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
        // let extent = self.current_extent();

        //TODO(AR) temp context
        let extent = self.token_extent();

        self.produce_token_extent(token_fn, extent)
    }

    fn produce_token_extent(&mut self, token_fn: impl Fn(TokenContext) -> Token, extent: Extent) -> Token {
        let lexer_context = self.current_context();
        
        //let token_location = Location(lexer_context.line, lexer_context.column);
        //TODO(AR) temp context
        let token_location = self.token_location();

        let token_context = TokenContext(extent, token_location);
        self.produce_token_of(token_fn, token_context)
    }

    fn produce_token_extent_location(&mut self, token_fn: impl Fn(TokenContext) -> Token, extent: Extent, location: Location) -> Token {
        let token_context = TokenContext(extent, location);
        self.produce_token_of(token_fn, token_context)
    }

    // fn produce_token_of<TC>(&mut self, token_fn: fn(TC) -> Token, token_context: TC) -> Token {
    fn produce_token_of<TC>(&mut self, token_fn: impl Fn(TC) -> Token, token_context: TC) -> Token {
        self.reset_for_next_token();
        let token = token_fn(token_context);
        // println!("PRODUCED: {:?}\n", token);
        token
    }

    fn reset_for_next_token(&mut self) {
        TRACE(format_args!("## reset_for_next_token_start\t\tidx: {}, len: {}, la: {}", self.current_context().index, self.current_context().length, self.looked_ahead));
        let looked_ahead = self.looked_ahead;
        let lexer_context = self.current_context_mut();
        // bump column number
        // if self.current_context().length > 0 {
        //     lexer_context.advance_column(lexer_context.length as u32 - looked_ahead as u32);
        // }
        if lexer_context.length > 0 {
            lexer_context.advance_column(lexer_context.length as u32 - looked_ahead as u32);
        }

        // reset the buffer context
        lexer_context.reset(looked_ahead);

        TRACE(format_args!("## reset_for_next_token_end\t\tidx: {}, len: {}, la: {}", self.current_context().index, self.current_context().length, self.looked_ahead));
    }

    // state functions below...

    // TODO(AR) could our state functions return `Token` instead of `Option<Token>`

    // TODO(AR) could we remove the outer loops from our state_functions, instead relying on the function to be executed by the loop around next_token()/process_fn

    /// The initial state of the parser
    //fn start_state(&'a mut self, c: char) -> Option<Token> {
    fn start_state(&mut self, c: char) -> Option<Token> {
        if self.xml_spec.is_whitespace(c as u32) {
            return self.switch_and_run_new(Self::whitespace_state, c, true);
        }

        // IntegerLiteral or (DecimalLiteral or Double Literal) starting with a digit
        if is_digit(c) {
            return self.switch_and_run_new(Self::integer_literal_state, c, true);
        }

        // Decimal Literal or Double Literal starting with a '.'
        if c == '.' {  // TODO(AR) use a constant 
            return self.switch_and_run_new(Self::decimal_literal_state, c, true)
        }

        // StringLiteral
        if c == '"' || c == '\'' {  // TODO(AR) use a constant 
            return self.switch_and_run_new(Self::string_literal_state, c, true)
        }
        
        // URIQualifiedName
        if c == 'Q' {
            println!("switch_and_run(uri_qualified_name_state)");
            return self.switch_and_run_new(Self::uri_qualified_name_state, c, true)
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
                self.advance_looked_ahead();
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
                    
                    return self.switch_and_run_new(Self::decimal_literal_state, c1, false);

                    // TODO(AR) test this alternative approach?
                    // return match self.switch_and_run(Self::decimal_literal_state, c1) {
                    //     Some(Token::DecimalLiteral(tc)) =>
                    //         Some(self.produce_token_with_value(TokenContextWithBigDecimal::new, Token::DecimalLiteral, tc.value())),
                    //     Some(Token::DoubleLiteral(tc)) =>
                    //         Some(self.produce_token_with_value(TokenContextWithBigDecimal::new, Token::DoubleLiteral, tc.value())),
                    //     Some(_) => panic!("decimal_literal_state produced non-decimal result"),
                    //     None => None
                    // };
                
                } else if c1 == 'e' || c1 == 'E' {  // TODO(AR) use a constant
                    // switch to DoubleLiteral
                    return self.switch_and_run_new(Self::double_literal_state, c1, false);
                }

                // c1 not digit, record that we looked ahead by 1 char
                self.advance_looked_ahead();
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
                    return self.switch_and_run_new(Self::double_literal_state, c1, false);
                }

                // c1 not digit, record that we looked ahead by 1 char
                self.advance_looked_ahead();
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
                self.advance_looked_ahead();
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
                    let maybe_token = self.switch_and_run(Self::predefined_entity_ref_state, c1);  //TODO(AR) may raise error!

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
                    self.advance_looked_ahead();

                    // found StringLiteral

                    // TODO(AR) store sub_tokens
                    let is_quote = c == '"'; // TODO(AR) use a constant 
                    // ignore start and end quote/apostrophe
                    let extent = self.token_extent();
                    let short_extent = Extent(extent.0 + 1, extent.1 - 1);
                    //let short_extent = Extent(self.current_context().start() + 1, (self.current_context().end() - self.looked_ahead) - 1);

                    return Some(self.produce_token_extent_with_value(TokenContextWithStringType::new, Token::StringLiteral, short_extent, &is_quote));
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
                //self.advance_looked_ahead();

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
                return self.switch_and_run(Self::char_ref_state, c1);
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
                self.advance_looked_ahead();
            }

            panic!(format!("invalid CharRef: {}", self.buffer_context()));
        }
    }

    fn TRACE(&self, msg: &str) {
        // print!("{}", msg);
        // TRACE(format_args!("idx: {}, len: {}, la: {}", self.current_context().index, self.current_context().length, self.looked_ahead));
    }

    /// Processes a URIQualifiedName.
    /// 
    /// https://www.w3.org/TR/xquery-31/#doc-xquery31-URIQualifiedName
    /// 
    /// This state starts when `c == 'Q'`.
    fn uri_qualified_name_state(&mut self, c: char) -> Option<Token> {
        
        self.TRACE("URIQualifiedName (start)\t\t");
        
        //TODO(AR) TEMP CONTEXT
        let start_index = self.current_context().index;

        // switch `context` to a new sub-context
        self.push_sub_context();
        

        self.TRACE("URIQualifiedName (after-push)\t\t");

        // 1. process BracedURILiteral
        println!("switch_and_run(braced_uri_literal_state)");
        let maybe_token = self.switch_and_run(Self::braced_uri_literal_state, c);  //TODO(AR) may raise error!

        self.TRACE("URIQualifiedName (after-braced)\t\t");

        let sub_token1 =
                if maybe_token.is_some() {
                    maybe_token.unwrap()
                } else {
                    panic!(format!("Inavlid BracedURILiteral within URIQualifiedName: {}", self.buffer_context()));
                };

        // TODO(AR) why do we need this?
        // adjust the line column
        // self.current_context_mut().advance_column(1);
        
        // 2. process NCName
        println!("switch_and_run(nc_name_state)");
        let maybe_token = self.switch_and_run(Self::nc_name_state, c);  //TODO(AR) may raise error!

        self.TRACE("URIQualifiedName (after nc-name)\t");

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

        self.TRACE("URIQualifiedName (after-pop)\t\t");

        //TODO(AR) TEMP CONTEXT
        // let end_index = if self.current_context().length == 0 { self.current_context().index - 1 } else { self.current_context().index };
        // let length = (end_index - start_index) + self.looked_ahead; // taken from pop_sub_context
        // let extent = Extent(start_index, (start_index + length) - self.looked_ahead);  // taken from current_extent i.e. (context.end()) - looked_ahead
        // return Some(self.produce_token_extent_with_value(TokenContextWithSubTokens::new, Token::URIQualifiedName, extent, &sub_tokens));
        return Some(self.produce_token_with_value(TokenContextWithSubTokens::new, Token::URIQualifiedName, &sub_tokens));

        //return Some(self.produce_token_with_value(TokenContextWithSubTokens::new, Token::URIQualifiedName, &sub_tokens));
    }

    /// Processes a BracedURILiteral.
    /// 
    /// https://www.w3.org/TR/xquery-31/#doc-xquery31-BracedURILiteral
    /// 
    /// This state starts when `c == 'Q'`.
    fn braced_uri_literal_state(&mut self, _: char) -> Option<Token> {
        let mut iteration = 0_usize;
        let mut sub_tokens = Vec::<Token>::with_capacity(1_usize);

        //TODO(AR) TEMP CONTEXT
        let start_index = self.current_context().index;

        // switch `context` to a new sub-context
        // self.push_sub_context();

        // TODO(AR) what other things can start with a 'Q' -- QName?

        self.TRACE("   BracedURILiteral (start)\t\t");

        // let mut needpop = false;

        loop {
            iteration += 1;

            // peek ahead with `c1`
            let maybe_c1 = self.next_char();
            if maybe_c1.is_some() {
                let c1 = maybe_c1.unwrap();

                if iteration == 1 {
                    if c1 == '{' {  // TODO(AR) use a constant

                        // switch `context` to a new sub-context
                        // self.push_sub_context();  //TODO(AR) should this be here or before the loop?
                        // needpop = true;

                        self.TRACE("   BracedURILiteral (after-push)\t");

                        continue;
                    }
                
                } else {

                    // PredefinedEntityRef
                    if c1 == '&' {  // TODO(AR) use a constant
                        // switch to PredefinedEntityRef or CharRef

                        println!("switch_and_run(predefined_entity_ref_state)");
                        let maybe_token = self.switch_and_run(Self::predefined_entity_ref_state, c1);  //TODO(AR) may raise error!

                        self.TRACE("   BracedURILiteral (after-predef)\t");

                        if maybe_token.is_some() {
                            sub_tokens.push(maybe_token.unwrap());
                        } else {
                            panic!(format!("Inavlid Ref within BracedURILiteral: {}", self.buffer_context()));
                        }

                        // TODO(AR) why do we need this?
                        // adjust the line column
                        // self.current_context_mut().advance_column(1);

                        continue;
                    }

                    // [^&{}]... just another character in the literal
                    if c1 != '&' && c1 != '{' && c1 != '}' {  // TODO(AR) use a constant

                        println!("switch_and_run(braced_uri_literal_unamed_literal_state)");
                        let maybe_token = self.switch_and_run(Self::braced_uri_literal_unamed_literal_state, c1);  //TODO(AR) may raise error!

                        self.TRACE("   BracedURILiteral (after-unlit)\t");

                        if maybe_token.is_some() {
                            sub_tokens.push(maybe_token.unwrap());
                        } else {
                            panic!(format!("Inavlid Ref within BracedURILiteral: {}", self.buffer_context()));
                        }

                        // TODO(AR) why do we need this?
                        // adjust the line column
                        // self.current_context_mut().advance_column(1);

                        continue;
                    }

                    // end of BracedURILiteral
                    if c1 == '}' {  // TODO(AR) use a constant

                        // found BracedURILiteral

                        // restore outer context
                        // if needpop {
                        //     self.pop_sub_context();
                        //     self.advance_looked_ahead();
                        //     needpop = false;
                        //     continue;
                        // }

                        self.TRACE("   BracedURILiteral (after-pop)\t\t");

                        //TODO(AR) TEMP CONTEXT
                        // let end_index = if self.current_context().length == 0 { self.current_context().index - 1 } else { self.current_context().index };
                        // let length = (end_index - start_index) + self.looked_ahead; // taken from pop_sub_context
                        // let extent = Extent(start_index, (start_index + length) - self.looked_ahead);  // taken from current_extent i.e. (context.end()) - looked_ahead
                        let extent = self.token_extent();
                        let short_extent =
                            // if sub_tokens.is_empty() {
                            //     Extent(extent.0 + 2, extent.1 - 2)
                            // } else {
                                Extent(extent.0 + 2, extent.1 - 1);
                            // };

                        // ignore wrapping Q{}
                        // let short_extent = Extent(self.current_context().start() + 1, (self.current_context().end() - self.looked_ahead) - 1);
                        return Some(self.produce_token_extent_with_value(TokenContextWithSubTokens::new, Token::BracedURILiteral, short_extent, &sub_tokens));
                    }
                }

                // c1 not viable, record that we looked ahead by 1 char
                self.advance_looked_ahead();
            }

            panic!(format!("invalid BracedURILiteral: {}", self.buffer_context()));
        }
    }

    fn braced_uri_literal_unamed_literal_state(&mut self, _: char) -> Option<Token> {

        self.TRACE("      UnnamedLiteral (start)\t\t");

        loop {
            let maybe_c1 = self.next_char();
            if maybe_c1.is_some() {
                let c1 = maybe_c1.unwrap();

                if c1 != '&' && c1 != '{' && c1 != '}' {  //TODO(AR) use constants
                    continue;
                }

                // c1 not viable, record that we looked ahead by 1 char
                self.advance_looked_ahead();
            }

            self.TRACE("      UnnamedLiteral (before-produce)\t");

            return Some(self.produce_token(Token::UnnamedLiteral));
        }
    }

    /// Processes an NCName.
    /// 
    /// https://www.w3.org/TR/xquery-31/#prod-xquery31-NCName
    /// 
    /// This state starts when `c` is the character before the NCName
    fn nc_name_state(&mut self, _: char) -> Option<Token> {
        let mut iteration = 0_usize;

        self.TRACE("   NCName (start)\t\t\t");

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

                self.advance_looked_ahead();
            }

            self.TRACE("   NCName (before-produce)\t\t");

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
