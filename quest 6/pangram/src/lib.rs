use std::collections::HashSet;

pub fn is_pangram(s: &str) -> bool {
    // todo!()
    let mut map = HashSet::new();
    for c in s.chars() {
        if c.is_ascii_alphabetic() {
            let c1 = c.to_ascii_lowercase();
            map.insert(c1);
        }
    }
    println!("map = {:#?} , len = {}", map, map.len());
    map.len() == 26
}
