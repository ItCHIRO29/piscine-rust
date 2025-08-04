pub fn rotate(input: &str, key: i8) -> String {
    // todo!()
    let mut res = String::new();

    for c in input.chars() {
        if key >= 0 {
            if c.is_ascii_lowercase() {
                let mut b = c as u8;
                let mut i = 0;
                while i < key {
                    b += 1;
                    if b > b'z' {
                        b = b'a'
                    }
                    i += 1;
                }
                res.push(b as char)
            } else if c.is_ascii_uppercase() {
                let mut b = c as u8;
                let mut i = 0;
                while i < key {
                    b += 1;
                    if b > b'Z' {
                        b = b'A'
                    }
                    i += 1;
                }
                res.push(b as char)
            } else {
                res.push(c)
            }
        } else {
            if c.is_ascii_lowercase() {
                let mut b = c as u8;
                let mut i = 0;
                while i > key {
                    b -= 1;
                    if b < b'a' {
                        b = b'z'
                    }
                    i -= 1;
                }
                res.push(b as char)
            } else if c.is_ascii_uppercase() {
                let mut b = c as u8;
                let mut i = 0;
                while i > key {
                    b -= 1;
                    if b < b'A' {
                        b = b'Z'
                    }
                    i -= 1;
                }
                res.push(b as char)
            } else {
                res.push(c)
            }
        }
    }
    res
}
