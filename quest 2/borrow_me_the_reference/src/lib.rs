pub fn delete_and_backspace(s: &mut String) {
    let mut res = String::new();
    let mut plus_count = 0;
    let mut dash_count = 0;
    for c in s.chars() {
        if plus_count >= 1 && c != '+' && c != '-' {
            plus_count -= 1;
            continue;
        }
        match c {
            '-' => {
                dash_count += 1;
                while dash_count >= 1 {
                    res.pop();
                    dash_count -= 1
                }
            }
            '+' => {
                plus_count += 1;
            }
            _ => res.push(c)
            
        }
    }
    *s = res;
    // todo!()
}

pub fn do_operations(v: &mut [String]) {
    //let mut res: Vec<String>  = vec![];
    for op in v.iter_mut() {
        // for nb in op.chars() {
        //     // match nb {
        //         println!("nb ==> {}", nb);
        //     // }
        // }
        if let Some(val) = op.find(|c| c == '+' || c == '-') {
            let ope = op.chars().nth(val).unwrap();
            let a: i32 = op[..val].parse().unwrap();
            let b: i32 = op[val + 1..].parse().unwrap();
            let mut temp = 0;
            match ope {
                '+' => temp = a + b,
                '-' => temp = a - b,
                _ => break,
            }
            *op = temp.to_string();
        }
    }
}
