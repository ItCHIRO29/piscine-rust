pub use lalgebra_scalar::*;
use std::iter::Iterator;
use std::ops::{Add, Mul};

#[derive(Debug)]
pub struct StepIterator<T> {
    current: T,
    end: T,
    step: T,
    // index: T,
    done: bool,
}

impl<T> StepIterator<T>
where
    T: Scalar + Default,
{
    pub fn new(beg: T, end: T, step: T) -> Self {
        StepIterator {
            current: beg,
            end,
            step,
            // index: T::default(),
            done: false,
        }
    }
}

impl<T> Iterator for StepIterator<T>
where
    T: Scalar<Item = T> + Add<Output = T> + Mul<Output = T>,
{
    type Item = T;
    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }

        let result = self.current;

        // Check if this is the last step
        let next = self.current + self.step;
        if (self.step > T::zero() && next > self.end) 
        || (self.step < T::zero() && next < self.end)
        {
            self.done = true;
        }

        self.current = next;
        Some(result)
    }
}
