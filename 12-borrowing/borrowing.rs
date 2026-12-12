// Title: Borrowing
// Group: Ownership
// Language: rust
//
// A *reference* lets you use a value without taking ownership of it; this is
// called *borrowing*. `&value` borrows to read and `&mut value` borrows to
// change. The owner stays valid, and the compiler makes sure a reference
// never outlives the value it points to.

fn main() {
    // #### References

    // A reference is created with `&`. It can't be used to change the value.
    let text = String::from("hello");
    let borrowed = &text;
    println!("text: {}, borrowed: {}", text, borrowed);

    // A mutable reference, `&mut`, can change the value; the variable itself
    // must be `mut`. `*r` *dereferences* it: it is the value `r` points to.
    let mut count = 1;
    let r = &mut count;
    *r += 1;
    println!("count: {}", count);

    // #### The Borrowing Rules

    // At any time, a value can have *either* one mutable reference *or* any
    // number of immutable ones. A borrow lasts until the reference is last
    // used: `r` isn't used anymore, so new borrows of `count` are fine.
    // Using `r` after `first` is created wouldn't compile.
    let first = &count;
    let second = &count;
    println!("first: {}, second: {}", first, second);

    // #### Borrowing in Functions

    // A function that takes a reference borrows its argument, so the caller
    // keeps ownership. (Functions that only read text usually take a `&str`;
    // see [Strings](strings).)
    fn length(s: &String) -> usize {
        s.len()
    }

    let word = String::from("hello");
    println!("'{}' has length {}", word, length(&word));

    // With `&mut`, the function can change the caller's value.
    fn add_world(s: &mut String) {
        s.push_str(", world");
    }

    let mut greeting = String::from("hello");
    add_world(&mut greeting);
    println!("greeting: {}", greeting);
}
