// Title: Smart Pointers - Box
// Group: Memory
// Language: rust
//
// `Box<T>` puts a value on the heap and keeps only a pointer to it on the
// stack. You need one for a type that contains itself, or for a value whose
// type is only known at runtime, like `Box<dyn Trait>` on the [Traits](traits)
// page. A `Box` is a *smart pointer*: it owns its data and frees it when it
// goes out of scope.

fn main() {
    // #### Putting a Value on the Heap

    // `Box::new` moves a value to the heap. A `Box` prints like the value it
    // holds, `*b` gives the value itself, and the memory is freed when `b`
    // goes out of scope.
    let b = Box::new(5);
    println!("b: {}, b + 1: {}", b, *b + 1);

    // #### Recursive Types

    // A type that contains itself directly would have no fixed size. A
    // `Box<List>` has the size of a pointer, so it breaks the recursion.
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
