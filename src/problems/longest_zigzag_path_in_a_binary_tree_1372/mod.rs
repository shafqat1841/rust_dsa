// longest_zigzag_path_in_a_binary_tree_1372

#![allow(dead_code)]
#![allow(unused)]

// Input: root = [1,null,1,1,1,null,null,1,1,null,1,null,null,null,1]
// Output: 3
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
    pub fn longest_zig_zag(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        sol1(root)
    }
}

// 1,
// null,1,
// 1,1,null,null,
// 1,1,null,1,
// null,null,null,1

// Input: root = [1,null,1,1,1,null,null,1,1,null,1,null,null,null,1]
// Output: 3
fn get_input() -> Option<Rc<RefCell<TreeNode>>> {
    let mut be1 = TreeNode::new(1);
    let mut be2 = None;             
    let mut be3 = TreeNode::new(1); 
    let mut be4 = TreeNode::new(1); 
    let mut be5 = TreeNode::new(1); 
    let mut be6 = None;             
    let mut be7 = None;             
    let mut be8 = TreeNode::new(1); 
    let mut be9 = TreeNode::new(1); 
    let mut be10 = None;            
    let mut be11 = TreeNode::new(1);
    let mut be12 = None;            
    let mut be13 = None;            
    let mut be14 = None;            
    let mut be15 = TreeNode::new(1);

// 1,
// null,1,
// 1,1,
// null,null,1,1,
// null,1,null,null,
// null,1

    be11.right = Some(Rc::new(RefCell::new(be15)));
    be11.left = be14;
    be9.right = be13;
    be9.left = be12;
    be8.right = Some(Rc::new(RefCell::new(be11)));
    be8.left = be10;
    be5.right = Some(Rc::new(RefCell::new(be9)));
    be5.left = Some(Rc::new(RefCell::new(be8)));
    be4.right = be7;
    be4.left = be6;
    be3.right = Some(Rc::new(RefCell::new(be5)));
    be3.left = Some(Rc::new(RefCell::new(be4)));
    be1.right = Some(Rc::new(RefCell::new(be3)));
    be1.left = be2;
    
    let root = Some(Rc::new(RefCell::new(be1)));

    root
}


// Input: root = [1,null,1,1,1,null,null,1,1,null,1,null,null,null,1]
// Output: 3
fn get_output() -> i32 {
    3
}

#[cfg(test)]
mod longest_zigzag_path_in_a_binary_tree_1372_tests {
    use super::*;


    #[test]
    fn main() {

// Input: root = [1,null,1,1,1,null,null,1,1,null,1,null,null,null,1]
// Output: 3
        
        let input = get_input();        
        let output = get_output();        
        let res = Solution::longest_zig_zag(input);
        assert_eq!(output, res);
    }

}
