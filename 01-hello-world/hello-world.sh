# Language: shell

# Compile it with `rustc`. Without `--edition 2024`, `rustc` uses the 2015
# edition, an older set of language rules.
$ rustc --edition 2024 hello-world.rs
$ ./hello-world
Hello, world!

# Projects are usually managed with Cargo, Rust's build tool. `cargo new`
# puts this program in `src/main.rs` and sets the edition in `Cargo.toml`.
$ cargo new hello-world
$ cd hello-world
$ cargo run
Hello, world!
