pub fn delete_prefix<'a>(prefix: &'a str, s: &'a str) -> Option<&'a str> {
    // todo!()
    if !s.contains(prefix) {
        return None;
    }
    let pref: Vec<_> = prefix.chars().collect();
    let len = prefix.len();
    let mut _res = &String::new();
    for (i, ch) in s.chars().enumerate() {
        for c in pref.iter() {
            if ch == *c {
                // for _w in i..s.len() {
                // res.push(ch);
                return Some(&s[i + len..s.len()]);
                // }
            }
        }
    }
    // println!("res => {}", res);
    // Some(&res)
    None
}
