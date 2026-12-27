// loop_labels: Loops inside loops (one possible solution)

fn main() {
    'search: for a in 1..=9 {
        for b in 1..=9 {
            if a * b == 24 {
                println!("{a} * {b} = 24");
                // A plain `break` would go on with the next `a`, and find
                // 4 * 6, 6 * 4 and 8 * 3 as well.
                break 'search;
            }
        }
    }

    'numbers: for number in 2..=12 {
        for divisor in 2..number {
            if number % divisor == 0 {
                // Not a prime. Go to the next number and skip the `println!`.
                continue 'numbers;
            }
        }
        println!("Prime: {number}");
    }
}
