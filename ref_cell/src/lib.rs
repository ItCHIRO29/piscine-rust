pub mod messenger;
use std::{cell::RefCell, rc::Rc};

#[derive(Debug, Clone, PartialEq)]

pub struct Tracker {
    pub messages: Rc<RefCell<Vec<String>>>,
    pub value: Rc<usize>,
    pub max: Rc<usize>,
}

impl Tracker {
    pub fn new(max: usize) -> Self {
        Tracker {
            messages: Rc::new(RefCell::new(vec![])),
            value: Rc::new(0),
            max: Rc::new(max),
        }
    }
    pub fn set_value(&self, value: &Rc<i32>) {
        // todo!()
        let current = Rc::strong_count(&value);
        let percentage = (current * 100) / *self.max;

        // if percentage >= 100 {
        // self.messages
        // .borrow_mut()
        // .push("Error: you are over your quota!".to_string());
        // }
        if percentage >= 70 {
            self.messages.borrow_mut().push(format!(
                "Warning: you have used up over {percentage}% of your quota!"
            ));
        } else if current > *self.max {
            self.messages
                .borrow_mut()
                .push(format!("Error: You can't go over your quota!"));
        }
    }
    pub fn peek(&self, value: &Rc<i32>) {
        // // todo!()
        let current = Rc::strong_count(&value);
        let percentage = (current * 100) / *self.max;
        if current > *self.max {
            self.messages.borrow_mut().push(format!(
                "Info: you are using up to {}% of your quota",
                percentage,
            ));
        }
    }
}
