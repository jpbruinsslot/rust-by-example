# Language: shell
$ rustc --edition 2024 error-handling.rs
$ ./error-handling
Error: division by zero
if let: 5
let else: 5
20 / 4 = 5
Error: invalid digit found in string
Error: division by zero
unwrap_or: 0
map: Ok(10)
and_then: Ok(10)
map_err: Err("failed: division by zero")
ok: None
collect: Ok([50, 20, 10])
expect: 5
