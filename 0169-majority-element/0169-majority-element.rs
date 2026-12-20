use std::collections::HashMap;
impl Solution {
    pub fn majority_element(nums: Vec<i32>) -> i32 {
        let mut cur_majority = nums[0];
        let mut current_count = 0;
        for elem in nums {
            if elem != cur_majority {
                current_count -= 1;
                if current_count == 0 {
                    current_count = 1;
                    cur_majority = elem;
                }
            } else {
                current_count += 1;
            }
        }
        cur_majority
    }
}