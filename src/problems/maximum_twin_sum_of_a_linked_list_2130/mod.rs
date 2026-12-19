// maximum_twin_sum_of_a_linked_list_2130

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

// Input: head = [5,4,2,1]
// Output: 6
fn sol1(mut head: Option<Box<ListNode>>) -> i32 {
    0
}
// total time = n
// total space = 1


struct Solution;

impl Solution {
    pub fn pair_sum(head: Option<Box<ListNode>>) -> i32 {
        sol1(head)
    }
}


fn get_input() -> Option<Box<ListNode>> {
    let mut ln1 = ListNode::new(5);
    let mut ln2 = ListNode::new(4);
    let mut ln3 = ListNode::new(2);
    let mut ln4 = ListNode::new(1);
    
    ln3.next = Some(Box::new(ln4));
    ln2.next = Some(Box::new(ln3));
    ln1.next = Some(Box::new(ln2));
    
    Some(Box::new(ln1))
}

fn get_output() -> i32 {
    6
}

#[cfg(test)]
mod maximum_twin_sum_of_a_linked_list_2130_tests {
    use super::*;


    #[test]
    fn main() {

    // Input: head = [5,4,2,1]
    // Output: 6
        
        let input = get_input();        
        let output = get_output();        
        let res = Solution::pair_sum(input);
        assert_eq!(output, res);

    }

}
