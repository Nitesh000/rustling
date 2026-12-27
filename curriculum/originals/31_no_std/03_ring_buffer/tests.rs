// ring_buffer: The last few bytes
//
// A serial port delivers bytes faster than the program reads them. The usual
// answer is a ring: an array of fixed size and two numbers. When the end of the
// array is reached, writing goes on at its beginning. No heap, no copying.
//
//     push 1 2 3 4 into a ring with 3 places:
//
//     [4, 2, 3]       the 4 took the place of the 1
//         ^ start     the oldest byte is now the 2
//
// Rings are famous for bugs that need special moments: exactly full, exactly
// empty, once around the end. A crate for a chip can be tested on your PC,
// because only the library is `no_std`, and not its tests.
//
// YOUR TASK: ring_buffer.rs is correct. We also have versions of it with a bug
// in each. Write tests that pass on the correct code and fail on every bug.
//
// Check it:  cargo run -- check ring_buffer
// Stuck?     cargo run -- hint ring_buffer

use ring_buffer::Ring;

#[test]
fn first_in_first_out() {
    let mut ring = Ring::<4>::new();
    ring.push(1);
    ring.push(2);
    assert_eq!(ring.pop(), Some(1));
    assert_eq!(ring.pop(), Some(2));
}

// TODO: more tests. `ring.iter().collect::<Vec<_>>()` shows the content.
