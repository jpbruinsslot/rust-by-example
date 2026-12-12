# Language: shell
$ rustc --edition 2024 conversions.rs
$ ./conversions
hello 42
Celsius(20.0) 25
Ok(200)
Err(TryFromIntError(PosOverflow))
Ok(7)
42!
17 true
Rgb(255, 128, 0) is #ff8000
Err("expected 3 parts, got 2")
