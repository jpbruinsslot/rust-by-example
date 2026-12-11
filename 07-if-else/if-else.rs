// Title: If/Else
// Group: Control Flow
// Language: rust
//
// The `if` expression assesses a conditional expression, determining the
// control flow based on whether the expression evaluates to true or false.
// To branch on a pattern instead of a condition, see `if let` on the
// [Match](match) page.

fn main() {

    // #### Conditions

    // If/else works like in other languages, but the condition needs no
    // parentheses. It must be a `bool`: Rust doesn't treat numbers as true or
    // false, so `if 1 { ... }` doesn't compile.
    if true {
        println!("true");
    } else if false {
        println!("false");
    } else {
        println!("neither");
    }

    // Rust supports six comparison operators: `==`, `!=`, `<`, `>`, `<=`,
    // `>=`, and three boolean operators: `&&` (and), `||` (or) and `!` (not).
    // `&&` and `||` *short-circuit*: the right side is only evaluated when it
    // can still change the result.
    let n = 42;
    if n > 0 && n < 100 {
        println!("n is between 0 and 100");
    } else if n < 0 || n > 100 {
        println!("n is outside 0 to 100");
    } else {
        println!("n is 0 or 100");
    }

    // `!` negates a `bool`.
    let found = false;
    if !found {
        println!("not found");
    }

    // #### `if` as an Expression

    // `if` is an expression, so it returns a value and can be used in a `let`
    // statement. Both branches must then have the same type:
    // `if condition { 5 } else { "six" }` doesn't compile.
    let condition = true;
    let number = if condition { 5 } else { 6 };
    println!("The value of number is: {}", number);

}
