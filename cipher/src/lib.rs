#[derive(Debug, PartialEq)]
pub struct CipherError {
    // expected public fields
    pub expected: String,
}
fn ciphering(original: &str) -> String {
    let mut res = String::new();
    for c in original.chars() {
        if c.is_ascii_alphabetic() {
            if c.is_ascii_lowercase() {
                let mut b = 'z' as u8 - (c as u8 - 'a' as u8);
                if b > 'z' as u8 {
                    b = 'z' as u8;
                }
                if b < 'a' as u8 {
                    b = 'a' as u8;
                }

                res.push(b as char);
            } else {
                let mut b = 'Z' as u8 - (c as u8 - 'A' as u8);

                if b > 'Z' as u8 {
                    b = 'Z' as u8;
                }
                if b < 'A' as u8 {
                    b = 'A' as u8;
                }
                res.push(b as char);
            }
        } else {
            res.push(c)
        }
    }
    res
}

pub fn cipher(original: &str, ciphered: &str) -> Result<(), CipherError> {
    // todo!()
    // let res = ciphered(original);
    // println!("res = {}", ciphering(original));
    if ciphering(original) == ciphered.to_string() {
        return Ok(())
    }
    Err(CipherError { expected: ciphering(original) })
}
