pub fn initials(names: Vec<&str>) -> Vec<String> {
    let mut res = vec![];
    for name in names {
        let mut temp = String::new(); 
        for (_i, n) in name.split_whitespace().enumerate() {
            // println!("name = {}", n);
            temp.push(n.chars().nth(0).expect("REASON"));
            temp.push('.');
            temp.push(' ');
        }
        res.push(temp.trim().to_string());
    }
    // vec![]
    res
}
