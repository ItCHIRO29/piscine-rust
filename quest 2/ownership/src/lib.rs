pub fn first_subword(mut s: String) -> String {
    let mut res = "";

    for (i, c) in s.chars().enumerate() {
        if c == '_' || (c.is_ascii_uppercase() && i != 0) {
            return (&s[0..i]).to_string();
        } else {
            res = &s
        }
    }
    res.to_string()

}