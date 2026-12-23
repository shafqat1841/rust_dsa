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

// Input: head = [4,2,2,3]
// Output: 7

// n = 4
// i = n-1-i
// 0 = 3
// 1 = 2
// 2 = 1
// 3 = 0

fn sol1(mut head: Option<Box<ListNode>>) -> i32 {
    let mut rest = head.next.take();
    let mut first = head;
    let mut last = None;

    let mut max_sum = 0;

    let mut node = &mut rest.as_mut();

    while let Some(v1) = node {
        match v1.next.as_mut() {
            Some(v1_next) => {
                node = &mut Some(v1_next);
            },
            None => {
                last = Some(v1.take());

                let sum = first.val + last.val;

                
                head = rest.take();
                rest = head.next.take();
                first = head;
                last = None;
                
                if sum > max_sum {
                    max_sum = sum;
                }

                node = &mut rest.as_mut();
            }
        }
    };

    max_sum
}
// total time = 
// total space = 


struct Solution;

impl Solution {
    pub fn pair_sum(head: Option<Box<ListNode>>) -> i32 {
        sol1(head)
    }
}


fn get_input() -> Option<Box<ListNode>> {
    let mut ln1 = ListNode::new(3);
    let mut ln2 = ListNode::new(2);
    let mut ln3 = ListNode::new(2);
    let mut ln4 = ListNode::new(4);
    
    ln3.next = Some(Box::new(ln4));
    ln2.next = Some(Box::new(ln3));
    ln1.next = Some(Box::new(ln2));
    
    Some(Box::new(ln1))
}

fn get_output() -> i32 {
    7
}

#[cfg(test)]
mod maximum_twin_sum_of_a_linked_list_2130_tests {
    use super::*;


    #[test]
    fn main() {

// Input: head = [4,2,2,3]
// Output: 7
        
        let input = get_input();        
        let output = get_output();        
        let res = Solution::pair_sum(input);
        assert_eq!(output, res);

    }

}
