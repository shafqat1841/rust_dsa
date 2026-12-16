// odd_even_linked_list_328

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


//    Input:  [1,2,3,4,5]
//    Output: [1,3,5,2,4]

fn sol1(mut head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    
    let mut new_head: Option<Box<ListNode>> = None;
    let mut start: *mut Option<Box<ListNode>> = &raw mut new_head;
    let mut end: *mut Option<Box<ListNode>> = &raw mut new_head;
    let mut index = 1;
    
    while let Some(v) = head  {

        let node = v;
        let mut next = node.next;
        
        if index == 1 {
            
            new_head = Some(node);
            start = &raw mut new_head;
            end = &raw mut new_head;
            head = next;
            
        } else if index % 2 == 0 {

            if let Some(end_v) = unsafe{ &mut *end } {
                end_v.next = Some(node);
                end = &raw mut end_v.next;
            } 
            
        } else {

            if let Some(start_v) = unsafe{ *start } {
                node.next = start_v.next.take();
                start_v.next = Some(node);
                start = &raw mut start_v.next;
            }
            
        }
        
        // head = next;
        index += 1;

    }

    new_head
}

struct Solution;

impl Solution {
    pub fn odd_even_list(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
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


fn get_output() -> Option<Box<ListNode>> {
    let mut ln1 = ListNode::new(1);
    let mut ln2 = ListNode::new(3);    
    let mut ln3 = ListNode::new(5);
    let mut ln4 = ListNode::new(2);
    let mut ln5 = ListNode::new(4);
    
    ln4.next = Some(Box::new(ln5));
    ln3.next = Some(Box::new(ln4));
    ln2.next = Some(Box::new(ln3));
    ln1.next = Some(Box::new(ln2));

    Some(Box::new(ln1))
}

#[cfg(test)]
mod odd_even_linked_list_328_tests {
    use super::*;


    #[test]
    fn main() {

    //    Input: head = [1,2,3,4,5]
    //     Output: [1,3,5,2,4]
        
        let input = get_input();        
        let output = get_output();        
        let res = Solution::odd_even_list(input);
        assert_eq!(output, res);

    }

}
