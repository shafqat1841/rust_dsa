// leaf_similar_trees_872

#![allow(dead_code)]
#![allow(unused)]

// Input: root1 = [3,5,1,6,2,9,8,null,null,7,4], root2 = [3,5,1,6,7,4,2,null,null,null,null,null,null,9,8]
// Output: true
fn sol1(root1: Option<Rc<RefCell<TreeNode>>>, root2: Option<Rc<RefCell<TreeNode>>>) -> bool {
    false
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
    pub fn leaf_similar(root1: Option<Rc<RefCell<TreeNode>>>, root2: Option<Rc<RefCell<TreeNode>>>) -> bool {
        sol1(root1, root2)
    }
}


// Input: root1 = [3,5,1,6,2,9,8,null,null,7,4], root2 = [3,5,1,6,7,4,2,null,null,null,null,null,null,9,8]
// Output: true

// root1 = [3,5,1,6,2,9,8,null,null,7,4]
//            3
//     5      |  1  
//  6  |  2   |   9  |  8
// n|n | 7|4
fn get_input1() -> Option<Rc<RefCell<TreeNode>>> {

    let mut be11 = TreeNode::new(4);
    let mut be10 = TreeNode::new(7);
    let mut be9 = None;
    let mut be8 = None;
    let mut be7 = TreeNode::new(8);
    let mut be6 = TreeNode::new(9);
    let mut be5 = TreeNode::new(2);
    let mut be4 = TreeNode::new(6);
    let mut be3 = TreeNode::new(1);
    let mut be2 = TreeNode::new(5);
    let mut be1 = TreeNode::new(3);
    
    be5.left = Some(Rc::new(RefCell::new(be10)));
    be5.right = Some(Rc::new(RefCell::new(be11)));
    be4.right = be9;
    be4.left = be8;
    be3.right = Some(Rc::new(RefCell::new(be7)));
    be3.left = Some(Rc::new(RefCell::new(be6)));
    be2.right = Some(Rc::new(RefCell::new(be5)));
    be2.left = Some(Rc::new(RefCell::new(be4)));
    be1.right = Some(Rc::new(RefCell::new(be3)));
    be1.left = Some(Rc::new(RefCell::new(be2)));
    
    let mut root = Some(Rc::new(RefCell::new(be1)));

    root
}

// root2 = [3,5,1,6,7,4,2,null,null,null,null,null,null,9,8]
// root2 = [3,
//          5,1,
//          6,7,4,2,
//          null,null,null,null,null,null,9,8]
//            3
//     5      |  1  
//  6  |  7   |   4  |  2
// n|n | n|n  |  n|n | 9|8
fn get_input2() -> Option<Rc<RefCell<TreeNode>>> {

    let mut be15 = TreeNode::new(8);
    let mut be14 = TreeNode::new(9);
    let mut be13 = None;
    let mut be12 = None;
    let mut be11 = None;
    let mut be10 = None;
    let mut be9 = None;
    let mut be8 = None;
    let mut be7 = TreeNode::new(2);
    let mut be6 = TreeNode::new(4);
    let mut be5 = TreeNode::new(7);
    let mut be4 = TreeNode::new(6);
    let mut be3 = TreeNode::new(1);
    let mut be2 = TreeNode::new(5);
    let mut be1 = TreeNode::new(3);
    
    be7.right = Some(Rc::new(RefCell::new(be15)));
    be7.left = Some(Rc::new(RefCell::new(be14)));
    be6.right = be13;
    be6.left = be12;
    be5.right = be11;
    be5.left = be10;
    be4.right = be9;
    be4.left = be8;
    be3.right = Some(Rc::new(RefCell::new(be7)));
    be3.left = Some(Rc::new(RefCell::new(be6)));
    be2.right = Some(Rc::new(RefCell::new(be5)));
    be2.left = Some(Rc::new(RefCell::new(be4)));
    be1.right = Some(Rc::new(RefCell::new(be3)));
    be1.left = Some(Rc::new(RefCell::new(be2)));
    
    Some(Rc::new(RefCell::new(be1)))

}

fn get_input() -> (Option<Rc<RefCell<TreeNode>>>,Option<Rc<RefCell<TreeNode>>>) {

    let input1 = get_input1();
    let input2 = get_input2();

    (input1,input2)

}

fn get_output() -> bool {
    true
}

#[cfg(test)]
mod leaf_similar_trees_872_tests {
    use super::*;


    #[test]
    fn main() {

// Input: root1 = [3,5,1,6,2,9,8,null,null,7,4], root2 = [3,5,1,6,7,4,2,null,null,null,null,null,null,9,8]
// Output: true
        
        let input = get_input();        
        let output = get_output();        
        let res = Solution::leaf_similar(input.0, input.1);
        assert_eq!(output, res);
    }

}
