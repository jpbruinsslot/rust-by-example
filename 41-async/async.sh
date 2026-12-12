# Language: shell

# This page needs the `tokio` crate, so it runs as a Cargo project with the
# code in `src/main.rs`.
$ cargo new async-example
$ cd async-example
$ cargo add tokio --features full
$ cargo run
created, not started
result 1
result 2 result 3
timed out
result 5
result 6
result 7
sum: 500500
