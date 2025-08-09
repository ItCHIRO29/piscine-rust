use std::cell::{Cell, RefCell};

#[derive(Debug)]
pub struct ThreadPool {
    pub drops: Cell<usize>,
    pub states: RefCell<Vec<bool>>,
}

impl ThreadPool {
    pub fn new() -> Self {
        // todo!()
        ThreadPool {
            drops: Cell::new(0),
            states: RefCell::new(vec![]),
        }
    }

    pub fn new_thread(&self, c: String) -> (usize, Thread) {
        // todo!()
        let mut new_thread = self.states.borrow_mut();
        new_thread.push(false);
        let pid = new_thread.len() - 1;
        (pid, Thread::new(pid, c, self))
    }

    pub fn thread_len(&self) -> usize {
        // todo!()
        self.states.borrow().len()
    }

    pub fn is_dropped(&self, id: usize) -> bool {
        // todo!()
        self.states.borrow().get(id).copied().unwrap_or(false)
    }

    pub fn drop_thread(&self, id: usize) {
        // todo!()
        let mut states = self.states.borrow_mut();
        if let Some(val) = states.get_mut(id) {
            if *val {
                panic!("{id} is already dropped");
            } else {
                *val = true;
                self.drops.set(self.drops.get() + 1);
            }
        } else {
            panic!("Invalid thread id {}", id);
        }
    }
}

#[derive(Debug)]
pub struct Thread<'a> {
    pub pid: usize,
    pub cmd: String,
    pub parent: &'a ThreadPool,
}

impl<'a> Thread<'a> {
    pub fn new(p: usize, c: String, t: &'a ThreadPool) -> Self {
        // todo!()
        Thread {
            pid: p,
            cmd: c,
            parent: t,
        }
    }

    pub fn skill(self) {
        // todo!()
        drop(self)
    }
}

impl<'a> Drop for Thread<'a> {
    fn drop(&mut self) {
        self.parent.drop_thread(self.pid);
    }
}
