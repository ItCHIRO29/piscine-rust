pub fn to_url(s: &str) -> String {
    // for c in s.chars() {
    //     if c == ' ' {
    //         c.replace("%20")
    //     }
    // }
    s.replace(" ", "%20")
}