// Title: Formatting
// Group: Basics
// Language: rust
//
// `println!` and `format!` take a *format string*: `{}` placeholders with
// options for width, alignment, decimals, number bases and debug output.
// `format!` returns the text as a `String` instead of printing it.

fn main() {
    // #### Placeholders

    // `{}` uses the value's display format; `{:?}` its debug format, which
    // also works for tuples and arrays.
    let name = "Ferris";
    let point = (3, 4);
    println!("{} is at {:?}", name, point);

    // Placeholders can be numbered, or refer to variables by name.
    println!("{0} and {1}, {1} and {0}", "a", "b");

    let age = 8;
    println!("{name} is {age}");

    // `format!` builds a `String` instead of printing.
    let text = format!("{}-{}", "rust", 2024);
    println!("{}", text);

    // #### Width and Alignment

    // A number after `:` sets the minimum width. `<`, `^` and `>` align
    // left, center and right; a character before them fills the space.
    println!("[{:8}] [{:<8}] [{:^8}] [{:>8}]", 42, "left", "mid", "right");
    println!("[{:-^12}] [{:08}]", "title", 42);

    // #### Numbers

    // `.2` sets the number of decimals, and `+` always shows the sign.
    let pi = 3.14159;
    println!("{:.2} {:+} {:8.3}", pi, 7, pi);

    // `x`, `o`, `b` and `e` print in hexadecimal, octal, binary and
    // scientific notation; `#` adds the prefix.
    println!("{:x} {:#x} {:o} {:#b} {:e}", 255, 255, 8, 5, 1234.5);

    // #### Escaping and Debug Output

    // `{{` and `}}` print a literal brace.
    println!("{{}} is a placeholder");

    // `{:#?}` spreads debug output over several lines.
    println!("{:#?}", (1, "two"));
}
