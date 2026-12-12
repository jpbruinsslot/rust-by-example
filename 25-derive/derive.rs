// Title: Derive
// Group: Abstraction
// Language: rust
//
// A new struct or enum can't be printed, compared or copied: each of those
// needs a [trait](traits) implementation. For many standard traits that
// implementation is the obvious one, like comparing field by field, so
// writing it by hand is repetitive. Putting `#[derive(...)]` above the type
// lets the compiler write it for you.
//
// Deriving a trait works when every field already implements it. This page
// shows the traits you'll derive most often and what each one gives you.

use std::collections::HashSet;

fn main() {
    // #### `Debug`

    // `Debug` allows printing with `{:?}` and `{:#?}`.
    #[derive(Debug)]
    struct Book {
        title: String,
        pages: u32,
    }

    let book = Book {
        title: String::from("Rust"),
        pages: 500,
    };
    println!("{:?}", book);
    println!("{} has {} pages", book.title, book.pages);

    // #### `Clone` and `Copy`

    // `Clone` adds `.clone()`, an explicit copy. `Copy` makes assignment
    // copy instead of move (see [Ownership](ownership)); it requires `Clone`
    // and only fits small types without heap data.
    #[derive(Debug, Clone, Copy)]
    struct Point {
        x: i32,
        y: i32,
    }

    let a = Point { x: 1, y: 2 };
    let b = a;
    let c = a.clone();
    println!("a: {:?}, b: ({}, {}), c: {:?}", a, b.x, b.y, c);

    // #### Comparing

    // `PartialEq` allows `==`. `PartialOrd` allows `<` and `>`, comparing
    // fields from top to bottom; for enums, variants in declaration order.
    #[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
    enum Size {
        Small,
        Medium,
        Large,
    }

    println!("{}", Size::Small == Size::Small);
    println!("{}", Size::Small < Size::Large);

    // `Ord` (with `Eq`) means every pair of values can be ordered, which
    // `sort` and `max` need. Floats only have `PartialOrd`: `NaN` can't be
    // compared.
    let mut sizes = vec![Size::Large, Size::Small, Size::Medium];
    sizes.sort();
    println!("{:?}, max: {:?}", sizes, sizes.iter().max());

    // #### `Hash` and `Default`

    // `Hash` (with `Eq`) lets a type be a key in a `HashMap` or `HashSet`.
    #[derive(PartialEq, Eq, Hash, Debug)]
    struct UserId(u32);

    let mut seen = HashSet::new();
    seen.insert(UserId(1));
    println!("seen 1: {}", seen.contains(&UserId(1)));

    // `Default` creates a value with every field set to its default.
    #[derive(Debug, Default)]
    struct Settings {
        volume: u8,
        muted: bool,
        name: String,
    }

    let settings = Settings::default();
    println!("{:?}", settings);
    println!("{} {} {:?}", settings.volume, settings.muted, settings.name);
}
