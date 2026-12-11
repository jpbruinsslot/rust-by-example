// Title: Scalar Types
// Group: Basics
// Language: rust
//
// A scalar type holds a single value. Rust has four: integers, floating-point
// numbers, Booleans and characters.

fn main() {

    // #### Integers

    // Signed integers (`i`) can be negative. The number is the size in bits;
    // `isize` is the size of a pointer, 64 bits on most machines.
    let int_i8: i8 = -8;        // -2^7 to 2^7 - 1
    let int_i16: i16 = -16;     // -2^15 to 2^15 - 1
    let int_i32: i32 = -32;     // -2^31 to 2^31 - 1
    let int_i64: i64 = -64;     // -2^63 to 2^63 - 1
    let int_i128: i128 = -128;  // -2^127 to 2^127 - 1
    let int_isize: isize = -64; // 64-bit on 64-bit arch

    println!(
        "signed: {} {} {} {} {} {}",
        int_i8, int_i16, int_i32, int_i64, int_i128, int_isize
    );

    // Unsigned integers (`u`) are zero or positive.
    let int_u8: u8 = 8;        // 0 to 2^8 - 1
    let int_u16: u16 = 16;     // 0 to 2^16 - 1
    let int_u32: u32 = 32;     // 0 to 2^32 - 1
    let int_u64: u64 = 64;     // 0 to 2^64 - 1
    let int_u128: u128 = 128;  // 0 to 2^128 - 1
    let int_usize: usize = 64; // 64-bit on 64-bit arch

    println!(
        "unsigned: {} {} {} {} {} {}",
        int_u8, int_u16, int_u32, int_u64, int_u128, int_usize
    );

    // Every integer type has `MIN` and `MAX` constants.
    println!("i8: {} to {}", i8::MIN, i8::MAX);

    // Integer literals can be written in several bases, and a suffix like
    // `u8` sets the type. Without one the type is inferred, defaulting to
    // `i32`. A byte literal like `b'A'` is a `u8`.
    let decimal = 98_222;
    let hex = 0xff;
    let octal = 0o77;
    let binary = 0b1111_0000;
    let byte = b'A';
    let suffixed = 5u8;
    println!("{} {} {} {} {} {}", decimal, hex, octal, binary, byte, suffixed);

    // #### Floats

    // Floating-point numbers are `f32` or `f64`; the default is `f64`.
    let single: f32 = 2.5;
    let double = 3.75;
    println!("{} {}", single, double);

    // Most decimal fractions can't be stored exactly, so compare floats with
    // a small tolerance instead of `==`.
    println!("0.1 + 0.2 = {}", 0.1 + 0.2);
    println!("close to 0.3: {}", (0.1_f64 + 0.2 - 0.3).abs() < 1e-10);

    // #### Arithmetic and Casts

    // `+`, `-`, `*`, `/` and `%` (remainder) need the same type on both
    // sides. Integer division rounds toward zero.
    println!("7 / 2 = {}, 7 % 2 = {}, 7.0 / 2.0 = {}", 7 / 2, 7 % 2, 7.0 / 2.0);

    // Going past an integer's range *overflows*: a debug build panics, a
    // release build wraps around. The `checked_`, `wrapping_` and
    // `saturating_` methods choose explicitly; `checked_add` returns `None`
    // on overflow (see [Option](option)).
    let max = u8::MAX;
    println!("checked: {:?}", max.checked_add(1));
    println!("wrapping: {}", max.wrapping_add(1));
    println!("saturating: {}", max.saturating_add(1));

    // Number types are never converted implicitly; use `as`. A float is
    // truncated and clamped to the target range (`300.7 as u8` is 255); an
    // integer keeps only the bits that fit.
    println!("{} {} {}", 3.9_f64 as i32, 300_i32 as u8, -1_i32 as u8);

    // #### Booleans and Characters

    // A `bool` is `true` or `false`.
    let yes = true;
    let no: bool = false;
    println!("{} {}", yes, no);

    // A `char` is one Unicode character, not just ASCII, and always takes 4
    // bytes. Inside a string, characters take 1 to 4 bytes (see
    // [Strings](strings)).
    let letter = 'z';
    let math: char = 'ℤ';
    let cat = '😻';
    println!("{} {} {}", letter, math, cat);
    println!("size of char: {} bytes", std::mem::size_of::<char>());

}
