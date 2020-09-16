// use std::io::{/*BufRead,*/ BufReader};
// use std::fs::File;

mod xmlspec;
mod xmlspec10;
// mod xmlnsspec;
// mod symbols;
// mod lexer2;

//mod lexer;

mod lexer3;

fn main() {

    let input = "  123 45\t67\n89  ".chars();

    let xml_spec = xmlspec10::XmlSpecification_1_0::new();
    let symbol_table = lexer3::SymbolTable::new();
    let mut lexer = lexer3::Lexer::new(xml_spec, input, symbol_table);

    while let Some(t) = lexer.next() {
        println!("token={}", t.as_string());
    }



    // let input = "  123 45\t67\n89  ".chars();

    // let xml_spec = xmlspec10::XmlSpecification_1_0::new();
    // let tables = symbols::Tables::new();
    // let mut l = lexer2::Lexer::new(xml_spec, input, tables);

    // while let Some(t) = l.next() {
    //     println!("token={}", t.as_string());
    // }


}
