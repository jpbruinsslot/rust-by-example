// Title: Traits
// Group: Abstraction
// Language: rust
//
// A *trait* defines behavior that types can share: a set of methods a type
// must have to implement it. Traits are like interfaces in other languages,
// and any type can implement them, even unrelated ones.

use std::fmt;

fn main() {
    // #### Defining and Implementing Traits

    // `area` has no body, so every type must write its own. `describe` has a
    // *default* implementation, which types get for free but can override.
    trait Shape {
        fn area(&self) -> f64;

        fn describe(&self) -> String {
            format!("a shape with area {}", self.area())
        }
    }

    // An `impl Shape for Circle` block implements the trait for a type.
    struct Circle {
        radius: f64,
    }

    impl Circle {
        fn new(radius: f64) -> Circle {
            Circle { radius }
        }
    }

    impl Shape for Circle {
        fn area(&self) -> f64 {
            3.14 * self.radius * self.radius
        }
    }

    // `derive` implements common traits automatically: `Debug` for `{:?}`,
    // `PartialEq` for `==`, and more (see [Derive](derive)).
    #[derive(Debug, PartialEq)]
    struct Rectangle {
        width: f64,
        height: f64,
    }

    impl Rectangle {
        fn new(width: f64, height: f64) -> Rectangle {
            Rectangle { width, height }
        }
    }

    impl Shape for Rectangle {
        fn area(&self) -> f64 {
            self.width * self.height
        }
    }

    // #### Traits as Parameters

    // Two shapes to pass around.
    let circle = Circle::new(5.0);
    let rectangle = Rectangle::new(10.0, 20.0);

    // `&dyn Shape` accepts any type that implements `Shape` (a *trait
    // object*). The method to call is looked up at runtime.
    fn print_area(shape: &dyn Shape) {
        println!("Area: {}", shape.area());
    }

    print_area(&circle);
    print_area(&rectangle);

    // `&impl Shape` also accepts any `Shape`, but the compiler makes a copy
    // of the function per type. That's faster; `dyn` allows mixing types.
    fn describe_shape(shape: &impl Shape) {
        println!("This is {}", shape.describe());
    }

    describe_shape(&rectangle);

    // `Box<dyn Shape>` lets one `Vec` hold different shapes. A `Box` puts its
    // value on the heap (see [Box](box)), so every element has the same size.
    let shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Circle::new(1.0)),
        Box::new(Rectangle::new(2.0, 3.0)),
    ];
    for shape in shapes.iter() {
        println!("Area in the list: {}", shape.area());
    }

    // #### Standard Library Traits

    // `Display` decides how a type prints with `{}`. You can implement a
    // trait only if the trait or the type is your own (the *orphan rule*):
    // `Display` for `Vec<i32>` doesn't compile.
    impl fmt::Display for Circle {
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            write!(f, "Circle with radius {}", self.radius)
        }
    }

    println!("{}", circle);

    // The derived traits on `Rectangle` in action.
    println!("{:?}", rectangle);
    println!("Equal: {}", rectangle == Rectangle::new(10.0, 20.0));

    // #### Associated Types and Operators

    // An *associated type* is chosen by each implementation. For `Iterator`,
    // `Item` is what `next` returns. Implementing `next` gives you all other
    // iterator methods, like `collect`, for free (see
    // [Iterators](iterators)).
    struct Countdown(u32);

    impl Iterator for Countdown {
        type Item = u32;

        fn next(&mut self) -> Option<u32> {
            if self.0 == 0 {
                return None;
            }
            self.0 -= 1;
            Some(self.0 + 1)
        }
    }

    let values: Vec<u32> = Countdown(3).collect();
    println!("Countdown: {:?}", values);

    // Operators are traits too: implementing `Add` makes `+` work.
    #[derive(Debug)]
    struct Point {
        x: i32,
        y: i32,
    }

    impl std::ops::Add for Point {
        type Output = Point;

        fn add(self, other: Point) -> Point {
            Point { x: self.x + other.x, y: self.y + other.y }
        }
    }

    println!("{:?}", Point { x: 1, y: 2 } + Point { x: 3, y: 4 });
}
