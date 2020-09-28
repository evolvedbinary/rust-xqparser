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

//    let input="(\r\nADAM\r\n)".chars();

   //let input="12.345.67891012".chars(); // TODO(AR) is this valid xquery?

    //let input = "\"Adam\" \"bob\"".chars(); // TODO(AR) is this valid xquery?

    let input = "  123 45\t67\n89  ".chars();

    let xml_spec = xmlspec10::XmlSpecification_1_0::new();
    let mut tables = symbols::Tables::new();
    let mut l = lexer2::Lexer::new(xml_spec, input, false, &mut tables);

    while let Some(t) = l.next() {
        println!("token={:?}", t);
    }


    // let mut f = BufReader::new(File::open("/tmp/input.txt").expect("open failed"));

    // let input = ['a', 'b', 'c'].iter();

//    let input="(\r\nADAM\r\n)".chars();

//    let mut l = lexer::Lexer::new(input);
   
//    while let Some(mut t) = l.next() {
//        println!("token={}", t.as_string());
//    }
}
