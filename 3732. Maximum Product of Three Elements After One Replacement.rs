impl Solution {
    pub fn max_product(nums: Vec<i32>) -> i64 {
        let (mut current, mut previous) = (i64::MIN, i64::MIN);

        for num in nums.iter().map(|num| num.abs() as i64) {
            if num >= current {
                previous = current;
                current = num;
            } else if num > previous {
                previous = num;
            }
        }

        current * previous * 100000
    }
}
