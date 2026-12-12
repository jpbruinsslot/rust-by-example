// Title: I/O
// Group: Systems
// Language: rust
//
// Command-line arguments, standard input and output, and files are handled by
// `std::env`, `std::io` and `std::fs`. Much of it can fail, so most of these
// functions return an `io::Result`; `main` returns one too so it can use `?`
// (see [Error Handling](error-handling)).

use std::env;
use std::fs::{self, OpenOptions};
use std::io::{self, BufRead, BufReader, BufWriter, Write};

fn main() -> io::Result<()> {
    // #### Command-Line Arguments

    // `env::args` iterates over the arguments; the first is the program.
    let args: Vec<String> = env::args().skip(1).collect();
    println!("arguments: {:?}", args);

    // #### Standard Input and Output

    // `read_line` reads one line into a `String`, including the newline,
    // and returns the number of bytes read; `0` means there was no input.
    let mut name = String::new();
    let bytes = io::stdin().read_line(&mut name)?;
    if bytes == 0 {
        name = String::from("stranger");
    }
    println!("hello, {}!", name.trim());

    // `eprintln!` writes to standard error, which is meant for messages
    // that aren't part of the program's output.
    eprintln!("this goes to stderr");

    // #### Reading and Writing Files

    // `fs::write` creates or replaces a file, and `fs::read_to_string`
    // reads a whole file.
    let path = env::temp_dir().join("rust-by-example.txt");
    fs::write(&path, "first line\nsecond line\n")?;
    let content = fs::read_to_string(&path)?;
    print!("{}", content);

    // `OpenOptions` chooses how to open a file; `append` adds to the end.
    // `writeln!` writes a line to anything that implements `Write`.
    let mut file = OpenOptions::new().append(true).open(&path)?;
    writeln!(file, "third line")?;

    // For many small writes, a `BufWriter` collects them and writes in
    // larger chunks. `flush` writes what's left; dropping it does too, but
    // then an error is silently lost.
    let file = OpenOptions::new().append(true).open(&path)?;
    let mut writer = BufWriter::new(file);
    for i in 4..=5 {
        writeln!(writer, "line {}", i)?;
    }
    writer.flush()?;

    // A `BufReader` reads a file line by line, without loading all of it.
    let reader = BufReader::new(fs::File::open(&path)?);
    for (number, line) in reader.lines().enumerate() {
        println!("{}: {}", number + 1, line?);
    }

    // Reading a file that doesn't exist returns an `Err`.
    match fs::read_to_string("missing.txt") {
        Ok(_) => println!("found it"),
        Err(e) => println!("error: {}", e.kind()),
    }

    fs::remove_file(&path)?;
    Ok(())
}
