// let_else: When only one case matters
//
// A `match` with one interesting arm is a lot to read. Rust has shorter forms:
//
//     if let Some(name) = nickname {      // do something in one case
//         println!("Hi {name}");
//     }
//
//     if let Some(n) = age && n >= 18 {   // with one more condition
//         println!("adult");
//     }
//
//     let Some(n) = age else {            // go on only in one case
//         return 0;                       // must leave the function (or loop)
//     };
//     n * 2                               // n is available from here on
//
//     matches!(age, Some(18..))           // just true or false
//
// `let ... else` keeps the normal way through a function on the left side,
// without one more level of `{ }` for each check.
//
// YOUR TASK: write the three functions. Try a different form in each.
//
// Check it:  cargo run -- check let_else
// Stuck?     cargo run -- hint let_else

#[derive(Debug)]
pub enum Door {
    Open,
    Closed,
    Locked { pin: u32 },
}

/// True if you can go through or open the door without a pin.
pub fn is_passable(door: &Door) -> bool {
    // TODO
    todo!("look at {door:?}")
}

/// Opens a locked door if the pin is right. Every other door stays as it is.
pub fn unlock(door: Door, entered: u32) -> Door {
    // TODO: this changes nothing.
    let _ = entered;
    door
}

/// Reads a line such as "front door=1234" into the name and the pin. Returns
/// None if the `=` is missing, the name is empty, or the pin is not a number.
///
/// `line.split_once('=')` is an `Option<(&str, &str)>`, and
/// `text.parse::<u32>()` is `Ok(number)` or `Err(...)`.
pub fn parse_door(line: &str) -> Option<(&str, u32)> {
    // TODO
    todo!("take {line:?} apart")
}
