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

// Input: head = [1,2,3,4,5]
// Output: [5,4,3,2,1]
fn sol1(mut head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    let mut dummy_node = ListNode::new(0);
    let mut dummy_node_head = &mut dummy_node;
    while let Some(mut curr) = head {
        head = curr.next.take();
        let next = dummy_node_head.next.take();
        curr.next = next;
        dummy_node_head.next = Some(curr);
    }
    dummy_node.next
}
// total time = n
// total space = 1

fn recursive(mut head: Option<Box<ListNode>>, dummy_node_head: &mut ListNode) {
    if let Some(mut curr) = head {
        head = curr.next.take();
        let next = dummy_node_head.next.take();
        curr.next = next;
        dummy_node_head.next = Some(curr);
        // time = 1, space = 1
        recursive(head, dummy_node_head);
    };
}
// total time = 1 * n = n
// total space = 1

// Input: head = [1,2,3,4,5]
// Output: [5,4,3,2,1]
fn sol2(mut head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    let mut dummy_node = ListNode::new(0);
    let mut dummy_node_head = &mut dummy_node;
    recursive(head, dummy_node_head);
    dummy_node.next
}
// total time = n
// total space = n

// reverse_iterative
fn sol3(mut head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    let mut prev = None;
    while let Some(mut curr) = head {
        head = curr.next.take();
        curr.next = prev;
        prev = Some(curr);
    }
    prev
}
// total time = n
// total space = 1

// reverse_recursive
// [1,2,3,4,5] | []
// [2,3,4,5] | [1]
// [3,4,5] | [2,1]
// [4,5] | [3,2,1]
// [5] | [4,3,2,1]
// [] | [5,4,3,2,1]

// Input: head = [1,2,3,4,5]
// Output: [5,4,3,2,1]
fn sol4(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    fn helper(
        curr: Option<Box<ListNode>>,
        prev: Option<Box<ListNode>>,
    ) -> Option<Box<ListNode>> {
        match curr {
            None => prev,
            Some(mut node) => {
                let next = node.next.take();
                node.next = prev;
                helper(next, Some(node))
            }
        }
    }
    helper(head, None)
}
// total time = n
// total space = n

fn sol5(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {

    fn reverse_post(
        head: Option<Box<ListNode>>,
    ) -> (Option<Box<ListNode>>, *mut ListNode) {

        match head {
            None => (None, std::ptr::null_mut()),
            Some(mut node) => match node.next.take() {

                None => {
                    let tail_ptr: *mut ListNode = &raw mut *node;
                    (Some(node), tail_ptr)
                }

                Some(rest) => {
                    let (new_head, tail_ptr) = reverse_post(Some(rest));
                    let new_tail: *mut ListNode = &raw mut *node;
                    // SAFETY: `tail_ptr` points to the unique heap allocation
                    // currently at the end of `new_head`, and no other reference
                    // accesses it while we attach `node`.
                    unsafe {
                        (*tail_ptr).next = Some(node);
                    }
                    (new_head, new_tail)
                }

            },
        }

    }

    reverse_post(head).0
}
// total time = n
// total space = n



struct Solution;

impl Solution {
    pub fn reverse_list(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        // sol1(head)
        // sol2(head)
        // sol3(head)
        // sol4(head)
        sol5(head)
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
