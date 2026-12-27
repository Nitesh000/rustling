// ranges: From here to there (one possible solution)

fn main() {
    let mut sum = 0;
    for n in 1..=10 {
        sum += n;
    }
    println!("1 + 2 + ... + 10 = {sum}");

    print!("Floors:");
    // `5..1` is empty. Describe the range upwards, then turn it around.
    for floor in (1..=5).rev() {
        print!(" {floor}");
    }
    println!();

    print!("Bus at minute:");
    for minute in (0..=60).step_by(15) {
        print!(" {minute}");
    }
    println!();
}
