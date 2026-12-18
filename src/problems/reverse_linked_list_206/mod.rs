// reverse_linked_list_206

#![allow(dead_code)]
#![allow(unused)]

// Definition for singly-linked list.
#[derive(PartialEq, Eq, Clone, Debug)]
pub struct ListNode {
  pub val: i32,
  pub next: Option<Box<ListNode>>
}

impl ListNode {
  #[inline]
  fn new(val: i32) -> Self {
    ListNode {
      next: None,
      val
    }
  }
}


fn sol1(mut head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    None
}
// total time = n
// total space = 1


struct Solution;

impl Solution {
    pub fn reverse_list(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        sol1(head)
    }
}


fn get_input() -> Option<Box<ListNode>> {
    let mut ln1 = ListNode::new(1);
    let mut ln2 = ListNode::new(2);
    let mut ln3 = ListNode::new(3);
    let mut ln4 = ListNode::new(4);
    let mut ln5 = ListNode::new(5);
    
    ln4.next = Some(Box::new(ln5));
    ln3.next = Some(Box::new(ln4));
    ln2.next = Some(Box::new(ln3));
    ln1.next = Some(Box::new(ln2));
    
    Some(Box::new(ln1))
}


// Input: head = [1,2,3,4,5]
// Output: [5,4,3,2,1]
fn get_output() -> Option<Box<ListNode>> {
    let mut ln1 = ListNode::new(5);
    let mut ln2 = ListNode::new(4);
    let mut ln3 = ListNode::new(3);    
    let mut ln4 = ListNode::new(2);
    let mut ln5 = ListNode::new(1);
    
    ln4.next = Some(Box::new(ln5));
    ln3.next = Some(Box::new(ln4));
    ln2.next = Some(Box::new(ln3));
    ln1.next = Some(Box::new(ln2));

    Some(Box::new(ln1))
}

#[cfg(test)]
mod reverse_linked_list_206_tests {
    use super::*;


    #[test]
    fn main() {

    // Input: head = [1,2,3,4,5]
    // Output: [5,4,3,2,1]
        
        let input = get_input();        
        let output = get_output();        
        let res = Solution::reverse_list(input);
        assert_eq!(output, res);

    }

}
