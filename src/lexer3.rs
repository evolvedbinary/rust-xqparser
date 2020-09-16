use crate::xmlspec::XmlSpecification;

pub struct SymbolTable {
    source: String
}

impl SymbolTable {
    pub fn new() -> SymbolTable {
        SymbolTable {
            source: String::new()
        }
    }
}

pub struct Token {

}

impl Token {
    /// A string representation of the token
    pub fn as_string(&self) -> String {
     //   format!("<{:?}, TODO:symbolTablePtr>", self.symbol_name)
        //return "<".to_owned().push_str(self.symbol_name);// + ">".to_owned()
        return "SOME TOKEN".to_owned();  // TODO(AR)
    }
}

pub struct Lexer<XS: XmlSpecification, IN: Iterator<Item = char>> {
    xml_spec: XS,
    source: IN,
    symbol_table: SymbolTable,
    process_state_fn: fn(&mut Self, char) -> Option<Token>
}

impl <XS: XmlSpecification, IN: Iterator<Item = char>> Lexer<XS, IN> {
    pub fn new(xml_spec: XS, source: IN, symbol_table: SymbolTable) -> Lexer<XS, IN> {
        Lexer {
            xml_spec,
            source,
            symbol_table,
            process_state_fn: Self::start_state
        }
    }

    /// Produces the next token from the input, or None
    /// if the of the input is reached.
    fn next_token(&mut self) -> Option<Token> {
        // for each character in the input source
        while let Some(c) = self.next_char() {
            let maybe_token = (self.process_state_fn)(self, c);  //self.start_state(c);
            
            // TODO(AR) causes unknown runs of chars to be ignored as they return None... is that what we want or should we add a strict mode? useful for ignoring whitespace!
            if maybe_token.is_some() {
                return maybe_token;
            }
        }

        None
    }

    /// Reads the next character to be processed
    fn next_char(&mut self) -> Option<char> {
        self.source.next()
    }

    /// Switches the state to the new process function and immediately calls it on `c`
    fn switch_and_run(&mut self, new_process_fn: fn(&mut Self, char) -> Option<Token>, c: char) -> Option<Token> {
        self.process_state_fn = new_process_fn;
        let result = (self.process_state_fn)(self, c);

        // restore initial state
        self.process_state_fn = Self::start_state;  // TODO(AR) is this enough of do we need a stack

        return result;
    }

    fn start_state(&mut self, c: char) -> Option<Token> {
        if self.xml_spec.is_whitespace(c as u32) {
            return self.switch_and_run(Self::whitespace_state, c);
        }

        // IntegerLiteral or (DecimalLiteral or Double Literal) starting with a digit
        if is_digit(c) {
            return self.switch_and_run(Self::integer_literal_state, c);
        }

        // TODO(AR) fail or ignore?
        panic!(format!("unknown token: '{}'", c))
    }

    /// https://www.w3.org/TR/xquery-31/#prod-xquery31-S
    fn whitespace_state(&mut self, c: char) -> Option<Token> {
        todo!()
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
    fn integer_literal_state(&mut self, c: char) -> Option<Token> {
        todo!()
    }
}

impl <XS: XmlSpecification, IN: Iterator<Item = char>> Iterator for Lexer<XS, IN> {
    type Item = Token;

    //fn next(&mut self) -> Option<Token> {
    fn next(&mut self) -> Option<Self::Item> {
        self.next_token()
    }
}

// TODO(AR) maybe move to a common module?
/* static functions below */

/// Determines if the character is a digit
/// as defined by https://www.w3.org/TR/xquery-31/#prod-xquery31-Digits
fn is_digit(c: char) -> bool {
    '0' <= c && c <= '9'
}