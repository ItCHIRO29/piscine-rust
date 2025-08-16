#[derive(Debug)]
pub struct Numbers<'a> {
    numbers: &'a [u32],
}

impl<'a> Numbers<'a> {
    pub fn new(numbers: &'a [u32]) -> Self {
        Numbers { numbers }
    }

    pub fn list(&self) -> &[u32] {
        self.numbers
    }

    pub fn latest(&self) -> Option<u32> {
        // Some(self.numbers[self.numbers.len()-1])
        if self.numbers.len() >= 1 {
            return Some(self.numbers[self.numbers.len() - 1]);
        }
        None
    }

    pub fn highest(&self) -> Option<u32> {
        self.numbers.iter().max().map(|x| *x)
    }

    pub fn highest_three(&self) -> Vec<u32> {
        let mut v = self.numbers.to_vec();
        let mut res = Vec::new();
        v.sort_by(|a, b| a.cmp(b));
        if v.len() >= 3 {
            // res = v;
            res.push(v[v.len()-1]);
            res.push(v[v.len()-2]);
            res.push(v[v.len()-3]);
        } else {
            res = v;
        }
        res
    }
}
