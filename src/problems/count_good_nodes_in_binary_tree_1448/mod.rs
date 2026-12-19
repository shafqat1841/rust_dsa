// count_good_nodes_in_binary_tree_1448

#![allow(dead_code)]
#![allow(unused)]

// Input: root = [3,1,4,3,null,1,5]
// Output: 4
fn sol1(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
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
    pub fn good_nodes(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        sol1(root)
    }
}

// Input: root = [3,1,4,3,null,1,5]
// 3,
// 1,4,
// 3,null,1,5
// Output: 4
fn get_input() -> Option<Rc<RefCell<TreeNode>>> {
    let mut be7 = TreeNode::new(5); // be3 right
    let mut be6 = TreeNode::new(1); // be3 left
    let mut be5 = None;             // be2 right
    let mut be4 = TreeNode::new(3); // be2 left
    let mut be3 = TreeNode::new(4); // be1 right
    let mut be2 = TreeNode::new(1); // be1 left
    let mut be1 = TreeNode::new(3);
    
    be3.right = Some(Rc::new(RefCell::new(be7)));
    be3.left = Some(Rc::new(RefCell::new(be6)));
    be2.right = be5;
    be2.left = Some(Rc::new(RefCell::new(be4)));
    be1.right = Some(Rc::new(RefCell::new(be3)));
    be1.left = Some(Rc::new(RefCell::new(be2)));
    
    Some(Rc::new(RefCell::new(be1)))
}

fn get_output() -> i32 {
    4
}

#[cfg(test)]
mod count_good_nodes_in_binary_tree_1448_tests {
    use super::*;


    #[test]
    fn main() {

// Input: root = [3,1,4,3,null,1,5]
// Output: 4
        
        let input = get_input();        
        let output = get_output();        
        let res = Solution::good_nodes(input);
        assert_eq!(output, res);
    }

}
