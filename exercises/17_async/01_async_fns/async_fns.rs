// async_fns: Promises are not tea
//
// An `async fn` can pause while it waits, and let others work meanwhile. Calling
// it does NOT run it. The call returns a future: a value that describes the work.
// The work happens when you `.await` the future:
//
//     let future = boil_water();     // nothing has happened yet
//     let water = future.await;      // now it runs, and we get the result
//
// `.await` is only allowed inside `async` code. `#[tokio::main]` starts the
// runtime that drives it all. This program should print:
//
//     The water is boiling
//     Tea is ready: green tea
//     Bill saved: 350 cents
//     Goodbye!
//
// YOUR TASK: make it compile, then compare the output line by line. Read the
// warnings of the compiler, too.
//
// Check it:  cargo run -- check async_fns
// Stuck?     cargo run -- hint async_fns

use std::time::Duration;

use tokio::time::sleep;

async fn boil_water() {
    sleep(Duration::from_millis(20)).await;
    println!("The water is boiling");
}

async fn make_tea(kind: &str) -> String {
    boil_water().await;
    format!("{kind} tea")
}

async fn save_bill(cents: u32) {
    sleep(Duration::from_millis(10)).await;
    println!("Bill saved: {cents} cents");
}

#[tokio::main]
async fn main() {
    let tea = make_tea("green");
    println!("Tea is ready: {tea}");
    save_bill(350);
    println!("Goodbye!");
}
