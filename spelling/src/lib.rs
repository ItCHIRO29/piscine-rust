use std::collections::HashMap;

pub fn spell(n: u64) -> String {
    // todo!()
    let units = units();
    let tens = tens();
    let mut res = String::new();

    if n <= 10 {
        return units.get(&n).unwrap().to_string();
    } else if n < 20 {
        res.push_str(match n {
            11 => "eleven",
            12 => "twelve",
            13 => "thirteen",
            14 => "fourteen",
            15 => "fifteen",
            16 => "sixteen",
            17 => "seventeen",
            18 => "eighteen",
            19 => "nineteen",
            _ => units.get(&n).unwrap(),
        });
    } else if n < 100 {
        let x = (n / 10) * 10;
        let y = n % 10;
        let temp = tens.get(&x).unwrap();
        res.push_str(&temp);
        if y != 0 {
            res.push('-');
            res.push_str(&spell(y).to_string());
        }
    } else if n <= 1000 {
        if n == 1000 {
            return tens.get(&n).unwrap().to_string();
        }
        let x = n / 100;
        let y = n % 100;
        let temp = units.get(&x).unwrap();
        res.push_str(&temp);
        res.push_str(" hundred");
        if y > 0 {
            res.push(' ');
            res.push_str(&spell(y).to_string());
        }
    } else if n <= 1000_000 {
        if n == 1000_000 || n == 100000 || n == 10000 {
            return tens.get(&n).unwrap().to_string();
        }
        let x = n / 1000;
        let y = n % 1000;
        let temp = spell(x);
        res.push_str(&temp);
        res.push_str(" thousand");
        if y > 0 {
            res.push(' ');
            res.push_str(&spell(y).to_string());
        }
    }
    res
}

pub fn units() -> HashMap<u64, String> {
    let mut numbers1: HashMap<u64, String> = HashMap::new();
    numbers1.insert(0, "zero".to_string());
    numbers1.insert(1, "one".to_string());
    numbers1.insert(2, "two".to_string());
    numbers1.insert(3, "three".to_string());
    numbers1.insert(4, "four".to_string());
    numbers1.insert(5, "five".to_string());
    numbers1.insert(6, "six".to_string());
    numbers1.insert(7, "seven".to_string());
    numbers1.insert(8, "eight".to_string());
    numbers1.insert(9, "nine".to_string());
    numbers1.insert(10, "ten".to_string());
    numbers1
}

pub fn tens() -> HashMap<u64, String> {
    let mut numbers2: HashMap<u64, String> = HashMap::new();
    numbers2.insert(10, "ten".to_string());
    numbers2.insert(20, "twenty".to_string());
    numbers2.insert(30, "thirty".to_string());
    numbers2.insert(40, "forty".to_string());
    numbers2.insert(50, "fifty".to_string());
    numbers2.insert(60, "sixty".to_string());
    numbers2.insert(70, "seventy".to_string());
    numbers2.insert(80, "eighty".to_string());
    numbers2.insert(90, "ninety".to_string());
    numbers2.insert(100, "one hundred".to_string());
    numbers2.insert(1000, "one thousand".to_string());
    numbers2.insert(10000, "ten thousand".to_string());
    numbers2.insert(100000, "one hundred thousand".to_string());
    numbers2.insert(1000_000, "one million".to_string());
    numbers2
}
