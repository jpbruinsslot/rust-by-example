// Title: Variables
// Group: Basics
// Language: rust
//
// Variables are declared with `let` and are *immutable* by default: a value
// can't change unless the variable is marked `mut`. Types are checked at
// compile time, but usually inferred.

fn main() {
    // #### Mutability

    // Variables are immutable by default: assigning a new value to `x`
    // doesn't compile.
    let x = 5;
    println!("The value of x is: {}", x);

    // With `mut`, a variable can be given a new value.
    let mut y = 5;
    println!("The value of y is: {}", y);

    y = 6;
    println!("The value of y is: {}", y);

    // #### Types

    // The type is usually inferred, here `i32`, but can also be written out.
    let z = 5;
    println!("The value of z is: {}", z);

    let a: i32 = 5;
    println!("The value of a is: {}", a);

    // A variable can be assigned later, as long as it's before its first use.
    let b;
    b = 10;
    println!("The value of b is: {}", b);

    // #### Shadowing and Scope

    // A new `let` with the same name *shadows* the old variable. The new one
    // can have a different type: here `a` becomes a string.
    let a = "hello, world!";
    println!("The value of a is: {}", a);

    // A variable lives until the end of its block, so shadowing inside a
    // block ends with that block.
    {
        let a = 42;
        println!("Inside the block, a is: {}", a);
    }
    println!("Outside the block, a is: {}", a);

    // #### Unused Variables

    // The compiler warns about unused variables; a `_` at the start of the
    // name tells it that's intentional.
    let _unused = 3;
}
