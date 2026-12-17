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

    if let None = head {
        return None;
    }

    let mut node = &raw mut head;
    
    let mut last: *mut Option<Box<ListNode>> = &raw mut head;

    while let Some(v) = unsafe{&mut *node}.as_mut() {
        node = &raw mut v.next;

        if let Some(_) = unsafe{&*node} {
            last = node
        }
    }

    println!("last: {:?}", unsafe{&*last});
    // println!("head: {:?}", head);
    
    let mut node = &raw mut head;
    println!("node: {:?}", unsafe{&*node});
    
    while let Some(v) = unsafe{&mut *node}.as_mut() {
        let mut node2 = v.next.take();
        println!("node2: {:?}", node2);
        if let Some(last_v) = (unsafe{&mut *last}).as_mut() {
            last_v.next =  node2;
            last = &raw mut last_v.next;
            
        } 
        
         if let Some(last_v) = (unsafe{&mut *last}).as_mut() {
             let mut node3 = last_v.next.take();
             v.next = node3;
           
            
        } 
        
        node = &raw mut v.next;
        
    }
    
    
    println!("node: {:?}", unsafe{&*node});
    println!("head: {:?}", head);
    head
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
