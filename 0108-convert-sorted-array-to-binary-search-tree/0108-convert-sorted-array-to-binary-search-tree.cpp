/**
 * Definition for a binary tree node.
 * struct TreeNode {
 *     int val;
 *     TreeNode *left;
 *     TreeNode *right;
 *     TreeNode() : val(0), left(nullptr), right(nullptr) {}
 *     TreeNode(int x) : val(x), left(nullptr), right(nullptr) {}
 *     TreeNode(int x, TreeNode *left, TreeNode *right) : val(x), left(left), right(right) {}
 * };
 */
class Solution {
public:
    TreeNode* sortedArrayToBST(vector<int>& nums) {
        if (nums.empty()) {
            return nullptr;
        }
 
        int middle = nums.size()/2;

        TreeNode* node = new TreeNode(nums[middle]);

        vector<int> leftnums(nums.begin(), nums.begin()+middle);
        vector<int> rightnums(nums.begin()+middle+1, nums.end());

        node->left = sortedArrayToBST(leftnums);
        node->right = sortedArrayToBST(rightnums);
        return node;
    }
};