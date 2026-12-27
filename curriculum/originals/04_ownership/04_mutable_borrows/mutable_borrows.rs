// mutable_borrows: Many readers or one writer
//
// `&` lets a function look. `&mut` also lets it change the value, which stays
// with its owner:
//
//     fn add_dot(text: &mut String) { text.push('.'); }
//
//     let mut line = String::from("Done");
//     add_dot(&mut line);                       // line is "Done." now
//
// With a reference to a number, `*` means "the value it points to":
//
//     fn double(n: &mut u32) { *n = *n * 2; }
//
// And there is one rule: while somebody can change a value, nobody else can look
// at it. Many readers, or one writer, but never both. A borrow ends after the
// last line that uses it. This rule prevents a whole family of bugs, like
// reading a text while it is being moved to a bigger place in memory.
//
// YOUR TASK: repair the program without `.clone()`. It should print
//
//     Before: milk
//     After: milk, bread, eggs
//     Things on the list: 3
//
// Check it:  cargo run -- check mutable_borrows
// Stuck?     cargo run -- hint mutable_borrows

fn main() {
    let mut list = String::from("milk");
    let mut count = 1;

    let before = &list;
    add_item(&mut list, &mut count, "bread");
    add_item(&list, &mut count, "eggs");
    println!("Before: {before}");
    println!("After: {list}");

    println!("Things on the list: {count}");
}

fn add_item(list: &String, count: &mut u32, item: &str) {
    list.push_str(", ");
    list.push_str(item);
    count += 1;
}
