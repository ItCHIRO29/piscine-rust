use std::collections::HashMap;

pub fn is_pangram(s: &str) -> bool {
    // todo!()
    let mut map = HashMap::new();
    for c in s.chars() {
        if c.is_ascii_alphabetic() {
            *map.entry(c).or_insert(0) += 1;
        }
    }
    // println!("map = {:#?} , len = {}", map , map.len());
    map.len() == 26
}
