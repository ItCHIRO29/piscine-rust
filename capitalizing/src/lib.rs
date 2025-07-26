pub fn capitalize_first(input: &str) -> String {
    // let mut res = vec![];
    let mut temp = String::new();
    for (i, c) in input.chars().enumerate() {
        if i == 0 {
            temp.push_str(&c.to_uppercase().to_string());
        } else {
            temp.push(c)
        }
    }
    temp
    // for klma in input.split_whitespace() {
    //     let first = &klma.chars().nth(0).expect("REASON").to_uppercase();
    //     // println!("{}", klma);
    //     temp.push_str(&first.to_string());
    //     temp.push_str(&klma[1..].to_string());
    //     res.push(temp);
    // }
    // "".to_string()
    // res.join(" ")
}

pub fn title_case(input: &str) -> String {
    // todo!()
    // capitalize_first(input)
    let mut res = String::new();
    let mut next = true; //

    for c in input.chars() {
        if c.is_whitespace() {
            res.push(c);
            next = true;
        } else if next && c.is_alphabetic() {
            res.push(c.to_uppercase().next().unwrap());
            next = false;
        } else {
            res.push(c);
        }
    }
    res
}

pub fn change_case(input: &str) -> String {
    // let mut xx: Vec<char> = input.chars().collect();
    let mut res = String::new();
    for c in input.chars() {
        if c.is_ascii_lowercase() {
            res.push_str(&c.to_uppercase().to_string());
        } else if c.is_ascii_uppercase() {
            res.push_str(&c.to_lowercase().to_string());
        } else {
            res.push(c)
        }
    }
    res
}
