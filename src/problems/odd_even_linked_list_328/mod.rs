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

    let mut last_items: Option<Box<ListNode>> = None;
    let mut last_pointer: *mut Option<Box<ListNode>> = &raw mut last_items;

            
    let mut head_last = &raw mut head;
    
    while let Some(v) = unsafe{&mut *node}.as_mut() {
        let mut node2 = v.next.take();
        if let Some(node2_v) = node2.as_mut() {
            let mut node3 = node2_v.next.take();
            v.next = node3;

            match unsafe{&mut *last_pointer} {
                None => {
                    last_items = node2;
                    last_pointer = &raw mut last_items;
                },
                Some(last_items_val) => {
                    last_items_val.next = node2;
                    last_pointer = &raw mut last_items_val.next;
                }
            };

        }

        if let Some(_) = v.next {
            head_last = &raw mut v.next;
        }
        
        node = &raw mut v.next;
        
    }
    
    if let Some(head_last) = unsafe{&mut *head_last} {
        head_last.next = last_items;
    }

    head
}
// total time = n
// total space = 1

fn sol2(mut head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    let mut odd_dummy = ListNode::new(0);
    let mut even_dummy = ListNode::new(0);

    let mut odd_tail = &mut odd_dummy;
    let mut even_tail = &mut even_dummy;
    let mut is_odd = true;

    while let Some(mut curr) = head.take() {
        head = curr.next.take();
        if is_odd {
            odd_tail.next = Some(curr);
            odd_tail = odd_tail.next.as_mut().unwrap();
        } else {
            even_tail.next = Some(curr);
            even_tail = even_tail.next.as_mut().unwrap();
        }
        is_odd = !is_odd;
    }

    odd_tail.next = even_dummy.next;
    odd_dummy.next
}
// total time = n
// total space = 1

struct Solution;

impl Solution {
    pub fn odd_even_list(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        sol2(head)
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
