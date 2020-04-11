use std::io::{/*BufRead,*/ BufReader};
use std::fs::File;

mod lexer2;
//mod lexer;

fn main() {

    let input="(\r\nADAM\r\n)".chars();

    let mut l = lexer2::Lexer::new(input);

    while let Some(t) = l.next() {
        println!("token={}", t.as_string());
    }


    // let mut f = BufReader::new(File::open("/tmp/input.txt").expect("open failed"));

    // let input = ['a', 'b', 'c'].iter();

//    let input="(\r\nADAM\r\n)".chars();

//    let mut l = lexer::Lexer::new(input);
   
//    while let Some(mut t) = l.next() {
//        println!("token={}", t.as_string());
//    }
}
