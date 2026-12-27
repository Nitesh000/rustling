// ownership_quiz: Think like the compiler
//
// Rust's rules in four lines:
//   - A value has one owner. `=` and passing it to a function move it.
//   - Numbers, `bool`, `char` and `&` references are copied instead.
//   - Many `&`, or one `&mut`. A borrow ends after the last line that uses it.
//   - A reference must not outlive its value.
//
// YOUR TASK: read the eight pieces of code and decide what the compiler says.
// Don't try them out, that would be too easy. Write one of these answers:
//
//     "ok"          it compiles
//     "moved"       a value is used after it was moved away
//     "borrowed"    a value is changed or moved while it is borrowed
//     "too short"   a value doesn't live as long as a reference to it
//
// All of them use this function:
//
//     fn eat(food: String) { println!("{food} was good"); }
//
// Check it:  cargo run -- check ownership_quiz
// Stuck?     cargo run -- hint ownership_quiz

//     let a = 5;
//     let b = a;
//     println!("{a} {b}");
pub const PIECE_1: &str = "?";

//     let lunch = String::from("soup");
//     let hungry = false;
//     if hungry {
//         eat(lunch);
//     }
//     println!("{lunch}");
pub const PIECE_2: &str = "?";

//     let mut lunch = String::from("soup");
//     eat(lunch);
//     lunch = String::from("salad");
//     println!("{lunch}");
pub const PIECE_3: &str = "?";

//     let mut lunch = String::from("soup");
//     let first = &lunch;
//     let second = &lunch;
//     println!("{first} {second}");
//     lunch.push_str(" and bread");
//     println!("{lunch}");
pub const PIECE_4: &str = "?";

//     let mut lunch = String::from("soup");
//     let start = &lunch[..2];
//     lunch.push_str(" and bread");
//     println!("{start}");
pub const PIECE_5: &str = "?";

//     let menu;
//     {
//         let lunch = String::from("soup");
//         menu = &lunch;
//     }
//     println!("{menu}");
pub const PIECE_6: &str = "?";

//     let menu;
//     {
//         let lunch = String::from("soup");
//         menu = lunch;
//     }
//     println!("{menu}");
pub const PIECE_7: &str = "?";

//     let lunch = String::from("soup");
//     let view = &lunch;
//     eat(lunch);
//     println!("{view}");
pub const PIECE_8: &str = "?";
