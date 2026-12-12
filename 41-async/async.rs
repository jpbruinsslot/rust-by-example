// Title: Async
// Group: Systems
// Language: rust
//
// *Async* code can wait for many slow operations, like network requests, at
// once without a thread for each. Rust provides `async` and `.await`; a
// *runtime* such as [Tokio](https://tokio.rs) runs the tasks. Add it to a
// Cargo project with `cargo add tokio --features full`.

use std::time::Duration;
use tokio::time::sleep;

// #### Async Functions

// An `async fn` returns a *future*: a value that will produce the result
// later. `.await` waits for it without blocking the thread; other tasks run
// in the meantime.
async fn fetch(id: u32, delay_ms: u64) -> String {
    sleep(Duration::from_millis(delay_ms)).await;
    format!("result {}", id)
}

// `#[tokio::main]` starts the runtime and runs the async `main` on it.
#[tokio::main]
async fn main() {
    // Futures are *lazy*: creating one does nothing until it is awaited.
    let future = fetch(1, 10);
    println!("created, not started");
    println!("{}", future.await);

    // #### Running Futures Concurrently

    // Awaiting one after the other adds up the waiting time. `join!` waits
    // for several futures at once, so this takes as long as the slowest.
    let (a, b) = tokio::join!(fetch(2, 30), fetch(3, 10));
    println!("{} {}", a, b);

    // `select!` waits for whichever future finishes first and drops the
    // others, for example to add a timeout.
    tokio::select! {
        result = fetch(4, 100) => println!("{}", result),
        _ = sleep(Duration::from_millis(20)) => println!("timed out"),
    }

    // #### Tasks

    // `tokio::spawn` runs a future as a separate *task*, like a lightweight
    // thread. Awaiting its handle returns the result.
    let mut handles = Vec::new();
    for id in 5..=7 {
        handles.push(tokio::spawn(fetch(id, 10)));
    }

    for handle in handles {
        println!("{}", handle.await.unwrap());
    }

    // #### Async or Threads?

    // Async suits programs that mostly wait, like servers handling many
    // connections. For heavy computation, use threads (see
    // [Concurrency](concurrency)); a long computation in a task blocks the
    // other tasks on that thread. `spawn_blocking` moves it to a thread.
    let sum = tokio::task::spawn_blocking(|| (1..=1000u64).sum::<u64>());
    println!("sum: {}", sum.await.unwrap());
}
