impl Solution {
    pub fn get_row(row_index: i32) -> Vec<i32> {
        let j = row_index as usize;
        let mut ans = vec![1; j+1];
        for i in 1..=j {
            for j in (1..i).rev() {
                ans[j] += ans[j-1];
            }
        }
        ans
    }
}