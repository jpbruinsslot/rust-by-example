// Title: Iterators
// Group: Abstraction
// Language: rust
//
// An *iterator* produces values one at a time. `for` loops use them, and
// they have many methods that take [closures](closures). Any type can be
// one by implementing the `Iterator` trait and its `next` method (see
// [Traits](traits)).

fn main() {
    // #### Creating Iterators

    // `iter` borrows the elements, `iter_mut` borrows them mutably, and
    // `into_iter` takes ownership of the collection.
    let mut numbers = vec![1, 2, 3];
    for n in numbers.iter_mut() {
        *n *= 10;
    }

    let total: i32 = numbers.iter().sum();
    println!("{:?} sum to {}", numbers, total);

    // `next` returns the values one by one, then `None`.
    let mut letters = ['a', 'b'].into_iter();
    println!("{:?} {:?} {:?}", letters.next(), letters.next(), letters.next());

    // #### Adapters

    // *Adapters* like `map` and `filter` return a new iterator. They are
    // *lazy*: nothing happens until a method like `collect` asks for values.
    let evens_squared: Vec<i32> = (1..=10)
        .filter(|n| n % 2 == 0)
        .map(|n| n * n)
        .collect();
    println!("{:?}", evens_squared);

    // `enumerate` adds an index, `zip` pairs two iterators, and `take`,
    // `skip` and `rev` choose which values come through.
    let names = ["ann", "ben", "cat"];
    for (i, name) in names.iter().enumerate().skip(1) {
        println!("{}: {}", i, name);
    }

    let ages = [31, 25, 47];
    let pairs: Vec<_> = names.iter().zip(ages).collect();
    println!("{:?}", pairs);

    let last_two: Vec<_> = (1..=5).rev().take(2).collect();
    println!("{:?}", last_two);

    // #### Consumers

    // *Consumers* use up the iterator and return a result.
    let values = [4, 8, 15, 16, 23, 42];
    println!("count: {}", values.iter().count());
    println!("max: {:?}", values.iter().max());
    println!("any odd: {}", values.iter().any(|v| v % 2 == 1));
    println!("first > 10: {:?}", values.iter().find(|v| **v > 10));
    println!("position of 16: {:?}", values.iter().position(|v| *v == 16));

    // `fold` combines all values into one, starting from an initial value.
    let product = (1..=5).fold(1, |acc, n| acc * n);
    println!("5! = {}", product);

    // `collect` can build many types; the type annotation picks which.
    let text: String = vec!["a", "b", "c"].into_iter().collect();
    println!("{}", text);

    // #### Sorting by a Key

    // Sorting isn't an iterator method, but `sort_by_key` takes a closure
    // too, and `chars` gives an iterator over a string.
    let mut words = vec!["banana", "kiwi", "apple"];
    words.sort_by_key(|w| w.len());
    let initials: String =
        words.iter().filter_map(|w| w.chars().next()).collect();
    println!("{:?} {}", words, initials);
}
