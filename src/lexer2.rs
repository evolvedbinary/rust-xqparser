
extern crate num_bigint;

use bigdecimal::BigDecimal;
use num_bigint::BigUint;
use std::str::FromStr;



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

type ProcessFunction<I : Iterator<Item = char>> = fn(lexer: &mut Lexer<I>, c: char) -> Option<Token>;

pub struct Lexer<I: Iterator<Item = char>> {
    source: I,
    buffer: String,
    context: Context,  // the current index and length of the string within buffer that is being tokenized
    location: Location,

    // the distance that we have already looked ahead
    looked_ahead: usize,

    // the state function for processing a character
    process_fn: ProcessFunction<I>
}

impl <I: Iterator<Item = char>> Lexer<I> {

    /// Creates a new instance of the Lexer
    pub fn new (source: I) -> Lexer<I> {
        Lexer {
            source,
            buffer: String::new(),
            context: Context {index: 0, length: 0},
            location: Location {line: 1, column: 0},
            looked_ahead: 0,
            process_fn: Lexer::<I>::start_state
        }
    }

    /// Switches the state to the new process function and immediately calls it on `c`
    fn switch_and_run(&mut self, new_process_fn: ProcessFunction<I>, c: char) -> Option<Token> {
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
            let maybe_c = Lexer::<I>::char_at(&self.buffer, offset);  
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
        Token {}
    }

    fn start_state(&mut self, c: char) -> Option<Token> {
        if is_whitespace(c) {
            return self.switch_and_run(Lexer::<I>::whitespace_state, c);
        }

        // IntegerLiteral or (DecimalLiteral or Double Literal) starting with digits
        if is_digit(c) {
            return self.switch_and_run(Lexer::<I>::integer_literal_state, c);
        }

        // Decimal Literal or Double Literal
        if c == '.' {  // TODO(AR) use a constant 
            return self.switch_and_run(Lexer::<I>::decimal_literal_state, c)
        }

        // StringLiteral
        if c == '"' || c == '\'' {  // TODO(AR) use a constant 
            return self.switch_and_run(Lexer::string_literal_state, c)
        }
        
        panic!(format!("unknown token: '{}'", c))
    }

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
                    return self.switch_and_run(Lexer::<I>::decimal_literal_state, c1);
                
                } else if c1 == 'e' || c1 == 'E' {  // TODO(AR) use a constant
                    // switch to DoubleLiteral
                    return self.switch_and_run(Lexer::<I>::double_literal_state, c1);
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
                    return self.switch_and_run(Lexer::<I>::double_literal_state, c1);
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
    /// This state starts when `c == 'e' || c == 'E'`.
    fn double_literal_state(&mut self, _: char) -> Option<Token> {
        let mut sign_idx = 0usize;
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
    /// This state starts when `c == '"' || c == '\''`.
    fn string_literal_state(&mut self, c: char) -> Option<Token> {

        // TODO(AR) PredefinedEntityRef | CharRef | EscapeQuot | [^"&]
        let quote_mark = c;
                // if c == '"' {  // TODO(AR) use a constant
                //     '"false"'
                // } else if c == '\'' {  // TODO(AR) use a constant
                //     true
                // } else {
                //     panic!("String literal must start with ''' or '\"' but found: {}", c);
                // }

        let mut prev_quote = false;

        loop {
            // peek ahead with `c1`
            let maybe_c1 = self.next_char();
            if maybe_c1.is_some() {
                let c1 = maybe_c1.unwrap();

                // PredefinedEntityRef
                if c1 == '&' {  // TODO(AR) use a constant
                    self.consume_predefined_entity_ref();  //TODO(AR) may raise error!
                    continue;
                }

                // EscapeQuot, EscapeApos, or end of StringLiteral
                if c1 == quote_mark {
                    if !prev_quote {
                        // char could mark the end of a string, or an escape of the quote mark, so check for next char...
                        prev_quote = true;
                        continue;
                    } else {
                        // char us an escape of the quote mark
                        prev_quote = false;
                        continue;
                    }
                }

                // TODO(AR) implement CharRef

                // TODO(AR) move to bottom as default!
                // [^"&] or [^'&] depdending on the quote type... just another character in the string
                if c != quote_mark && c != '&' {
                    continue;
                }

                // end of String Literal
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

    // TODO(AR) use constants instead of literal chars below
    fn consume_predefined_entity_ref(&mut self) {
        // read ahead with `c1` and `c2`
        let maybe_c1c2 = self.next_chars(2);
        if maybe_c1c2.is_some() {
            let c1c2 = maybe_c1c2.unwrap();
            let c1: char = c1c2[0];
            let c2: char = c1c2[1];

            if (c1 == 'l' || c1 == 'g') && c2 == 't' {
                // consumed: lt or gt
                return;
            }

            if c1 == 'a' {
                if c2 == 'm' {
                    // read ahead with `c3`
                    let maybe_c3 = self.next_char();
                    if maybe_c3.is_some() && maybe_c3.unwrap() == 'p' {
                        // consumed: amp
                        return;
                    }
                }

                if c2 == 'p' {
                    // read ahead with `c3` and `c4`
                    let maybe_c3c4 = self.next_chars(2);
                    if maybe_c3c4.is_some() {
                        let c3c4 = maybe_c3c4.unwrap();
                        let c3: char = c3c4[0];
                        let c4: char = c3c4[1];

                        if c3 == 'o' && c4 == 's' {
                            // consumed: apos
                            return;
                        }
                    }
                }
            }

            if c1 == 'q' && c2 == 'u' {
                // read ahead with `c3` and `c4`
                let maybe_c3c4 = self.next_chars(2);
                if maybe_c3c4.is_some() {
                    let c3c4 = maybe_c3c4.unwrap();
                    let c3: char = c3c4[0];
                    let c4: char = c3c4[1];

                    if c3 == 'o' && c4 == 't' {
                        // consumed: quot
                        return;
                    }
                }
            }
        }
        
        panic!(format!("invalid predefined_entity_ref: {}", self.token_context()));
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

impl <I: Iterator<Item = char>> Iterator for Lexer<I> {
    type Item = Token;

    fn next(&mut self) -> Option<Token> {
        self.next_token()
    }
}

/// Determines if the character is a white space character
/// as defined by https://www.w3.org/TR/REC-xml/#NT-S
fn is_whitespace(c: char) -> bool {
    return c == '\u{0020}' || c == '\u{0009}' || c == '\u{000D}' || c == '\u{000A}';    // TODO(AR) make these constants like: SPACE TAB CR LF
}

/// Determines if the character is a digit
/// as defined by https://www.w3.org/TR/xquery-31/#prod-xquery31-Digits
fn is_digit(c: char) -> bool {
    '0' <= c && c <= '9'
}

