// Title: Collections - Vectors
// Group: Collections
// Language: rust
//
// `Vec<T>` is a growable list of values of one type, stored on the heap. See
// [the documentation](https://doc.rust-lang.org/std/vec/struct.Vec.html) for
// all its methods.

fn main() {
    // #### Creating Vectors

    // `vec!` creates a vector from values; `vec![0; 3]` repeats one value.
    let mut v = vec![1, 2, 3, 4, 5];
    println!("{:?} {:?}", v, vec![0; 3]);

    // `Vec::new` creates an empty vector, and `push` adds to the end. The
    // element type can be written out or inferred from what you push.
    let mut numbers: Vec<i32> = Vec::new();
    numbers.push(1);
    let mut words = Vec::new();
    words.push("one");
    println!("{:?} {:?}", numbers, words);

    // `with_capacity` reserves room up front, so pushing up to that many
    // elements never has to move the vector to a bigger allocation.
    let mut reserved = Vec::with_capacity(10);
    reserved.push(1);
    println!("length {}, capacity {}", reserved.len(), reserved.capacity());

    // `collect` builds a vector from an iterator.
    let squares: Vec<i32> = (1..5).map(|x| x * x).collect();
    println!("{:?}", squares);

    // #### Accessing Elements

    // `v[2]` panics when the index is out of bounds. While `third` borrows
    // `v`, `v.push(6)` doesn't compile: the push could move the elements.
    let third = &v[2];
    println!("third: {}", third);

    // `get`, `first` and `last` return an `Option` instead of panicking.
    println!("{:?} {:?} {:?}", v.get(42), v.first(), v.last());

    // #### Iterating

    // `for x in &v` borrows each element; `for x in v` would consume `v`.
    let mut sum = 0;
    for x in &v {
        sum += x;
    }
    println!("sum: {}", sum);

    // `iter_mut` gives mutable references, to change elements in place.
    for x in v.iter_mut() {
        *x *= 10;
    }
    println!("{:?}", v);

    // #### Changing Vectors

    // `insert` and `remove` work at an index and shift the elements after
    // it. `pop` removes the last element, as an `Option`.
    v.insert(2, 15);
    let removed = v.remove(2);
    let last = v.pop();
    println!("removed {}, popped {:?}, left {:?}", removed, last, v);

    // A range gives a *slice*, a view of part of the vector.
    println!("first two: {:?}", &v[0..2]);

    // `extend` appends, `sort` sorts, `dedup` removes repeats next to each
    // other, and `retain` keeps what the [closure](closures) accepts.
    let mut list = vec![3, 1, 3];
    list.extend([2, 1]);
    list.sort();
    list.dedup();
    list.retain(|n| *n != 2);
    println!("{:?}", list);

    // #### Different Types

    // A vector holds one type; an [enum](enums) wraps different kinds of
    // values into that one type.
    enum Cell {
        Int(i32),
        Text(String),
    }

    let row = vec![Cell::Int(3), Cell::Text(String::from("hi"))];
    for cell in &row {
        match cell {
            Cell::Int(i) => println!("int: {}", i),
            Cell::Text(s) => println!("text: {}", s),
        }
    }
}
