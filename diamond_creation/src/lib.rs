pub fn get_diamond(c: char) -> Vec<String> {
    // todo!()
    let mut v = vec![];
    let len = c as u8 - b'A';
    // println!("index = {}", len);
    if len <= 1 {
        v.push(c.to_string());
        return v
    }
    let mut res = String::new();
    for i in 0..(len + 1) {
        // res.push(c);
        let mut temp: Vec<_> = vec![' '; (len * 2 + 1) as usize];
        let ch = i as u8 + b'A';
        // for _j in 0..(len * 2 + 1) {
        temp[(len - i) as usize] = ch as char;
        temp[(len + i) as usize] = ch as char;
        let temp1 : String= temp.iter().collect();
        v.push(temp1);
        // }
        // break
    }
    for i in (0..(len + 1)).rev() {
        // res.push(c);
        let mut temp: Vec<_> = vec![' '; (len * 2 + 1) as usize];
        let ch = i as u8 + b'A';
        // for _j in 0..(len * 2 + 1) {
        temp[(len - i) as usize] = ch as char;
        temp[(len + i) as usize] = ch as char;
        let temp1 : String= temp.iter().collect();
        v.push(temp1);
        // }
        // break
    }
    //println!("v = {:?}", v);
    v
}
