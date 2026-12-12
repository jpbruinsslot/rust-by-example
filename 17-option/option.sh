# Language: shell
$ rustc --edition 2024 option.rs
$ ./option
10 / 2 = 5
10 / 0: can't divide by zero
Found a: 1
Found b: 2
Letter: x
Letter: y
Has d: false
Unwrapped a: 1, c: 3
d or 0: 0
d or default: 0
e or computed default: -1
a + 1: Some(2)
f + 1: None
a if even: None
b * 10 / 2: Some(10)
c / 0: None
ok_or: Err("z not found")
a + b: Some(3), a + z: None
length: Some(6), name: Some("Ferris")
taken: Some(3), left: None
