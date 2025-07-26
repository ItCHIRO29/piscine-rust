use std::collections::HashMap;

pub fn is_permutation(s1: &str, s2: &str) -> bool {
    let x: Vec<char> = s1.chars().collect();
    let y: Vec<char> = s2.chars().collect();
    let mut res: HashMap<char, i32> = HashMap::new();
    for c1 in x.iter() {
        *res.entry(*c1).or_insert(0) += 1;
    }
    for c2 in y.iter() {
        *res.entry(*c2).or_insert(0) += 1;
    }
    for xx in res.values() {
        if xx % 2 != 0 {
            return false;
        }
    }
    true
}
