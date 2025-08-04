pub fn pig_latin(text: &str) -> String {
    // todo!()
    let mut res = String::new();
    let txt: Vec<char> = text.chars().collect();
    for i in 0..txt.len() {
        let c = txt[i];
        if i == 0 {
            if is_vowel(c) {
                return text.to_string() + "ay";
            }
        } else {
            if is_vowel(c) {
                res.push_str(&text[i..=text.len() - 1]);
                res.push_str(&text[0..i]);
                res.push_str("ay");
                break;
            }
        }
        if !is_vowel(c) && i == 0 && txt[1] == 'q' && txt[2] == 'u' && i < txt.len() {
            // res.push_str(&text[i..i+2]);
            let s1 = &text[..3];
            let s2 = &text[3..];
            res.push_str(&s2);
            res.push_str(&s1);
            res.push_str("ay");
            break;
        }
    }
    res
}

pub fn is_vowel(c: char) -> bool {
    c == 'a'
        || c == 'e'
        || c == 'i'
        || c == 'o'
        || c == 'u'
        || c == 'A'
        || c == 'E'
        || c == 'I'
        || c == 'O'
        || c == 'U'
}
