#[derive(Debug, Clone)]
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
        let mut res: Vec<u32> = Vec::new();
        let mut ord = self.numbers.to_owned();
        ord.sort_by(|a, b| b.cmp(a));
        if ord.len() >= 3 {
            // res = ord[0..4].to_vec();
            res.push(ord[0]);
            res.push(ord[1]);
            res.push(ord[2]);
        } else {
            res = ord.to_vec();
        }
        res
    }
}
