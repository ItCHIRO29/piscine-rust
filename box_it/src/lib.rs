pub fn parse_into_boxed(s: String) -> Vec<Box<u32>> {
    // todo!()
    let inp = s.split_whitespace();
    let mut res: Vec<Box<u32>> = vec![];
    for c in inp {
        if c.contains("k") {
            let temp = c.replace("k", "");
            let x: f32 = temp.parse::<f32>().unwrap() * 1000.0;
            // println!("ele = {}", x);
            res.push(Box::new(x as u32));
        } else {
            let x: u32 = c.parse::<u32>().unwrap();
            // println!("ele = {}", x);
            res.push(Box::new(x));
        }
    }
    // Vec::new()
    // println!("res = {:?}", res);
    res
}

pub fn into_unboxed(a: Vec<Box<u32>>) -> Vec<u32> {
    // todo!()
    let mut res: Vec<u32> = vec![];
    for u in a {
        res.push(*u);
    }
    res
}
