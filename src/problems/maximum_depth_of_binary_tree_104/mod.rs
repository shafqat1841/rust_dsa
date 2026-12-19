// maximum_depth_of_binary_tree_104

#![allow(dead_code)]
#![allow(unused)]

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

// Input: root = [3,9,20,null,null,15,7]
// Output: 3
fn sol1(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
    0
}
// total time = n
// total space = 1

use std::rc::Rc;
use std::cell::RefCell;
struct Solution;

impl Solution {
    pub fn max_depth(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        sol1(root)
    }
}

// 3,
// 9,20,
// null,null,15,7

// Input: root = [3,9,20,null,null,15,7]
// Output: 3
fn get_input() -> Option<Rc<RefCell<TreeNode>>> {

    let mut be7 = TreeNode::new(7);
    let mut be6 = TreeNode::new(15);
    let mut be5 = None;
    let mut be4 = None;
    let mut be3 = TreeNode::new(20);
    let mut be2 = TreeNode::new(9);
    let mut be1 = TreeNode::new(3);
    
    be3.right = Some(Rc::new(RefCell::new(be7)));
    be3.left = Some(Rc::new(RefCell::new(be6)));
    be2.right = be5;
    be2.left = be4;
    be1.right = Some(Rc::new(RefCell::new(be3)));
    be1.left = Some(Rc::new(RefCell::new(be2)));


    
    Some(Rc::new(RefCell::new(be1)))
}


// Input: root = [3,9,20,null,null,15,7]
// Output: 3
fn get_output() -> i32{
    3
}

#[cfg(test)]
mod maximum_depth_of_binary_tree_104_tests {
    use super::*;


    #[test]
    fn main() {

    // Input: root = [3,9,20,null,null,15,7]
    // Output: 3
        
        let input = get_input();        
        let output = get_output();        
        let res = Solution::max_depth(input);
        assert_eq!(output, res);

    }

}
