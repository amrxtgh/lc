use std::collections::HashMap;
impl Solution {
    pub fn majority_element(nums: Vec<i32>) -> i32 {
        let mut count = HashMap::new();
        let n = nums.len();
        for num in nums {
            let c = count.entry(num).or_insert(0);
            *c += 1;
            if *c > n/2 {
                return num
            }
        }
        -1
    }
}