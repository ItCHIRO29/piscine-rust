#[derive(Copy, Clone)]
pub struct Collatz {
    pub v: u64,
}

impl Iterator for Collatz {
    type Item = Collatz;
    fn next(&mut self) -> Option<Self::Item> {
        if self.v <= 1 {
            return None;
        } else {
            let curr = *self;
            let x = self.v;
            if x % 2 == 0 {
                self.v = x / 2;
            } else {
                self.v = 3 * x + 1;
            }
            Some(curr)
        }
    }
}

impl Collatz {
    pub fn new(n: u64) -> Self {
        Collatz { v: n }
    }
}

pub fn collatz(mut n: u64) -> usize {
    let mut count = 0;
    while n != 1 && n != 0 {
        count += 1;
        if n % 2 == 0 {
            n /= 2;
        } else {
            n = n * 3 + 1;
        }
    }
    count
}
