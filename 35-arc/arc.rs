// Title: Smart Pointers - Arc and Mutex
// Group: Memory
// Language: rust
//
// `Arc<T>` and `Mutex<T>` are the thread-safe counterparts of `Rc<T>` and
// `RefCell<T>` (see [Rc and RefCell](rc)). `Arc` (*atomically reference
// counted*) lets several threads own a value, and `Mutex` lets them change
// it, one thread at a time. Threads themselves are covered on the
// [Concurrency](concurrency) page.

use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    // #### Sharing with `Arc`

    // `thread::spawn` runs a closure on a new thread, and `join` waits for it
    // to finish. The thread gets its own clone of the `Arc`, moved into the
    // closure with `move`.
    let data = Arc::new(vec![1, 2, 3]);
    let for_thread = Arc::clone(&data);
    println!("owners: {}", Arc::strong_count(&data));

    let handle = thread::spawn(move || {
        println!("thread sees {:?}", for_thread);
    });
    handle.join().unwrap();

    // The thread's clone was dropped when the thread finished.
    println!("owners: {}", Arc::strong_count(&data));

    // #### Changing Shared Data with `Mutex`

    // Only one thread at a time can `lock` a `Mutex`; the others wait. The
    // lock is released when the guard that `lock` returns is dropped. `lock`
    // fails only if another thread panicked while holding it, hence `unwrap`.
    let total = Arc::new(Mutex::new(0));
    let mut handles = Vec::new();
    for _ in 0..3 {
        let total = Arc::clone(&total);
        handles.push(thread::spawn(move || {
            *total.lock().unwrap() += 1;
        }));
    }

    for handle in handles {
        handle.join().unwrap();
    }
    println!("total: {}", *total.lock().unwrap());
}
