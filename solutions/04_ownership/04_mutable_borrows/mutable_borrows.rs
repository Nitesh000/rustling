// mutable_borrows: Many readers or one writer (one possible solution)

fn main() {
    let mut list = String::from("milk");
    let mut count = 1;

    // `before` is a view of the list, not a copy of it. So it must be used before
    // the list changes. After this `println!`, the borrow is over.
    let before = &list;
    println!("Before: {before}");

    add_item(&mut list, &mut count, "bread");
    add_item(&mut list, &mut count, "eggs");
    println!("After: {list}");

    println!("Things on the list: {count}");
}

fn add_item(list: &mut String, count: &mut u32, item: &str) {
    // A method call finds the String behind the reference by itself...
    list.push_str(", ");
    list.push_str(item);
    // ...but for the number we have to say that we mean the value.
    *count += 1;
}
