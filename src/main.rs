
use std::io::{self, Read};

use labyrinth_rust::find_shortest_path;

fn main() {
    let mut input = String::new();

    io::stdin()
        .read_to_string(&mut input)
        .expect("Failed to read input");

    let mut iter = input.split_whitespace();

    let n: usize = iter
        .next()
        .expect("Missing number of rows")
        .parse()
        .expect("Invalid number of rows");

    let _m: usize = iter
        .next()
        .expect("Missing number of columns")
        .parse()
        .expect("Invalid number of columns");

    let grid: Vec<Vec<u8>> = (0..n)
        .map(|_| {
            iter.next()
                .expect("Missing grid row")
                .as_bytes()
                .to_vec()
        })
        .collect();

    match find_shortest_path(&grid) {
        Some(path) => {
            println!("YES");
            println!("{}", path.len());
            println!("{path}");
        }
        None => {
            println!("NO");
        }
    }
}
