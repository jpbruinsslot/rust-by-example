# Language: shell

# To run the program
$ rustc hello-world.rs
$ ./hello-world
Hello, world!

# Real projects are usually managed with Cargo, Rust's build tool. `cargo new`
# creates a project with this program in `src/main.rs`, and `cargo run`
# builds and runs it. Cargo prints its build messages before the output.
$ cargo new hello-world
$ cd hello-world
$ cargo run
Hello, world!
