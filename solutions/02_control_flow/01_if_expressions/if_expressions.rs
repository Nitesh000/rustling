// if_expressions: Decisions (one possible solution)

fn main() {
    let messages = 3;
    if messages > 0 {
        println!("You have {messages} new messages.");
    }

    let battery = 15;
    // A semicolon after "low" would throw the text away, and the block would
    // have no value to give to `status`.
    let status = if battery < 20 { "low" } else { "good" };
    println!("Battery: {status}");

    // "None left" is a number too: 0. Now both blocks give a number.
    let minutes_left = if battery > 0 { battery * 2 } else { 0 };
    println!("Minutes left: {minutes_left}");
}
