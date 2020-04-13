extern crate bigdecimal;
extern crate num_bigint;

use bigdecimal::BigDecimal;
use num_bigint::BigUint;
use std::str::FromStr;

use crate::xmlspec::XmlSpecification;
use crate::xmlnsspec;

pub struct Location {
    line: u32,
    column: u32
}

impl Location {
    fn new_line(&mut self) {
        self.line += 1;
        self.column = 0;
    }
}

pub struct Token {
}

impl Token {
    pub fn as_string(&self) -> String {
        return "TODO".to_owned();
    }
}

#[derive(Clone)]
struct Context {
    index: usize,
    length: usize
}

impl Context {
    fn start(&self) -> usize {
        self.index
    }

    fn end(&self) -> usize {
        return self.index + self.length;
    }

    fn reset(&mut self) {
        self.index = self.index + self.length;
        self.length = 0;
    }
}

// trait LexerInput : Iterator<Item = char> {}

type ProcessFunction<XS: XmlSpecification, I : Iterator<Item = char>> = fn(lexer: &mut Lexer<XS, I>, c: char) -> Option<Token>;

pub struct Lexer<XS: XmlSpecification, I: Iterator<Item = char>> {
    xmlSpec: XS,
    source: I,
    buffer: String,
    context: Context,  // the current index and length of the string within buffer that is being tokenized
    location: Location,

    // the distance that we have already looked ahead
    looked_ahead: usize,

    // the state function for processing a character
    process_fn: ProcessFunction<XS, I>
}

impl <XS: XmlSpecification, I: Iterator<Item = char>> Lexer<XS, I> {

    /// Creates a new instance of the Lexer
    pub fn new (xmlSpec: XS, source: I) -> Lexer<XS, I> {
        Lexer {
            xmlSpec: xmlSpec,
            source,
            buffer: String::new(),
            context: Context {index: 0, length: 0},
            location: Location {line: 1, column: 0},
            looked_ahead: 0,
            process_fn: Lexer::<XS, I>::start_state
        }
    }

    /// Switches the state to the new process function and immediately calls it on `c`
    fn switch_and_run(&mut self, new_process_fn: ProcessFunction<XS, I>, c: char) -> Option<Token> {
        self.process_fn = new_process_fn;
        return (self.process_fn)(self, c);
    }

    // TODO(AR) is this the most efficient way getting a single character from a string?
    fn char_at(s: &str, offset: usize) -> Option<char> {
        return s.chars().nth(offset);
    }

    /// Reads the next character to be processed
    fn next_char(&mut self) -> Option<char> {
        if self.looked_ahead > 0 {
            // read from the lookahead
            let offset = self.buffer.len() - 1 - self.looked_ahead;
            let maybe_c = Lexer::<XS, I>::char_at(&self.buffer, offset);  
            self.looked_ahead -= 1; // back up
            return maybe_c;
        } else {
            // read from the input source
            let maybe_c = self.source.next();
            if maybe_c.is_some() {
                // bump column number
                self.location.column += 1;

                // record the new character in our buffer
                let c = maybe_c.unwrap();
                self.buffer.push(c);

                // increment the context
                self.context.length += 1;

                return maybe_c
            
            } else {
                // EOF
                return None
            }
        }
    }

    fn set_looked_ahead(&mut self, looked_ahead: usize) {
        self.looked_ahead = looked_ahead;
    }

    fn token_context(&mut self) -> &str {
        &self.buffer[self.context.start()..self.context.end()]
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
            if maybe_token.is_some() {
                return maybe_token;
            }
        }
        return None;
    }

    fn produce_token(&mut self) -> Token {
        let token = Token {};
        self.context.reset();
        return token;
    }


    // state functions below...

    // TODO(AR) could our state functions return `Token` instead of `Option<Token>`

    // TODO(AR) could we remove the outer loops from our state_functions, instead relying on the function to be executed by the loop around next_token()/process_fn

    fn start_state(&mut self, c: char) -> Option<Token> {
        if self.xmlSpec.is_whitespace(c as u32) {
            return self.switch_and_run(Lexer::<XS, I>::whitespace_state, c);
        }

        // IntegerLiteral or (DecimalLiteral or Double Literal) starting with digits
        if is_digit(c) {
            return self.switch_and_run(Lexer::<XS, I>::integer_literal_state, c);
        }

        // Decimal Literal or Double Literal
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

    /// https://www.w3.org/TR/xquery-31/#prod-xquery31-S
    fn whitespace_state(&mut self, c: char) -> Option<Token> {
        if c == '\n'  {  // TODO(AR) use the constant from fn: is_whitespace
            // bump line number and reset the column number
            self.location.new_line(); // TODO(AR) defer to after producting the token - so it has the correct colum number
        }
        return None  // discards whitespace
        //TODO(AR) consume and output whitespace token `S` and react to '\n' etc.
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
            let v = BigUint::parse_bytes("1234".as_bytes(), 10);  // TODO(AR) take the bytes from the context
            return Some(self.produce_token());  // TODO(AR) return Token of IntegerLiteral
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
            let v = BigDecimal::from_str("1.234");  // TODO(AR) take the bytes from the context
            return Some(self.produce_token());  // TODO(AR) return Token of DecimalLiteral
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
                    sign_idx = self.context.end();
                    continue;
                }

                // c1 not digit, record that we looked ahead by 1 char
                self.set_looked_ahead(1);  
            }

            if sign_idx == self.context.end() {
                // last matched char was sign, but we need digits after it!
                panic!("DoubleLiteral missing digits after sign");
            }
            
            // found DecimalLiteral
            let v = BigDecimal::from_str("1.234");  // TODO(AR) take the bytes from the context
            return Some(self.produce_token());  // TODO(AR) return Token of DoubleLiteral
        }
    }

    /// Processes a StringLiteral.
    /// 
    /// https://www.w3.org/TR/xquery-31/#doc-xquery31-StringLiteral
    /// 
    /// This state starts when `c == '"' || c == '\''`.
    fn string_literal_state(&mut self, c: char) -> Option<Token> {
        let quote_mark = c;
        let mut sub_tokens = Vec::<Token>::with_capacity(1_usize);  // assume that it is likely that most string literals have just one string run within them!

        // switch `context` to a new sub-context
        let mut string_context = self.context.clone();
        self.context.reset();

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
                    string_context.length += self.context.index - string_context.index;

                    if maybe_token.is_some() {
                        sub_tokens.push(maybe_token.unwrap());
                    } else {
                        panic!(format!("Inavlid Ref within StringLiteral: {}", self.token_context()));
                    }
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
                        sub_tokens.push(self.produce_token());  //TODO(AR) this should be EscapeQuot or EscapeApos token!

                        prev_quote = false;
                        continue;
                    }
                }


                // TODO(AR) move to bottom as default!
                // [^"&] or [^'&] depdending on the quote type... just another character in the literal
                if c1 != quote_mark && c1 != '&' {  // TODO(AR) use a constant
                    continue;
                }

                // end of StringLiteral
                if prev_quote {
                    // previous iteration was the end of the string

                    // c1 not part of the StringLiteral, record that we looked ahead by 1 char
                    self.set_looked_ahead(1);

                    // found StringLiteral
                    return Some(self.produce_token());
                }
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
                    return Some(self.produce_token());
                }

                if c1 == 'a' {
                    if c2 == 'm' && c3 == 'p' {
                        // consumed: amp
                        let maybe_c4 = self.next_char();
                        if maybe_c4.is_some() && maybe_c4.unwrap() == ';' {
                            return Some(self.produce_token());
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
                                return Some(self.produce_token());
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
                            return Some(self.produce_token());
                        }
                    }
                }
            }
        }
        
        panic!(format!("invalid PredefinedEntityRef: {}", self.token_context()));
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
                                let start = self.context.start() + 2;
                                let end = self.context.end() - 3;
                                let hex = &self.buffer[start..end];
                                u32::from_str_radix(hex, 16).unwrap()
                            } else {
                                // integer
                                let start = self.context.start() + 1;
                                let end = self.context.end() - 2;
                                let int = &self.token_context()[start..end];
                                u32::from_str(int).unwrap()
                            };

                    if !self.xmlSpec.wfc_legal_character(codepoint) {
                        panic!(format!("Invalid codepoint in CharRef: {}", self.token_context()));
                    }
                    
                    // TODO(AR) attach the codepoint to the produced Token... then we don't need to parse/check it again in the parser!

                    // end of CharRef
                    return Some(self.produce_token());  // TODO(AR) return Token of DecimalLiteral
                }

                // c1 not valid, record that we looked ahead by 1 char
                self.set_looked_ahead(1);
            }

            panic!(format!("invalid CharRef: {}", self.token_context()));
        }
    }

    /// Processes a URIQualifiedName.
    /// 
    /// https://www.w3.org/TR/xquery-31/#doc-xquery31-URIQualifiedName
    /// 
    /// This state starts when `c == 'Q'`.
    fn uri_qualified_name_state(&mut self, c: char) -> Option<Token> {
        // switch `context` to a new sub-context
        let mut uri_qualified_name_context = self.context.clone();
        self.context.reset();


        // 1. process BracedURILiteral
        let maybe_token = self.switch_and_run(Lexer::<XS, I>::braced_uri_literal_state, c);  //TODO(AR) may raise error!

        // extend `uri_qualified_name_context` to cover the sub-context
        uri_qualified_name_context.length += self.context.index - uri_qualified_name_context.index;

        let sub_token1 =
                if maybe_token.is_some() {
                    maybe_token.unwrap()
                } else {
                    panic!(format!("Inavlid BracedURILiteral within URIQualifiedName: {}", self.token_context()));
                };

        
        // 2. process NCName
        let maybe_token = self.switch_and_run(Lexer::<XS, I>::nc_name_state, c);  //TODO(AR) may raise error!

        // extend `uri_qualified_name_context` to cover the sub-context
        uri_qualified_name_context.length += self.context.index - uri_qualified_name_context.index;

        let sub_token2 =
                if maybe_token.is_some() {
                    maybe_token.unwrap()
                } else {
                    panic!(format!("Inavlid NCName within URIQualifiedName: {}", self.token_context()));
                };

        //TODO(AR) do something with sub_token1 and sub_token2
        
        // found URIQualifiedName
        return Some(self.produce_token());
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
        let mut braced_uri_literal_context = self.context.clone();
        self.context.reset();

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
                        braced_uri_literal_context.length += self.context.index - braced_uri_literal_context.index;

                        if maybe_token.is_some() {
                            sub_tokens.push(maybe_token.unwrap());
                        } else {
                            panic!(format!("Inavlid Ref within BracedURILiteral: {}", self.token_context()));
                        }
                        continue;
                    }

                    // [^&{}]... just another character in the literal
                    if c1 != '&' && c1 != '{' && c1 != '}' {  // TODO(AR) use a constant
                        continue;
                    }

                    // end of BracedURILiteral
                    if c1 == '}' {

                        // found StringLiteral
                        return Some(self.produce_token());
                    }
                }

                // c1 not viable, record that we looked ahead by 1 char
                self.set_looked_ahead(1);
            }

            panic!(format!("invalid BracedURILiteral: {}", self.token_context()));
        }
    }


    /// Processes a NCName.
    /// 
    /// https://www.w3.org/TR/xquery-31/#prod-xquery31-NCName
    fn nc_name_state(&mut self, _: char) -> Option<Token> {
        let mut iteration = 0_usize;

        loop {
            iteration += 1;

            // peek ahead with `c1`
            let maybe_c1 = self.next_char();
            if maybe_c1.is_some() {
                let c1 = maybe_c1.unwrap();

                if iteration == 1 {
                    if xmlnsspec::is_nc_name_start_char(&self.xmlSpec, c1 as u32) {
                        continue;
                    }
                } else {
                    if xmlnsspec::is_nc_name_char(&self.xmlSpec, c1 as u32) {
                        continue;
                    }
                }

                self.set_looked_ahead(1);

                // found NCName
                return Some(self.produce_token());
            }

            panic!(format!("invalid NCName: {}", self.token_context()));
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

impl <XS: XmlSpecification, I: Iterator<Item = char>> Iterator for Lexer<XS, I> {
    type Item = Token;

    fn next(&mut self) -> Option<Token> {
        self.next_token()
    }
}

/// Determines if the character is a digit
/// as defined by https://www.w3.org/TR/xquery-31/#prod-xquery31-Digits
fn is_digit(c: char) -> bool {
    '0' <= c && c <= '9'
}
