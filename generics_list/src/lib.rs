use core::fmt;
use std::fmt::{Debug, Display};

#[derive(Clone, Debug)]
pub struct List<T> {
    pub head: Option<Node<T>>,
}

#[derive(Clone, Debug)]
pub struct Node<T> {
    pub value: T,
    pub next: Option<Box<Node<T>>>,
}

// impl Debug for List<Node<T>> {
//     fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
//         writeln!(f, "{:?}", self)
//     }
// }

impl<T> List<T> {
    pub fn new() -> List<T> {
        List { head: None }
    }

    pub fn push(&mut self, value: T) {
        let n = Node {
            value,
            next: self.head.take().map(Box::new),
        };
        self.head = Some(n);
        // println!("push = {:?}", self.head);
    }

    pub fn pop(&mut self) {
        if let Some(val) = self.head.take() {
            self.head = val.next.map(|n| *n);
        }
    }

    pub fn len(&self) -> usize {
        let mut len = 0;
        let mut temp = self.head.as_ref();
        while let Some(val) = temp {
            temp = val.next.as_deref();
            len += 1;
        }
        len
    }
}
