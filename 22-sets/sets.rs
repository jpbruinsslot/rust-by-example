// Title: Collections - Sets
// Group: Collections
// Language: rust
//
// A `HashSet<T>` holds unique values and quickly tells whether a value is in
// it. It has no order: printing or iterating it can give a different order on
// each run. `BTreeSet` has nearly the same methods and keeps values sorted
// (see [Other Collections](other-collections)).

use std::collections::HashSet;

fn main() {
    // #### Creating and Changing Sets

    // `insert` returns `false` when the value was already there, and
    // `remove` returns whether it was there.
    let mut a = HashSet::new();
    a.insert(1);
    a.insert(2);
    a.insert(3);
    println!("inserted 2 again: {}", a.insert(2));
    println!("removed 2: {}", a.remove(&2));
    println!("contains 1: {}", a.contains(&1));

    // `HashSet::from` creates a set from an array; `collect` works too.
    let b = HashSet::from([3, 4, 5]);

    // #### Set Operations

    // The operators `|`, `&`, `-` and `^` on two `&HashSet`s return a new set:
    // the union, intersection, difference and symmetric difference.
    println!("Union: {:?}", &a | &b);
    println!("Intersection: {:?}", &a & &b);
    println!("Difference: {:?}", &a - &b);
    println!("Symmetric Difference: {:?}", &a ^ &b);

    // The methods `union`, `intersection` and so on do the same without
    // building a new set: they return an iterator over references.
    let total: i32 = a.union(&b).sum();
    println!("sum of union: {}", total);

    // #### Comparing Sets

    // A *subset* has only elements of the other set; *disjoint* sets share
    // none.
    println!("subset: {}", a.is_subset(&b));
    println!("superset: {}", a.is_superset(&b));
    println!("disjoint: {}", a.is_disjoint(&b));
}
