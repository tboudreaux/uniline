use std::fs::File;
use std::io::{BufRead, BufReader, Result};
use std::collections::HashSet;
use std::env;
use std::process;

#[derive(Debug)]
struct Args {
    file1: String,
    file2: String,
    fn1: Option<String>,
    fn2: Option<String>,
    show_line_numbers: bool,
    no_color: bool,
    help: bool
}

impl Args {
    fn parse() -> Result<Args> {
        let mut args = env::args().skip(1);
        let mut file1 = None;
        let mut file2 = None;
        let mut fn1 = None;
        let mut fn2 = None;
        let mut show_line_numbers = false;
        let mut no_color = false;
        let mut help = false;

        while let Some(arg) = args.next() {
            match arg.as_str() {
                "-h" | "--help" => {
                    help = true;
                }
                "-n" => {
                    show_line_numbers = true;
                }
                "--no-color" | "-c" => {
                    no_color = true;
                }
                "--fn1" => {
                    fn1 = args.next();
                }
                "--fn2" => {
                    fn2 = args.next();
                }
                _ => {
                    if file1.is_none() {
                        file1 = Some(arg);
                    } else if file2.is_none() {
                        file2 = Some(arg);
                    } else {
                        eprintln!("Unexpected argument: {}", arg);
                        process::exit(1);
                    }
                }
            }
        }

        if help {
            return Ok(Args {
                file1: String::new(),
                file2: String::new(),
                fn1: None,
                fn2: None,
                show_line_numbers: false,
                no_color: false,
                help: true
            });
        }

        match (file1, file2) {
            (Some(f1), Some(f2)) => Ok(Args {
                file1: f1,
                file2: f2,
                fn1,
                fn2,
                show_line_numbers,
                no_color,
                help: false
            }),
            _ => {
                eprintln!("Two file paths are required.");
                process::exit(1);
            }
        }
    }
}

fn read_file_lines(filename: &str) -> Result<Vec<String>> {
    let file = File::open(filename)?;
    let reader = BufReader::new(file);
    let mut lines = Vec::new();

    for line in reader.lines() {
        lines.push(line?);
    }

    Ok(lines)
}

fn print_colored_lines(line: &str, color: &str, no_color: bool) {
    if no_color {
        println!("{}", line);
    } else {
        println!("{}{}{}", color, line, "\x1b[0m");
    }
}

fn print_diff(
    lines: &[String],
    filename: &str,
    show_line_numbers: bool,
    no_color: bool,
    color: &str
) {
    if lines.is_empty() {
        return;
    }

    print_colored_lines(&format!("[{}]", filename), color, no_color);
    for (i, line) in lines.iter().enumerate() {
        if show_line_numbers {
            print_colored_lines(&format!("{}: {}", i + 1, line), color, no_color);
        } else {
            print_colored_lines(line, color, no_color);
        }
    }
}

fn main() {
    let args = Args::parse().unwrap_or_else(|e| {
        eprintln!("Error parsing arguments: {}", e);
        process::exit(1);
    });

    if args.help {
        println!("Usage: diff_tool [options] <file1> <file2>");
        println!("Options:");
        println!("  -h, --help          Show this help message");
        println!("  -n                  Show line numbers");
        println!("  --no-color, -c      Disable colored output");
        println!("  --fn1 <function>    Name to display for file 1");
        println!("  --fn2 <function>    Name to display for file 2");

        return;
    }

    let lines1 = read_file_lines(&args.file1).unwrap_or_else(|e| {
        eprintln!("Error reading file {}: {}", args.file1, e);
        process::exit(1);
    });

    let lines2 = read_file_lines(&args.file2).unwrap_or_else(|e| {
        eprintln!("Error reading file {}: {}", args.file2, e);
        process::exit(1);
    });

    let set1: HashSet<String> = lines1.iter().cloned().collect();
    let set2: HashSet<String> = lines2.iter().cloned().collect();

    let mut unique_to_file1: Vec<String> = Vec::new();
    let mut unique_to_file2: Vec<String> = Vec::new();

    for line in &lines1 {
        if !set2.contains(line) {
            unique_to_file1.push(line.clone());
        }
    }

    for line in &lines2 {
        if !set1.contains(line) {
            unique_to_file2.push(line.clone());
        }
    }

    let name1 = args.fn1.unwrap_or_else(|| args.file1.clone());
    let name2 = args.fn2.unwrap_or_else(|| args.file2.clone());

    if !unique_to_file1.is_empty() {
        print_diff(&unique_to_file1, &name1, args.show_line_numbers, args.no_color, "\x1b[31m");
    }
    if !unique_to_file2.is_empty() {
        print_diff(&unique_to_file2, &name2, args.show_line_numbers, args.no_color, "\x1b[32m");
    }

}