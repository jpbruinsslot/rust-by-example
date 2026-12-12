// Title: Smart Pointers - Rc and RefCell
// Group: Memory
// Language: rust
//
// Normally a value has one owner. `Rc<T>` (*reference counted*) allows
// several: it counts its owners and drops the value when the last one is
// gone. `RefCell<T>` lets you change a value through a shared reference by
// checking the borrowing rules at runtime. Both work within one thread; see
// [Arc and Mutex](arc) for the thread-safe versions.

use std::cell::RefCell;
use std::rc::Rc;

fn main() {
    // #### Shared Ownership with `Rc`

    // `Rc::new` creates the first owner, and `strong_count` returns the
    // number of owners.
    let first = Rc::new(String::from("shared"));
    println!("owners: {}", Rc::strong_count(&first));

    // `Rc::clone` adds an owner. It doesn't copy the data, it only increases
    // the count; when the clone goes out of scope, the count goes down again.
    {
        let second = Rc::clone(&first);
        println!("owners: {}, value: {}", Rc::strong_count(&first), second);
    }
    println!("owners: {}", Rc::strong_count(&first));

    // #### Interior Mutability with `RefCell`

    // `borrow_mut` gives mutable access and `borrow` read access, although
    // `cell` isn't `mut`. This is called *interior mutability*.
    let cell = RefCell::new(5);
    *cell.borrow_mut() += 1;
    println!("cell: {}", cell.borrow());

    // The borrowing rules still apply, but are checked at runtime: while
    // `reader` exists, a mutable borrow isn't allowed. `borrow_mut` would
    // panic; `try_borrow_mut` returns an error instead.
    let reader = cell.borrow();
    match cell.try_borrow_mut() {
        Ok(_) => println!("mutable borrow succeeded"),
        Err(e) => println!("mutable borrow failed: {}", e),
    }
    drop(reader);

    // A struct with a `RefCell` field can change its state in a `&self`
    // method, so callers don't need a mutable reference.
    struct Counter {
        count: RefCell<u32>,
    }
    impl Counter {
        fn increment(&self) {
            *self.count.borrow_mut() += 1;
        }
    }

    let counter = Counter { count: RefCell::new(0) };
    counter.increment();
    counter.increment();
    println!("count: {}", counter.count.borrow());

    // #### Combining Them

    // `Rc<RefCell<T>>` gives several owners that can all change the value.
    let shared = Rc::new(RefCell::new(vec![1]));
    let other_owner = Rc::clone(&shared);
    other_owner.borrow_mut().push(2);
    println!("shared: {:?}", shared.borrow());

    // A `Weak` pointer, made with `Rc::downgrade`, doesn't own the value. Two
    // `Rc`s pointing at each other would never be freed; making one of them
    // `Weak` breaks the cycle. `upgrade` returns `Some` while the value exists.
    let weak = Rc::downgrade(&shared);
    println!("alive: {}", weak.upgrade().is_some());

    drop(shared);
    drop(other_owner);
    println!("alive: {}", weak.upgrade().is_some());
}
