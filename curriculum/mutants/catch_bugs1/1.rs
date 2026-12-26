// Children pay from their 11th birthday

/// Price of a museum ticket in cents. Children under 12 are free, and from 65
/// on people pay half.
pub fn ticket_price(age: u32) -> u32 {
    match age {
        0..11 => 0,
        11..65 => 1200,
        _ => 600,
    }
}
