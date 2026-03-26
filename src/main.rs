mod backend;
use std::{env, process::exit};

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 3 {
        println!("Usage: {} [compress | decompress] <filename>", args[0]);
        exit(0);
    }

    if args[1] == "compress" {
        if let Err(e) = backend::compress(args[2].to_string()) {
            eprintln!("Error: {}", e);
            exit(1);
        }
    } else if args[1] == "decompress" {
        if let Err(e) = backend::decompress(args[2].to_string()) {
            eprintln!("Error: {}", e);
            exit(1);
        }
    } else {
        println!("Choose a valid option!");
    }
}
