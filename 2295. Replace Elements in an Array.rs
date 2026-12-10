impl Solution {
    pub fn array_change(mut nums: Vec<i32>, operations: Vec<Vec<i32>>) -> Vec<i32> {
        let mut index = [0; 1000001];

        for (i, num) in nums.iter().enumerate() {
            index[*num as usize] = i;
        }

        for operation in operations {
            let i = index[operation[0] as usize];

            nums[i] = operation[1];
            index[operation[1] as usize] = i;
        }

        nums
    }
}
