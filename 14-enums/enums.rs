// Title: Enums
// Group: Custom Types
// Language: rust
//
// Enums let you express a type that can be one of a few different variants.
// Rust's enums offer some powerful features, such as the ability to attach
// data to each variant (known as "associated data" or "payloads") and the
// ability to define methods on enums. Enums are particularly useful when you
// have a fixed set of options that you want to express in your code.

fn main() {

    // #### Defining Enums

    // Define an enum named `CardinalDirection` with four variants.
    enum CardinalDirection {
        North,
        East,
        South,
        West,
    }

    // Create instances of the `CardinalDirection` enum
    let north = CardinalDirection::North;
    let east = CardinalDirection::East;
    let south = CardinalDirection::South;
    let west = CardinalDirection::West;

    // The variants are namespaced under the enum's name, and all four are the
    // same type, `CardinalDirection`. That allows us to define functions that
    // take `CardinalDirection` as an argument. A `match` handles each variant
    // (see [Match](match)):
    fn move_to(direction: CardinalDirection) {
        match direction {
            CardinalDirection::North => println!("Move north"),
            CardinalDirection::East => println!("Move east"),
            CardinalDirection::South => println!("Move south"),
            CardinalDirection::West => println!("Move west"),
        }
    }

    // Call the `move_to` function with the variants of the `CardinalDirection`
    move_to(north);
    move_to(east);
    move_to(south);
    move_to(west);

    // #### Discriminants

    // In an enum where no variant has data, the variants are numbered from 0
    // by default, and you can also set the numbers yourself. `as` converts a
    // variant to its number.
    enum HttpStatus {
        Ok = 200,
        NotFound = 404,
    }
    println!(
        "West is {}, Ok is {}, NotFound is {}",
        CardinalDirection::West as i32,
        HttpStatus::Ok as i32,
        HttpStatus::NotFound as i32,
    );

    // #### Enums with Data

    // Enums can also have associated data. This is useful when you want to store
    // additional information about an enum variant. Deriving `Debug` lets us
    // print an enum, including its data, with `{:?}`. Deriving is explained on
    // the [Traits](traits) page.
    #[derive(Debug)]
    enum Animal {
        Dog(String),
        Cat { name: String, age: u8 },
        Bird,
    }

    // Create an instance of the `Dog` variant, which holds a `String`.
    let dog = Animal::Dog(String::from("Sam"));

    // The `Cat` variant has named fields, so we provide a value for each.
    let cat = Animal::Cat {
        name: String::from("Tommy"),
        age: 15,
    };
    println!("{:?}", cat);

    // The `Bird` variant has no data.
    let bird = Animal::Bird;

    // #### Methods on Enums

    // Enums can also have methods defined on them. A `match` on `self` takes
    // the data out of each variant (see [Match](match)). `..` ignores the
    // remaining fields, and because `self` is a reference, `age` is a `&u8`,
    // so `*age` reads the value.
    impl Animal {
        // A method that returns the name of the animal.
        fn name(&self) -> String {
            match self {
                Animal::Dog(name) => name.clone(),
                Animal::Cat { name, .. } => name.clone(),
                Animal::Bird => String::from("Bird"),
            }
        }

        fn age(&self) -> u8 {
            match self {
                Animal::Cat { age, .. } => *age,
                _ => 0,
            }
        }

    }

    println!("The name of the dog is: {}", dog.name());
    println!(
        "The name of the cat is: {}, and its age is: {}",
        cat.name(),
        cat.age(),
    );
    println!("The name of the bird is: {}", bird.name());

}
