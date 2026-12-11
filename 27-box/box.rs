// Title: Smart Pointers - Box
// Group: Memory
// Language: rust
//
// A *smart pointer* points to data and also owns it: when the smart pointer
// is dropped, so is the data. The simplest one is `Box<T>`, which puts a
// value on the heap. References (`&`, `&mut`) point to data too, but don't
// own it; see [Borrowing](borrowing). `Box<dyn Trait>`, for a collection of
// different types, is shown on the [Traits](traits) page.

fn main() {
    // #### Putting a Value on the Heap

    // `Box::new` moves a value to the heap. A `Box` prints like the value it
    // holds, `*b` gives the value itself, and the memory is freed when `b`
    // goes out of scope.
    let b = Box::new(5);
    println!("b: {}, b + 1: {}", b, *b + 1);

    // #### Recursive Types

    // A type that contains itself directly would have no fixed size. A `Box`
    // always has the size of a pointer, so it breaks the recursion.
    #[derive(Debug)]
    enum List {
        Cons(i32, Box<List>),
        Nil,
    }
    let list = List::Cons(1, Box::new(List::Cons(2, Box::new(List::Nil))));
    println!("list: {:?}", list);

    // `rest` is a `&Box<List>`, which can be passed where a `&List` is
    // expected.
    fn sum(list: &List) -> i32 {
        match list {
            List::Cons(value, rest) => value + sum(rest),
            List::Nil => 0,
        }
    }
    println!("sum: {}", sum(&list));

}
