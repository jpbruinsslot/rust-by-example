// Title: Modules
// Group: Program Structure
// Language: rust
//
// *Modules* organize code into named groups and decide what is visible from
// outside. Everything in a module is private unless marked `pub`. Unlike the
// other pages, this example defines its items at the top level of the file,
// because that is where modules live.
//
// In a real project, `mod shapes;` (with a semicolon) loads a module from
// `src/shapes.rs`, and its child `round` from `src/shapes/round.rs`. The
// paths and `pub` rules are the same as below.

// #### Defining Modules

// `mod` creates a module. Items inside it are reached with `::`.
mod shapes {
    // `pub` makes an item usable outside the module.
    pub fn square_area(side: f64) -> f64 {
        side * side
    }

    // Without `pub`, only code inside `shapes` can call this.
    fn secret() -> &'static str {
        "hidden"
    }

    // A nested module. A child can use its parent's private items, and
    // `super` refers to the parent module, here `shapes`.
    pub mod round {
        pub fn circle_area(radius: f64) -> f64 {
            3.14 * radius * radius
        }

        pub fn reveal() -> &'static str {
            super::secret()
        }
    }

    // A struct's fields are private by default too, even when the struct is
    // `pub`. A private field means outside code must use a constructor.
    pub struct Square {
        pub side: f64,
        id: u32,
    }

    impl Square {
        pub fn new(side: f64) -> Square {
            Square { side, id: 1 }
        }

        pub fn id(&self) -> u32 {
            self.id
        }
    }
}

// #### Bringing Names into Scope

// `use` creates a shortcut, so `round::circle_area` doesn't need the full
// path. `crate` is the root of the current crate. `pub use` would also
// re-export the name to users of this module.
use crate::shapes::round;
use shapes::Square;

fn main() {
    println!("square: {}", shapes::square_area(2.0));
    println!("circle: {}", round::circle_area(1.0));
    println!("revealed: {}", round::reveal());

    // `shapes::secret()` wouldn't compile here: it isn't `pub`.

    let square = Square::new(3.0);
    println!("side {} with id {}", square.side, square.id());
}
