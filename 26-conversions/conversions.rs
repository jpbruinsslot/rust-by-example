// Title: Conversions
// Group: Abstraction
// Language: rust
//
// Rust doesn't convert values between types implicitly; the exception is
// references, like a `&String` that can be passed where a `&str` is expected.
// Numbers use `as` (see [Scalar Types](scalar-types)); other conversions go
// through standard library traits, which you can also implement for your own
// types.

use std::fmt;
use std::str::FromStr;

fn main() {
    // #### `From` and `Into`

    // `From` creates a type from another one. Many are built in.
    let text = String::from("hello");
    let big = i64::from(42_i32);
    println!("{} {}", text, big);

    // Implementing `From` for your own type also gives you `Into`, the same
    // conversion called on the source value.
    #[derive(Debug)]
    struct Celsius(f64);
    impl From<i32> for Celsius {
        fn from(degrees: i32) -> Self {
            Celsius(degrees as f64)
        }
    }

    let a = Celsius::from(20);
    let b: Celsius = 25.into();
    println!("{:?} {}", a, b.0);

    // #### `TryFrom` and `TryInto`

    // A conversion that can fail returns a `Result` instead. `300` doesn't
    // fit in a `u8`, where `as` would silently cut it off.
    println!("{:?}", u8::try_from(200_i32));
    println!("{:?}", u8::try_from(300_i32));

    let small: Result<u8, _> = 7_i32.try_into();
    println!("{:?}", small);

    // #### Strings

    // Any type with `Display` gets `to_string`.
    let number_text = 42.to_string();
    println!("{}", number_text + "!");

    // `parse` turns text into any type that implements `FromStr`.
    let n: i32 = "17".parse().unwrap();
    println!("{} {:?}", n, "x".parse::<i32>().is_err());

    // Implementing `FromStr` makes `parse` work for your own type, and
    // `Display` gives it `to_string`.
    #[derive(Debug)]
    struct Rgb(u8, u8, u8);
    impl FromStr for Rgb {
        type Err = String;
        fn from_str(s: &str) -> Result<Self, Self::Err> {
            let parts: Vec<&str> = s.split(',').collect();
            if parts.len() != 3 {
                return Err(format!("expected 3 parts, got {}", parts.len()));
            }
            let part = |i: usize| parts[i].trim().parse::<u8>();
            match (part(0), part(1), part(2)) {
                (Ok(r), Ok(g), Ok(b)) => Ok(Rgb(r, g, b)),
                _ => Err(String::from("not a number from 0 to 255")),
            }
        }
    }
    impl fmt::Display for Rgb {
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            write!(f, "#{:02x}{:02x}{:02x}", self.0, self.1, self.2)
        }
    }

    let color: Rgb = "255, 128, 0".parse().unwrap();
    println!("{:?} is {}", color, color.to_string());
    println!("{:?}", "1, 2".parse::<Rgb>());
}
