use std::cmp::Ordering;
use std::env;
use std::process::ExitCode;

use semcmp::Version;

fn usage() {
    eprintln!("usage: semcmp <left> <right>");
    eprintln!("prints the greater version, or \"equal\"");
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() != 2 {
        usage();
        return ExitCode::from(2);
    }
    let left = match Version::parse(&args[0]) {
        Ok(version) => version,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::from(1);
        }
    };
    let right = match Version::parse(&args[1]) {
        Ok(version) => version,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::from(1);
        }
    };
    match left.cmp(&right) {
        Ordering::Greater => println!("{left}"),
        Ordering::Less => println!("{right}"),
        Ordering::Equal => println!("equal"),
    }
    ExitCode::SUCCESS
}
