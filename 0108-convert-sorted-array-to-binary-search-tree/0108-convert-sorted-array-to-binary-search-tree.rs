// Definition for a binary tree node.
// #[derive(Debug, PartialEq, Eq)]
// pub struct TreeNode {
//   pub val: i32,
//   pub left: Option<Rc<RefCell<TreeNode>>>,
//   pub right: Option<Rc<RefCell<TreeNode>>>,
// }
// 
// impl TreeNode {
//   #[inline]
//   pub fn new(val: i32) -> Self {
//     TreeNode {
//       val,
//       left: None,
//       right: None
//     }
//   }
// }
use std::rc::Rc;
use std::cell::RefCell;
impl Solution {
    pub fn sorted_array_to_bst(nums: Vec<i32>) -> Option<Rc<RefCell<TreeNode>>> {
        if nums.is_empty() {
            return None
        }

        let middle = nums.len()/2;
        let mut root = TreeNode::new(nums[middle]);

        root.left = Self::sorted_array_to_bst((nums[0..middle].to_vec()));
        root.right = Self::sorted_array_to_bst(nums[middle+1..nums.len()].to_vec());
        Some(Rc::new(RefCell::new(root)))
        
    }
}