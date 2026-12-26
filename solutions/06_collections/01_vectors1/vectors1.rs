// vectors1: Growing lists (one possible solution)

/// Returns the even numbers of `nums`, in order.
pub fn evens(nums: &[i32]) -> Vec<i32> {
    let mut out = Vec::new();
    for &n in nums {
        if n % 2 == 0 {
            out.push(n);
        }
    }
    out
}

/// Returns the last `n` elements, or everything if there are fewer.
pub fn last_n(nums: &[i32], n: usize) -> &[i32] {
    // `nums.len() - n` would panic for a large n. This stops at zero.
    &nums[nums.len().saturating_sub(n)..]
}
