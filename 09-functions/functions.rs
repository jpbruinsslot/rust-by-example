// Title: Functions
// Group: Control Flow
// Language: rust
//
// Functions are declared with `fn`, and their names are `snake_case`.
// Parameter types are always written out; the return type follows `->`.

// #### Defining and Calling Functions

// Functions usually live at the top level of a file. The last expression,
// here `x + y`, is the return value.
fn add(x: i32, y: i32) -> i32 {
    x + y
}

fn main() {
    // A call works wherever in the file the function is defined.
    let result = add(1, 2);
    println!("Adding two numbers: {}", result);

    // #### Nested Functions

    // A function defined inside another one is only visible there; this site
    // often does that to keep a definition next to its use. It can't use the
    // variables around it, like `result`; a [closure](closures) can. Note:
    // `x - y;` with a semicolon would return `()` and not compile.
    fn subtract(x: i32, y: i32) -> i32 {
        x - y
    }

    let result = subtract(2, 1);
    println!("Subtracting two numbers: {}", result);

    // #### Return Values

    // Functions can return multiple values, and this is done using tuples.
    fn swap(x: i32, y: i32) -> (i32, i32) {
        (y, x)
    }

    let result = swap(1, 2);
    println!("Swapping two numbers: {} {}", result.0, result.1);

    // `return` can also leave a function early, before its last expression.
    fn absolute(x: i32) -> i32 {
        if x >= 0 {
            return x;
        }
        -x
    }

    println!("Absolute values: {} {}", absolute(5), absolute(-5));

    // When functions don't return a value they return an empty tuple `()`
    // known as a *unit* type.
    fn no_return() {}

    let result = no_return();
    println!("No return value: {:?}", result);

}
