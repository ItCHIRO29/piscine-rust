pub fn num_to_ordinal(x: u32) -> String {
    let arr = Vec::from(x.to_string());
    let mut res = String::new();
    //println!("arr = {:?}", arr);
    match x {
        10..19 => {
            let temp = x.to_string() + "th";
            res.push_str(&temp);
            return res;
        },
        _ => {}
    }
    for i in 0..arr.len() {
        let c = arr[arr.len() - 1] as char;
        //println!("arr = {}", c);
        res.push_str(&x.to_string());
        match c {
            '1' => {
                res.push_str("st");
                break;
            }
            '2' => {
                res.push_str("nd");
                break;
            }
            '3' => {
                res.push_str("rd");
                break;
            }
            _ => {
                // res.push(arr[i] as char);
                res.push_str("th");
                break;
            }
        }
    }
    res
}
