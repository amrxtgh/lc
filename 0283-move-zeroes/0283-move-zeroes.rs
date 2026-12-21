impl Solution {
    pub fn move_zeroes(nums: &mut Vec<i32>) {
        let mut n = nums.len();
        let mut j = 0;
        for i in 0..n {
            if nums[i] != 0 {
                nums[j] = nums[i];
                j+=1;
            }
        }
        for i in j..n {
            nums[i] = 0;
        }
    }
}