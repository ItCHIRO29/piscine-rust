pub use crate::RomanDigit::*;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum RomanDigit {
    Nulla,
    I,
    V,
    X,
    L,
    C,
    D,
    M,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RomanNumber(pub Vec<RomanDigit>, pub u32);

impl From<u32> for RomanDigit {
    fn from(input: u32) -> Self {
        match input {
            0 => Nulla,
            1 => I,
            5 => V,
            10 => X,
            50 => L,
            100 => C,
            500 => D,
            1000 => M,
            _ => panic!("error parsing the digit! ghyerha"),
        }
    }
}

impl From<u32> for RomanNumber {
    fn from(value: u32) -> Self {
        // let div = value.to_string().len() as u32;
        let mut num = value;
        // let modu = num % div;
        // while num > 0 {
        //     num = num / div;
        //     if num == 0 {
        //         break;
        //     }
        // }
        // println!("num = {}", num);
        let mut res = vec![];
        if num == 0 {
            return RomanNumber(vec![Nulla], 0);
        }
        while num >= 1000 {
            res.push(M);
            num -= 1000;
        }
        if num >= 900 {
            res.push(C);
            res.push(M);
            num -= 900;
        } else if num >= 500 {
            res.push(D);
            num -= 500;
        } else if num >= 400 {
            res.push(C);
            res.push(D);
            num -= 400;
        }
        while num >= 100 {
            res.push(C);
            num -= 100;
        }
        if num >= 90 {
            res.push(X);
            res.push(C);
            num -= 90;
        } else if num >= 50 {
            res.push(L);
            num -= 50;
        } else if num >= 40 {
            res.push(X);
            res.push(L);
            num -= 40;
        }
        while num >= 10 {
            res.push(X);
            num -= 10;
        }
        if num >= 9 {
            res.push(I);
            res.push(X);
            num -= 9;
        } else if num >= 5 {
            res.push(V);
            num -= 5;
        } else if num >= 4 {
            res.push(I);
            res.push(V);
            num -= 4;
        }
        while num >= 1 {
            // while num >= 1 {
            res.push(I);
            num -= 1;
            // }
        }
        // _ => panic!("Invalid digit or something"),
        // }

        RomanNumber(res, num)
    }
}

impl Iterator for RomanNumber {
    type Item = RomanNumber;
    fn next(&mut self) -> Option<Self::Item> {
        self.1 += 1;
        Some(RomanNumber::from(self.1))
    }
}
