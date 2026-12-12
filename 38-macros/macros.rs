// Title: Macros
// Group: Program Structure
// Language: rust
//
// A *macro* writes code for you at compile time. Macro calls end with `!`,
// like `println!` and `vec!`. Unlike a function, a macro can take a variable
// number of arguments and work with code, not just values.

fn main() {
    // #### Declaring Macros

    // `macro_rules!` defines a macro as a list of rules: a pattern on the
    // left and the code it turns into on the right.
    macro_rules! say_hello {
        () => {
            println!("hello!")
        };
    }
    say_hello!();

    // A pattern can capture pieces of code. `$x:expr` matches any
    // expression; other kinds include `ident` (a name) and `ty` (a type).
    macro_rules! square {
        ($x:expr) => {
            $x * $x
        };
    }
    println!("square: {}", square!(2 + 3));

    // Several rules are tried in order, like `match` arms.
    macro_rules! describe {
        (zero) => {
            "nothing"
        };
        ($x:expr) => {
            "something"
        };
    }
    println!("{} {}", describe!(zero), describe!(42));

    // #### Repetition

    // `$( ... ),*` matches a comma-separated list, and the same syntax in
    // the output repeats the code once per item.
    macro_rules! sum {
        ($($x:expr),*) => {
            0 $(+ $x)*
        };
    }
    println!("sum: {}", sum!(1, 2, 3, 4));

    // `ident` captures a name, so a macro can define things. This one
    // creates a function per name.
    macro_rules! make_greeters {
        ($($name:ident),*) => {
            $(
                fn $name() -> &'static str {
                    stringify!($name)
                }
            )*
        };
    }
    make_greeters!(morning, evening);
    println!("{} {}", morning(), evening());

    // #### Useful Standard Macros

    // `format!` builds a `String`, and `assert!` panics if a condition is
    // false. `dbg!` prints an expression and its value to standard error,
    // and `todo!` marks unfinished code by panicking.
    let total = format!("{}-{}", "a", "b");
    assert!(total.len() == 3);
    println!("{}", total);

    // `Debug` in `#[derive(Debug)]` is a *derive macro*. The standard ones
    // are built into the compiler; your own, like those of the `serde`
    // crate, are *procedural macros*: Rust code in a separate crate that
    // generates code.
    #[derive(Debug)]
    struct Generated;
    println!("{:?}", Generated);
}
