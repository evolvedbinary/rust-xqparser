use std::io::{/*BufRead,*/ BufReader};
use std::fs::File;

mod common;
mod xmlspec;
mod xmlspec10;
mod xmlnsspec;
mod symbols;
mod lexer2;


//mod lexer;

fn main() {

    //let input = "Q{adam&lt;retter}local1".chars();


    let input = "Q{adam&lt;retter}local1".chars();

    let xml_spec = xmlspec10::XmlSpecification_1_0::new();
    let mut tables = symbols::Tables::new();
    let mut l = lexer2::Lexer::new(xml_spec, input, false, &mut tables);

    while let Some(t) = l.next() {
        println!("token={:?}", t);
    }


    // ACTUAL
    /*
        URIQualifiedName(TokenContextWithSubTokens { token_context: TokenContext(Extent(0, 23), Location(1, 1)), sub_tokens: [
            BracedURILiteral(TokenContextWithSubTokens { token_context: TokenContext(Extent(2, 16), Location(1, 1)), sub_tokens: [
                UnnamedLiteral(TokenContext(Extent(2, 6), Location(1, 3))),
                PredefinedEntityRef(TokenContext(Extent(6, 10), Location(1, 7))),
                UnnamedLiteral(TokenContext(Extent(11, 16), Location(1, 12)))] }),
            NCName(TokenContext(Extent(17, 23), Location(1, 18)))]
    */

    // EXPECTED
    /*
    
    */


    // let mut f = BufReader::new(File::open("/tmp/input.txt").expect("open failed"));
}
