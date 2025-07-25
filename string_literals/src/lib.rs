pub fn is_empty(v: &str) -> bool {
    v.is_empty()
}

pub fn is_ascii(v: &str) -> bool {
    v.chars().all(|c| c.is_ascii())
}

pub fn contains(v: &str, pat: &str) -> bool {
    v.contains(pat)
}

pub fn split_at(v: &str, index: usize) -> (&str, &str) {
    let s1 = &v[0..index];
    let s2 = &v[index..v.len()];
    (s1, s2)
}

pub fn find(v: &str, pat: char) -> usize {
    v.find(pat).expect("character not found")
}
