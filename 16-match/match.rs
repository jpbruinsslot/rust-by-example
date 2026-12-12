// Title: Match
// Group: Custom Types
// Language: rust
//
// `match` compares a value against a list of *patterns* and runs the code of
// the first one that fits. It's like `switch` in other languages, but
// patterns can do much more (see [Patterns](patterns)).

fn main() {
    // #### Matching Values

    // Arms are tried from top to bottom, so specific patterns go first. The
    // loop runs the same `match` on several values.
    for value in [1, 3, 4, 15, 7, 0] {
        match value {
            // Match with a single pattern.
            1 => println!("{}: one", value),

            // Match with multiple patterns.
            2 | 3 => println!("{}: two or three", value),

            // Match with a range.
            4..=5 => println!("{}: four or five", value),

            // `x @ pattern` names the matched value.
            x @ 12..=20 => println!("{}: twelve through twenty", x),

            // A *guard*, `if ...`, adds a condition to the pattern.
            x if x > 5 => println!("{}: greater than five", x),

            // `_` matches anything else.
            _ => println!("{}: something else", value),
        }
    }

    // #### `match` as an Expression

    // `match` is an expression, so it can produce a value. It must also be
    // *exhaustive*: every possible value has to be covered, which is why the
    // `match` above ends with `_`. Leaving a case out doesn't compile.
    let count = 7;
    let size = match count {
        0 => "none",
        1..=5 => "a few",
        _ => "many",
    };
    println!("{} is {}", count, size);

    // #### Destructuring

    // Matching on an enum handles each variant. Patterns can also take apart
    // (*destructure*) the data inside a variant. Because every variant is
    // covered, no `_` arm is needed.
    enum Shape {
        Circle(f64),
        Rectangle { width: f64, height: f64 },
    }

    let shapes = [
        Shape::Circle(1.0),
        Shape::Rectangle { width: 2.0, height: 3.0 },
    ];
    for shape in shapes {
        let area = match shape {
            Shape::Circle(radius) => 3.14 * radius * radius,
            Shape::Rectangle { width, height } => width * height,
        };
        println!("area: {}", area);
    }

    // Tuples are destructured the same way.
    let point = (0, 7);
    match point {
        (0, y) => println!("on the y-axis at {}", y),
        (x, 0) => println!("on the x-axis at {}", x),
        _ => println!("somewhere else"),
    }

    // #### `if let` and `matches!`

    // `if let` is a shorter `match` for when you only care about one pattern.
    // Here the value is an `Option<i32>`: `Option<T>` is an enum from the
    // standard library with the variants `Some(value)` and `None`. If
    // `result` matches `Some(value)`, the value inside is bound to `value`;
    // otherwise the `else` branch runs. The next page, [Option](option),
    // covers `Option` in full.
    let result: Option<i32> = Some(42);
    if let Some(value) = result {
        println!("The value is: {}", value);
    } else {
        println!("There is no value");
    }

    // The `matches!` macro checks whether a value matches a pattern and
    // returns a `bool`, without writing a full `match`.
    let letter = 'k';
    println!("is lowercase: {}", matches!(letter, 'a'..='z'));
}
