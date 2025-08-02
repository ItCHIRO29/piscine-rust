use std::collections::HashMap;

pub fn score(s: &str) -> u64 {
    if s.len() == 0 {
        return 0;
    }
    let mut points = HashMap::new();
    let mut total: u64 = 0;
    for ch in ['A', 'E', 'I', 'O', 'U', 'L', 'N', 'R', 'S', 'T'] {
        points.insert(ch, 1);
    }
    for ch in ['D', 'G'] {
        points.insert(ch, 2);
    }
    for ch in ['B', 'C', 'M', 'P'] {
        points.insert(ch, 3);
    }
    for ch in ['F', 'H', 'V', 'W', 'Y'] {
        points.insert(ch, 4);
    }
    points.insert('K', 5);
    for ch in ['J', 'X'] {
        points.insert(ch, 8);
    }
    for ch in ['Q', 'Z'] {
        points.insert(ch, 10);
    }
    for c in s.chars() {
        for (k, v) in &points {
            //println!("key is = {} {}", k, v);
            if c.is_ascii() {
                if c.to_ascii_uppercase() == *k {
                    // let v = points.get(&c);
                    // if let Some(val) = v {
                        total += v;
                    // }
                }
            }
        }
    }
    total
}
