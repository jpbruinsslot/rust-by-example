// Title: Option
// Group: Custom Types
// Language: rust
//
// The `Option<T>` enum represents a value that may or may not be present.
// Rust has no `null`; instead, a value that can be missing has the type
// `Option<T>`, with two variants:
//
// 1. `Some(T)`: a value of type `T` is present.
// 2. `None`: there is no value.
//
// The compiler makes you handle the `None` case before you can use the value,
// so a missing value can't cause a crash by accident. `Option` is used
// everywhere in the standard library, e.g. `Vec::get` and `Iterator::next`
// return one.

// #### Returning Options

// This function searches for a key and returns `Some(value)` if the key is
// found, or `None` if it is not.
fn find_value(key: &str) -> Option<i32> {
    let data = [("a", 1), ("b", 2), ("c", 3)];
    for (k, v) in data {
        if k == key {
            return Some(v);
        }
    }
    None
}

// Another function that returns an `Option`: division that returns `None`
// if the divisor is zero.
fn divide(x: i32, y: i32) -> Option<i32> {
    if y == 0 {
        return None;
    }
    Some(x / y)
}

fn main() {
    // #### Handling Options

    // `match` handles both `Some` and `None` explicitly.
    for divisor in [2, 0] {
        match divide(10, divisor) {
            Some(result) => println!("10 / {} = {}", divisor, result),
            None => println!("10 / {}: can't divide by zero", divisor),
        }
    }

    // `if let` is shorter when you only care about the `Some` case.
    if let Some(value) = find_value("a") {
        println!("Found a: {}", value);
    }

    // `let ... else` extracts the value and keeps it available after the
    // statement. The `else` block runs on `None` and must not continue past
    // the statement: it has to `return`, `break`, `continue` or panic.
    let Some(b) = find_value("b") else {
        println!("b not found");
        return;
    };
    println!("Found b: {}", b);

    // `while let` keeps looping as long as the pattern matches. An iterator's
    // `next()` returns `Some` until it runs out of items.
    let mut letters = ["x", "y"].iter();
    while let Some(letter) = letters.next() {
        println!("Letter: {}", letter);
    }

    // `is_some()` and `is_none()` check which variant it is.
    println!("Has d: {}", find_value("d").is_some());

    // #### Extracting Values

    // `unwrap()` returns the value inside `Some`, and panics on `None`.
    // `expect()` does the same, with a custom panic message. Use them only
    // when `None` would be a bug.
    let a = find_value("a").unwrap();
    let c = find_value("c").expect("c should exist");
    println!("Unwrapped a: {}, c: {}", a, c);

    // `unwrap_or()` returns the value or the given default.
    // `unwrap_or_default()` uses the type's default value, `0` for numbers.
    println!("d or 0: {}", find_value("d").unwrap_or(0));
    println!("d or default: {}", find_value("d").unwrap_or_default());

    // `unwrap_or_else()` computes the default with a
    // [closure](closures), only when it is needed.
    let e = find_value("e").unwrap_or_else(|| -1);
    println!("e or computed default: {}", e);

    // #### Transforming Options

    // `map()` changes the value inside `Some`, and leaves `None` alone.
    println!("a + 1: {:?}", find_value("a").map(|v| v + 1));
    println!("f + 1: {:?}", find_value("f").map(|v| v + 1));

    // `filter()` keeps the value only if the closure returns `true`.
    println!("a if even: {:?}", find_value("a").filter(|v| v % 2 == 0));

    // `and_then()` chains steps that each return an `Option`. The first
    // `None` stops the chain.
    let chained = find_value("b").and_then(|v| divide(v * 10, 2));
    println!("b * 10 / 2: {:?}", chained);
    println!("c / 0: {:?}", find_value("c").and_then(|v| divide(v, 0)));

    // `ok_or()` turns an `Option` into a `Result`, with the given error for
    // `None` (see [Error Handling](error-handling)).
    let found: Result<i32, String> =
        find_value("z").ok_or("z not found".to_string());
    println!("ok_or: {:?}", found);

    // The `?` operator works on `Option` too: in a function that returns an
    // `Option`, it returns `None` early if a value is missing.
    fn sum_of(a: &str, b: &str) -> Option<i32> {
        Some(find_value(a)? + find_value(b)?)
    }
    println!("a + b: {:?}, a + z: {:?}", sum_of("a", "b"), sum_of("a", "z"));

    // #### Borrowing and Taking

    // `as_ref()` turns a `&Option<T>` into an `Option<&T>`, so you can look
    // at the value without moving it out. `as_deref()` goes one step further,
    // e.g. from `Option<String>` to `Option<&str>`.
    let name: Option<String> = Some(String::from("Ferris"));
    let length = name.as_ref().map(|n| n.len());
    let name_str: Option<&str> = name.as_deref();
    println!("length: {:?}, name: {:?}", length, name_str);

    // `take()` moves the value out and leaves `None` in its place.
    let mut slot = Some(3);
    let taken = slot.take();
    println!("taken: {:?}, left: {:?}", taken, slot);

}
