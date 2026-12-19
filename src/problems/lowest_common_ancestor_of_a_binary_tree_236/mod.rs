// lowest_common_ancestor_of_a_binary_tree_236

#![allow(dead_code)]
#![allow(unused)]

// Input: root = [3,5,1,6,2,0,8,null,null,7,4], p = 5, q = 1
// Output: 3
fn sol1(
    root: Option<Rc<RefCell<TreeNode>>>, 
    p: Option<Rc<RefCell<TreeNode>>>, 
    q: Option<Rc<RefCell<TreeNode>>>
) -> Option<Rc<RefCell<TreeNode>>> {
    None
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
    pub fn lowest_common_ancestor(
        root: Option<Rc<RefCell<TreeNode>>>, 
        p: Option<Rc<RefCell<TreeNode>>>, 
        q: Option<Rc<RefCell<TreeNode>>>
    ) -> Option<Rc<RefCell<TreeNode>>> {
        sol1(root,p,q)
    }
}

// 3,
// 5,1,
// 6,2,0,8,
// null,null,7,4

// Input: root = [3,5,1,6,2,0,8,null,null,7,4], p = 5, q = 1
// Output: 3
fn get_input() -> (Option<Rc<RefCell<TreeNode>>>, 
        Option<Rc<RefCell<TreeNode>>>, 
        Option<Rc<RefCell<TreeNode>>>) {
    let mut be1 = Rc::new(RefCell::new(TreeNode::new(3)));
    let mut be2 = Rc::new(RefCell::new(TreeNode::new(5)));     // be1 left
    let mut be3 = Rc::new(RefCell::new(TreeNode::new(1)));     // be1 right
    let mut be4 = Rc::new(RefCell::new(TreeNode::new(6)));     // be2 left
    let mut be5 = Rc::new(RefCell::new(TreeNode::new(2)));     // be2 right
    let mut be6 = Rc::new(RefCell::new(TreeNode::new(0)));     // be3 left
    let mut be7 = Rc::new(RefCell::new(TreeNode::new(8)));     // be3 right
    let mut be8 = None;                 // be4 left
    let mut be9 = None;                 // be4 right
    let mut be10 = Rc::new(RefCell::new(TreeNode::new(7)));    // be5 left
    let mut be11 = Rc::new(RefCell::new(TreeNode::new(4)));    // be5 right

    be5.borrow_mut().right = Some(be11);
    be5.borrow_mut().left = Some(be10);

    be4.borrow_mut().right = be9;
    be4.borrow_mut().left = be8;

    be3.borrow_mut().right = Some(be7);
    be3.borrow_mut().left = Some(be6);

    be2.borrow_mut().right = Some(be5);
    be2.borrow_mut().left = Some(be4);
    
    be1.borrow_mut().right = Some(be3.clone());
    be1.borrow_mut().left = Some(be2);
    
    let root = Some(be1.clone());

    let be3_clone = Some(Rc::clone(&be3));

    let be1_clone = Some(Rc::clone(&be1));
    (root, be3_clone, be1_clone)
}


// Input: root = [3,5,1,6,2,0,8,null,null,7,4], p = 5, q = 1
// Output: 3
fn get_output() -> Option<Rc<RefCell<TreeNode>>> {
     let mut be1 = Rc::new(RefCell::new(TreeNode::new(3)));
    let mut be2 = Rc::new(RefCell::new(TreeNode::new(5)));     // be1 left
    let mut be3 = Rc::new(RefCell::new(TreeNode::new(1)));     // be1 right
    let mut be4 = Rc::new(RefCell::new(TreeNode::new(6)));     // be2 left
    let mut be5 = Rc::new(RefCell::new(TreeNode::new(2)));     // be2 right
    let mut be6 = Rc::new(RefCell::new(TreeNode::new(0)));     // be3 left
    let mut be7 = Rc::new(RefCell::new(TreeNode::new(8)));     // be3 right
    let mut be8 = None;                 // be4 left
    let mut be9 = None;                 // be4 right
    let mut be10 = Rc::new(RefCell::new(TreeNode::new(7)));    // be5 left
    let mut be11 = Rc::new(RefCell::new(TreeNode::new(4)));    // be5 right

    be5.borrow_mut().right = Some(be11);
    be5.borrow_mut().left = Some(be10);

    be4.borrow_mut().right = be9;
    be4.borrow_mut().left = be8;

    be3.borrow_mut().right = Some(be7);
    be3.borrow_mut().left = Some(be6);

    be2.borrow_mut().right = Some(be5);
    be2.borrow_mut().left = Some(be4);
    
    be1.borrow_mut().right = Some(be3);
    be1.borrow_mut().left = Some(be2);
    
    let root = Some(be1);

    root
}

#[cfg(test)]
mod lowest_common_ancestor_of_a_binary_tree_236_tests {
    use super::*;


    #[test]
    fn main() {

// Input: root = [3,5,1,6,2,0,8,null,null,7,4], p = 5, q = 1
// Output: 3
        let input = get_input();        
        let output = get_output();        
        let res = Solution::lowest_common_ancestor(input.0, input.1, input.2);
        assert_eq!(output, res);
    }

}
