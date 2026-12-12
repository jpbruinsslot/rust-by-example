// Title: Testing
// Group: Program Structure
// Language: rust
//
// Rust has testing built in. A *test* is a function marked `#[test]`; it
// passes if it returns without panicking. `cargo test` (or `rustc --test`)
// builds the tests and runs them.

// #### The Code to Test

// Three small functions for the tests below to check.
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

pub fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        return Err(String::from("division by zero"));
    }
    Ok(a / b)
}

pub fn first_char(s: &str) -> char {
    s.chars().next().expect("empty string")
}

// #### Writing Tests

// Tests usually live in a `tests` module next to the code. `#[cfg(test)]`
// compiles it only when testing, and `use super::*` imports the code above.
#[cfg(test)]
mod tests {
    use super::*;

    // `assert_eq!` and `assert_ne!` compare two values and show both when
    // the test fails. `assert!` checks a `bool`.
    #[test]
    fn adds_numbers() {
        assert_eq!(add(2, 3), 5);
        assert_ne!(add(2, 3), 6);
        assert!(add(-1, 1) == 0, "-1 + 1 should be 0");
    }

    // A test can return a `Result`; it fails on `Err`, so `?` works.
    #[test]
    fn divides() -> Result<(), String> {
        assert_eq!(divide(10, 2)?, 5);
        Ok(())
    }

    // `#[should_panic]` passes only if the test panics, optionally with a
    // message containing the given text.
    #[test]
    #[should_panic(expected = "empty string")]
    fn panics_on_empty() {
        first_char("");
    }

    // `#[ignore]` skips a test unless you ask for it with `--ignored`.
    #[test]
    #[ignore]
    fn slow_test() {
        assert_eq!(add(1, 1), 2);
    }
}

// The program itself still has a `main`; `rustc --test` replaces it with
// the test runner.
fn main() {
    println!("{}", add(1, 2));
}
