// path_sum_iii_437

#![allow(dead_code)]
#![allow(unused)]

// Input: root = [10,5,-3,3,2,null,11,3,-2,null,1], targetSum = 8
// Output: 3
fn sol1(root: Option<Rc<RefCell<TreeNode>>>, target_sum: i32) -> i32 {
    0
}
// total time = n
// total space = 1

// Definition for a binary tree node.
#[derive(Debug, PartialEq, Eq)]
pub struct TreeNode {
  pub val: i32,
  pub left: Option<Rc<RefCell<TreeNode>>>,
  pub right: Option<Rc<RefCell<TreeNode>>>,
}

impl TreeNode {
  #[inline]
  pub fn new(val: i32) -> Self {
    TreeNode {
      val,
      left: None,
      right: None
    }
  }
}
use std::rc::Rc;
use std::cell::RefCell;
struct Solution;

impl Solution {
    pub fn path_sum(root: Option<Rc<RefCell<TreeNode>>>, target_sum: i32) -> i32 {
        sol1(root, target_sum)
    }
}

// 10,
// 5,-3,
// 3,2,null,11,
// 3,-2,null,1
// Input: root = [10,5,-3,3,2,null,11,3,-2,null,1], targetSum = 8
// Output: 3
fn get_input() -> (Option<Rc<RefCell<TreeNode>>>, i32) {
    let mut be11 = TreeNode::new(1); // be5 right
    let mut be10 = None; // be5 left
    let mut be9 = TreeNode::new(-2); // be4 right

     let mut be8 = TreeNode::new(3); // be4 left
    let mut be7 = TreeNode::new(11); // be3 right
    let mut be6 = None;             // be3 left
    let mut be5 = TreeNode::new(2); // be2 right
    let mut be4 = TreeNode::new(3); // be2 left
    let mut be3 = TreeNode::new(3); // be1 right
    let mut be2 = TreeNode::new(5); // be1 left
    let mut be1 = TreeNode::new(10);
    
    be5.right = Some(Rc::new(RefCell::new(be11)));
    be5.left = be10;
    be4.right = Some(Rc::new(RefCell::new(be9)));
    be4.left = Some(Rc::new(RefCell::new(be8)));
    be3.right = Some(Rc::new(RefCell::new(be7)));
    be3.left = be6;
    be2.right = Some(Rc::new(RefCell::new(be5)));
    be2.left = Some(Rc::new(RefCell::new(be4)));
    be1.right = Some(Rc::new(RefCell::new(be3)));
    be1.left = Some(Rc::new(RefCell::new(be2)));
    
    let root = Some(Rc::new(RefCell::new(be1)));
    
    (root,8)
}


// Input: root = [10,5,-3,3,2,null,11,3,-2,null,1], targetSum = 8
// Output: 3
fn get_output() -> i32 {
    3
}

#[cfg(test)]
mod path_sum_iii_437_tests {
    use super::*;


    #[test]
    fn main() {

// Input: root = [10,5,-3,3,2,null,11,3,-2,null,1], targetSum = 8
// Output: 3
        
        let input = get_input();        
        let output = get_output();        
        let res = Solution::path_sum(input.0, input.1);
        assert_eq!(output, res);
    }

}
