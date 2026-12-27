// fizzbuzz_plus: FizzBuzz with a twist (one possible solution)

fn main() {
    let mut plain_numbers = 0;

    for n in 85..=105 {
        // Each word is decided on its own, and the mixes appear by themselves.
        // A fourth word needs one more `if`, not eight more cases.
        let mut has_word = false;
        if n % 3 == 0 {
            print!("Fizz");
            has_word = true;
        }
        if n % 5 == 0 {
            print!("Buzz");
            has_word = true;
        }
        if n % 7 == 0 {
            print!("Bazz");
            has_word = true;
        }

        if !has_word {
            print!("{n}");
            plain_numbers += 1;
        }
        println!(); // ends the line, whatever is on it
    }

    println!("Plain numbers: {plain_numbers}");
}
