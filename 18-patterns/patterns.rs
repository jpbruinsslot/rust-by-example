// Title: Patterns
// Group: Custom Types
// Language: rust
//
// A *pattern* describes the shape of a value and can take it apart. Patterns
// appear in `match`, but also in `let`, function parameters, `for` loops,
// `if let` and `while let`.

fn main() {
    // #### Destructuring

    // A tuple, struct or enum can be taken apart into its pieces.
    let (x, y) = (1, 2);
    println!("x: {}, y: {}", x, y);

    struct Point {
        x: i32,
        y: i32,
    }

    let Point { x: a, y: b } = Point { x: 3, y: 4 };
    println!("a: {}, b: {}", a, b);

    // `..` skips the rest, and `_` ignores a single part.
    let numbers = (1, 2, 3, 4);
    let (first, .., last) = numbers;
    let (_, second, _, _) = numbers;
    println!("{} {} {}", first, second, last);

    // Patterns can be nested.
    enum Shape {
        Circle { center: Point, radius: i32 },
        Square(i32),
    }

    let circle = Shape::Circle {
        center: Point { x: 0, y: 5 },
        radius: 2,
    };

    let shapes = [circle, Shape::Square(3)];
    for shape in &shapes {
        match shape {
            Shape::Circle {
                center: Point { x: 0, y },
                radius,
            } => {
                println!("circle on the y-axis at {}, radius {}", y, radius)
            }
            Shape::Circle { radius, .. } => println!("radius {}", radius),
            Shape::Square(side) => println!("square, side {}", side),
        }
    }

    // #### Patterns in Parameters and Loops

    // A parameter can be a pattern, and so can the variable of a `for` loop.
    fn distance((x1, y1): (i32, i32), (x2, y2): (i32, i32)) -> i32 {
        (x2 - x1).abs() + (y2 - y1).abs()
    }

    println!("distance: {}", distance((0, 0), (3, 4)));

    for (index, letter) in ['a', 'b'].iter().enumerate() {
        println!("{}: {}", index, letter);
    }

    // #### Slices

    // Slice patterns match on length and on the first or last elements.
    for list in [&[][..], &[1], &[1, 2, 3]] {
        match list {
            [] => println!("empty"),
            [one] => println!("one element: {}", one),
            [first, rest @ ..] => println!("{} and {} more", first, rest.len()),
        }
    }

    // #### Conditional Patterns

    // `while let` loops as long as the pattern matches; `pop` returns
    // `None` when the vector is empty.
    let mut stack = vec![1, 2, 3];
    while let Some(top) = stack.pop() {
        println!("popped {}", top);
    }

    // `matches!` checks a pattern and returns a `bool`.
    let c = 'k';
    println!("lowercase: {}", matches!(c, 'a'..='z'));
}
