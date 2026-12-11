impl Solution {
    pub fn minimum_average_difference(nums: Vec<i32>) -> i32 {
        let (mut prefix, mut suffix, mut min, mut ans) = (0, 0, i64::MAX, 0);

        for &num in &nums {
            suffix += num as i64;
        }

        for i in 0..nums.len() {
            prefix += nums[i] as i64;
            suffix -= nums[i] as i64;

            let d = (prefix / (i + 1) as i64 - suffix / (nums.len() - i - 1).max(1) as i64).abs();
            if d < min {
                min = d;
                ans = i as i32
            }
        }

        ans
    }
}
