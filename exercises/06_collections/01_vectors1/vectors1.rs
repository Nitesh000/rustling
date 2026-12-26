// vectors1: Growing lists
//
// A `Vec` is a list that can grow. A slice `&[T]` is a view into a list that
// somebody else owns:
//
//     let mut nums = vec![1, 2, 3];
//     nums.push(4);
//     nums[0]        // 1
//     &nums[1..3]    // [2, 3]
//     nums.len()     // 4
//
// YOUR TASK: write the two functions.
//
// Check it:  cargo run -- check vectors1
// Stuck?     cargo run -- hint vectors1

/// Returns the even numbers of `nums`, in order.
pub fn evens(nums: &[i32]) -> Vec<i32> {
    // TODO
    todo!("collect the even numbers of {nums:?}")
}

/// Returns the last `n` elements, or everything if there are fewer.
pub fn last_n(nums: &[i32], n: usize) -> &[i32] {
    // TODO: this returns everything.
    let _ = n;
    nums
}
