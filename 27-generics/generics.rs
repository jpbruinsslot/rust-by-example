// Title: Generics
// Group: Abstraction
// Language: rust
//
// *Generics* let one function, struct, enum or trait work with many types. A
// type parameter, written in angle brackets and usually named `T`, stands
// for "any type"; a [trait](traits) bound narrows it down to types that can
// do what the code needs. The compiler generates a separate copy for each
// type used, so generic code is as fast as hand-written code.

#![allow(unused)]
use std::fmt::Display;

fn main() {
    // #### Generic Functions

    // `first` works for a slice of any type `T`.
    fn first<T>(slice: &[T]) -> Option<&T> {
        slice.get(0)
    }

    let numbers = vec![10, 20, 30];
    let floats = vec![1.1, 2.2, 3.3];
    let words = vec!["apple", "banana", "cherry"];
    println!("{:?} {:?} {:?}", first(&numbers), first(&floats), first(&words));

    // A function can have several type parameters.
    fn pair<T, U>(x: T, y: U) -> (T, U) {
        (x, y)
    }

    let mixed = pair(10, "ten");

    // #### Trait Bounds

    // `T: PartialOrd` allows only types that can be compared with `>`.
    // (`list[0]` panics on an empty slice.)
    fn largest<T: PartialOrd>(list: &[T]) -> &T {
        let mut largest = &list[0];
        for item in list {
            if item > largest {
                largest = item;
            }
        }
        largest
    }

    println!("{} {} {}", largest(&numbers), largest(&floats), largest(&words));

    // Several bounds are joined with `+`. A `where` clause keeps a long
    // signature readable.
    fn print_max<T>(x: T, y: T)
    where
        T: Display + PartialOrd,
    {
        println!("max: {}", if x > y { x } else { y });
    }
    print_max(10, 20);

    // #### Generic Structs and Enums

    // `impl<T>` declares `T` before it's used in `Wrapper<T>`.
    struct Wrapper<T> {
        value: T,
    }
    impl<T> Wrapper<T> {
        fn get(&self) -> &T {
            &self.value
        }
    }

    // An `impl` for one concrete type adds methods only to that type:
    // `Wrapper { value: "text" }.half()` doesn't compile.
    impl Wrapper<f64> {
        fn half(&self) -> f64 {
            self.value / 2.0
        }
    }

    let text = Wrapper { value: "text" };
    let number = Wrapper { value: 3.0 };
    println!("{} {}", text.get(), number.half());

    // Enums can be generic too. `Result<T, E>` from the standard library is
    // defined exactly like this.
    enum Response<T, E> {
        Success(T),
        Failure(E),
    }

    let response: Response<u16, &str> = Response::Failure("not found");

    // #### Const Generics

    // A parameter can also be a constant, like an array length.
    fn sum<const N: usize>(values: [i32; N]) -> i32 {
        values.iter().sum()
    }

    println!("{} {}", sum([1, 2, 3]), sum([1, 2, 3, 4, 5]));

    // #### Generic Traits

    // A trait can have a type parameter too. This one is implemented once,
    // for every `T` that can be compared.
    trait Sorter<T> {
        fn sort(&self, slice: &mut [T]);
    }
    struct SelectionSorter;
    impl<T: PartialOrd> Sorter<T> for SelectionSorter {
        fn sort(&self, slice: &mut [T]) {
            for i in 0..slice.len() {
                let mut min = i;
                for j in i + 1..slice.len() {
                    if slice[j] < slice[min] {
                        min = j;
                    }
                }
                slice.swap(i, min);
            }
        }
    }

    let mut numbers = vec![42, 1337, 28, 10];
    let mut words = vec!["cherry", "apple", "banana"];
    SelectionSorter.sort(&mut numbers);
    SelectionSorter.sort(&mut words);
    println!("{:?} {:?}", numbers, words);
}
