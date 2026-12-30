mod describe;
mod filter;
mod report;

use crate::describe::Describe;
use crate::filter::parse_filter;
use crate::report::Report;

fn main() {
    let text = "Rust is fast and Rustaceans love it, really love it";
    let r = Report::new(&text);

    println!("{}", r.describe());

    let queries = vec!["starts:R", "longer:5", "contains:ove", "blah:x"];

    for query in queries {
        match parse_filter(query) {
            Ok(t) => {
                let res = r.matching(&t);
                println!("{res:?}");
            }
            Err(e) => println!("{e}"),
        }
    }
}
