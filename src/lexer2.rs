
extern crate num_bigint;

use num_bigint::BigUint;
use num_traits::Zero;



pub struct Location {
    line: u32,
    column: u32
}

pub struct Token {
}

impl Token {
    pub fn as_string(&self) -> String {
        return "TODO".to_owned();
    }
}

pub struct Lexer<I: Iterator<Item = char>> {
    source: I,
    buffer: String,
    // context: Context,
    location: Location,

    // the distance that we have already looked ahead
    looked_ahead: usize
}

impl <I: Iterator<Item = char>> Lexer<I> {
    pub fn new (source: I) -> Lexer<I> {
        Lexer {
            source,
            buffer: String::new(),
            // context: Context {index: 0, length: 0},
            location: Location {line: 1, column: 0},
            looked_ahead: 0
        }
    }

    fn next_char(&mut self) -> Option<char> {
        if self.looked_ahead > 0 {
            // read from the lookahead
            let offset = self.buffer.len() - 1 - self.looked_ahead;
            let maybe_c = self.buffer.chars().nth(offset);  // TODO(AR) is this the most efficient way of doing this?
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

    /// Produces the next token from the input, or None
    /// if the of the input is reached.
    fn next_token(&mut self) -> Option<Token> {
        // let mut maybe_token : Option<Token> = None;

        // for each character in the input source
        while let Some(c) = self.next_char() {
            let maybe_token = self.start_state(c);
            if maybe_token.is_some() {
                return maybe_token;
            }
        }

        return None;
    }

    fn start_state(&mut self, mut c: char) -> Option<Token> {
        
        if is_whitespace(c) {
            if c == '\n'  {  // TODO(AR) use the constant from fn: is_whitespace
                // bump line number and reset the column number
                self.location.line += 1;
                self.location.column = 0; // TODO(AR) defer to after producting the token - so it has the correct colum number
            }
            return None  // discards whitespace
            //TODO(AR) consume and output whitespace token `S` and react to '\n' etc.
        }

        if is_digit(c) {
            let mut v: BigUint = Zero::zero();
            loop {
                v = (10u8 * v) + c.to_digit(10).unwrap();
                
                // peek ahead with c1
                let maybe_c1 = self.next_char();
                if maybe_c1.is_some() {
                    let c1 = maybe_c1.unwrap();
                    if is_digit(c1) {
                        // c1 is digit
                        c = c1;
                        continue;
                    }

                    // c1 not digit, record that we looked ahead by 1 char
                    self.set_looked_ahead(1);  
                }
                
                // found integer literal
                return Some(Token {});  // TODO(AR) return Token of IntegerLiteral
            }
        }
        
        panic!(format!("unknown token: {}", c))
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

