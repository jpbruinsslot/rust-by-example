# Language: shell

# `rustc --test` builds a test runner. In a Cargo project, `cargo test` does
# this for you, and `cargo test divide` runs only tests whose name matches.
$ rustc --edition 2024 --test testing.rs
$ ./testing --test-threads=1
running 4 tests
test tests::adds_numbers ... ok
test tests::divides ... ok
test tests::panics_on_empty - should panic ... ok
test tests::slow_test ... ignored
test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s
