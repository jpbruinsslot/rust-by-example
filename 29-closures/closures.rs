// Title: Closures
// Group: Abstraction
// Language: rust
//
// A *closure* is a function without a name that can use the variables around
// it. Closures can be stored in variables and passed to functions.

fn main() {
    // #### Defining Closures

    // Parameters go between `|`s, followed by the body. A closure is called
    // like a function.
    let add = |a: i32, b: i32| -> i32 { a + b };
    println!("add: {}", add(1, 2));

    // Types can usually be inferred, and a single expression needs no braces.
    // The first call fixes the types: `add_short(1.0, 2.0)` wouldn't compile.
    let add_short = |a, b| a + b;
    println!("add_short: {}", add_short(3, 4));

    // #### Capturing Variables

    // `add_x` uses `x` from the surrounding code, which a function can't.
    let x = 1;
    let add_x = |y| x + y;
    println!("add_x: {}", add_x(2));

    // A closure that changes a captured variable must be `mut`. It borrows
    // `count` mutably until its last use.
    let mut count = 0;
    let mut increment = || count += 1;
    increment();
    increment();
    println!("Count: {}", count);

    // #### Closures as Parameters

    // The bound `F: Fn(i32) -> i32` accepts any closure from `i32` to `i32`.
    fn call_with_one<F>(closure: F) -> i32
    where
        F: Fn(i32) -> i32,
    {
        closure(1)
    }

    let answer = call_with_one(|x| x + 2);
    println!("Answer: {}", answer);

    // #### Closure Traits

    // A closure that only reads what it captures is `Fn`; one that changes
    // it, like `increment`, is `FnMut`; one that gives it away is `FnOnce`
    // and can be called only once. `give_name` returns `name` itself.
    let name = String::from("Ferris");
    let give_name = || name;
    println!("Name: {}", give_name());

    // #### Returning Closures

    // `move` makes the closure own what it captures, so it can outlive the
    // function that made it. `impl Fn(i32) -> i32` means "some closure".
    fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
        move |x| x + n
    }

    let add_five = make_adder(5);
    println!("Adding five: {}", add_five(10));

    // #### Closures and Iterators

    // Closures are often passed to iterator methods like `filter` and `map`
    // (see [Iterators](iterators)).
    let doubled_evens: Vec<i32> = [1, 2, 3, 4]
        .into_iter()
        .filter(|n| n % 2 == 0)
        .map(|n| n * 2)
        .collect();
    println!("Doubled evens: {:?}", doubled_evens);
}
