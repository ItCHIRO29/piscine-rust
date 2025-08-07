use std::{cell::RefCell, rc::Rc};

#[derive(Debug, Clone, PartialEq)]

pub struct Tracker {
    pub messages: RefCell<Vec<String>>,
    pub value: Rc<usize>,
    pub max: Rc<usize>,
}

impl Tracker {
    pub fn new(max: usize) -> Self {
        Tracker {
            messages: RefCell::new(vec![]),
            value: Rc::new(0),
            max: Rc::new(max),
        }
    }
    pub fn set_value(&self, value: &Rc<i32>) {
        // todo!()
        let current = Rc::strong_count(&value);
        let percentage = (current * 100) / *self.max;

        if percentage >= 100 {
            self.messages
                .borrow_mut()
                .push("Error: you are over your quota!".to_string());
        } else if percentage >= 70 {
            self.messages.borrow_mut().push("Warning: you have used up over {percentage}% of your quota! Proceeds with precaution".to_string()) ;
        }
    }
    pub fn peek(&self, _value: &Rc<i32>) {
        // // todo!()
        // let current = Rc::strong_count(value);
        // let percentage = (current * 100) / *self.max;
        self.messages
            .borrow_mut()
            .push("Info: you are using up to {percentage}% of your quota".to_string());
    }
}
