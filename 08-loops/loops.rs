// Title: Loops
// Group: Control Flow
// Language: rust
//
// Rust has three kinds of loops: `loop`, `while`, and `for`.

fn main() {

    // #### `loop`

    // The `loop` keyword tells Rust to execute a block of code over and over
    // forever, or until you explicitly tell it to stop.
    loop {
        println!("hello, world!");
        break;
    }

    // `break` can take a value, which becomes the value of the `loop`
    // expression.
    let mut counter = 0;
    let result = loop {
        counter += 1;
        if counter == 10 {
            break counter * 2;
        }
    };
    println!("The result is {}", result);

    // #### `while`

    // A while loop runs as long as a condition holds true.
    let mut number = 3;
    while number != 0 {
        println!("{}", number);
        number -= 1;
    }

    // #### `for`

    // A `for` loop is used to iterate through a collection of items.
    let array = [1, 2, 3, 4, 5];
    for element in array {
        println!("{}", element);
    }

    // You can also use a `for` loop to iterate over a range. `a..b` excludes
    // `b`.
    for i in 0..5 {
        println!("{}", i);
    }

    // `..=` is inclusive and includes the last number.
    for i in 0..=5 {
        println!("{}", i);
    }

    // `.rev()` runs a range backwards, and `.step_by(n)` takes every n-th
    // number.
    for i in (1..4).rev() {
        println!("rev: {}", i);
    }
    for i in (0..10).step_by(5) {
        println!("step_by: {}", i);
    }

    // `.enumerate()` gives the index together with each element.
    for (index, fruit) in ["apple", "banana"].iter().enumerate() {
        println!("{}: {}", index, fruit);
    }

    // #### `continue` and Labels

    // `continue` skips the rest of the current iteration. Here only the odd
    // numbers are printed.
    for i in 0..6 {
        if i % 2 == 0 {
            continue;
        }
        println!("odd: {}", i);
    }

    // `break` and `continue` apply to the innermost loop. Give an outer loop
    // a label, starting with `'`, to break out of it from an inner loop.
    'outer: for x in 0..3 {
        for y in 0..3 {
            if x + y == 3 {
                println!("found x: {}, y: {}", x, y);
                break 'outer;
            }
        }
    }

}
