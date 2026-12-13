// delete_the_middle_node_of_a_linked_list_2095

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

    if let None = head {
        return None
    }
    
    let mut len = 1;
    let mut initial_node: Option<&Box<ListNode>> = head.as_ref();

    while let Some(v) = initial_node {
        
        let v: &Option<Box<ListNode>> = &v.next; 
        
        if let Some(v) = v {
            len += 1;
            initial_node = Some(&v);
        } else {
            initial_node = None;
        }
        

    } // time= n , space = 1 
    

    let half = len / 2;
    
    let half = if half > 0 { half - 1 } else { half };
    
    let mut count = 0;
    
    let mut prev: &mut Option<Box<ListNode>> = &mut head;
    
    while count < half {
        if let Some(v) = prev {
            prev = &mut v.next; 
            count += 1;
        } else {
            break;
        }
    } // time= 1/2 n , space = 1
    
    let mut mid: Option<&mut Box<ListNode>> = match prev.as_mut() {
        None => {
            return None
        },
        Some(v) => {
            v.next.as_mut()
        }
    };

    let next = match mid.as_mut() {
        None => {
            return None
        },
        Some(v) => {
            v.next.take()
        }
    };

    match prev.as_mut() {
        None => {
            return None
        },
         Some(v) => {
            v.next = next;
        }
    };
    
    head
}
// total time= n + 1/2 n => n, space = 1

fn sol2(mut head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {

    let mut len = 0;

    let mut current: &Option<Box<ListNode>> = &head;

    while let Some(node) = current {
        len += 1;
        current = &node.next;
    }

    let half = len / 2;

    let mut current: &mut Option<Box<ListNode>>  = &mut head;

    for _ in 0..half {
        current = &mut current.as_mut()?.next;
    }

    let mut mid = current.take()?;
    *current = mid.next.take();

    head
}

// pub struct ListNode {
//   pub val: i32,
//   pub next: Option<Box<ListNode>>
// }


fn sol3(mut head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {

   let mut current  = &raw mut head;
   let mut sec_current = &raw mut head;
   let mut pre_sec_current = &raw mut *sec_current;
       
   while let Some(node) = unsafe {(*current).as_mut()}  {
        if let Some(node2) = (*node).next.as_mut() {

            let node3 = &raw mut (*node2).next;
            current = node3;

            if let Some(sec_node) = unsafe {(*sec_current).as_mut()}  {
                let sec_node2 = &raw mut (*sec_node).next;
                pre_sec_current = sec_current; 
                sec_current = sec_node2;

            }
        
        } else { 
            break;
        }
    
    }

    println!("sec_current: {:?}", unsafe{&*sec_current});
    println!("pre_sec_current: {:?}", unsafe{&*pre_sec_current});
    
    println!("=======================================");
    
    let mut mid = ((unsafe{&mut *sec_current}).as_mut()).take()?;
    
    println!("mid: {:?}", unsafe{&*mid});
    println!("sec_current: {:?}", unsafe{&*sec_current});
    println!("pre_sec_current: {:?}", unsafe{&*pre_sec_current});
    println!("=======================================");
    
    ((unsafe{&mut *pre_sec_current}).as_mut())?.next = mid.next.take();
    
    println!("mid: {:?}", unsafe{&*mid});
    println!("pre_sec_current: {:?}", unsafe{&*pre_sec_current});
    
    println!("=======================================");
    println!("head: {:?}", head);
    head
}

struct Solution;

impl Solution {
    pub fn delete_middle(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        // sol1(head)
        // sol2(head)
        sol3(head)
    }
}

fn get_input() -> Option<Box<ListNode>> {
    let mut ln1 = ListNode::new(1);
    // let mut ln2 = ListNode::new(3);
    // let mut ln3 = ListNode::new(4);
    // let mut ln4 = ListNode::new(7);
    // let mut ln5 = ListNode::new(1);
    // let mut ln6 = ListNode::new(2);
    // let mut ln7 = ListNode::new(6);
    
    // ln6.next = Some(Box::new(ln7));
    // ln5.next = Some(Box::new(ln6));
    // ln4.next = Some(Box::new(ln5));
    // ln3.next = Some(Box::new(ln4));
    // ln2.next = Some(Box::new(ln3));
    // ln1.next = Some(Box::new(ln2));

    Some(Box::new(ln1))
}


fn get_output() -> Option<Box<ListNode>> {
    // let mut ln1 = ListNode::new(1);
    // let mut ln2 = ListNode::new(3);    
    // let mut ln3 = ListNode::new(4);
    // let mut ln4 = ListNode::new(1);
    // let mut ln5 = ListNode::new(2);
    // let mut ln6 = ListNode::new(6);
    
    // ln5.next = Some(Box::new(ln6));
    // ln4.next = Some(Box::new(ln5));
    // ln3.next = Some(Box::new(ln4));
    // ln2.next = Some(Box::new(ln3));
    // ln1.next = Some(Box::new(ln2));

    // Some(Box::new(ln1))
    None
}

#[cfg(test)]
mod delete_the_middle_node_of_a_linked_list_2095_tests {
    use super::*;


    #[test]
    fn main() {

        // Input: head = [1,3,4,7,1,2,6]
        // Output: [1,3,4,1,2,6]  
        
        let input = get_input();        
        let output = get_output();        
        let res = Solution::delete_middle(input);
        assert_eq!(output, res);

    }

}
