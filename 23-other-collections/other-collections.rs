// Title: Collections - Others
// Group: Collections
// Language: rust
//
// Besides `Vec`, `HashMap` and `HashSet`, `std::collections` has `VecDeque`, a
// double-ended queue; `BTreeMap`, a map with sorted keys; and `BinaryHeap`, a
// priority queue.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap, VecDeque};

fn main() {
    // #### `VecDeque`

    // A double-ended queue: adding and removing at both ends is fast. A
    // `Vec` is only fast at the end.
    let mut queue = VecDeque::new();
    queue.push_back(1);
    queue.push_back(2);
    queue.push_front(0);
    println!("{:?}", queue);
    println!("front: {:?}, back: {:?}", queue.pop_front(), queue.pop_back());

    // #### `BTreeMap`

    // Like a `HashMap`, but the keys are kept sorted, so iterating always
    // gives the same order. `BTreeSet` is the sorted version of `HashSet`.
    let mut scores = BTreeMap::new();
    scores.insert("charlie", 3);
    scores.insert("alice", 5);
    scores.insert("bob", 4);
    for (name, score) in &scores {
        println!("{}: {}", name, score);
    }

    // Sorted keys also allow lookups by range.
    let from_b: Vec<_> = scores.range("b"..).map(|(name, _)| name).collect();
    println!("from b: {:?}", from_b);

    // #### `BinaryHeap`

    // A priority queue: `pop` always returns the largest element.
    let mut heap = BinaryHeap::from([3, 8, 1]);
    heap.push(5);
    println!("largest: {:?}, next: {:?}", heap.pop(), heap.pop());

    // Wrapping values in `Reverse` turns it around: smallest first.
    let mut min_heap = BinaryHeap::from([Reverse(3), Reverse(8), Reverse(1)]);
    if let Some(Reverse(smallest)) = min_heap.pop() {
        println!("smallest: {}", smallest);
    }
}
