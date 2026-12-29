mod describe;
mod filter;
mod report;

use crate::describe::describe_all;
use crate::filter::Filter;
use crate::report::Report;

fn main() {
    let items = vec![
        Filter::StartsWith('C'),
        Filter::Contains("He"),
        Filter::LongerThan(4),
    ];

    let items2 = vec![
        Report::new("Hello, world"),
        Report::new("WGAS"),
        Report::new(""),
    ];

    println!("{:?}", describe_all(&items));
    println!("{:?}", describe_all(&items2));
}
