
use std::convert::TryInto;

#[derive(Debug)]
#[derive(Clone)]
#[derive(Copy)]
pub enum TokenType {

    IntergerLiteral,
    DecimalLiteral,
    DoubleLiteral,
    StringLiteral,
    URIQualifiedName,
    BracedURILiteral,
    PredefinedEntityRef,
    EsapeQuot,
    EscapeApos,



    // delimiting terminal symbols https://www.w3.org/TR/xquery-31/#delimiting-token are: 
    Space,                          // " "
    Tab,                            // "\t"
    CR,                     
    LF,
    CRLF,

    ExclamationMark,                        // "!"
    NotEquals,                              // "!="
    NumberSign,                             // "#"
    NumberSignRightParenthesis,             // "#)"
    DollarSign,                             // "$"
    PerecentSign,                           // "%"
    LeftParenthesis,                        // "("
    LeftParenthesisNumberSign,              // "(#"
    RightParenthesis,                       // ")"
    Asterisk,                               // "*"
    AsteriskColon,                          // "*:"
    PlusSign,                               // "+"
    Comma,                                  // Comma
    HyphenMinus,                            // "-"
    EndComment,                             // "-->"
    FullStop,                               // "."
    FullStopFullStop,                       // ".."
    Solidus,                                // "/"
    SolidusSolidus,                         // "//"
    SelfEndingElement,                      // "/>"
    Colon,                                  // ":"
    ColonAsterisk,                          // ":*"
    ColonColon,                             // "::"
    ColonEquals,                            // ":="
    SemiColon,                              // ";"
    LessThanSign,                           // "<"
    StartComment,                           // "<!--"
    StartCData,                             // "<![CDATA[
    EndElement,                             // "</"
    Precedes,                               // "<<"
    LessThanOrEqualS,                       // "<="
    StartPI,                                // "<?"
    EqualS,                                 // "="
    ArrowOperator,                          // "=>"
    GreaterThanSign,                        // ">"
    GreaterThanOrEqualS,                    // "<="
    Follows,                                // ">>"
    QuestionMark,                           // "?"
    EndPI,                                  // "?>"
    AttributeAbbrev,                        // "@"
    //BracedURILiteral,                     // TODO(AR) implement this
    LeftSquareBracket,                      // "["
    RightSquareBracket,                     // "]"
    EndCData,                               // "]]>"
    EndStringConstructor,                   // "]``"
    StartStringConstructor,                 // "``["
    StartStringConstructorInterpolation,    // "`{"
    LeftCurlyBracket,                       // "{"
    VerticalLine,                           // "|"
    StringConcatOperator,                   // "||"
    RightCurlyBracket,                      // "}"
    EndStringConstructorInterpolation,      // "}`"

    ADAM  // TODO(AR) temp
    
    
}

/**
 * https://www.w3.org/TR/REC-xml/#NT-S
 */
fn is_whitespace_char(c: char) -> bool {
    c == ' ' || c == '\t' || c == '\n' || c == '\r'
}

/**
 * https://www.w3.org/TR/xquery-31/#prod-xquery31-Digits
 */
fn is_digit(c: char) -> bool {
    '0' <= c && c <= '9'
}

fn is_integer_literal(s: &str) -> bool {
    for c in s.chars() {
        if !is_digit(c) {
            return false;
        }
    }
    return true;
}

#[derive(Clone)]
#[derive(Copy)]
pub struct Location {
    line: u32,
    column: u32
}

impl Location {
    fn new_line(&mut self) {
        self.line +=1;
        self.column = 0;
    }

    fn increment_column(&mut self) {
        self.column += 1;
    }

    fn increments_column(&mut self, by: u32) {
        self.column += by;
    }
}

#[derive(Clone)]
pub struct Token {
    _type: TokenType,
    lexeme: String,
    location: Location
}

impl Token {
    pub fn as_string(&self) -> String {
        format!("[{}:{}] {:?}: {}", self.location.line, self.location.column, self._type, self.lexeme)
    }
}

struct Context {
    index: usize,
    length: usize
}

impl Context {
    fn reset(&mut self) {
        self.index = self.index + self.length;
        self.length = 0;
    }
}

pub struct Lexer1<I: Iterator<Item = char>> {
    source: I,
    buffer: String,
    context: Context,
    location: Location
}

impl <I: Iterator<Item = char>> Lexer1<I> {
    pub fn new (source: I) -> Lexer1<I> {
        Lexer1 {
            source,
            buffer: String::new(),
            context: Context {index: 0, length: 0},
            location: Location {line: 1, column: 1}
        }
    }

    fn token(&self, _type: TokenType, location: Option<Location>) -> Token {
        Token {
            _type: _type,
            lexeme: self.buffer[self.context.index..self.context.index+self.context.length].to_string(),
            location: location.map(|l| l.clone()).unwrap_or_else(|| self.location.clone())
        }
    }
    
    fn process_next(&mut self) -> Option<Token> {
        let mut maybe_token : Option<Token> = None;
        let mut done = false;

        while !done {
            match self.source.next() {
                Some(c) => match self.process_char(c) {
                    Some(token) => {
                        maybe_token = Some(token);  // TODO bind above
                        done = true
                    },
                    None => {}
                },
                None => done = true
            }
        }

        maybe_token
    }

    fn add_to_buffer(&mut self, c: char) {
        self.buffer.push(c);
        self.context.length += 1;
    }

    fn process_char(&mut self, c: char) -> Option<Token> {
        self.add_to_buffer(c);

        //println!("text=[{}] start={} end={}", self.text, self.text_context.index, self.text_context.index + self.text_context.length);

        let context = &self.buffer[self.context.index..self.context.index + self.context.length];

//TODO(AR) what is the best thing to do here, compare strings or chars... if chars, we can't peek ahead - but we can have a prev_char stack or similar

//TODO(AR) should we implement this as a automata of some sort?

        let maybe_token : Option<Token> = match context {
            (s) if is_integer_literal(s) => Some(self.token(TokenType::IntergerLiteral, None)), 
            " " => Some(self.token(TokenType::Space, None)),
            "\t" => Some(self.token(TokenType::Tab, None)),
            "\r" => {
                // peek ahead... looking for a LF!
                let tok = match self.source.next() {
                    Some('\n') => Some(self.token(TokenType::CRLF, None)),
                    Some(cc) => {
                        self.add_to_buffer(cc);
                        Some(self.token(TokenType::CR, None))
                    },
                    None => Some(self.token(TokenType::CR, None)),
                };
                self.location.new_line();  // new line!
                tok
            },
            "\n" => {
                let tok = Some(self.token(TokenType::LF, None));
                self.location.new_line();  // new line!
                tok
            },
            "ADAM" => Some (self.token(TokenType::ADAM, None)),
            "(" => Some(self.token(TokenType::LeftParenthesis, None)),
            ")" => Some(self.token(TokenType::RightParenthesis, None)),
            
            _ => None
        };

        if maybe_token.is_some() {
            // we have a token, reset the text context etc
            self.location.increments_column(self.context.length.try_into().unwrap());
            self.context.reset();
        }

        maybe_token
    }
}

impl <I: Iterator<Item = char>> Iterator for Lexer1<I> {
    type Item = Token;

    fn next(&mut self) -> Option<Token> {
        self.process_next()
    }
}
