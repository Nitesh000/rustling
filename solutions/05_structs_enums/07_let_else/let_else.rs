// let_else: When only one case matters (one possible solution)

#[derive(Debug)]
pub enum Door {
    Open,
    Closed,
    Locked { pin: u32 },
}

/// True if you can go through or open the door without a pin.
pub fn is_passable(door: &Door) -> bool {
    matches!(door, Door::Open | Door::Closed)
}

/// Opens a locked door if the pin is right. Every other door stays as it is.
pub fn unlock(door: Door, entered: u32) -> Door {
    if let Door::Locked { pin } = door
        && pin == entered
    {
        return Door::Open;
    }
    door
}

/// Reads a line such as "front door=1234" into the name and the pin. Returns
/// None if the `=` is missing, the name is empty, or the pin is not a number.
///
/// `line.split_once('=')` is an `Option<(&str, &str)>`, and
/// `text.parse::<u32>()` is `Ok(number)` or `Err(...)`.
pub fn parse_door(line: &str) -> Option<(&str, u32)> {
    let Some((name, pin)) = line.split_once('=') else {
        return None;
    };
    // The pattern works for Result too.
    let Ok(pin) = pin.parse::<u32>() else {
        return None;
    };
    if name.is_empty() {
        return None;
    }
    Some((name, pin))
}
