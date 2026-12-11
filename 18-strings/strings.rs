// Title: Collections - Strings
// Group: Collections
// Language: rust
//
// In Rust there are two main types of strings: string slices (`&str`) and the
// `String` type. String slices are references to some UTF-8 encoded string
// data stored elsewhere. The `String` type, on the other hand, is allocated
// on the heap and is therefore able to store an amount of text that is unknown
// to us at compile time. Under the hood, a `String` is a vector of bytes
// (`Vec<u8>`) that is guaranteed to be valid UTF-8.

fn main() {

    // #### `&str` and `String`

    // A string slice is an immutable reference to UTF-8 encoded string data
    // owned by something else, such as a `String`. String slices are written
    // as `&str`. The range in `&s[0..5]` counts bytes, not characters.
    let s = "hello, world!";
    let first_word = &s[0..5];
    let second_word = &s[7..12];
    println!("{} {}", first_word, second_word);

    // String literals are `&str` slices that point to text stored in the
    // program's binary.
    let literal: &str = "hello, world!";
    println!("{}", literal);

    // A `String` owns its text on the heap, so it can grow and shrink at
    // runtime (if the binding is `mut`). There are several ways to create
    // one: `String::from`, `to_string()`, `String::new()` for an empty one,
    // and `format!`, which works like `println!` but returns the text
    // ([docs](https://doc.rust-lang.org/std/fmt/)).
    let from = String::from("one");
    let to_string = "two".to_string();
    let mut new = String::new();
    new.push_str("three");
    let formatted = format!("{}, {}, {}", from, to_string, new);
    println!("{}", formatted);

    // #### UTF-8

    // Because of UTF-8, one character can take several bytes. `len()` counts
    // bytes; count characters with `chars().count()`. Slicing in the middle
    // of a character, like `&word[0..2]` would, panics. For the same reason
    // strings can't be indexed: `word[0]` doesn't compile. Use `chars()` to
    // go through the characters.
    let word = "héllo";
    println!("{} bytes, {} chars", word.len(), word.chars().count());
    for c in word.chars() {
        print!("[{}]", c);
    }
    println!();

    // #### Working with Strings

    // Add to a `String` with `push_str` (a `&str`) or `push` (a `char`). `+`
    // also works, but takes ownership of the left side: `hello` can't be used
    // after this.
    let mut hello = String::from("hello");
    hello.push(',');
    let greeting = hello + " world";
    println!("{}", greeting);

    // Some common methods. They return new values or `&str`s that point into
    // the original string.
    let text = "  one,two,three  ";
    let parts: Vec<&str> = text.trim().split(',').collect();
    println!("{:?}", parts);
    println!("{}", text.trim().replace(",", " "));
    println!("contains two: {}", text.contains("two"));

    // `parse` converts a string to another type; the annotation `: i32`
    // picks which. It returns a `Result`, because the text may not be a valid
    // number (see [Error Handling](error-handling)).
    let number: i32 = "42".parse().unwrap();
    println!("{}", number + 1);

    // Functions that only read a string should take a `&str`. They then
    // accept both string literals and a `&String`, which converts to `&str`
    // automatically.
    fn shout(s: &str) -> String {
        s.to_uppercase()
    }
    println!("{} {}", shout("hi"), shout(&greeting));

}
