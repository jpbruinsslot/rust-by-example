# Language: shell
$ rustc --edition 2024 custom-errors.rs
$ ./custom-errors
ok: 5
error: -3 is negative
42: ok 42
abc: please enter a number
-7: number out of range (-7 is negative)
run: 16
