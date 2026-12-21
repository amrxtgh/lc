impl Solution {
    pub fn missing_number(nums: Vec<i32>) -> i32 {
        let mut sum1: i32 =nums.iter().sum();
        let mut sum2=0;
        for i in 0..=nums.len() {
            sum2 += i as i32;
    }
        sum2-sum1
    }
}