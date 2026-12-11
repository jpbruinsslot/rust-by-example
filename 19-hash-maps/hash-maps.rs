// Title: Collections - Hash Maps
// Group: Collections
// Language: rust
//
// `HashMap<K, V>` is a collection of key-value pairs, where `K` is the type of
// the key and `V` is the type of the value. Keys can be of any type that
// implements the `Eq` and `Hash` traits, such as booleans, integers and
// strings. Floating-point numbers can't be keys, because they don't implement
// `Eq`. Hash maps store their data on the heap and grow automatically as you
// insert entries. They don't shrink when you remove entries; call
// `shrink_to_fit()` to free unused capacity. If you need the keys in sorted
// order, use `BTreeMap`, which has a very similar API. Check the
// [documentation](https://doc.rust-lang.org/std/collections/struct.HashMap.html)
// for the most common methods and operations that can be performed on hash maps.

use std::collections::HashMap;

fn main() {

    // #### Creating and Inserting

    // Create a new hashmap with `HashMap::new()`.
    let mut ages = HashMap::new();

    // Create a hashmap with initial key-value pairs using `HashMap::from()`.
    // Indexing with `[]` returns a value directly, but panics if the key is
    // missing.
    let contacts = HashMap::from([
        ("Alice", "123-4567"),
        ("Bob", "234-5678"),
        ("Charlie", "345-6789"),
    ]);
    println!("Bob's number is {}", contacts["Bob"]);

    // Insert key-value pairs into the `HashMap`.
    ages.insert("Alice", 42);
    ages.insert("Bob", 24);
    ages.insert("Charlie", 36);
    ages.insert("Dave", 51);

    // Insert a key-value pair only if the key is not present.
    ages.entry("Alice").or_insert(28);

    // #### Reading Values

    // Retrieve the value associated with a key, in combination with `if let`.
    if let Some(age) = ages.get("Alice") {
        println!("Alice's age is {}", age);
    } else {
        println!("Alice's age is not available");
    }

    // Retrieve the value associated with a key, in combination with `match`
    match ages.get("Alice") {
        Some(age) => println!("Alice's age is {}", age),
        None => println!("Alice's age is not available"),
    }

    // #### Updating Values

    // Updating a value in the `HashMap` by overwriting. `insert` returns the
    // previous value as an `Option`, `None` if the key is new.
    if let Some(age) = ages.insert("Alice", 43) {
        println!("Alice's previous age was {}", age);
    }

    // Updating a value based on the old value.
    let age = ages.entry("Alice").or_insert(0);
    *age += 1;
    println!("Alice's age is {}", ages.get("Alice").unwrap());

    // `get_mut` returns a mutable reference to a value, if the key exists.
    if let Some(age) = ages.get_mut("Charlie") {
        *age += 1;
    }

    // #### Removing Entries

    // Removing a key-value pair. `remove` returns the removed value as an
    // `Option`, which is thrown away here.
    ages.remove("Dave");

    // Removing a key-value pair and getting the value, in combination with
    // `if let`. Bob is in the map, so `remove` returns `Some(24)`.
    if let Some(age) = ages.remove("Bob") {
        println!("Bob's age was {}", age);
    }

    // Removing a key-value pair and getting the value, in combination with
    // `match`. Bob is already gone, so removing him again returns `None`.
    match ages.remove("Bob") {
        Some(age) => println!("Bob's age was {}", age),
        None => println!("Bob's age is not available"),
    }

    // #### Checking and Iterating

    // Check if a key exists. To also use the value, use `get` with `if let`
    // as above instead, which looks the key up only once.
    println!("Has Charlie: {}", ages.contains_key("Charlie"));

    // Iterate over the key-value pairs. A `HashMap` has no order, so the pairs
    // can come out in a different order on each run.
    for (name, age) in ages.iter() {
        println!("{}: {}", name, age);
    }

    // Iterate over the key-value pairs and modify the value
    for (_, age) in ages.iter_mut() {
        *age += 1;
    }

    // Iterate over just the keys
    for name in ages.keys() {
        println!("{}", name);
    }

    // Iterate over just the values
    for age in ages.values() {
        println!("{}", age);
    }

    // #### Length and Clearing

    // Check the number of elements in the `HashMap`
    println!("The number of elements is {}", ages.len());

    // Check if the `HashMap` is empty
    println!("Is empty? {}", ages.is_empty());

    // Clear all key-value pairs
    ages.clear();

    // #### Common Patterns

    // A common use of `entry().or_insert()` is counting. It returns a mutable
    // reference to the value, inserting `0` first if the word is new.
    let text = "the cat saw the dog";
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }
    println!("'the' appears {} times", counts["the"]);

    // With `String` keys, `insert` takes ownership of the key: `name` can't
    // be used after the insert. Looking up still works with a `&str`.
    let name = String::from("Eve");
    let mut scores = HashMap::new();
    scores.insert(name, 10);
    println!("Eve's score is {:?}", scores.get("Eve"));

}
