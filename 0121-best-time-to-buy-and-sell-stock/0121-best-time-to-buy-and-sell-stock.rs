impl Solution {
    pub fn max_profit(prices: Vec<i32>) -> i32 {
        let mut min: i32 = i32::MAX;
        let mut max: i32 = 0;
        for price in prices {
            if price < min {
                min = price;
            } else if price - min > max {
                max = price - min;
            }
        }
        max
    }
}