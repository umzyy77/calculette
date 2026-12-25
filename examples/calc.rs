//! One calculation per line, `S`, `P` or `C` first for its notation.
#![expect(clippy::print_stdout, reason = "a command line tool")]

use std::io::BufRead as _;

use calculette::{Notation, calculate};

fn main() -> std::io::Result<()> {
    for line in std::io::stdin().lock().lines() {
        let line = line?;
        let (notation, text) = line.split_at_checked(1).unwrap_or(("S", ""));
        let notation = match notation {
            "P" => Notation::Point,
            "C" => Notation::Comma,
            _ => Notation::Strict,
        };
        match calculate(text, notation) {
            Ok(answer) => println!("{answer}"),
            Err(error) => println!("! {error}"),
        }
    }
    Ok(())
}
