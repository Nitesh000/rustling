// async_fns: Promises are not tea (one possible solution)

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
    let tea = make_tea("green").await;
    println!("Tea is ready: {tea}");
    // Without `.await` this compiles, with only a warning. Take that warning
    // seriously: the bill would never be saved.
    save_bill(350).await;
    println!("Goodbye!");
}
