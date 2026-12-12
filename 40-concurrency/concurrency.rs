// Title: Concurrency
// Group: Systems
// Language: rust
//
// `std::thread` runs code on operating-system threads. Rust checks at compile
// time that threads share data safely, so data races don't compile. For sharing
// values with `Arc` and changing them with `Mutex`, see [Arc and Mutex](arc).

use std::sync::{mpsc, Arc};
use std::thread;
use std::time::Duration;

fn main() {
    // #### Spawning Threads

    // `thread::spawn` runs a closure on a new thread and returns a handle.
    // `join` waits for the thread and returns the closure's result. `move`
    // gives the thread ownership of `numbers`: it may outlive `main`'s
    // variables, so it can't borrow them.
    let numbers = vec![1, 2, 3];
    let handle = thread::spawn(move || {
        numbers.iter().sum::<i32>()
    });
    println!("sum from thread: {}", handle.join().unwrap());

    // #### Scoped Threads

    // `thread::scope` waits for all its threads before returning, so they
    // can borrow local variables without `move`.
    let mut counts = [0, 0];
    let text = "a long piece of text";
    thread::scope(|s| {
        let (left, right) = counts.split_at_mut(1);
        s.spawn(|| left[0] = text.matches('e').count());
        s.spawn(|| right[0] = text.matches('o').count());
    });
    println!("e: {}, o: {}", counts[0], counts[1]);

    // #### Channels

    // A channel sends values from one thread to another. `mpsc` means
    // *multiple producer, single consumer*: `tx` can be cloned, `rx` can't.
    let (tx, rx) = mpsc::channel();
    for id in 1..=3 {
        let tx = tx.clone();
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(10 * id));
            tx.send(format!("worker {} done", id)).unwrap();
        });
    }

    // The loop ends when every sender is dropped, so drop the original.
    drop(tx);
    for message in rx {
        println!("{}", message);
    }

    // #### `Send` and `Sync`

    // Types that may move to another thread implement `Send`; types that
    // may be shared between threads implement `Sync`. The compiler checks
    // this: moving an `Rc` into a thread doesn't compile, an `Arc` does.
    let shared = Arc::new(41);
    let handle = thread::spawn(move || *shared + 1);
    println!("answer: {}", handle.join().unwrap());
}
