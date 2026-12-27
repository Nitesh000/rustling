// loops: Again and again (one possible solution)

fn main() {
    let mut seconds = 3;
    while seconds > 0 {
        println!("{seconds}...");
        seconds -= 1; // forget this line, and the loop never ends
    }
    println!("Lift-off! The clock shows {seconds}.");

    let parcels = [4, 9, 2];
    let mut weight = 0;
    for parcel in parcels {
        weight += parcel;
    }
    println!("All parcels together weigh {weight} kg.");

    let mut people = 1;
    let mut hours = 0;
    let hours = loop {
        people *= 2;
        hours += 1;
        if people > 1000 {
            break hours; // becomes the value of the whole `loop`
        }
    };
    println!("After {hours} hours, more than 1000 people know the secret.");
}
