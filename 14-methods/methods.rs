// Title: Methods
// Group: Custom Types
// Language: rust
//
// Functions that belong to a type go in an `impl` block. A function that
// takes `self` is a *method* and is called on an instance with a dot. One
// without `self` is an *associated function* and is called on the type with
// `::`. A type can have any number of `impl` blocks; this page adds one per
// example.

fn main() {
    struct Rectangle {
        width: u32,
        height: u32,
    }

    // #### Associated Functions

    // `new` takes no `self`, so it's called on the type. It's the usual name
    // for a constructor. `Self` is short for the type of the `impl` block.
    impl Rectangle {
        fn new(width: u32, height: u32) -> Self {
            Self { width, height }
        }
    }

    let rect = Rectangle::new(30, 50);

    // #### Methods

    // How a method takes `self` decides what it may do with the instance.
    // `&self` borrows it to read, so `rect` and `small` stay usable.
    impl Rectangle {
        fn area(&self) -> u32 {
            self.width * self.height
        }

        fn can_hold(&self, other: &Rectangle) -> bool {
            self.width > other.width && self.height > other.height
        }
    }

    let small = Rectangle::new(10, 20);
    println!("area: {}", rect.area());
    println!("rect can hold small: {}", rect.can_hold(&small));

    // `&mut self` borrows it to change it, so the instance must be `mut`.
    impl Rectangle {
        fn grow(&mut self, by: u32) {
            self.width += by;
            self.height += by;
        }
    }

    let mut growing = Rectangle::new(1, 1);
    growing.grow(4);
    println!("grown: {} x {}", growing.width, growing.height);

    // `self` takes ownership and consumes the instance. Returning it again as
    // `Self` lets calls be chained; `mut self` allows changing it first.
    impl Rectangle {
        fn with_width(mut self, width: u32) -> Self {
            self.width = width;
            self
        }
    }

    let chained = Rectangle::new(1, 2).with_width(20);
    println!("chained: {} x {}", chained.width, chained.height);
}
