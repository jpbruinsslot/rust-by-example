// Title: Lifetimes
// Group: Abstraction
// Language: rust
//
// Every reference has a *lifetime*: the part of the program in which it is
// valid. The compiler uses lifetimes to make sure a reference never outlives
// its data, so a dangling reference doesn't compile.
//
// Lifetimes are usually inferred. Annotations like `'a` are only needed when
// the compiler can't tell how references in a signature relate. They don't
// change how long anything lives; they only describe it.

fn main() {

    // #### Lifetime Annotations

    // `longest` returns one of its arguments. `'a` says the result is valid
    // only as long as both inputs are.
    fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
        if x.len() > y.len() {
            x
        } else {
            y
        }
    }

    let string1 = String::from("abcd");
    let result = longest(string1.as_str(), "xyz");
    println!("The longest string is: {}", result);

    // `string4` lives only inside the block, so `result2` must be used there.
    let string3 = String::from("long string is long");
    {
        let string4 = String::from("xyz");
        let result2 = longest(string3.as_str(), string4.as_str());
        println!("The longest string in the block is: {}", result2);
    }

    // #### Lifetime Elision

    // Three *elision rules* make most annotations unnecessary:
    //
    // 1. Each reference parameter gets its own lifetime.
    // 2. With exactly one input lifetime, the output gets it too.
    // 3. In a method, the output gets the lifetime of `&self`.
    //
    // `first_word` has one input (rule 2). `longest` has two and no `self`,
    // so it needs `'a`.
    fn first_word(s: &str) -> &str {
        s.split(' ').next().unwrap_or("")
    }

    println!("First word: {}", first_word("hello world"));

    // #### Lifetimes in Structs

    // A struct holding a reference needs a lifetime: an `Excerpt` can't
    // outlive the text `part` points to.
    struct Excerpt<'a> {
        part: &'a str,
    }

    // `impl<'a>` declares it too. `announce` has two inputs, but by rule 3
    // the result gets the lifetime of `&self`.
    impl<'a> Excerpt<'a> {
        fn announce(&self, message: &str) -> &str {
            println!("Attention: {}", message);
            self.part
        }
    }

    let novel = String::from("Call me Ishmael. Some years ago...");
    let first_sentence = novel.split('.').next().unwrap_or("");
    let excerpt = Excerpt { part: first_sentence };
    println!("The excerpt is: '{}'", excerpt.announce("an excerpt"));

    // #### The `'static` Lifetime

    // `'static` means valid for the whole program. String literals are
    // `'static`: they are stored in the program itself.
    let s: &'static str = "I have a static lifetime.";
    println!("{}", s);

}
