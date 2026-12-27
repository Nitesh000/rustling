//! Explains compiler errors and panics in plain English, with a next step.
//!
//! In the texts, `{1|the value}` stands for the first name between backticks in
//! the compiler's message, or for "the value" if there is none.

use crate::check::Diagnostic;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tip {
    /// What the message means.
    pub why: String,
    /// What to try.
    pub fix: String,
}

type Entry = (&'static str, &'static str, &'static str);

/// Explanations by error code, in order.
const CODES: &[Entry] = &[
    (
        "E0004",
        "This `match` doesn't cover every possible value, and {1|one case} has no arm. Rust checks this so that no case is forgotten.",
        "Add an arm for each missing case, or a catch-all arm `_ => ...` if the rest can be treated alike.",
    ),
    (
        "E0005",
        "This pattern doesn't fit every value, so a plain `let` could fail.",
        "Use `if let`, `let ... else { return }` or `match`, which say what happens when it doesn't fit.",
    ),
    (
        "E0010",
        "Constants and statics are computed while compiling, and this value needs the heap.",
        "Use a plain value such as `&str` or an array, or build it on first use with `std::sync::LazyLock`.",
    ),
    (
        "E0015",
        "Constants, statics and `const fn` are computed while compiling, so they can only call functions marked `const`.",
        "Compute the value at run time, call a `const fn` instead, or use `std::sync::LazyLock` for a static.",
    ),
    (
        "E0023",
        "The pattern has a different number of fields than the variant it matches.",
        "Give one name for each field. Use `_` for a field you don't need, or `..` for all the rest.",
    ),
    (
        "E0026",
        "The pattern names a field that the struct doesn't have.",
        "Check the spelling of the field in the struct's definition.",
    ),
    (
        "E0027",
        "The pattern leaves out some fields of the struct.",
        "Name the missing fields, or write `..` at the end to ignore them.",
    ),
    (
        "E0029",
        "Range patterns only work with numbers and characters.",
        "Use a guard instead, such as `s if s > \"m\" => ...`.",
    ),
    (
        "E0034",
        "Two traits both offer a method with this name, so Rust doesn't know which one you mean.",
        "Say it in full: `TraitName::method(&value)`.",
    ),
    (
        "E0038",
        "{1|This trait} can't be used as `dyn Trait`. That needs methods which work without knowing the real type, and some method here is generic, returns `Self` or has no `self`.",
        "Add `where Self: Sized` to the method that causes it, or use generics (`impl Trait`) instead of `dyn`.",
    ),
    (
        "E0040",
        "You can't call `drop` as a method, because Rust calls it for you at the end of the scope. Calling it twice would clean up twice.",
        "Call the function `drop(value)`. It takes ownership, so the value is cleaned up right there.",
    ),
    (
        "E0046",
        "The trait promises items that this `impl` doesn't have yet.",
        "Write the missing items: {1|the note in the message lists them}. Copy their signatures from the trait.",
    ),
    (
        "E0049",
        "The method has a different number of generic parameters than the trait asks for.",
        "Copy the signature from the trait.",
    ),
    (
        "E0050",
        "The method has a different number of parameters than the trait asks for.",
        "Copy the signature from the trait.",
    ),
    (
        "E0053",
        "The method's types differ from the ones in the trait. Look closely at `&self` against `&mut self`, too.",
        "Copy the signature from the trait and change only the body.",
    ),
    ("E0054", "Numbers can't be turned into a `bool` with `as`.", "Compare instead: `x != 0`."),
    (
        "E0057",
        "You called a closure with the wrong number of arguments.",
        "Pass one argument for each name between the `|` bars.",
    ),
    (
        "E0061",
        "You called a function with the wrong number of arguments.",
        "Compare your call with the signature that the note points to.",
    ),
    ("E0062", "One field gets a value twice.", "Delete one of the two."),
    (
        "E0063",
        "A struct needs a value for every field, and {1|one} is missing.",
        "Add the missing fields, or fill the rest with `..Default::default()` if the struct implements `Default`.",
    ),
    (
        "E0067",
        "The left side of `+=` must be a place that can hold a value.",
        "Put a variable, a field or an element on the left.",
    ),
    (
        "E0069",
        "This function promises to return a value, and here `return;` gives back nothing.",
        "Return a value of the promised type: `return value;`.",
    ),
    (
        "E0070",
        "The left side of `=` must be a place that can hold a value, such as a variable.",
        "Swap the sides, or write `==` if you wanted to compare.",
    ),
    (
        "E0072",
        "{1|This type} contains itself directly, so it would be infinitely large.",
        "Put a pointer in between, such as `Option<Box<Node>>`. A `Box` always has the same size.",
    ),
    (
        "E0080",
        "Computing this constant failed while compiling, for example because of an overflow or an index out of bounds.",
        "Read the message for the exact step that failed, and correct the calculation or the type.",
    ),
    (
        "E0106",
        "This type contains a reference, and Rust doesn't know how long it stays valid.",
        "Name the lifetime: `struct Name<'a> { text: &'a str }`, or `fn f<'a>(a: &'a str, b: &'a str) -> &'a str`. Owning the data (`String` instead of `&str`) avoids the question.",
    ),
    (
        "E0107",
        "This type or function takes a different number of generic arguments.",
        "Look at its definition and give one argument for each parameter, like `HashMap<String, u32>`.",
    ),
    (
        "E0116",
        "You can only write an `impl Type` block for types from your own crate.",
        "Define a trait with your methods and implement that for the type, or wrap the type in a struct of your own.",
    ),
    (
        "E0117",
        "Rust's orphan rule: you can implement a trait only if the trait or the type is from your own crate. Here both come from elsewhere.",
        "Wrap the type in a struct of your own (`struct Wrapper(Vec<u8>);`) and implement the trait for that.",
    ),
    (
        "E0119",
        "There are two implementations of the same trait for one type. A `#[derive(...)]` counts, and so does a general `impl<T>` that includes this type.",
        "Keep one: delete the derive or the handwritten `impl`, or narrow down the general one.",
    ),
    (
        "E0121",
        "Function signatures, constants and statics need their types written out. `_` isn't allowed there.",
        "Write the real type. The message often suggests it.",
    ),
    ("E0124", "Two fields of the struct have the same name.", "Rename or delete one of them."),
    (
        "E0133",
        "This operation can break Rust's safety promises, so it is only allowed inside `unsafe`.",
        "Wrap the smallest possible part in `unsafe { ... }`, and write a `// SAFETY:` comment that says why it is fine.",
    ),
    (
        "E0184",
        "A type can't be `Copy` and have a `Drop` at the same time. Each copy would be cleaned up, so the cleanup would happen several times.",
        "Remove `Copy`. Keep `Clone` if you need duplicates.",
    ),
    (
        "E0191",
        "This trait has an associated type, and `dyn Trait` has to say which one.",
        "Write it out, like `dyn Iterator<Item = u32>`.",
    ),
    (
        "E0195",
        "The lifetimes of this method don't match the ones in the trait.",
        "Copy the signature from the trait, including `<'a>`.",
    ),
    (
        "E0197",
        "An `impl` block without a trait can't be `unsafe`.",
        "Remove `unsafe` here, and mark single functions as `unsafe fn` instead.",
    ),
    (
        "E0199",
        "The trait is safe, so its implementation can't be `unsafe`.",
        "Remove `unsafe` in front of `impl`.",
    ),
    (
        "E0200",
        "The trait is marked `unsafe`: whoever implements it promises something that the compiler can't check.",
        "Write `unsafe impl`, after making sure that the promise in the trait's documentation holds.",
    ),
    (
        "E0201",
        "The same name is defined twice in one `impl` or trait.",
        "Rename or delete one of them.",
    ),
    (
        "E0204",
        "`Copy` duplicates a value by copying its bytes, so every field must be `Copy`. Types that own memory, such as `String` and `Vec`, aren't.",
        "Remove `Copy` and derive only `Clone`, or use fields that are `Copy`.",
    ),
    (
        "E0207",
        "A generic parameter of this `impl` appears neither in the trait nor in the type, so Rust could never know its value.",
        "Move it to the method that uses it, or make it part of the type (with `PhantomData<T>` if it holds no data).",
    ),
    (
        "E0210",
        "Rust's orphan rule: you can't implement a trait from another crate for every type `T`.",
        "Implement it for a type of your own, such as `struct Wrapper<T>(T);`.",
    ),
    (
        "E0220",
        "The trait or type has no associated type with this name.",
        "Check the spelling, or declare `type Name;` in the trait.",
    ),
    (
        "E0221",
        "Two traits both have an associated type with this name.",
        "Say which one you mean: `<T as TraitName>::Name`.",
    ),
    (
        "E0223",
        "Rust can't tell which trait this associated type belongs to.",
        "Write it in full: `<Type as Trait>::Name`.",
    ),
    (
        "E0225",
        "A `dyn` type can have only one main trait. Only marker traits like `Send` and `Sync` can be added.",
        "Define a trait that combines them: `trait Both: First + Second {}`, and use `dyn Both`.",
    ),
    (
        "E0252",
        "Two imports have the same name.",
        "Rename one, `use std::fmt::Result as FmtResult;`, or import the module and write `fmt::Result`.",
    ),
    (
        "E0255",
        "An import has the same name as something defined in this file.",
        "Rename your own item, or import the other with `as NewName`.",
    ),
    (
        "E0261",
        "The lifetime {1|used here} was never declared.",
        "Declare it after the name: `fn f<'a>(...)`, `struct Name<'a>` or `impl<'a> Name<'a>`.",
    ),
    (
        "E0262",
        "This name can't be used for a lifetime, because it has a special meaning.",
        "Pick another name, such as `'a`.",
    ),
    (
        "E0263",
        "The same lifetime is declared twice.",
        "Give each lifetime its own name, or declare it once.",
    ),
    (
        "E0267",
        "`break` and `continue` can't leave a closure, even when the closure is inside a loop.",
        "Use `return` to leave the closure, or replace it with a `for` loop.",
    ),
    (
        "E0268",
        "`break` and `continue` only make sense inside a loop.",
        "Use `return` to leave a function, or check your braces: the loop may end earlier than you think.",
    ),
    (
        "E0271",
        "The associated type is different from the one that is asked for. Often an iterator or a future yields another type than expected.",
        "Compare the two types in the message, and convert the items (for example with `.map(...)`) or change the declared type.",
    ),
    (
        "E0275",
        "Checking whether a type implements a trait never came to an end.",
        "Look for an `impl` that needs itself, and add a concrete type or a simpler bound.",
    ),
    (
        "E0276",
        "The method demands more than the trait promises, so code that knows only the trait couldn't call it.",
        "Remove the extra bound, or add it to the trait as well.",
    ),
    (
        "E0277",
        "A type is used where a trait is needed that it doesn't implement.",
        "Read which trait is missing. Implement or derive it, use another type, or add a bound like `T: Trait` in generic code.",
    ),
    (
        "E0282",
        "Rust can't work out this type from the code around it.",
        "Write the type: `let x: Vec<u32> = ...`, or use the turbofish: `.collect::<Vec<_>>()`, `.parse::<u32>()`.",
    ),
    (
        "E0283",
        "Several types would fit here, so Rust doesn't know which one you want.",
        "Name it: `let n: u32 = ...`, or `.sum::<u32>()`, `.collect::<String>()`.",
    ),
    (
        "E0307",
        "`self` can only have the type `Self`, `&Self`, `&mut Self`, or a smart pointer to it such as `Box<Self>`.",
        "Write `self`, `&self` or `&mut self`.",
    ),
    (
        "E0308",
        "The code needs one type and got another. Rust doesn't convert types silently.",
        "Find the \"expected ... found ...\" note. Convert the value (`.to_string()`, `as`, `.into()`), or change the declared type.",
    ),
    (
        "E0309",
        "The generic type could contain references that don't live long enough.",
        "Add the bound that the compiler suggests, such as `T: 'a`.",
    ),
    (
        "E0310",
        "The generic type could contain short-lived references, but it has to be valid for the whole program.",
        "Add the bound `T: 'static`, which rules out short-lived references.",
    ),
    (
        "E0317",
        "An `if` without `else` gives back `()`, but here a value is needed.",
        "Add an `else` branch that gives a value of the same type.",
    ),
    (
        "E0364",
        "You can't re-export something that is private.",
        "Make the item itself `pub` first.",
    ),
    (
        "E0365",
        "You can't re-export a module that is private.",
        "Declare it as `pub mod`, or re-export the items inside it.",
    ),
    (
        "E0366",
        "`Drop` must be implemented for the whole type, not for one version of a generic type.",
        "Write `impl<T> Drop for Name<T>`.",
    ),
    (
        "E0367",
        "`Drop` can't have extra bounds that the type itself doesn't have.",
        "Put the same bounds on the struct, or remove them from the `impl`.",
    ),
    (
        "E0368",
        "This type doesn't support an operator like `+=`.",
        "Implement the matching trait (`AddAssign` for `+=`), use a method such as `push_str`, or dereference first: `*x += 1`.",
    ),
    (
        "E0369",
        "This operator doesn't work on this type.",
        "`==` needs `#[derive(PartialEq)]`, `<` needs `PartialOrd`, and `+` needs `std::ops::Add`. In generic code add the bound, such as `T: PartialOrd`. To join text use `format!(\"{a}{b}\")`.",
    ),
    (
        "E0370",
        "The number of this enum variant would be too big for the enum's number type.",
        "Give it a smaller number, or a larger type with `#[repr(...)]`.",
    ),
    (
        "E0373",
        "The closure or `async` block only borrows a variable, but it may still run after that variable is gone. Threads and tasks can outlive the function that starts them.",
        "Write `move` in front of it, so that it owns what it uses. Clone first if you need the value afterwards, or use `std::thread::scope`.",
    ),
    (
        "E0379",
        "Methods in a trait can't be `const`.",
        "Remove `const`. For a value that is known while compiling, use an associated `const`.",
    ),
    (
        "E0381",
        "{1|This variable} is declared but may not have a value yet at this point.",
        "Give it a value where you declare it, or make sure that every branch sets it.",
    ),
    (
        "E0382",
        "{1|This value} was moved, so the old name can't be used any more. Passing a value to a function, assigning it or looping over it moves it, unless its type is `Copy`.",
        "Lend it with `&` instead of giving it away, or `.clone()` it if you really need two.",
    ),
    (
        "E0384",
        "Variables can't change unless you say so, and {1|this one} gets a second value.",
        "Declare it with `let mut`.",
    ),
    (
        "E0390",
        "You can't add methods to a primitive type such as `u32` directly.",
        "Define a trait with your methods and implement it for the type.",
    ),
    (
        "E0391",
        "Two definitions need each other before either can be finished.",
        "Break the circle, for example by giving one of them an explicit type or value.",
    ),
    (
        "E0392",
        "The struct or enum declares a parameter that it never uses.",
        "Use it in a field, delete it, or add a `PhantomData<T>` field.",
    ),
    (
        "E0401",
        "An inner function can't use the generic types of the function around it.",
        "Give the inner function its own `<T>`, or use a closure.",
    ),
    ("E0403", "Two generic parameters have the same name.", "Rename one of them."),
    (
        "E0404",
        "{1|This} isn't a trait, but it is used like one. Only traits can follow `impl ... for`, a `:` bound or `dyn`.",
        "Use the name of a trait. If you meant the type itself, write it without `impl` or `dyn`.",
    ),
    (
        "E0405",
        "Rust doesn't know a trait called {1|this}.",
        "Check the spelling, or import it with `use`.",
    ),
    (
        "E0407",
        "The method {1|here} isn't part of the trait.",
        "Check the spelling, add it to the trait, or move it to a separate `impl Type` block.",
    ),
    (
        "E0408",
        "The patterns on both sides of `|` must create the same variables.",
        "Bind the same names in each, or use separate arms.",
    ),
    (
        "E0412",
        "Rust doesn't know a type called {1|this}.",
        "Check the spelling, import it with `use`, or declare it, for example as a generic parameter `<T>`.",
    ),
    ("E0415", "Two parameters of the function have the same name.", "Rename one of them."),
    (
        "E0416",
        "The pattern uses the same name twice. Repeating a name doesn't compare the values.",
        "Use two names and compare them in a guard: `(a, b) if a == b => ...`.",
    ),
    (
        "E0422",
        "Rust doesn't know a struct called {1|this}, or the name means something else.",
        "Check the spelling, or import it with `use`.",
    ),
    (
        "E0423",
        "This is the name of a type, a macro or a module, not of a value or function. You may have used `( )` for a struct with named fields, or forgotten the `!` of a macro.",
        "Build a struct with `Name { field: value }`, and call a macro with `name!(...)`.",
    ),
    (
        "E0424",
        "`self` only exists in methods, and this function has no `self` parameter.",
        "Add `&self` (or `&mut self`) as the first parameter.",
    ),
    (
        "E0425",
        "Rust doesn't know the name {1|used here} at this point.",
        "Check the spelling, declare it with `let` or import it with `use`. A variable is gone after the `}` of the block it was made in.",
    ),
    (
        "E0426",
        "There is no loop with this label.",
        "Put the label in front of the loop: `'outer: for x in ...`.",
    ),
    ("E0428", "Two items in this module have the same name.", "Rename or delete one of them."),
    (
        "E0429",
        "`self` can't stand at the end of a `use` path on its own.",
        "Write `use std::fmt;`, or `use std::fmt::{self, Display};`.",
    ),
    (
        "E0432",
        "Rust can't find {1|this} to import.",
        "Check the path. `crate::` starts at the root of your crate, `super::` one module up. An outside crate must be listed in Cargo.toml.",
    ),
    (
        "E0433",
        "Part of this path is unknown: there is no such module, crate or type here.",
        "Import it, for example `use std::collections::HashMap;`, or check the spelling. An outside crate must be listed in Cargo.toml.",
    ),
    (
        "E0434",
        "A `fn` inside another function can't see the variables around it.",
        "Use a closure, `let f = |x| x + n;`, or pass the value as a parameter.",
    ),
    (
        "E0435",
        "This place needs a value that is known while compiling, such as the length of an array.",
        "Use a `const`, or a `Vec` when the size is known only at run time.",
    ),
    (
        "E0437",
        "The trait has no associated type with this name.",
        "Check the spelling, or add it to the trait.",
    ),
    (
        "E0438",
        "The trait has no associated constant with this name.",
        "Check the spelling, or add it to the trait.",
    ),
    (
        "E0446",
        "A public item uses a private type in its signature.",
        "Make the type `pub` too, or make the item less public.",
    ),
    (
        "E0449",
        "Trait implementations and enum variants are as public as the trait or enum itself, so `pub` isn't allowed here.",
        "Remove the `pub`.",
    ),
    (
        "E0451",
        "The struct has a private field, so other modules can't build it field by field.",
        "Use its constructor (often `Type::new(...)`), or make the field `pub` if everyone may set it.",
    ),
    (
        "E0452",
        "This lint attribute isn't written correctly.",
        "Write it like `#[allow(unused_variables)]`.",
    ),
    (
        "E0453",
        "An outer `forbid` doesn't let you allow this lint again.",
        "Correct the code instead, or change `forbid` to `deny`.",
    ),
    (
        "E0493",
        "This value has a destructor, and destructors can't run while compiling.",
        "Avoid dropping it in a constant, or build it at run time.",
    ),
    (
        "E0499",
        "Two mutable borrows of {1|the same value} are alive at the same time. Only one may exist, so that nobody changes data behind someone else's back.",
        "Finish using the first borrow before making the second one: reorder the lines, use a smaller scope, or borrow separate parts with `split_at_mut`.",
    ),
    (
        "E0500",
        "A closure needs {1|a value} that is already borrowed.",
        "Finish using the other borrow before you create the closure.",
    ),
    (
        "E0501",
        "A closure borrows {1|this value} mutably, so nobody else can use it until the closure is no longer needed.",
        "Use the value after the last call of the closure, or pass it to the closure as a parameter.",
    ),
    (
        "E0502",
        "{1|This value} is borrowed twice at the same time, once to read and once to change it. Changing data that someone is still reading isn't allowed.",
        "Finish reading before you change it: move the last use of the first borrow up, copy or clone what you need, or collect the changes and apply them afterwards.",
    ),
    (
        "E0503",
        "The value is used while a mutable borrow of it is still active.",
        "Use it after the last use of that borrow, or copy it before.",
    ),
    (
        "E0505",
        "{1|This value} is moved while a reference to it is still in use. The reference would point to nothing.",
        "Move it after the last use of the reference, clone it, or pass a reference instead.",
    ),
    (
        "E0506",
        "{1|This variable} gets a new value while something still borrows the old one.",
        "Assign after the last use of the borrow, or copy the old value first.",
    ),
    (
        "E0507",
        "You only borrowed this value, so you can't move it (or a part of it) away from its owner.",
        "Borrow it with `&` or `.as_ref()`, `.clone()` it, or swap something in with `.take()` or `std::mem::take`.",
    ),
    (
        "E0508",
        "You can't move a single element out of an array or slice, because that would leave a hole.",
        "Borrow it with `&`, `.clone()` it, or use `into_iter()` to take everything.",
    ),
    (
        "E0509",
        "You can't move a field out of a type that implements `Drop`, because its cleanup still needs all of it.",
        "Borrow or clone the field, or keep it in an `Option` and use `.take()`.",
    ),
    (
        "E0510",
        "The `match` guard changes the value that is being matched.",
        "Move the change into the body of the arm.",
    ),
    (
        "E0515",
        "This returns a reference to something that lives only inside the function. It is gone when the function ends.",
        "Return the value itself, such as `String` instead of `&str`, or `Vec<T>` instead of `&[T]`.",
    ),
    (
        "E0521",
        "A borrowed value leaves the function or closure and could be used after it is gone. This often happens with `thread::spawn` and `tokio::spawn`.",
        "Pass owned data instead (`.clone()`, `.to_string()`, `Arc`), or use `std::thread::scope`.",
    ),
    (
        "E0524",
        "Two closures change the same variable and are alive at the same time.",
        "Use one after the other, or share the value with `Cell`, `RefCell` or `Mutex`.",
    ),
    (
        "E0525",
        "The closure can be called only once, because it gives away something it captured. Here it must be callable several times.",
        "Borrow or clone the captured value inside the closure instead of moving it out.",
    ),
    (
        "E0559",
        "The enum variant has no field with this name.",
        "Check the spelling in the enum's definition.",
    ),
    (
        "E0560",
        "The struct has no field called {2|this}.",
        "Check the spelling in the struct's definition, or add the field.",
    ),
    (
        "E0562",
        "`impl Trait` is only allowed for parameters and results of functions.",
        "Use a generic parameter, a concrete type or `Box<dyn Trait>`.",
    ),
    (
        "E0565",
        "This attribute expects a name, not text in quotes.",
        "Remove the quotes, like `#[repr(C)]`.",
    ),
    (
        "E0571",
        "Only `loop` can give back a value with `break value`. A `while` or `for` loop may end without reaching the `break`.",
        "Store the value in a variable declared before the loop, or use `loop`.",
    ),
    (
        "E0572",
        "`return` is only allowed inside a function.",
        "Remove it. A constant is simply `const X: u32 = 5;`.",
    ),
    (
        "E0581",
        "The lifetime appears only in the result, so nothing says what it depends on.",
        "Use the same lifetime for a parameter, or return `&'static` or owned data.",
    ),
    (
        "E0583",
        "There is a `mod name;`, but the file for it doesn't exist.",
        "Create `name.rs` or `name/mod.rs` next to this file, or write the module inline: `mod name { ... }`.",
    ),
    (
        "E0586",
        "`..=` includes the end, so it needs one.",
        "Write the end (`1..=5`), or use `..` for an open range.",
    ),
    ("E0592", "The type has two methods with the same name.", "Rename or delete one of them."),
    (
        "E0593",
        "The closure takes a different number of arguments than the caller gives it.",
        "Change the names between the `|` bars. For pairs, as from `enumerate()`, take a tuple: `|(i, x)|`.",
    ),
    (
        "E0594",
        "You can't assign to {1|this}, because it isn't mutable or because it is behind a `&` reference.",
        "Declare it with `let mut`, or take `&mut` (in methods `&mut self`) instead of `&`.",
    ),
    (
        "E0596",
        "Changing {1|this value} needs a mutable borrow, but it isn't declared as mutable.",
        "Declare it with `let mut`, or take `&mut T` (in methods `&mut self`) instead of `&T`.",
    ),
    (
        "E0597",
        "{1|This value} is dropped at the end of its block while something still refers to it.",
        "Declare it earlier, in the same block as the reference or outside of it, or store the value itself instead of a reference.",
    ),
    (
        "E0599",
        "The type {2|here} has no method, function or variant called {1|this}.",
        "Check the spelling and the type. If a trait provides it, import that trait with `use`. If the method needs something from the inner type, derive or implement it there.",
    ),
    (
        "E0600",
        "The operators `!` and `-` don't work on this type.",
        "For text and collections use a method such as `is_empty()`, or implement `Not` or `Neg`.",
    ),
    (
        "E0601",
        "A program starts in a function called `main`, and there is none at the top level of the file.",
        "Add `fn main() { ... }`.",
    ),
    (
        "E0603",
        "{1|This item} is private, so it can be used only inside its own module.",
        "Mark it `pub` (or `pub(crate)`) where it is defined, or use the public way in.",
    ),
    (
        "E0604",
        "Only a `u8` can be turned into a `char` with `as`, because most larger numbers aren't characters.",
        "Use `char::from_u32(n)`, which returns an `Option`, or `char::from_digit` for a digit.",
    ),
    (
        "E0605",
        "`as` only converts between simple types such as numbers.",
        "Use `From` and `Into` (`String::from(x)`, `x.into()`), or `.parse()` to turn text into a number.",
    ),
    (
        "E0606",
        "`as` can't make this conversion in one step.",
        "You may have a reference where you need the value: write `*x as u32`. Otherwise convert in two steps.",
    ),
    (
        "E0607",
        "A thin pointer doesn't know the length that a slice pointer needs.",
        "Build it with `std::ptr::slice_from_raw_parts(ptr, len)`.",
    ),
    (
        "E0608",
        "Values of type {1|this} can't be indexed with `[...]`.",
        "For a tuple write `t.0`. For text use `.chars().nth(i)` or a range `&s[0..1]`. For your own type implement `Index`.",
    ),
    (
        "E0609",
        "The type has no field called {1|this}.",
        "Check the spelling in the definition of the type. An `Option`, `Result` or lock has to be opened first.",
    ),
    (
        "E0610",
        "This is a simple value such as a number, and those have no fields.",
        "Use the value itself, or check whether you meant another variable.",
    ),
    (
        "E0614",
        "The `*` operator follows a reference or smart pointer, and this is neither.",
        "Remove the `*`.",
    ),
    (
        "E0615",
        "{1|This} is a method, and you used it like a field.",
        "Add parentheses to call it: `value.method()`.",
    ),
    (
        "E0616",
        "The field {1|here} is private.",
        "Use a method of the type (often a getter), or make the field `pub` if everyone may change it.",
    ),
    (
        "E0617",
        "A C function with `...` accepts only certain types.",
        "Convert the argument, for example to `c_int` or `c_double`.",
    ),
    (
        "E0618",
        "This is called like a function, but it is a plain value.",
        "Remove the parentheses. A missing `;` or `,` on the line before can cause this, too.",
    ),
    (
        "E0620",
        "You can't convert to a type without a known size, such as `[T]` or `str`.",
        "Convert to a reference instead: `&x as &[T]`.",
    ),
    (
        "E0621",
        "The body returns or stores a reference whose lifetime isn't in the signature.",
        "Give the parameter the lifetime that the message names, like `x: &'a str`.",
    ),
    (
        "E0623",
        "Two references have different lifetimes, but the code needs one to live as long as the other.",
        "Give both the same name, such as `'a`, or say `'a: 'b`.",
    ),
    (
        "E0624",
        "This method is private to its module.",
        "Use a public method of the type, or mark it `pub`.",
    ),
    (
        "E0635",
        "The compiler doesn't know this unstable feature.",
        "Remove the `#![feature(...)]` line. The feature may be stable by now.",
    ),
    (
        "E0658",
        "This is an experimental feature that stable Rust doesn't allow yet.",
        "Use a stable alternative. The course never needs a nightly compiler.",
    ),
    (
        "E0689",
        "Rust doesn't know which number type this is, so it can't find the method.",
        "Write the type: `2.0_f64.sqrt()`, or `let x: f64 = 2.0;`.",
    ),
    (
        "E0700",
        "The hidden type behind `impl Trait` borrows something that the signature doesn't mention.",
        "Name the lifetime in the result: `impl Trait + use<'a>` or `impl Trait + 'a`.",
    ),
    ("E0703", "Rust doesn't know this calling convention.", "Write `extern \"C\"`."),
    (
        "E0716",
        "This value has no name, so it is dropped at the end of the statement, while a reference to it is still in use.",
        "Give the value a name with `let` first, then borrow from that.",
    ),
    (
        "E0728",
        "`.await` is only allowed inside an `async` function or block.",
        "Make the function `async fn`, or wrap the code in `async { ... }` and let the runtime run it.",
    ),
    (
        "E0732",
        "An enum with its own numbers and variants that hold data needs a fixed number type.",
        "Add `#[repr(u8)]` (or another integer type) above the enum.",
    ),
    (
        "E0733",
        "An `async fn` that calls itself would need a future of infinite size.",
        "Box the inner call: `Box::pin(f(n - 1)).await`.",
    ),
    (
        "E0744",
        "This can't be done while compiling, for example `.await` in a `const`.",
        "Move it into a normal function.",
    ),
    (
        "E0746",
        "The size of a `dyn Trait` isn't known, so a function can't return it directly.",
        "Return `impl Trait` if there is one concrete type, or `Box<dyn Trait>` if there are several.",
    ),
    (
        "E0752",
        "`main` can't be `async` on its own, because a runtime has to run it.",
        "Put `#[tokio::main]` above `async fn main`.",
    ),
    ("E0758", "A comment that starts with `/*` never ends.", "Add the closing `*/`."),
    (
        "E0762",
        "A character such as `'a'` is missing its closing quote.",
        "Add the `'`. For more than one character use double quotes.",
    ),
    ("E0763", "A byte such as `b'a'` is missing its closing quote.", "Add the `'`."),
    (
        "E0764",
        "A constant can't hold a mutable reference.",
        "Use a `static` with a `Mutex` or an atomic, or create the value at run time.",
    ),
    (
        "E0765",
        "A text starts with a double quote that is never closed, so the rest of the file looks like text to Rust.",
        "Add the closing `\"`. The problem starts at the line in the message.",
    ),
    ("E0766", "A byte string `b\"...\"` is never closed.", "Add the closing `\"`."),
    (
        "E0767",
        "The label belongs to a loop outside of this closure or `async` block, and you can't jump out of those.",
        "Use `return`, or move the loop inside.",
    ),
    (
        "E0790",
        "Rust doesn't know which type's version of this trait function you want.",
        "Name the type: `<Type as Trait>::function()` or `Type::function()`.",
    ),
];

/// Traits that E0277 complains about: a text in the message, then the tip.
const TRAITS: &[Entry] = &[
    (
        "cannot be applied to type `&mut ",
        "The variable holds a reference to a value, not the value itself, and the operator needs the value.",
        "Follow the reference with a star: `*x += 1`.",
    ),
    (
        "the `?` operator can only be used",
        "`?` returns early with the error (or `None`), so the function around it must return a `Result` or an `Option`.",
        "Change the return type, for `main` to `Result<(), Box<dyn std::error::Error>>`, and end the function with `Ok(())`. Or handle the error here with `match`.",
    ),
    (
        "the `?` operator can only be applied",
        "`?` works on a `Result` or an `Option`, and this value is neither.",
        "Remove the `?`, or check whether you forgot to call something that returns a `Result`. A future needs `.await` before the `?`.",
    ),
    (
        "`?` couldn't convert the error",
        "`?` found an error of one type, but the function returns another error type and there is no conversion between them.",
        "Implement `From<ThatError>` for your error type (`#[from]` with thiserror), convert it with `.map_err(...)`, or return `Box<dyn std::error::Error>`.",
    ),
    (
        "`?` operator",
        "`?` can't be used here with these types. A `Result` and an `Option` don't mix, and the errors must be convertible.",
        "Turn an `Option` into a `Result` with `.ok_or(...)`, or convert the error with `.map_err(...)`.",
    ),
    (
        "doesn't implement `std::fmt::Display`",
        "`{}` prints text for people, and that needs the trait `Display`. This type doesn't have it.",
        "Print it with `{:?}` if it implements `Debug`, or write `impl fmt::Display` for it.",
    ),
    (
        "doesn't implement `Display`",
        "`{}` prints text for people, and that needs the trait `Display`. This type doesn't have it.",
        "Print it with `{:?}` if it implements `Debug`, or write `impl fmt::Display` for it.",
    ),
    (
        "doesn't implement `Debug`",
        "`{:?}`, `assert_eq!`, `unwrap()` and others print the value, and that needs the trait `Debug`.",
        "Put `#[derive(Debug)]` above the type. In generic code add the bound `T: std::fmt::Debug`.",
    ),
    (
        "cannot be sent between threads safely",
        "This value isn't `Send`, so it must stay on its thread. `Rc`, `RefCell` references and raw pointers are typical causes.",
        "Use the thread-safe version: `Arc` instead of `Rc`, `Mutex` instead of `RefCell`. In async code, don't hold it across an `.await`.",
    ),
    (
        "cannot be shared between threads safely",
        "This value isn't `Sync`, so two threads can't look at it at the same time. `Cell`, `RefCell` and `Rc` are typical causes.",
        "Use `Mutex`, `RwLock` or an atomic instead of `Cell` and `RefCell`, and `Arc` instead of `Rc`.",
    ),
    (
        "cannot be known at compilation time",
        "Types like `str`, `[T]` and `dyn Trait` have no fixed size, so they can't be stored in a variable or passed directly.",
        "Put them behind a pointer: `&str`, `&[T]`, `Box<dyn Trait>`. In generic code, `T: ?Sized` allows such types behind a reference.",
    ),
    (
        "is not a future",
        "`.await` only works on futures. This is a normal value, maybe because the function isn't `async`.",
        "Remove the `.await`, or call the `async` version of the function.",
    ),
    (
        "is not an iterator",
        "This value can't be looped over directly.",
        "Call `.iter()`, `.chars()`, `.lines()` or similar, or loop over a range such as `0..n`. For your own type implement `Iterator`.",
    ),
    (
        "a value of type",
        "The iterator's items can't be collected (or summed) into this type.",
        "Compare the item type with the collection: `Vec<T>` needs `T` items, a `HashMap<K, V>` needs pairs `(K, V)`. Use `.map`, `.cloned()` or `.copied()` to change the items.",
    ),
    (
        "cannot be indexed by",
        "A `Vec`, slice or array is indexed with a `usize`, and text can't be indexed with a single number at all.",
        "Convert the index with `as usize`, or declare it as `usize`. For text use `.chars().nth(i)`.",
    ),
    (
        "can't compare",
        "These two types can't be compared with each other, often because one is a reference and the other isn't.",
        "Make both sides the same: add `&` or `*` on one side, or convert one. For your own types derive `PartialEq`.",
    ),
    (
        "cannot add",
        "`+` needs two numbers of the same type. Rust never mixes types such as `i32` and `f64` silently.",
        "Convert one side: `f64::from(n)`, or `n as f64`.",
    ),
    (
        "cannot subtract",
        "`-` needs two numbers of the same type.",
        "Convert one side: `i64::from(n)`, or `n as i64`.",
    ),
    (
        "cannot multiply",
        "`*` needs two numbers of the same type.",
        "Convert one side: `f64::from(n)`, or `n as f64`.",
    ),
    (
        "cannot divide",
        "`/` needs two numbers of the same type.",
        "Convert one side: `f64::from(n)`, or `n as f64`.",
    ),
    (
        "cannot be formatted using",
        "This type has no such format, for example hexadecimal.",
        "Use `{}` or `{:?}`, or implement the matching trait from `std::fmt`.",
    ),
    (
        ": Copy` is not satisfied",
        "This needs a type that can be copied byte by byte (`Copy`). Types that own memory, such as `String` and `Vec`, can't.",
        "Derive `Clone, Copy` if all fields are simple, or require `Clone` and call `.clone()`.",
    ),
    (
        "trait `Copy` is not implemented",
        "This needs a type that can be copied byte by byte (`Copy`). Types that own memory, such as `String` and `Vec`, can't.",
        "Derive `Clone, Copy` if all fields are simple, or require `Clone` and call `.clone()`.",
    ),
    (
        "Hash` is not satisfied",
        "Keys of a `HashMap` and members of a `HashSet` need the traits `Hash` and `Eq`.",
        "Derive `PartialEq, Eq, Hash` for the key type. Floating point numbers can't be keys.",
    ),
    (
        "Ord` is not satisfied",
        "Sorting and `BTreeMap` keys need a total order, the trait `Ord`. Floating point numbers don't have one because of NaN.",
        "Derive `PartialEq, Eq, PartialOrd, Ord`. For floats use `sort_by(|a, b| a.total_cmp(b))`.",
    ),
    (
        "Error` is not satisfied",
        "This type isn't an error type yet.",
        "Implement `std::error::Error` for it, which also needs `Debug` and `Display`. With thiserror, `#[derive(thiserror::Error)]` does it.",
    ),
    (
        "Handler<",
        "axum doesn't accept this function as a handler. Every parameter must be an extractor, the one that reads the body must come last, and the result must implement `IntoResponse`.",
        "Check the order and types of the parameters. `#[axum::debug_handler]` above the function gives a more exact message.",
    ),
    (
        "Serialize` is not satisfied",
        "serde can't write this type yet.",
        "Put `#[derive(serde::Serialize)]` above it, and above the types of its fields.",
    ),
    (
        "Deserialize<",
        "serde can't read this type yet.",
        "Put `#[derive(serde::Deserialize)]` above it, and above the types of its fields.",
    ),
    (
        "From<",
        "There is no conversion from the one type to the other, so `.into()`, `From` or `?` can't work.",
        "Implement `From<Source> for Target`, or convert by hand.",
    ),
    (
        "Default` is not satisfied",
        "This type has no default value.",
        "Derive or implement `Default`, or give the value yourself.",
    ),
];

/// Errors where the message says more than the code, or that have no code:
/// text in the message, then the tip. The first match wins.
const MESSAGES: &[Entry] = &[
    (
        "future cannot be sent between threads safely",
        "The task may continue on another thread after an `.await`, but it holds something that must stay on its thread. The note names the value: often an `Rc` or the guard of a `std::sync::Mutex`.",
        "Drop that value before the `.await` (a block `{ ... }` helps), or use `Arc` instead of `Rc` and `tokio::sync::Mutex` where a lock must be held across an `.await`.",
    ),
    (
        "cannot find macro",
        "Rust doesn't know a macro called {1|this}.",
        "Check the spelling. Import it with `use`, or for your own macro define it above the place where you use it.",
    ),
    (
        "cannot find attribute",
        "Rust doesn't know the attribute {1|here}. Helper attributes such as `#[serde(...)]` only work below the matching `#[derive(...)]`.",
        "Add the derive, or check the spelling.",
    ),
    (
        "cannot find derive macro",
        "Rust doesn't know a derive called {1|this}.",
        "Import it with `use`, and check that the crate's `derive` feature is switched on.",
    ),
    (
        "this file contains an unclosed delimiter",
        "A `{`, `(` or `[` was opened and never closed. Rust notices this only at the end of the file.",
        "Look at the opening bracket that the message marks, and add its partner. Clear indentation makes it easy to spot.",
    ),
    (
        "mismatched closing delimiter",
        "A bracket is closed by a different kind of bracket.",
        "Compare the two that the message marks, and make them a pair: `( )`, `[ ]` or `{ }`.",
    ),
    (
        "unexpected closing delimiter",
        "There is a closing bracket without an opening one.",
        "Delete it, or add the opening bracket. There may be one `}` too many further up.",
    ),
    (
        "expected `;`",
        "The statement before this place isn't finished: a semicolon is missing.",
        "Add `;` at the end of the marked line.",
    ),
    (
        "expected one of",
        "Rust found something it can't use at this place. Often a comma, a semicolon or a bracket is missing just before it.",
        "Look at the end of the previous word or line first.",
    ),
    (
        "expected expression, found",
        "A value is missing here, or a character is in the wrong place.",
        "Look just before the marked place for something unfinished.",
    ),
    (
        "expected identifier, found keyword",
        "This word is part of the language, so it can't be used as a name.",
        "Pick another name, or write `r#name`.",
    ),
    (
        "expected pattern, found",
        "A name or a pattern belongs here.",
        "Look for a missing name after `let`, or a missing arm in `match`.",
    ),
    (
        "expected item, found",
        "Outside of functions only items such as `fn`, `struct`, `use` and `const` are allowed.",
        "Move the code into a function, or check whether a `}` closes the function too early.",
    ),
    (
        "positional argument",
        "The number of `{}` in the text doesn't match the number of values after it.",
        "Give one value for each `{}`, or write the names inside: `{name}`. Write `{{` to print a brace.",
    ),
    (
        "argument never used",
        "There are more values than `{}` in the text.",
        "Add a `{}` for it, or delete the value.",
    ),
    (
        "format argument must be a string literal",
        "The first thing in `println!` and `format!` must be the text itself, in double quotes.",
        "Write `println!(\"{}\", value)` or `println!(\"{value}\")`.",
    ),
    (
        "invalid format string",
        "Something between `{` and `}` in the text isn't valid. Only names and formats like `{:.2}` are allowed there.",
        "Compute the value before, or pass it after the text. Write `{{` to print a brace.",
    ),
    (
        "literal out of range",
        "The number doesn't fit into this type.",
        "Use a larger type, such as `u32` or `i64`, or a smaller number.",
    ),
    (
        "this arithmetic operation will overflow",
        "The result doesn't fit into the type, and Rust can already see that.",
        "Use a larger type, or `checked_add`, `wrapping_add` or `saturating_add` and decide what should happen.",
    ),
    (
        "this operation will panic at runtime",
        "Rust can already see that this line will crash, for example because of an index that is too large.",
        "Correct the index or the value, or use `.get(i)`, which returns an `Option`.",
    ),
    (
        "lifetime may not live long enough",
        "The function could return or store a reference that ends sooner than its signature promises.",
        "Follow the suggestion in the message, which often is to add a lifetime such as `'a` to a parameter.",
    ),
    (
        "closure may outlive the current function",
        "The closure only borrows a variable, but it may run after the function has ended.",
        "Write `move` in front of the closure.",
    ),
    (
        "comparison operators cannot be chained",
        "Rust doesn't allow `a < b < c`. After a function name, `<` also starts a comparison.",
        "Write `a < b && b < c`. For generic arguments write `name::<T>()`.",
    ),
    (
        "character literal may only contain one codepoint",
        "Single quotes are for exactly one character.",
        "Use double quotes for text.",
    ),
    (
        "unknown start of token",
        "This character doesn't belong in Rust code. It may be a curly quote from a copied text.",
        "Replace it with the plain character from your keyboard.",
    ),
    (
        "no rules expected",
        "The macro got something that none of its rules allow.",
        "Compare your call with the patterns in the macro. A comma or semicolon may be missing.",
    ),
    (
        "unexpected end of macro invocation",
        "The macro expects more input than it got.",
        "Compare your call with the patterns in the macro.",
    ),
    (
        "recursion limit reached",
        "A macro calls itself without coming to an end.",
        "Give the macro a rule that stops, and make the input shorter with each call.",
    ),
    (
        "overflow evaluating the requirement",
        "Checking whether a type implements a trait never came to an end.",
        "Look for an `impl` that needs itself.",
    ),
    (
        "missing type for",
        "Constants, statics and parameters need their type written out.",
        "Add it: `const MAX: u32 = 10;`.",
    ),
    (
        "unused variable",
        "{1|This variable} is never read.",
        "Use it, delete it, or start its name with `_` to say that this is on purpose.",
    ),
    ("unused import", "Nothing from this `use` line is needed.", "Delete it."),
    (
        "unused `Result` that must be used",
        "The call may have failed, and nobody looks at the result.",
        "Handle it with `?`, `match` or `.expect(\"why this can't fail\")`.",
    ),
    ("is never used", "{1|This} is never used.", "Use it, or delete it."),
    (
        "linker `",
        "Rust needs a linker from your system to put the program together, and it wasn't found.",
        "Install it: `apt install build-essential` on Linux, `xcode-select --install` on a Mac, the Visual Studio C++ Build Tools on Windows.",
    ),
];

/// E0308 by what was expected and found, which only the full text says.
const MISMATCHES: &[(&str, &str, &str, &str)] = &[
    (
        "remove this semicolon",
        "",
        "The last expression of a function is its result, but a semicolon turns it into a statement that gives back `()`.",
        "Remove the semicolon at the end of the last line.",
    ),
    (
        "expected `String`, found `&str`",
        "",
        "A `String` owns its text, and a text in quotes is a borrowed `&str`.",
        "Make an owned copy with `.to_string()` or `String::from(...)`.",
    ),
    (
        "expected `&str`, found `String`",
        "",
        "The code wants to borrow text (`&str`) and got an owned `String`.",
        "Add a `&` in front: a `&String` is accepted as `&str`.",
    ),
    (
        "expected `()`, found",
        "",
        "A value is given back where nothing is expected.",
        "Add a `;` to throw the value away, or write the return type after `->`.",
    ),
    (
        "found `()`",
        "",
        "A value is needed, but this gives back nothing (`()`). A semicolon after the last expression is the usual cause.",
        "Remove the semicolon after the last expression, or return a value in every branch.",
    ),
    (
        "found enum `Option",
        "found `Option",
        "The value is inside an `Option`, because it may be missing.",
        "Open it with `match`, `if let Some(x)`, `?` or `.unwrap_or(...)`.",
    ),
    (
        "found enum `Result",
        "found `Result",
        "The value is inside a `Result`, because the call may fail.",
        "Open it with `match`, `?` or `.unwrap_or(...)`.",
    ),
    (
        "expected enum `Option",
        "expected `Option",
        "An `Option` is needed, and this is the plain value.",
        "Wrap it: `Some(value)`.",
    ),
    (
        "expected enum `Result",
        "expected `Result",
        "A `Result` is needed, and this is the plain value.",
        "Wrap it: `Ok(value)`. A function that returns `Result<(), E>` ends with `Ok(())`.",
    ),
    (
        "found future",
        "",
        "Calling an `async` function gives you a future, and nothing has run yet.",
        "Add `.await` to get the value.",
    ),
    (
        "`if` and `else` have incompatible types",
        "",
        "Both branches of an `if` must give the same type.",
        "Convert one of them. A stray semicolon in one branch turns its value into `()`.",
    ),
    (
        "`match` arms have incompatible types",
        "",
        "All arms of a `match` must give the same type.",
        "Convert the arm that differs. A stray semicolon turns a value into `()`.",
    ),
    (
        "arguments to this",
        "",
        "At least one argument has another type than the parameter.",
        "Compare your call with the signature in the note, and convert the argument or add a `&`.",
    ),
];

/// Panics and crashes: text in the output, then the tip.
const PANICS: &[Entry] = &[
    (
        "stack overflow",
        "The program ran out of stack memory. Almost always a function calls itself without ever stopping.",
        "Check that the recursion has an end, and that every call gets closer to it. Use a loop for very deep recursion.",
    ),
    (
        "called `Option::unwrap()` on a `None` value",
        "`unwrap()` was called on an `Option` that was `None`, so there was nothing to take out.",
        "Handle the missing value with `match`, `if let`, `?` or `unwrap_or`. Ask first why it is missing here.",
    ),
    (
        "called `Result::unwrap()` on an `Err` value",
        "`unwrap()` was called on a failed `Result`. The text after `Err` is the error.",
        "Pass the error on with `?`, or handle it with `match`. Then look at why the operation failed.",
    ),
    (
        "called `Result::unwrap_err()` on an `Ok` value",
        "An error was expected, but the operation worked.",
        "Check the input. The code should refuse it with an `Err`.",
    ),
    (
        "RefCell already borrowed",
        "A `RefCell` was borrowed for changing while another borrow was still active. It checks Rust's borrowing rules while the program runs.",
        "Keep each `borrow()` and `borrow_mut()` short: copy the value out, or end the first borrow with a block or `drop(...)`.",
    ),
    (
        "already borrowed",
        "A `RefCell` was borrowed for changing while another borrow was still active. It checks Rust's borrowing rules while the program runs.",
        "Keep each `borrow()` and `borrow_mut()` short: copy the value out, or end the first borrow with a block or `drop(...)`.",
    ),
    (
        "already mutably borrowed",
        "A `RefCell` was read while a `borrow_mut()` was still active.",
        "End the mutable borrow first, with a block or `drop(...)`.",
    ),
    (
        "index out of bounds",
        "The code asked for an element that doesn't exist. The last valid index is the length minus one.",
        "Check the limits of the loop, use `.get(i)`, which returns an `Option`, or loop over the elements themselves.",
    ),
    (
        "out of range for slice",
        "The range is larger than the slice.",
        "Check the start and the end of the range, limit them with `.min(v.len())`, or use `.get(a..b)`.",
    ),
    (
        "slice index starts at",
        "The start of the range is larger than its end.",
        "Check the order and the calculation of the two numbers.",
    ),
    (
        "is not a char boundary",
        "The text was cut in the middle of a character. An index into a `str` counts bytes, and characters such as `é` or `🦀` take several.",
        "Cut at positions from `.char_indices()`, or work with `.chars()`.",
    ),
    (
        "attempt to divide by zero",
        "An integer was divided by zero, which has no result.",
        "Check for zero before dividing, or use `checked_div`, which returns an `Option`.",
    ),
    (
        "attempt to calculate the remainder with a divisor of zero",
        "`%` was used with zero, which has no result.",
        "Check for zero first, or use `checked_rem`.",
    ),
    (
        "attempt to subtract with overflow",
        "The result was smaller than the type allows. Unsigned numbers such as `usize` can't go below zero.",
        "Compare before subtracting, use `checked_sub` or `saturating_sub`, or use a signed type.",
    ),
    (
        "with overflow",
        "The result was too large or too small for its type. Debug builds stop here instead of going on with a wrong number.",
        "Use a larger type, or `checked_add`, `saturating_add` or `wrapping_add` and decide what should happen.",
    ),
    (
        "not yet implemented",
        "The program reached a `todo!()`: this part isn't written yet.",
        "Replace the `todo!()` with your code.",
    ),
    ("not implemented", "The program reached an `unimplemented!()`.", "Replace it with your code."),
    (
        "entered unreachable code",
        "The program reached a place that its author thought impossible.",
        "Find out which input leads there, and handle it.",
    ),
    (
        "Cannot start a runtime from within a runtime",
        "`block_on` was called inside async code. It would block the thread that has to run the other tasks.",
        "Use `.await` instead. If synchronous code needs a runtime, move it to `tokio::task::spawn_blocking`.",
    ),
    (
        "there is no reactor running",
        "Something from Tokio was used outside of a Tokio runtime.",
        "Run it inside `#[tokio::main]`, `#[tokio::test]` or `runtime.block_on(...)`.",
    ),
    (
        "PoisonError",
        "Another thread panicked while it held this lock, so the lock is marked as poisoned.",
        "Look for the first panic in the output, because that is the real problem.",
    ),
    (
        "called `Result::expect",
        "`expect()` was called on a failed `Result`.",
        "Handle the error instead, and look at why the operation failed.",
    ),
    (
        "failed to allocate",
        "The program asked for more memory than there is.",
        "Look for a collection that grows without end, or a wrong size.",
    ),
    (
        "memory allocation of",
        "The program asked for more memory than there is.",
        "Look for a collection that grows without end, or a wrong size.",
    ),
    (
        "capacity overflow",
        "The program asked for an impossible amount of memory.",
        "Check the size you calculated. A subtraction below zero can turn into a huge number.",
    ),
    (
        "SIGSEGV",
        "The program touched memory that doesn't belong to it. In Rust this comes from `unsafe` code, or from endless recursion.",
        "Check every raw pointer: is it valid, aligned, and does its data still live?",
    ),
    (
        "double free",
        "The same memory was freed twice, which only `unsafe` code can do.",
        "Make sure that exactly one owner frees it.",
    ),
];

fn find(table: &[Entry], text: &str) -> Option<Entry> {
    table.iter().find(|(key, ..)| text.contains(key)).copied()
}

/// Replaces `{1|fallback}` with the first name between backticks in `message`.
fn fill(text: &str, message: &str) -> String {
    let mut names: Vec<&str> = message.split('`').skip(1).step_by(2).collect();
    if message.matches('`').count() % 2 == 1 {
        names.clear(); // a backtick in the code itself: don't guess
    }
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) =
        rest.match_indices('{').map(|(i, _)| i).find(|i| rest.as_bytes().get(i + 2) == Some(&b'|'))
    {
        let end = at + rest[at..].find('}').expect("placeholders are closed");
        let n = usize::from(rest.as_bytes()[at + 1] - b'1');
        out.push_str(&rest[..at]);
        match names.get(n) {
            Some(name) => out.push_str(&format!("`{name}`")),
            None => out.push_str(&rest[at + 3..end]),
        }
        rest = &rest[end + 1..];
    }
    out + rest
}

fn tip((_, why, fix): Entry, message: &str) -> Tip {
    Tip { why: fill(why, message), fix: fill(fix, message) }
}

/// Explains an error code such as `E0382` (or just `382`).
pub fn code(code: &str) -> Option<Tip> {
    let code = normalize(code);
    CODES.iter().find(|(c, ..)| *c == code).map(|&e| tip(e, ""))
}

/// `382`, `e382` and `E0382` all mean `E0382`.
pub fn normalize(code: &str) -> String {
    match code.trim_start_matches(['e', 'E']).parse::<u32>() {
        Ok(n) => format!("E{n:04}"),
        Err(_) => code.to_string(),
    }
}

/// Explains a message of the compiler.
pub fn diagnostic(d: &Diagnostic) -> Option<Tip> {
    if d.code == "E0308"
        && let Some(&(_, _, why, fix)) = MISMATCHES
            .iter()
            .find(|(a, b, ..)| d.rendered.contains(a) || !b.is_empty() && d.rendered.contains(b))
    {
        return Some(Tip { why: why.into(), fix: fix.into() });
    }
    if matches!(d.code.as_str(), "E0277" | "E0368")
        && let Some(e) = find(TRAITS, &d.message)
    {
        return Some(tip(e, &d.message));
    }
    // "cannot move out of an `Rc`" and friends say enough with their code.
    if let Some(e) = CODES.iter().find(|(c, ..)| *c == d.code) {
        return Some(tip(*e, &d.message));
    }
    find(MESSAGES, &d.message).map(|e| tip(e, &d.message))
}

/// Explains a panic or crash from what the program printed.
pub fn panic(output: &str) -> Option<Tip> {
    find(PANICS, output).map(|e| tip(e, ""))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(code: &str, message: &str, rendered: &str) -> Diagnostic {
        Diagnostic {
            code: code.into(),
            message: message.into(),
            rendered: rendered.into(),
            ..Default::default()
        }
    }

    #[test]
    fn names_come_from_the_message() {
        let t = diagnostic(&d("E0382", "borrow of moved value: `names`", "")).unwrap();
        assert!(t.why.starts_with("`names` was moved"), "{}", t.why);
        assert!(code("382").unwrap().why.starts_with("This value was moved"));
        assert!(code("E0009").is_none());
        assert_eq!(fill("a {2|x} b {1|y}{}", "`p` and `q`"), "a `q` b `p`{}");
    }

    #[test]
    fn missing_traits_get_their_own_text() {
        for (message, word) in [
            ("`Point` doesn't implement `std::fmt::Display`", "`Display`"),
            ("`Point` doesn't implement `Debug`", "derive(Debug)"),
            ("`Rc<i32>` cannot be sent between threads safely", "`Arc`"),
            ("`?` couldn't convert the error to `MyError`", "map_err"),
            ("the size for values of type `str` cannot be known at compilation time", "`&str`"),
            ("`u32` is not an iterator", ".iter()"),
            ("`u32` is not a future", ".await"),
            ("the trait bound `String: Copy` is not satisfied", "Clone"),
            ("the trait bound `Foo: Whatever` is not satisfied", "Implement or derive"),
        ] {
            let t = diagnostic(&d("E0277", message, "")).unwrap();
            assert!(t.why.contains(word) || t.fix.contains(word), "{message}: {t:?}");
        }
    }

    #[test]
    fn messages_without_a_code_and_panics() {
        assert!(
            diagnostic(&d("", "expected `;`, found `let`", "")).unwrap().why.contains("semicolon")
        );
        assert!(
            diagnostic(&d("", "cannot find macro `printn` in this scope", ""))
                .unwrap()
                .why
                .contains("`printn`")
        );
        assert!(
            diagnostic(&d("E0308", "mismatched types", "expected `String`, found `&str`"))
                .unwrap()
                .fix
                .contains("to_string")
        );
        assert!(panic("index out of bounds: the len is 3 but the index is 3").is_some());
        assert!(panic("attempt to add with overflow").unwrap().fix.contains("checked_add"));
        assert!(panic("assertion failed").is_none());
    }

    #[test]
    fn the_tables_are_tidy() {
        assert!(CODES.len() >= 80);
        assert!(CODES.is_sorted_by(|a, b| a.0 < b.0), "codes must be sorted and unique");
        for (key, why, fix) in CODES.iter().chain(TRAITS).chain(MESSAGES).chain(PANICS) {
            for text in [why, fix] {
                let text = fill(text, "");
                assert!(!text.contains('—') && !text.contains("|the"), "{key}: {text}");
                assert!(text.ends_with(['.', '?', '!']), "{key}: {text}");
                assert_eq!(text.matches('`').count() % 2, 0, "{key}: {text}");
            }
        }
    }
}
