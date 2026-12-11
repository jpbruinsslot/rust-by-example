// Title: Compound Types - Arrays
// Group: Basics
// Language: rust
//
// The array type is a compound type that allows you to store multiple values
// of the same type next to each other in memory. Arrays are useful when you
// want your data allocated on the stack rather than the heap or when you want
// to ensure you always have a fixed number of elements.

fn main() {

    // #### Creating Arrays

    // Initialize array with values of same type
    let arr_inferred = [1, 2, 3, 4, 5];
    let arr_explicit: [i32; 5] = [1, 2, 3, 4, 5];
    println!("arr_inferred: {:?}", arr_inferred);
    println!("arr_explicit: {:?}", arr_explicit);

    // Initialize array with same value
    let arr_same = [3; 5];
    println!("arr_same: {:?}", arr_same);

    // Initialize a 2D array
    let arr_2d: [[i32; 3]; 2] = [[1, 2, 3], [4, 5, 6]];
    println!("arr_2d: {:?}", arr_2d);

    // #### Accessing Elements

    // We can access array elements directly by using brackets and the index
    // of the value we want to access.
    let arr = [1, 2, 3, 4, 5];
    let first = arr[0];
    let second = arr[1];
    println!("first: {}, second: {}", first, second);

    // Array indexing requires the index to be of type usize, as it's large
    // enough to address any memory location on the platform.
    let index: usize = 2;
    // Indexes are always checked: an index past the end panics with "index
    // out of bounds" instead of reading other memory. When the compiler can
    // see the index, like `arr[10]` on this five-element array, it already
    // refuses to compile it.
    let third = arr[index];
    println!("third: {}", third);

    // Arrays are immutable by default. Use `mut` to make an array mutable and
    // set a value using its index.
    let mut arr = [1, 2, 3, 4, 5];
    arr[0] = 10;
    println!("arr: {:?}", arr);

    // To get the size of an array we can use the `len` method
    let size = arr_inferred.len();
    println!("size: {}", size);

    // #### Slices and Methods

    // Slicing arrays. A slice is a view into part of an array; `&` borrows it
    // without copying (see [Borrowing](borrowing)). Its type is `&[T]`, where
    // `T` is the element type. Functions that take a `&[T]` work with arrays,
    // vectors and slices alike.
    let slice: &[i32] = &arr[1..3];
    let rest = &arr[1..];
    let all = &arr[..];
    println!("slice: {:?}", slice);
    println!("rest: {:?}", rest);
    println!("all: {:?}", all);

    // Some useful methods. `sort` needs a mutable array.
    let mut numbers = [3, 1, 2];
    numbers.sort();
    println!("sorted: {:?}", numbers);
    println!("contains 2: {}", numbers.contains(&2));
    let sum: i32 = numbers.iter().sum();
    println!("sum: {}", sum);

    // #### Iterating

    // Iterating over arrays (see [Loops](loops))
    for element in arr {
        println!("element: {}", element);
    }

    // Iterating over arrays with index
    for (i, element) in arr.iter().enumerate() {
        println!("index: {}, element: {}", i, element);
    }

}
