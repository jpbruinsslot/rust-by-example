// Title: Structs
// Group: Custom Types
// Language: rust
//
// A *struct* groups related values into one type. Rust has three kinds:
// structs with named fields, tuple structs and unit structs. Struct names are
// `CamelCase`. Functions that belong to a struct are covered on the
// [Methods](methods) page.

fn main() {
    // #### Named Fields

    // Each field has a name and a type.
    struct Rectangle {
        width: u32,
        height: u32,
    }

    // An instance gives every field a value. Fields are read with a dot.
    let rect = Rectangle { width: 30, height: 50 };
    println!("rect: {} x {}", rect.width, rect.height);

    // *Struct update syntax* takes the remaining fields from another instance.
    let wide = Rectangle { width: 100, ..rect };
    println!("wide: {} x {}", wide.width, wide.height);

    // When a variable has the same name as a field, write it only once.
    let width = 5;
    let height = 8;
    let small = Rectangle { width, height };
    println!("small: {} x {}", small.width, small.height);

    // To change a field, the whole instance must be `mut`: Rust has no
    // mutable fields, only mutable instances.
    let mut resized = Rectangle { width: 10, height: 10 };
    resized.height = 20;

    // A pattern can take a struct apart into its fields (*destructuring*).
    let Rectangle { width, height } = resized;
    println!("resized: {} x {}", width, height);

    // #### Tuple and Unit Structs

    // A *tuple struct* has fields without names, read by position. It gives
    // a tuple its own type, so a `Color` can't be mixed up with other tuples.
    struct Color(u8, u8, u8);
    let black = Color(0, 0, 0);
    println!("black: ({}, {}, {})", black.0, black.1, black.2);

    // A *unit struct* has no fields. It's used to implement a
    // [trait](traits) on a type that holds no data.
    struct Marker;
    let _marker = Marker;

    // #### Deriving Traits

    // `#[derive(...)]` implements common [traits](traits) automatically.
    // `Debug` prints the struct with `{:?}`, or with `{:#?}` over several
    // lines; `Default` gives every field its type's default, like `0`. See
    // [Derive](derive) for more.
    #[derive(Debug, Default)]
    struct Point {
        x: i32,
        y: i32,
    }

    println!("{:?}", Point::default());

    let point = Point { x: 10, ..Point::default() };
    println!("{:#?}", point);
    println!("x + y = {}", point.x + point.y);

    // #### Visibility

    // Structs and their fields are private to their [module](modules)
    // unless marked `pub`. That matters for structs at the top level of a
    // module; inside a function, like here, a struct is only visible in that
    // function anyway.
    pub struct Person {
        pub name: String,
        age: u8,
    }

    let person = Person { name: String::from("Ferris"), age: 8 };
    println!("{} is {}", person.name, person.age);
}
