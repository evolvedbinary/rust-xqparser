
#[derive(Debug)]
#[derive(Clone)]
#[derive(Copy)]
pub enum TokenType {
    LeftParen,
    RightParen,
    CR,
    LF,
    CRLF
}

#[derive(Clone)]
#[derive(Copy)]
pub struct Location {
    pub line: u32,
    pub column: u32
}

#[derive(Clone)]
pub struct Token {
    pub _type: TokenType,
    pub lexeme: String,
    pub location: Location
}

impl<'b> Token {
    pub fn as_string(&mut self) -> String {
        format!("[{}:{}] {:?}: {}", self.location.line, self.location.column, self._type, self.lexeme)
    }
}

pub struct Lexer<I: Iterator<Item = char>> {
    source: I,
    text: String,
    text_context: (usize, usize),  // (index, length)
    location: Location,
    maybe_prev: Option<Token>
}

impl <I: Iterator<Item = char>> Lexer<I> {
    pub fn new (source: I) -> Lexer<I> {
        Lexer {
            source,
            text: String::new(),
            text_context: (0, 0),  //(-1, 0),  //TODO(AR) need to implement before text somehow
            location: Location {line: 1, column: 1},
            maybe_prev: None
        }
    }

    fn token(&mut self, _type: TokenType, location: Option<Location>) -> Token {
        Token {
            _type: _type,
            lexeme: self.text[self.text_context.0..self.text_context.0+self.text_context.1].to_string(),
            location: location.map(|l| l.clone()).unwrap_or_else(|| self.location.clone())
        }
    }

    fn process_char(&mut self, c: char) -> Option<Token> {
        self.text.push(c);
        self.text_context.1 += 1;  // incrememnt textContext length

        let maybe_token : Option<Token> =
            if c == '\n' {
                let eol = match self.maybe_prev {
                    Some(Token{_type: TokenType::CR, lexeme: _, location: prev_location}) => {
                        self.maybe_prev = None;
                        Some(self.token(TokenType::CRLF, Some(prev_location.clone())))
                    },
                    Some(_) => panic!("not yet implemented"),
                    None => Some(self.token(TokenType::LF, None))
                };

                self.location.line += 1;   // increment line number
                self.location.column = 1;  // reset column number
                
                eol

            } else {

                match self.maybe_prev {
                    Some(Token{_type: prev_type, lexeme: _, location: prev_location}) => {
                        self.maybe_prev = self.process_char(c);  //TODO(AR) should be a stack
                        Some(self.token(prev_type.clone(), Some(prev_location.clone())))
                    }
                    None => {
                        if c == '(' {
                            Some(self.token(TokenType::LeftParen, None))
                        } else if c == ')' {
                            Some(self.token(TokenType::RightParen, None))
                        } else if c == '\r' {
                            self.maybe_prev = Some(self.token(TokenType::CR, None));
                            self.next()
                        } else {
                            None  //TODO(AR) implement further tokens
                        }
                    }
                }
            };


        // let maybe_token : Option<Token> = match c {
        //     '(' => Some(self.token(TokenType::LeftParen, None)),
        //     ')' => Some(self.token(TokenType::RightParen, None)),
        //     '\r' => {
        //         self.prev = Some(self.token(TokenType::CR, None));
        //         self.next()
        //     }
        //     '\n' => {
        //         let eol = match &self.prev {
        //             Some(Token{_type: TokenType::CR, lexeme: _, location: prev_location}) => Some(self.token(TokenType::CRLF, Some(prev_location.clone()))),
        //             _ => Some(self.token(TokenType::LF, None))
        //         };

        //         self.location.line += 1;   // increment line number
        //         self.location.column = 1;  // reset column number
                
        //         eol
        //     }
        //     _ => None
        // };

        self.location.column += 1;  // incrememnt column number
        self.text_context.0 += 1;  // increment textContext index
        self.text_context.1 = 0;  // reset textContext length
        maybe_token //.or(self.maybe_prev.clone())
    }
}

impl <I: Iterator<Item = char>> Iterator for Lexer<I> {
    type Item = Token;

    fn next(&mut self) -> Option<Token> {
        match self.source.next() {
            Some(c) => self.process_char(c),
            None => match &self.maybe_prev {
                Some(Token{_type: prev_type, lexeme: _, location: prev_location}) => Some(self.token(prev_type.clone(), /*lexeme,*/ Some(prev_location.clone()))),
                None => None
            }
        }
    }
}
