impl Solution {
    pub fn summary_ranges(nums: Vec<i32>) -> Vec<String> {
        let mut i = 0;
        let n = nums.len();
        let mut ans = Vec::new();
        while i < n {
            let start = nums[i];
            while i+1 < n && nums[i]+1 == nums[i+1] {
                i+=1;
            }
            let end = nums[i];
            if start == end {
                ans.push(start.to_string());
            } else {
                ans.push(format!("{}->{}", start, end));
            }

            i+=1;
        }
        ans
    }
}