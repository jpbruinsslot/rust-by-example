// Title: Error Handling
// Group: Errors
// Language: rust
//
// Rust has no exceptions. A function that can fail returns a `Result<T, E>`:
// `Ok(T)` with the value, or `Err(E)` with the error. The caller must deal
// with the `Err` case before it can use the value.

use std::error::Error;

// #### Returning Errors

// `main` can return a `Result` too, so it can use `?` (below). On an `Err`
// the error is printed and the program exits with a failure status.
// `Box<dyn Error>` means the error can be of any type.
fn main() -> Result<(), Box<dyn Error>> {
    // Here the error is a `String`.
    fn divide(x: i32, y: i32) -> Result<i32, String> {
        if y == 0 {
            return Err(String::from("division by zero"));
        }
        Ok(x / y)
    }

    // #### Handling Errors

    // A `match` handles both cases.
    match divide(10, 0) {
        Ok(quotient) => println!("Quotient: {}", quotient),
        Err(error) => println!("Error: {}", error),
    }

    // `if let` handles one case. `let ... else` takes the value or leaves
    // early; `.into()` turns the message into a `Box<dyn Error>`.
    if let Ok(quotient) = divide(10, 2) {
        println!("if let: {}", quotient);
    }

    let Ok(quotient) = divide(20, 4) else {
        return Err("division failed".into());
    };
    println!("let else: {}", quotient);

    // #### The `?` Operator

    // A *type alias* gives a type a shorter name.
    type MyResult<T> = Result<T, Box<dyn Error>>;

    // On `Ok`, `?` gives the value; on `Err`, it returns the error from the
    // function, converted with [`From`](conversions) if needed. Here a
    // `ParseIntError` and a `String` both become a `Box<dyn Error>`.
    fn parse_and_divide(input: &str, divisor: i32) -> MyResult<i32> {
        let number: i32 = input.parse()?;
        let quotient = divide(number, divisor)?;
        Ok(quotient)
    }

    let quotient = parse_and_divide("20", 4)?;
    println!("20 / 4 = {}", quotient);

    // Both errors come out the same way. To tell them apart, define your own
    // error type (see [Custom Errors](custom-errors)).
    for (input, divisor) in [("twenty", 4), ("20", 0)] {
        match parse_and_divide(input, divisor) {
            Ok(quotient) => println!("Quotient: {}", quotient),
            Err(error) => println!("Error: {}", error),
        }
    }

    // #### Result Methods

    // `Result` has the same helpers as [Option](option). `map_err` changes
    // the error, and `ok()` turns the `Result` into an `Option`.
    println!("unwrap_or: {}", divide(10, 0).unwrap_or(0));
    println!("map: {:?}", divide(10, 2).map(|q| q * 2));
    println!("and_then: {:?}", divide(100, 5).and_then(|q| divide(q, 2)));
    let mapped = divide(1, 0).map_err(|e| format!("failed: {}", e));
    println!("map_err: {:?}", mapped);
    println!("ok: {:?}", divide(10, 0).ok());

    // `collect` turns many `Result`s into one: all values, or the first error.
    let all: Result<Vec<i32>, String> =
        [2, 5, 10].into_iter().map(|d| divide(100, d)).collect();
    println!("collect: {:?}", all);

    // #### When to Panic

    // `unwrap` and `expect` return the value or *panic*, stopping the program.
    // Use them only where an error means a bug; return a `Result` for errors
    // that can happen in normal use, like bad input.
    let quotient = divide(10, 2).expect("10 / 2 can't fail");
    println!("expect: {}", quotient);

    Ok(())
}
