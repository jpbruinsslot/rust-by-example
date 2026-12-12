// Title: Constants
// Group: Basics
// Language: rust
//
// Constants are declared with `const`. Unlike an immutable `let` variable, a
// constant is computed at compile time, must have its type written out, and can
// be declared outside functions, so the whole program can use it.

// #### Declaring Constants

// `const` always needs a type. Names are `UPPER_SNAKE_CASE`, and `_` can
// group the digits of a number.
const MAX_POINTS: u32 = 100_000;

// A `static` is similar, but has one fixed place in memory for the whole
// program, while a `const` is copied wherever it is used. Prefer `const`.
static GREETING: &str = "hello";

fn main() {
    println!("{} {}", MAX_POINTS, GREETING);

    // #### Constant Types

    // A constant can have any type whose value is known at compile time,
    // including tuples and arrays. `{:?}` prints those in debug format.
    const PI: f32 = 3.14159;
    const CRAB: char = '🦀';
    const PAIR: (bool, char) = (true, CRAB);
    const ONES: [u32; 3] = [1, 1, 1];
    println!("{} {} {:?} {:?}", PI, CRAB, PAIR, ONES);

    // #### Constant Expressions

    // A constant can be computed from an expression; the compiler works out
    // the result once, at compile time.
    const SECONDS_IN_A_DAY: u32 = 60 * 60 * 24;
    println!("{}", SECONDS_IN_A_DAY);

    // A `const fn` can be called in such an expression.
    const fn square(x: u32) -> u32 {
        x * x
    }

    const SQUARED: u32 = square(12);
    println!("{}", SQUARED);
}
