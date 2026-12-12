// Title: Ownership
// Group: Ownership
// Language: rust
//
// Rust manages memory without a garbage collector, through *ownership*:
// 1. Each value has an **owner**, such as a variable.
// 2. There is only **one owner** at a time.
// 3. When the owner goes **out of scope**, the value is dropped.
//
// The examples use `String`, a text type whose contents live on the heap (see
// [Strings](strings)).

fn main() {
    // #### Scope

    // `msg` is dropped at the end of the block, and its memory is freed.
    {
        let msg = String::from("hello");
        println!("inside the block: {}", msg);
    }

    // #### Moving and Copying

    // Assigning a `String` *moves* it: only `b` owns the text now, so the
    // memory is freed exactly once. Using `a` afterwards doesn't compile.
    // Only the pointer, length and capacity are copied, not the heap text.
    let a = String::from("hello");
    let b = a;
    println!("b: {}", b);

    // `.clone()` copies the heap data too, so both variables own a value.
    let c = b.clone();
    println!("b: {}, c: {}", b, c);

    // Types that implement the `Copy` [trait](traits) are copied instead of
    // moved, so both variables stay valid. These are integers, floats,
    // `bool`, `char`, and tuples and arrays of those.
    let x = 5;
    let y = x;
    println!("x: {}, y: {}", x, y);

    // #### Ownership and Functions

    // Passing a value to a function moves or copies it, just like assigning.
    // After `take(text)`, `text` can't be used anymore. To let a function use
    // a value without taking it, pass a reference; see [Borrowing](borrowing).
    fn take(s: String) {
        println!("took: {}", s);
    }

    let text = String::from("hello");
    take(text);

    // Returning a value moves it out to the caller.
    fn give() -> String {
        String::from("given")
    }

    let given = give();
    println!("given: {}", given);
}
