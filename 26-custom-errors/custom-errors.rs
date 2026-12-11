// Title: Custom Errors
// Group: Errors
// Language: rust
//
// A custom error type describes exactly what can go wrong in your code, so
// callers can `match` on the kind of error instead of parsing a message. It
// is usually a struct or an enum that implements three traits. `Error`
// requires the other two (they are its *supertraits*):
//
// 1. `Debug`, usually derived, for printing it with `{:?}`.
// 2. `Display`, for the message a user sees.
// 3. `std::error::Error`, which marks it as an error. It has no required
//    methods; `source()` can return the error that caused this one.
//
// Writing these by hand is shown below. In real projects the
// [`thiserror`](https://docs.rs/thiserror) crate derives them for you, and
// [`anyhow`](https://docs.rs/anyhow) offers a ready-made error type for
// applications that only need to report errors.

use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

fn main() {

    // #### A Simple Error Type

    // A struct is enough for an error that can only happen one way. It can
    // carry details, like the value that was rejected.
    #[derive(Debug)]
    struct NegativeError {
        value: i32,
    }

    impl fmt::Display for NegativeError {
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            write!(f, "{} is negative", self.value)
        }
    }

    impl Error for NegativeError {}

    fn check(value: i32) -> Result<i32, NegativeError> {
        if value < 0 {
            return Err(NegativeError { value });
        }
        Ok(value)
    }

    for value in [5, -3] {
        match check(value) {
            Ok(v) => println!("ok: {}", v),
            Err(e) => println!("error: {}", e),
        }
    }

    // #### Wrapping Other Errors

    // When a function can fail in several ways, use an enum with one variant
    // per kind of error. Variants can wrap errors from other code, like the
    // `ParseIntError` that `parse` returns.
    #[derive(Debug)]
    enum InputError {
        Parse(ParseIntError),
        Negative(NegativeError),
    }

    impl fmt::Display for InputError {
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            match self {
                InputError::Parse(_) => write!(f, "not a number"),
                InputError::Negative(_) => write!(f, "number out of range"),
            }
        }
    }

    // `source()` gives access to the wrapped error, the cause. Its signature
    // is fixed by the trait; copy it as is (`'static` is explained on the
    // [Lifetimes](lifetimes) page).
    impl Error for InputError {
        fn source(&self) -> Option<&(dyn Error + 'static)> {
            match self {
                InputError::Parse(e) => Some(e),
                InputError::Negative(e) => Some(e),
            }
        }
    }

    // #### Converting with `From`

    // Implementing `From` for each wrapped error lets `?` convert it into an
    // `InputError` automatically. The same works for errors like
    // `std::io::Error`.
    impl From<ParseIntError> for InputError {
        fn from(e: ParseIntError) -> Self {
            InputError::Parse(e)
        }
    }

    impl From<NegativeError> for InputError {
        fn from(e: NegativeError) -> Self {
            InputError::Negative(e)
        }
    }

    // Both `?`s return an `InputError`, each converted by its `From`.
    fn parse_positive(input: &str) -> Result<i32, InputError> {
        let value: i32 = input.parse()?;
        let value = check(value)?;
        Ok(value)
    }

    // Callers can now handle each kind of error differently, and still get
    // at the cause through `source()`. Every `InputError` has a source, so
    // `unwrap` is safe here.
    for input in ["42", "abc", "-7"] {
        match parse_positive(input) {
            Ok(value) => println!("{}: ok {}", input, value),
            Err(InputError::Parse(_)) => {
                println!("{}: please enter a number", input)
            }
            Err(e) => {
                println!("{}: {} ({})", input, e, e.source().unwrap())
            }
        }
    }

    // #### Converting to `Box<dyn Error>`

    // Because `InputError` implements `Error`, `?` can also turn it into a
    // `Box<dyn Error>`, like on the [Error Handling](error-handling) page.
    fn run() -> Result<i32, Box<dyn Error>> {
        Ok(parse_positive("8")? * 2)
    }
    match run() {
        Ok(value) => println!("run: {}", value),
        Err(e) => println!("run failed: {}", e),
    }

}
